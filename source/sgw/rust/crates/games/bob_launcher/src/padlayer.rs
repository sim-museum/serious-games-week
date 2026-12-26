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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Cmd, Screen};

    const SIZE: (i32, i32) = (1200, 800);

    fn bed(tag: &str) -> (State, Dispatcher, std::path::PathBuf) {
        let x = std::env::temp_dir().join(format!("bobl_pad_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&x);
        std::fs::create_dir_all(&x).unwrap();
        let xs = x.to_string_lossy().to_string();
        let mut st = State::new(Box::new(move |k| match k {
            "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()),
            "BOB_PLAYER_DIR" => Some(format!("{xs}/player")),
            "BOB_DRIVE_C" => Some(format!("{xs}/c")),
            _ => None,
        }), false, None);
        st.quick.mission = 0;
        st.cur = Cur::Row(0);
        (st, new_dispatcher(), x)
    }

    #[test]
    fn a_on_the_first_screen_flies_one_on_one() {
        let x = std::env::temp_dir().join(format!("bobl_pad_default_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&x);
        std::fs::create_dir_all(&x).unwrap();
        let xs = x.to_string_lossy().to_string();
        let mut st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), _ => None }), false, None);
        let mut d = new_dispatcher();
        assert_eq!((st.screen, st.cur), (Screen::Quick, Cur::Bottom));
        press(&mut st, &mut d, &["a"]);
        let Some(Cmd::Start(l)) = &st.cmd else { panic!("A did not start: {:?}", st.cur) };
        assert!(l.env.contains(&("BOB_QM_INDEX".to_string(), "12".to_string())), "{:?}", l.env);
        let _ = std::fs::remove_dir_all(&x);
    }

    fn press(st: &mut State, d: &mut Dispatcher, names: &[&str]) {
        run(st, d, SIZE, names.iter().map(|n| (n.to_string(), false)).collect(), Instant::now());
    }

    #[test]
    fn dpad_moves_the_ring_over_rows_and_a_uses_one() {
        let (mut st, mut d, x) = bed("dpad");
        press(&mut st, &mut d, &[]);
        let r = rings(&mut st, &d, SIZE);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].rect, row_rect(0, SIZE.0), "the ring starts on the first row");
        press(&mut st, &mut d, &["right"]);
        assert_eq!(st.quick.mission, 5);
        press(&mut st, &mut d, &["down", "right"]);
        assert_eq!(st.quick.mission, 6);
        press(&mut st, &mut d, &["down", "down"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, row_rect(3, SIZE.0));
        press(&mut st, &mut d, &["down", "down", "down", "down"]);
        assert_eq!(st.cur, Cur::Bottom);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, button_rect(SIZE.0, SIZE.1));
        press(&mut st, &mut d, &["a"]);
        let Some(Cmd::Start(l)) = &st.cmd else { panic!("A did not start: {:?}", st.cur) };
        assert!(l.env.contains(&("BOB_QM_INDEX".to_string(), "6".to_string())));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn pad_only_presses_reach_and_press_each_bottom_button() {
        let (mut st, mut d, x) = bed("buttons");
        let b = button_rect(SIZE.0, SIZE.1);
        assert!(b.y >= ROWS_Y + visible_rows(SIZE.1) as i32 * ROW_H - 6 && b.y + b.h <= SIZE.1 - FOOT_H + 6, "{b:?}");
        press(&mut st, &mut d, &["down", "down", "down", "down", "down", "down", "down"]);
        assert_eq!(st.cur, Cur::Bottom);
        press(&mut st, &mut d, &["up"]);
        assert_eq!(st.cur, Cur::Row(6));
        press(&mut st, &mut d, &["down", "a"]);
        assert!(matches!(&st.cmd, Some(Cmd::Start(l)) if l.what == "quick mission"));
        st.cmd = None;
        press(&mut st, &mut d, &["y"]);
        assert_eq!(st.screen, Screen::Campaign);
        assert!(st.bottom().is_none());
        press(&mut st, &mut d, &["a", "b"]);
        assert_eq!((st.screen, st.camp_step), (Screen::Campaign, 0), "B: back to the side, not out of the screen");
        press(&mut st, &mut d, &["a", "down"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, row_rect(1, SIZE.0));
        press(&mut st, &mut d, &["a"]);
        assert!(matches!(&st.cmd, Some(Cmd::Start(l)) if l.what == "campaign" && l.env.contains(&("BOB_CAMP_PHASE".to_string(), "1".to_string()))));
        st.cmd = None;
        std::fs::create_dir_all(x.join("player/SAVEGAME")).unwrap();
        std::fs::write(x.join("player/SAVEGAME/Adler.BSL"), "s").unwrap();
        std::fs::write(x.join("player/SAVEGAME/Kenley.BSR"), "s").unwrap();
        st.saves = crate::files::saves(&*st.get);
        press(&mut st, &mut d, &["y"]);
        assert_eq!(st.screen, Screen::Load);
        press(&mut st, &mut d, &["down", "a"]);
        assert_eq!(st.save_sel, 1);
        assert!(st.cmd.is_none());
        press(&mut st, &mut d, &["down", "a"]);
        let Some(Cmd::Start(l)) = &st.cmd else { panic!("{:?}", st.cur) };
        assert!(l.env.contains(&("BOB_SAVE_NAME".to_string(), st.saves[1].name.clone())));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn up_reaches_the_tabs_and_a_on_a_tab_shows_its_screen() {
        let (mut st, mut d, x) = bed("tabs");
        press(&mut st, &mut d, &["up"]);
        assert_eq!(rings(&mut st, &d, SIZE)[0].rect, tab_rect(0, 5, SIZE.0));
        press(&mut st, &mut d, &["right", "right", "a"]);
        assert_eq!(st.screen, Screen::Load);
        press(&mut st, &mut d, &["y"]);
        assert_eq!(st.screen, Screen::Replay);
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_point_grid_clicks_a_rows_arrow() {
        let (mut st, mut d, x) = bed("grid");
        assert_eq!(hint(&mut st, &d, SIZE), iq_pad::grid::HINT_OPEN);
        press(&mut st, &mut d, &["rs"]);
        assert!(d.grid.is_some(), "the grid is open");
        assert_eq!(rings(&mut st, &d, SIZE).len(), 9);
        let w = Rect::new(0, 0, SIZE.0, SIZE.1);
        let g = BobPad { st: &mut st, w: SIZE.0, h: SIZE.1 };
        let pts = g.grid_points();
        let (cx, cy) = arrow_rect(0, SIZE.0, 1).center();
        let cell = iq_pad::grid::digit_at(w, cx, cy);
        let ev = iq_pad::dev::stick_event("", 1.0, -1.0);
        press(&mut st, &mut d, &[ev.name.as_str()]);
        assert_eq!(d.grid.as_ref().unwrap().cell, 5);
        let rest = iq_pad::dev::stick_event("", 0.0, 0.0);
        press(&mut st, &mut d, &[rest.name.as_str()]);
        for b in iq_pad::grid::dpad_to(cell) {
            press(&mut st, &mut d, &[b.name()]);
        }
        assert_eq!(d.grid.as_ref().unwrap().cell, cell);
        press(&mut st, &mut d, &["a"]);
        for _ in 0..pts.len() {
            if d.grid.as_ref().unwrap().chosen(w, &pts).is_some_and(|p| p.id == "inc:category") {
                break;
            }
            press(&mut st, &mut d, &["right"]);
        }
        assert!(hint(&mut st, &d, SIZE).contains("Category >"), "{}", hint(&mut st, &d, SIZE));
        press(&mut st, &mut d, &["a"]);
        assert!(d.grid.is_none(), "the click closes the grid");
        assert_eq!(st.quick.mission, 5, "the Category row's > stepped on to the next family");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn start_opens_the_menu_and_b_closes_it_or_leaves() {
        let (mut st, mut d, x) = bed("menu");
        press(&mut st, &mut d, &["start"]);
        assert_eq!(st.screen, Screen::Menu);
        press(&mut st, &mut d, &["b"]);
        assert_eq!(st.screen, Screen::Quick);
        press(&mut st, &mut d, &["y", "b"]);
        assert_eq!(st.screen, Screen::Quick, "B on another screen goes back to the first");
        press(&mut st, &mut d, &["b"]);
        assert_eq!(st.cmd, Some(Cmd::Quit));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_card_takes_the_next_press_and_a_guest_start_opens_no_menu() {
        let (mut st, mut d, x) = bed("card");
        let mut g = BobPad { st: &mut st, w: 1200, h: 800 };
        g.global(0, Global::Card);
        assert!(g.st.card_open);
        press(&mut st, &mut d, &["down"]);
        assert!(!st.card_open);
        assert_eq!(st.cur, Cur::Row(0), "the press only closed the card");
        let mut gs = State::new(Box::new(|_| None), true, None);
        let mut gd = new_dispatcher();
        press(&mut gs, &mut gd, &["start"]);
        assert_eq!(gs.screen, Screen::Seat);
        assert!(!gd.host);
        let _ = std::fs::remove_dir_all(&x);
    }
}
