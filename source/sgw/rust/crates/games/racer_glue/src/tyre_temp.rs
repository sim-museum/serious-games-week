// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::hypot;

#[derive(Clone, Copy, Debug)]
pub struct TyreCfg {
    pub air: f64, pub track: f64, pub work: f64, pub cold: f64, pub cold_exp: f64, pub hot: f64, pub hot_drop: f64, pub hot_w: f64, pub floor: f64,
    pub s0: f64, pub s1: f64, pub sn: f64, pub gs: f64, pub front: f64, pub kin: f64, pub kout: f64, pub kh: f64, pub khf: f64, pub cs: f64, pub surf_tau: f64,
    pub zone_lat: f64, pub zone_cam: f64, pub zone_cam_deg: f64, pub p_ref: f64, pub p_scale: f64, pub zone_press: f64, pub wet_cool: f64, pub wet_heat: f64,
    pub wear_f: f64, pub wear_r: f64, pub grip: bool,
}
impl Default for TyreCfg {
    fn default() -> Self {
        TyreCfg { air: 25.6, track: 39.8, work: 54.0, cold: 0.06, cold_exp: 1.0, hot: 100.0, hot_drop: 0.05, hot_w: 50.0, floor: 0.6,
            s0: 0.004, s1: 0.035, sn: 3.0, gs: 3.0, front: 2.5, kin: 0.01, kout: 0.005, kh: 0.006, khf: 2.5, cs: 0.65, surf_tau: 0.8,
            zone_lat: 0.3, zone_cam: 0.2, zone_cam_deg: 3.0, p_ref: 152.0, p_scale: 30.0, zone_press: 0.25, wet_cool: 3.0, wet_heat: 0.6,
            wear_f: 0.000154, wear_r: 5.2e-5, grip: true }
    }
}
pub const MG4: f64 = 617.0 * 9.80665 / 4.0;

#[derive(Clone, Debug)]
pub struct TyreTemp {
    pub cfg: TyreCfg, pub surf: [[f64; 3]; 4], pub carc: [[f64; 3]; 4], pub wear: [[f64; 3]; 4], pub mu: [f64; 4], pub dist: f64,
}
impl TyreTemp {
    pub fn new(cfg: TyreCfg) -> TyreTemp { TyreTemp { cfg, surf: [[cfg.track; 3]; 4], carc: [[cfg.track; 3]; 4], wear: [[1.0; 3]; 4], mu: [1.0; 4], dist: 0.0 } }

    pub fn grip_for(&self, tc: f64, wet: i32) -> f64 {
        let c = &self.cfg;
        if !c.grip { return 1.0; }
        let cold = if wet > 1 { 0.0 } else { ((c.work - tc) / (c.work - c.track)).clamp(0.0, 1.0) };
        let h = (tc - c.hot).max(0.0) / c.hot_w;
        (1.0 - c.cold * cold.powf(c.cold_exp) - c.hot_drop * h).clamp(c.floor, 1.0)
    }

    pub fn step(&mut self, tc: &[[f64; 3]; 4], v: f64, dt: f64, wet: i32, camber: Option<[f64; 4]>, pressure: Option<[f64; 4]>) {
        if !(dt > 0.0 && v.is_finite()) { return; }
        let c = self.cfg;
        let dt = dt.min(0.1); let av = v.abs();
        let cool = if wet > 1 { c.wet_cool } else { 1.0 };
        let tamb = if wet > 1 { c.air } else { c.track };
        for i in 0..4 {
            let [fx, fy, lim] = tc[i];
            let f = hypot(fx, fy) * MG4; let l = (lim * MG4).max(1.0); let u = (f / l).clamp(0.0, 1.2);
            let mut p = f * av * (c.s0 + c.s1 * u.powf(c.sn)) / 1000.0;
            if wet > 1 { p *= c.wet_heat; }
            if i < 2 { p *= c.front; }
            let a = c.zone_lat * (fy * MG4 / l).clamp(-1.0, 1.0);
            let left = i == 0 || i == 2;
            let g = camber.map_or(0.0, |x| x[i]);
            let b = c.zone_cam * (-g / c.zone_cam_deg.to_radians()).clamp(-1.0, 1.0);
            let bin = if left { b } else { -b };
            let pr = pressure.map_or(c.p_ref, |x| x[i]);
            let cm = c.zone_press * ((pr - c.p_ref) / c.p_scale).clamp(-1.0, 1.0);
            let wl = (1.0 / 3.0 - a / 2.0 - bin / 2.0 - cm / 2.0).max(0.05);
            let wr = (1.0 / 3.0 + a / 2.0 + bin / 2.0 - cm / 2.0).max(0.05);
            let wm = (1.0 / 3.0 + cm).max(0.05);
            let s = wl + wm + wr; let w = [wl / s, wm / s, wr / s];
            let mut mc = 0.0;
            if i == 0 { self.dist += av * dt / 1000.0; }
            for z in 0..3 {
                let kw = if i < 2 { c.wear_f } else { c.wear_r };
                self.wear[i][z] = (self.wear[i][z] - kw * 3.0 * w[z] * p * dt).max(0.0);
                let tcz = self.carc[i][z];
                let ts_eq = tcz - c.cs * (av / 30.0).min(1.0) * (tcz - c.air) * cool + c.gs * 3.0 * w[z] * p / cool;
                self.surf[i][z] += (ts_eq - self.surf[i][z]) * (1.0f64).min(dt / c.surf_tau);
                self.carc[i][z] += dt * (c.kin * (self.surf[i][z] - tcz) + c.kh * (if i < 2 { c.khf } else { 1.0 }) * f * av / 1000.0 - c.kout * cool * (1.0 + av / 30.0) * (tcz - tamb));
                mc += self.carc[i][z] / 3.0;
            }
            self.mu[i] = self.grip_for(mc, wet);
        }
    }
}
