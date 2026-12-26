// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cases::Case;
use crate::integ::Integrator;
use crate::jmath::basic::{self, clamp, hypot, max, min};
use crate::jmath::{expo, trig};

pub const WHEELS: [(f64, f64); 4] = [(1.314, 0.75), (1.314, -0.75), (-1.096, 0.75), (-1.096, -0.75)];
pub const AUTO55_MARGIN: f64 = 1.1 * 195.0 * 6.0;
pub const AUTO55_UP_FRAC: [f64; 5] = [0.88, 0.93, 0.96, 0.96, 0.96];
const TWO_PI: f64 = 2.0 * std::f64::consts::PI;
const MU_C: [f64; 4] = [1.36, 1.36, 1.40, 1.40];

#[derive(Clone, Debug)]
pub struct Settings {
    pub reverse_on: bool,
    pub reverse_ratio: f64,
    pub reverse_vmax: f64,
    pub final_: f64,
    pub rw_r: f64,
    pub maxsteer: f64,
    pub tc_on: bool,
    pub tc_slip: f64, pub tc_vlo: f64, pub tc_vhi: f64, pub tc_stlo: f64, pub tc_sthi: f64,
    pub tc_steergate: bool,
    pub vframe_inertial: bool,
    pub slope_g: bool,
    pub slope_tau: f64,
    pub auto_neutral: bool,
    pub antistall: bool,
    pub shift_rpm: f64,
    pub engbrake55: bool,
    pub gears: Vec<f64>,
    pub gearbox6_on: bool,
    pub car_in_gears6: bool,
    pub car_kr: f64,
    pub car_box: Option<(Vec<f64>, f64)>,
    pub auto55_ref: Option<(f64, f64)>,
    pub classic_box_avail: bool,
    pub classic_auto: bool,
    pub ride_h: [f64; 4],
    pub spawn_in_gear: bool,
    pub hypot_fma: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { reverse_on: true, reverse_ratio: 4.00, reverse_vmax: 2.0, final_: 4.11, rw_r: 0.334, maxsteer: 0.30,
            tc_on: false, tc_slip: 0.072, tc_vlo: 25.0, tc_vhi: 38.0, tc_stlo: 0.10, tc_sthi: 0.25, tc_steergate: false,
            vframe_inertial: true, slope_g: true, slope_tau: 0.05, auto_neutral: true, antistall: true, shift_rpm: 8900.0,
            engbrake55: true, gears: vec![2.23, 1.72, 1.32, 1.09, 0.916], gearbox6_on: true, car_in_gears6: false,
            car_kr: 1.0, car_box: None, auto55_ref: None, classic_box_avail: false, classic_auto: false, ride_h: [0.0; 4], spawn_in_gear: false, hypot_fma: true }
    }
}
impl Settings {
    pub fn registered(&self, car_kr: f64, car_in_gears6: bool, auto55_ref: Option<(f64, f64)>, gears: Option<(&[f64], f64)>,
                      car_box: Option<(Vec<f64>, f64)>) -> Settings {
        let mut s = self.clone();
        s.car_kr = car_kr; s.car_in_gears6 = car_in_gears6; s.auto55_ref = auto55_ref;
        if let Some((g, fin)) = gears { for (i, x) in g.iter().enumerate() { if i < s.gears.len() { s.gears[i] = *x; } } s.final_ = fin; }
        if car_box.is_some() { s.car_box = car_box; }
        s
    }
    pub fn ngears(&self) -> i64 {
        if let Some((r, _)) = &self.car_box { r.len() as i64 }
        else if self.gearbox6_on && self.car_in_gears6 { 6 } else { self.gears.len() as i64 }
    }
    pub fn gearratio(&self, g: i64) -> f64 {
        if g == -1 { return -self.reverse_ratio; }
        if g <= 0 { return 0.0; }
        let gg = g.min(self.ngears());
        if let Some((r, _)) = &self.car_box { return r[(gg - 1) as usize]; }
        self.ratio_n(gg, self.ngears())
    }
    fn ratio_n(&self, g: i64, n: i64) -> f64 {
        let gs = &self.gears;
        if n == gs.len() as i64 { gs[(g - 1) as usize] }
        else { gs[0] * expo::pow(gs[gs.len() - 1] / gs[0], ((g - 1) as f64) / ((n - 1) as f64)) }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ClassicBox {
    pub phase: i64, pub t: f64, pub target: i64, pub tq: f64, pub e: f64, pub thr: f64, pub clu: f64,
    pub rec: bool, pub req: i64, pub asoff: bool,
}
impl ClassicBox {
    pub fn new() -> Self { ClassicBox { phase: 0, t: 0.0, target: 0, tq: 0.0, e: 1.0, thr: -1.0, clu: -1.0, rec: false, req: 0, asoff: false } }
}

struct Slots {
    thr: usize, brk: usize, st: usize, gr: usize, clu: usize, zr: [usize; 4], vr: [usize; 4], sgx: usize, sgy: usize,
    anti: usize, we: usize, r: usize, vreset: [usize; 14], vst: [usize; 5],
}
fn need(x: Option<usize>, what: &str) -> usize { x.unwrap_or_else(|| panic!("racer_phys::drive: the case has no {what}")) }
impl Slots {
    fn new(c: &Case) -> Slots {
        let (p, s) = (c.params, c.states);
        Slots {
            thr: need(p.throttle, "throttle"), brk: need(p.brake, "brake"), st: need(p.delta, "delta"), gr: need(p.gear, "gear"),
            clu: need(p.clutch, "clutch"),
            zr: [need(p.zrFL, "zrFL"), need(p.zrFR, "zrFR"), need(p.zrRL, "zrRL"), need(p.zrRR, "zrRR")],
            vr: [need(p.vrFL, "vrFL"), need(p.vrFR, "vrFR"), need(p.vrRL, "vrRL"), need(p.vrRR, "vrRR")],
            sgx: need(p.sgx, "sgx"), sgy: need(p.sgy, "sgy"), anti: need(p.antistall, "antistall"),
            we: need(s.omega_e, "omega_e"), r: need(s.r, "r"),
            vreset: [need(s.z, "z"), need(s.w, "w"), need(s.th, "th"), need(s.q, "q"), need(s.ph, "ph"), need(s.pp, "pp"),
                     need(s.wFL_zu, "wFL.zu"), need(s.wFL_vu, "wFL.vu"), need(s.wFR_zu, "wFR.zu"), need(s.wFR_vu, "wFR.vu"),
                     need(s.wRL_zu, "wRL.zu"), need(s.wRL_vu, "wRL.vu"), need(s.wRR_zu, "wRR.zu"), need(s.wRR_vu, "wRR.vu")],
            vst: [need(s.w, "w"), need(s.wFL_vu, "wFL.vu"), need(s.wFR_vu, "wFR.vu"), need(s.wRL_vu, "wRL.vu"), need(s.wRR_vu, "wRR.vu")],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step { Done, Respawn }

pub struct Car {
    pub integ: Integrator,
    pub set: Settings,
    case: &'static Case,
    slots: Slots,
    obs: Vec<f64>,
    pub gear: i64,
    pub zref: f64,
    pub zr_prev: [f64; 4],
    pub x: f64, pub y: f64, pub z: f64, pub theta: f64, pub v: f64, pub t: f64, pub rpm: f64, pub gear_n: i64,
    pub tc: [[f64; 3]; 4],
    pub fz: [f64; 4],
    pub pitch: f64, pub roll: f64, pub vacc: f64, pub heave: f64,
    pub rh: [f64; 4],
    pub grounded: bool,
    pub toff: f64,
    pub vref: f64, pub vref_set: bool,
    pub gsl: [f64; 2], pub gsl_set: bool,
    pub bx: Option<ClassicBox>,
}

impl Car {
    pub fn new(case: &'static Case, integ: Integrator, set: Settings) -> Car {
        Car { slots: Slots::new(case), obs: vec![0.0; case.n_observed], case, integ, set,
              gear: 0, zref: 0.0, zr_prev: [0.0; 4], x: 0.0, y: 0.0, z: 0.0, theta: 0.0, v: 0.0, t: 0.0, rpm: 0.0, gear_n: 1,
              tc: [[0.0; 3]; 4], fz: [0.0; 4], pitch: 0.0, roll: 0.0, vacc: 9.80665, heave: 0.0, rh: [0.0; 4], grounded: true, toff: 0.0,
              vref: 0.0, vref_set: false, gsl: [0.0; 2], gsl_set: false, bx: None }
    }

    #[inline] fn s_gr(&mut self, v: f64) { self.integ.p[self.slots.gr] = v; }
    #[inline] fn s_clu(&mut self, v: f64) { self.integ.p[self.slots.clu] = v; }
    #[inline] fn s_state(&mut self, i: usize, v: f64) { self.integ.u[i] = v; self.integ.u_modified(); }
    fn set_antistall(&mut self, on: bool) { self.integ.p[self.slots.anti] = if on { 1.0 } else { 0.0 }; }
    pub fn vref_clear(&mut self) { self.vref_set = false; }
    fn observe(&mut self) {
        (self.case.observed)(&mut self.obs, &self.integ.u, &self.integ.p, &self.integ.ini, self.integ.t);
    }
    pub fn ffb_obs(&mut self) -> FfbObs {
        self.observe();
        let (o, p) = (self.case.obs, self.case.params);
        let g = |i: Option<usize>| i.map(|k| self.obs[k]);
        let pr = |i: Option<usize>| i.map(|k| self.integ.p[k]);
        let two = |a: Option<f64>, b: Option<f64>| match (a, b) { (Some(a), Some(b)) => Some([a, b]), _ => None };
        FfbObs {
            tau: g(o.col_tau), u: g(o.u), v: g(o.v), r: g(o.r),
            alpha: two(g(o.FL_alpha), g(o.FR_alpha)), fz: two(g(o.FL_Fz), g(o.FR_Fz)), fy: two(g(o.FL_Fy), g(o.FR_Fy)), s: two(g(o.FL_s), g(o.FR_s)),
            calpha: two(g(o.FL_C_alpha), g(o.FR_C_alpha)), muye: two(g(o.FL_mu_ye), g(o.FR_mu_ye)),
            a: pr(p.a), tf: pr(p.tf), delta: pr(p.delta), toe_f: pr(p.toe_f),
        }
    }
    pub fn fz_static(&self) -> Option<[f64; 4]> {
        let p = self.case.params; let v = |i: Option<usize>| i.and_then(|k| self.integ.p.get(k).copied()).filter(|x| x.is_finite() && *x > 0.0);
        if let (Some(a), Some(b), Some(c), Some(d)) = (v(p.tvFL_Fz_static), v(p.tvFR_Fz_static), v(p.tvRL_Fz_static), v(p.tvRR_Fz_static)) { return Some([a, b, c, d]); }
        let (m, a, b) = (v(p.m)?, v(p.a)?, v(p.b)?); let g = v(p.g).unwrap_or(9.80665);
        let (f, r) = (m * g * b / (a + b) / 2.0, m * g * a / (a + b) / 2.0);
        Some([f, f, r, r])
    }
    fn ob(&self) -> ObsView { let o = self.case.obs; ObsView {
        x: need(o.X, "X"), y: need(o.Y, "Y"), psi: need(o.psi, "psi"), u: need(o.u, "u"), v: need(o.v, "v"), rpm: need(o.rpm, "rpm"),
        fx: [need(o.FL_Fx, "FL.Fx"), need(o.FR_Fx, "FR.Fx"), need(o.RL_Fx, "RL.Fx"), need(o.RR_Fx, "RR.Fx")],
        fy: [need(o.FL_Fy, "FL.Fy"), need(o.FR_Fy, "FR.Fy"), need(o.RL_Fy, "RL.Fy"), need(o.RR_Fy, "RR.Fy")],
        z: need(o.z, "z"), th: need(o.th, "th"), ph: need(o.ph, "ph"), az: need(o.az, "az"),
        fz: [need(o.FzFL, "FzFL"), need(o.FzFR, "FzFR"), need(o.FzRL, "FzRL"), need(o.FzRR, "FzRR")], wr: need(o.omega_r, "omega_r") } }

    pub fn box_drop(&mut self) {
        if let Some(b) = self.bx { if b.asoff { let a = self.set.antistall; self.set_antistall(a); } self.bx = None; }
    }
    fn classic_box(&mut self, manual: bool) -> bool {
        if self.set.classic_box_avail && (manual || self.set.classic_auto) {
            if self.bx.is_none() { self.bx = Some(ClassicBox::new()); }
            true
        } else { self.box_drop(); false }
    }
    fn box_request(&mut self, dir: i64) -> bool {
        let mut b = self.bx.unwrap();
        if b.phase != 0 { return false; }
        if dir > 0 {
            if !(0 <= self.gear && self.gear < self.set.ngears()) { return false; }
            b.target = self.gear + 1; b.phase = 1;
        } else {
            if self.gear < 1 { return false; }
            b.target = self.gear - 1; b.phase = 5;
        }
        b.t = 0.0; self.bx = Some(b); true
    }
    fn box_run(&mut self, auto: bool) {
        let mut b = self.bx.unwrap();
        while b.phase != 0 && b.t <= 1e-9 {
            match b.phase {
                1 => { b.t += 0.13; b.phase = 2; if auto { b.thr = 0.0; } }
                2 => { self.s_gr(0.0); b.t += 0.09; b.phase = 3; }
                3 => { b.t += 0.09; b.phase = 4; }
                4 => { self.gear = b.target; let r = self.set.gearratio(self.gear); self.s_gr(r); b.phase = 0; if auto { b.thr = -1.0; } }
                5 => { b.t += if b.tq > 0.0 { 0.02 } else { 0.13 }; b.phase = 6; }
                6 => { self.s_gr(0.0); if self.rpm > 1800.0 && b.target >= 1 { b.thr = 0.5; } b.t += 0.2; b.phase = 7; }
                7 => { b.thr = -1.0; b.clu = 0.0; b.t += 0.15; b.phase = 8; }
                _ => { self.gear = b.target; let r = self.set.gearratio(self.gear); self.s_gr(r); b.clu = -1.0; b.rec = true;
                       b.tq = if b.target >= 2 { 0.8 } else { 0.0 }; b.phase = 0; }
            }
        }
        self.bx = Some(b);
    }
    fn box_clutch(&mut self, mut want: f64, manual: bool, dt: f64) {
        let mut b = self.bx.unwrap();
        if b.clu >= 0.0 { want = b.clu; }
        if manual || b.clu >= 0.0 || b.rec {
            let r = if want > b.e { if self.v < 4.4704 { 1.0 } else { 4.0 } } else { 10.0 };
            b.e = if want > b.e { min(want, b.e + r * dt) } else { max(want, b.e - r * dt) };
            if !manual && b.clu < 0.0 && b.e >= want { b.rec = false; }
        } else { b.e = want; }
        self.bx = Some(b);
        self.s_clu(clamp(1.0 - b.e, 0.0, 1.0));
    }
    fn engbrake55_down(&self, u: f64, throttle: f64, brake: f64) -> bool {
        if !(self.set.engbrake55 && brake > 0.05 && throttle < 0.2 && self.gear >= 3 && self.set.car_box.is_some() && self.set.classic_auto) {
            return false;
        }
        let Some((xd, xu)) = self.set.auto55_ref else { return false };
        let n = self.gear;
        let (r0, r1, r2) = (self.set.gearratio(n), self.set.gearratio(n - 1), self.set.gearratio(n - 2));
        let rpm = (u / self.set.rw_r) * r0 * self.set.car_box.as_ref().unwrap().1 * 60.0 / TWO_PI;
        rpm <= 0.9 * xu * r0 / r2 || (rpm < 0.9 * xd && rpm * r1 / r0 < xu - AUTO55_MARGIN)
    }

    pub fn respawn(&mut self) {
        let g0: i64 = if self.set.spawn_in_gear { 1 } else { 0 };
        self.toff += self.integ.t;
        self.integ.reinit();
        self.gear = g0; let r = self.set.gearratio(g0); self.s_gr(r); self.box_drop();
        for k in 0..14 { let i = self.slots.vreset[k]; self.s_state(i, 0.0); }
        self.vref_clear();
        let o = self.ob();
        self.observe();
        self.x = self.obs[o.x]; self.z = self.obs[o.y]; self.theta = self.obs[o.psi]; self.v = self.obs[o.u]; self.rpm = self.obs[o.rpm];
        self.heave = 0.0; self.pitch = 0.0; self.roll = 0.0; self.vacc = 9.80665;
        self.zr_prev = [0.0; 4]; self.y = self.zref;
    }

    pub fn place(&mut self, x: f64, z: f64, theta: f64, v: f64) {
        let st = self.case.states;
        self.s_state(need(st.X, "X"), x); self.s_state(need(st.Y, "Y"), z);
        if let Some(i) = st.psi { self.s_state(i, theta); }
        self.s_state(need(st.u, "u"), v); self.s_state(need(st.v, "v"), 0.0);
        self.x = x; self.z = z; self.theta = theta; self.v = v;
    }

    pub fn reseat(&mut self, x: f64, z: f64, theta: f64, h: Option<f64>) {
        self.place(x, z, theta, 0.0);
        let (r, we) = (self.slots.r, self.slots.we);
        self.s_state(r, 0.0);
        let st = self.case.states;
        for i in [st.omega_f, st.omega_RL, st.omega_RR].into_iter().flatten() { self.s_state(i, 0.0); }
        self.s_state(we, 209.4);
        self.rpm = (209.4 * 60.0) / TWO_PI;
        for k in 0..14 { let i = self.slots.vreset[k]; self.s_state(i, 0.0); }
        self.vref_clear(); self.gsl_set = false;
        self.heave = 0.0; self.pitch = 0.0; self.roll = 0.0; self.vacc = 9.80665;
        if let Some(h) = h.filter(|h| h.is_finite()) { self.zref = h; self.y = self.zref; }
        self.zr_prev = [0.0; 4];
    }

    pub fn settle(&mut self, zref: Option<f64>) {
        for k in 0..14 { let i = self.slots.vreset[k]; self.s_state(i, 0.0); }
        if let Some(h) = zref.filter(|h| h.is_finite()) { self.zref = h; }
        self.heave = 0.0; self.pitch = 0.0; self.roll = 0.0; self.y = self.zref;
    }

    fn slope_gravity(&mut self, terr: &[f64; 4], grounded: bool, subdt: f64) {
        let (mut sx, mut sy) = (0.0f64, 0.0f64);
        if self.set.slope_g && grounded && terr.iter().all(|x| x.is_finite()) {
            let mut gx = ((terr[0] + terr[1]) - (terr[2] + terr[3])) / (2.0 * (WHEELS[0].0 - WHEELS[2].0));
            let mut gy = ((terr[0] + terr[2]) - (terr[1] + terr[3])) / (2.0 * (WHEELS[0].1 - WHEELS[1].1));
            gx = clamp(gx, -0.35, 0.35); gy = clamp(gy, -0.35, 0.35);
            sx = gx / (1.0 + basic::pow2(gx) + basic::pow2(gy)).sqrt();
            sy = gy / (1.0 + basic::pow2(gx) + basic::pow2(gy)).sqrt();
        }
        let p = if self.gsl_set { self.gsl } else { [sx, sy] };
        let alpha = min(1.0, subdt / self.set.slope_tau);
        let q = [p[0] + alpha * (sx - p[0]), p[1] + alpha * (sy - p[1])];
        self.gsl = q; self.gsl_set = true;
        self.integ.p[self.slots.sgx] = q[0]; self.integ.p[self.slots.sgy] = q[1];
    }

    fn substeps(&mut self, groundz: &mut dyn FnMut(f64, f64) -> f64, nsub: i64, subdt: f64) -> [f64; 4] {
        let o = self.ob();
        self.observe();
        let mut a9 = self.get9(&o);
        let mut terr = [0.0f64; 4];
        for _ in 0..nsub {
            let (x, z, theta) = (a9[0], a9[1], a9[2]);
            let cos_t = trig::cos(theta); let sin_t = trig::sin(theta);
            let (u, v) = (a9[3], a9[4]);
            let vwx = u * cos_t - v * sin_t; let vwz = u * sin_t + v * cos_t;
            let spd = hypot(vwx, vwz, self.set.hypot_fma);
            let dirx = if spd > 0.5 { vwx / spd } else { cos_t };
            let dirz = if spd > 0.5 { vwz / spd } else { sin_t };
            let mut terr_s = [0.0f64; 4];
            for i in 0..4 {
                let (xi, yi) = WHEELS[i];
                let wx = x + xi * cos_t - yi * sin_t; let wz = z + xi * sin_t + yi * cos_t;
                let h = groundz(wx, wz);
                terr_s[i] = if h.is_finite() { h } else { self.zref };
            }
            let dl = 1.0f64;
            let mut vr = [0.0f64; 4];
            for i in 0..4 {
                let (xi, yi) = WHEELS[i];
                let wx = x + xi * cos_t - yi * sin_t; let wz = z + xi * sin_t + yi * cos_t;
                let ha = groundz(wx + dirx * dl, wz + dirz * dl);
                vr[i] = if ha.is_finite() { clamp((ha - terr_s[i]) / dl * spd, -25.0, 25.0) } else { 0.0 };
            }
            let terr_cg = (((terr_s[0] + terr_s[1]) + terr_s[2]) + terr_s[3]) / 4.0;
            let sum_fz = a9[5] + a9[6] + a9[7] + a9[8];
            let grounded = sum_fz > 0.15 * 617.0 * 9.80665;
            self.grounded = grounded;
            self.slope_gravity(&terr_s, grounded, subdt);
            let vr_cg = (((vr[0] + vr[1]) + vr[2]) + vr[3]) / 4.0;
            if self.set.vframe_inertial {
                let vref = if terr_cg.is_finite() { vr_cg + clamp(terr_cg - self.zref, -1.5, 1.5) * 10.0 }
                           else if self.vref_set { self.vref } else { 0.0 };
                let vref0 = if self.vref_set { self.vref } else { vref };
                if vref != vref0 {
                    let d = vref0 - vref;
                    for k in 0..5 { let i = self.slots.vst[k]; let nv = self.integ.u[i] + d; self.integ.u[i] = nv; }
                    self.integ.u_modified();
                }
                self.vref = vref; self.vref_set = true; self.zref += vref * subdt;
                let mut zr = [0.0f64; 4];
                for i in 0..4 { zr[i] = terr_s[i] - self.zref; }
                for i in 0..4 { self.integ.p[self.slots.zr[i]] = zr[i]; self.integ.p[self.slots.vr[i]] = vr[i] - vref; }
                self.zr_prev = zr;
            } else {
                if grounded && terr_cg.is_finite() {
                    self.zref = self.zref + (vr_cg * subdt + clamp(terr_cg - self.zref, -1.5, 1.5) * 10.0 * subdt);
                }
                let mut zr = [0.0f64; 4];
                for i in 0..4 { zr[i] = terr_s[i] - self.zref; }
                for i in 0..4 { self.integ.p[self.slots.zr[i]] = zr[i]; self.integ.p[self.slots.vr[i]] = vr[i]; }
                self.zr_prev = zr;
            }
            self.integ.step_to(subdt);
            self.observe();
            a9 = self.get9(&o);
            terr = terr_s;
        }
        self.observe();
        terr
    }
    fn get9(&self, o: &ObsView) -> [f64; 9] {
        let a = &self.obs;
        [a[o.x], a[o.y], a[o.psi], a[o.u], a[o.v], a[o.fz[0]], a[o.fz[1]], a[o.fz[2]], a[o.fz[3]]]
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, throttle: f64, brake: f64, steer: f64, dt: f64, clutch: f64, up: bool, dn: bool, manual: bool,
                lock: f64, groundz: &mut dyn FnMut(f64, f64) -> f64) -> Step {
        let o = self.ob();
        let has_box = self.classic_box(manual);
        if has_box {
            let mut b = self.bx.unwrap();
            if b.phase != 0 { b.t -= dt; }
            b.tq = max(b.tq - dt, 0.0);
            self.bx = Some(b);
            if manual != b.asoff {
                let on = !manual && self.set.antistall;
                self.set_antistall(on);
                self.bx.as_mut().unwrap().asoff = manual;
            }
        }
        if manual {
            self.s_clu(clamp(clutch, 0.0, 1.0));
            if has_box {
                if up && self.gear >= 0 { self.box_request(1); }
                else if up && self.gear < 0 && self.bx.unwrap().phase == 0 { self.gear += 1; let r = self.set.gearratio(self.gear); self.s_gr(r); }
                if dn && self.gear >= 1 { self.box_request(-1); }
                else if dn && self.bx.unwrap().phase == 0 && self.set.reverse_on && self.gear == 0 && self.v.abs() < self.set.reverse_vmax {
                    self.gear -= 1; let r = self.set.gearratio(self.gear); self.s_gr(r);
                }
            } else {
                if up && self.gear < self.set.ngears() { self.gear += 1; let r = self.set.gearratio(self.gear); self.s_gr(r); }
                if dn && (self.gear > 0 || (self.set.reverse_on && self.gear == 0 && self.v.abs() < self.set.reverse_vmax)) {
                    self.gear -= 1; let r = self.set.gearratio(self.gear); self.s_gr(r);
                }
            }
        } else {
            if self.set.reverse_on && dn && self.v.abs() < self.set.reverse_vmax && 0 <= self.gear && self.gear <= 1 {
                self.gear = -1; let r = self.set.gearratio(-1); self.s_gr(r);
            } else if up && self.gear == -1 {
                self.gear = 0;
            }
            if self.gear == 0 && (!self.set.auto_neutral || throttle >= 0.05) {
                let mut g = 1i64;
                while g < self.set.ngears()
                    && self.v.abs() > 0.9 * (9500.0 * TWO_PI / 60.0) / (self.set.gearratio(g) * self.set.final_) * self.set.rw_r { g += 1; }
                self.gear = g; let r = self.set.gearratio(g); self.s_gr(r);
            }
            let held = self.v.abs() < 1.0 && throttle < 0.05;
            let ae = if held { 0.0 } else { clamp((self.rpm - 1400.0) / 1000.0, 0.0, 1.0) * clamp(max(2.0 * throttle, self.v / 2.0), 0.0, 1.0) };
            self.s_clu(clamp(1.0 - ae, 0.0, 1.0));
            if has_box {
                let req = self.bx.unwrap().req;
                if req != 0 { self.box_request(req); }
                self.bx.as_mut().unwrap().req = 0;
                self.box_run(true);
                self.box_clutch(clamp(ae, 0.0, 1.0), false, dt);
            }
        }
        if has_box && manual {
            self.box_run(false);
            let want = if self.v < 4.4704 && throttle < 0.2 { 0.0 } else { 1.0 - clamp(clutch, 0.0, 1.0) };
            self.box_clutch(want, true, dt);
        }
        let mut thr = clamp(throttle, 0.0, 1.0);
        if has_box { let bt = self.bx.unwrap().thr; if bt >= 0.0 { thr = bt; } }
        if self.set.tc_on && thr > 0.0 {
            self.observe();
            let (a_u, a_wr) = (self.obs[o.u], self.obs[o.wr]);
            let gspeed = clamp((a_u.abs() - self.set.tc_vlo) / (self.set.tc_vhi - self.set.tc_vlo), 0.0, 1.0);
            let gsteer = if self.set.tc_steergate {
                clamp((steer.abs() - self.set.tc_stlo) / max(self.set.tc_sthi - self.set.tc_stlo, 1e-6), 0.0, 1.0) } else { 0.0 };
            let gate = max(gspeed, gsteer);
            if gate > 0.0 {
                let kr = (a_wr * self.set.rw_r - a_u) / max(a_u.abs(), 3.0);
                if kr > self.set.tc_slip {
                    thr *= clamp(1.0 - 4.0 * gate * (kr - self.set.tc_slip) / self.set.tc_slip, 0.05, 1.0);
                }
            }
        }
        self.integ.p[self.slots.thr] = thr;
        self.integ.p[self.slots.brk] = clamp(brake, 0.0, 1.0);
        self.integ.p[self.slots.st] = clamp(steer, -lock, lock) * self.set.maxsteer;
        let delta = max(dt, 1e-3);
        let nsub = (delta * 300.0).round_ties_even() as i64;
        let nsub = nsub.max(1);
        let subdt = delta / nsub as f64;
        let terr = self.substeps(groundz, nsub, subdt);
        let a = |k: usize, s: &Self| s.obs[k];
        self.x = a(o.x, self); self.z = a(o.y, self); self.theta = a(o.psi, self);
        self.v = (basic::pow2(a(o.u, self)) + basic::pow2(a(o.v, self))).sqrt();
        self.t = self.integ.t + self.toff;
        self.rpm = clamp(a(o.rpm, self), 0.0, 9700.0 * self.set.car_kr); self.gear_n = self.gear;
        self.heave = a(o.z, self); self.pitch = a(o.th, self); self.roll = a(o.ph, self); self.vacc = a(o.az, self);
        let fztot = a(o.fz[0], self) + a(o.fz[1], self) + a(o.fz[2], self) + a(o.fz[3], self);
        let airborne = fztot < 600.0;
        if !(self.pitch.is_finite() && self.roll.is_finite() && self.heave.is_finite()) || self.heave.abs() > 12.0
            || (!airborne && (self.pitch.abs() > 0.7 || self.roll.abs() > 0.7))
            || (airborne && (self.pitch.abs() > 12.0 || self.roll.abs() > 12.0)) {
            for k in 0..14 { let i = self.slots.vreset[k]; self.s_state(i, 0.0); }
            self.vref_clear();
            self.heave = 0.0; self.pitch = 0.0; self.roll = 0.0; self.vacc = 9.80665;
        }
        if self.rpm < 350.0 && (clamp(clutch, 0.0, 1.0) > 0.5 || self.gear == 0) {
            let i = self.slots.we; self.s_state(i, 209.44); self.rpm = 2000.0;
        }
        self.y = self.zref + self.heave;
        let mg4 = 617.0 * 9.80665 / 4.0;
        for i in 0..4 {
            self.tc[i] = [a(o.fx[i], self) / mg4, a(o.fy[i], self) / mg4, MU_C[i] * max(a(o.fz[i], self), 1.0) / mg4];
            self.fz[i] = a(o.fz[i], self);
        }
        for i in 0..4 {
            self.rh[i] = self.set.ride_h[i] + (WHEELS[i].0 * self.pitch + WHEELS[i].1 * self.roll + self.heave) - (terr[i] - self.zref);
        }
        {
            let ri = self.slots.r;
            let rr = self.integ.u[ri];
            if !rr.is_finite() || rr.abs() > 10.0 {
                let nv = if rr.is_finite() { clamp(rr, -0.8, 0.8) } else { 0.0 };
                self.s_state(ri, nv);
            }
        }
        if !self.v.is_finite() || self.v.abs() > 110.0 { self.respawn(); return Step::Respawn; }
        if !manual && self.gear >= 1 {
            let mut grpm = (a(o.u, self) / self.set.rw_r) * self.set.gearratio(self.gear) * self.set.final_ * 60.0 / TWO_PI;
            let mut up_rpm = self.set.shift_rpm;
            if let (Some((_, xu)), Some((_, fin)), true) = (self.set.auto55_ref, self.set.car_box.as_ref(), self.set.classic_auto) {
                grpm = (a(o.u, self) / self.set.rw_r) * self.set.gearratio(self.gear) * fin * 60.0 / TWO_PI;
                up_rpm = AUTO55_UP_FRAC[(self.gear as usize).clamp(1, AUTO55_UP_FRAC.len()) - 1] * xu;
            }
            let eb = self.engbrake55_down(a(o.u, self), throttle, brake);
            if has_box {
                if self.bx.unwrap().phase == 0 {
                    self.bx.as_mut().unwrap().req = if grpm > up_rpm && self.gear < self.set.ngears() { 1 }
                        else if eb || (grpm < 4100.0 && self.gear > 1 && throttle < 0.85) { -1 } else { 0 };
                }
            } else if grpm > up_rpm && self.gear < self.set.ngears() {
                self.gear += 1; let r = self.set.gearratio(self.gear); self.s_gr(r);
            } else if eb || (grpm < 4100.0 && self.gear > 1 && throttle < 0.85) {
                self.gear -= 1; let r = self.set.gearratio(self.gear); self.s_gr(r);
            }
        }
        Step::Done
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FfbObs {
    pub tau: Option<f64>, pub u: Option<f64>, pub v: Option<f64>, pub r: Option<f64>,
    pub alpha: Option<[f64; 2]>, pub fz: Option<[f64; 2]>, pub fy: Option<[f64; 2]>, pub s: Option<[f64; 2]>,
    pub calpha: Option<[f64; 2]>, pub muye: Option<[f64; 2]>,
    pub a: Option<f64>, pub tf: Option<f64>, pub delta: Option<f64>, pub toe_f: Option<f64>,
}

struct ObsView { x: usize, y: usize, psi: usize, u: usize, v: usize, rpm: usize, fx: [usize; 4], fy: [usize; 4], z: usize,
                 th: usize, ph: usize, az: usize, fz: [usize; 4], wr: usize }

impl Settings {
    pub const FLAT_LEN: usize = 50;
    pub fn from_flat(s: &[f64]) -> Settings {
        assert!(s.len() >= Self::FLAT_LEN);
        let b = |i: usize| s[i] != 0.0;
        let (ng, nb) = (s[34] as usize, s[35] as usize);
        Settings { reverse_on: b(0), reverse_ratio: s[1], reverse_vmax: s[2], final_: s[3], rw_r: s[4], maxsteer: s[5], tc_on: b(6),
            tc_slip: s[7], tc_vlo: s[8], tc_vhi: s[9], tc_stlo: s[10], tc_sthi: s[11], tc_steergate: b(12), vframe_inertial: b(13),
            slope_g: b(14), slope_tau: s[15], auto_neutral: b(16), antistall: b(17), shift_rpm: s[18], engbrake55: b(19),
            gears: s[36..36 + ng].to_vec(), gearbox6_on: b(20), car_in_gears6: b(21), car_kr: s[22],
            car_box: if b(23) { Some((s[42..42 + nb].to_vec(), s[24])) } else { None },
            auto55_ref: if b(25) { Some((s[26], s[27])) } else { None },
            classic_box_avail: b(28), classic_auto: b(29), ride_h: [s[30], s[31], s[32], s[33]], hypot_fma: b(48), spawn_in_gear: b(49) }
    }
}

impl Car {
    pub const FIELDS_LEN: usize = 52;
    pub fn to_fields(&self, f: &mut [f64]) {
        f[0] = self.gear as f64; f[1] = self.zref; f[2..6].copy_from_slice(&self.zr_prev);
        f[6] = self.x; f[7] = self.y; f[8] = self.z; f[9] = self.theta; f[10] = self.v; f[11] = self.t; f[12] = self.rpm;
        f[13] = self.gear_n as f64;
        for i in 0..4 { f[14 + 3 * i..17 + 3 * i].copy_from_slice(&self.tc[i]); }
        f[26] = self.pitch; f[27] = self.roll; f[28] = self.vacc; f[29] = self.heave; f[30..34].copy_from_slice(&self.rh);
        f[34] = self.grounded as i32 as f64; f[35] = self.toff; f[36] = self.vref; f[37] = self.vref_set as i32 as f64;
        f[38] = self.gsl[0]; f[39] = self.gsl[1]; f[40] = self.gsl_set as i32 as f64;
        match &self.bx {
            None => { f[41] = 0.0; for k in 42..52 { f[k] = 0.0; } }
            Some(b) => { f[41] = 1.0; f[42] = b.phase as f64; f[43] = b.t; f[44] = b.target as f64; f[45] = b.tq; f[46] = b.e;
                         f[47] = b.thr; f[48] = b.clu; f[49] = b.rec as i32 as f64; f[50] = b.req as f64; f[51] = b.asoff as i32 as f64; }
        }
    }
    pub fn from_fields(&mut self, f: &[f64]) {
        self.gear = f[0] as i64; self.zref = f[1]; self.zr_prev.copy_from_slice(&f[2..6]);
        self.x = f[6]; self.y = f[7]; self.z = f[8]; self.theta = f[9]; self.v = f[10]; self.t = f[11]; self.rpm = f[12];
        self.gear_n = f[13] as i64;
        for i in 0..4 { self.tc[i].copy_from_slice(&f[14 + 3 * i..17 + 3 * i]); }
        self.pitch = f[26]; self.roll = f[27]; self.vacc = f[28]; self.heave = f[29]; self.rh.copy_from_slice(&f[30..34]);
        self.grounded = f[34] != 0.0; self.toff = f[35]; self.vref = f[36]; self.vref_set = f[37] != 0.0;
        self.gsl = [f[38], f[39]]; self.gsl_set = f[40] != 0.0;
        self.bx = if f[41] != 0.0 { Some(ClassicBox { phase: f[42] as i64, t: f[43], target: f[44] as i64, tq: f[45], e: f[46],
            thr: f[47], clu: f[48], rec: f[49] != 0.0, req: f[50] as i64, asoff: f[51] != 0.0 }) } else { None };
    }
}
