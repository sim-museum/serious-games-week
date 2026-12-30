// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::seats::Plan;

pub const ENV: &str = "SGW_WINDOW_TILE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub windows: usize,
    pub slot: usize,
    pub on_monitor: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    GameDefault,
    Window(Tile),
}

pub fn start(tile: Option<Tile>) -> Start {
    match tile {
        Some(t) if t.windows >= 2 => Start::Window(t),
        _ => Start::GameDefault,
    }
}

impl Tile {
    pub fn pair(slot: usize) -> Tile {
        Tile { windows: 2, slot: slot.min(1), on_monitor: 2 }
    }

    pub fn fraction(&self) -> (f64, f64) {
        if self.on_monitor <= 2 {
            (0.55, 0.80)
        } else {
            (0.50, 0.46)
        }
    }

    pub fn rect(&self, mon: (i32, i32, u32, u32)) -> (i32, i32, u32, u32) {
        let (mx, my, mw, mh) = mon;
        let (fw, fh) = self.fraction();
        let (ww, hh) = (((mw as f64) * fw).round().max(320.0) as u32, ((mh as f64) * fh).round().max(240.0) as u32);
        let (free_x, free_y) = ((mw as i32 - ww as i32).max(0), (mh as i32 - hh as i32).max(0));
        let (x, y) = match self.on_monitor {
            0 | 1 => (free_x / 2, free_y / 2),
            2 => (if self.slot % 2 == 0 { 0 } else { free_x }, free_y / 2),
            _ => (if self.slot % 2 == 0 { 0 } else { free_x }, if self.slot < 2 { 0 } else { free_y }),
        };
        (mx + x, my + y, ww, hh)
    }

    pub fn to_env(&self) -> (String, String) {
        (ENV.to_string(), format!("{},{},{}", self.windows, self.slot, self.on_monitor))
    }

    pub fn from_env_with(get: &dyn Fn(&str) -> Option<String>) -> Option<Tile> {
        let v = get(ENV)?;
        let n: Vec<usize> = v.split(',').map(|p| p.trim().parse::<usize>()).collect::<Result<_, _>>().ok()?;
        match n[..] {
            [windows, slot, on_monitor] if windows >= 1 && on_monitor >= 1 && slot < on_monitor => Some(Tile { windows, slot, on_monitor }),
            _ => None,
        }
    }

    pub fn from_env() -> Option<Tile> {
        Tile::from_env_with(&|k| std::env::var(k).ok())
    }
}

pub fn tiles_for(main_screen: i64, copies: &[(i64, i64)]) -> Vec<(Option<i64>, Tile)> {
    if copies.is_empty() {
        return vec![];
    }
    let screens: Vec<(Option<i64>, i64)> = std::iter::once((None, main_screen)).chain(copies.iter().map(|(i, s)| (Some(*i), *s))).collect();
    let windows = screens.len();
    screens
        .iter()
        .enumerate()
        .map(|(k, (who, scr))| {
            let on_monitor = screens.iter().filter(|(_, s)| s == scr).count();
            let slot = screens[..k].iter().filter(|(_, s)| s == scr).count();
            (*who, Tile { windows, slot, on_monitor })
        })
        .collect()
}

pub fn tiles(plan: &Plan) -> Vec<(Option<i64>, Tile)> {
    let main = plan.main_seat().map_or(0, |s| s.screen);
    let copies: Vec<(i64, i64)> = plan.child_seats().iter().map(|s| (s.index, s.screen)).collect();
    tiles_for(main, &copies)
}

pub fn main_tile(t: &[(Option<i64>, Tile)]) -> Option<Tile> {
    t.iter().find(|(w, _)| w.is_none()).map(|(_, t)| *t)
}

pub fn copy_env_entry(t: &[(Option<i64>, Tile)], index: i64) -> Option<(String, String)> {
    t.iter().find(|(w, _)| *w == Some(index)).map(|(_, t)| t.to_env())
}

pub fn copy_env(t: &[(Option<i64>, Tile)], seat: &crate::seats::Seat, host: &str, port: i64, token: &str) -> Vec<(String, String)> {
    let mut v = crate::local::copy_env(seat, host, port, token);
    v.extend(copy_env_entry(t, seat.index));
    v
}

