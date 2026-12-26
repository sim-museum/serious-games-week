// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;

pub const WINDOW: f64 = 914.0;
pub const BIN: f64 = 100.0;
const TRK: f64 = 19685.03937;
pub const ROADSIDE: f64 = 30.0;
pub const ROADSIDE_FAR: f64 = WINDOW;
const TAB_MIN: f64 = 117.0;
pub const BAND_NEAR: f64 = 117.0;
pub const BAND_MID: f64 = 312.0;
pub const BAND_KEY: i32 = 100_000;

fn rem(x: f64, l: f64) -> f64 { x.rem_euclid(l) }

#[derive(Clone)]
pub struct LapLine { xs: Vec<f64>, zs: Vec<f64>, s: Vec<f64>, pub len: f64, g: HashMap<(i32, i32), Vec<u32>>, x0: f64, z0: f64 }
const CELL: f64 = 50.0;

impl LapLine {
    pub fn new(pos: &[[f64; 3]], lapdist: &[f64], len: f64) -> LapLine {
        let xs: Vec<f64> = pos.iter().map(|p| p[0]).collect();
        let zs: Vec<f64> = pos.iter().map(|p| p[2]).collect();
        let x0 = xs.iter().cloned().fold(f64::INFINITY, f64::min) - 1.0;
        let z0 = zs.iter().cloned().fold(f64::INFINITY, f64::min) - 1.0;
        let mut g: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for i in 0..xs.len() { g.entry((((xs[i] - x0) / CELL).floor() as i32, ((zs[i] - z0) / CELL).floor() as i32)).or_default().push(i as u32); }
        LapLine { xs, zs, s: lapdist.to_vec(), len, g, x0, z0 }
    }
    pub fn nodes(&self) -> usize { self.xs.len() }
    pub fn near_d(&self, x: f64, z: f64) -> (f64, f64) {
        let (cx, cz) = (((x - self.x0) / CELL).floor() as i32, ((z - self.z0) / CELL).floor() as i32);
        let (mut bd, mut bi) = (f64::INFINITY, usize::MAX);
        for r in 0..=400i32 {
            for dx in -r..=r { for dz in -r..=r {
                if dx.abs() != r && dz.abs() != r { continue; }
                let Some(v) = self.g.get(&(cx + dx, cz + dz)) else { continue };
                for &i in v { let i = i as usize; let d = (self.xs[i] - x).powi(2) + (self.zs[i] - z).powi(2); if d < bd { bd = d; bi = i; } }
            } }
            if bi != usize::MAX && bd <= (r as f64 * CELL).powi(2) { break; }
        }
        if bi == usize::MAX { (f64::NAN, f64::INFINITY) } else { (self.s[bi], bd) }
    }
    pub fn near2(&self, x: f64, z: f64, s1: f64, d1sq: f64, near: f64) -> f64 {
        if !s1.is_finite() { return f64::NAN; }
        let far = WINDOW + BIN;
        let lim = (1.6 * d1sq.sqrt() + 25.0).max(near);
        let (cx, cz) = (((x - self.x0) / CELL).floor() as i32, ((z - self.z0) / CELL).floor() as i32);
        let (mut bd, mut bi) = (lim * lim, usize::MAX);
        for r in 0..=((lim / CELL).ceil() as i32 + 1) {
            for dx in -r..=r { for dz in -r..=r {
                if dx.abs() != r && dz.abs() != r { continue; }
                let Some(v) = self.g.get(&(cx + dx, cz + dz)) else { continue };
                for &i in v {
                    let i = i as usize;
                    if (rem(self.s[i] - s1 + self.len / 2.0, self.len) - self.len / 2.0).abs() <= far { continue; }
                    let d = (self.xs[i] - x).powi(2) + (self.zs[i] - z).powi(2);
                    if d < bd { bd = d; bi = i; }
                }
            } }
            if bi != usize::MAX && bd <= (r as f64 * CELL).powi(2) { break; }
        }
        if bi == usize::MAX { f64::NAN } else { self.s[bi] }
    }
    pub fn dir(&self, s: f64) -> (f64, f64) {
        let n = self.s.len();
        let i = (self.s.partition_point(|&v| v <= rem(s, self.len)) as i64 - 1).clamp(0, n as i64 - 1) as usize;
        let j = if i == n - 1 { 0 } else { i + 1 };
        let k = if i == 0 { n - 1 } else { i - 1 };
        (self.xs[j] - self.xs[k], self.zs[j] - self.zs[k])
    }
}

pub fn view_table(b: &[u8]) -> (Vec<f64>, Vec<[f64; 4]>) {
    let u32_at = |o: i64| -> u32 { if o < 0 || o as usize + 4 > b.len() { 0 } else { let o = o as usize; u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) } };
    let i32_at = |o: i64| -> i32 { u32_at(o) as i32 };
    let (mut prim, mut o) = (0i64, 12i64);
    while o + 12 <= b.len() as i64 {
        let sz = u32_at(o + 8) as i64; let d = o + 12;
        if &b[o as usize..o as usize + 4] == b"MIRP" { prim = d; }
        o = d + sz; o += (4 - o % 4) % 4;
    }
    let (mut segs, mut tab) = (Vec::new(), Vec::new());
    if prim == 0 { return (segs, tab); }
    let root = u32_at(prim) as i64;
    if !(u32_at(prim + root) == 0x04 && u32_at(prim + root + 4) == 2) { return (segs, tab); }
    let g = i32_at(prim + root + 8) as i64; let tb = i32_at(prim + root + 12) as i64;
    if tb >= 0 && u32_at(prim + tb) == 0x10 {
        for k in 0..(i32_at(prim + tb + 4) as i64 / 4) {
            tab.push(std::array::from_fn(|j| i32_at(prim + tb + 8 + 16 * k + 4 * j as i64) as f64 / TRK));
        }
    }
    if g >= 0 && u32_at(prim + g) == 0x04 {
        for k in 1..=u32_at(prim + g + 4) as i64 {
            let c = i32_at(prim + g + 4 + 4 * k) as i64;
            if !(c >= 0 && u32_at(prim + c) == 0x04 && u32_at(prim + c + 4) == 8) { continue; }
            let q = i32_at(prim + c + 36) as i64;
            if q >= 0 && u32_at(prim + q) == 0x10 { segs.push(i32_at(prim + q + 8) as f64 / TRK); }
        }
    }
    segs.sort_by(|a, b| a.total_cmp(b));
    (segs, tab)
}

#[derive(Clone, Copy, Debug)]
pub struct Win { pub c: f64, pub behind: f64, pub ahead: f64,
    pub tab: bool }

#[derive(Clone)]
pub struct LapWin {
    pub line: LapLine,
    segs: Vec<f64>,
    tab: Vec<[f64; 4]>,
    pub window: f64,
    pub near: f64,
    pub bin: f64,
    tab_on: bool,
    hold_on: bool,
    pub bands: bool,
    whole: bool,
    hold: HashMap<(u8, i32), (f64, f64)>,
    pub sets: Vec<Vec<f64>>,
    set_ix: HashMap<Vec<u64>, i32>,
    all_segs: Vec<f64>,
    veil: HashMap<i32, Vec<f64>>,
    roadside: HashMap<i32, f64>,
}

impl LapWin {
    pub fn new(track: &str, line: LapLine, tdo: &[u8]) -> Option<LapWin> {
        let window = std::env::var("RV_LAPWIN").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(WINDOW);
        if window <= 0.0 { return None; }
        let (segs, tab) = view_table(tdo);
        let near = if matches!(track, "nurburgring" | "nurburg" | "zandvoort" | "zandvort") || track.starts_with("spa") { 150.0 } else { 75.0 };
        let bin = std::env::var("RV_LAPBIN").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(BIN);
        let tab_on = std::env::var("RV_LAPTABLE").map_or(true, |v| v != "0");
        let hold_on = std::env::var("RV_LAPWIN_HOLD").map_or(true, |v| v != "0");
        let bands = window >= BAND_MID + BIN && std::env::var("RV_TRACKBAND").map_or(true, |v| v != "0");
        Some(LapWin { line, segs, tab, window, near, bin, tab_on, hold_on, bands, whole: track == "monza", hold: HashMap::new(), sets: Vec::new(), set_ix: HashMap::new(), all_segs: Vec::new(), veil: HashMap::new(), roadside: HashMap::new() })
    }
    pub fn table_len(&self) -> (usize, usize) { (self.tab.len(), self.segs.len()) }
    pub fn len(&self) -> f64 { self.line.len }
    pub fn nbins(&self) -> i32 { (self.line.len / self.bin).ceil() as i32 }
    pub fn bin_of(&self, s: f64) -> i32 { ((rem(s, self.line.len) / self.bin).floor() as i32).clamp(0, self.nbins() - 1) }

    pub fn view(&mut self, key: u8, c: f64, fwd: [f64; 3]) -> Win {
        if self.tab.is_empty() || !c.is_finite() || !self.tab_on { return Win { c, behind: self.window, ahead: self.window, tab: false }; }
        let (fx, fy, fz) = (fwd[0], fwd[1], fwd[2]);
        let (tx, tz) = self.line.dir(c);
        let (h, t) = (fx.hypot(fz), tx.hypot(tz)); let f = h.hypot(fy);
        let cosa = if h < 1e-9 || t < 1e-9 { 0.0 } else { (fx * tx - fz * tz) / (h * t) };
        let mode = if f > 0.0 && fy.abs() > 0.5 * f { 0 } else if cosa > 0.7071 { 1 } else if cosa < -0.7071 { -1 } else { 0 };
        self.set(key, c, mode)
    }

    fn raw(&self, c: f64, mode: i32) -> (f64, f64) {
        let n = self.tab.len();
        let e = self.tab[((rem(c, self.line.len) / self.line.len * n as f64).floor() as i64).clamp(0, n as i64 - 1) as usize];
        let (a, b) = match mode { 1 => (e[0], e[1]), -1 => (e[3], e[2]), _ => (e[0], e[2]) };
        (a.max(TAB_MIN), b.max(TAB_MIN))
    }

    fn set(&mut self, key: u8, c: f64, mode: i32) -> Win {
        let l = self.line.len; let n = self.tab.len();
        let (mut ahead, mut behind) = self.raw(c, mode);
        if mode != 0 && self.hold_on {
            let m = l / n as f64 + 30.48;
            let mut far = if mode == 1 { c + ahead } else { c - behind };
            let p = self.hold.get(&(key, mode)).copied();
            if let Some(p) = p {
                let dc = rem(c - p.0 + l / 2.0, l) - l / 2.0;
                if dc.is_finite() && dc.abs() < 50.0 {
                    let pe = c - dc + p.1;
                    if mode == 1 { if pe - m <= far && far < pe { far = pe; } } else if pe < far && far <= pe + m { far = pe; }
                }
            }
            self.hold.insert((key, mode), (c, far - c));
            if mode == 1 { ahead = far - c; } else { behind = c - far; }
        }
        if !self.segs.is_empty() {
            let (s, m) = (&self.segs, self.segs.len());
            let lo = rem(c - behind, l); let k = s.partition_point(|&v| v <= lo);
            behind += lo - if k == 0 { s[m - 1] - l } else { s[k - 1] };
            let hi = rem(c + ahead, l); let k = s.partition_point(|&v| v <= hi);
            ahead += (if k >= m { s[0] + l } else { s[k] }) - hi;
        }
        let cap = l / 2.0 - self.bin;
        Win { c, behind: behind.min(cap), ahead: ahead.min(cap), tab: true }
    }

    pub fn lap_in(&self, w: &Win, s: f64) -> bool {
        let l = self.line.len; let d = rem(s - w.c + l / 2.0, l) - l / 2.0;
        -w.behind - BIN <= d && d <= w.ahead + BIN
    }
    pub fn track_bin_in(&self, w: &Win, b: i32) -> bool {
        if !w.c.is_finite() { return true; }
        let (b0, b1) = (self.bin_of(w.c - w.behind), self.bin_of(w.c + w.ahead));
        if b0 <= b1 { b0 <= b && b <= b1 } else { b >= b0 || b <= b1 }
    }
    pub fn track_key_in(&self, w: &Win, key: i32) -> bool {
        if !w.c.is_finite() { return true; }
        let (band, bin) = (key / BAND_KEY, key % BAND_KEY);
        let n = self.nbins();
        let d = |a: i32, b: i32| (b - a).rem_euclid(n);
        let span = |a: i32, cnt: i32| cnt > 0 && cnt <= n && (bin - a).rem_euclid(n) < cnt;
        let b = |s: f64| self.bin_of(s);
        let (wb, wa) = if self.whole { (BAND_MID, BAND_MID) } else { (w.behind, w.ahead) };
        let (n0, n1) = (b(w.c - wb.min(BAND_NEAR)), b(w.c + wa.min(BAND_NEAR)));
        let (m0, m1) = (b(w.c - wb.min(BAND_MID)), b(w.c + wa.min(BAND_MID)));
        let (b0, b1) = (b(w.c - wb), b(w.c + wa));
        match band {
            1 => span(n0, d(n0, n1) + 1),
            2 => span(m0, d(m0, n0)) || span((n1 + 1).rem_euclid(n), d(n1, m1)),
            3 if self.whole => span((m1 + 1).rem_euclid(n), d(m1, m0) - 1),
            3 => span(b0, d(b0, m0)) || span((m1 + 1).rem_euclid(n), d(m1, b1)),
            _ if self.whole => true,
            _ => span(b0, d(b0, b1) + 1),
        }
    }
    pub fn add_set(&mut self, segs: Vec<f64>) -> i32 {
        if segs.is_empty() { return -1; }
        let k: Vec<u64> = segs.iter().map(|v| v.to_bits()).collect();
        if let Some(&i) = self.set_ix.get(&k) { return i; }
        let key = -2 - self.sets.len() as i32;
        self.sets.push(segs); self.set_ix.insert(k, key);
        key
    }
    pub fn set_all_segs(&mut self, mut segs: Vec<f64>) { segs.retain(|v| v.is_finite()); segs.sort_by(|a, b| a.total_cmp(b)); self.all_segs = segs; }
    pub fn veil_window(&self, vis: &[bool], lead: f64, gap: f64) -> Vec<f64> {
        let s = &self.all_segs;
        let mut w: Vec<bool> = vis.to_vec();
        if lead > 0.0 { for k in 0..s.len() { if vis[k] { for j in 0..s.len() { if s[k] - lead <= s[j] && s[j] < s[k] { w[j] = true; } } } } }
        let v = w.clone(); let mut last: Option<f64> = None;
        for k in 0..s.len() {
            if !v[k] { continue; }
            if let Some(ls) = last.filter(|&ls| s[k] - ls <= gap) { for j in 0..s.len() { if ls < s[j] && s[j] < s[k] { w[j] = true; } } }
            last = Some(s[k]);
        }
        (0..s.len()).filter(|&k| w[k]).map(|k| s[k]).collect()
    }
    pub fn add_veil_set(&mut self, owning: Vec<f64>, seen: Vec<f64>) -> i32 {
        if owning.is_empty() { return -1; }
        let mut k: Vec<u64> = owning.iter().map(|v| v.to_bits()).collect();
        k.push(u64::MAX); k.extend(seen.iter().map(|v| v.to_bits()));
        if let Some(&i) = self.set_ix.get(&k) { return i; }
        let key = -2 - self.sets.len() as i32;
        self.sets.push(owning); self.set_ix.insert(k, key); self.veil.insert(key, seen);
        key
    }
    fn veil_seen(&self, c: f64, key: i32) -> bool {
        let Some(seen) = self.veil.get(&key) else { return true };
        if !c.is_finite() || self.all_segs.is_empty() { return true; }
        let k = self.all_segs.partition_point(|&v| v <= c).max(1) - 1;
        let cs = self.all_segs[k];
        seen.iter().any(|&v| v == cs)
    }
    pub fn add_roadside_set(&mut self, segs: Vec<f64>, s: f64) -> i32 {
        if segs.is_empty() { return -1; }
        let b = self.bin_of(s);
        let mut k: Vec<u64> = segs.iter().map(|v| v.to_bits()).collect();
        k.push(u64::MAX - 1); k.push(b as u64);
        if let Some(&i) = self.set_ix.get(&k) { return i; }
        let key = -2 - self.sets.len() as i32;
        self.sets.push(segs); self.set_ix.insert(k, key); self.roadside.insert(key, (b as f64 + 0.5) * self.bin);
        key
    }
    pub fn roadside_at(&self, segs: &[f64], all: &[f64], x: f64, z: f64) -> Option<f64> {
        if segs.is_empty() || all.is_empty() || std::env::var("RV_ROADSIDE").is_ok_and(|v| v == "0") { return None; }
        let (s, d2) = self.line.near_d(x, z);
        if !s.is_finite() || d2 > ROADSIDE * ROADSIDE { return None; }
        let l = self.line.len;
        let gap = |a: f64| { let d = rem(a - s + l / 2.0, l) - l / 2.0; d.abs() };
        let far = segs.iter().all(|&g| {
            let k = all.partition_point(|&v| v <= g);
            let next = if k < all.len() { all[k] } else { all[0] + l };
            let inside = { let d = rem(s - g, l); d < next - g };
            !inside && gap(g).min(gap(next)) > ROADSIDE_FAR
        });
        far.then_some(s)
    }
    pub fn set_in(&self, w: &Win, key: i32) -> bool {
        if !self.veil_seen(w.c, key) { return false; }
        if !w.c.is_finite() || !w.tab { return true; }
        let l = self.line.len;
        if self.roadside.get(&key).is_some_and(|&s| self.lap_in(w, s)) { return true; }
        self.sets[(-2 - key) as usize].iter().any(|&s| { let d = rem(s - w.c + l / 2.0, l) - l / 2.0; -w.behind - 1.0 <= d && d < w.ahead - 1.0 })
    }
    pub fn object_key_in(&self, w: &Win, key: i32) -> bool { if key <= -2 { self.set_in(w, key) } else { self.object_bin_in(w, key) } }
    pub fn object_bin_in(&self, w: &Win, b: i32) -> bool {
        !w.c.is_finite() || self.lap_in(w, (b as f64 + 0.5) * self.bin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ring() -> LapLine {
        let n = 400; let r = 1000.0; let len = 2.0 * std::f64::consts::PI * r;
        let pos: Vec<[f64; 3]> = (0..n).map(|i| { let a = i as f64 / n as f64 * 2.0 * std::f64::consts::PI; [r * a.cos(), 0.0, r * a.sin()] }).collect();
        let ld: Vec<f64> = (0..n).map(|i| i as f64 / n as f64 * len).collect();
        LapLine::new(&pos, &ld, len)
    }
    #[test]
    fn nearest_node_lap_position_and_wrap() {
        let l = ring();
        let (s, d) = l.near_d(1000.0, 5.0);
        assert!(s < 20.0 || s > l.len - 20.0, "{s}");
        assert!(d < 400.0);
        let (s2, _) = l.near_d(-1000.0, 0.0);
        assert!((s2 - l.len / 2.0).abs() < 20.0, "{s2}");
    }
    #[test]
    fn window_is_symmetric_without_a_table_and_wraps_at_the_line() {
        let mut w = LapWin::new("monza", ring(), &[]).unwrap();
        let win = w.view(0, 100.0, [1.0, 0.0, 0.0]);
        assert_eq!((win.behind, win.ahead), (914.0, 914.0));
        assert!(w.lap_in(&win, 100.0 + 900.0) && w.lap_in(&win, 100.0 - 900.0 + w.len()));
        assert!(!w.lap_in(&win, 100.0 + 1100.0) && !w.lap_in(&win, w.len() / 2.0 + 100.0));
        let win = Win { c: 50.0, behind: 914.0, ahead: 914.0, tab: false };
        let last = w.nbins() - 1;
        assert!(w.track_bin_in(&win, last) && w.track_bin_in(&win, 0) && w.track_bin_in(&win, 9));
        assert!(!w.track_bin_in(&win, 12 + w.nbins() / 2));
        assert!(w.track_bin_in(&Win { c: f64::NAN, behind: 0.0, ahead: 0.0, tab: false }, 5));
    }
    #[test]
    fn a_trees_bands_are_drawn_each_within_its_own_reach() {
        let mut w = LapWin::new("nurburg", ring(), &[]).unwrap();
        w.whole = false;
        let win = Win { c: 3000.0, behind: 900.0, ahead: 900.0, tab: false };
        let at = |band: i32, s: f64| w.track_key_in(&win, band * BAND_KEY + w.bin_of(s));
        assert!(at(1, 3050.0) && !at(1, 3400.0) && !at(1, 2500.0));
        assert!(at(2, 3250.0) && !at(2, 3050.0) && !at(2, 3700.0));
        assert!(at(3, 3700.0) && at(3, 2400.0) && !at(3, 3050.0) && !at(3, 4500.0));
        assert!(at(0, 3050.0) && at(0, 3800.0) && !at(0, 4500.0));
    }
    #[test]
    fn an_owned_object_follows_its_segments_in_a_table_window() {
        let mut w = LapWin::new("monza", ring(), &[]).unwrap();
        let k = w.add_set(vec![100.0, 3000.0]);
        assert_eq!(k, -2);
        assert_eq!(w.add_set(vec![100.0, 3000.0]), -2);
        assert_eq!(w.add_set(vec![]), -1);
        let win = Win { c: 500.0, behind: 300.0, ahead: 500.0, tab: true };
        assert!(!w.set_in(&win, k), "the segment at 100 m is 400 m behind a window of 300 m");
        assert!(w.set_in(&Win { behind: 450.0, ..win }, k));
        assert!(w.set_in(&Win { tab: false, ..win }, k), "no table window: nothing is hidden by segments");
    }
    #[test]
    fn a_second_leg_is_found_across_the_circle() {
        let l = ring();
        let (s1, d1) = l.near_d(900.0, 0.0);
        let s2 = l.near2(900.0, 0.0, s1, d1, 150.0);
        assert!(s2.is_nan(), "{s2}");
        let (s1, d1) = l.near_d(0.0, 0.0);
        assert!(d1 > 0.0 && s1.is_finite());
        let s2 = l.near2(0.0, 0.0, s1, d1, 150.0);
        assert!(s2.is_finite() && (rem(s2 - s1 + l.len / 2.0, l.len) - l.len / 2.0).abs() > 1014.0);
    }

    #[test]
    fn a_thing_beside_a_stretch_its_owning_segments_miss_is_also_drawn_from_it() {
        let mut pos: Vec<[f64; 3]> = (0..=400).map(|i| [i as f64 * 5.0, 0.0, 0.0]).collect();
        let mut ld: Vec<f64> = (0..=400).map(|i| i as f64 * 5.0).collect();
        for i in 0..=400 { pos.push([2000.0 - i as f64 * 5.0, 0.0, 25.0]); ld.push(2025.0 + i as f64 * 5.0); }
        let mut lw = LapWin::new("monza", LapLine::new(&pos, &ld, 4050.0), &[]).unwrap();
        let all = [0.0, 400.0, 700.0, 1500.0, 2500.0, 3300.0, 3800.0];
        let s = lw.roadside_at(&[400.0], &all, 1000.0, 20.0).expect("beside the back leg");
        assert!((s - 3025.0).abs() < 6.0, "{s}");
        assert_eq!(lw.roadside_at(&[2500.0], &all, 1000.0, 20.0), None);
        assert_eq!(lw.roadside_at(&[400.0, 3800.0], &all, 1000.0, 20.0), None);
        assert_eq!(lw.roadside_at(&[400.0], &all, 1000.0, 60.0), None);
        let k = lw.add_roadside_set(vec![400.0], s);
        assert_eq!(lw.add_roadside_set(vec![400.0], s), k, "one key per segments and bin");
        let plain = lw.add_set(vec![400.0]);
        assert_ne!(plain, k);
        let win = |c: f64| Win { c, behind: 150.0, ahead: 150.0, tab: true };
        assert!(lw.set_in(&win(3000.0), k) && !lw.set_in(&win(3000.0), plain));
        assert!(lw.set_in(&win(450.0), k) && lw.set_in(&win(450.0), plain));
        assert!(!lw.set_in(&win(1700.0), k));
    }
}
