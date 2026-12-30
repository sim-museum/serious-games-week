// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use iq_common::zoom::Screen;

use crate::buttons::{Buttons, ChordSpotter};
use crate::dev::{Button, PadEvent};
use crate::grid::{GridKeys, GridOut, PointGrid};
use crate::focus::{Focus, Point};
use crate::pick::{PickBoard, PickOut};
use crate::ring::{Ring, RingKind};
use crate::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Global {
    Card,
    Menu { guest: bool },
    Who,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dialog {
    pub key: String,
    pub window: Rect,
    pub points: Vec<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAct {
    Back,
    Scroll(i32),
}

pub trait PadScreen {
    fn dialog(&self) -> Option<Dialog> {
        None
    }
    fn dialog_start(&self) -> Option<String> {
        None
    }
    fn dialog_activate(&mut self, _seat: i64, _id: &str) {}
    fn dialog_act(&mut self, _seat: i64, _act: DialogAct) {}
    fn modal(&self) -> bool {
        false
    }
    fn default_point(&self) -> Option<String> {
        None
    }
    fn screen(&self) -> Screen;
    fn points(&self) -> Vec<Point>;
    fn grid_points(&self) -> Vec<Point> {
        self.points()
    }
    fn dialog_grid_points(&self, d: &Dialog) -> Vec<Point> {
        d.points.clone()
    }
    fn dialog_is_window(&self) -> bool {
        false
    }
    fn grid_click(&mut self, _id: &str) -> bool {
        false
    }
    fn activate(&mut self, seat: i64, point: &str);
    fn action(&mut self, _seat: i64, _b: Button, _repeat: bool) -> bool {
        false
    }
    fn screens(&self) -> usize {
        1
    }
    fn current_screen(&self) -> usize {
        0
    }
    fn set_screen(&mut self, _i: usize) {}
    fn zoom(&mut self, _digit: Option<u8>) {}
    fn global(&mut self, _seat: i64, _g: Global) {}
}

#[derive(Clone, Debug)]
pub struct Dispatcher {
    pub seat: i64,
    pub host: bool,
    pub colour: u32,
    pub label: String,
    pub buttons: Buttons,
    pub focus: Focus,
    pub pick: PickBoard,
    pub fallback: Option<std::convert::Infallible>,
    pub joystick: bool,
    pub grid: Option<PointGrid>,
    pub last_stick: (f32, f32),
    pub dialog_focus: Focus,
    dialog_key: String,
    pub note: String,
    who_chord: ChordSpotter,
}

impl Dispatcher {
    pub fn new(seat: i64, host: bool, colour: u32, label: &str, buttons: Buttons) -> Dispatcher {
        Dispatcher {
            seat, host, colour, label: label.to_string(), buttons,
            focus: Focus::default(), pick: PickBoard::default(), fallback: None, joystick: false, grid: None, last_stick: (0.0, 0.0), note: String::new(),
            dialog_focus: Focus::default(), dialog_key: String::new(),
            who_chord: ChordSpotter::default(),
        }
    }

    pub fn new_pointing(seat: i64, host: bool, colour: u32, label: &str, buttons: Buttons) -> Dispatcher {
        Dispatcher::new(seat, host, colour, label, buttons)
    }

    fn grid_scene(&self, game: &dyn PadScreen) -> (Rect, Vec<Point>) {
        let w = game.screen().window();
        match game.dialog() {
            Some(d) => {
                let inside = !game.dialog_is_window() && d.window != w && d.window.x >= w.x && d.window.y >= w.y && d.window.x + d.window.w <= w.x + w.w && d.window.y + d.window.h <= w.y + w.h;
                (if inside { w } else { d.window }, game.dialog_grid_points(&d))
            }
            None => (w, game.grid_points()),
        }
    }

    pub fn hint(&self, game: &dyn PadScreen) -> String {
        match &self.grid {
            Some(g) => {
                let (w, pts) = self.grid_scene(game);
                g.hint(w, &pts)
            }
            None => crate::grid::HINT_OPEN.to_string(),
        }
    }

    pub fn grid_open(&self) -> bool {
        self.grid.is_some()
    }

    pub fn press(&mut self, game: &mut dyn PadScreen, e: &PadEvent, now: Instant) -> bool {
        if e.pad.starts_with("evdev:") {
            self.joystick = true;
        }
        if let Some((x, y)) = e.stick() {
            self.last_stick = (x, y);
            return self.grid.as_mut().is_some_and(|g| g.point(x, y, now));
        }
        let Some(b) = e.button() else { return false };
        let k = self.buttons;
        self.note.clear();
        if !e.repeat {
            if b == k.open {
                self.grid = if self.grid.is_some() {
                    None
                } else {
                    let mut g = PointGrid::open(self.joystick);
                    g.stick = self.last_stick;
                    Some(g)
                };
                return true;
            }
            if self.who_chord.press(b, k.who, now) {
                game.global(self.seat, Global::Who);
                return true;
            }
            if b == k.card {
                game.global(self.seat, Global::Card);
                return true;
            }
            if b == k.menu && !game.modal() && game.dialog().is_none() {
                game.global(self.seat, Global::Menu { guest: !self.host });
                return true;
            }
        }
        let dialog = game.dialog();
        if dialog.is_none() {
            self.dialog_key.clear();
        }
        if self.grid.is_some() {
            let (window, pts) = self.grid_scene(game);
            let keys = GridKeys { use_: k.use_, back: k.back, sub: k.sub, prev: k.prev, next: k.next };
            let out = self.grid.as_mut().map_or(GridOut::Pass, |g| g.press(b, keys, window, &pts));
            match out {
                GridOut::Activate(id) => {
                    self.grid = None;
                    if game.grid_click(&id) {
                    } else if dialog.is_some() {
                        game.dialog_activate(self.seat, &id);
                    } else {
                        game.activate(self.seat, &id);
                    }
                }
                GridOut::Closed => self.grid = None,
                GridOut::Empty => self.note = "Nothing to click here.".into(),
                GridOut::Moved | GridOut::Pass => {}
            }
            return true;
        }
        if let Some(d) = dialog {
            return self.dialog_press(game, &d, b, e.repeat);
        }
        if game.modal() {
            return game.action(self.seat, b, e.repeat);
        }
        if b == k.screens && !e.repeat && game.screens() > 1 {
            let next = (game.current_screen() + 1) % game.screens();
            game.zoom(None);
            game.set_screen(next);
            self.pick = PickBoard::default();
            return true;
        }
        let scr = game.screen();
        if let Some(cells) = &scr.cells {
            let panes: Vec<u8> = cells.keys().copied().collect();
            match self.pick.press(b, k.use_, k.back, &panes) {
                PickOut::Zoom(d) => {
                    game.zoom(Some(d));
                    return true;
                }
                PickOut::Unzoom => {
                    game.zoom(None);
                    return true;
                }
                PickOut::Leave => {
                    if game.current_screen() != 0 {
                        game.set_screen(0);
                        self.pick = PickBoard::default();
                    }
                    return true;
                }
                PickOut::Framed(_) | PickOut::Held => return true,
                PickOut::Pass => {}
            }
        }
        if game.action(self.seat, b, e.repeat) {
            return true;
        }
        let pts = game.points();
        if let Some(d) = b.dir() {
            return self.focus.step(&pts, d);
        }
        if b == k.prev || b == k.next {
            return self.focus.cycle(&pts, if b == k.next { 1 } else { -1 });
        }
        if b == k.use_ && !e.repeat {
            if let Some(id) = self.focus.current(&pts).map(|p| p.id.clone()).or_else(|| game.default_point()) {
                game.activate(self.seat, &id);
                return true;
            }
        }
        false
    }

    fn dialog_press(&mut self, game: &mut dyn PadScreen, d: &Dialog, b: Button, repeat: bool) -> bool {
        let k = self.buttons;
        if d.key != self.dialog_key {
            self.dialog_key = d.key.clone();
            self.dialog_focus = start_focus(&d.points, game.dialog_start());
        }
        if let Some(dir) = b.dir() {
            return self.dialog_focus.step(&d.points, dir);
        }
        if b == k.prev || b == k.next {
            return self.dialog_focus.cycle(&d.points, if b == k.next { 1 } else { -1 });
        }
        if b == k.use_ && !repeat {
            return match self.dialog_focus.current(&d.points).map(|p| p.id.clone()) {
                Some(id) => {
                    game.dialog_activate(self.seat, &id);
                    true
                }
                None => false,
            };
        }
        if b == k.back && !repeat {
            game.dialog_act(self.seat, DialogAct::Back);
            return true;
        }
        match b {
            Button::Lt => game.dialog_act(self.seat, DialogAct::Scroll(-1)),
            Button::Rt => game.dialog_act(self.seat, DialogAct::Scroll(1)),
            _ => return false,
        }
        true
    }

    pub fn dialog_rings(&self, game: &dyn PadScreen) -> Vec<Ring> {
        let Some(d) = game.dialog() else { return vec![] };
        if let Some(g) = &self.grid {
            let (w, pts) = self.grid_scene(game);
            return g.rings(w, &pts, self.colour, &self.label);
        }
        let f = if d.key == self.dialog_key { self.dialog_focus.clone() } else { start_focus(&d.points, game.dialog_start()) };
        f.current(&d.points)
            .map(|p| vec![Ring { rect: p.rect, colour: self.colour, label: self.label.clone(), kind: RingKind::Focus }])
            .unwrap_or_default()
    }

    pub fn tick(&mut self, game: &mut dyn PadScreen, now: Instant) -> bool {
        if !self.dialog_key.is_empty() && game.dialog().is_none() {
            self.dialog_key.clear();
        }
        if self.grid.as_mut().is_some_and(|g| g.tick(now)) {
            return true;
        }
        false
    }

    pub fn rings(&self, game: &dyn PadScreen) -> Vec<Ring> {
        if game.dialog().is_some() {
            return vec![];
        }
        if let Some(g) = &self.grid {
            let (w, pts) = self.grid_scene(game);
            return g.rings(w, &pts, self.colour, &self.label);
        }
        let scr = game.screen();
        let pts = game.points();
        let mut v = vec![];
        if let (Some(cells), None) = (&scr.cells, self.pick.zoomed) {
            if let Some(p) = cells.get(&self.pick.framed).and_then(|id| scr.find(id)) {
                v.push(Ring { rect: p.rect, colour: self.colour, label: self.label.clone(), kind: RingKind::Frame });
            }
        }
        if let Some(p) = self.focus.current(&pts) {
            v.push(Ring { rect: p.rect, colour: self.colour, label: self.label.clone(), kind: RingKind::Focus });
        }
        v
    }
}

fn start_focus(points: &[Point], start: Option<String>) -> Focus {
    if let Some(id) = start.filter(|id| points.iter().any(|p| &p.id == id)) {
        return Focus { id: Some(id) };
    }
    let mut f = Focus::default();
    f.step(points, (0, 1));
    f
}

