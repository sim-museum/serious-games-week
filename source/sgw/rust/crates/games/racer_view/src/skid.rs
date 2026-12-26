// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::live::Ground;

pub const R0: f64 = 0.25;
pub const R1: f64 = 0.35;
pub const T_ON: f64 = 0.15;
pub const V_MIN: f64 = 3.0;
pub const SEG_MIN: f64 = 0.35;
pub const ALPHA: f32 = 0.60;
pub const WIDEN: f64 = 0.78;
pub const SOFT: f64 = 0.25;
pub const LIFT: f32 = 0.03;
pub const HALF_TREAD: [f64; 2] = [0.11, 0.14];
pub const CAP: usize = 8000;
pub const WHEELS: [(f64, f64); 4] = [(1.314, 0.75), (1.314, -0.75), (-1.096, 0.75), (-1.096, -0.75)];
pub const GREY: f32 = 17.0 / 255.0;

pub fn q_of(ratio: f64) -> f64 { ((ratio - R0) / (R1 - R0)).clamp(0.0, 1.0) }

#[derive(Clone, Copy, Default)]
struct Strip {
    tslide: f64, on: bool, edge: bool,
    hx: f64, hz: f64, ht: f64, hv: bool,
    vx: f64, vz: f64,
    ex: f64, ey: f64, ez: f64, lx: f64, lz: f64, rx: f64, rz: f64, eq: f64,
}

#[derive(Default)]
pub struct SkidLayer {
    pub cells: std::collections::HashMap<(i32, i32), Cell>,
    pub generation: u32,
    strips: Vec<[Strip; 4]>,
    pub pos: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
    segs: usize,
    pub dirty: bool,
    last_t: f64,
}

#[derive(Default)]
pub struct Cell { pub pos: Vec<[f32; 3]>, pub col: Vec<[f32; 4]>, pub dirty: bool }

pub const CELL: f32 = 100.0;

impl SkidLayer {
    pub fn new() -> Self { SkidLayer { last_t: f64::NEG_INFINITY, ..Default::default() } }
    pub fn segments(&self) -> usize { self.segs }
    pub fn clear(&mut self) { let g = self.generation + 1; *self = SkidLayer::new(); self.generation = g; self.dirty = true; }

    pub fn feed_car(&mut self, k: usize, pose: (f64, f64, f64, f64), t: f64, ground: Option<&dyn Ground>) { self.feed_car_slide(k, pose, t, None, ground) }

    pub fn feed_car_slide(&mut self, k: usize, pose: (f64, f64, f64, f64), t: f64, slide: Option<[f64; 4]>, ground: Option<&dyn Ground>) {
        if t < self.last_t - 0.5 { self.clear(); }
        self.last_t = self.last_t.max(t);
        while self.strips.len() <= k { self.strips.push([Strip::default(); 4]); }
        let (x, y, z, th) = pose;
        let (c, s) = (th.cos(), th.sin());
        for w in 0..4 {
            let (xi, yi) = WHEELS[w];
            self.feed(k, w, x + xi * c - yi * s, z + xi * s + yi * c, y, th, t, slide.map(|q| q[w].clamp(0.0, 1.0)), ground);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn feed(&mut self, k: usize, w: usize, x: f64, z: f64, yref: f64, th: f64, t: f64, given: Option<f64>, ground: Option<&dyn Ground>) {
        let mut st = self.strips[k][w];
        let mut dt = if st.hv { t - st.ht } else { 0.0 };
        if st.hv && (dt < -1e-9 || dt > 0.5 || (x - st.hx).hypot(z - st.hz) > 6.0f64.max(95.0 * dt)) { st.on = false; st.tslide = 0.0; st.hv = false; dt = 0.0; }
        if st.hv && dt > 1e-6 {
            let a = (dt / 0.08).min(1.0);
            st.vx += a * ((x - st.hx) / dt - st.vx);
            st.vz += a * ((z - st.hz) / dt - st.vz);
        } else if !st.hv { st.vx = 0.0; st.vz = 0.0; }
        let sp = st.vx.hypot(st.vz);
        let q = if let Some(g) = given { g } else {
            let mut q = if sp > V_MIN { q_of((st.vx * th.sin() - st.vz * th.cos()).abs() / sp) } else { 0.0 };
            if sp < V_MIN { q = 0.0; }
            st.tslide = if q > 0.0 { st.tslide + dt } else { 0.0 };
            if st.tslide < T_ON { q = 0.0; }
            q };
        let hw = WIDEN * HALF_TREAD[usize::from(w >= 2)];
        let ground_y = |sl: &Self| { let _ = sl; ground.and_then(|g| g.height(x, z, yref)).unwrap_or(yref) };
        if q > 0.0 {
            let y = ground_y(self);
            if !st.on { st.on = true; st.edge = false; st.ex = x; st.ey = y; st.ez = z; st.eq = q; }
            else if (x - st.ex).hypot(z - st.ez) >= SEG_MIN { self.emit(&mut st, x, y, z, q, hw); }
        } else if st.on {
            let y = ground_y(self);
            if (x - st.ex).hypot(z - st.ez) >= 0.1 { self.emit(&mut st, x, y, z, 0.0, hw); }
            st.on = false;
        }
        st.hx = x; st.hz = z; st.ht = t; st.hv = true;
        self.strips[k][w] = st;
    }

    fn emit(&mut self, s: &mut Strip, x: f64, y: f64, z: f64, q: f64, hw: f64) {
        let (dx, dz) = (x - s.ex, z - s.ez);
        let l = dx.hypot(dz);
        if l < 1e-3 { return; }
        let (ux, uz) = (dx / l, dz / l);
        let (px, pz) = (-uz * hw, ux * hw);
        if !s.edge { s.lx = s.ex + px; s.lz = s.ez + pz; s.rx = s.ex - px; s.rz = s.ez - pz; s.edge = true; }
        let (nlx, nlz, nrx, nrz) = (x + px, z + pz, x - px, z - pz);
        if self.segs < CAP {
            self.quad((s.lx, s.lz, s.rx, s.rz, s.ey, s.eq), (nlx, nlz, nrx, nrz, y, q));
            self.segs += 1;
        }
        s.ex = x; s.ey = y; s.ez = z; s.lx = nlx; s.lz = nlz; s.rx = nrx; s.rz = nrz; s.eq = q;
    }

    fn quad(&mut self, a: (f64, f64, f64, f64, f64, f64), b: (f64, f64, f64, f64, f64, f64)) {
        let at = |e: (f64, f64, f64, f64, f64, f64), f: f64| -> ([f32; 3], f32) {
            let m = 0.5 * (1.0 - f);
            let x = e.2 + (e.0 - e.2) * m;
            let z = e.3 + (e.1 - e.3) * m;
            ([x as f32, e.4 as f32 + LIFT, -(z as f32)], ALPHA * e.5 as f32)
        };
        let cols = [-1.0, -(1.0 - SOFT), 1.0 - SOFT, 1.0];
        let al = [0.0f32, 1.0, 1.0, 0.0];
        let cell = ((((a.0 + a.2) * 0.5) as f32 / CELL).floor() as i32, ((-((a.1 + a.3) * 0.5)) as f32 / CELL).floor() as i32);
        let lin = bevy::color::LinearRgba::from(bevy::color::Srgba::new(GREY, GREY, GREY, 1.0));
        for i in 0..3 {
            let (a0, qa0) = at(a, cols[i]); let (a1, qa1) = at(a, cols[i + 1]);
            let (b0, qb0) = at(b, cols[i]); let (b1, qb1) = at(b, cols[i + 1]);
            let v = |p: [f32; 3], q: f32, k: usize| (p, [lin.red, lin.green, lin.blue, q * al[k]]);
            for (p, c) in [v(a0, qa0, i), v(a1, qa1, i + 1), v(b1, qb1, i + 1), v(a0, qa0, i), v(b1, qb1, i + 1), v(b0, qb0, i)] {
                self.pos.push(p); self.col.push(c);
                let ce = self.cells.entry(cell).or_default();
                ce.pos.push(p); ce.col.push(c); ce.dirty = true;
            }
        }
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn drive(yaw: f64) -> SkidLayer {
        let mut l = SkidLayer::new();
        for i in 0..240 {
            let t = i as f64 / 60.0;
            l.feed_car(0, (30.0 * t, 0.0, 0.0, yaw), t, None);
        }
        l
    }
    #[test]
    fn a_car_going_straight_lays_no_marks() { let l = drive(0.0); assert_eq!(l.segments(), 0); assert!(l.pos.is_empty()); }
    #[test]
    fn a_car_sliding_sideways_lays_a_strip_under_each_wheel() {
        let l = drive(0.5);
        assert!(l.segments() > 4 * 60, "{}", l.segments());
        assert_eq!(l.pos.len(), l.col.len());
        assert_eq!(l.pos.len() % 18, 0);
        assert!(l.pos.iter().all(|p| (p[1] - LIFT).abs() < 1e-5));
        assert!(l.col.iter().all(|c| c[3] >= 0.0 && c[3] <= ALPHA + 1e-6));
    }
    #[test]
    fn a_locked_wheel_pointing_along_the_travel_marks_from_the_sessions_slide() {
        let mut l = SkidLayer::new();
        for i in 0..240 { let t = i as f64 / 60.0; l.feed_car_slide(0, (30.0 * t, 0.0, 0.0, 0.0), t, Some([0.9, 0.0, 0.0, 0.0]), None); }
        assert!(l.segments() > 60, "{}", l.segments());
        let mut z = SkidLayer::new();
        for i in 0..240 { let t = i as f64 / 60.0; z.feed_car_slide(0, (30.0 * t, 0.0, 0.0, 0.0), t, Some([0.0; 4]), None); }
        assert_eq!(z.segments(), 0);
    }
    #[test]
    fn a_seek_back_in_time_starts_a_fresh_track() {
        let mut l = drive(0.5);
        let n = l.segments();
        l.feed_car(0, (0.0, 0.0, 0.0, 0.5), 0.5, None);
        assert!(l.segments() < n);
    }
    #[test]
    fn a_gentle_cornering_slip_is_below_the_threshold() {
        assert_eq!(drive(0.17).segments(), 0);
    }
}
