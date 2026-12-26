// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{clamp, hypot, max, min};
use racer_build::xply::{Fig, Law, Thermal, TyreObj};
use racer_phys::jmath::trig;

pub const AMB: f64 = 295.0;

#[derive(Clone, Debug)]
pub struct CpTyre {
    pub th: Thermal, pub p_opt: f64, pub law: Law,
    pub pcold: f64,
    pub ts: [f64; 3], pub tc: [f64; 3],
    pub phot: f64, pub kp: f64, pub grip: f64,
}

pub fn state_of_heat(x: f64) -> i8 { if x > 0.5 { -1 } else if x < -0.5 { 1 } else { 0 } }

pub fn grip_law(l: &Law, thot: f64, phot: f64, t_opt: f64, p_opt: f64) -> f64 {
    let dt = thot - t_opt; let dp = phot - p_opt;
    (1.0 + (if dt <= 0.0 { l.t_lo } else { l.t_hi }) * (dt * dt)) * (1.0 + (if dp <= 0.0 { l.p_lo } else { l.p_hi }) * (dp * dp))
}

impl CpTyre {
    pub fn new(o: &TyreObj, law: Law, pcold: f64, t0: f64) -> Option<CpTyre> {
        let th = o.thermal?;
        let mut t = CpTyre { th, p_opt: o.p_opt, law, pcold, ts: [t0; 3], tc: [t0; 3], phot: 0.0, kp: 1.0, grip: 1.0 };
        t.pressure();
        Some(t)
    }
    pub fn ring_rgb(&self) -> [f64; 3] {
        let x = self.heat();
        let h = 2.0 * (1.0 + x);
        if h <= 1.0 { [1.0, h, 0.0] } else if h <= 2.0 { [2.0 - h, 1.0, 0.0] } else if h <= 3.0 { [0.0, 1.0, h - 2.0] } else { [0.0, 4.0 - h, 1.0] }
    }
    pub fn heat(&self) -> f64 {
        let t = (self.tc[0] + self.tc[1] + self.tc[2]) / 3.0;
        let g = grip_law(&self.law, t, self.pcold * t / AMB, self.th.t_opt, self.p_opt);
        ((1.0 - g) / (1.0 - 0.985)).clamp(0.0, 1.0) * if t < self.th.t_opt { 1.0 } else { -1.0 }
    }
    pub fn state(&self) -> i8 { state_of_heat(self.heat()) }
    pub fn pressure(&mut self) {
        self.phot = (self.tc[0] + self.tc[1] + self.tc[2]) * self.pcold / 3.0 / AMB;
        self.kp = 0.25 + 0.75 * self.phot / self.p_opt;
    }
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, i: usize, fx: f64, fy: f64, fz: f64, d: f64, vsx: f64, vy: f64, wspd: f64, v: f64, dt: f64, camber: f64) {
        let (o, l) = (self.th, self.law);
        self.pressure();
        let omd = 1.0 - d;
        let ps = hypot(fx * omd * vsx, fy * vy * omd);
        let pc = 0.01 / self.kp * max(fz, 0.0) * wspd.abs();
        let c = (if i % 2 == 0 { 1.0 } else { -1.0 }) * camber;
        let (l0, l2) = if c > 0.139626 { (0.5, 1.5) } else if c < -0.139626 { (1.5, 0.5) } else { (1.0 - c * 7.16197 * 0.5, 1.0 + c * 7.16197 * 0.5) };
        let l1 = (self.kp + 1.0) * 0.5;
        let w = [l0 / l1, l1, l2 / l1];
        let f5 = (max(v, 0.0) + 2.0).sqrt() * dt * l.cool;
        let ks = o.area_tread * f5;
        let gt = grip_law(&l, max(max(self.ts[0], self.ts[1]), self.ts[2]), self.phot, o.t_opt, self.p_opt);
        for z in 0..3 {
            let q = (self.ts[z] - self.tc[z]) * o.cond;
            self.ts[z] += (ps * w[z] - q) / o.cap_surf * dt;
            self.tc[z] += (pc + q) / o.cap_carc * dt;
            self.ts[z] -= (self.ts[z] - AMB) * ks / o.cap_surf;
            self.tc[z] -= (self.tc[z] - AMB) * f5 * o.area_side / o.cap_carc;
            self.tc[z] = min(self.tc[z], o.t_max); self.ts[z] = min(self.ts[z], o.t_max);
        }
        let cc = l.ccond;
        let f = (self.tc[1] - self.tc[0]) / o.cap_carc * dt * o.cond * cc; self.tc[1] -= f; self.tc[0] += f;
        let f = (self.tc[1] - self.tc[2]) / o.cap_carc * dt * o.cond * cc; self.tc[1] -= f; self.tc[2] += f;
        self.grip = clamp(gt * 1.0, 0.3, 1.0);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Slip { pub alpha: [f64; 4], pub kappa: [f64; 4], pub dd: [f64; 4], pub fz: [f64; 4], pub fx: [f64; 4], pub fy: [f64; 4] }

pub fn muy_factor(muy_speed: f64, w: f64) -> f64 { max(0.3, 1.0 - muy_speed * w.abs()) }

#[derive(Clone, Debug)]
pub struct X55 {
    pub tyres: [CpTyre; 4],
    pub camber: [f64; 4],
    pub muy_speed: f64,
    pub mu: [f64; 4], pub kp: [f64; 4], pub muyv: [f64; 4],
    pub brake_t: f64,
    pub brake_peak: f64, pub fade_s: f64,
    pub stepped: bool,
    pub radial: bool,
    pub fade_on: bool,
    pub patch: [[f64; 2]; 2],
}

pub fn brake_t0(v: Option<&str>) -> f64 { v.and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(20.0).clamp(20.0, 500.0) }
pub fn fade_armed(radial: bool, fade: Option<&str>, fade_radial: Option<&str>) -> bool { fade != Some("0") && (!radial || fade_radial != Some("0")) }

pub const T0: f64 = 295.0;

impl X55 {
    pub fn new(fig: &Fig, pcold: [f64; 4], camber: [f64; 4]) -> Option<X55> {
        let law = fig.law55?;
        let mk = |i: usize| CpTyre::new(&fig.tyres[i], law, pcold[i], T0);
        let tyres = [mk(0)?, mk(1)?, mk(2)?, mk(3)?];
        Some(X55 { tyres, camber, muy_speed: fig.muy_speed, mu: [1.0; 4], kp: [1.0; 4], muyv: [1.0; 4], brake_t: 20.0, brake_peak: 20.0, fade_s: 0.0, stepped: false, radial: false, fade_on: true, patch: racer_build::xply::patch(fig) })
    }
    pub fn arm(mut self, radial: bool) -> X55 {
        let e = |k: &str| std::env::var(k).ok();
        self.radial = radial;
        self.fade_on = fade_armed(radial, e("JM_BRAKE_FADE").as_deref(), e("JM_BRAKE_FADE55_RADIAL").as_deref());
        let t0 = brake_t0(e("JM_BRAKE_T0").as_deref());
        self.brake_t = t0; self.brake_peak = t0; self.fade_s = 0.0;
        self
    }
    pub fn for_ai(fig: &Fig) -> Option<X55> {
        let p = |i: usize| fig.tyres[i].thermal.map(|t| t.p_cold_dflt);
        X55::new(fig, [p(0)?, p(1)?, p(2)?, p(3)?], [0.0; 4])
    }
    pub fn tyre_step(&mut self, s: &Slip, v: f64, dt: f64) {
        if !(dt > 0.0 && v.is_finite()) { return; }
        let dt = min(dt, 0.1); let vv = max(v.abs(), 1.0);
        self.stepped = true;
        for i in 0..4 {
            let al = clamp(s.alpha[i], -1.4, 1.4);
            let vsx = s.kappa[i] * vv; let vy = trig::tan(al) * vv;
            self.tyres[i].step(i + 1, s.fx[i], s.fy[i], s.fz[i], s.dd[i], vsx, vy, vv + vsx, v.abs(), dt, self.camber[i]);
            self.kp[i] = self.tyres[i].kp;
            self.muyv[i] = muy_factor(self.muy_speed, vv + vsx);
            self.mu[i] = self.tyres[i].grip;
        }
    }
    pub fn pedal(p: f64) -> f64 { let c = clamp(p, 0.0, 1.0); c * c }
    pub fn fade_factor(t: f64) -> f64 { if t <= 450.0 { 1.0 } else { max(0.45, 1.0 - 0.011 * (t - 450.0)) } }
    pub fn brake(&mut self, brake: f64, v: f64, dt: f64) -> f64 {
        if !self.fade_on { return brake; }
        let t = self.brake_t;
        let t = clamp(t + (1.8 * clamp(brake, 0.0, 1.0) * v - 1.332e-3 * (t - 20.0) * (max(v, 0.0) + 2.0).sqrt()) * dt, 20.0, 500.0);
        self.brake_t = t;
        self.brake_peak = max(self.brake_peak, t);
        self.fade_s += if t > 450.0 { dt } else { 0.0 };
        let f = Self::fade_factor(t);
        min(brake, f * f)
    }
    pub fn cold_drums(&mut self) { self.brake_t = 20.0; }
    pub fn drums(&self) -> Option<f64> { self.fade_on.then_some(self.brake_t) }
}

pub fn brake_band(t: f64) -> u8 { if t <= 400.0 { 1 } else if t < 450.0 { 2 } else { 3 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drum_rule() {
        let mut x = X55::new(racer_build::xply::fig("55s6"), [22.0; 4], [0.0; 4]).unwrap();
        assert_eq!(X55::pedal(0.5), 0.25);
        assert_eq!(x.brake(0.25, 30.0, 1.0 / 60.0), 0.25);
        let mut last = 1.0;
        for _ in 0..60 * 60 { last = x.brake(1.0, 70.0, 1.0 / 60.0); }
        assert!(x.brake_t > 450.0 && x.brake_t <= 500.0, "{}", x.brake_t);
        let f = X55::fade_factor(x.brake_t);
        assert_eq!(last, f * f);
        assert!(f >= 0.45 && f < 1.0);
        assert_eq!(X55::fade_factor(450.0), 1.0);
        assert!((X55::fade_factor(500.0) - 0.45).abs() < 1e-12);
    }
    #[test]
    fn arming_and_the_lamp_band() {
        assert_eq!(brake_t0(None), 20.0); assert_eq!(brake_t0(Some("500")), 500.0); assert_eq!(brake_t0(Some("900")), 500.0); assert_eq!(brake_t0(Some("x")), 20.0);
        assert!(fade_armed(false, None, None) && fade_armed(true, None, None) && fade_armed(false, None, Some("0")));
        assert!(!fade_armed(true, None, Some("0")) && !fade_armed(false, Some("0"), None));
        assert_eq!((brake_band(20.0), brake_band(400.0), brake_band(400.1), brake_band(449.9), brake_band(450.0)), (1, 1, 2, 2, 3));
        let mut x = X55::new(racer_build::xply::fig("55s6"), [22.0; 4], [0.0; 4]).unwrap();
        x.fade_on = false; x.brake_t = 500.0;
        assert_eq!(x.brake(1.0, 50.0, 0.1), 1.0, "disarmed: the brake passes through");
        assert_eq!(x.drums(), None);
    }
}
