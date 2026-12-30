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

