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

pub const MARGIN: i32 = 40;
pub const TABS_Y: i32 = 70;
pub const TABS_H: i32 = 50;
pub const ROWS_Y: i32 = 136;
pub const ROW_H: i32 = 54;
pub const FOOT_H: i32 = 84;
pub const BTN_W: i32 = 380;
pub const BTN_H: i32 = 54;
pub const BTN_GAP: i32 = 12;

pub fn visible_rows(h: i32) -> usize {
    (((h - ROWS_Y - FOOT_H - BTN_H - BTN_GAP) / ROW_H).max(1)) as usize
}

pub fn button_rect(w: i32, h: i32) -> Rect {
    Rect::new((w - BTN_W) / 2, h - FOOT_H - BTN_H - BTN_GAP + 6, BTN_W, BTN_H)
}

pub fn tab_rect(i: usize, n: usize, w: i32) -> Rect {
    let tw = w / n.max(1) as i32;
    Rect::new(i as i32 * tw, TABS_Y, tw, TABS_H)
}

pub fn row_rect(slot: usize, w: i32) -> Rect {
    Rect::new(MARGIN, ROWS_Y + slot as i32 * ROW_H, w - 2 * MARGIN, ROW_H - 6)
}

pub fn arrow_rect(slot: usize, w: i32, dir: i32) -> Rect {
    let r = row_rect(slot, w);
    let vx = r.x + (r.w as f32 * 0.44) as i32;
    let vw = (r.w as f32 * 0.56) as i32 - 12;
    Rect::new(if dir < 0 { vx } else { vx + vw - ARROW_W }, r.y, ARROW_W, r.h)
}

pub const ARROW_W: i32 = 44;

pub const CARD_CLOSE: &str = "card:close";

pub struct BobPad<'a> {
    pub st: &'a mut State,
    pub w: i32,
    pub h: i32,
}

impl PadScreen for BobPad<'_> {
    fn modal(&self) -> bool {
        self.st.card_open || self.st.editing.is_some()
    }

    fn screen(&self) -> PadGeometry {
        PadGeometry::new(self.w, self.h)
    }

    fn points(&self) -> Vec<Point> {
        let mut v = vec![];
        let tabs = self.st.tabs();
        for (i, t) in tabs.iter().enumerate() {
            v.push(Point::new(&format!("tab:{i}"), tab_rect(i, tabs.len(), self.w), t.title()));
        }
        let rows = self.st.rows();
        let end = (self.st.first + self.st.visible).min(rows.len());
        for (slot, r) in rows[self.st.first.min(end)..end].iter().enumerate() {
            v.push(Point::new(&format!("row:{}", r.id), row_rect(slot, self.w), &r.label));
        }
        if let Some(b) = self.st.bottom().filter(|b| b.enabled) {
            v.push(Point::new(&format!("btn:{}", b.id), button_rect(self.w, self.h), b.label));
        }
        v
    }

    fn grid_points(&self) -> Vec<Point> {
        if self.st.card_open {
            return vec![Point::new(CARD_CLOSE, Rect::new(0, 0, self.w, self.h), "Close the controls card")];
        }
        let mut v = vec![];
        let tabs = self.st.tabs();
        for (i, t) in tabs.iter().enumerate() {
            v.push(Point::new(&format!("tab:{i}"), tab_rect(i, tabs.len(), self.w), t.title()));
        }
        let rows = self.st.rows();
        let end = (self.st.first + self.st.visible).min(rows.len());
        for (slot, r) in rows[self.st.first.min(end)..end].iter().enumerate() {
            v.push(Point::new(&format!("row:{}", r.id), row_rect(slot, self.w), &r.label));
            if r.kind == crate::model::RowKind::Choice {
                v.push(Point::new(&format!("dec:{}", r.id), arrow_rect(slot, self.w, -1), &format!("{} <", r.label)));
                v.push(Point::new(&format!("inc:{}", r.id), arrow_rect(slot, self.w, 1), &format!("{} >", r.label)));
            }
        }
        if let Some(b) = self.st.bottom() {
            v.push(Point::new(&format!("btn:{}", b.id), button_rect(self.w, self.h), b.label));
        }
        v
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
        if st.editing.is_some() {
            if !repeat && matches!(b, Button::A | Button::B | Button::Start) {
                st.finish_edit();
            }
            return true;
        }
        match b {
            Button::B if !repeat => {
                if st.controls_back() {
                } else if st.running.is_some() {
                } else if st.camp_back() {
                } else if st.screen == crate::model::Screen::Menu {
                    st.toggle_menu();
                } else if st.guest || st.screen == crate::model::Screen::Quick {
                    st.cmd = Some(crate::model::Cmd::Quit);
                } else {
                    st.set_screen(crate::model::Screen::Quick);
                }
                true
            }
            Button::X if !repeat && st.screen == crate::model::Screen::Controls => {
                st.backspace();
                true
            }
            _ => {
                let used = b.dir().is_some() || matches!(b, Button::Lt | Button::Rt);
                used && st.nav(b.name())
            }
        }
    }

    fn screens(&self) -> usize {
        self.st.tabs().len()
    }

    fn current_screen(&self) -> usize {
        self.st.tab_index().unwrap_or(0)
    }

    fn set_screen(&mut self, i: usize) {
        if let Some(s) = self.st.tabs().get(i).copied() {
            self.st.set_screen(s);
        }
    }

    fn global(&mut self, _seat: i64, g: Global) {
        match g {
            Global::Card => self.st.card_open = !self.st.card_open,
            Global::Who => self.st.note = if self.st.guest { "You are a guest at this game.".into() } else { "You are the host: this launcher is yours.".into() },
            Global::Menu { guest } => {
                if !guest {
                    self.st.toggle_menu();
                }
            }
        }
    }
}

pub fn sync_focus(st: &State, d: &mut Dispatcher) {
    if d.grid.is_none() {
        d.focus.id = st.point_id();
    }
}

pub fn run(st: &mut State, d: &mut Dispatcher, size: (i32, i32), queue: Vec<(String, bool)>, now: Instant) -> bool {
    run_events(st, d, size, queue.into_iter().map(|(name, repeat)| PadEvent { pad: String::new(), name, repeat }).collect(), now)
}

pub fn run_events(st: &mut State, d: &mut Dispatcher, size: (i32, i32), queue: Vec<PadEvent>, now: Instant) -> bool {
    d.host = !st.guest;
    let mut changed = false;
    st.fit(visible_rows(size.1));
    sync_focus(st, d);
    for e in queue {
        let mut g = BobPad { st, w: size.0, h: size.1 };
        changed |= d.press(&mut g, &e, now);
        st.fit(visible_rows(size.1));
        sync_focus(st, d);
    }
    let mut g = BobPad { st, w: size.0, h: size.1 };
    changed |= d.tick(&mut g, now);
    changed
}

pub fn rings(st: &mut State, d: &Dispatcher, size: (i32, i32)) -> Vec<Ring> {
    st.fit(visible_rows(size.1));
    let g = BobPad { st, w: size.0, h: size.1 };
    d.rings(&g)
}

pub fn on_tab(st: &State) -> bool {
    matches!(st.cur, Cur::Tab(_))
}

pub fn hint(st: &mut State, d: &Dispatcher, size: (i32, i32)) -> String {
    st.fit(visible_rows(size.1));
    let g = BobPad { st, w: size.0, h: size.1 };
    d.hint(&g)
}

pub fn new_dispatcher() -> Dispatcher {
    Dispatcher::new_pointing(0, true, iq_ui::pad::rgb(iq_sgwplay::lobby::SEAT_COLOURS[0]), "You", iq_pad::buttons::DEFAULT)
}

