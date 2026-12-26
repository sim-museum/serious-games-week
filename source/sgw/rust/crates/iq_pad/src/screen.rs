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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buttons::DEFAULT;

    use iq_common::zoom::Pane;
    use std::time::Duration;

    #[derive(Default)]
    struct Game {
        screen: usize,
        zoomed: Option<u8>,
        log: Vec<String>,
        takes_x: bool,
        modal: bool,
        dialog: Option<Vec<&'static str>>,
    }

    impl PadScreen for Game {
        fn dialog(&self) -> Option<Dialog> {
            let b = self.dialog.as_ref()?;
            let points = b.iter().enumerate().map(|(i, l)| Point::new(&format!("d{i}"), Rect::new(20 + 120 * i as i32, 400, 100, 30), l)).collect();
            Some(Dialog { key: b.join("|"), window: Rect::new(0, 0, 550, 460), points })
        }
        fn dialog_activate(&mut self, seat: i64, id: &str) {
            self.log.push(format!("{seat}:dialog {id}"));
        }
        fn dialog_act(&mut self, seat: i64, act: DialogAct) {
            self.log.push(format!("{seat}:{act:?}"));
        }
        fn modal(&self) -> bool {
            self.modal
        }
        fn default_point(&self) -> Option<String> {
            Some("primary".into())
        }
        fn screen(&self) -> Screen {
            let mut s = Screen::new(900, 900);
            if self.screen == 1 {
                for d in 1..=9u8 {
                    let r = crate::grid::ninth(Rect::new(0, 0, 900, 900), d);
                    s = s.pane(Pane::new(&format!("p{d}"), r.x, r.y, r.w, r.h));
                }
                let cells: Vec<(u8, String)> = (1..=9u8).map(|d| (d, format!("p{d}"))).collect();
                let refs: Vec<(u8, &str)> = cells.iter().map(|(d, s)| (*d, s.as_str())).collect();
                s = s.with_cells(&refs);
            }
            s
        }
        fn points(&self) -> Vec<Point> {
            if self.screen == 1 {
                return vec![];
            }
            vec![Point::new("fold", Rect::new(805, 805, 40, 20), "Fold"), Point::new("call", Rect::new(850, 805, 40, 20), "Call")]
        }
        fn activate(&mut self, seat: i64, point: &str) {
            self.log.push(format!("{seat}:{point}"));
        }
        fn action(&mut self, _seat: i64, b: Button, _r: bool) -> bool {
            if self.modal || (self.takes_x && b == Button::X) {
                self.log.push(b.name().into());
                return true;
            }
            false
        }
        fn screens(&self) -> usize {
            2
        }
        fn current_screen(&self) -> usize {
            self.screen
        }
        fn set_screen(&mut self, i: usize) {
            self.screen = i;
        }
        fn zoom(&mut self, d: Option<u8>) {
            self.zoomed = d;
        }
        fn global(&mut self, seat: i64, g: Global) {
            self.log.push(format!("{seat}:{g:?}"));
        }
    }

    fn ev(name: &str) -> PadEvent {
        PadEvent { pad: "gilrs:1".into(), name: name.into(), repeat: false }
    }

    #[test]
    fn a_dialog_is_a_pad_screen_of_its_own() {
        let mut g = Game { dialog: Some(vec!["Game summary", "Play Cindy Lam", "Close"]), modal: true, ..Default::default() };
        let mut d = Dispatcher::new(0, true, 0xff0000, "P1", DEFAULT);
        let t = Instant::now();
        let r = d.dialog_rings(&g);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].rect, Rect::new(20, 400, 100, 30));
        assert!(d.rings(&g).is_empty());
        for (press, want) in [("right", "d1"), ("right", "d2"), ("left", "d1")] {
            assert!(d.press(&mut g, &ev(press), t));
            assert_eq!(d.dialog_focus.id.as_deref(), Some(want), "after {press}");
        }
        d.press(&mut g, &ev("a"), t);
        d.press(&mut g, &ev("rb"), t);
        d.press(&mut g, &ev("a"), t);
        d.press(&mut g, &ev("b"), t);
        d.press(&mut g, &ev("rt"), t);
        d.press(&mut g, &ev("lt"), t);
        d.press(&mut g, &ev("start"), t);
        assert_eq!(g.log, ["0:dialog d1", "0:dialog d2", "0:Back", "0:Scroll(1)", "0:Scroll(-1)"], "Start opens no menu over a dialog");
        g.dialog = Some(vec!["Yes", "No"]);
        d.press(&mut g, &ev("a"), t);
        assert_eq!(g.log.last().unwrap(), "0:dialog d0");
        d.press(&mut g, &ev("right"), t);
        g.dialog = None;
        d.tick(&mut g, t);
        g.dialog = Some(vec!["Yes", "No"]);
        d.press(&mut g, &ev("a"), t);
        assert_eq!(g.log.last().unwrap(), "0:dialog d0", "reopened: the ring is back on Yes");
    }

    #[test]
    fn the_grid_works_inside_a_dialog() {
        let mut g = Game { dialog: Some(vec!["OK", "Cancel"]), ..Default::default() };
        let mut d = Dispatcher::new(0, true, 0xff0000, "P1", DEFAULT);
        let t = Instant::now();
        d.press(&mut g, &ev("rs"), t);
        assert!(d.grid.is_some());
        assert!(!d.dialog_rings(&g).is_empty(), "the grid is drawn in the dialog");
        for p in ["left", "a", "right", "a"] {
            d.press(&mut g, &ev(p), t);
        }
        assert_eq!(g.log, ["0:dialog d1"]);
        assert!(d.grid.is_none(), "the grid closes after the press");
        assert!(!g.log.iter().any(|l| l == "0:fold" || l == "0:call"), "never the window behind");
    }

    #[test]
    fn y_switches_screens_and_the_help_screen_is_a_pick_board() {
        let (mut g, t) = (Game::default(), Instant::now());
        let mut d = Dispatcher::new(2, false, 0x3366ff, "Ben", DEFAULT);
        d.press(&mut g, &ev("y"), t);
        assert_eq!(g.screen, 1);
        assert_eq!(d.rings(&g).iter().find(|r| r.kind == RingKind::Frame).map(|r| r.rect), Some(Rect::new(300, 300, 300, 300)));
        d.press(&mut g, &ev("up"), t);
        d.press(&mut g, &ev("a"), t);
        assert_eq!(g.zoomed, Some(8));
        d.press(&mut g, &ev("a"), t);
        assert_eq!(g.zoomed, None);
        d.press(&mut g, &ev("b"), t);
        assert_eq!(g.screen, 0);
        d.press(&mut g, &ev("y"), t);
        d.press(&mut g, &ev("y"), t);
        assert_eq!(g.screen, 0);
    }

    #[test]
    fn the_focus_moves_and_a_uses_it() {
        let (mut g, t) = (Game::default(), Instant::now());
        let mut d = Dispatcher::new(2, false, 0x3366ff, "Ben", DEFAULT);
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &ev("a"), t);
        assert_eq!(g.log, ["2:call"]);
        assert_eq!(d.rings(&g)[0].kind, RingKind::Focus);
    }

    #[test]
    fn a_with_no_focus_uses_the_default_point() {
        let (mut g, t) = (Game::default(), Instant::now());
        Dispatcher::new(0, true, 0, "Host", DEFAULT).press(&mut g, &ev("a"), t);
        assert_eq!(g.log, ["0:primary"]);
    }

    #[test]
    fn a_dialog_takes_start_y_and_the_d_pad_but_not_the_chords() {
        let (mut g, t) = (Game { modal: true, ..Default::default() }, Instant::now());
        let mut d = Dispatcher::new(0, true, 0, "Host", DEFAULT);
        for b in ["start", "y", "down", "a"] {
            d.press(&mut g, &ev(b), t);
        }
        assert_eq!(g.log, ["start", "y", "down", "a"]);
        assert_eq!(g.screen, 0);
        d.press(&mut g, &ev("rs"), t + Duration::from_secs(1));
        assert!(d.grid.is_some(), "R3 opens the grid over a box of the game's own too");
    }

    #[test]
    fn the_game_reads_its_own_buttons_first() {
        let (mut g, t) = (Game { takes_x: true, ..Default::default() }, Instant::now());
        let mut d = Dispatcher::new(0, true, 0, "Host", DEFAULT);
        d.press(&mut g, &ev("x"), t);
        assert_eq!(g.log, ["x"]);
    }

    #[test]
    fn start_is_the_game_menu_for_the_host_and_the_seat_menu_for_a_guest() {
        let (mut g, t) = (Game::default(), Instant::now());
        Dispatcher::new(0, true, 0, "Host", DEFAULT).press(&mut g, &ev("start"), t);
        Dispatcher::new(1, false, 0, "Ann", DEFAULT).press(&mut g, &ev("start"), t);
        assert_eq!(g.log, ["0:Menu { guest: false }", "1:Menu { guest: true }"]);
    }

    fn joy(name: &str) -> PadEvent {
        PadEvent { pad: "evdev:/dev/input/by-id/x".into(), name: name.into(), repeat: false }
    }

    #[test]
    fn back_is_the_card_at_once_and_nothing_but_r3_starts_pick_mode() {
        let (mut g, t) = (Game::default(), Instant::now());
        let mut d = Dispatcher::new(1, false, 0, "Ann", DEFAULT);
        d.press(&mut g, &ev("back"), t);
        let mut j = Dispatcher::new(1, false, 0, "Ann", DEFAULT);
        j.press(&mut g, &joy("back"), t);
        assert_eq!(g.log, ["1:Card", "1:Card"]);
        j.press(&mut g, &joy("a"), t + Duration::from_millis(50));
        assert!(j.grid.is_none(), "Back then A on a flight stick does not start pick mode");
        let mut g = Game::default();
        let mut d = Dispatcher::new(0, true, 0, "You", DEFAULT);
        for (i, n) in ["a", "b", "x", "y", "lb", "rb", "lt", "rt", "back", "start", "guide", "ls", "up", "down", "left", "right"].iter().enumerate() {
            d.press(&mut g, &ev(n), t + Duration::from_secs(i as u64));
            d.press(&mut g, &stick(0.9, 0.9), t);
            d.tick(&mut g, t + Duration::from_secs(i as u64 + 1));
            assert!(d.grid.is_none(), "{n} started pick mode");
        }
        assert!(d.fallback.is_none(), "the old board never opens");
    }

    #[test]
    fn no_pad_means_pick_mode_is_never_active() {
        let (mut g, t) = (Game::default(), Instant::now());
        let mut d = Dispatcher::new(0, true, 0, "You", DEFAULT);
        for i in 0..50 {
            d.tick(&mut g, t + Duration::from_millis(100 * i));
            assert!(!d.grid_open());
        }
        assert!(d.rings(&g).iter().all(|r| r.kind != RingKind::Section && r.kind != RingKind::Chosen));
    }

    fn stick(x: f32, y: f32) -> PadEvent {
        crate::dev::stick_event("gilrs:1", x, y)
    }

    #[test]
    fn the_sticks_never_move_the_grid_and_nothing_leaks_into_the_game() {
        let (mut g, t) = (Game { modal: true, ..Default::default() }, Instant::now());
        let mut d = Dispatcher::new(0, true, 0, "You", DEFAULT);
        d.press(&mut g, &stick(0.9, 0.0), t);
        d.press(&mut g, &ev("rs"), t);
        assert!(!d.press(&mut g, &stick(0.95, 0.0), t), "a stick event never redraws");
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &PadEvent { repeat: true, ..ev("right") }, t);
        for (x, y) in [(0.0, 0.9), (-0.9, -0.9), (0.0, -1.0)] {
            d.press(&mut g, &stick(x, y), t);
        }
        d.press(&mut g, &ev("up"), t);
        d.press(&mut g, &stick(0.0, 0.0), t);
        assert_eq!(d.grid.as_ref().unwrap().cell, 5, "nothing moved");
        d.press(&mut g, &ev("down"), t);
        assert_eq!(d.grid.as_ref().unwrap().cell, 2);
        assert!(g.log.is_empty(), "nothing reached the game: {:?}", g.log);
        d.press(&mut g, &ev("b"), t);
        assert!(d.grid.is_none());
        d.press(&mut g, &ev("down"), t);
        assert_eq!(g.log, ["down"]);
    }

    #[test]
    fn r3_dpad_a_dpad_a_clicks_a_point() {
        let (mut g, t) = (Game::default(), Instant::now());
        let mut d = Dispatcher::new_pointing(0, true, 0xff0000, "You", DEFAULT);
        assert_eq!(d.hint(&g), "Press R3 to pick with the pad");
        d.press(&mut g, &ev("ls"), t);
        assert!(d.grid.is_none(), "L3 alone opens nothing");
        d.press(&mut g, &ev("rs"), t + Duration::from_secs(1));
        assert!(d.grid.is_some(), "R3 opens it");
        d.press(&mut g, &ev("rs"), t + Duration::from_secs(1));
        assert!(d.grid.is_none(), "R3 again closes it");
        d.press(&mut g, &ev("rs"), t + Duration::from_secs(2));
        assert_eq!(d.rings(&g).iter().filter(|r| r.kind == RingKind::Chosen).count(), 1);
        assert_eq!(d.grid.as_ref().unwrap().cell, 5, "the middle square first");
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &ev("down"), t);
        assert_eq!(d.grid.as_ref().unwrap().cell, 3);
        assert!(d.hint(&g).contains("2 things to click"), "{}", d.hint(&g));
        d.press(&mut g, &ev("a"), t);
        assert!(d.grid.as_ref().unwrap().entered, "A: the points of the square");
        assert!(d.hint(&g).contains("Fold"), "{}", d.hint(&g));
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &ev("a"), t);
        assert_eq!(g.log, vec!["0:call"]);
        assert!(d.grid.is_none(), "the click closes the grid");
        d.press(&mut g, &ev("rs"), t + Duration::from_secs(3));
        d.press(&mut g, &ev("down"), t);
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &ev("ls"), t + Duration::from_secs(3));
        d.press(&mut g, &ev("up"), t);
        d.press(&mut g, &ev("left"), t);
        let gr = d.grid.as_ref().unwrap();
        assert_eq!((gr.path.clone(), gr.cell), (vec![3], 7));
        d.press(&mut g, &ev("ls"), t);
        assert_eq!(d.grid.as_ref().unwrap().level(), 2, "L3 again: still two levels");
        d.press(&mut g, &ev("a"), t);
        assert_eq!(d.note, "Nothing to click here.");
        d.press(&mut g, &ev("down"), t);
        d.press(&mut g, &ev("down"), t);
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &ev("right"), t);
        d.press(&mut g, &ev("a"), t);
        assert!(d.grid.as_ref().unwrap().entered);
        d.press(&mut g, &ev("b"), t);
        assert_eq!(d.grid.as_ref().unwrap().level(), 2);
        d.press(&mut g, &ev("b"), t);
        assert_eq!(d.grid.as_ref().unwrap().level(), 1);
        assert_eq!(d.grid.as_ref().unwrap().cell, 3);
        d.press(&mut g, &ev("b"), t);
        assert!(d.grid.is_none(), "B on the first board ends pick mode");
        assert_eq!(g.log, vec!["0:call"], "nothing else was clicked");
    }

    #[test]
    fn a_flight_stick_starts_with_its_r3_and_steps_with_the_hat() {
        let (mut g, t) = (Game::default(), Instant::now());
        let mut d = Dispatcher::new_pointing(0, true, 0, "You", DEFAULT);
        let e = |n: &str| PadEvent { pad: "evdev:/dev/input/by-id/x".into(), name: n.into(), repeat: false };
        d.press(&mut g, &e("rs"), t);
        assert!(d.grid.as_ref().is_some_and(|g| g.stepped));
        d.press(&mut g, &e("right"), t);
        d.press(&mut g, &e("down"), t);
        d.press(&mut g, &e("a"), t);
        d.press(&mut g, &e("a"), t);
        assert_eq!(g.log, vec!["0:fold"]);
    }
}
