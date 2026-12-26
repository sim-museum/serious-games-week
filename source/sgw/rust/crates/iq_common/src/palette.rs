// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const KEYS: [&str; 2] = ["Ctrl+K", "Ctrl+Shift+P"];

pub fn clean(text: &str) -> String {
    let t = text.replace("&&", "\0").replace('&', "").replace('\0', "&");
    t.trim_end_matches(['.', '…']).trim().to_string()
}

pub fn mnemonic_parts(text: &str) -> (String, String, String) {
    let mut out: Vec<char> = vec![];
    let mut at: Option<usize> = None;
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        if c == '&' {
            if it.peek() == Some(&'&') {
                it.next();
                out.push('&');
            } else if at.is_none() {
                at = Some(out.len());
            }
            continue;
        }
        out.push(c);
    }
    let shown: String = out.iter().collect::<String>().trim_end_matches(['.', '\u{2026}']).trim().to_string();
    let chars: Vec<char> = shown.chars().collect();
    match at.filter(|&i| i < chars.len()) {
        Some(i) => (chars[..i].iter().collect(), chars[i].to_string(), chars[i + 1..].iter().collect()),
        None => (shown, String::new(), String::new()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub id: usize,
    pub name: String,
    pub where_: String,
    pub key: String,
    pub enabled: bool,
    pub checked: Option<bool>,
    pub own: bool,
}

impl Command {
    pub fn new(id: usize, name: &str) -> Self {
        Command {
            id,
            name: name.to_string(),
            where_: String::new(),
            key: String::new(),
            enabled: true,
            checked: None,
            own: false,
        }
    }
    pub fn key(mut self, key: &str) -> Self {
        self.key = key.to_string();
        self
    }
    pub fn menu(mut self, where_: &str) -> Self {
        self.where_ = where_.to_string();
        self
    }
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
    pub fn checkable(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn label(&self) -> String {
        match self.checked {
            Some(true) => format!("✓ {}", self.name),
            Some(false) => format!("    {}", self.name),
            None => self.name.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MenuNode {
    pub id: usize,
    pub text: String,
    pub separator: bool,
    pub submenu: Option<Vec<MenuNode>>,
    pub key: String,
    pub enabled: bool,
    pub checked: Option<bool>,
}

impl MenuNode {
    pub fn item(id: usize, text: &str, key: &str) -> Self {
        MenuNode { id, text: text.to_string(), key: key.to_string(), enabled: true, ..Default::default() }
    }
    pub fn menu(text: &str, items: Vec<MenuNode>) -> Self {
        MenuNode { text: text.to_string(), submenu: Some(items), enabled: true, ..Default::default() }
    }
    pub fn sep() -> Self {
        MenuNode { separator: true, enabled: true, ..Default::default() }
    }
}

pub fn menu_commands(bar: &[MenuNode]) -> Vec<Command> {
    fn walk(nodes: &[MenuNode], where_: &str, out: &mut Vec<Command>) {
        for a in nodes {
            if a.separator {
                continue;
            }
            if let Some(sub) = &a.submenu {
                let path = if where_.is_empty() {
                    clean(&a.text)
                } else {
                    format!("{where_} › {}", clean(&a.text))
                };
                walk(sub, &path, out);
            } else if !a.text.is_empty() {
                out.push(Command {
                    id: a.id,
                    name: clean(&a.text),
                    where_: where_.to_string(),
                    key: a.key.clone(),
                    enabled: a.enabled,
                    checked: a.checked,
                    own: false,
                });
            }
        }
    }
    let mut out = Vec::new();
    walk(bar, "", &mut out);
    out
}

pub fn entries(own: Vec<Command>, menus: Vec<Command>) -> Vec<Command> {
    let mut out: Vec<Command> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for mut c in own {
        c.own = true;
        seen.push(c.name.to_lowercase());
        out.push(c);
    }
    for m in menus {
        if m.where_.is_empty() && seen.contains(&m.name.to_lowercase()) {
            continue;
        }
        out.push(m);
    }
    out
}

pub fn matches(c: &Command, query: &str) -> bool {
    let hay = format!("{} {} {}", c.name, c.where_, c.key).to_lowercase();
    query.to_lowercase().split_whitespace().all(|t| hay.contains(t))
}

pub fn popup_size(w: i32, h: i32) -> (i32, i32) {
    ((((w as f64) * 0.6) as i32).clamp(560, 900).max(560).min(900), (((h as f64) * 0.7) as i32).clamp(360, 620))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteKey {
    Up,
    Down,
    PageUp,
    PageDown,
    Enter,
    Escape,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteEvent {
    None,
    Run(usize),
    Close,
}

#[derive(Clone, Debug, Default)]
pub struct Palette {
    all: Vec<Command>,
    query: String,
    shown: Vec<usize>,
    sel: Option<usize>,
}

impl Palette {
    pub fn new(all: Vec<Command>) -> Self {
        let mut p = Palette { all, ..Default::default() };
        p.set_query("");
        p
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.shown = (0..self.all.len())
            .filter(|&i| query.is_empty() || matches(&self.all[i], query))
            .collect();
        self.sel = self.shown.iter().position(|&i| self.all[i].enabled);
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn rows(&self) -> Vec<&Command> {
        self.shown.iter().map(|&i| &self.all[i]).collect()
    }

    pub fn len(&self) -> usize {
        self.shown.len()
    }

    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    pub fn selected(&self) -> Option<usize> {
        self.sel
    }

    pub fn select(&mut self, row: usize) {
        if row < self.shown.len() {
            self.sel = Some(row);
        }
    }

    pub fn move_by(&mut self, step: i32) {
        let n = self.shown.len() as i32;
        if n == 0 {
            return;
        }
        let idx = self.sel.map_or(-1, |s| s as i32);
        self.sel = Some((idx + step).clamp(0, n - 1) as usize);
    }

    pub fn runnable(&self) -> Option<&Command> {
        let c = &self.all[self.shown[self.sel?]];
        c.enabled.then_some(c)
    }

    pub fn handle_key(&mut self, key: PaletteKey) -> PaletteEvent {
        match key {
            PaletteKey::Down => self.move_by(1),
            PaletteKey::Up => self.move_by(-1),
            PaletteKey::PageDown => self.move_by(8),
            PaletteKey::PageUp => self.move_by(-8),
            PaletteKey::Escape => return PaletteEvent::Close,
            PaletteKey::Enter => {
                return match self.runnable() {
                    Some(c) => PaletteEvent::Run(c.id),
                    None => PaletteEvent::None,
                };
            }
        }
        PaletteEvent::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Command> {
        let own = vec![Command::new(100, "Compare hands").key("Ctrl+M"), Command::new(101, "Score").disabled()];
        let bar = vec![
            MenuNode::menu(
                "&Game",
                vec![
                    MenuNode::item(1, "&New deal...", "Ctrl+N"),
                    MenuNode::sep(),
                    MenuNode::menu("&Options", vec![MenuNode::item(2, "Double dummy\u{2026}", "")]),
                ],
            ),
            MenuNode::menu(
                "View",
                vec![
                    MenuNode {
                        checked: Some(true),
                        ..MenuNode::item(3, "Show &hints", "F5")
                    },
                    MenuNode { enabled: false, ..MenuNode::item(4, "Score", "") },
                ],
            ),
            MenuNode::item(5, "compare HANDS", ""),
            MenuNode::item(6, "", "Ctrl+Z"),
        ];
        entries(own, menu_commands(&bar))
    }

    #[test]
    fn clean_strips_mnemonics_and_dots() {
        assert_eq!(clean("&New deal..."), "New deal");
        assert_eq!(clean("Fish && &Chips\u{2026}"), "Fish & Chips");
        assert_eq!(clean("  Open ... "), "Open ...");
        assert_eq!(clean("  Open ..."), "Open");
        assert_eq!(clean("Open. ."), "Open.");
        assert_eq!(clean(""), "");
    }

    #[test]
    fn menus_flatten_with_paths() {
        let all = sample();
        let names: Vec<_> = all.iter().map(|c| (c.name.as_str(), c.where_.as_str())).collect();
        assert_eq!(
            names,
            vec![
                ("Compare hands", ""),
                ("Score", ""),
                ("New deal", "Game"),
                ("Double dummy", "Game › Options"),
                ("Show hints", "View"),
                ("Score", "View"),
            ]
        );
        assert!(all[0].own && !all[2].own);
    }

    #[test]
    fn matching_is_all_tokens_case_insensitive() {
        let all = sample();
        assert!(matches(&all[2], "deal"));
        assert!(matches(&all[2], "GAME deal"));
        assert!(matches(&all[2], "ctrl+n"));
        assert!(matches(&all[2], "  "));
        assert!(!matches(&all[2], "deal view"));
        assert!(!matches(&all[3], "options dd"));
        assert!(matches(&all[3], "options dummy"));
    }

    #[test]
    fn labels_show_ticks() {
        let all = sample();
        assert_eq!(all[4].label(), "✓ Show hints");
        assert_eq!(Command::new(0, "x").checkable(false).label(), "    x");
        assert_eq!(all[2].label(), "New deal");
    }

    #[test]
    fn filter_keeps_order_and_selects_first_enabled() {
        let mut p = Palette::new(sample());
        assert_eq!(p.len(), 6);
        assert_eq!(p.selected(), Some(0));
        p.set_query("score");
        assert_eq!(p.rows().iter().map(|c| c.where_.as_str()).collect::<Vec<_>>(), vec!["", "View"]);
        assert_eq!(p.selected(), None);
        assert_eq!(p.handle_key(PaletteKey::Enter), PaletteEvent::None);
        p.set_query("zzz");
        assert!(p.is_empty() && p.selected().is_none());
        p.move_by(1);
        assert_eq!(p.selected(), None);
    }

    #[test]
    fn navigation_clamps_and_enter_runs() {
        let mut p = Palette::new(sample());
        assert_eq!(p.handle_key(PaletteKey::Up), PaletteEvent::None);
        assert_eq!(p.selected(), Some(0));
        p.handle_key(PaletteKey::Down);
        assert_eq!(p.selected(), Some(1));
        assert_eq!(p.handle_key(PaletteKey::Enter), PaletteEvent::None);
        p.handle_key(PaletteKey::Down);
        assert_eq!(p.handle_key(PaletteKey::Enter), PaletteEvent::Run(1));
        p.handle_key(PaletteKey::PageDown);
        assert_eq!(p.selected(), Some(5));
        p.handle_key(PaletteKey::PageUp);
        assert_eq!(p.selected(), Some(0));
        assert_eq!(p.handle_key(PaletteKey::Escape), PaletteEvent::Close);
    }

    #[test]
    fn popup_size_as_python() {
        assert_eq!(popup_size(800, 600), (560, 420));
        assert_eq!(popup_size(1600, 1200), (900, 620));
        assert_eq!(popup_size(300, 200), (560, 360));
    }
}
