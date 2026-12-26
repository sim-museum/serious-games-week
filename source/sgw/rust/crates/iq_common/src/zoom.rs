// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn right(&self) -> i32 {
        self.x + self.w - 1
    }
    pub fn bottom(&self) -> i32 {
        self.y + self.h - 1
    }
    pub fn center(&self) -> (i32, i32) {
        (
            ((self.x as i64 + self.right() as i64) / 2) as i32,
            ((self.y as i64 + self.bottom() as i64) / 2) as i32,
        )
    }
    pub fn area(&self) -> i64 {
        self.w.max(0) as i64 * self.h.max(0) as i64
    }
    pub fn intersected(&self, o: &Rect) -> Rect {
        let x1 = self.x.max(o.x);
        let y1 = self.y.max(o.y);
        let x2 = (self.x + self.w).min(o.x + o.w);
        let y2 = (self.y + self.h).min(o.y + o.h);
        Rect::new(x1, y1, (x2 - x1).max(0), (y2 - y1).max(0))
    }
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pane {
    pub id: String,
    pub rect: Rect,
    pub visible: bool,
    pub children: Vec<Pane>,
}

impl Pane {
    pub fn new(id: &str, x: i32, y: i32, w: i32, h: i32) -> Self {
        Pane { id: id.to_string(), rect: Rect::new(x, y, w, h), visible: true, children: Vec::new() }
    }
    pub fn child(mut self, c: Pane) -> Self {
        self.children.push(c);
        self
    }
    pub fn hidden(mut self) -> Self {
        self.visible = false;
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct Screen {
    pub width: i32,
    pub height: i32,
    pub panes: Vec<Pane>,
    pub cells: Option<BTreeMap<u8, String>>,
    pub has_flip: bool,
    pub typing: bool,
}

impl Screen {
    pub fn new(width: i32, height: i32) -> Self {
        Screen { width, height, ..Default::default() }
    }
    pub fn pane(mut self, p: Pane) -> Self {
        self.panes.push(p);
        self
    }
    pub fn with_cells(mut self, cells: &[(u8, &str)]) -> Self {
        self.cells = Some(cells.iter().map(|(d, id)| (*d, id.to_string())).collect());
        self
    }
    pub fn window(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }
    pub fn find(&self, id: &str) -> Option<&Pane> {
        fn go<'a>(ps: &'a [Pane], id: &str) -> Option<&'a Pane> {
            for p in ps {
                if !p.visible {
                    continue;
                }
                if p.id == id {
                    return Some(p);
                }
                if let Some(f) = go(&p.children, id) {
                    return Some(f);
                }
            }
            None
        }
        go(&self.panes, id)
    }
}

pub const MIN_KID: f64 = 0.012;
pub const MIN_COVER: f64 = 0.12;
pub const PANEL_MAX: f64 = 0.55;
pub const WRAPPER: f64 = 0.85;
pub const TILE: f64 = 0.20;
pub const MIN_GAIN: f64 = 1.3;
pub const HOME_GAIN: f64 = 1.08;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub pane: Option<String>,
    pub rect: Rect,
    pub whole: bool,
}

pub fn digit_of_cell(col: usize, row: usize) -> u8 {
    ((2 - row) * 3 + col + 1) as u8
}

pub fn cell_of_digit(d: u8) -> Option<(usize, usize)> {
    if !(1..=9).contains(&d) {
        return None;
    }
    let i = (d - 1) as usize;
    Some((i % 3, 2 - i / 3))
}

type Kid<'a> = (&'a Pane, Rect);

fn kids(full: Rect, children: &[Pane], clip: Rect) -> Vec<Kid<'_>> {
    let floor = MIN_KID * full.w as f64 * full.h as f64;
    children
        .iter()
        .filter(|c| c.visible)
        .filter_map(|c| {
            let r = c.rect.intersected(&clip);
            (r.area() as f64 >= floor && r.w.min(r.h) >= 20).then_some((c, r))
        })
        .collect()
}

fn choose<'a>(ks: &[Kid<'a>], cell: Rect) -> Option<Kid<'a>> {
    let mut best: Option<Kid<'a>> = None;
    let mut best_score = 0.0;
    let floor = MIN_COVER * cell.area() as f64;
    for (i, (w, r)) in ks.iter().enumerate() {
        let part = r.intersected(&cell);
        let mut cover = part.area();
        for (_w2, r2) in &ks[i + 1..] {
            cover -= part.intersected(r2).area();
        }
        if cover as f64 <= floor {
            continue;
        }
        let score = cover as f64 * (cover as f64 / r.area().max(1) as f64);
        if score > best_score {
            best = Some((w, *r));
            best_score = score;
        }
    }
    best
}

fn gain(full: Rect, r: Rect) -> f64 {
    (full.w as f64 / r.w.max(1) as f64).min(full.h as f64 / r.h.max(1) as f64)
}

fn home_cell(full: Rect, r: Rect) -> (usize, usize) {
    let (cx, cy) = r.center();
    let f = |c: i32, n: i32| ((3.0 * c as f64 / n.max(1) as f64) as i64).clamp(0, 2) as usize;
    (f(cx, full.w), f(cy, full.h))
}

fn whole_ok(full: Rect, r: Rect, col: usize, row: usize) -> bool {
    let g = gain(full, r);
    g >= MIN_GAIN || (g >= HOME_GAIN && home_cell(full, r) == (col, row))
}

pub fn pick(screen: &Screen, col: usize, row: usize) -> Source {
    let full = screen.window();
    let total = full.area() as f64;
    if total <= 0.0 {
        return Source { pane: None, rect: full, whole: false };
    }
    let (cw, ch) = (full.w as f64 / 3.0, full.h as f64 / 3.0);
    let cell = Rect::new((col as f64 * cw) as i32, (row as f64 * ch) as i32, cw as i32, ch as i32);
    let mut node: Option<&Pane> = None;
    let mut nrect = full;
    loop {
        let children: &[Pane] = node.map_or(&screen.panes[..], |p| &p.children[..]);
        let ks = kids(full, children, nrect);
        let got = if ks.is_empty() { None } else { choose(&ks, cell) };
        let Some((w, r)) = got else { break };
        if node.is_some()
            && nrect.area() as f64 <= PANEL_MAX * total
            && r.area() as f64 >= WRAPPER * nrect.area() as f64
            && kids(full, &w.children, r).is_empty()
        {
            break;
        }
        if (r.area() as f64) < WRAPPER * nrect.area() as f64 && nrect.area() as f64 <= PANEL_MAX * total {
            let tiles = ks.iter().filter(|(_, kr)| kr.area() as f64 >= TILE * nrect.area() as f64).count();
            if tiles < 2 && whole_ok(full, nrect, col, row) {
                break;
            }
        }
        node = Some(w);
        nrect = r;
    }
    if let Some(p) = node {
        if nrect.area() as f64 <= PANEL_MAX * total
            && (whole_ok(full, nrect, col, row)
                || (nrect.w.min(nrect.h) as f64) < 0.25 * full.w.min(full.h) as f64)
        {
            return Source { pane: Some(p.id.clone()), rect: nrect, whole: true };
        }
    }
    let rw = (nrect.w as f64).min(full.w as f64 / 2.0);
    let rh = (nrect.h as f64).min(full.h as f64 / 2.0);
    let (ccx, ccy) = cell.center();
    let cx = (ccx as f64).max(nrect.x as f64 + rw / 2.0).min(nrect.right() as f64 - rw / 2.0);
    let cy = (ccy as f64).max(nrect.y as f64 + rh / 2.0).min(nrect.bottom() as f64 - rh / 2.0);
    Source {
        pane: node.map(|p| p.id.clone()),
        rect: Rect::new((cx - rw / 2.0) as i32, (cy - rh / 2.0) as i32, rw as i32, rh as i32),
        whole: false,
    }
}

pub fn board_pane(screen: &Screen, digit: u8) -> Option<&Pane> {
    let id = screen.cells.as_ref()?.get(&digit)?;
    screen.find(id)
}

pub fn fit(src: Rect, avail_w: f64, avail_h: f64, caption_h: f64) -> (f64, f64, f64) {
    let ah = avail_h - caption_h;
    let k = (avail_w / src.w.max(1) as f64).min(ah / src.h.max(1) as f64) * 0.97;
    (k, (avail_w - src.w as f64 * k) / 2.0, caption_h + (ah - src.h as f64 * k) / 2.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Home,
    Up,
    PageUp,
    Left,
    Clear,
    Right,
    End,
    Down,
    PageDown,
    Insert,
    Enter,
    Escape,
    F(u8),
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyInput {
    pub key: Key,
    pub keypad: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub shift: bool,
    pub auto_repeat: bool,
}

impl KeyInput {
    pub fn plain(key: Key) -> Self {
        KeyInput { key, keypad: false, ctrl: false, alt: false, meta: false, shift: false, auto_repeat: false }
    }
    pub fn pad(key: Key) -> Self {
        KeyInput { keypad: true, ..Self::plain(key) }
    }
    fn any_modifier(&self) -> bool {
        self.ctrl || self.alt || self.meta || self.shift
    }
}

fn pad_cell(key: Key) -> Option<(usize, usize)> {
    let d = match key {
        Key::Digit(d @ 1..=9) => d,
        Key::Home => 7,
        Key::Up => 8,
        Key::PageUp => 9,
        Key::Left => 4,
        Key::Clear => 5,
        Key::Right => 6,
        Key::End => 1,
        Key::Down => 2,
        Key::PageDown => 3,
        _ => return None,
    };
    cell_of_digit(d)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoomView {
    pub digit: u8,
    pub source: Source,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Show(ZoomView),
    Restore,
    Flip { follow: Option<u8> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub consumed: bool,
    pub effect: Effect,
}

impl Outcome {
    fn pass() -> Self {
        Outcome { consumed: false, effect: Effect::None }
    }
    fn took(effect: Effect) -> Self {
        Outcome { consumed: true, effect }
    }
}

#[derive(Clone, Debug, Default)]
pub struct NumpadZoom {
    pub function_keys: bool,
    current: Option<ZoomView>,
}

impl NumpadZoom {
    pub fn new(function_keys: bool) -> Self {
        NumpadZoom { function_keys, current: None }
    }

    pub fn current(&self) -> Option<&ZoomView> {
        self.current.as_ref()
    }

    pub fn is_zoomed(&self) -> bool {
        self.current.is_some()
    }

    pub fn zoom(&mut self, screen: &Screen, col: usize, row: usize) -> Effect {
        let digit = digit_of_cell(col, row);
        if let Some(old) = self.current.take() {
            if old.digit == digit {
                return Effect::Restore;
            }
        }
        let source = match board_pane(screen, digit) {
            Some(p) => Source { pane: Some(p.id.clone()), rect: p.rect, whole: true },
            None => pick(screen, col, row),
        };
        if source.pane.is_none() && source.rect == screen.window() {
            return Effect::Restore;
        }
        let v = ZoomView { digit, source };
        self.current = Some(v.clone());
        Effect::Show(v)
    }

    pub fn zoom_digit(&mut self, screen: &Screen, d: u8) -> Effect {
        self.current = None;
        match cell_of_digit(d) {
            Some((c, r)) => self.zoom(screen, c, r),
            None => Effect::None,
        }
    }

    pub fn relayout(&mut self, screen: &Screen) -> Effect {
        match self.current.take() {
            None => Effect::None,
            Some(v) => self.zoom_digit(screen, v.digit),
        }
    }

    pub fn restore(&mut self) -> bool {
        self.current.take().is_some()
    }

    pub fn flip(&mut self, screen: &Screen) -> Outcome {
        if !screen.has_flip {
            return Outcome::pass();
        }
        let digit = self.current.take().map(|v| v.digit);
        Outcome::took(Effect::Flip { follow: digit })
    }

    pub fn caption(&self, screen: &Screen) -> String {
        let d = self.current.as_ref().map_or(0, |v| v.digit);
        let fk = self.function_keys;
        let mut t = format!("Zoom: numpad {d}{}", if fk { format!(" / F{d}") } else { String::new() });
        t.push_str("     same key, Esc or numpad Enter = normal view     other keys = other panes");
        if screen.has_flip {
            t.push_str(&format!("     numpad 0{} = other board", if fk { " / F10" } else { "" }));
        }
        t
    }

    pub fn handle_key(&mut self, screen: &Screen, k: KeyInput) -> Outcome {
        let zoomed = self.is_zoomed();
        if self.function_keys && !k.any_modifier() {
            if let Key::F(n) = k.key {
                if n == 10 {
                    if k.auto_repeat {
                        return Outcome::took(Effect::None);
                    }
                    return self.flip(screen);
                }
                if (1..=9).contains(&n) {
                    if k.auto_repeat {
                        return Outcome::took(Effect::None);
                    }
                    let (c, r) = cell_of_digit(n).unwrap();
                    return Outcome::took(self.zoom(screen, c, r));
                }
            }
        }
        if zoomed && k.key == Key::Escape {
            self.current = None;
            return Outcome::took(Effect::Restore);
        }
        if !k.keypad {
            return Outcome::pass();
        }
        if k.key == Key::Enter {
            if zoomed {
                self.current = None;
                return Outcome::took(Effect::Restore);
            }
            return Outcome::pass();
        }
        if matches!(k.key, Key::Digit(0) | Key::Insert) && !(k.ctrl || k.alt) {
            if !zoomed && screen.typing {
                return Outcome::pass();
            }
            if k.auto_repeat {
                return if screen.has_flip { Outcome::took(Effect::None) } else { Outcome::pass() };
            }
            return self.flip(screen);
        }
        let Some((c, r)) = pad_cell(k.key) else { return Outcome::pass() };
        if k.ctrl || k.alt || k.meta {
            return Outcome::pass();
        }
        if !zoomed && screen.typing {
            return Outcome::pass();
        }
        if k.auto_repeat {
            return Outcome::took(Effect::None);
        }
        Outcome::took(self.zoom(screen, c, r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side_by_side() -> Screen {
        Screen::new(1000, 600)
            .pane(Pane::new("left", 0, 100, 500, 400))
            .pane(Pane::new("right", 500, 100, 500, 400))
    }

    fn shown(o: Outcome) -> ZoomView {
        match o.effect {
            Effect::Show(v) => v,
            e => panic!("expected Show, got {e:?}"),
        }
    }

    #[test]
    fn digit_cell_roundtrip() {
        for d in 1..=9u8 {
            let (c, r) = cell_of_digit(d).unwrap();
            assert_eq!(digit_of_cell(c, r), d);
        }
        assert_eq!(cell_of_digit(7), Some((0, 0)));
        assert_eq!(cell_of_digit(3), Some((2, 2)));
        assert_eq!(cell_of_digit(0), None);
    }

    #[test]
    fn two_panels_left_on_4_right_on_6() {
        let s = side_by_side();
        let l = pick(&s, 0, 1);
        assert_eq!((l.pane.as_deref(), l.whole, l.rect), (Some("left"), true, Rect::new(0, 100, 500, 400)));
        let r = pick(&s, 2, 1);
        assert_eq!((r.pane.as_deref(), r.whole), (Some("right"), true));
    }

    #[test]
    fn stacked_column_gives_each_panel() {
        let col = Pane::new("col", 400, 0, 400, 900)
            .child(Pane::new("p1", 400, 0, 400, 300))
            .child(Pane::new("p2", 400, 300, 400, 300))
            .child(Pane::new("p3", 400, 600, 400, 300));
        let s = Screen::new(1200, 900).pane(col);
        for (cell, id) in [((1, 0), "p1"), ((1, 1), "p2"), ((1, 2), "p3")] {
            let p = pick(&s, cell.0, cell.1);
            assert_eq!(p.pane.as_deref(), Some(id), "cell {cell:?}");
            assert!(p.whole);
        }
        let s = Screen::new(1200, 900)
            .pane(Pane::new("p1", 400, 0, 400, 300))
            .pane(Pane::new("p2", 400, 300, 400, 300))
            .pane(Pane::new("p3", 400, 600, 400, 300));
        assert_eq!(pick(&s, 1, 2).pane.as_deref(), Some("p3"));
    }

    #[test]
    fn one_big_canvas_gives_a_region() {
        let s = Screen::new(900, 600).pane(Pane::new("canvas", 0, 0, 900, 600));
        let r = pick(&s, 2, 0);
        assert_eq!(r.pane.as_deref(), Some("canvas"));
        assert!(!r.whole);
        assert_eq!(r.rect, Rect::new(449, 0, 450, 300));
        assert_eq!(pick(&s, 0, 2).rect, Rect::new(0, 299, 450, 300));
        assert_eq!(pick(&s, 1, 1).rect, Rect::new(224, 149, 450, 300));
        let b = pick(&Screen::new(900, 600), 1, 1);
        assert_eq!((b.pane, b.rect), (None, Rect::new(224, 149, 450, 300)));
    }

    #[test]
    fn tall_halves_show_a_region_not_the_whole() {
        let s = Screen::new(900, 600).pane(Pane::new("l", 0, 0, 450, 600)).pane(Pane::new("r", 450, 0, 450, 600));
        let p = pick(&s, 0, 1);
        assert!(!p.whole);
        assert_eq!(p.pane.as_deref(), Some("l"));
        assert_eq!(p.rect, Rect::new(-1, 149, 450, 300));
    }

    #[test]
    fn small_panel_is_shown_whole_and_dust_is_ignored() {
        let s = Screen::new(1000, 800).pane(Pane::new("btn", 100, 80, 200, 60));
        let p = pick(&s, 0, 0);
        assert_eq!((p.pane.as_deref(), p.whole), (Some("btn"), true));
        let s = Screen::new(1000, 800).pane(Pane::new("dot", 100, 80, 15, 15));
        assert_eq!(pick(&s, 0, 0).pane, None);
    }

    #[test]
    fn later_sibling_hides_the_one_below() {
        let s = Screen::new(1000, 800)
            .pane(Pane::new("table", 0, 0, 1000, 800))
            .pane(Pane::new("box", 20, 560, 260, 200));
        let p = pick(&s, 0, 2);
        assert_eq!(p.pane.as_deref(), Some("box"));
        assert!(p.whole);
    }

    #[test]
    fn cells_map_wins_and_hidden_pane_is_ignored() {
        let s = side_by_side().with_cells(&[(4, "right"), (5, "ghost")]);
        assert_eq!(board_pane(&s, 4).unwrap().id, "right");
        assert!(board_pane(&s, 5).is_none());
        assert!(board_pane(&s, 6).is_none());
        let mut z = NumpadZoom::new(false);
        assert_eq!(pick(&s, 0, 1).pane.as_deref(), Some("left"));
        let v = shown(z.handle_key(&s, KeyInput::pad(Key::Digit(4))));
        assert_eq!(v.source.pane.as_deref(), Some("right"));
        let v = shown(z.handle_key(&s, KeyInput::pad(Key::Digit(6))));
        assert_eq!(v.source.pane.as_deref(), Some("right"));
        let s2 = Screen::new(1000, 600)
            .pane(Pane::new("a", 0, 100, 500, 400).hidden())
            .with_cells(&[(4, "a")]);
        assert!(board_pane(&s2, 4).is_none());
    }

    #[test]
    fn key_flow_toggle_switch_restore() {
        let s = side_by_side();
        let mut z = NumpadZoom::new(false);
        let o = z.handle_key(&s, KeyInput::pad(Key::Digit(4)));
        assert!(o.consumed && matches!(o.effect, Effect::Show(ref v) if v.digit == 4));
        let v = shown(z.handle_key(&s, KeyInput::pad(Key::Digit(6))));
        assert_eq!(v.source.pane.as_deref(), Some("right"));
        assert_eq!(z.handle_key(&s, KeyInput::pad(Key::Digit(6))).effect, Effect::Restore);
        assert!(!z.is_zoomed());
        assert!(!z.handle_key(&s, KeyInput::pad(Key::Enter)).consumed);
        z.handle_key(&s, KeyInput::pad(Key::Digit(4)));
        assert_eq!(z.handle_key(&s, KeyInput::pad(Key::Enter)).effect, Effect::Restore);
        z.handle_key(&s, KeyInput::pad(Key::Digit(4)));
        assert_eq!(z.handle_key(&s, KeyInput::plain(Key::Escape)).effect, Effect::Restore);
        assert!(!z.handle_key(&s, KeyInput::plain(Key::Escape)).consumed);
    }

    #[test]
    fn top_row_digits_and_modifiers_are_not_the_numpad() {
        let s = side_by_side();
        let mut z = NumpadZoom::new(false);
        assert!(!z.handle_key(&s, KeyInput::plain(Key::Digit(4))).consumed);
        let mut k = KeyInput::pad(Key::Digit(4));
        k.ctrl = true;
        assert!(!z.handle_key(&s, k).consumed);
        let mut k = KeyInput::pad(Key::Digit(4));
        k.auto_repeat = true;
        let o = z.handle_key(&s, k);
        assert!(o.consumed && o.effect == Effect::None && !z.is_zoomed());
    }

    #[test]
    fn numlock_off_keys() {
        let s = side_by_side();
        let mut z = NumpadZoom::new(false);
        assert_eq!(shown(z.handle_key(&s, KeyInput::pad(Key::Left))).digit, 4);
        assert_eq!(shown(z.handle_key(&s, KeyInput::pad(Key::Right))).digit, 6);
        assert_eq!(shown(z.handle_key(&s, KeyInput::pad(Key::Home))).digit, 7);
        assert!(!z.handle_key(&s, KeyInput::plain(Key::Left)).consumed);
    }

    #[test]
    fn typing_blocks_digits_unless_zoomed() {
        let mut s = side_by_side();
        s.typing = true;
        s.has_flip = true;
        let mut z = NumpadZoom::new(false);
        assert!(!z.handle_key(&s, KeyInput::pad(Key::Digit(4))).consumed);
        assert!(!z.handle_key(&s, KeyInput::pad(Key::Digit(0))).consumed);
        s.typing = false;
        z.handle_key(&s, KeyInput::pad(Key::Digit(4)));
        s.typing = true;
        assert!(z.handle_key(&s, KeyInput::pad(Key::Digit(6))).consumed);
    }

    #[test]
    fn flip_keeps_the_digit() {
        let mut s = side_by_side();
        let mut z = NumpadZoom::new(false);
        assert!(!z.handle_key(&s, KeyInput::pad(Key::Digit(0))).consumed);
        s.has_flip = true;
        z.handle_key(&s, KeyInput::pad(Key::Digit(6)));
        let o = z.handle_key(&s, KeyInput::pad(Key::Digit(0)));
        assert!(o.consumed);
        assert_eq!(o.effect, Effect::Flip { follow: Some(6) });
        assert!(!z.is_zoomed());
        let other = Screen::new(1000, 600)
            .pane(Pane::new("analysis", 0, 100, 500, 400))
            .pane(Pane::new("moves", 500, 100, 500, 400));
        match z.zoom_digit(&other, 6) {
            Effect::Show(v) => assert_eq!((v.digit, v.source.pane.as_deref()), (6, Some("moves"))),
            e => panic!("{e:?}"),
        }
        z.restore();
        assert_eq!(z.handle_key(&s, KeyInput::pad(Key::Insert)).effect, Effect::Flip { follow: None });
    }

    #[test]
    fn function_keys_option() {
        let mut s = side_by_side();
        s.has_flip = true;
        let mut off = NumpadZoom::new(false);
        assert!(!off.handle_key(&s, KeyInput::plain(Key::F(4))).consumed);
        let mut z = NumpadZoom::new(true);
        assert_eq!(shown(z.handle_key(&s, KeyInput::plain(Key::F(4)))).digit, 4);
        assert_eq!(shown(z.handle_key(&s, KeyInput::plain(Key::F(7)))).digit, 7);
        assert_eq!(z.handle_key(&s, KeyInput::plain(Key::F(10))).effect, Effect::Flip { follow: Some(7) });
        let mut k = KeyInput::plain(Key::F(4));
        k.ctrl = true;
        assert!(!z.handle_key(&s, k).consumed);
        s.typing = true;
        assert!(z.handle_key(&s, KeyInput::plain(Key::F(4))).consumed);
        s.has_flip = false;
        assert!(!z.handle_key(&s, KeyInput::plain(Key::F(10))).consumed);
    }

    #[test]
    fn caption_text() {
        let mut s = side_by_side();
        let mut z = NumpadZoom::new(true);
        z.handle_key(&s, KeyInput::pad(Key::Digit(4)));
        assert!(z.caption(&s).starts_with("Zoom: numpad 4 / F4 "));
        assert!(!z.caption(&s).contains("other board"));
        s.has_flip = true;
        assert!(z.caption(&s).ends_with("numpad 0 / F10 = other board"));
    }

    #[test]
    fn relayout_follows_or_restores() {
        let mut s = side_by_side();
        let mut z = NumpadZoom::new(false);
        z.handle_key(&s, KeyInput::pad(Key::Digit(4)));
        s.panes[0].rect = Rect::new(0, 150, 500, 300);
        match z.relayout(&s) {
            Effect::Show(v) => assert_eq!(v.source.rect, Rect::new(0, 150, 500, 300)),
            e => panic!("{e:?}"),
        }
        s.panes.clear();
        s.width = 0;
        assert_eq!(z.relayout(&s), Effect::Restore);
        assert!(!z.is_zoomed());
    }

    #[test]
    fn fit_centres_with_margin() {
        let (k, ox, oy) = fit(Rect::new(0, 0, 500, 400), 1000.0, 622.0, 22.0);
        assert!((k - 1.5 * 0.97).abs() < 1e-9);
        assert!((ox - (1000.0 - 500.0 * k) / 2.0).abs() < 1e-9);
        assert!((oy - (22.0 + (600.0 - 400.0 * k) / 2.0)).abs() < 1e-9);
    }
}
