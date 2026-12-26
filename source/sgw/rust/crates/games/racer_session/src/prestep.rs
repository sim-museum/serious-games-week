// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::Ground;
use racer_ai::{cos, hypot, sin};
use racer_race::input::Ev;

const DMG_ONSET: f64 = 3.0;
const DMG_FLOOR: f64 = 0.35;
const ENG_ONSET: f64 = 8.0;
const ENG_MIN_POWER: f64 = 0.25;
const GRASS_DRAG_K: f64 = 0.0047;
const WHEELS: [(f64, f64); 4] = [(1.314, 0.75), (1.314, -0.75), (-1.096, 0.75), (-1.096, -0.75)];

#[derive(Clone, Debug)]
pub struct PreStep {
    pub grass_n: usize,
    pub cda: f64,
    pub damage: [f64; 4],
    pub engine: f64,
    pub wet: u8,
    off: bool, spun: bool, prev_pos: (f64, f64),
    pub last: [f64; 6],
}

#[derive(Clone, Debug)]
pub struct Params { pub fx: f64, pub fy: f64, pub mz: f64, pub cda: f64, pub mu: [f64; 4], pub events: Vec<Ev> }

impl Default for PreStep { fn default() -> Self { PreStep { grass_n: 0, cda: 1.0, damage: [0.0; 4], engine: 0.0, wet: 1, off: false, spun: false, prev_pos: (f64::NAN, f64::NAN), last: [0.0; 6] } } }

fn wrap_pi(a: f64) -> f64 { racer_ai::wrap_pi(a) }

impl PreStep {
    pub fn engine_power(&self) -> f64 { if self.engine >= 1.0 { 0.0 } else { 1.0 - (1.0 - ENG_MIN_POWER) * self.engine } }
    fn hit_engine(&mut self, closing: f64) {
        let ex = closing - ENG_ONSET; if ex <= 0.0 { return; }
        self.engine = (self.engine + (1.0 - self.engine) * (ex / 30.0).min(1.0)).clamp(0.0, 1.0);
    }
    pub fn damage_mu(&self, i: usize) -> f64 { 1.0 - (1.0 - DMG_FLOOR) * self.damage[i] }
    fn hit(&mut self, corner: usize, closing: f64) {
        let ex = closing - DMG_ONSET; if ex <= 0.0 { return; }
        self.damage[corner] = (self.damage[corner] + (1.0 - self.damage[corner]) * (ex / 20.0).min(1.0)).clamp(0.0, 1.0);
    }
    pub fn impact(&mut self, fx: f64, fy: f64, closing: f64) {
        let mag = hypot(fx, fy);
        if mag < 1e-6 { for c in 0..4 { self.hit(c, closing); } self.hit_engine(closing); return; }
        let (nx, ny) = (-fx / mag, -fy / mag);
        let w: Vec<f64> = WHEELS.iter().map(|&(xi, yi)| { let r = hypot(xi, yi); ((xi / r) * nx + (yi / r) * ny).max(0.0) }).collect();
        let wmax = w.iter().cloned().fold(0.0, f64::max);
        if wmax <= 0.0 { return; }
        for c in 0..4 { self.hit(c, closing * (w[c] / wmax)); }
        self.hit_engine(closing);
    }

    pub fn compute(&mut self, g: &mut dyn Ground, x: f64, z: f64, th: f64, v: f64, t: f64, dt: f64, wv: (f64, f64), m: f64, inc_live: bool, tt: [f64; 4], bnd: [f64; 4]) -> Option<Params> {
        let mut events = Vec::new();
        let mus = g.wheel_mus(x, z, th)?;
        let [cfx, cfy, cmz, cpk, chard, cclose] = g.player_contact(x, z, th, dt, wv).unwrap_or([0.0; 6]);
        self.last = [cfx, cfy, cmz, cpk, chard, cclose];
        if cclose > 1.0 && chard > 1.0e3 && inc_live { events.push(Ev::Inc { car: 0, pts: 2, t }); }
        if cpk > 1.0e3 && cclose > 0.0 { self.impact(cfx, cfy, cclose); }
        let (c, s) = (cos(th), sin(th));
        let (vbx, vby) = (wv.0 * c + wv.1 * s, -wv.0 * s + wv.1 * c);
        let (mut wfx, mut wfy) = (0.0, 0.0);
        if self.grass_n > 0 { let kd = self.grass_n as f64 / 4.0 * m * 9.80665 * GRASS_DRAG_K; wfx -= kd * vbx; wfy -= kd * vby; }
        self.grass_n = mus.iter().filter(|&&u| u < 1.0).count();
        if inc_live {
            let off = self.grass_n >= 4 && v > 3.0;
            if off && !self.off { events.push(Ev::Inc { car: 0, pts: 1, t }); }
            self.off = off;
            let (px, pz) = self.prev_pos;
            if px.is_finite() {
                let (dx, dz) = (x - px, z - pz); let d = hypot(dx, dz);
                if d > 0.05 && v > 3.0 && d < 0.2 + 0.1 * v {
                    let beta = wrap_pi(th - dz.atan2(dx)).abs();
                    let spun = beta > 100f64.to_radians();
                    if spun && !self.spun { events.push(Ev::Inc { car: 0, pts: 2, t }); }
                    self.spun = spun;
                    if beta < 45f64.to_radians() { self.spun = false; }
                }
            }
        }
        self.prev_pos = (x, z);
        let mus = if self.wet != 1 { let w = crate::wet::wet_mu(self.wet, v); [mus[0] * w, mus[1] * w, mus[2] * w, mus[3] * w] } else { mus };
        let mu = [mus[0] * tt[0] * self.damage_mu(0), mus[1] * tt[1] * self.damage_mu(1), mus[2] * tt[2] * self.damage_mu(2), mus[3] * tt[3] * self.damage_mu(3)];
        Some(Params { fx: cfx + bnd[0] + wfx, fy: cfy + bnd[1] + wfy, mz: cmz + bnd[2], cda: self.cda, mu, events })
    }
}
