// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use iq_pad::focus::Point;
use iq_pad::screen::Dialog;
use iq_pad::Rect;
use slint::ComponentHandle;

const ROLES: [AccessibleRole; 9] = [
    AccessibleRole::Button,
    AccessibleRole::Checkbox,
    AccessibleRole::Combobox,
    AccessibleRole::Switch,
    AccessibleRole::RadioButton,
    AccessibleRole::Tab,
    AccessibleRole::ListItem,
    AccessibleRole::Slider,
    AccessibleRole::Spinbox,
];

const CLOSE_WORDS: [&str; 6] = ["close", "cancel", "back", "done", "ok", "no"];

fn rect_of(e: &ElementHandle) -> Rect {
    let (p, s) = (e.absolute_position(), e.size());
    Rect::new(p.x.round() as i32, p.y.round() as i32, s.width.round() as i32, s.height.round() as i32)
}

fn inside(r: Rect, area: Rect) -> bool {
    r.w > 1 && r.h > 1 && r.x >= area.x - 1 && r.y >= area.y - 1 && r.x + r.w <= area.x + area.w + 1 && r.y + r.h <= area.y + area.h + 1
}

fn elements(root: &impl ComponentHandle, area: Option<Rect>) -> Vec<(ElementHandle, Rect)> {
    elements_in(root, None, area)
}

fn elements_in(root: &impl ComponentHandle, under: Option<&ElementHandle>, area: Option<Rect>) -> Vec<(ElementHandle, Rect)> {
    let size = root.window().size().to_logical(root.window().scale_factor());
    let area = area.unwrap_or(Rect::new(0, 0, size.width.round() as i32, size.height.round() as i32));
    let q = match under {
        Some(c) => c.query_descendants(),
        None => ElementQuery::from_root(root),
    };
    let areas = scroll_areas(root, under);
    q.match_predicate(|e| e.accessible_role().is_some_and(|r| ROLES.contains(&r)))
        .find_all()
        .into_iter()
        .filter(|e| e.accessible_enabled() != Some(false) && e.computed_opacity() > 0.01)
        .map(|e| {
            let r = rect_of(&e);
            (e, r)
        })
        .filter(|(_, r)| inside(*r, area))
        .filter(|(_, r)| !clipped_out(&areas, *r))
        .fold(Vec::<(ElementHandle, Rect)>::new(), |mut v, (e, r)| {
            let l = label_of(&e);
            if !v.iter().any(|(f, fr)| *fr == r && label_of(f) == l) {
                v.push((e, r));
            }
            v
        })
}

fn label_of(e: &ElementHandle) -> String {
    e.accessible_label().map(|s| s.to_string()).unwrap_or_default()
}

pub fn dialog(root: &impl ComponentHandle, key: &str, area: Option<Rect>) -> Dialog {
    let size = root.window().size().to_logical(root.window().scale_factor());
    let window = area.unwrap_or(Rect::new(0, 0, size.width.round() as i32, size.height.round() as i32));
    let points = elements(root, area)
        .iter()
        .enumerate()
        .map(|(i, (e, r))| Point::new(&format!("dlg{i}"), *r, &label_of(e)))
        .collect();
    Dialog { key: key.into(), window, points }
}

pub fn activate(root: &impl ComponentHandle, area: Option<Rect>, id: &str) -> bool {
    activate_in(root, None, area, id)
}

fn activate_in(root: &impl ComponentHandle, under: Option<&ElementHandle>, area: Option<Rect>, id: &str) -> bool {
    let Some(i) = id.strip_prefix("dlg").and_then(|n| n.parse::<usize>().ok()) else { return false };
    let els = elements_in(root, under, area);
    let Some((e, _)) = els.get(i) else { return false };
    match e.accessible_role() {
        Some(AccessibleRole::Slider | AccessibleRole::Spinbox) => e.invoke_accessible_increment_action(),
        Some(AccessibleRole::Combobox) => e.invoke_accessible_expand_action(),
        _ => e.invoke_accessible_default_action(),
    }
    true
}

pub fn back(root: &impl ComponentHandle, area: Option<Rect>) -> bool {
    back_in(root, None, area)
}

fn back_in(root: &impl ComponentHandle, under: Option<&ElementHandle>, area: Option<Rect>) -> bool {
    let buttons: Vec<(String, ElementHandle)> = elements_in(root, under, area)
        .into_iter()
        .filter(|(e, _)| e.accessible_role() == Some(AccessibleRole::Button))
        .map(|(e, _)| (label_of(&e).trim().to_lowercase(), e))
        .collect();
    for w in CLOSE_WORDS {
        if let Some((_, e)) = buttons.iter().find(|(l, _)| l == w) {
            e.invoke_accessible_default_action();
            return true;
        }
    }
    false
}

pub fn scroll(root: &impl ComponentHandle, area: Option<Rect>, pages: i32) -> bool {
    scroll_in(root, None, area, pages)
}

fn scroll_in(root: &impl ComponentHandle, under: Option<&ElementHandle>, area: Option<Rect>, pages: i32) -> bool {
    let size = root.window().size().to_logical(root.window().scale_factor());
    let area = area.unwrap_or(Rect::new(0, 0, size.width.round() as i32, size.height.round() as i32));
    let q = match under {
        Some(c) => c.query_descendants(),
        None => ElementQuery::from_root(root),
    };
    let best = q
        .match_predicate(|e| e.type_name().is_some_and(|t| matches!(t.as_str(), "Flickable" | "ScrollView" | "ListView" | "StandardListView" | "TextEdit")))
        .find_all()
        .into_iter()
        .map(|e| {
            let r = rect_of(&e);
            (e, r)
        })
        .filter(|(_, r)| inside(*r, area))
        .max_by_key(|(_, r)| r.w as i64 * r.h as i64);
    let Some((e, r)) = best else { return false };
    e.scroll(0.0, -(pages as f32) * r.h as f32 * 0.8);
    true
}

fn container_of(root: &impl ComponentHandle, container: &str) -> Option<ElementHandle> {
    ElementQuery::from_root(root)
        .match_predicate({
            let c = container.to_string();
            move |e| e.type_name().is_some_and(|t| t.as_str() == c) || e.id().is_some_and(|i| i.as_str() == c)
        })
        .find_first()
}

pub fn area_of(root: &impl ComponentHandle, container: &str) -> Option<Rect> {
    let r = rect_of(&container_of(root, container)?);
    (r.w > 1 && r.h > 1).then_some(r)
}

pub fn dialog_under(root: &impl ComponentHandle, key: &str, container: &str) -> Option<Dialog> {
    let c = container_of(root, container)?;
    let window = rect_of(&c);
    if window.w <= 1 || window.h <= 1 {
        return None;
    }
    let points = elements_in(root, Some(&c), None)
        .iter()
        .enumerate()
        .map(|(i, (e, r))| Point::new(&format!("dlg{i}"), *r, &label_of(e)))
        .collect();
    Some(Dialog { key: key.into(), window, points })
}

pub fn activate_under(root: &impl ComponentHandle, container: &str, id: &str) -> bool {
    container_of(root, container).is_some_and(|c| activate_in(root, Some(&c), None, id))
}

pub fn back_under(root: &impl ComponentHandle, container: &str) -> bool {
    container_of(root, container).is_some_and(|c| back_in(root, Some(&c), None))
}

pub fn scroll_under(root: &impl ComponentHandle, container: &str, pages: i32) -> bool {
    container_of(root, container).is_some_and(|c| scroll_in(root, Some(&c), None, pages))
}

fn scroll_areas(root: &impl ComponentHandle, under: Option<&ElementHandle>) -> Vec<(Rect, Vec<Rect>)> {
    let q = match under {
        Some(c) => c.query_descendants(),
        None => ElementQuery::from_root(root),
    };
    q.match_predicate(|e| e.type_name().is_some_and(|t| t.as_str() == "Flickable"))
        .find_all()
        .into_iter()
        .map(|f| {
            let inner = f
                .query_descendants()
                .match_predicate(|e| e.accessible_role().is_some_and(|r| ROLES.contains(&r)))
                .find_all()
                .iter()
                .map(rect_of)
                .collect();
            (rect_of(&f), inner)
        })
        .collect()
}

fn clipped_out(areas: &[(Rect, Vec<Rect>)], r: Rect) -> bool {
    let (mx, my) = (r.x + r.w / 2, r.y + r.h / 2);
    areas.iter().any(|(fr, inner)| {
        inner.contains(&r) && !(mx >= fr.x && mx < fr.x + fr.w && my >= fr.y && my < fr.y + fr.h)
    })
}
