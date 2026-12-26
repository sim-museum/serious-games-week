// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use iq_pad::focus::Point;
use iq_pad::Rect;
use slint::ComponentHandle;

pub const CATCH_ALL: f64 = 0.6;

const ROLES: [AccessibleRole; 10] = [
    AccessibleRole::Button,
    AccessibleRole::Checkbox,
    AccessibleRole::Combobox,
    AccessibleRole::Switch,
    AccessibleRole::RadioButton,
    AccessibleRole::Tab,
    AccessibleRole::ListItem,
    AccessibleRole::Slider,
    AccessibleRole::Spinbox,
    AccessibleRole::TextInput,
];

fn is_control(e: &ElementHandle) -> bool {
    e.accessible_role().is_some_and(|r| ROLES.contains(&r))
}

fn is_touch(e: &ElementHandle) -> bool {
    e.type_name().is_some_and(|t| t.as_str() == "TouchArea")
}

fn rect_of(e: &ElementHandle) -> Rect {
    let (p, s) = (e.absolute_position(), e.size());
    Rect::new(p.x.round() as i32, p.y.round() as i32, s.width.round() as i32, s.height.round() as i32)
}

fn area_of(r: Rect) -> i64 {
    r.w.max(0) as i64 * r.h.max(0) as i64
}

fn overlap(a: Rect, b: Rect) -> i64 {
    let ix = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
    let iy = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
    if ix <= 0 || iy <= 0 { 0 } else { ix as i64 * iy as i64 }
}

fn label_of(e: &ElementHandle) -> String {
    let l = e.accessible_label().map(|s| s.to_string()).unwrap_or_default();
    if !l.is_empty() {
        return l;
    }
    e.accessible_value().map(|s| s.to_string()).unwrap_or_default()
}

pub fn id_at(r: Rect) -> String {
    let (cx, cy) = r.center();
    format!("ui:{cx},{cy}")
}

pub fn centre_of(id: &str) -> Option<(f32, f32)> {
    let (x, y) = id.strip_prefix("ui:")?.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

pub fn click_id(w: &slint::Window, id: &str) -> bool {
    let Some((x, y)) = centre_of(id) else { return false };
    crate::pad::click(w, x, y);
    true
}

struct Found {
    rect: Rect,
    label: String,
    backdrop: bool,
    control: bool,
}

pub fn scan(root: &impl ComponentHandle, under: Option<&str>) -> Vec<Point> {
    let size = root.window().size().to_logical(root.window().scale_factor());
    let win = Rect::new(0, 0, size.width.round() as i32, size.height.round() as i32);
    let scope = under.and_then(|c| {
        ElementQuery::from_root(root)
            .match_predicate({
                let c = c.to_string();
                move |e| e.type_name().is_some_and(|t| t.as_str() == c) || e.id().is_some_and(|i| i.as_str() == c)
            })
            .find_first()
    });
    let q = || match &scope {
        Some(c) => c.query_descendants(),
        None => ElementQuery::from_root(root),
    };
    let flicks: Vec<(Rect, Vec<Rect>)> = q()
        .match_predicate(|e| e.type_name().is_some_and(|t| t.as_str() == "Flickable"))
        .find_all()
        .into_iter()
        .map(|f| {
            let inner = f.query_descendants().match_predicate(|e| is_control(e) || is_touch(e)).find_all().iter().map(rect_of).collect();
            (rect_of(&f), inner)
        })
        .collect();
    let clipped = |r: Rect| {
        let (mx, my) = (r.x + r.w / 2, r.y + r.h / 2);
        flicks.iter().any(|(fr, inner)| inner.contains(&r) && !fr.contains(mx, my))
    };
    let texts: Vec<(Rect, String)> = q()
        .match_predicate(|e| e.accessible_role().is_some_and(|r| r == AccessibleRole::Text))
        .find_all()
        .into_iter()
        .filter(|e| e.computed_opacity() > 0.01)
        .filter_map(|e| {
            let l = label_of(&e);
            (!l.trim().is_empty()).then(|| (rect_of(&e), l))
        })
        .collect();
    let name_in = |r: Rect| -> String {
        let mut v: Vec<&(Rect, String)> = texts.iter().filter(|(t, _)| { let (cx, cy) = t.center(); r.contains(cx, cy) }).collect();
        v.sort_by_key(|(t, _)| (t.y / 8, t.x));
        let mut s = v.iter().map(|(_, l)| l.trim()).collect::<Vec<_>>().join(" ");
        if s.chars().count() > 60 {
            s = s.chars().take(60).collect::<String>() + "...";
        }
        s
    };
    let mut found: Vec<Found> = vec![];
    for e in q().match_predicate(|e| is_control(e) || is_touch(e)).find_all() {
        if e.computed_opacity() <= 0.01 {
            continue;
        }
        let r = rect_of(&e);
        if r.w <= 1 || r.h <= 1 || clipped(r) {
            continue;
        }
        let (cx, cy) = r.center();
        if !win.contains(cx, cy) {
            continue;
        }
        if !is_control(&e) {
            let backdrop = area_of(r) as f64 > CATCH_ALL * area_of(win) as f64;
            found.push(Found { rect: r, label: String::new(), backdrop, control: false });
            continue;
        }
        let label = label_of(&e);
        if found.iter().any(|f| f.control && f.rect == r && f.label == label) {
            continue;
        }
        found.push(Found { rect: r, label, backdrop: false, control: true });
    }
    let mut out: Vec<Point> = vec![];
    for (i, f) in found.iter().enumerate() {
        if f.backdrop {
            continue;
        }
        let (cx, cy) = f.rect.center();
        if let Some(bi) = found[i + 1..].iter().position(|b| b.backdrop && b.rect.contains(cx, cy)) {
            if found[i + 1 + bi + 1..].iter().any(|b| !b.backdrop) {
                continue;
            }
        }
        if !f.control {
            let r = f.rect;
            let dup = found.iter().enumerate().any(|(j, c)| {
                let fr = c.rect;
                j != i && c.control && (overlap(fr, r) * 10 >= 6 * area_of(r).min(area_of(fr)) || (fr.x <= r.x + 2 && fr.y <= r.y + 2 && fr.x + fr.w + 2 >= r.x + r.w && fr.y + fr.h + 2 >= r.y + r.h))
            });
            if dup {
                continue;
            }
        }
        if out.iter().any(|p| p.rect == f.rect && p.label == f.label) {
            continue;
        }
        let label = if f.label.is_empty() { name_in(f.rect) } else { f.label.clone() };
        out.push(Point::new(&id_at(f.rect), f.rect, &label));
    }
    out
}

pub fn merged(root: &impl ComponentHandle, under: Option<&str>, extra: Vec<Point>) -> Vec<Point> {
    merge(extra, scan(root, under))
}

pub fn merge(extra: Vec<Point>, scanned: Vec<Point>) -> Vec<Point> {
    let mut v = extra;
    for p in scanned {
        let dup = v.iter().any(|q| overlap(q.rect, p.rect) * 10 >= 6 * area_of(p.rect).min(area_of(q.rect)).max(1));
        if !dup {
            v.push(p);
        }
    }
    v
}
