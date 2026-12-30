// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use slint::Model;

use iq_common::zoom::{Rect, Screen};
use iq_pad::dev::{Button, PadEvent};
use iq_pad::focus::Point;
use iq_pad::screen::{Dialog, DialogAct, Dispatcher, Global, PadScreen};
use iq_ui::dialogpad;

use crate::dialogs::{self, Top};
use kramnik::together::Together;
use kramnik::{Color, Kind};

use crate::together_ui::HostAdapter;
use crate::{App, MainWindow, PadRing};

pub struct KramnikPad<'a> {
    pub win: &'a MainWindow,
    pub st: &'a Rc<RefCell<App>>,
    pub by: Option<Color>,
    pub guest: bool,
    pub path: String,
}

fn id_of(sq: usize) -> String {
    format!("sq{sq}")
}

pub fn square_points(win: &MainWindow, a: &App) -> Vec<Point> {
    let (bx, by, bw, bh) = (win.get_board_x(), win.get_board_y(), win.get_board_w(), win.get_board_h());
    let mut v = Vec::with_capacity(64);
    if a.scene.on {
        for sq in 0..64 {
            let (cx, cy) = a.scene.pixel_of(sq, 0.0, bw, bh);
            let nb = if sq & 7 < 7 { sq + 1 } else { sq - 1 };
            let (nx, ny) = a.scene.pixel_of(nb, 0.0, bw, bh);
            let d = ((nx - cx).powi(2) + (ny - cy).powi(2)).sqrt().max(10.0) * 0.9;
            v.push(Point::new(&id_of(sq), Rect::new((bx + cx - d / 2.0) as i32, (by + cy - d / 2.0) as i32, d as i32, d as i32), &sqname_of(sq)));
        }
        return v;
    }
    let side = bw.min(bh);
    let s = side / 9.1;
    let ox = bx + (bw - side) / 2.0 + s * 0.55;
    let oy = by + (bh - side) / 2.0 + s * 0.55;
    for sq in 0..64 {
        let cell = if a.orient == Color::W { sq } else { 63 - sq };
        let (c, r) = ((cell % 8) as f32, (cell / 8) as f32);
        v.push(Point::new(&id_of(sq), Rect::new((ox + c * s) as i32, (oy + r * s) as i32, s as i32, s as i32), &sqname_of(sq)));
    }
    v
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
    let w = slint::ComponentHandle::window(win);
    s.height = w.size().to_logical(w.scale_factor()).height.round() as i32;
    s
}

fn rect_of(b: &crate::PadBox) -> Rect {
    Rect::new(b.x as i32, b.y as i32, b.w as i32, b.h as i32)
}

pub fn command_points(win: &MainWindow, guest: bool) -> Vec<Point> {
    let mut v = vec![];
    let mut add = |id: &str, b: crate::PadBox, name: &str| {
        if b.w > 0.0 && b.h > 0.0 {
            v.push(Point::new(id, rect_of(&b), name));
        }
    };
    if win.get_can_undo() {
        add("undo", win.get_r_undo(), "Undo");
    }
    add("flip", win.get_r_flip(), "Flip");
    add("stop", win.get_r_stop(), "Stop watching");
    if win.get_can_end() {
        add("draw", win.get_r_draw(), "Offer draw");
        add("resign", win.get_r_resign(), "Resign");
    }
    if win.get_offer_open() {
        add("accept", win.get_r_accept(), "Accept");
        add("decline", win.get_r_decline(), "Decline");
    }
    if guest {
        return v;
    }
    add("new", win.get_r_new(), "New game");
    add("save", win.get_r_save(), "Save PGN");
    add("load", win.get_r_load(), "Load PGN");
    if win.get_ana_visible() {
        let ana = win.get_ana();
        let (top, pane) = (win.get_ana_ticks_box(), win.get_col_top() + win.get_col_h());
        let (wb_x, wb_r) = (win.get_wb_x(), win.get_wb_x() + win.get_wb_w());
        let inside = |x: f32, y: f32, w: f32, h: f32| x >= wb_x - 1.0 && x + w <= wb_r + 1.0 && y >= win.get_col_top() - 1.0 && y + h <= pane + 1.0;
        let cw = top.w;
        if ana.allowed && cw > 0.0 {
            for i in 0..8 {
                let (fx, fw, row) = tick_cell(i, cw);
                let (x, y, w, h) = (top.x + cw * fx, top.y - win.get_menu_height() + row as f32 * 26.0, cw * fw, 26.0);
                if inside(x, y, w, h) {
                    v.push(Point::new(&format!("tick{i}"), Rect::new(x as i32, y as i32, w as i32, h as i32), &format!("Analysis: {i}")));
                }
            }
        }
        let rows = |y0: f32, n: usize, id: &str, what: &str, v: &mut Vec<Point>| {
            for i in 0..n {
                let (x, y, w, h) = (top.x, y0 - win.get_menu_height() + 28.0 + i as f32 * 25.0, cw, 25.0);
                if inside(x, y, w, h) {
                    v.push(Point::new(&format!("{id}{i}"), Rect::new(x as i32, y as i32, w as i32, h as i32), &format!("{what} {}", i + 1)));
                }
            }
        };
        use slint::Model;
        if ana.book_on {
            rows(win.get_ana_book_y(), ana.book_rows.row_count(), "book", "Book move", &mut v);
        }
        if ana.moves_on && ana.cands_on {
            rows(win.get_ana_cand_y(), ana.cands.row_count(), "cand", "Suggested move", &mut v);
        }
    }
    v
}

fn sqname_of(sq: usize) -> String {
    kramnik::sqname(sq)
}

fn home_of(a: &App, by: Option<Color>) -> usize {
    let side = by.unwrap_or(if a.game.mode == kramnik::Mode::Human { a.game.turn } else { a.game.human });
    (0..64).find(|&i| matches!(a.game.board[i], Some(p) if p.color == side && p.kind == Kind::K)).unwrap_or(28)
}

fn side_of(st: &Rc<RefCell<App>>, path: &str) -> Option<Color> {
    let mut a = st.borrow_mut();
    let pc = a.together.drivers.iter().find(|(p, _)| p == path).map(|(_, c)| *c)?;
    let h = HostAdapter(&mut *a);
    Some(Together::pad_colour(&h, pc))
}

impl KramnikPad<'_> {
    fn ensure_focus(&self, d: &mut Dispatcher) {
        if self.modal() {
            return;
        }
        let a = self.st.borrow();
        let mut pts = square_points(self.win, &a);
        pts.extend(command_points(self.win, self.guest));
        if d.focus.current(&pts).is_none() {
            d.focus.id = Some(id_of(home_of(&a, self.by)));
        }
    }
}

impl KramnikPad<'_> {
    fn activate_command(&mut self, point: &str) {
        let mut a = self.st.borrow_mut();
        let host_only = matches!(point, "new" | "save" | "load") || point.starts_with("tick") || point.starts_with("book") || point.starts_with("cand");
        if self.guest && host_only {
            return;
        }
        let num = |p: &str| point.strip_prefix(p).and_then(|n| n.parse::<usize>().ok());
        match point {
            "undo" => a.undo(),
            "flip" => a.flip(),
            "draw" => a.offer_draw(),
            "resign" => a.request_resign(),
            "accept" => a.accept_draw(),
            "decline" => a.decline_draw(),
            "new" => a.new_game(),
            "save" => crate::open_dialog(&mut a, 1),
            "load" => crate::open_dialog(&mut a, 2),
            "stop" => a.leave_network(),
            _ => {
                if let Some(i) = num("tick") {
                    let on = self.win.get_ana().ticks.row_data(i).unwrap_or(false);
                    if let Some((k, _)) = crate::aids::TICKS.get(i) {
                        a.set_aid(k, !on);
                    }
                } else if let Some(i) = num("book") {
                    a.book_play(i);
                } else if let Some(i) = num("cand") {
                    a.cand_play(i);
                }
            }
        }
    }
}

pub trait DialogWin {
    fn dialog(&self, key: &str) -> Dialog;
    fn activate(&self, id: &str) -> bool;
    fn back(&self) -> bool;
    fn scroll(&self, pages: i32) -> bool;
    fn set_rings(&self, rows: Vec<PadRing>);
    fn grid_points(&self) -> Vec<Point>;
    fn click(&self, id: &str) -> bool;
}

macro_rules! dialog_win {
    ($t:ty) => {
        impl DialogWin for $t {
            fn dialog(&self, key: &str) -> Dialog {
                dialogpad::dialog(self, key, None)
            }
            fn activate(&self, id: &str) -> bool {
                dialogpad::activate(self, None, id)
            }
            fn back(&self) -> bool {
                dialogpad::back(self, None)
            }
            fn scroll(&self, pages: i32) -> bool {
                dialogpad::scroll(self, None, pages)
            }
            fn set_rings(&self, rows: Vec<PadRing>) {
                self.set_pad_rings(slint::ModelRc::new(slint::VecModel::from(rows)));
            }
            fn grid_points(&self) -> Vec<Point> {
                iq_ui::pointscan::scan(self, None)
            }
            fn click(&self, id: &str) -> bool {
                iq_ui::pointscan::click_id(slint::ComponentHandle::window(self), id)
            }
        }
    };
}
dialog_win!(crate::PostGameWindow);
dialog_win!(crate::RatingWindow);
dialog_win!(crate::AcademyWindow);

dialog_win!(crate::GameViewerWindow);

fn with_top<R>(f: impl FnOnce(&dyn DialogWin, Top) -> R) -> Option<R> {
    let top = dialogs::top_window()?;
    match top {
        Top::Viewer => crate::viewer::with_viewer_window(|w| f(w, top)),
        Top::Post => dialogs::with_post_window(|w| f(w, top)),
        Top::Rating => dialogs::with_rating_window(|w| f(w, top)),
        Top::Academy(k) => dialogs::with_academy_window(k, |w| f(w, top)),
    }
}

fn top_key(top: Top) -> String {
    match top {
        Top::Viewer => "viewer".into(),
        Top::Post => "post".into(),
        Top::Rating => "rating".into(),
        Top::Academy(k) => format!("academy{k}"),
    }
}

impl PadScreen for KramnikPad<'_> {
    fn dialog(&self) -> Option<Dialog> {
        let a = self.st.borrow();
        if a.palette.is_some() || a.dialog > 0 || a.card_open || a.about_open {
            return None;
        }
        drop(a);
        with_top(|w, top| w.dialog(&top_key(top)))
    }
    fn dialog_activate(&mut self, _seat: i64, id: &str) {
        with_top(|w, _| w.activate(id));
    }
    fn dialog_act(&mut self, _seat: i64, act: DialogAct) {
        let closed = with_top(|w, _| match act {
            DialogAct::Back => w.back(),
            DialogAct::Scroll(p) => {
                w.scroll(p);
                true
            }
        });
        if act == DialogAct::Back && closed == Some(false) {
            match dialogs::top_window() {
                Some(Top::Viewer) => self.st.borrow_mut().close_viewer(),
                Some(Top::Post) => self.st.borrow_mut().close_post(),
                Some(Top::Rating) => dialogs::hide_rating(),
                Some(Top::Academy(k)) => dialogs::hide_academy(k),
                None => {}
            }
        }
    }
    fn modal(&self) -> bool {
        self.st.borrow().pad_nav_open()
    }

    fn dialog_is_window(&self) -> bool {
        true
    }
    fn dialog_grid_points(&self, d: &Dialog) -> Vec<Point> {
        with_top(|w, _| w.grid_points()).unwrap_or_else(|| d.points.clone())
    }
    fn grid_points(&self) -> Vec<Point> {
        if self.modal() {
            return iq_ui::pointscan::scan(self.win, None);
        }
        iq_ui::pointscan::merged(self.win, None, self.points())
    }
    fn grid_click(&mut self, id: &str) -> bool {
        if self.dialog().is_some() {
            return with_top(|w, _| w.click(id)).unwrap_or(false);
        }
        iq_ui::pointscan::click_id(slint::ComponentHandle::window(self.win), id)
    }

    fn screen(&self) -> Screen {
        pad_screen(self.win)
    }

    fn points(&self) -> Vec<Point> {
        let mut v = square_points(self.win, &self.st.borrow());
        v.extend(command_points(self.win, self.guest));
        let off = top_off(self.win);
        for p in &mut v {
            p.rect.y += off;
        }
        v
    }

    fn activate(&mut self, _seat: i64, point: &str) {
        if !point.starts_with("sq") {
            self.activate_command(point);
            return;
        }
        let Some(i) = point.strip_prefix("sq").and_then(|n| n.parse::<usize>().ok()).filter(|&i| i < 64) else { return };
        let mut a = self.st.borrow_mut();
        match self.by {
            Some(c) => {
                if a.game.turn != c {
                    return;
                }
                a.click_square_by(i, Some(if c == Color::W { "w" } else { "b" }));
            }
            None => a.click_square_by(i, None),
        }
    }

    fn action(&mut self, _seat: i64, b: Button, _repeat: bool) -> bool {
        if self.modal() {
            crate::padnav::press(self.win, self.st, b.name());
            return true;
        }
        let mut a = self.st.borrow_mut();
        if !a.pending.is_empty() {
            match b {
                Button::A => {
                    let m = a.pending[0];
                    a.try_move(m);
                }
                Button::B => a.pending.clear(),
                _ => {}
            }
            return true;
        }
        match b {
            Button::B => {
                a.selected = None;
                a.targets.clear();
                true
            }
            Button::Lt | Button::Rt => {
                a.pane_text_step(if b == Button::Rt { 1 } else { -1 });
                true
            }
            _ => false,
        }
    }

    fn global(&mut self, _seat: i64, g: Global) {
        let mut a = self.st.borrow_mut();
        match g {
            Global::Card => {
                let at = a.pad_help_at();
                a.toggle_help(at);
            }
            Global::Who => a.who_until = Some(Instant::now() + iq_ui::padnav::WHO_FOR),
            Global::Menu { guest: true } => crate::open_seat_menu(self.win, &mut a, &self.path),
            Global::Menu { guest: false } => crate::open_palette(self.win, &mut a),
        }
    }
}

thread_local! {
    static DIALOG_RINGS: RefCell<(Option<String>, Vec<iq_ui::pad::RingView>)> = const { RefCell::new((None, Vec::new())) };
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
        let label = match (two, side_of(st, path)) {
            (true, Some(Color::W)) => "White",
            (true, Some(Color::B)) => "Black",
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
        let guest = st.borrow().pad_is_guest(&path);
        pads[i].1.host = !guest;
        let mut g = KramnikPad { win, st, by: side_of(st, &path), guest, path: path.clone() };
        g.ensure_focus(&mut pads[i].1);
        changed |= pads[i].1.press(&mut g, &PadEvent { pad: path.clone(), name, repeat }, now);
    }
    let drivers: Vec<String> = if keys_only { vec![] } else { st.borrow().together.drivers.iter().map(|(p, _)| p.clone()).collect() };
    for path in drivers {
        let i = find(&mut pads, &path);
        let guest = st.borrow().pad_is_guest(&path);
        let g = KramnikPad { win, st, by: side_of(st, &path), guest, path: path.clone() };
        g.ensure_focus(&mut pads[i].1);
    }
    let mut views = vec![];
    let mut dialog_views = vec![];
    let mut grid_hint = String::new();
    for (path, d) in pads.iter_mut() {
        let guest = st.borrow().pad_is_guest(path);
        d.host = !guest;
        let mut g = KramnikPad { win, st, by: side_of(st, path), guest, path: path.clone() };
        changed |= d.tick(&mut g, now);
        if d.grid_open() && grid_hint.is_empty() {
            grid_hint = d.hint(&g);
        }
        views.extend(iq_ui::pad::ring_views(&d.rings(&g)));
        dialog_views.extend(iq_ui::pad::ring_views(&d.dialog_rings(&g)));
    }
    let top = dialogs::top_window();
    let key = top.map(top_key);
    let changed_dialog = DIALOG_RINGS.with(|c| {
        let mut c = c.borrow_mut();
        let new = (key.clone(), dialog_views.clone());
        if *c != new {
            *c = new;
            true
        } else {
            false
        }
    });
    if changed_dialog {
        let rows: Vec<PadRing> = dialog_views
            .iter()
            .map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind })
            .collect();
        with_top(|w, _| w.set_rings(rows));
        changed = true;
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

pub fn tick_cell(i: usize, cw: f32) -> (f32, f32, usize) {
    if cw < 440.0 {
        ((i % 2) as f32 * 0.5, 0.5, i / 2)
    } else {
        let (fx, fw) = [(0.0, 0.38), (0.38, 0.30), (0.68, 0.32)][i % 3];
        (fx, fw, i / 3)
    }
}
