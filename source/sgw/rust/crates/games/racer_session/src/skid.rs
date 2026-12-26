// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{cos, hypot, sin};

pub const R0: f64 = 0.25;
pub const R1: f64 = 0.35;
pub const T_ON: f64 = 0.15;
pub const V_MIN: f64 = 3.0;
pub const WHEELS: [(f64, f64); 4] = [(1.314, 0.75), (1.314, -0.75), (-1.096, 0.75), (-1.096, -0.75)];

#[inline] pub fn q_of(ratio: f64) -> f64 { ((ratio - R0) / (R1 - R0)).clamp(0.0, 1.0) }

pub fn ratio(u: f64, v: f64, r: f64, omega: f64, r_w: f64, xi: f64, yi: f64, delta: f64) -> f64 {
    let (vx, vy) = (u - r * yi, v + r * xi);
    let (c, s) = (cos(delta), sin(delta));
    let (vxw, vyw) = (vx * c + vy * s, vy * c - vx * s);
    let sl = omega * r_w - vxw;
    let sp = racer_ai::max(hypot(vxw, vyw), V_MIN);
    hypot(vyw, if sl < 0.0 { sl } else { 0.0 }) / sp
}

pub fn slips(u: f64, v: f64, r: f64, omega: f64, r_w: f64, xi: f64, yi: f64, delta: f64) -> (f64, f64) {
    let (vx, vy) = (u - r * yi, v + r * xi);
    let (c, s) = (cos(delta), sin(delta));
    let (vxw, vyw) = (vx * c + vy * s, vy * c - vx * s);
    let den = racer_ai::max(vxw.abs(), V_MIN);
    ((omega * r_w - vxw) / den, (vyw / den).atan())
}

#[derive(Clone, Copy, Debug, Default)]
struct Gate { hv: bool, ht: f64, hx: f64, hz: f64, vx: f64, vz: f64, tslide: f64 }

impl Gate {
    fn feed(&mut self, x: f64, z: f64, t: f64, q_raw: f64) -> f64 {
        let mut dt = if self.hv { t - self.ht } else { 0.0 };
        if self.hv && (dt < -1e-9 || dt > 0.5 || hypot(x - self.hx, z - self.hz) > racer_ai::max(6.0, 95.0 * dt)) { self.tslide = 0.0; self.hv = false; dt = 0.0; }
        if self.hv && dt > 1e-6 {
            let a = racer_ai::min(dt / 0.08, 1.0);
            self.vx += a * ((x - self.hx) / dt - self.vx); self.vz += a * ((z - self.hz) / dt - self.vz);
        } else if !self.hv { self.vx = 0.0; self.vz = 0.0; }
        let sp = hypot(self.vx, self.vz);
        let mut q = q_raw;
        if sp < V_MIN { q = 0.0; }
        self.tslide = if q > 0.0 { self.tslide + dt } else { 0.0 };
        if self.tslide < T_ON { q = 0.0; }
        self.hx = x; self.hz = z; self.ht = t; self.hv = true;
        q
    }
}

#[derive(Clone, Debug, Default)]
pub struct CarSlide { gates: [Gate; 4], pub q: [f64; 4], pub ratio: [f64; 4], pub kap: [f64; 4], pub alp: [f64; 4] }

impl CarSlide {
    pub fn step(&mut self, tele: (f64, f64, f64, f64, f64, f64), pose: (f64, f64, f64), steer: f64, rwf: f64, rw_r: f64, maxsteer: f64, t: f64) {
        let (u, v, r, wf, wrl, wrr) = tele;
        let delta = steer.clamp(-1.0, 1.0) * maxsteer;
        let (x, z, th) = pose;
        for w in 0..4 {
            let omega = [wf, wf, wrl, wrr][w]; let rr = if w < 2 { rwf } else { rw_r };
            let (xi, yi) = WHEELS[w];
            let ra = ratio(u, v, r, omega, rr, xi, yi, if w < 2 { delta } else { 0.0 });
            let (c, s) = (cos(th), sin(th));
            let (wx, wz) = (x + xi * c - yi * s, z + xi * s + yi * c);
            self.ratio[w] = ra;
            (self.kap[w], self.alp[w]) = slips(u, v, r, omega, rr, xi, yi, if w < 2 { delta } else { 0.0 });
            self.q[w] = self.gates[w].feed(wx, wz, t, q_of(ra));
        }
    }
    pub fn off(&mut self) { for g in self.gates.iter_mut() { g.tslide = 0.0; } self.q = [0.0; 4]; self.ratio = [0.0; 4]; self.kap = [0.0; 4]; self.alp = [0.0; 4]; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_locked_wheel_is_a_full_slide_only_after_the_onset() {
        let mut c = CarSlide::default();
        let (mut x, mut last) = (0.0, [0.0; 4]);
        for k in 0..30 {
            x += 40.0 / 60.0;
            c.step((40.0, 0.0, 0.0, 0.0, 40.0 / 0.33, 40.0 / 0.33), (x, 0.0, 0.0), 0.0, 0.3, 0.33, 0.3, k as f64 / 60.0);
            if k == 5 { assert_eq!(c.q, [0.0; 4], "inside the onset time"); }
            last = c.q;
        }
        assert_eq!(&last[..2], &[1.0, 1.0]); assert_eq!(&last[2..], &[0.0, 0.0]);
    }
    #[test]
    fn slips_read_a_lock_up_wheelspin_and_a_slide() {
        let (k, a) = slips(30.0, 0.0, 0.0, 30.0 / 0.3, 0.3, 1.3, 0.7, 0.0);
        assert!(k.abs() < 1e-9 && a.abs() < 1e-9);
        assert!((slips(30.0, 0.0, 0.0, 0.0, 0.3, 1.3, 0.7, 0.0).0 + 1.0).abs() < 1e-9, "locked: -1");
        assert!(slips(10.0, 0.0, 0.0, 15.0 / 0.3, 0.3, -1.1, 0.7, 0.0).0 > 0.4, "wheelspin");
        assert!(slips(20.0, 5.0, 0.0, 20.0 / 0.3, 0.3, -1.1, 0.7, 0.0).1 > 0.2, "sliding sideways");
        assert_eq!(slips(0.0, 0.0, 0.0, 0.0, 0.3, 1.3, 0.7, 0.0), (0.0, 0.0), "at rest");
    }
    #[test]
    fn a_rolling_car_does_not_slide() {
        assert!(ratio(30.0, 0.0, 0.0, 30.0 / 0.3, 0.3, 1.3, 0.7, 0.0) < 0.01);
        assert!(ratio(30.0, 0.0, 0.0, 0.0, 0.3, 1.3, 0.7, 0.0) > 0.9);
    }
}
