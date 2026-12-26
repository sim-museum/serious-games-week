// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use go::sgf::Colour;
use iq_common::zoom::{Rect, Screen};
use iq_pad::dev::{Button, PadEvent};
use iq_pad::focus::Point;
use iq_pad::screen::{Dialog, DialogAct, Dispatcher, Global, PadScreen};
use iq_ui::dialogpad;

use crate::{view, App, MainWindow, PadRing};

pub struct GoPad<'a> {
    pub win: &'a MainWindow,
    pub st: &'a Rc<RefCell<App>>,
    pub by: Option<Colour>,
    pub guest: bool,
    pub aids: bool,
    pub path: String,
}

fn id_of(x: i32, y: i32) -> String {
    format!("p{x}_{y}")
}

pub fn board_points(win: &MainWindow, a: &App) -> Vec<Point> {
    let (bx, by) = a.board_dims();
    let grid = win.get_grid().max(1);
    let (x0, y0) = (win.get_g_x0(), win.get_g_y0());
    let rot = (a.rotation % 4) as u8;
    let mut v = Vec::with_capacity((bx * by + 1) as usize);
    for y in 0..by {
        for x in 0..bx {
            let (c, r) = view::to_display(rot, (bx, by), x, y);
            let cx = x0 + c as f32 * grid as f32;
            let cy = y0 - r as f32 * grid as f32;
            let g = grid as f32;
            v.push(Point::new(&id_of(x, y), Rect::new((cx - g / 2.0) as i32, (cy - g / 2.0) as i32, grid, grid), &format!("{x},{y}")));
        }
    }
    if win.get_zen() == 0 && !win.get_watcher() {
        let nk = win.get_nk();
        let y = win.get_hh() - win.get_bar() + (win.get_bar() - 30.0) / 2.0;
        v.push(Point::new("pass", Rect::new((30.0 * nk) as i32, y as i32, (58.0 * nk) as i32, 30), "Pass"));
    }
    v
}

fn rect_of(b: &crate::PadBox) -> Option<Rect> {
    (b.w > 0.0 && b.h > 0.0).then(|| Rect::new(b.x as i32, b.y as i32, b.w as i32, b.h as i32))
}

pub fn command_points(win: &MainWindow, guest: bool) -> Vec<Point> {
    use slint::Model;
    let mut v = vec![];
    if win.get_can_undo() {
        if let Some(r) = rect_of(&win.get_r_undo()) {
            v.push(Point::new("undo", r, "Undo"));
        }
    }
    if let Some(r) = rect_of(&win.get_r_resign()) {
        v.push(Point::new("resign", r, "Resign"));
    }
    if guest {
        return v;
    }
    let boxes = win.get_aid_boxes();
    let n = if win.get_analysis_switch() { 6 } else { 5 };
    for (i, id) in [1, 2, 3, 4, 5, 10].into_iter().enumerate().take(n) {
        if let Some(r) = boxes.row_data(i).as_ref().and_then(rect_of) {
            v.push(Point::new(&format!("aid{id}"), r, &format!("Analysis {id}")));
        }
    }
    let tabs = win.get_tab_boxes();
    let graph = win.get_analysis_shown() && win.get_analysis_note().is_empty();
    for i in (0..3).filter(|_| graph) {
        if let Some(r) = tabs.row_data(i).as_ref().and_then(rect_of) {
            v.push(Point::new(&format!("tab{i}"), r, &format!("Graph {}", i + 1)));
        }
    }
    v.extend(review_points(win));
    v
}

pub fn review_points(win: &MainWindow) -> Vec<Point> {
    use slint::Model;
    let (on, over) = (win.get_review_on(), win.get_game_over());
    if !on && !over {
        return vec![];
    }
    let row_a = on && (win.get_review_note_on() || win.get_review_keys() || win.get_review_var() != 0);
    let boxes = win.get_rv_boxes();
    let shown = [row_a && win.get_review_keys(), row_a && win.get_review_keys(), row_a && win.get_review_var() != 0, true, true, over];
    let names = ["Previous key moment", "Next key moment", "Engine's line", "Save game", "Replay", "Commentary"];
    let mut v = vec![];
    for i in 0..6 {
        if !shown[i] {
            continue;
        }
        if let Some(r) = boxes.row_data(i).as_ref().and_then(rect_of) {
            v.push(Point::new(&format!("rv{i}"), r, names[i]));
        }
    }
    v
}

fn home_of(a: &App) -> String {
    let (bx, by) = a.board_dims();
    id_of(bx / 2, by / 2)
}

impl GoPad<'_> {
    fn ensure_focus(&self, d: &mut Dispatcher) {
        if self.modal() {
            return;
        }
        let a = self.st.borrow();
        let mut pts = board_points(self.win, &a);
        pts.extend(command_points(self.win, !self.aids));
        if d.focus.current(&pts).is_none() {
            d.focus.id = Some(home_of(&a));
        }
    }
}

impl GoPad<'_> {
    fn box_of(&self) -> Option<(&'static str, &'static str)> {
        let a = self.st.borrow();
        if a.palette.is_some() || a.menu_open || a.form.is_some() || a.fb.is_some() || a.card_open {
            return None;
        }
        match a.dialog {
            3 => Some(("new-game", "MainWindow::m3")),
            4 => Some(("about", "AboutDialog")),
            5 => Some(("message", "MainWindow::m5")),
            7 => Some(("commentary", "MainWindow::m7")),
            _ => None,
        }
    }
}

impl PadScreen for GoPad<'_> {
    fn dialog(&self) -> Option<Dialog> {
        let (key, c) = self.box_of()?;
        dialogpad::dialog_under(self.win, key, c)
    }

    fn dialog_activate(&mut self, _seat: i64, id: &str) {
        if let Some((_, c)) = self.box_of() {
            dialogpad::activate_under(self.win, c, id);
        }
    }

    fn dialog_act(&mut self, _seat: i64, act: DialogAct) {
        let Some((_, c)) = self.box_of() else { return };
        match act {
            DialogAct::Back => {
                if !dialogpad::back_under(self.win, c) {
                    self.win.invoke_dialog_cancel();
                }
            }
            DialogAct::Scroll(p) => {
                dialogpad::scroll_under(self.win, c, p);
            }
        }
    }

    fn modal(&self) -> bool {
        self.st.borrow().pad_nav_open()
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
        iq_ui::pointscan::click_id(slint::ComponentHandle::window(self.win), id)
    }

    fn screen(&self) -> Screen {
        crate::screen(self.win, false)
    }

    fn points(&self) -> Vec<Point> {
        let mut v = board_points(self.win, &self.st.borrow());
        v.extend(command_points(self.win, !self.aids));
        v
    }

    fn activate(&mut self, _seat: i64, point: &str) {
        match point {
            "undo" => return self.win.invoke_undo(),
            "resign" => return self.win.invoke_resign(),
            _ => {}
        }
        if !self.guest {
            match point {
                "rv0" => return self.win.invoke_review_prev(),
                "rv1" => return self.win.invoke_review_next(),
                "rv2" => return self.win.invoke_review_var_clicked(),
                "rv3" => return self.win.invoke_save_game_clicked(),
                "rv4" => return self.win.invoke_replay_clicked(),
                "rv5" => return self.win.invoke_commentary_clicked(),
                _ => {}
            }
        }
        let host_cmd = point.strip_prefix("aid").and_then(|n| n.parse::<i32>().ok()).map(|n| (true, n)).or_else(|| point.strip_prefix("tab").and_then(|n| n.parse::<i32>().ok()).map(|n| (false, n)));
        if let Some((aid, n)) = host_cmd {
            if !self.aids {
                return;
            }
            if aid {
                self.win.invoke_toggle(n);
            } else {
                self.win.set_graph_tab(n);
            }
            return;
        }
        let mut a = self.st.borrow_mut();
        if self.by.is_some_and(|c| a.next_player() != c) {
            return;
        }
        if point == "pass" {
            a.pass();
        } else if let Some((x, y)) = point.strip_prefix('p').and_then(|t| t.split_once('_')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) {
            a.play_at(x, y);
        }
    }

    fn action(&mut self, seat: i64, b: Button, repeat: bool) -> bool {
        if self.modal() {
            crate::padnav::press(self.win, self.st, b.name());
            return true;
        }
        match b {
            Button::X => {
                if !repeat {
                    self.activate(seat, "pass");
                }
                true
            }
            Button::Lt | Button::Rt if !self.guest && (self.win.get_review_on() || self.win.get_play_mode() == 1) => {
                {
                    let mut a = self.st.borrow_mut();
                    a.nav(if b == Button::Lt { -1 } else { 1 });
                }
                crate::sync(self.win, self.st);
                true
            }
            _ => false,
        }
    }

    fn global(&mut self, _seat: i64, g: Global) {
        match g {
            Global::Card => self.st.borrow_mut().toggle_card(),
            Global::Who => self.st.borrow_mut().who_until = Some(Instant::now() + iq_ui::padnav::WHO_FOR),
            Global::Menu { guest: false } => crate::padnav::press(self.win, self.st, "start"),
            Global::Menu { guest: true } => {
                self.st.borrow_mut().seat_menu = Some(self.path.clone());
                self.win.set_menu_open(true);
                crate::sync(self.win, self.st);
                let first = crate::padnav::menu_first_stop(self.win);
                let mut a = self.st.borrow_mut();
                a.menu_sel = first;
                a.menu_open = true;
                self.win.set_menu_sel(first as i32);
            }
        }
    }
}

pub fn run(win: &MainWindow, st: &Rc<RefCell<App>>, queue: Vec<(String, String, bool)>) -> bool {
    let now = Instant::now();
    let mut changed = false;
    let keys_only = {
        let a = st.borrow();
        !a.controls.takes_pads() && a.lobby.is_none()
    };
    if keys_only {
        st.borrow_mut().pads.clear();
    }
    let mut pads = std::mem::take(&mut st.borrow_mut().pads);
    let find = |pads: &mut Vec<(String, Dispatcher)>, path: &str| -> usize {
        if let Some(i) = pads.iter().position(|(p, _)| p == path) {
            return i;
        }
        let n = pads.len();
        let two = st.borrow().together.drivers.len() > 1;
        let colour = iq_ui::pad::rgb(iq_sgwplay::lobby::SEAT_COLOURS[n % 4]);
        let label = match (two, st.borrow().pad_side_of(path)) {
            (true, Some(Colour::B)) => "Black",
            (true, Some(Colour::W)) => "White",
            _ => "You",
        };
        pads.push((path.to_string(), Dispatcher::new_pointing(n as i64, true, colour, label, iq_pad::buttons::DEFAULT)));
        n
    };
    for (path, name, repeat) in queue {
        if st.borrow().help.open {
            if !repeat || matches!(name.as_str(), "up" | "down" | "left" | "right") {
                st.borrow_mut().help_pad(&name);
                changed = true;
            }
            continue;
        }
        let i = find(&mut pads, &path);
        let by = st.borrow().pad_side_of(&path);
        let guest = st.borrow().pad_is_guest(&path);
        pads[i].1.host = !guest;
        let mut g = GoPad { win, st, by, guest, aids: st.borrow().pad_owns_aids(&path), path: path.clone() };
        g.ensure_focus(&mut pads[i].1);
        changed |= pads[i].1.press(&mut g, &PadEvent { pad: path.clone(), name, repeat }, now);
    }
    let drivers: Vec<String> = if keys_only { vec![] } else { st.borrow().together.drivers.iter().map(|(p, _)| p.clone()).collect() };
    for path in drivers {
        let i = find(&mut pads, &path);
        let by = st.borrow().pad_side_of(&path);
        let guest = st.borrow().pad_is_guest(&path);
        GoPad { win, st, by, guest, aids: st.borrow().pad_owns_aids(&path), path: path.clone() }.ensure_focus(&mut pads[i].1);
    }
    let mut views = vec![];
    let mut grid_hint = String::new();
    for (path, d) in pads.iter_mut() {
        let by = st.borrow().pad_side_of(path);
        let guest = st.borrow().pad_is_guest(path);
        d.host = !guest;
        let mut g = GoPad { win, st, by, guest, aids: st.borrow().pad_owns_aids(&path), path: path.clone() };
        changed |= d.tick(&mut g, now);
        if d.grid_open() && grid_hint.is_empty() {
            grid_hint = d.hint(&g);
        }
        let mut rings = d.rings(&g);
        rings.extend(d.dialog_rings(&g));
        views.extend(iq_ui::pad::ring_views(&rings));
    }
    let mut a = st.borrow_mut();
    a.pads = pads;
    if a.pad_grid_hint != grid_hint {
        a.pad_grid_hint = grid_hint;
        changed = true;
    }
    if views != a.pad_rings {
        let rows: Vec<PadRing> = views
            .iter()
            .map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind })
            .collect();
        win.set_pad_rings(slint::ModelRc::new(slint::VecModel::from(rows)));
        a.pad_rings = views;
        changed = true;
    }
    changed
}
