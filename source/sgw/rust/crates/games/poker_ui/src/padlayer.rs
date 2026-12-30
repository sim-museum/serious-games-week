// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use iq_common::zoom::{Rect, Screen};
use iq_pad::dev::{Button, PadEvent};
use iq_pad::focus::Point;
use iq_pad::screen::{Dialog, DialogAct, Global, PadScreen};
use iq_ui::dialogpad;
use slint::ComponentHandle;

use crate::padnav::{top_of, Top};
use crate::{App, MainWindow, PadRing};

pub struct PokerPad<'a> {
    pub win: &'a MainWindow,
    pub st: &'a Rc<RefCell<App>>,
}

fn top_off(win: &MainWindow) -> i32 {
    if win.get_zoomed() { 0 } else { win.get_menu_height().round() as i32 }
}

fn pad_screen(win: &MainWindow) -> Screen {
    let mut s = crate::screen(win, false);
    let off = top_off(win);
    if off == 0 {
        return s;
    }
    fn shift(ps: &mut [iq_common::zoom::Pane], off: i32) {
        for p in ps {
            p.rect.y += off;
            shift(&mut p.children, off);
        }
    }
    shift(&mut s.panes, off);
    s.height = win.window().size().to_logical(win.window().scale_factor()).height.round() as i32;
    s
}

fn top_points(win: &MainWindow, guest: bool) -> Vec<Point> {
    let w = win.window().size().to_logical(win.window().scale_factor()).width as i32;
    let m = 15;
    let mut v = vec![];
    for (id, x, width, on, host_only, label) in [
        ("god", 15, 150, win.get_god_en(), false, "God Mode"),
        ("tells", 165, 150, win.get_tells_en(), true, "Show Tells"),
        ("tom", 315, 200, win.get_tom_en(), false, "Theory of Mind"),
        ("prefs", w - m - 228, 80, true, true, "Prefs"),
        ("summary", w - m - 140, 140, win.get_summary_en(), false, "Hand Summary"),
    ] {
        if on && !(guest && host_only) {
            v.push(Point::new(id, Rect::new(x, 10 + top_off(win), width, 40), label));
        }
    }
    if win.get_new_hand_on() {
        v.push(Point::new("newhand", Rect::new(m, win.get_bar_y() as i32 + top_off(win), 150, 70), "New Hand"));
    }
    v
}

fn action_points(win: &MainWindow) -> Vec<Point> {
    let w = win.window().size().to_logical(win.window().scale_factor()).width;
    let y = win.get_act_y() as i32 + top_off(win);
    let at = |dx: f32| (w / 2.0 + dx) as i32;
    let mut v = vec![];
    for (id, dx, on, label) in [
        ("fold", -269.0, win.get_fold_on(), "Fold"),
        ("check", -133.0, win.get_check_on(), "Check"),
        ("call", 3.0, win.get_call_on(), "Call"),
        ("raise", 139.0, win.get_raise_on(), "Raise"),
    ] {
        if on {
            v.push(Point::new(id, Rect::new(at(dx), y, 130, 55), label));
        }
    }
    v
}

impl PokerPad<'_> {
    fn box_of(&self) -> Option<(&'static str, &'static str)> {
        let top = top_of(self.win, self.st);
        if top != Top::Raise && self.st.borrow().raise_ring {
            self.st.borrow_mut().raise_ring = false;
        }
        let found = self.box_named(top);
        let mut a = self.st.borrow_mut();
        match found {
            Some(_) => a.pad_box_open = true,
            None if a.pad_box_open => {
                a.pad_box_open = false;
                a.pad_box_serial += 1;
            }
            None => {}
        }
        found
    }

    fn box_named(&self, top: Top) -> Option<(&'static str, &'static str)> {
        match top {
            Top::Confirm => Some(("confirm", "MainWindow::confirm-box")),
            Top::Over => Some(("over", "MainWindow::over-box")),
            Top::History => Some(("history", "MainWindow::history-box")),
            Top::Summary => {
                let text = dialogpad::dialog_under(self.win, "summary", "SummaryBox").is_some_and(|d| d.points.iter().any(|p| p.label == "Stats"));
                Some((if text { "summary" } else { "summary-stats" }, "SummaryBox"))
            }
            Top::Raise if self.st.borrow().raise_ring => Some(("raise", "MainWindow::raise-box")),
            Top::Hub if self.st.borrow().hub_view().is_some_and(|v| v.about) => Some(("about", "AboutDialog")),
            _ => None,
        }
    }
}

impl PadScreen for PokerPad<'_> {
    fn dialog(&self) -> Option<Dialog> {
        let (key, c) = self.box_of()?;
        let key = format!("{key}{}", self.st.borrow().pad_box_serial);
        dialogpad::dialog_under(self.win, &key, c)
    }

    fn dialog_activate(&mut self, _seat: i64, id: &str) {
        let Some((key, c)) = self.box_of() else { return };
        if key == "raise" {
            if matches!(id, "dlg0" | "dlg1") {
                self.st.borrow_mut().raise_ring = false;
                return;
            }
        }
        dialogpad::activate_under(self.win, c, id);
    }

    fn dialog_act(&mut self, _seat: i64, act: DialogAct) {
        let Some((key, c)) = self.box_of() else { return };
        match act {
            DialogAct::Back => {
                if dialogpad::back_under(self.win, c) {
                    return;
                }
                match key {
                    "confirm" => self.win.invoke_confirm_cancel(),
                    "over" => self.win.invoke_over_close(),
                    "history" => self.win.invoke_close_history(),
                    "raise" => self.win.invoke_raise_cancel(),
                    "summary" | "summary-stats" => self.win.invoke_close_summary(),
                    _ => self.win.invoke_hub_close(),
                }
            }
            DialogAct::Scroll(p) => match key {
                "summary" | "summary-stats" => crate::stats_apply(self.win, iq_ui::scroll::Cmd::Page(p as f32)),
                "raise" => {
                    let r = self.st.borrow().raise.as_ref().map(|r| (r.value, r.min, r.max, r.bb.max(1)));
                    if let Some((v, min, max, bb)) = r {
                        self.win.invoke_raise_changed((v + p as i64 * 5 * bb).clamp(min, max) as i32);
                    }
                }
                _ => {
                    dialogpad::scroll_under(self.win, c, p);
                }
            },
        }
    }

    fn modal(&self) -> bool {
        top_of(self.win, self.st) != Top::Table
    }

    fn default_point(&self) -> Option<String> {
        self.st.borrow().hero_turn().then(|| "primary".to_string())
    }

    fn screen(&self) -> Screen {
        pad_screen(self.win)
    }

    fn points(&self) -> Vec<Point> {
        let guest = { let a = self.st.borrow(); a.is_guest() || a.child.is_some() };
        let mut v = action_points(self.win);
        v.extend(top_points(self.win, guest));
        v
    }

    fn grid_points(&self) -> Vec<Point> {
        if self.modal() {
            return iq_ui::pointscan::scan(self.win, None);
        }
        iq_ui::pointscan::merged(self.win, None, self.points())
    }

    fn dialog_grid_points(&self, d: &Dialog) -> Vec<Point> {
        match self.box_of() {
            Some((_, c)) => iq_ui::pointscan::scan(self.win, Some(c)),
            None => d.points.clone(),
        }
    }

    fn grid_click(&mut self, id: &str) -> bool {
        iq_ui::pointscan::click_id(self.win.window(), id)
    }

    fn activate(&mut self, _seat: i64, point: &str) {
        if point == "prefs" {
            self.win.invoke_open_prefs();
            return;
        }
        let mut a = self.st.borrow_mut();
        match point {
            "fold" => a.fold(),
            "check" => a.check(),
            "call" => a.call(),
            "primary" => a.primary(),
            "raise" => a.raise_open(),
            "god" => a.toggle_god(),
            "tells" => a.toggle_tells(),
            "tom" => {
                a.toggle_tom();
                if a.zoom.restore() {
                    self.win.set_zoomed(false);
                }
            }
            "summary" => {
                if a.summary_available() {
                    a.summary_open = true;
                }
            }
            "newhand" => a.new_hand(),
            _ => {}
        }
    }

    fn action(&mut self, _seat: i64, b: Button, _repeat: bool) -> bool {
        if self.modal() {
            crate::padnav::press(self.win, self.st, b.name());
            return true;
        }
        match b {
            Button::X => {
                self.st.borrow_mut().raise_open();
                true
            }
            Button::Lt => {
                self.st.borrow_mut().fold();
                true
            }
            Button::Rt => {
                self.st.borrow_mut().primary();
                true
            }
            Button::Rb if self.st.borrow().new_hand_enabled() => {
                self.st.borrow_mut().new_hand();
                true
            }
            _ => false,
        }
    }

    fn screens(&self) -> usize {
        if self.st.borrow().tom_enabled() { 2 } else { 1 }
    }

    fn current_screen(&self) -> usize {
        self.st.borrow().tom_on() as usize
    }

    fn set_screen(&mut self, i: usize) {
        let mut a = self.st.borrow_mut();
        if (i == 1) != a.tom_on() {
            a.toggle_tom();
        }
        if a.zoom.restore() {
            self.win.set_zoomed(false);
        }
        drop(a);
        crate::sync(self.win, self.st);
    }

    fn zoom(&mut self, digit: Option<u8>) {
        match digit {
            Some(d) => {
                let scr = crate::screen(self.win, false);
                let mut a = self.st.borrow_mut();
                let e = a.zoom.zoom_digit(&scr, d);
                crate::apply_zoom(self.win, &a, e);
            }
            None => {
                if self.st.borrow_mut().zoom.restore() {
                    self.win.set_zoomed(false);
                }
            }
        }
    }

    fn global(&mut self, _seat: i64, g: Global) {
        let mut a = self.st.borrow_mut();
        match g {
            Global::Card => a.card_open = !a.card_open,
            Global::Who => a.who_until = Some(Instant::now() + iq_ui::padnav::WHO_FOR),
            Global::Menu { guest: false } => crate::open_palette(self.win, &mut a),
            Global::Menu { guest: true } => crate::open_seat_palette(self.win, &mut a),
        }
    }
}

pub fn run(win: &MainWindow, st: &Rc<RefCell<App>>, queue: Vec<(String, bool)>) -> bool {
    let Some(mut d) = st.borrow_mut().pad.take() else { return false };
    d.host = { let a = st.borrow(); !(a.is_guest() || a.child.is_some()) };
    let mut g = PokerPad { win, st };
    if d.pick.zoomed.is_some() && !win.get_zoomed() {
        d.pick.zoomed = None;
    }
    let now = Instant::now();
    let mut changed = false;
    if !queue.is_empty() && !st.borrow().pad_last {
        st.borrow_mut().pad_last = true;
        changed = true;
    }
    for (name, repeat) in queue {
        if win.get_zoomed() && d.grid.is_none() {
            let used = match name.as_str() {
                "up" => { win.invoke_zoom_scroll(0.0, -0.35); true }
                "down" => { win.invoke_zoom_scroll(0.0, 0.35); true }
                "left" => { win.invoke_zoom_scroll(-0.35, 0.0); true }
                "right" => { win.invoke_zoom_scroll(0.35, 0.0); true }
                "lt" => { win.invoke_zoom_text(-1); true }
                "rt" => { win.invoke_zoom_text(1); true }
                _ => false,
            };
            if used {
                changed = true;
                continue;
            }
        }
        let dir = matches!(name.as_str(), "up" | "down" | "left" | "right");
        if dir && d.grid.is_none() && d.focus.id.is_none() && !g.modal() {
            if let Some(p) = action_points(win).into_iter().next() {
                d.focus.id = Some(p.id);
                changed = true;
                continue;
            }
        }
        changed |= d.press(&mut g, &PadEvent { pad: String::new(), name, repeat }, now);
    }
    changed |= d.tick(&mut g, now);
    let mut rings = d.rings(&g);
    rings.extend(d.dialog_rings(&g));
    let views = iq_ui::pad::ring_views(&rings);
    let hint = if st.borrow().pad_list.is_empty() || !st.borrow().pad_last { String::new() } else { d.hint(&g) };
    win.global::<crate::InputHints>().set_pad(st.borrow().pad_last);
    if hint != win.get_pad_hint().as_str() {
        win.set_pad_hint(hint.into());
        changed = true;
    }
    {
        let mut a = st.borrow_mut();
        a.pad = Some(d);
        if views != a.pad_rings {
            let rows: Vec<PadRing> = views
                .iter()
                .map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind })
                .collect();
            win.set_pad_rings(slint::ModelRc::new(slint::VecModel::from(rows)));
            a.pad_rings = views;
            changed = true;
        }
    }
    changed
}
