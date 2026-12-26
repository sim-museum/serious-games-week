// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pad::{self, Ctx};
use crate::{Ctl, MainWindow, State};
use biq_core::game::Phase;
use iq_common::zoom::{Rect, Screen};
use iq_pad::buttons::{Buttons, DEFAULT};
use iq_pad::dev::{Button, PadEvent};
use iq_pad::focus::Point;
use iq_pad::ring::{Ring, RingKind};
use iq_pad::screen::{Dispatcher, Global, PadScreen};
use slint::{ComponentHandle, Model};
use std::time::Instant;

pub const BUTTONS: Buttons = Buttons { card: Button::Guide, ..DEFAULT };

pub fn new_dispatcher() -> Dispatcher {
    Dispatcher::new_pointing(2, true, crate::youare::COLOURS[2], crate::youare::SEAT_NAMES[2], BUTTONS)
}

pub fn modal_ctx(c: Ctx) -> bool {
    matches!(
        c,
        Ctx::LeftPrompt | Ctx::Palette | Ctx::Overlay | Ctx::Blunder | Ctx::Panel | Ctx::Busy | Ctx::Eval | Ctx::Files | Ctx::Entry | Ctx::Match | Ctx::MatchEnd | Ctx::Scores | Ctx::Room | Ctx::Review | Ctx::ScoreDialog
    )
}

pub fn is_guest(s: &State) -> bool {
    matches!(s.net.as_ref().map(|n| &n.role), Some(crate::together::Role::Guest(_))) || s.child.is_some()
}

pub fn seat_look(s: &State) -> (i64, bool, u32, String) {
    let me = s.human as usize % 4;
    let guest = is_guest(s);
    let name = s.net.as_ref().map(|n| n.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "You".into());
    (me as i64, !guest, crate::youare::COLOURS[me], name)
}

pub fn call_rect(w: &MainWindow, level: usize, col: usize) -> Rect {
    let (x0, y0, u) = (w.get_bb_x(), w.get_bb_y(), w.get_bb_k());
    let (x, y, cw, ch) = if level == 0 { (18.0 + 80.0 * col as f32, 60.0, 74.0, 38.0) } else { (40.0 + 56.0 * col as f32, 140.0 + 36.0 * (level - 1) as f32, 53.0, 33.0) };
    Rect::new((x0 + x * u) as i32, (y0 + y * u) as i32, (cw * u) as i32, (ch * u) as i32)
}

fn hand_points(w: &MainWindow, south: bool, out: &mut Vec<Point>) {
    let (cards, px, py) = if south { (w.get_south(), w.get_south_px(), w.get_south_y()) } else { (w.get_north(), w.get_north_px(), w.get_north_y()) };
    let cs = w.get_cs();
    let rows: Vec<_> = cards.iter().collect();
    for (i, c) in rows.iter().enumerate() {
        if !c.legal {
            continue;
        }
        let next = rows.get(i + 1).filter(|n| n.y == c.y && n.x > c.x).map(|n| n.x);
        let width = next.map_or(160.0, |nx| nx - c.x) * cs;
        let lift = if c.sel { 14.0 * cs } else { 0.0 };
        let rect = Rect::new((px + c.x * cs) as i32, (py + c.y * cs - lift) as i32, width as i32, (224.0 * cs) as i32);
        out.push(Point::new(&format!("card:{}", c.code), rect, &format!("{}{}", c.rank, c.suit)));
    }
}

fn toolbar_points(w: &MainWindow, s: &State, out: &mut Vec<Point>) {
    let (xs, ws) = (w.get_tb_xs(), w.get_tb_ws());
    let y = w.get_hh() - w.get_bot_h() + 28.0;
    for (i, (on, label)) in pad::toolbar(w).into_iter().enumerate().take(9) {
        let hidden = i == 0 && is_guest(s) && s.net.is_none();
        if let (true, false, Some(x), Some(bw)) = (on, hidden, xs.row_data(i), ws.row_data(i)) {
            out.push(Point::new(&format!("tb:{i}"), Rect::new((12.0 + x) as i32, y as i32, bw as i32, 38), &label));
        }
    }
}

pub fn points_of(w: &MainWindow, s: &State) -> Vec<Point> {
    let c = pad::ctx(s, w);
    let mut v = vec![];
    if modal_ctx(c) || matches!(c, Ctx::Analysis | Ctx::Compare) {
        return v;
    }
    if pad::bidding_turn(w) {
        for level in 0..=7usize {
            for col in 0..if level == 0 { 3 } else { 5 } {
                v.push(Point::new(&format!("bid:{level}:{col}"), call_rect(w, level, col), &pad::bid_label((level, col))));
            }
        }
    }
    if s.game.as_ref().is_some_and(|g| g.phase == Phase::Play) && !s.waiting_next {
        if w.get_play_north() {
            hand_points(w, false, &mut v);
        }
        if w.get_play_south() {
            hand_points(w, true, &mut v);
        }
    }
    toolbar_points(w, s, &mut v);
    v
}

fn focus_id(s: &State, w: &MainWindow) -> Option<String> {
    match pad::ctx(s, w) {
        Ctx::Bidding => Some(format!("bid:{}:{}", s.pad.bid.0, s.pad.bid.1)),
        Ctx::Play => s.sel.map(|c| format!("card:{c}")),
        Ctx::Pointing => Some(format!("tb:{}", s.pad.focus)),
        _ => None,
    }
}

pub fn rings_of(w: &MainWindow, s: &State) -> Vec<Ring> {
    let Some(d) = s.pad.layer.as_ref() else { return vec![] };
    if d.grid_open() {
        return vec![];
    }
    let (_, _, colour, label) = seat_look(s);
    let pts = points_of(w, s);
    let mut v = vec![];
    if pad::ctx(s, w) == Ctx::Analysis && !w.get_zoomed() {
        let f = if (1..=9).contains(&s.an.frame) { s.an.frame as u8 } else { d.pick.framed };
        let (x, y, pw, ph) = crate::analysis_ui::pane_rect(&crate::analysis_ui::geo(w), f);
        v.push(Ring { rect: Rect::new(x, y, pw, ph), colour, label: label.clone(), kind: RingKind::Frame });
    }
    if let Some(p) = focus_id(s, w).and_then(|id| pts.into_iter().find(|p| p.id == id)) {
        v.push(Ring { rect: p.rect, colour, label, kind: RingKind::Focus });
    }
    v
}

pub fn window_rect(w: &MainWindow) -> Rect {
    let sz = w.window().size().to_logical(w.window().scale_factor());
    Rect::new(0, 0, sz.width.round() as i32, sz.height.round() as i32)
}

fn own_points(w: &MainWindow, s: &State) -> Vec<Point> {
    let dy = w.get_menu_h().round() as i32;
    points_of(w, s).into_iter().map(|mut p| {
        p.rect.y += dy;
        p
    }).collect()
}

fn menu_rows(w: &MainWindow, scanned: &[Point]) -> (Vec<Point>, Vec<Point>) {
    use i_slint_backend_testing::ElementQuery;
    let Some(pop) = ElementQuery::from_root(w).match_predicate(|e| e.id().is_some_and(|i| i.as_str().ends_with("::menu-pop"))).find_first() else {
        return (vec![], vec![]);
    };
    let title = pop.accessible_label().map(|t| t.to_string()).unwrap_or_default();
    let menu_h = w.get_menu_h().round() as i32;
    let Some(head) = scanned.iter().find(|p| p.label == title && p.rect.y < menu_h) else { return (vec![], vec![]) };
    let id = pop.id().map(|i| i.to_string()).unwrap_or_default();
    let raw = iq_ui::pointscan::scan(w, Some(&id));
    let at = pop.absolute_position();
    let (dx, dy) = (head.rect.x - at.x.round() as i32, head.rect.y + head.rect.h - at.y.round() as i32);
    let rows = raw
        .iter()
        .filter(|p| !p.label.trim().is_empty())
        .map(|p| {
            let r = Rect::new(p.rect.x + dx, p.rect.y + dy, p.rect.w, p.rect.h);
            Point::new(&iq_ui::pointscan::id_at(r), r, &format!("{title} > {}", p.label))
        })
        .collect();
    (rows, raw)
}

const BOXES: [&str; 4] = ["ScoreDialog", "BidBox", "ReviewPanel", "RoomDialog"];

pub fn grid_points_of(w: &MainWindow, s: &State) -> Vec<Point> {
    let mut v = own_points(w, s);
    for p in scan_points(w) {
        let dup = v.iter().any(|q| {
            let ix = (q.rect.x + q.rect.w).min(p.rect.x + p.rect.w) - q.rect.x.max(p.rect.x);
            let iy = (q.rect.y + q.rect.h).min(p.rect.y + p.rect.h) - q.rect.y.max(p.rect.y);
            let ov = if ix <= 0 || iy <= 0 { 0 } else { ix as i64 * iy as i64 };
            let a = |r: Rect| r.w.max(0) as i64 * r.h.max(0) as i64;
            ov * 10 >= 6 * a(p.rect).min(a(q.rect)).max(1)
        });
        if !dup {
            v.push(p);
        }
    }
    v
}

pub fn scan_points(w: &MainWindow) -> Vec<Point> {
    use i_slint_backend_testing::ElementQuery;
    let mut scanned = iq_ui::pointscan::scan(w, None);
    let cs = w.get_cs();
    let (cw, ch) = ((160.0 * cs).round() as i32, (224.0 * cs).round() as i32);
    scanned.retain(|p| (p.rect.w - cw).abs() > 2 || (p.rect.h - ch).abs() > 2);
    let (rows, raw) = menu_rows(w, &scanned);
    scanned.retain(|p| !raw.iter().any(|r| r.rect == p.rect && r.label == p.label));
    for b in BOXES {
        let Some(e) = ElementQuery::from_root(w).match_predicate(move |e| e.type_name().is_some_and(|t| t.as_str() == b)).find_first() else { continue };
        let (p, z) = (e.absolute_position(), e.size());
        let area = Rect::new(p.x.round() as i32, p.y.round() as i32, z.width.round() as i32, z.height.round() as i32);
        if area.w <= 1 || area.h <= 1 {
            continue;
        }
        let inner = iq_ui::pointscan::scan(w, Some(b));
        scanned.retain(|q| {
            let (cx, cy) = q.rect.center();
            !area.contains(cx, cy) || inner.iter().any(|i| i.rect == q.rect) || q.rect.y < w.get_menu_h() as i32
        });
    }
    if let Some(drop) = rows.iter().map(|r| r.rect).reduce(|a, b| {
        let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
        Rect::new(x0, y0, (a.x + a.w).max(b.x + b.w) - x0, (a.y + a.h).max(b.y + b.h) - y0)
    }) {
        scanned.retain(|q| {
            let (cx, cy) = q.rect.center();
            !drop.contains(cx, cy)
        });
    }
    let all = scanned.clone();
    let holds = |o: &Rect, i: &Rect| i != o && i.x >= o.x && i.y >= o.y && i.x + i.w <= o.x + o.w && i.y + i.h <= o.y + o.h;
    scanned.retain(|p| all.iter().filter(|q| holds(&p.rect, &q.rect)).count() < 2);
    scanned.extend(rows);
    scanned
}

pub fn grid_rings_of(w: &MainWindow, s: &State) -> Vec<Ring> {
    let Some(g) = s.pad.layer.as_ref().and_then(|d| d.grid.as_ref()) else { return vec![] };
    let (_, _, colour, label) = seat_look(s);
    g.rings(window_rect(w), &grid_points_of(w, s), colour, &label)
}

pub fn grid_hint_of(w: &MainWindow, s: &State) -> Option<String> {
    let g = s.pad.layer.as_ref().and_then(|d| d.grid.as_ref())?;
    Some(g.hint(window_rect(w), &grid_points_of(w, s)))
}

pub fn points(ctl: &Ctl, w: &MainWindow) -> Vec<Point> {
    points_of(w, &ctl.shared.lock().unwrap())
}

pub struct BridgePad<'a> {
    pub ctl: &'a Ctl,
    pub w: &'a MainWindow,
}

impl BridgePad<'_> {
    fn ctx(&self) -> Ctx {
        pad::ctx(&self.ctl.shared.lock().unwrap(), self.w)
    }
    fn avail(&self) -> Vec<usize> {
        let s = self.ctl.shared.lock().unwrap();
        [true, s.game.is_some(), s.can_compare()].iter().enumerate().filter(|(_, on)| **on).map(|(i, _)| i).collect()
    }
    fn cur(&self) -> usize {
        let s = self.ctl.shared.lock().unwrap();
        if s.rooms.compare.is_some() {
            2
        } else if s.an.open {
            1
        } else {
            0
        }
    }
}

impl PadScreen for BridgePad<'_> {
    fn modal(&self) -> bool {
        modal_ctx(self.ctx())
    }

    fn screen(&self) -> Screen {
        let mut scr = self.ctl.screen(self.w, false);
        let dy = self.w.get_menu_h().round() as i32;
        scr.height += dy;
        fn down(p: &mut iq_common::zoom::Pane, dy: i32) {
            p.rect.y += dy;
            for c in p.children.iter_mut() {
                down(c, dy);
            }
        }
        for p in scr.panes.iter_mut() {
            down(p, dy);
        }
        scr
    }

    fn points(&self) -> Vec<Point> {
        points_of(self.w, &self.ctl.shared.lock().unwrap())
    }

    fn grid_points(&self) -> Vec<Point> {
        grid_points_of(self.w, &self.ctl.shared.lock().unwrap())
    }

    fn grid_click(&mut self, id: &str) -> bool {
        let done = iq_ui::pointscan::click_id(self.w.window(), id);
        if done {
            self.ctl.show();
        }
        done
    }

    fn activate(&mut self, _seat: i64, id: &str) {
        let parts: Vec<&str> = id.split(':').collect();
        match parts.as_slice() {
            ["bid", l, c] => {
                let bid = (l.parse::<usize>().unwrap_or(1).min(7), c.parse::<usize>().unwrap_or(0).min(4));
                let ok = {
                    let mut s = self.ctl.shared.lock().unwrap();
                    s.pad.bid = bid;
                    pad::bid_ok(&s, bid)
                };
                if ok {
                    self.ctl.human_call(pad::bid_call(bid));
                } else {
                    self.ctl.shared.lock().unwrap().note.status = format!("{} is not a legal call now.", pad::bid_label(bid));
                }
            }
            ["card", code] => {
                if let Ok(code) = code.parse::<u8>() {
                    self.ctl.human_card(code);
                }
            }
            ["tb", i] => {
                if let Ok(i) = i.parse::<usize>() {
                    self.ctl.pad_button(self.w, i);
                }
            }
            _ => {}
        }
        self.ctl.show();
    }

    fn action(&mut self, _seat: i64, b: Button, repeat: bool) -> bool {
        if b == Button::Back && is_guest(&self.ctl.shared.lock().unwrap()) {
            if !repeat {
                self.ctl.youare_pad_view();
            }
            return true;
        }
        self.ctl.pad_ctx_press(self.w, b.name(), repeat);
        true
    }

    fn screens(&self) -> usize {
        if self.ctx() == Ctx::Bidding {
            1
        } else {
            self.avail().len()
        }
    }

    fn current_screen(&self) -> usize {
        let cur = self.cur();
        self.avail().iter().position(|&i| i == cur).unwrap_or(0)
    }

    fn set_screen(&mut self, i: usize) {
        let target = self.avail().get(i).copied().unwrap_or(0);
        self.ctl.pad_screen_go(self.cur(), target);
        self.ctl.show();
    }

    fn zoom(&mut self, digit: Option<u8>) {
        match digit {
            Some(d) => {
                let scr = self.ctl.screen(self.w, false);
                let e = self.ctl.shared.lock().unwrap().zoom.zoom_digit(&scr, d);
                self.ctl.apply_zoom(self.w, e);
            }
            None => {
                self.ctl.shared.lock().unwrap().zoom.restore();
                self.w.set_zoomed(false);
            }
        }
    }

    fn global(&mut self, _seat: i64, g: Global) {
        match g {
            Global::Card => self.ctl.youare_pad_view(),
            Global::Menu { guest: false } => self.ctl.open_palette(),
            Global::Menu { guest: true } => self.ctl.open_seat_palette(),
            Global::Who => {}
        }
    }
}

impl Ctl {
    pub(crate) fn pad_layer(&self, w: &MainWindow, pad: &str, name: &str, repeat: bool, now: Instant) {
        let e = PadEvent { pad: pad.to_string(), name: name.to_string(), repeat };
        if e.stick().is_some() {
            let taken = self.shared.lock().unwrap().pad.layer.take();
            if let Some(mut d) = taken {
                let moved = d.press(&mut BridgePad { ctl: self, w }, &e, now);
                self.shared.lock().unwrap().pad.layer = Some(d);
                if moved {
                    self.show();
                }
            }
            return;
        }
        if !repeat {
            if matches!(name, "lb" | "rb") {
                let pair = iq_ui::padnav::lbrb_pair(&mut self.shared.lock().unwrap().pad.lbrb, name, false, now);
                if pair {
                    self.youare_pad_view();
                }
            } else {
                self.youare_pad_view_end();
            }
        }
        let taken = self.shared.lock().unwrap().pad.layer.take();
        let Some(mut d) = taken else {
            self.pad_ctx_press(w, name, repeat);
            return;
        };
        if d.fallback.is_none() && d.grid.is_none() && matches!(name, "lb" | "rb") {
            self.shared.lock().unwrap().pad.layer = Some(d);
            self.pad_ctx_press(w, name, repeat);
            return;
        }
        let an_open = {
            let s = self.shared.lock().unwrap();
            (d.seat, d.host, d.colour, d.label) = seat_look(&s);
            if (1..=9).contains(&s.an.frame) {
                d.pick.framed = s.an.frame as u8;
            }
            s.an.open
        };
        if d.pick.zoomed.is_some() && !w.get_zoomed() {
            d.pick.zoomed = None;
        } else if d.pick.zoomed.is_none() && an_open && w.get_zoomed() {
            d.pick.zoomed = Some(d.pick.framed);
        }
        let mut g = BridgePad { ctl: self, w };
        d.press(&mut g, &e, now);
        d.buttons = BUTTONS;
        {
            let mut s = self.shared.lock().unwrap();
            if s.an.open {
                s.an.frame = d.pick.framed as usize;
            }
            if !d.note.is_empty() {
                s.note.status = d.note.clone();
            }
            s.pad.layer = Some(d);
        }
        self.show();
    }

    pub(crate) fn pad_layer_tick(&self, w: &MainWindow, now: Instant) -> bool {
        let taken = self.shared.lock().unwrap().pad.layer.take();
        let Some(mut d) = taken else { return false };
        let changed = d.grid_open() && d.tick(&mut BridgePad { ctl: self, w }, now);
        self.shared.lock().unwrap().pad.layer = Some(d);
        changed
    }
}
