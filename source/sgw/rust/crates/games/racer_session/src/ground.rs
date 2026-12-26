// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct WreckState {
    pub active: bool,
    pub body: Option<racer_glue::wreck::Body>,
    pub plane: racer_glue::wreck::Plane,
    pub wv: (f64, f64),
    pub theta: f64,
    pub abs_ep: f64, pub abs_sum: f64, pub abs_n: u32, pub abs_t: f64,
    pub hook_done: bool,
    pub hook_off_done: bool,
    pub off: [bool; 4],
    pub loose: Vec<crate::wheeloff::Loose>,
}

pub trait Ground {
    fn begin(&mut self, frame: usize, car: usize);
    fn z(&mut self, x: f64, z: f64) -> f64;
    fn set_player_heading(&mut self, _hdg: f64) {}
    fn resync_player(&mut self, _zref: f64) {}
    fn ai_solid_hit(&self, _x: f64, _z: f64, _th: f64, _v: f64, _wv: (f64, f64)) -> Option<([f64; 3], f64, bool, bool)> { None }
    fn player_contact(&mut self, _x: f64, _z: f64, _th: f64, _dt: f64, _wv: (f64, f64)) -> Option<[f64; 6]> { None }
    fn set_classic(&mut self, _on: bool) {}
    fn player_clamp(&mut self, _car: &mut racer_glue::classicwall::CwCar) -> bool { false }
    fn classicw_teleported(&mut self) {}
    fn wreck_step(&mut self, _w: &mut WreckState, _brake: f64, _dt: f64) -> Option<racer_glue::wreck::Writeback> { None }
    fn fence(&mut self, _x: f64, _z: f64, _v: f64, _th: f64, _dt: f64, _wv: (f64, f64), _wrecked: bool, _runoff_lat: f64) -> Option<[f64; 4]> { None }
    fn fence_normal(&self) -> (f64, f64) { (0.0, 0.0) }
    fn hard_solids_near(&self, _x: f64, _z: f64, _within: f64) -> Vec<(f64, f64)> { Vec::new() }
    fn loose_z(&self, _x: f64, _z: f64) -> f64 { 0.0 }
    fn classic_frame(&self) -> Option<(&racer_glue::classic::ClassicWalls, &racer_glue::classicwall::WallTable)> { None }
    fn lap_length(&self) -> Option<f64> { None }
    fn wheel_mus(&self, _cx: f64, _cz: f64, _th: f64) -> Option<[f64; 4]> { None }
    fn on_road(&self, _cx: f64, _cz: f64, _th: f64) -> Option<bool> { None }
    fn report(&self) -> String { String::new() }
    fn mismatches(&self) -> (u64, u64);
}

pub struct Tape { v: Vec<f64>, idx: HashMap<(u32, u32), (usize, usize)>, cur: (usize, usize), pos: usize, mism: u64, missing: u64 }

impl Tape {
    pub fn load(p: &Path) -> Result<Tape, String> {
        let b = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let v: Vec<f64> = b.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut idx = HashMap::new();
        let mut i = 0;
        while i + 3 <= v.len() {
            let (f, k, n) = (v[i] as u32, v[i + 1] as u32, v[i + 2] as usize);
            if i + 3 + 3 * n > v.len() { break; }
            idx.insert((f, k), (i + 3, n));
            i += 3 + 3 * n;
        }
        Ok(Tape { v, idx, cur: (0, 0), pos: 0, mism: 0, missing: 0 })
    }
    pub fn records(&self) -> usize { self.idx.len() }
    pub fn points(&self) -> impl Iterator<Item = (f64, f64, f64)> + '_ {
        self.idx.values().flat_map(move |&(o, n)| (0..n).map(move |j| (self.v[o + 3 * j], self.v[o + 3 * j + 1], self.v[o + 3 * j + 2])))
    }
}

impl Ground for Tape {
    fn begin(&mut self, frame: usize, car: usize) {
        self.cur = self.idx.get(&(frame as u32, car as u32)).copied().unwrap_or((0, 0)); self.pos = 0;
    }
    fn z(&mut self, x: f64, z: f64) -> f64 {
        if self.pos >= self.cur.1 { self.missing += 1; return f64::NAN; }
        let o = self.cur.0 + 3 * self.pos; self.pos += 1;
        let (tx, tz, a) = (self.v[o], self.v[o + 1], self.v[o + 2]);
        if tx.to_bits() != x.to_bits() || tz.to_bits() != z.to_bits() {
            self.mism += 1;
            if self.mism <= 3 && std::env::var("RACER_SESSION_SHOW").is_ok() { eprintln!("      ground query {} of this step differs: asked ({x:?}, {z:?}), tape ({tx:?}, {tz:?})", self.pos - 1); }
        }
        a
    }
    fn mismatches(&self) -> (u64, u64) { (self.mism, self.missing) }
}

pub struct Flat;
impl Ground for Flat {
    fn begin(&mut self, _: usize, _: usize) {}
    fn z(&mut self, _: f64, _: f64) -> f64 { 0.0 }
    fn mismatches(&self) -> (u64, u64) { (0, 0) }
}

pub struct Grid { cell: f64, m: HashMap<(i32, i32), Vec<(f64, f64, f64)>> }
impl Grid {
    pub fn from_tape(t: &Tape) -> Grid {
        let cell = 2.0; let mut m: HashMap<(i32, i32), Vec<(f64, f64, f64)>> = HashMap::new();
        for (x, z, a) in t.points() {
            if !a.is_finite() { continue; }
            let e = m.entry(((x / cell).floor() as i32, (z / cell).floor() as i32)).or_default();
            if e.len() < 24 { e.push((x, z, a)); }
        }
        Grid { cell, m }
    }
}
impl Ground for Grid {
    fn begin(&mut self, _: usize, _: usize) {}
    fn z(&mut self, x: f64, z: f64) -> f64 {
        let (cx, cz) = ((x / self.cell).floor() as i32, (z / self.cell).floor() as i32);
        let mut best = (f64::INFINITY, f64::NAN);
        for dx in -1..=1 { for dz in -1..=1 {
            if let Some(v) = self.m.get(&(cx + dx, cz + dz)) { for p in v { let d = (p.0 - x) * (p.0 - x) + (p.1 - z) * (p.1 - z); if d < best.0 { best = (d, p.2); } } }
        } }
        best.1
    }
    fn mismatches(&self) -> (u64, u64) { (0, 0) }
}
