// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use iq_common::zoom::{cell_of_digit, digit_of_cell};

use crate::dev::Button;
use crate::focus::{nearest, reading_order, Point};
use crate::ring::{Ring, RingKind};
use crate::Rect;

pub const HINT_OPEN: &str = "Press R3 to pick with the pad";
pub const STICK_DIR: f32 = 0.3;
pub const LEVELS: usize = 2;

const ALL: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridKeys {
    pub use_: Button,
    pub back: Button,
    pub sub: Button,
    pub prev: Button,
    pub next: Button,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GridOut {
    Moved,
    Activate(String),
    Empty,
    Closed,
    Pass,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PointGrid {
    pub path: Vec<u8>,
    pub cell: u8,
    pub entered: bool,
    pub at: usize,
    pub stepped: bool,
    pub stick: (f32, f32),
}

pub fn in_area(p: &Point, area: Rect) -> bool {
    let (cx, cy) = p.rect.center();
    if area.contains(cx, cy) {
        return true;
    }
    let r = p.rect;
    let ix = (r.x + r.w).min(area.x + area.w) - r.x.max(area.x);
    let iy = (r.y + r.h).min(area.y + area.h) - r.y.max(area.y);
    if ix <= 0 || iy <= 0 {
        return false;
    }
    (ix as i64 * iy as i64) * 3 >= (r.w.max(1) as i64 * r.h.max(1) as i64)
}

pub fn points_of(points: &[Point], area: Rect) -> Vec<Point> {
    let split = |own: bool| -> Vec<Point> {
        let v: Vec<Point> = points
            .iter()
            .filter(|p| {
                let (cx, cy) = p.rect.center();
                area.contains(cx, cy) == own && in_area(p, area)
            })
            .cloned()
            .collect();
        reading_order(&v).into_iter().map(|i| v[i].clone()).collect()
    };
    let mut v = split(true);
    v.extend(split(false));
    v
}

pub fn wrap_step(from: u8, dx: i32, dy: i32) -> u8 {
    let (c, r) = cell_of(from);
    digit_of_cell((c as i32 + dx).rem_euclid(3) as usize, (r as i32 + dy).rem_euclid(3) as usize)
}

pub fn dpad_path(from: u8, to: u8) -> Vec<Button> {
    let ((c0, r0), (c1, r1)) = (cell_of(from), cell_of(to));
    let mut v = vec![];
    let (dc, dr) = (c1 as i32 - c0 as i32, r1 as i32 - r0 as i32);
    v.extend(std::iter::repeat(if dc < 0 { Button::Left } else { Button::Right }).take(dc.unsigned_abs() as usize));
    v.extend(std::iter::repeat(if dr < 0 { Button::Up } else { Button::Down }).take(dr.unsigned_abs() as usize));
    v
}

pub fn dpad_to(to: u8) -> Vec<Button> {
    dpad_path(5, to)
}

impl PointGrid {
    pub fn open(stepped: bool) -> PointGrid {
        PointGrid { path: vec![], cell: 5, entered: false, at: 0, stepped, stick: (0.0, 0.0) }
    }

    pub fn depth(&self) -> usize {
        self.path.len()
    }

    pub fn level(&self) -> usize {
        self.path.len() + 1
    }

    pub fn steps(&self) -> usize {
        self.path.len() + self.entered as usize
    }

    pub fn area(&self, window: Rect) -> Rect {
        self.path.iter().fold(window, |r, &d| ninth(r, d))
    }

    pub fn target(&self, window: Rect) -> Rect {
        ninth(self.area(window), self.cell)
    }

    pub fn point(&mut self, x: f32, y: f32, _now: Instant) -> bool {
        self.stick = (x, y);
        false
    }

    pub fn tick(&mut self, _now: Instant) -> bool {
        false
    }

    pub fn current_points(&self, window: Rect, points: &[Point]) -> Vec<Point> {
        points_of(points, self.target(window))
    }

    pub fn chosen(&self, window: Rect, points: &[Point]) -> Option<Point> {
        let v = self.current_points(window, points);
        v.get(self.at.min(v.len().saturating_sub(1))).cloned()
    }

    fn from_stick(&self, dx: i32, dy: i32) -> bool {
        dx as f32 * self.stick.0 > STICK_DIR || dy as f32 * self.stick.1 > STICK_DIR
    }

    pub fn press(&mut self, b: Button, k: GridKeys, window: Rect, points: &[Point]) -> GridOut {
        if b == k.back {
            if self.entered {
                (self.entered, self.at) = (false, 0);
                return GridOut::Moved;
            }
            return match self.path.pop() {
                Some(d) => {
                    (self.cell, self.at) = (d, 0);
                    GridOut::Moved
                }
                None => GridOut::Closed,
            };
        }
        let dir = b.dir();
        if let Some((dx, dy)) = dir {
            if self.from_stick(dx, dy) {
                return GridOut::Pass;
            }
        }
        if b == k.sub {
            if self.entered || self.level() >= LEVELS {
                return GridOut::Pass;
            }
            self.path.push(self.cell);
            (self.cell, self.at) = (5, 0);
            return GridOut::Moved;
        }
        let here = self.current_points(window, points);
        if !self.entered {
            if b == k.use_ {
                if here.is_empty() {
                    return GridOut::Empty;
                }
                (self.entered, self.at) = (true, 0);
                return GridOut::Moved;
            }
            if let Some((dx, dy)) = dir {
                (self.cell, self.at) = (wrap_step(self.cell, dx, dy), 0);
                return GridOut::Moved;
            }
            return GridOut::Pass;
        }
        if b == k.use_ {
            return match here.get(self.at.min(here.len().saturating_sub(1))) {
                Some(p) => GridOut::Activate(p.id.clone()),
                None => GridOut::Empty,
            };
        }
        if here.is_empty() {
            return GridOut::Pass;
        }
        let n = here.len() as i64;
        let at = self.at.min(here.len() - 1);
        let cycle = |d: i64| (at as i64 + d).rem_euclid(n) as usize;
        self.at = match b {
            Button::Up | Button::Down => {
                let d = dir.unwrap_or((0, 0));
                nearest(&here, at, d).unwrap_or_else(|| cycle(d.1 as i64))
            }
            x if x == k.next || x == Button::Right => cycle(1),
            x if x == k.prev || x == Button::Left => cycle(-1),
            _ => return GridOut::Pass,
        };
        GridOut::Moved
    }

    pub fn rings(&self, window: Rect, points: &[Point], colour: u32, seat: &str) -> Vec<Ring> {
        let area = self.area(window);
        let mut v: Vec<Ring> = Vec::with_capacity(11);
        if !self.path.is_empty() {
            v.push(Ring { rect: area, colour, label: String::new(), kind: RingKind::Frame });
        }
        for d in ALL {
            v.push(Ring {
                rect: ninth(area, d),
                colour,
                label: d.to_string(),
                kind: if d == self.cell { RingKind::Chosen } else { RingKind::Section },
            });
        }
        if self.entered {
            if let Some(p) = self.chosen(window, points) {
                v.push(Ring { rect: p.rect, colour, label: seat.to_string(), kind: RingKind::Focus });
            }
        }
        v
    }

    pub fn hint(&self, window: Rect, points: &[Point]) -> String {
        let here = self.current_points(window, points);
        let n = here.len();
        let mut place = String::from("Square ");
        for d in &self.path {
            place.push_str(&format!("{d} > "));
        }
        place.push_str(&self.cell.to_string());
        let pad = if self.stepped { "Hat" } else { "D-pad" };
        if !self.entered {
            let what = match n {
                0 => "nothing to click here".to_string(),
                1 => "1 thing to click".to_string(),
                _ => format!("{n} things to click"),
            };
            let finer = if self.level() < LEVELS { "   L3: finer grid" } else { "" };
            let back = if self.path.is_empty() { "B: stop picking" } else { "B: back" };
            return format!("{place}: {what}.   {pad}: choose square   A: points in square{finer}   {back}");
        }
        let what = match self.chosen(window, points) {
            Some(p) if !p.label.is_empty() => format!("{}/{}: {}", self.at.min(n - 1) + 1, n, p.label),
            Some(_) => format!("{}/{}", self.at.min(n - 1) + 1, n),
            None => "nothing to click here".to_string(),
        };
        format!("{place}: {what}.   {pad}: choose point   A: click   B: back")
    }
}

pub fn unreachable(points: &[Point], window: Rect) -> Vec<String> {
    let k = GridKeys { use_: Button::A, back: Button::B, sub: Button::Ls, prev: Button::Lb, next: Button::Rb };
    let mut bad = vec![];
    let walk = |g: &mut PointGrid, to: u8| {
        for b in dpad_to(to) {
            g.press(b, k, window, points);
        }
    };
    let click = |g: &mut PointGrid, id: &str| -> bool {
        let here = g.current_points(window, points);
        let Some(i) = here.iter().position(|q| q.id == id) else { return false };
        if g.press(Button::A, k, window, points) != GridOut::Moved {
            return false;
        }
        for _ in 0..i {
            g.press(Button::Right, k, window, points);
        }
        g.press(Button::A, k, window, points) == GridOut::Activate(id.to_string())
    };
    for p in points {
        let (mut ok1, mut ok2) = (false, false);
        for cell in ALL {
            let mut g = PointGrid::open(false);
            walk(&mut g, cell);
            ok1 |= g.cell == cell && click(&mut g, &p.id);
            for sub in ALL {
                let mut g = PointGrid::open(false);
                walk(&mut g, cell);
                g.press(Button::Ls, k, window, points);
                walk(&mut g, sub);
                ok2 |= g.path == [cell] && g.cell == sub && click(&mut g, &p.id);
            }
        }
        if !(ok1 && ok2) {
            bad.push(p.id.clone());
        }
    }
    bad
}

pub fn ninth(r: Rect, d: u8) -> Rect {
    let (c, row) = cell_of_digit(d).unwrap_or((1, 1));
    let x0 = r.x + r.w * c as i32 / 3;
    let x1 = r.x + r.w * (c as i32 + 1) / 3;
    let y0 = r.y + r.h * row as i32 / 3;
    let y1 = r.y + r.h * (row as i32 + 1) / 3;
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

pub fn digit_at(area: Rect, x: i32, y: i32) -> u8 {
    let (cx, cy) = (x.clamp(area.x, area.x + area.w.max(1) - 1), y.clamp(area.y, area.y + area.h.max(1) - 1));
    (1..=9u8).find(|&d| ninth(area, d).contains(cx, cy)).unwrap_or_else(|| {
        let c = (((x - area.x) * 3) / area.w.max(1)).clamp(0, 2) as usize;
        let r = (((y - area.y) * 3) / area.h.max(1)).clamp(0, 2) as usize;
        digit_of_cell(c, r)
    })
}

pub fn cell_of(d: u8) -> (usize, usize) {
    cell_of_digit(d).unwrap_or((1, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const K: GridKeys = GridKeys { use_: Button::A, back: Button::B, sub: Button::Ls, prev: Button::Lb, next: Button::Rb };
    const W: Rect = Rect { x: 0, y: 0, w: 900, h: 900 };

    fn pts() -> Vec<Point> {
        vec![
            Point::new("menu", Rect::new(10, 5, 60, 20), "Menu"),
            Point::new("ok", Rect::new(805, 805, 30, 20), "OK"),
            Point::new("cancel", Rect::new(850, 805, 30, 20), "Cancel"),
            Point::new("mid", Rect::new(440, 440, 20, 20), "Mid"),
        ]
    }

    fn go(g: &mut PointGrid, to: u8) {
        for b in dpad_path(g.cell, to) {
            assert_eq!(g.press(b, K, W, &pts()), GridOut::Moved);
        }
        assert_eq!(g.cell, to);
    }

    #[test]
    fn ninths_tile_the_area_numpad_style() {
        let w = Rect::new(0, 0, 900, 600);
        assert_eq!(ninth(w, 7), Rect::new(0, 0, 300, 200));
        assert_eq!(ninth(w, 3), Rect::new(600, 400, 300, 200));
        assert_eq!(digit_at(w, 899, 599), 3);
        assert_eq!(digit_at(w, 0, 0), 7);
    }

    #[test]
    fn digit_at_agrees_with_the_ninths_on_their_borders() {
        for a in [Rect::new(0, 0, 1100, 760), Rect::new(0, 0, 366, 253), Rect::new(17, 9, 122, 84)] {
            for x in a.x..a.x + a.w {
                for y in (a.y..a.y + a.h).step_by(3) {
                    assert!(ninth(a, digit_at(a, x, y)).contains(x, y), "{a:?} {x},{y}");
                }
            }
        }
    }

    #[test]
    fn the_board_starts_in_the_middle_and_the_dpad_moves_the_highlight() {
        let mut g = PointGrid::open(false);
        assert_eq!((g.cell, g.level(), g.entered, g.steps()), (5, 1, false, 0));
        for (b, want) in [(Button::Up, 8), (Button::Left, 7), (Button::Down, 4), (Button::Down, 1), (Button::Right, 2), (Button::Right, 3), (Button::Up, 6)] {
            assert_eq!(g.press(b, K, W, &pts()), GridOut::Moved);
            assert_eq!(g.cell, want, "after {b:?}");
        }
        for d in ALL {
            let mut g = PointGrid::open(false);
            go(&mut g, d);
        }
    }

    #[test]
    fn the_dpad_wraps_round_at_the_edges() {
        let mut g = PointGrid::open(false);
        go(&mut g, 7);
        g.press(Button::Left, K, W, &pts());
        assert_eq!(g.cell, 9, "left from the left column: the right column");
        g.press(Button::Up, K, W, &pts());
        assert_eq!(g.cell, 3, "up from the top row: the bottom row");
        g.press(Button::Right, K, W, &pts());
        assert_eq!(g.cell, 1);
        g.press(Button::Down, K, W, &pts());
        assert_eq!(g.cell, 7);
        g.press(Button::Ls, K, W, &pts());
        g.press(Button::Down, K, W, &pts());
        g.press(Button::Down, K, W, &pts());
        assert_eq!(g.cell, 8, "level 2 wraps too");
        for d in ALL {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let mut e = d;
                for _ in 0..3 {
                    e = wrap_step(e, dx, dy);
                }
                assert_eq!(e, d, "three steps one way come back");
            }
        }
    }

    #[test]
    fn no_stick_ever_moves_anything() {
        let t = Instant::now();
        let mut g = PointGrid::open(false);
        let vectors = [(0.9, 0.9), (-1.0, -1.0), (1.0, 0.0), (0.0, -1.0), (-0.7, 0.7), (0.0, 0.0)];
        let before = g.clone();
        for (x, y) in vectors {
            assert!(!g.point(x, y, t));
        }
        assert_eq!((g.cell, g.path.clone(), g.entered, g.at), (before.cell, before.path.clone(), before.entered, before.at));
        for setup in 0..3 {
            let mut g = PointGrid::open(false);
            if setup >= 1 {
                go(&mut g, 3);
                g.press(Button::A, K, W, &pts());
            }
            if setup == 2 {
                g = PointGrid::open(false);
                go(&mut g, 3);
                g.press(Button::Ls, K, W, &pts());
            }
            let snap = (g.cell, g.path.clone(), g.entered, g.at);
            for ((x, y), b) in [((0.9, 0.0), Button::Right), ((-0.9, 0.0), Button::Left), ((0.0, 0.9), Button::Down), ((0.0, -0.9), Button::Up)] {
                g.point(x, y, t);
                assert_eq!(g.press(b, K, W, &pts()), GridOut::Pass, "setup {setup}: {b:?} from the stick");
                g.point(0.0, 0.0, t);
            }
            assert_eq!((g.cell, g.path.clone(), g.entered, g.at), snap, "setup {setup}");
        }
        let mut g = PointGrid::open(false);
        g.point(0.05, -0.05, t);
        assert_eq!(g.press(Button::Right, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.cell, 6);
        g.point(0.9, 0.0, t);
        assert_eq!(g.press(Button::Up, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.cell, 9);
    }

    #[test]
    fn a_traverses_the_square_and_a_again_clicks() {
        let mut g = PointGrid::open(false);
        go(&mut g, 3);
        assert_eq!(g.current_points(W, &pts()).len(), 2);
        assert!(!g.rings(W, &pts(), 0, "").iter().any(|r| r.kind == RingKind::Focus), "no point ring before A");
        assert_eq!(g.press(Button::A, K, W, &pts()), GridOut::Moved);
        assert!(g.entered);
        assert_eq!(g.chosen(W, &pts()).unwrap().id, "ok");
        assert_eq!(g.press(Button::Right, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.chosen(W, &pts()).unwrap().id, "cancel");
        assert_eq!(g.press(Button::Right, K, W, &pts()), GridOut::Moved, "the points wrap round");
        assert_eq!(g.chosen(W, &pts()).unwrap().id, "ok");
        assert_eq!(g.press(Button::Left, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.chosen(W, &pts()).unwrap().id, "cancel");
        assert_eq!(g.press(Button::Rb, K, W, &pts()), GridOut::Moved, "RB steps too");
        assert_eq!(g.chosen(W, &pts()).unwrap().id, "ok");
        assert_eq!(g.cell, 3, "traversing never moves the square");
        assert_eq!(g.press(Button::A, K, W, &pts()), GridOut::Activate("ok".into()));
    }

    #[test]
    fn up_and_down_while_traversing_go_to_the_row_above_or_below() {
        let mut v = vec![];
        for r in 0..3 {
            for c in 0..3 {
                v.push(Point::new(&format!("b{r}{c}"), Rect::new(320 + 90 * c, 320 + 90 * r, 60, 40), ""));
            }
        }
        let mut g = PointGrid::open(false);
        g.press(Button::A, K, W, &v);
        assert_eq!(g.chosen(W, &v).unwrap().id, "b00");
        g.press(Button::Right, K, W, &v);
        g.press(Button::Down, K, W, &v);
        assert_eq!(g.chosen(W, &v).unwrap().id, "b11");
        g.press(Button::Down, K, W, &v);
        assert_eq!(g.chosen(W, &v).unwrap().id, "b21");
        g.press(Button::Down, K, W, &v);
        assert_eq!(g.chosen(W, &v).unwrap().id, "b22", "nothing below: the next in reading order");
        g.press(Button::Right, K, W, &v);
        assert_eq!(g.chosen(W, &v).unwrap().id, "b00", "past the last: the first");
        g.press(Button::Up, K, W, &v);
        assert_eq!(g.chosen(W, &v).unwrap().id, "b22", "nothing above the first: the previous, the last");
    }

    #[test]
    fn an_empty_square_is_not_taken() {
        let mut g = PointGrid::open(false);
        go(&mut g, 8);
        assert_eq!(g.press(Button::A, K, W, &pts()), GridOut::Empty);
        assert!(!g.entered);
        assert_eq!(g.steps(), 0);
    }

    #[test]
    fn l3_makes_a_finer_board_inside_the_square() {
        let mut g = PointGrid::open(false);
        go(&mut g, 3);
        assert_eq!(g.press(Button::Ls, K, W, &pts()), GridOut::Moved);
        assert_eq!((g.path.clone(), g.cell, g.entered, g.level()), (vec![3], 5, false, 2));
        assert_eq!(g.area(W), Rect::new(600, 600, 300, 300));
        go(&mut g, 3);
        assert_eq!(g.target(W), Rect::new(800, 800, 100, 100));
        assert!(g.hint(W, &pts()).starts_with("Square 3 > 3: 2 things to click."), "{}", g.hint(W, &pts()));
        assert_eq!(g.press(Button::A, K, W, &pts()), GridOut::Moved);
        g.press(Button::Right, K, W, &pts());
        assert_eq!(g.press(Button::A, K, W, &pts()), GridOut::Activate("cancel".into()));
    }

    #[test]
    fn there_are_exactly_two_levels() {
        let mut g = PointGrid::open(false);
        assert_eq!(g.press(Button::Ls, K, W, &pts()), GridOut::Moved);
        let snap = g.clone();
        assert_eq!(g.press(Button::Ls, K, W, &pts()), GridOut::Pass);
        assert_eq!(g, snap);
        assert_eq!(g.level(), LEVELS);
        assert!(!g.hint(W, &pts()).contains("L3"), "no L3 offered on the finer board");
        let mut g = PointGrid::open(false);
        g.press(Button::A, K, W, &pts());
        let snap = g.clone();
        assert_eq!(g.press(Button::Ls, K, W, &pts()), GridOut::Pass);
        assert_eq!(g, snap);
    }

    #[test]
    fn b_backs_up_one_level_at_every_step() {
        let mut g = PointGrid::open(false);
        go(&mut g, 3);
        g.press(Button::Ls, K, W, &pts());
        go(&mut g, 7);
        go(&mut g, 3);
        g.press(Button::A, K, W, &pts());
        g.press(Button::Right, K, W, &pts());
        assert_eq!((g.path.clone(), g.cell, g.entered, g.steps()), (vec![3], 3, true, 2));
        assert!(g.hint(W, &pts()).starts_with("Square 3 > 3: 2/2: Cancel."), "{}", g.hint(W, &pts()));
        assert_eq!(g.press(Button::B, K, W, &pts()), GridOut::Moved);
        assert_eq!((g.path.clone(), g.cell, g.entered), (vec![3], 3, false));
        go(&mut g, 1);
        assert_eq!(g.press(Button::B, K, W, &pts()), GridOut::Moved);
        assert_eq!((g.path.clone(), g.cell, g.entered), (vec![], 3, false));
        assert!(g.hint(W, &pts()).contains("B: stop picking"));
        g.press(Button::A, K, W, &pts());
        assert_eq!(g.press(Button::B, K, W, &pts()), GridOut::Moved);
        assert_eq!((g.path.clone(), g.cell, g.entered), (vec![], 3, false));
        assert_eq!(g.press(Button::B, K, W, &pts()), GridOut::Closed);
    }

    #[test]
    fn b_right_after_r3_ends_pick_mode() {
        let mut g = PointGrid::open(false);
        assert_eq!(g.press(Button::B, K, W, &pts()), GridOut::Closed);
    }

    #[test]
    fn the_hint_names_the_keys_of_each_step() {
        let mut g = PointGrid::open(false);
        go(&mut g, 3);
        assert_eq!(g.hint(W, &pts()), "Square 3: 2 things to click.   D-pad: choose square   A: points in square   L3: finer grid   B: stop picking");
        g.press(Button::A, K, W, &pts());
        assert_eq!(g.hint(W, &pts()), "Square 3: 1/2: OK.   D-pad: choose point   A: click   B: back");
        g.press(Button::B, K, W, &pts());
        g.press(Button::Ls, K, W, &pts());
        assert_eq!(g.hint(W, &pts()), "Square 3 > 5: nothing to click here.   D-pad: choose square   A: points in square   B: back");
        assert!(PointGrid::open(true).hint(W, &pts()).contains("Hat: choose square"));
    }

    #[test]
    fn a_button_the_square_covers_is_reachable_from_that_square() {
        let p = Point::new("wide", Rect::new(100, 100, 400, 40), "Wide");
        assert!(in_area(&p, ninth(W, 8)));
        assert!(in_area(&p, ninth(W, 7)), "half of it lies in square 7 (centre in 8)");
        assert!(!in_area(&p, ninth(W, 9)));
    }

    #[test]
    fn every_point_is_reachable_at_both_levels() {
        let mut v = pts();
        v.push(Point::new("wide", Rect::new(100, 100, 400, 40), "Wide"));
        v.push(Point::new("corner", Rect::new(0, 0, 5, 5), "Corner"));
        v.push(Point::new("tiny", Rect::new(899, 899, 1, 1), "Tiny"));
        assert_eq!(unreachable(&v, W), Vec::<String>::new());
    }

    #[test]
    fn dpad_paths_reach_every_square() {
        for from in ALL {
            for to in ALL {
                let mut g = PointGrid::open(false);
                g.cell = from;
                for b in dpad_path(from, to) {
                    g.press(b, K, W, &pts());
                }
                assert_eq!(g.cell, to, "{from} -> {to}");
            }
        }
    }

    #[test]
    fn a_flight_stick_steps_squares_with_the_hat_then_points() {
        let mut g = PointGrid::open(true);
        assert_eq!(g.press(Button::Right, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.press(Button::Down, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.cell, 3);
        assert_eq!(g.press(Button::A, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.press(Button::Right, K, W, &pts()), GridOut::Moved);
        assert_eq!(g.press(Button::A, K, W, &pts()), GridOut::Activate("cancel".into()));
    }

    #[test]
    fn rings_show_nine_squares_the_chosen_one_and_while_traversing_the_point() {
        let mut g = PointGrid::open(false);
        go(&mut g, 3);
        let r = g.rings(W, &pts(), 0xff0000, "You");
        assert_eq!(r.iter().filter(|x| x.kind == RingKind::Section || x.kind == RingKind::Chosen).count(), 9);
        assert_eq!(r.iter().find(|x| x.kind == RingKind::Chosen).unwrap().label, "3");
        g.press(Button::A, K, W, &pts());
        let r = g.rings(W, &pts(), 0xff0000, "You");
        assert_eq!(r.iter().find(|x| x.kind == RingKind::Focus).unwrap().rect, Rect::new(805, 805, 30, 20));
        g.press(Button::B, K, W, &pts());
        g.press(Button::Ls, K, W, &pts());
        let r = g.rings(W, &pts(), 0xff0000, "You");
        assert!(r.iter().any(|x| x.kind == RingKind::Frame && x.rect == Rect::new(600, 600, 300, 300)), "the split square is outlined");
    }
}
