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

