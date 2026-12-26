// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;

use crate::bind::Binding;
use crate::book::Book;
use crate::layout::Device;
use iq_common::hints::InputKind;
use crate::map::CommandMap;

pub const PAGES: [&str; 3] = ["This screen", "Commands", "All help"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelpKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Back,
    Esc,
    Help,
    Tab,
    BackTab,
    PageUp,
    PageDown,
    Home,
    End,
    Char(char),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Handled,
    Close,
    Ignored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Page(usize),
    Device(usize),
    Row(usize),
    Reader,
    ContextTopic,
    Close,
    Scroll(i32),
}

pub fn pad_key(name: &str) -> Option<HelpKey> {
    Some(match name {
        "up" => HelpKey::Up,
        "down" => HelpKey::Down,
        "left" => HelpKey::Left,
        "right" => HelpKey::Right,
        "a" => HelpKey::Enter,
        "b" => HelpKey::Back,
        "lb" => HelpKey::BackTab,
        "rb" => HelpKey::Tab,
        "lt" => HelpKey::PageUp,
        "rt" => HelpKey::PageDown,
        "back" => HelpKey::Help,
        "start" => HelpKey::Esc,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub topic: usize,
    pub depth: usize,
    pub title: String,
    pub kids: bool,
    pub open: bool,
}

#[derive(Clone, Debug)]
pub struct View {
    pub title: String,
    pub page: usize,
    pub ctx_title: String,
    pub ctx_text: String,
    pub ctx_more: String,
    pub devices: Vec<Device>,
    pub device: usize,
    pub map: CommandMap,
    pub rows: Vec<Row>,
    pub cursor: usize,
    pub reading: bool,
    pub topic_title: String,
    pub topic_path: String,
    pub topic_text: String,
    pub scroll: usize,
    pub search: String,
    pub searching: bool,
    pub hint: String,
    pub close: String,
}

#[derive(Clone, Debug)]
pub struct Help {
    pub book: Book,
    pub open: bool,
    page: usize,
    ctx: String,
    bindings: Vec<Binding>,
    devices: Vec<Device>,
    device: usize,
    pad: bool,
    kind: InputKind,
    expanded: BTreeSet<usize>,
    cursor: usize,
    reading: bool,
    scroll: usize,
    history: Vec<(usize, usize)>,
    search: String,
    searching: bool,
    pub legend_cols: usize,
}

impl Help {
    pub fn new(book: Book) -> Help {
        Help {
            book,
            open: false,
            page: 0,
            ctx: String::new(),
            bindings: Vec::new(),
            devices: vec![Device::Keyboard],
            device: 0,
            pad: false,
            kind: InputKind::KeyboardMouse,
            expanded: BTreeSet::new(),
            cursor: 0,
            reading: false,
            scroll: 0,
            history: Vec::new(),
            search: String::new(),
            searching: false,
            legend_cols: 3,
        }
    }

    pub fn open_at(&mut self, ctx: &str, bindings: Vec<Binding>, devices: &[Device], pad: bool) {
        self.open_for(ctx, bindings, devices, InputKind::of_pad(pad));
    }

    pub fn open_for(&mut self, ctx: &str, bindings: Vec<Binding>, devices: &[Device], kind: InputKind) {
        self.open = true;
        self.page = 0;
        self.ctx = ctx.into();
        self.bindings = bindings;
        let mine: Vec<Device> = Device::of_kind(kind).iter().copied().filter(|d| devices.is_empty() || devices.contains(d)).collect();
        self.devices = if mine.is_empty() { vec![Device::of_kind(kind)[0]] } else { mine };
        self.pad = kind.is_pad();
        self.kind = kind;
        self.device = 0;
        self.search.clear();
        self.searching = false;
        self.reading = false;
        self.scroll = 0;
        self.history.clear();
        self.expanded.clear();
        let t = self.ctx_topic().unwrap_or(0);
        self.reveal(t);
    }

    pub fn set_bindings(&mut self, ctx: &str, bindings: Vec<Binding>) {
        self.ctx = ctx.into();
        self.bindings = bindings;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn kind(&self) -> InputKind {
        self.kind
    }

    pub fn context_id(&self) -> &str {
        &self.ctx
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    pub fn set_page(&mut self, p: usize) {
        self.page = p.min(PAGES.len() - 1);
        self.scroll = 0;
    }

    pub fn set_device(&mut self, d: Device) {
        if let Some(k) = self.devices.iter().position(|x| *x == d) {
            self.device = k;
        }
    }

    fn ctx_topic(&self) -> Option<usize> {
        self.book.context(&self.ctx).and_then(|c| self.book.find(&c.topic))
    }

    pub fn reveal(&mut self, t: usize) {
        if t >= self.book.topics.len() {
            return;
        }
        let mut p = self.book.topics[t].parent;
        while let Some(q) = p {
            self.expanded.insert(q);
            p = self.book.topics[q].parent;
        }
        self.search.clear();
        self.searching = false;
        if let Some(i) = self.rows().iter().position(|r| r.topic == t) {
            self.cursor = i;
        }
    }

    pub fn rows(&self) -> Vec<Row> {
        let b = &self.book;
        if !self.search.trim().is_empty() {
            return b
                .search(&self.search)
                .into_iter()
                .map(|k| Row { topic: k, depth: 0, title: b.path(k), kids: false, open: false })
                .collect();
        }
        fn go(h: &Help, k: usize, depth: usize, out: &mut Vec<Row>) {
            let t = &h.book.topics[k];
            let open = h.expanded.contains(&k);
            out.push(Row { topic: k, depth, title: t.title.clone(), kids: !t.children.is_empty(), open });
            if open {
                for &c in &t.children {
                    go(h, c, depth + 1, out);
                }
            }
        }
        let mut out = Vec::new();
        for &r in &b.roots {
            go(self, r, 0, &mut out);
        }
        out
    }

    pub fn current(&self) -> Option<usize> {
        self.rows().get(self.cursor).map(|r| r.topic)
    }

    fn move_cursor(&mut self, to: usize) {
        let n = self.rows().len();
        if n == 0 {
            return;
        }
        let to = to.min(n - 1);
        if to != self.cursor {
            self.cursor = to;
            self.scroll = 0;
        }
    }

    pub fn key(&mut self, k: HelpKey) -> Outcome {
        if !self.open {
            return Outcome::Ignored;
        }
        if self.searching {
            match k {
                HelpKey::Char(c) if !c.is_control() => {
                    self.search.push(c);
                    self.cursor = 0;
                    return Outcome::Handled;
                }
                HelpKey::Back => {
                    if self.search.pop().is_none() {
                        self.searching = false;
                    }
                    self.cursor = 0;
                    return Outcome::Handled;
                }
                HelpKey::Esc => {
                    let t = self.current();
                    self.search.clear();
                    self.searching = false;
                    if let Some(t) = t {
                        self.reveal(t);
                    }
                    return Outcome::Handled;
                }
                HelpKey::Enter => {
                    self.searching = false;
                    if let Some(t) = self.current() {
                        self.reveal(t);
                        self.reading = true;
                    }
                    return Outcome::Handled;
                }
                _ => {}
            }
        }
        match k {
            HelpKey::Esc | HelpKey::Help => return Outcome::Close,
            HelpKey::Tab => {
                self.set_page((self.page + 1) % PAGES.len());
                return Outcome::Handled;
            }
            HelpKey::BackTab => {
                self.set_page((self.page + PAGES.len() - 1) % PAGES.len());
                return Outcome::Handled;
            }
            HelpKey::Char(c @ '1'..='3') => {
                self.set_page(c as usize - '1' as usize);
                return Outcome::Handled;
            }
            _ => {}
        }
        match self.page {
            0 => match k {
                HelpKey::Up => self.scroll = self.scroll.saturating_sub(1),
                HelpKey::Down => self.scroll += 1,
                HelpKey::Enter => {
                    self.click(Click::ContextTopic);
                }
                HelpKey::Right => self.set_page(1),
                HelpKey::Back => return Outcome::Close,
                _ => {}
            },
            1 => match k {
                HelpKey::Left => self.device = (self.device + self.devices.len() - 1) % self.devices.len(),
                HelpKey::Right => self.device = (self.device + 1) % self.devices.len(),
                HelpKey::Up | HelpKey::Down => {
                    let n = self.devices.len();
                    self.device = if k == HelpKey::Up { (self.device + n - 1) % n } else { (self.device + 1) % n };
                }
                HelpKey::Enter => self.set_page(2),
                HelpKey::Back => self.set_page(0),
                _ => {}
            },
            _ => self.tree_key(k),
        }
        Outcome::Handled
    }

    fn tree_key(&mut self, k: HelpKey) {
        let rows = self.rows();
        if self.reading {
            match k {
                HelpKey::Up => self.scroll = self.scroll.saturating_sub(1),
                HelpKey::Down => self.scroll += 1,
                HelpKey::PageUp => self.scroll = self.scroll.saturating_sub(10),
                HelpKey::PageDown => self.scroll += 10,
                HelpKey::Home => self.scroll = 0,
                HelpKey::Back | HelpKey::Left => self.reading = false,
                HelpKey::Char('/') => {
                    self.reading = false;
                    self.searching = true;
                }
                _ => {}
            }
            return;
        }
        let cur = rows.get(self.cursor).cloned();
        match k {
            HelpKey::Up => self.move_cursor(self.cursor.saturating_sub(1)),
            HelpKey::Down => self.move_cursor(self.cursor + 1),
            HelpKey::PageUp => self.move_cursor(self.cursor.saturating_sub(10)),
            HelpKey::PageDown => self.move_cursor(self.cursor + 10),
            HelpKey::Home => self.move_cursor(0),
            HelpKey::End => self.move_cursor(rows.len().saturating_sub(1)),
            HelpKey::Right => {
                if let Some(r) = cur {
                    if r.kids && !r.open {
                        self.expanded.insert(r.topic);
                    } else if r.kids {
                        self.move_cursor(self.cursor + 1);
                    } else {
                        self.reading = true;
                    }
                }
            }
            HelpKey::Left => {
                if let Some(r) = cur {
                    if r.kids && r.open {
                        self.expanded.remove(&r.topic);
                    } else if let Some(p) = self.book.topics[r.topic].parent {
                        self.reveal(p);
                    }
                }
            }
            HelpKey::Enter => {
                if let Some(r) = cur {
                    self.history.push((r.topic, self.page));
                    if r.kids && !r.open {
                        self.expanded.insert(r.topic);
                    } else {
                        self.reading = true;
                    }
                }
            }
            HelpKey::Back => {
                if !self.search.is_empty() {
                    self.search.clear();
                    if let Some(r) = cur {
                        self.reveal(r.topic);
                    }
                } else if let Some((t, _)) = self.history.pop() {
                    if Some(t) == cur.as_ref().map(|r| r.topic) {
                        if self.expanded.contains(&t) && !self.reading {
                            self.expanded.remove(&t);
                        }
                    }
                    self.reveal(t);
                } else {
                    self.set_page(1);
                }
            }
            HelpKey::Char('/') => {
                self.searching = true;
                self.search.clear();
                self.cursor = 0;
            }
            _ => {}
        }
    }

    pub fn click(&mut self, c: Click) -> Outcome {
        match c {
            Click::Close => return Outcome::Close,
            Click::Page(p) => self.set_page(p),
            Click::Device(d) => {
                if d < self.devices.len() {
                    self.device = d;
                }
            }
            Click::Row(i) => {
                let rows = self.rows();
                if let Some(r) = rows.get(i) {
                    self.page = 2;
                    if i == self.cursor && r.kids {
                        if r.open {
                            self.expanded.remove(&r.topic);
                        } else {
                            self.expanded.insert(r.topic);
                        }
                    } else if r.kids && !r.open {
                        self.expanded.insert(r.topic);
                    }
                    if self.cursor != i {
                        self.history.push((rows[self.cursor.min(rows.len() - 1)].topic, 2));
                    }
                    self.cursor = i;
                    self.scroll = 0;
                    self.reading = false;
                }
            }
            Click::Reader => self.reading = true,
            Click::ContextTopic => {
                if let Some(t) = self.ctx_topic() {
                    self.page = 2;
                    self.reveal(t);
                    self.history.push((t, 0));
                    self.reading = true;
                    self.scroll = 0;
                }
            }
            Click::Scroll(d) => self.scroll = (self.scroll as i64 + d as i64).max(0) as usize,
        }
        Outcome::Handled
    }

    pub fn hint(&self) -> String {
        let pad = self.pad;
        match (self.page, pad) {
            (_, _) if self.searching => "Type to search    Enter  read    Backspace  delete    Esc  stop searching".into(),
            (0, false) => "Enter  read more    Tab  next page    1 2 3  pages    Up/Down  scroll    Esc or F1  close".into(),
            (0, true) => "A  read more    RB / LB  next / previous page    D-pad  scroll    B or Back  close".into(),
            (1, false) if self.devices.len() > 1 => "Left/Right  device    Tab  next page    1 2 3  pages    Esc or F1  close".into(),
            (1, false) => "Tab  next page    1 2 3  pages    Esc or F1  close".into(),
            (1, true) if self.devices.len() > 1 => "D-pad left/right  device    RB / LB  pages    B  back    Back  close".into(),
            (1, true) => "RB / LB  pages    B  back    Back  close".into(),
            (_, false) if self.reading => "Up/Down  scroll    Backspace or Left  back to the list    /  search    Esc  close".into(),
            (_, true) if self.reading => "D-pad  scroll    B  back to the list    Back  close".into(),
            (_, false) => "Up/Down  choose    Right  open    Left  close or up    Enter  read    Backspace  back    /  search    Esc  close".into(),
            (_, true) => "D-pad  choose, open, close    A  read    B  back    RB / LB  pages    Back  close".into(),
        }
    }

    pub fn map(&self) -> CommandMap {
        let d = self.devices.get(self.device).copied().unwrap_or(Device::Keyboard);
        {
            let n = self.bindings.iter().filter(|b| b.device == d).count();
            let cols = if n > 36 { self.legend_cols.max(4) } else { self.legend_cols };
            CommandMap::build(d, &self.bindings, if d == Device::Keyboard { cols } else { 1 })
        }
    }

    pub fn view(&self) -> View {
        let b = &self.book;
        let rows = self.rows();
        let cursor = self.cursor.min(rows.len().saturating_sub(1));
        let cur = rows.get(cursor).map(|r| r.topic);
        let ctx = b.context(&self.ctx);
        View {
            title: format!("Help: {}", b.title),
            page: self.page,
            ctx_title: ctx.map(|c| c.title.clone()).unwrap_or_else(|| "This screen".into()),
            ctx_text: ctx.map(|c| c.text.clone()).unwrap_or_default(),
            ctx_more: self.ctx_topic().map(|t| b.path(t)).unwrap_or_default(),
            devices: self.devices.clone(),
            device: self.device,
            map: self.map(),
            rows,
            cursor,
            reading: self.reading,
            topic_title: cur.map(|t| b.topics[t].title.clone()).unwrap_or_default(),
            topic_path: cur.map(|t| b.path(t)).unwrap_or_default(),
            topic_text: cur.map(|t| topic_text(b, t)).unwrap_or_default(),
            scroll: self.scroll,
            search: self.search.clone(),
            searching: self.searching,
            hint: self.hint(),
            close: if self.pad { "Close (Back)" } else { "Close (Esc)" }.into(),
        }
    }
}

pub fn topic_text(b: &Book, t: usize) -> String {
    let tp = &b.topics[t];
    let mut s = tp.body.clone();
    if !tp.children.is_empty() {
        if !s.is_empty() {
            s.push_str("\n\n");
        }
        s.push_str("In this part:");
        for &c in &tp.children {
            s.push_str(&format!("\n\u{2022} {}", b.topics[c].title));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn help() -> Help {
        let b = Book::parse(
            "% T\n# rules | Rules\nR.\n## rules.a | A\nA.\n## rules.b | B\nB.\n# howto | How to play\nH.\n### x | bad\n",
        );
        assert!(b.is_err(), "a level-3 under a level-1 is refused");
        let b = Book::parse("% T\n# rules | Rules\nR.\n## rules.a | A\nA.\n## rules.b | B\nB.\n# howto | How to play\nH.\n@context c | C -> rules.b\nOn C.\n").unwrap();
        Help::new(b)
    }

    #[test]
    fn opens_on_the_context_and_walks_the_tree() {
        let mut h = help();
        h.open_at("c", vec![Binding::key("F1", "help")], &[Device::Keyboard, Device::Mouse, Device::Pad], false);
        let v = h.view();
        assert_eq!((v.page, v.ctx_title.as_str(), v.ctx_text.as_str()), (0, "C", "On C."));
        assert_eq!(v.topic_title, "B", "the tree opens at the context's topic");
        assert_eq!(h.key(HelpKey::Tab), Outcome::Handled);
        assert_eq!(h.view().page, 1);
        h.key(HelpKey::Right);
        assert_eq!(h.view().device, 1);
        h.key(HelpKey::Char('3'));
        h.key(HelpKey::Up);
        assert_eq!(h.view().topic_title, "A");
        h.key(HelpKey::Left);
        assert_eq!(h.view().topic_title, "Rules");
        h.key(HelpKey::Left);
        assert_eq!(h.rows().len(), 2);
        h.key(HelpKey::Enter);
        assert_eq!(h.rows().len(), 4);
        h.key(HelpKey::Down);
        h.key(HelpKey::Enter);
        assert!(h.view().reading);
        h.key(HelpKey::Back);
        assert!(!h.view().reading);
        h.key(HelpKey::Char('/'));
        for c in "how".chars() {
            h.key(HelpKey::Char(c));
        }
        assert_eq!(h.rows().len(), 1);
        h.key(HelpKey::Enter);
        assert_eq!(h.view().topic_title, "How to play");
        assert_eq!(h.key(HelpKey::Esc), Outcome::Close);
    }

    #[test]
    fn the_command_map_shows_only_the_players_controller() {
        use iq_common::hints::terms;
        let binds = vec![Binding::key("F1", "help"), Binding::key("Enter", "play"), Binding::mouse("Left", "play"), Binding::pad("A", "play"), Binding::pad("Back", "help"), Binding::wheel("Paddle right", "shift up")];
        let all = [Device::Keyboard, Device::Mouse, Device::Pad, Device::Wheel];
        let mut h = help();
        for (kind, want) in [
            (InputKind::KeyboardMouse, vec![Device::Keyboard, Device::Mouse]),
            (InputKind::Pad, vec![Device::Pad]),
            (InputKind::Wheel, vec![Device::Wheel, Device::Keyboard]),
            (InputKind::Joystick, vec![Device::Keyboard]),
        ] {
            h.open_for("c", binds.clone(), &all, kind);
            h.set_page(1);
            let v = h.view();
            assert_eq!(v.devices, want, "{kind:?}");
            for d in 0..v.devices.len() {
                h.click(Click::Device(d));
                let m = h.view().map;
                let text: String = m.legend.iter().map(|r| format!("{}  {}\n", r.keys, r.action)).chain(m.callouts.iter().map(|c| c.text.clone() + "\n")).collect();
                if kind != InputKind::KeyboardMouse || m.device != Device::Mouse {
                    terms::assert_for(kind, "the command map", &text);
                }
            }
            terms::assert_for(kind, "the help's own keys", &h.hint());
        }
        h.open_at("c", binds.clone(), &all, true);
        assert_eq!(h.view().devices, vec![Device::Pad], "the old call: a pad player sees the pad only");
        h.open_at("c", binds, &all, false);
        assert_eq!(h.view().devices, vec![Device::Keyboard, Device::Mouse]);
    }
}
