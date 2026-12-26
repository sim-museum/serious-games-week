// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::MainWindow;
use i_slint_backend_testing::{AccessibleRole, ElementQuery};
use iq_common::palette::{mnemonic_parts, MenuNode};
use iq_pad::focus::Point;
use iq_pad::Rect;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub letter: char,
    pub label: String,
    pub rect: Rect,
    pub heading: bool,
}

#[derive(Default)]
struct Table {
    entries: Vec<Entry>,
    parts: HashMap<String, (String, String)>,
    last: Option<Instant>,
    due: bool,
}

thread_local! {
    static TABLE: RefCell<Table> = RefCell::new(Table::default());
}

pub const PREFER: [(&str, char); 1] = [("Table", 't')];

fn mark_at(label: &str, c: char) -> String {
    let esc = label.replace('&', "&&");
    let chars: Vec<char> = esc.chars().collect();
    let low = |x: char| x.to_lowercase().next().unwrap_or(x);
    let at = (0..chars.len()).find(|&i| low(chars[i]) == c && (i == 0 || !chars[i - 1].is_alphanumeric())).or_else(|| (0..chars.len()).find(|&i| low(chars[i]) == c));
    match at {
        Some(i) => chars[..i].iter().collect::<String>() + "&" + &chars[i..].iter().collect::<String>(),
        None => esc,
    }
}

const ROLES: [AccessibleRole; 5] = [AccessibleRole::Button, AccessibleRole::Checkbox, AccessibleRole::Tab, AccessibleRole::Switch, AccessibleRole::RadioButton];

fn rect_of(e: &i_slint_backend_testing::ElementHandle) -> Rect {
    let (p, s) = (e.absolute_position(), e.size());
    Rect::new(p.x.round() as i32, p.y.round() as i32, s.width.round() as i32, s.height.round() as i32)
}

pub fn entries(w: &MainWindow, bar: &[MenuNode]) -> Vec<Entry> {
    let pts: Vec<Point> = crate::padlayer::scan_points(w);
    let buttons: Vec<(Rect, String)> = ElementQuery::from_root(w)
        .match_predicate(|e| e.accessible_role().is_some_and(|r| ROLES.contains(&r)))
        .find_all()
        .iter()
        .filter(|e| e.computed_opacity() > 0.01 && e.accessible_enabled() != Some(false))
        .map(|e| (rect_of(e), e.accessible_label().map(|l| l.to_string()).unwrap_or_default()))
        .filter(|(_, l)| !l.trim().is_empty())
        .collect();
    let on_show: Vec<&Point> = pts.iter().filter(|p| buttons.iter().any(|(r, l)| *r == p.rect && *l == p.label)).collect();
    let fixed: Vec<char> = PREFER.iter().filter(|(l, _)| buttons.iter().any(|(_, b)| b == l)).map(|(_, c)| *c).collect();
    let heads: Vec<String> = bar
        .iter()
        .filter(|t| t.submenu.is_some())
        .map(|t| {
            let (pre, mn, post) = mnemonic_parts(&t.text);
            if mn.chars().next().and_then(|c| c.to_lowercase().next()).is_some_and(|c| fixed.contains(&c)) { pre + &mn + &post } else { t.text.clone() }
        })
        .collect();
    let mut nodes: Vec<MenuNode> = vec![];
    let mut owners: Vec<(String, Rect, bool)> = vec![];
    for p in &on_show {
        if owners.iter().any(|(l, _, _)| *l == p.label) {
            continue;
        }
        let head = heads.iter().find(|h| mnemonic_parts(h).0 + &mnemonic_parts(h).1 + &mnemonic_parts(h).2 == p.label && p.rect.y < w.get_menu_h() as i32);
        match head {
            Some(h) => nodes.push(MenuNode::item(nodes.len(), h, "")),
            None => {
                let mine = PREFER.iter().find(|(l, _)| *l == p.label).map(|(_, c)| *c);
                let text = match mine {
                    Some(c) => mark_at(&p.label, c),
                    None => p.label.replace('&', "&&"),
                };
                nodes.push(MenuNode::item(nodes.len(), &text, ""))
            }
        }
        owners.push((p.label.clone(), p.rect, head.is_some()));
    }
    let shown = nodes.clone();
    let shown_owners = owners.clone();
    for h in &heads {
        if !nodes.iter().any(|n| n.text == *h) {
            nodes.push(MenuNode::item(nodes.len(), h, ""));
            owners.push((String::new(), Rect::new(0, 0, 0, 0), true));
        }
    }
    iq_pad::menu::assign(&mut nodes);
    let lacking = nodes.iter().zip(&owners).any(|(n, (l, _, _))| !l.is_empty() && mnemonic_parts(&n.text).1.is_empty());
    if lacking && nodes.len() > shown.len() {
        nodes = shown.clone();
        owners = shown_owners.clone();
        iq_pad::menu::assign(&mut nodes);
    }
    let lacking = nodes.iter().zip(&owners).any(|(n, (l, _, _))| !l.is_empty() && mnemonic_parts(&n.text).1.is_empty());
    if lacking {
        let twin = |l: &str| shown_owners.iter().any(|(m, _, _)| m.len() > l.len() && m.starts_with(l) && m[l.len()..].starts_with(" ("));
        let keep: Vec<usize> = (0..shown.len()).filter(|&i| shown_owners[i].2 || !twin(&shown_owners[i].0)).collect();
        if keep.len() < shown.len() {
            nodes = keep.iter().enumerate().map(|(k, &i)| MenuNode::item(k, &shown[i].text, "")).collect();
            owners = keep.iter().map(|&i| shown_owners[i].clone()).collect();
            iq_pad::menu::assign(&mut nodes);
        }
    }
    nodes
        .iter()
        .zip(owners)
        .filter(|(_, (label, _, _))| !label.is_empty())
        .filter_map(|(n, (label, rect, heading))| {
            let (_, mn, _) = mnemonic_parts(&n.text);
            let c = mn.chars().next()?.to_lowercase().next()?;
            Some(Entry { letter: c, label, rect, heading })
        })
        .collect()
}

fn parts_of(e: &[Entry], bar: &[MenuNode]) -> HashMap<String, (String, String)> {
    let _ = bar;
    let mut m = HashMap::new();
    for x in e {
        let chars: Vec<char> = x.label.chars().collect();
        let low = |c: char| c.to_lowercase().next().unwrap_or(c);
        let at = (0..chars.len())
            .find(|&i| low(chars[i]) == x.letter && (i == 0 || !chars[i - 1].is_alphanumeric()))
            .or_else(|| (0..chars.len()).find(|&i| low(chars[i]) == x.letter));
        if let Some(i) = at {
            m.insert(x.label.clone(), (chars[..i].iter().collect(), chars[i].to_string()));
        }
    }
    m
}

pub fn refresh(w: &MainWindow, bar: &[MenuNode]) -> bool {
    let e = entries(w, bar);
    let parts = parts_of(&e, bar);
    let changed = TABLE.with(|t| {
        let mut t = t.borrow_mut();
        t.last = Some(Instant::now());
        t.due = false;
        let changed = t.entries != e;
        t.entries = e;
        t.parts = parts;
        changed
    });
    if changed {
        let g = w.global::<crate::Mn>();
        g.set_gen(g.get_gen() + 1);
    }
    changed
}

pub fn current() -> Vec<Entry> {
    TABLE.with(|t| t.borrow().entries.clone())
}

pub fn schedule(ctl: &crate::Ctl) {
    let wait = TABLE.with(|t| {
        let mut t = t.borrow_mut();
        if t.due {
            return None;
        }
        t.due = true;
        let since = t.last.map_or(Duration::from_secs(1), |l| l.elapsed());
        Some(Duration::from_millis(300).saturating_sub(since).max(Duration::from_millis(40)))
    });
    let Some(wait) = wait else { return };
    let c = ctl.clone();
    slint::Timer::single_shot(wait, move || {
        if let Some(w) = c.win.upgrade() {
            refresh(&w, &c.menu_bar());
        }
    });
}

pub fn pre(label: &str) -> String {
    TABLE.with(|t| t.borrow().parts.get(label).map(|p| p.0.clone()).unwrap_or_default())
}

pub fn letter(label: &str) -> String {
    TABLE.with(|t| t.borrow().parts.get(label).map(|p| p.1.clone()).unwrap_or_default())
}

pub fn find(w: &MainWindow, bar: &[MenuNode], key: &str) -> Option<Entry> {
    refresh(w, bar);
    let k = key.chars().next()?.to_lowercase().next()?;
    if key.chars().count() != 1 {
        return None;
    }
    current().into_iter().find(|e| e.letter == k)
}
