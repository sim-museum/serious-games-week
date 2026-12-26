// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::carphys::CarPhys;
use crate::chassis::*;
use crate::session::{SessionState, FUEL_TANK_X_FRONT, WHEELBASE};
use racer_phys::cases::Case;

pub struct Params<'a> { pub case: &'a Case, pub p: Vec<f64> }

impl<'a> Params<'a> {
    pub fn new(case: &'a Case) -> Self { Params { case, p: case.p0.to_vec() } }
    pub fn idx(&self, name: &str) -> Option<usize> { self.case.param_names.iter().position(|n| *n == name) }
    pub fn set(&mut self, name: &str, v: f64) -> Result<(), String> {
        let i = self.idx(name).ok_or_else(|| format!("case {}: no parameter {name}", self.case.fingerprint))?;
        self.p[i] = v;
        Ok(())
    }
    pub fn get(&self, name: &str) -> f64 { self.p[self.idx(name).unwrap_or_else(|| panic!("no parameter {name}"))] }
}

pub fn cg_arms(st: &SessionState, cp: &CarPhys) -> (f64, f64) {
    let wb = cp.wheelbase();
    ((1.0 - st.front_frac) * wb, st.front_frac * wb)
}

fn msprung(st: &SessionState, cp: &CarPhys, i: usize) -> f64 { st.corner_w[i] / 9.80665 * (cp.car_mass(st.mass) / st.mass) - 20.0 }

pub const XPLY_DIFF: [f64; 4] = [41.0, 75.0, 60.0, 4.0];

const CORNERS: [&str; 4] = ["FL", "FR", "RL", "RR"];

pub fn vehicle_params<'a>(case: &'a Case, st: &SessionState, cp: &CarPhys) -> Result<Vec<f64>, String> {
    let mut q = Params::new(case);
    let m = cp.car_mass(st.mass);
    let (a, b) = cg_arms(st, cp);
    let ch = &st.chassis;
    q.set("ekR", cp.kr)?; q.set("ekP", cp.kp)?;
    q.set("m", m)?;
    q.set("a", a)?; q.set("b", b)?;
    q.set("L", a + b)?;
    let (mf, mr) = (m * st.front_frac, m * (1.0 - st.front_frac));
    q.set("mf", mf)?; q.set("mr", mr)?;
    let ms = [msprung(st, cp, 0), msprung(st, cp, 1), msprung(st, cp, 2), msprung(st, cp, 3)];
    q.set("M_s", ((ms[0] + ms[1]) + ms[2]) + ms[3])?;
    q.set("final", st.final_drive * cp.kr)?;
    if !cp.is_lotus() {
        q.set("tf", 1.5 + cp.dtf)?; q.set("tr", 1.5 + cp.dtr)?;
        let is = cp.iscale(st.mass);
        if is != (1.0, 1.0, 1.0) {
            q.set("Izz", 1040.0 * is.0)?; q.set("Ixx", 120.0 * is.1)?; q.set("Iyy", 850.0 * is.2)?;
        }
    }
    q.set("toe_f", ch.toe[0])?; q.set("toe_r", ch.toe[1])?;
    q.set("karb_f", ch.karb[0])?; q.set("karb_r", ch.karb[1])?;
    q.set("arbF₊k", 0.5 * (0.0 + 0.0) + ch.karb[0])?; q.set("arbR₊k", 0.5 * (0.0 + 0.0) + ch.karb[1])?;
    for (i, n) in ["camFL", "camFR", "camRL", "camRR"].iter().enumerate() { q.set(n, ch.camber[i])?; }
    q.set("brk₊bias_p", ch.bias_p)?;
    match ch.diff {
        Some(d) => {
            q.set("lsd_cotd", racer_phys::jmath::trig::cotd(d[1]))?; q.set("lsd_cotc", racer_phys::jmath::trig::cotd(d[2]))?;
            q.set("lsd_pre", d[0])?; q.set("lsd_plates", d[3])?;
        }
        None => return Err("spool diff: the case with the LSD is the only one built".into()),
    }
    let (fs, rs) = (2500.0 * ch.cscale[0] * 1.3, 3000.0 * ch.cscale[1] * 1.3);
    let tank_x = a - FUEL_TANK_X_FRONT;
    q.set("tank₊x", tank_x)?;
    for (i, c) in CORNERS.iter().enumerate() {
        let rear = i >= 2;
        q.set(&format!("s{c}₊ks"), st.ks[i])?;
        q.set(&format!("s{c}₊P"), ms[i] * 9.80665)?;
        q.set(&format!("s{c}₊cs"), if rear { rs } else { fs })?;
        q.set(&format!("tv{c}₊Fz_static"), (ms[i] + 20.0) * 9.80665)?;
        q.set(&format!("ts{c}₊c_bump"), ch.travel[i].0)?;
        q.set(&format!("ts{c}₊c_reb"), ch.travel[i].1)?;
    }
    let _ = WHEELBASE;
    Ok(q.p)
}

pub fn xply_vehicle_params<'a>(case: &'a Case, st: &SessionState, x: &crate::xply::Fig, kr: f64, kp: f64, final_: f64) -> Result<Vec<f64>, String> {
    use crate::xply;
    let mut q = Params::new(case);
    let k = xply::kw(x, st.mass);
    let ch = &st.chassis;
    q.set("ekR", kr)?; q.set("ekP", kp)?;
    q.set("m", k.m)?;
    q.set("Izz", k.izz)?; q.set("Ixx", k.ixx)?; q.set("Iyy", k.iyy)?;
    q.set("a", k.a)?; q.set("b", k.b)?;
    q.set("tf", x.tf)?; q.set("tr", x.tr)?; q.set("h", x.h)?;
    let (mf, mr) = (k.m * k.front_frac, k.m * (1.0 - k.front_frac));
    q.set("mf", mf)?; q.set("mr", mr)?;
    q.set("L", k.a + k.b)?;
    let ms = [xply::msprung(st, x, k.m, 0), xply::msprung(st, x, k.m, 1), xply::msprung(st, x, k.m, 2), xply::msprung(st, x, k.m, 3)];
    q.set("M_s", ((ms[0] + ms[1]) + ms[2]) + ms[3])?;
    q.set("final", final_)?;
    q.set("bias", k.bias)?; q.set("Tbrake_max", k.tbrake_max)?;
    q.set("CdA", k.cda)?;
    q.set("ClAf", k.lift.0)?; q.set("ClAr", k.lift.1)?;
    q.set("rc_f", k.rc.0)?; q.set("rc_r", k.rc.1)?;
    q.set("hrc_f", k.hrc.0)?; q.set("hrc_r", k.hrc.1)?;
    if let (Some(fr), true) = (&x.fric, xply::has(case, "ed_a")) {
        let (a, b, c) = xply::fric_coef(fr);
        q.set("ed_a", a)?; q.set("ed_b", b)?; q.set("ed_c", c)?; q.set("ed_idle", fr.idle)?; q.set("ed_visc", fr.visc.abs())?;
    }
    q.set("toe_f", ch.toe[0])?; q.set("toe_r", ch.toe[1])?;
    let kb = [xply::bar_lbin(&ch.arb[0], 0), xply::bar_lbin(&ch.arb[1], 1)];
    if !(kb[0].is_finite() && kb[1].is_finite()) { return Err(format!("cross-ply bars {} / {}: unreadable", ch.arb[0], ch.arb[1])); }
    let (kf, kr_) = (xply::bar_rate(kb[0]), xply::bar_rate(kb[1]));
    q.set("karb_f", kf)?; q.set("karb_r", kr_)?;
    q.set("arbF₊k", 0.5 * (0.0 + 0.0) + kf)?; q.set("arbR₊k", 0.5 * (0.0 + 0.0) + kr_)?;
    for (i, n) in ["camFL", "camFR", "camRL", "camRR"].iter().enumerate() { q.set(n, ch.camber[i])?; }
    q.set("brk₊bias_p", ch.bias_p)?;
    match ch.diff {
        Some(d) => {
            if d != XPLY_DIFF { return Err(format!("cross-ply diff {d:?}: only the default setup's ramps are built")); }
        }
        None => return Err("spool diff: the case with the LSD is the only one built".into()),
    }
    q.set("tank₊x", k.a - FUEL_TANK_X_FRONT)?;
    let clicks = ch.clicks.ok_or("cross-ply dampers: the setup has no damper clicks")?;
    for (i, c) in CORNERS.iter().enumerate() {
        let (cs, clo, vk) = xply::damper(clicks.0[i], clicks.1[i]);
        q.set(&format!("s{c}₊ks"), st.ks[i])?;
        q.set(&format!("s{c}₊P"), ms[i] * 9.80665)?;
        q.set(&format!("s{c}₊cs"), cs)?; q.set(&format!("s{c}₊clo"), clo)?; q.set(&format!("s{c}₊vk"), vk)?;
        q.set(&format!("tv{c}₊Fz_static"), (ms[i] + 20.0) * 9.80665)?;
        q.set(&format!("ts{c}₊c_bump"), ch.travel[i].0)?;
        q.set(&format!("ts{c}₊c_reb"), ch.travel[i].1)?;
        for (n, v) in xply::tyre_params(&x.tyres[i]) { q.set(&format!("{c}₊{n}"), v)?; }
        q.set(&format!("{c}₊γh"), xply::gamma_h(x.tyres[i].front))?;
    }
    Ok(q.p)
}
