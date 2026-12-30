// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::tyre_temp::{TyreTemp, MG4};
use racer_glue::hypot;
use racer_phys::jmath::expo::pow;

pub fn grip_for(t: &TyreTemp, tc: f64, wet: i32) -> f64 {
    let c = &t.cfg;
    if !c.grip { return 1.0; }
    let cold = if wet > 1 { 0.0 } else { ((c.work - tc) / (c.work - c.track)).clamp(0.0, 1.0) };
    let h = (tc - c.hot).max(0.0) / c.hot_w;
    (1.0 - c.cold * pow(cold, c.cold_exp) - c.hot_drop * h).clamp(c.floor, 1.0)
}

pub fn step(t: &mut TyreTemp, tc: &[[f64; 3]; 4], v: f64, dt: f64, wet: i32, camber: Option<[f64; 4]>, pressure: Option<[f64; 4]>) {
    if !(dt > 0.0 && v.is_finite()) { return; }
    let c = t.cfg;
    let dt = dt.min(0.1); let av = v.abs();
    let cool = if wet > 1 { c.wet_cool } else { 1.0 };
    let tamb = if wet > 1 { c.air } else { c.track };
    for i in 0..4 {
        let [fx, fy, lim] = tc[i];
        let f = hypot(fx, fy) * MG4; let l = (lim * MG4).max(1.0); let u = (f / l).clamp(0.0, 1.2);
        let mut p = f * av * (c.s0 + c.s1 * pow(u, c.sn)) / 1000.0;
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
        if i == 0 { t.dist += av * dt / 1000.0; }
        for z in 0..3 {
            let kw = if i < 2 { c.wear_f } else { c.wear_r };
            t.wear[i][z] = (t.wear[i][z] - kw * 3.0 * w[z] * p * dt).max(0.0);
            let tcz = t.carc[i][z];
            let ts_eq = tcz - c.cs * (av / 30.0).min(1.0) * (tcz - c.air) * cool + c.gs * 3.0 * w[z] * p / cool;
            t.surf[i][z] += (ts_eq - t.surf[i][z]) * (1.0f64).min(dt / c.surf_tau);
            t.carc[i][z] += dt * (c.kin * (t.surf[i][z] - tcz) + c.kh * (if i < 2 { c.khf } else { 1.0 }) * f * av / 1000.0 - c.kout * cool * (1.0 + av / 30.0) * (tcz - tamb));
            mc += t.carc[i][z] / 3.0;
        }
        t.mu[i] = grip_for(t, mc, wet);
    }
}

pub fn tt_state(t: &TyreTemp, i: usize) -> i8 {
    let mc = (t.carc[i][0] + t.carc[i][1] + t.carc[i][2]) / 3.0;
    if mc < t.cfg.work { -1 } else if mc > t.cfg.hot { 1 } else { 0 }
}

pub fn tt_colour(t: f64) -> (f64, f64, f64) {
    let k = [(45.0, (0.20, 0.45, 1.00)), (60.0, (0.15, 0.85, 0.30)), (90.0, (0.25, 0.90, 0.25)), (110.0, (0.95, 0.85, 0.15)), (130.0, (1.0, 0.20, 0.10))];
    if t <= k[0].0 { return k[0].1; }
    for j in 1..k.len() {
        if t <= k[j].0 {
            let f = (t - k[j - 1].0) / (k[j].0 - k[j - 1].0); let (a, b) = (k[j - 1].1, k[j].1);
            return (a.0 + f * (b.0 - a.0), a.1 + f * (b.1 - a.1), a.2 + f * (b.2 - a.2));
        }
    }
    k[k.len() - 1].1
}

pub fn patch_area_k(fz: f64, fz0: f64, p: f64, p0: f64) -> Option<f64> {
    if !(fz.is_finite() && fz0.is_finite() && p.is_finite() && p0.is_finite() && fz0 > 0.0 && p > 0.0 && p0 > 0.0) { return None; }
    Some((fz.max(0.0) / p) / (fz0 / p0))
}

pub const PATCH_TAU: f64 = 0.15;

#[derive(Clone, Copy, Debug, Default)]
pub struct PatchFilter { k: Option<[f64; 4]>, t: f64 }
impl PatchFilter {
    pub fn step(&mut self, raw: Option<[f64; 4]>, t: f64) -> Option<[f64; 4]> {
        let dt = t - self.t; self.t = t;
        self.k = match (raw, self.k) {
            (None, _) => None,
            (Some(r), Some(k)) if (0.0..0.5).contains(&dt) => { let a = 1.0 - (-dt / PATCH_TAU).exp(); Some(std::array::from_fn(|i| k[i] + a * (r[i] - k[i]))) }
            (Some(r), _) => Some(r),
        };
        self.k
    }
}

