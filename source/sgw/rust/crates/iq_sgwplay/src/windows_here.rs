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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seats::Seat;

    #[test]
    fn one_person_keeps_the_game_default_two_or_more_get_windows() {
        assert_eq!(start(None), Start::GameDefault);
        assert_eq!(start(Some(Tile { windows: 1, slot: 0, on_monitor: 1 })), Start::GameDefault);
        let t = Tile::pair(1);
        assert_eq!(start(Some(t)), Start::Window(t));
        assert!(tiles_for(0, &[]).is_empty());
        let mut p = Plan::new("poker", "local", vec![Seat::with(0, "here", "keyboard", 0), Seat::new(1)]);
        assert!(tiles(&p).is_empty() && main_tile(&tiles(&p)).is_none(), "one player: the game's own start");
        p.seats[1] = Seat::with(1, "here", "/dev/input/js0", 1);
        let t = tiles(&p);
        assert_eq!(t, vec![(None, Tile { windows: 2, slot: 0, on_monitor: 1 }), (Some(1), Tile { windows: 2, slot: 0, on_monitor: 1 })]);
        assert_eq!(start(main_tile(&t)), Start::Window(Tile { windows: 2, slot: 0, on_monitor: 1 }));
        p.share_screen = true;
        assert!(tiles(&p).is_empty());
    }

    #[test]
    fn places_side_by_side_and_in_a_grid() {
        let mon = (1920, 0, 1920, 1080);
        let both = tiles_for(0, &[(1, 0)]);
        let (a, b) = (both[0].1, both[1].1);
        assert_eq!((a.slot, a.on_monitor, b.slot, b.on_monitor), (0, 2, 1, 2));
        assert_eq!(a.rect(mon), (1920, 108, 1056, 864));
        assert_eq!(b.rect(mon), (1920 + 864, 108, 1056, 864));
        let alone = Tile { windows: 2, slot: 0, on_monitor: 1 };
        assert_eq!(alone.rect(mon), (1920 + 432, 108, 1056, 864));
        let four = tiles_for(0, &[(1, 0), (2, 0), (3, 0)]);
        let r: Vec<_> = four.iter().map(|(_, t)| t.rect((0, 0, 2560, 1440))).collect();
        assert_eq!(r, vec![(0, 0, 1280, 662), (1280, 0, 1280, 662), (0, 778, 1280, 662), (1280, 778, 1280, 662)]);
        for (x, y, w, h) in r {
            assert!(x >= 0 && y >= 0 && x as u32 + w <= 2560 && y as u32 + h <= 1440);
        }
        let three = tiles_for(0, &[(1, 1), (2, 1)]);
        assert_eq!(three.iter().map(|(_, t)| (t.windows, t.slot, t.on_monitor)).collect::<Vec<_>>(), vec![(3, 0, 1), (3, 0, 2), (3, 1, 2)]);
    }

    #[test]
    fn a_copy_reads_its_place_back() {
        let t = tiles_for(0, &[(2, 0)]);
        let mut seat = Seat::with(2, "here", "gilrs:1", 0);
        seat.name = "Ann".into();
        let env = copy_env(&t, &seat, "127.0.0.1", 1, "t");
        let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        assert_eq!(Tile::from_env_with(&get), Some(Tile { windows: 2, slot: 1, on_monitor: 2 }));
        assert!(crate::local::child_role_with(&get, 1).is_some(), "still a copy's environment");
        let none = |_: &str| None;
        assert_eq!(Tile::from_env_with(&none), None);
        for bad in ["", "2,1", "2,2,2", "x,0,1", "0,0,1"] {
            let g = |k: &str| (k == ENV).then(|| bad.to_string());
            assert_eq!(Tile::from_env_with(&g), None, "{bad}");
        }
    }
}
