// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use iq_common::zoom::{Rect, Screen as PadGeometry};
use iq_pad::dev::{Button, PadEvent};
use iq_pad::focus::Point;
use iq_pad::ring::Ring;
use iq_pad::screen::{Dispatcher, Global, PadScreen};

use crate::model::{Cur, State};
use crate::proto::ScreenData;

pub const MARGIN: i32 = 40;
pub const CONTENT_Y: i32 = 108;
pub const ROW_H: i32 = 52;
pub const ROW_H_LIST: i32 = 66;

pub const OFFER_H: i32 = 200;

pub fn list_top(st: &State) -> i32 {
    CONTENT_Y + if matches!(st.data, ScreenData::Intercept(_)) { OFFER_H } else { 0 }
}

pub fn row_h(st: &State) -> i32 {
    if st.has_list() { ROW_H_LIST } else if matches!(&st.data, ScreenData::Directives(d) if d.live) { 44 } else { ROW_H }
}
pub const BTN_H: i32 = 54;
pub const BTN_UP: i32 = 140;
pub const OK_W: i32 = 300;
pub const OWN_W: i32 = 400;

pub fn btn_y(h: i32) -> i32 {
    h - BTN_UP
}

fn has_header(st: &State) -> bool {
    st.header().is_some()
}

pub fn visible_rows(st: &State, h: i32) -> usize {
    if let ScreenData::Table(_) = &st.data {
        return tl(st, st.win_w, h).visible;
    }
    let hdr = has_header(st) as i32;
    (((btn_top(st, st.win_w, h) - 16 - list_top(st)) / row_h(st) - hdr).max(1)) as usize
}

pub fn list_w(st: &State, w: i32) -> i32 {
    let frac = if matches!(st.data, ScreenData::Briefing(_)) { 0.56 } else { 0.40 };
    if st.has_list() { (((w - 2 * MARGIN) as f32 * frac) as i32).max(300) } else { w - 2 * MARGIN }
}

pub fn row_rect(st: &State, slot: usize, w: i32) -> Rect {
    let hdr = has_header(st) as i32;
    Rect::new(MARGIN, list_top(st) + (slot as i32 + hdr) * row_h(st), list_w(st, w), row_h(st) - 6)
}

pub fn body_rect(st: &State, w: i32, h: i32) -> Rect {
    if let ScreenData::Table(_) = &st.data {
        return Rect::new(MARGIN, CONTENT_Y, w - 2 * MARGIN, btn_top(st, w, h) - 16 - CONTENT_Y);
    }
    if matches!(st.data, ScreenData::Intercept(_)) {
        return Rect::new(MARGIN, CONTENT_Y, w - 2 * MARGIN, OFFER_H - 16);
    }
    let x = MARGIN + list_w(st, w) + 24;
    Rect::new(x, CONTENT_Y, (w - x - MARGIN).max(100), btn_top(st, w, h) - 16 - CONTENT_Y)
}

pub fn ok_rect(h: i32) -> Rect {
    Rect::new(MARGIN, btn_y(h), OK_W, BTN_H)
}

pub fn own_rect(h: i32) -> Rect {
    Rect::new(MARGIN + OK_W + 24, btn_y(h), OWN_W, BTN_H)
}

pub fn btn_rect(st: &State, i: usize, w: i32, h: i32) -> Rect {
    let bs = st.buttons();
    if bs.len() == 1 || (bs.len() == 2 && bs[1].id == "own") {
        return if i == 0 { ok_rect(h) } else { own_rect(h) };
    }
    btn_lines(st, w, h).get(i).copied().unwrap_or_else(|| ok_rect(h))
}

const BTN_GAP: i32 = 24;
const BTN_LINE_GAP: i32 = 10;

fn btn_lines(st: &State, w: i32, h: i32) -> Vec<Rect> {
    let bs = st.buttons();
    let avail = (w - 2 * MARGIN).max(100);
    let ws: Vec<i32> = bs.iter().map(|b| (40 + b.label().chars().count() as i32 * 15).max(150).min(avail)).collect();
    let mut lines: Vec<Vec<usize>> = vec![];
    let mut used = 0;
    for (i, bw) in ws.iter().enumerate() {
        match lines.last_mut() {
            Some(l) if used + BTN_GAP + bw <= avail => {
                l.push(i);
                used += BTN_GAP + bw;
            }
            _ => {
                lines.push(vec![i]);
                used = *bw;
            }
        }
    }
    let n = lines.len() as i32;
    let mut out = vec![Rect::new(0, 0, 0, 0); bs.len()];
    for (li, l) in lines.iter().enumerate() {
        let y = btn_y(h) - (n - 1 - li as i32) * (BTN_H + BTN_LINE_GAP);
        let mut x = MARGIN;
        for i in l {
            out[*i] = Rect::new(x, y, ws[*i], BTN_H);
            x += ws[*i] + BTN_GAP;
        }
    }
    out
}

pub fn btn_top(st: &State, w: i32, h: i32) -> i32 {
    let bs = st.buttons();
    if bs.len() <= 2 {
        return btn_y(h);
    }
    btn_lines(st, w, h).iter().map(|r| r.y).min().unwrap_or(btn_y(h))
}

pub fn thumb_rect(st: &State, w: i32, h: i32) -> Option<(Rect, f32)> {
    let ScreenData::Thumbnail(t) = &st.data else { return None };
    let (aw, ah) = ((w - 2 * MARGIN).max(16) as f32, (btn_top(st, w, h) - 16 - CONTENT_Y).max(16) as f32);
    let s = (aw / t.w as f32).min(ah / t.h as f32);
    let (pw, ph) = ((t.w as f32 * s).round(), (t.h as f32 * s).round());
    let x = MARGIN as f32 + (aw - pw) / 2.0;
    let y = CONTENT_Y as f32 + (ah - ph) / 2.0;
    Some((Rect::new(x as i32, y as i32, pw as i32, ph as i32), s))
}

pub fn thumb_pixel(st: &State, w: i32, h: i32, mx: f32, my: f32) -> Option<(i64, i64)> {
    let ScreenData::Thumbnail(t) = &st.data else { return None };
    let (_, s) = thumb_rect(st, w, h)?;
    Some(t.clamp((mx / s).floor() as i64, (my / s).floor() as i64))
}

pub fn col_x(st: &State, lw: i32) -> [f32; 5] {
    let f: [f32; 5] = match &st.data {
        ScreenData::Table(_) | ScreenData::Thumbnail(_) => [0.0, 0.0, 0.0, 0.0, 0.0],
        ScreenData::Orders(_) => [0.0, 0.10, 0.22, 0.62, 0.76],
        ScreenData::Debrief(_) => [0.0, 0.30, 0.0, 0.0, 0.0],
        ScreenData::Directives(_) | ScreenData::Intercept(_) => [0.0, 0.64, 0.0, 0.0, 0.0],
        ScreenData::EndDay(_) | ScreenData::Briefing(_) => [0.0, 0.0, 0.0, 0.0, 0.0],
        ScreenData::PlanResults(p) if p.rows.is_empty() => [0.0, 1.0, 0.0, 0.0, 0.0],
        ScreenData::PlanResults(p) => match p.columns.len() {
            2 => [0.0, 0.34, 1.0, 0.0, 0.0],
            3 => [0.0, 0.20, 0.50, 1.0, 0.0],
            4 => [0.0, 0.12, 0.36, 0.50, 1.0],
            _ => [0.0, 0.10, 0.28, 0.46, 0.70],
        },
    };
    f.map(|x| x * lw as f32 + 16.0)
}

pub struct TL {
    pub tabs: Vec<Rect>,
    pub filters: Vec<Rect>,
    pub header: Rect,
    pub cols: Vec<(f32, f32)>,
    pub row0_y: i32,
    pub visible: usize,
}

pub const T_ROW: i32 = 48;
pub const T_CHIP_H: i32 = 46;

pub fn tl(st: &State, w: i32, h: i32) -> TL {
    let ScreenData::Table(t) = &st.data else {
        return TL { tabs: vec![], filters: vec![], header: Rect::new(0, 0, 0, 0), cols: vec![], row0_y: 0, visible: 1 };
    };
    let avail = w - 2 * MARGIN;
    let mut y = CONTENT_Y;
    let mut tabs = vec![];
    if t.tabs.len() > 1 {
        let cw = ((avail - 12 * (t.tabs.len() as i32 - 1)) / t.tabs.len() as i32).min(240);
        for i in 0..t.tabs.len() as i32 {
            tabs.push(Rect::new(MARGIN + i * (cw + 12), y, cw, T_CHIP_H));
        }
        y += T_CHIP_H + 10;
    }
    let mut filters = vec![];
    if !t.filters.is_empty() {
        let per = if avail >= 900 { 3 } else { 2 };
        let cw = (avail - 12 * (per - 1)) / per;
        for i in 0..t.filters.len() as i32 {
            filters.push(Rect::new(MARGIN + (i % per) * (cw + 12), y + (i / per) * (T_CHIP_H + 6), cw, T_CHIP_H));
        }
        let rows = (t.filters.len() as i32 + per - 1) / per;
        y += rows * (T_CHIP_H + 6) + 4;
    }
    let header = Rect::new(MARGIN, y, avail, T_ROW - 6);
    y += T_ROW;
    let tab = t.cur_tab();
    let weights: Vec<f32> = tab.columns.iter().enumerate().map(|(j, c)| {
        let widest = tab.rows.iter().map(|r| r.cells[j].chars().count()).max().unwrap_or(0).max(c.label.chars().count() + 2).min(26);
        widest as f32 + 3.0
    }).collect();
    let total: f32 = weights.iter().sum();
    let inner = (avail - 24) as f32;
    let mut x = 12.0;
    let cols = weights.iter().map(|wt| {
        let cw = inner * wt / total;
        let r = (x, cw);
        x += cw;
        r
    }).collect();
    let visible = (((btn_top(st, w, h) - 16 - y) / T_ROW).max(1)) as usize;
    TL { tabs, filters, header, cols, row0_y: y, visible }
}

pub const CARD_CLOSE: &str = "card:close";

pub struct ScreenPad<'a> {
    pub st: &'a mut State,
    pub w: i32,
    pub h: i32,
}

impl PadScreen for ScreenPad<'_> {
    fn modal(&self) -> bool {
        self.st.card_open
    }

    fn screen(&self) -> PadGeometry {
        PadGeometry::new(self.w, self.h)
    }

    fn points(&self) -> Vec<Point> {
        let mut v = vec![];
        if let ScreenData::Table(t) = &self.st.data {
            let l = tl(self.st, self.w, self.h);
            if !self.st.view.dossier {
                for (i, r) in l.tabs.iter().enumerate() {
                    v.push(Point::new(&format!("tabsel:{i}"), *r, &t.tabs[i].name));
                }
                for (i, r) in l.filters.iter().enumerate() {
                    v.push(Point::new(&format!("filt:{i}"), *r, &t.filters[i].label));
                }
                for (j, c) in t.cur_tab().columns.iter().enumerate() {
                    let (x, cw) = l.cols[j];
                    v.push(Point::new(&format!("col:{j}"), Rect::new(l.header.x + x as i32 - 6, l.header.y, cw as i32, l.header.h), &c.label));
                }
                let rows = t.ordered(&self.st.view);
                let end = (self.st.first + self.st.visible).min(rows.len());
                for (slot, r) in rows[self.st.first.min(end)..end].iter().enumerate() {
                    let name = r.cells.first().cloned().unwrap_or_default();
                    v.push(Point::new(&format!("trow:{}", r.id), Rect::new(MARGIN, l.row0_y + slot as i32 * T_ROW, self.w - 2 * MARGIN, T_ROW - 6), &name));
                }
            }
            for (i, b) in self.st.buttons().iter().enumerate() {
                v.push(Point::new(b.id, btn_rect(self.st, i, self.w, self.h), &b.label()));
            }
            return v;
        }
        if let Some((r, _)) = thumb_rect(self.st, self.w, self.h) {
            v.push(Point::new(crate::model::THUMB, r, "the map overview"));
        }
        if self.st.has_list() {
            let n = self.st.count();
            let end = (self.st.first + self.st.visible).min(n);
            for (slot, i) in (self.st.first.min(end)..end).enumerate() {
                v.push(Point::new(&format!("msg:{i}"), row_rect(self.st, slot, self.w), &format!("message {}", i + 1)));
            }
        }
        if self.st.has_form() {
            let n = self.st.count();
            let end = (self.st.first + self.st.visible).min(n);
            for (slot, i) in (self.st.first.min(end)..end).enumerate() {
                if self.st.form_row(i).is_some() {
                    v.push(Point::new(&format!("row:{i}"), row_rect(self.st, slot, self.w), &format!("row {}", i + 1)));
                }
            }
        }
        for (i, b) in self.st.buttons().iter().enumerate() {
            v.push(Point::new(b.id, btn_rect(self.st, i, self.w, self.h), &b.label()));
        }
        v
    }

    fn grid_points(&self) -> Vec<Point> {
        if self.st.card_open {
            return vec![Point::new(CARD_CLOSE, Rect::new(0, 0, self.w, self.h), "Close the controls card")];
        }
        self.points()
    }

    fn activate(&mut self, _seat: i64, point: &str) {
        if point == CARD_CLOSE {
            self.st.card_open = false;
            return;
        }
        self.st.use_point(point);
    }

    fn action(&mut self, _seat: i64, b: Button, repeat: bool) -> bool {
        let st = &mut *self.st;
        if st.card_open {
            if !repeat {
                st.card_open = false;
            }
            return true;
        }
        match b {
            Button::B if !repeat => {
                st.back();
                true
            }
            Button::Lb if !repeat => st.t_shoulder(-1),
            Button::Rb if !repeat => st.t_shoulder(1),
            Button::Lt => {
                st.page(-1);
                true
            }
            Button::Rt => {
                st.page(1);
                true
            }
            _ => b.dir().is_some() && st.nav(b.name()),
        }
    }

    fn global(&mut self, _seat: i64, g: Global) {
        if let Global::Card = g {
            self.st.card_open = !self.st.card_open;
        }
    }
}

pub fn sync_focus(st: &State, d: &mut Dispatcher) {
    if d.grid.is_none() {
        d.focus.id = Some(st.point_id());
    }
}

pub fn run(st: &mut State, d: &mut Dispatcher, size: (i32, i32), queue: Vec<(String, bool)>, now: Instant) -> bool {
    run_events(st, d, size, queue.into_iter().map(|(name, repeat)| PadEvent { pad: String::new(), name, repeat }).collect(), now)
}

pub fn run_events(st: &mut State, d: &mut Dispatcher, size: (i32, i32), queue: Vec<PadEvent>, now: Instant) -> bool {
    st.win_w = size.0;
    d.host = true;
    let mut changed = false;
    st.fit(visible_rows(st, size.1));
    sync_focus(st, d);
    for e in queue {
        let mut g = ScreenPad { st, w: size.0, h: size.1 };
        changed |= d.press(&mut g, &e, now);
        st.fit(visible_rows(st, size.1));
        sync_focus(st, d);
    }
    let mut g = ScreenPad { st, w: size.0, h: size.1 };
    changed |= d.tick(&mut g, now);
    changed
}

pub fn rings(st: &mut State, d: &Dispatcher, size: (i32, i32)) -> Vec<Ring> {
    st.win_w = size.0;
    st.fit(visible_rows(st, size.1));
    let g = ScreenPad { st, w: size.0, h: size.1 };
    d.rings(&g)
}

pub fn on_message(st: &State) -> bool {
    matches!(st.cur, Cur::Msg(_))
}

pub fn hint(st: &mut State, d: &Dispatcher, size: (i32, i32)) -> String {
    st.win_w = size.0;
    st.fit(visible_rows(st, size.1));
    let g = ScreenPad { st, w: size.0, h: size.1 };
    d.hint(&g)
}

pub fn new_dispatcher() -> Dispatcher {
    Dispatcher::new_pointing(0, true, iq_ui::pad::rgb(iq_sgwplay::lobby::SEAT_COLOURS[0]), "You", iq_pad::buttons::DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Outcome;
    use crate::proto::sample;

    const SIZE: (i32, i32) = (1200, 800);

    fn bed(n: &str) -> (State, Dispatcher) {
        (State::new(ScreenData::parse(n, &sample(n).unwrap()).unwrap()), new_dispatcher())
    }

    fn press(st: &mut State, d: &mut Dispatcher, names: &[&str]) {
        run(st, d, SIZE, names.iter().map(|n| (n.to_string(), false)).collect(), Instant::now());
    }

    #[test]
    fn the_ring_starts_on_ok_and_a_uses_it_on_every_screen() {
        for (n, want) in [("enddayreview", "continue"), ("orders", "continue"), ("debrief", "ok")] {
            let (mut st, mut d) = bed(n);
            press(&mut st, &mut d, &[]);
            let r = rings(&mut st, &d, SIZE);
            assert_eq!(r.len(), 1, "{n}");
            assert_eq!(r[0].rect, btn_rect(&st, 0, SIZE.0, SIZE.1), "{n}: the ring starts on OK");
            assert_eq!(r[0].rect.x, ok_rect(SIZE.1).x, "{n}: OK is the first button");
            press(&mut st, &mut d, &["a"]);
            assert_eq!(st.outcome, Some(Outcome::Ok(want)), "{n}: A on OK");
        }
    }

    #[test]
    fn dpad_right_moves_the_ring_to_own_and_b_is_cancel() {
        let (mut st, mut d) = bed("orders");
        press(&mut st, &mut d, &["right"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, ok_rect(SIZE.1));
        let (mut st, mut d) = bed("debrief");
        press(&mut st, &mut d, &["b"]);
        assert_eq!(st.outcome, Some(Outcome::Cancel), "B asks for the game's own screen");
    }

    #[test]
    fn dpad_up_walks_the_messages_and_the_ring_follows() {
        let (mut st, mut d) = bed("enddayreview");
        press(&mut st, &mut d, &["up"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, row_rect(&st, 0, SIZE.0));
        press(&mut st, &mut d, &["down"]);
        assert_eq!(st.selected, 1);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, row_rect(&st, 1, SIZE.0));
        press(&mut st, &mut d, &["down", "down"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, ok_rect(SIZE.1), "past the last message the ring is on OK");
        press(&mut st, &mut d, &["a"]);
        assert_eq!(st.outcome, Some(Outcome::Ok("continue")));
    }

    #[test]
    fn the_triggers_page_the_body() {
        let (mut st, mut d) = bed("enddayreview");
        st.body_max = 300.0;
        st.body_page = 120.0;
        press(&mut st, &mut d, &["rt", "rt"]);
        assert_eq!(st.body_scroll, 240.0);
        press(&mut st, &mut d, &["rt", "lt"]);
        assert_eq!(st.body_scroll, 180.0, "clamped at the end (300), then one page back");
    }

    fn grid_click(st: &mut State, d: &mut Dispatcher, id: &str) {
        let w = Rect::new(0, 0, SIZE.0, SIZE.1);
        st.fit(visible_rows(st, SIZE.1));
        let pts = ScreenPad { st, w: SIZE.0, h: SIZE.1 }.grid_points();
        let p = pts.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("{id} is a grid point: {pts:?}"));
        let (cx, cy) = p.rect.center();
        press(st, d, &["rs"]);
        assert!(d.grid.is_some(), "R3 opens the grid");
        let ev = iq_pad::dev::stick_event("", 1.0, -1.0);
        press(st, d, &[ev.name.as_str()]);
        assert_eq!(d.grid.as_ref().unwrap().cell, 5);
        let rest = iq_pad::dev::stick_event("", 0.0, 0.0);
        press(st, d, &[rest.name.as_str()]);
        for b in iq_pad::grid::dpad_to(iq_pad::grid::digit_at(w, cx, cy)) {
            press(st, d, &[b.name()]);
        }
        press(st, d, &["a"]);
        for _ in 0..pts.len() {
            if d.grid.as_ref().unwrap().chosen(w, &pts).is_some_and(|q| q.id == id) {
                break;
            }
            press(st, d, &["right"]);
        }
        press(st, d, &["a"]);
        assert!(d.grid.is_none(), "the click closes the grid");
    }

    #[test]
    fn the_point_grid_reaches_ok() {
        let mut j = sample("debrief").unwrap();
        j["replay"] = serde_json::json!(false);
        let (mut st, mut d) = (State::new(ScreenData::parse("debrief", &j).unwrap()), new_dispatcher());
        assert_eq!(hint(&mut st, &d, SIZE), iq_pad::grid::HINT_OPEN);
        grid_click(&mut st, &mut d, "ok");
        assert_eq!(st.outcome, Some(Outcome::Ok("ok")), "OK of the debrief was clicked");
    }

    #[test]
    fn the_point_grid_reaches_analyse_this_fight() {
        for n in ["debrief", "campdebrief"] {
            let mut j = sample(n).unwrap();
            j["analyse"] = serde_json::json!(true);
            let (mut st, mut d) = (State::new(ScreenData::parse(n, &j).unwrap()), new_dispatcher());
            grid_click(&mut st, &mut d, "analyse");
            assert_eq!(st.outcome, Some(Outcome::Ok("analyse")), "{n}");
        }
    }

    #[test]
    fn the_card_takes_the_next_press() {
        let (mut st, mut d) = bed("orders");
        let mut g = ScreenPad { st: &mut st, w: 1200, h: 800 };
        g.global(0, Global::Card);
        assert!(g.st.card_open);
        press(&mut st, &mut d, &["a"]);
        assert!(!st.card_open);
        assert!(st.outcome.is_none(), "the press only closed the card");
    }

    fn fbed(n: &str, key: &str) -> (State, Dispatcher) {
        (State::new(ScreenData::parse(n, &sample(key).unwrap()).unwrap()), new_dispatcher())
    }

    #[test]
    fn the_ring_on_a_directives_row_follows_the_cursor_and_left_right_change_it() {
        let (mut st, mut d) = fbed("rafdirectives", "rafdirectives");
        press(&mut st, &mut d, &[]);
        let r = rings(&mut st, &d, SIZE);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].rect, row_rect(&st, 1, SIZE.0), "the ring starts on the first row (slot 1: slot 0 is the title)");
        press(&mut st, &mut d, &["right"]);
        assert_eq!(st.form_row(1).unwrap().text(), "A", "right on the category: B to A");
        press(&mut st, &mut d, &["down"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, row_rect(&st, 2, SIZE.0));
        press(&mut st, &mut d, &["a"]);
        assert_eq!(st.form_row(2).unwrap().text(), "7 aircraft", "A on a number takes the next value");
        assert!(st.outcome.is_none(), "A on a row does not leave the screen");
    }

    #[test]
    fn the_ring_walks_down_to_the_buttons_and_a_issues_or_b_asks_for_the_own_screen() {
        let (mut st, mut d) = fbed("rafdirectives", "rafdirectives");
        for _ in 0..40 {
            press(&mut st, &mut d, &["down"]);
        }
        let r = rings(&mut st, &d, SIZE);
        assert_eq!(r[0].rect, btn_rect(&st, 0, SIZE.0, SIZE.1), "past the last row the ring is on the first button");
        press(&mut st, &mut d, &["right"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, btn_rect(&st, 1, SIZE.0, SIZE.1), "Back");
        press(&mut st, &mut d, &["left", "a"]);
        assert_eq!(st.outcome, Some(Outcome::Ok("accept")));
        let (mut st, mut d) = fbed("rafdirectives", "rafdirectives");
        press(&mut st, &mut d, &["b"]);
        assert_eq!(st.outcome, Some(Outcome::Cancel), "B is the game's own screen on every screen");
    }

    #[test]
    fn the_buttons_of_a_three_or_five_button_screen_do_not_overlap_and_fit() {
        for (n, key) in [("rafdirectives", "rafdirectives"), ("intercept", "intercept")] {
            let (st, _) = fbed(n, key);
            for w in [1200, 900, 760] {
                let k = st.buttons().len();
                let rs: Vec<Rect> = (0..k).map(|i| btn_rect(&st, i, w, 800)).collect();
                for (i, a) in rs.iter().enumerate() {
                    for b in &rs[i + 1..] {
                        let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                        assert!(apart, "{n} at {w}: {a:?} {b:?}");
                    }
                    assert!(a.x >= MARGIN && a.x + a.w <= w - MARGIN + 1 && a.y + a.h <= btn_y(800) + BTN_H, "{n} at {w}: {a:?}");
                }
                assert!(rs.iter().all(|r| r.y >= btn_top(&st, w, 800)));
            }
        }
    }

    #[test]
    fn the_intercept_ring_starts_on_intercept_and_a_uses_each_button() {
        for (j, want) in [(0usize, "ok"), (1, "fly"), (2, "task"), (3, "decline")] {
            let (mut st, mut d) = fbed("intercept", "intercept");
            press(&mut st, &mut d, &[]);
            assert_eq!(rings(&mut st, &d, SIZE)[0].rect, btn_rect(&st, 0, SIZE.0, SIZE.1));
            let mut v = vec!["right"; j];
            v.push("a");
            press(&mut st, &mut d, &v);
            assert_eq!(st.outcome, Some(Outcome::Ok(Box::leak(want.to_string().into_boxed_str()))), "{want}");
        }
        let (mut st, mut d) = fbed("intercept", "intercept");
        press(&mut st, &mut d, &["b"]);
        assert_eq!(st.outcome, Some(Outcome::Cancel));
    }

    #[test]
    fn the_point_grid_reaches_a_button_of_the_directives_and_of_the_intercept() {
        for (n, key, used) in [("rafdirectives", "rafdirectives", "accept"), ("lwdirectives", "lwdirectives", "accept"), ("intercept", "intercept", "ok")] {
            let (mut st, mut d) = fbed(n, key);
            grid_click(&mut st, &mut d, "ok");
            assert_eq!(st.outcome, Some(Outcome::Ok(used)), "{n}: the first button was clicked through the grid");
        }
    }

    #[test]
    fn the_triggers_do_not_page_a_form_and_a_row_click_cycles_it() {
        let (mut st, mut d) = fbed("lwdirectives", "lwdirectives");
        press(&mut st, &mut d, &["rt"]);
        assert_eq!(st.body_scroll, 0.0, "a form has no body to page");
        st.use_point("row:1");
        assert_eq!(st.form_row(1).unwrap().text(), "5 / 10", "a click on a row is an A");
    }

    #[test]
    fn the_briefing_on_the_pad_picks_unit_and_seat_then_flies() {
        let (mut st, mut d) = bed("briefing");
        press(&mut st, &mut d, &["down", "right", "a", "a"]);
        assert_eq!((st.selected, st.seat), (1, 1));
        assert_eq!(st.outcome, Some(Outcome::Ok("fly")), "A on the unit rests on Fly, A again flies");
        assert_eq!(st.reply_extra()["seat"], serde_json::json!(1));
        let (mut st, mut d) = bed("briefing");
        press(&mut st, &mut d, &["b"]);
        assert_eq!(st.outcome, Some(Outcome::Cancel), "B is the game's own screen");
        let (mut st, mut d) = bed("briefing");
        let pts = ScreenPad { st: &mut st, w: SIZE.0, h: SIZE.1 }.points();
        assert_eq!(pts.iter().filter(|p| p.id.starts_with("msg:")).count(), 3);
        assert!(["ok", "config", "back"].iter().all(|i| pts.iter().any(|p| p.id == *i)), "every button is a ring");
    }

    #[test]
    fn the_plan_on_the_pad_goes_back_or_ok() {
        let (mut st, mut d) = bed("planresults");
        press(&mut st, &mut d, &["right", "a"]);
        assert_eq!(st.outcome, Some(Outcome::Ok("back")));
        let (mut st, mut d) = (State::new(ScreenData::parse("planresults", &sample("planresults_lw").unwrap()).unwrap()), new_dispatcher());
        press(&mut st, &mut d, &["a"]);
        assert_eq!(st.outcome, Some(Outcome::Ok("ok")));
        let (mut st, mut d) = bed("planresults");
        press(&mut st, &mut d, &["b"]);
        assert_eq!(st.outcome, Some(Outcome::Cancel));
    }
}
