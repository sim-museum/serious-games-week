// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::build::{finish, start, warm_up, BuiltCar, Pose};
use crate::carphys::CarPhys;
use crate::session::SessionState;
use crate::vehicle::{xply_vehicle_params, Params};
use crate::xply::{self, Fig};
use racer_phys::cases::{Case, CASES};
use racer_phys::drive::Settings;

pub const PLAYER_FP: &str = "3a89c873c486fffa";
pub const FIELD_FP: &str = "5a69874f4f906b5d";

fn by_fp(fp: &str) -> &'static Case { CASES.iter().find(|c| c.fingerprint == fp).unwrap_or_else(|| panic!("case {fp}")) }
pub fn case_player() -> &'static Case { by_fp(PLAYER_FP) }
pub fn case_field() -> &'static Case { by_fp(FIELD_FP) }

pub fn box_of(x: &Fig) -> (Vec<f64>, f64) { (x.gears.clone(), x.final_ * 0.334 / x.tyres[2].radius) }

fn cp_of(x: &Fig) -> CarPhys { CarPhys { name: "55", dm: 0.0, dl: 0.0, dtf: 0.0, dtr: 0.0, kr: xply::kr(x), kp: 1.0 } }

pub fn settings55(st: &SessionState, gears: &[f64], final_: f64, x: &Fig, bx: Option<(&[f64], f64)>, classic_auto: bool) -> Vec<f64> {
    let mut s = crate::build::settings_flat(st, gears, final_, &cp_of(x), classic_auto);
    if let Some((g, f)) = bx { s[23] = 1.0; s[24] = f; s[35] = g.len() as f64; for (i, v) in g.iter().enumerate() { s[42 + i] = *v; } }
    s[25] = 1.0; s[26] = x.auto_down; s[27] = x.auto_up;
    s[28] = 1.0;
    s
}

pub fn build_player55(st: &SessionState, name: &str, pose: Pose, y0: f64, air: f64) -> Result<BuiltCar, String> {
    let x = xply::classic55_fig(name).ok_or_else(|| format!("{name} is not a 1955 car"))?;
    let case = case_player();
    let (kr, bx) = (xply::kr(x), box_of(x));
    let kp = xply::car_kp55(x, kr);
    let mut p = xply_vehicle_params(case, st, x, kr, kp, bx.1)?;
    p[case.param_names.iter().position(|n| *n == "antistall").unwrap()] = 1.0;
    let (u0, ini) = start(case, pose);
    let at_build = settings55(st, &st.gears, st.final_drive, x, Some((&bx.0, bx.1)), false);
    let mut car = warm_up(case, &u0, &p, &ini, &at_build, st.ride_h, pose, y0);
    crate::build::set_param(&mut car, case, "ρair", air);
    let fin = settings55(st, &st.gears, st.final_drive, x, Some((&bx.0, bx.1)), true);
    car.set = Settings::from_flat(&fin);
    Ok(finish(name, case, u0, ini, fin, car))
}

fn approx(x: f64, y: f64) -> bool { x == y || (x - y).abs() <= 1e-12 * x.abs().max(y.abs()) }

pub fn ai_params55(case: &'static Case, st: &SessionState, name: &str) -> Result<Vec<f64>, String> {
    let lot_fig = xply::lotus();
    let lot = xply_vehicle_params(case, st, lot_fig, 1.0, 1.0, st.final_drive * 1.0)?;
    let Some(x) = xply::classic55_fig(name) else { return Ok(lot) };
    let kr = xply::kr(x);
    let mut mine = xply_vehicle_params(case, st, x, kr, xply::car_kp55(x, kr), box_of(x).1)?;
    let q = Params { case, p: Vec::new() };
    let ix = |n: &str| q.idx(n).unwrap_or_else(|| panic!("no parameter {n}"));
    let (rf, rr) = (mine[ix("mf")] / lot[ix("mf")], mine[ix("mr")] / lot[ix("mr")]);
    for (k, n) in case.param_names.iter().enumerate() {
        let front = ["sFL₊ks", "sFL₊cs", "sFR₊ks", "sFR₊cs", "arbF₊k", "karb_f"].contains(n);
        let rear = ["sRL₊ks", "sRL₊cs", "sRR₊ks", "sRR₊cs", "arbR₊k", "karb_r"].contains(n);
        let r = if front { rf } else if rear { rr } else { 0.0 };
        if r > 0.0 { mine[k] = lot[k] * r; }
    }
    let mut out = lot.clone();
    for k in 0..out.len() { if !approx(mine[k], lot[k]) { out[k] = mine[k]; } }
    Ok(out)
}

pub fn build_ai55(st: &SessionState, names: &[&str], pose0: Pose, engk: &[f64]) -> Result<Vec<BuiltCar>, String> {
    let case = case_field();
    let (u0, ini) = start(case, pose0);
    let player_box_note = ();
    let _ = player_box_note;
    let mut out = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let x = xply::classic55_fig(name).ok_or_else(|| format!("{name} is not a 1955 car"))?;
        let p = ai_params55(case, st, name)?;
        let at_build = settings55(st, &st.gears, st.final_drive, x, None, false);
        let mut car = warm_up(case, &u0, &p, &ini, &at_build, st.ride_h, pose0, 0.0);
        let bx = box_of(x);
        let kr = xply::kr(x);
        crate::build::set_param(&mut car, case, "final", bx.1);
        let mut gl = bx.0.clone();
        let last = *gl.last().unwrap();
        while gl.len() < st.gears.len() { gl.push(last); }
        let e0 = car.integ.p[case.param_names.iter().position(|n| *n == "ekP").unwrap()];
        let ek = engk.get(i).copied().unwrap_or(1.0);
        if ek != 1.0 { crate::build::set_param(&mut car, case, "ekP", e0 * ek); }
        let fin = settings55(st, &gl, bx.1 / kr, x, Some((&bx.0, bx.1)), false);
        car.set = Settings::from_flat(&fin);
        out.push(finish(name, case, u0.clone(), ini.clone(), fin, car));
    }
    Ok(out)
}

pub fn rad55_phys(name: &str) -> Option<CarPhys> {
    let x = xply::classic55_fig(name)?;
    let key = crate::field::ALL55.iter().find(|e| e.0 == name)?.0;
    Some(CarPhys { name: key, dm: x.mass - 501.0, dl: x.l - 2.413, dtf: x.tf - 1.524, dtr: x.tr - 1.549, kr: x.rev_limit / 9400.0, kp: x.peak_kw / (400.0 * 0.7457) })
}

pub fn build_player_rad55(st: &SessionState, name: &str, pose: Pose, y0: f64, air: f64) -> Result<BuiltCar, String> {
    let x = xply::classic55_fig(name).ok_or_else(|| format!("{name} is not a 1955 car"))?;
    let cp = rad55_phys(name).ok_or_else(|| format!("{name} is not a 1955 car"))?;
    let case = crate::build::case67();
    let bx = box_of(x);
    let mut p = crate::vehicle::vehicle_params(case, st, &cp)?;
    let ix = |n: &str| case.param_names.iter().position(|q| *q == n).unwrap_or_else(|| panic!("no parameter {n}"));
    p[ix("final")] = bx.1;
    p[ix("antistall")] = 1.0;
    let (u0, ini) = start(case, pose);
    let at_build = settings55(st, &st.gears, st.final_drive, x, Some((&bx.0, bx.1)), false);
    let mut car = warm_up(case, &u0, &p, &ini, &at_build, st.ride_h, pose, y0);
    crate::build::set_param(&mut car, case, "ρair", air);
    let fin = settings55(st, &st.gears, st.final_drive, x, Some((&bx.0, bx.1)), true);
    car.set = Settings::from_flat(&fin);
    Ok(finish(name, case, u0, ini, fin, car))
}

pub fn build_ai_rad55(st: &SessionState, names: &[&str], pose0: Pose, engk: &[f64]) -> Result<Vec<BuiltCar>, String> {
    let case = crate::build::case67();
    let (u0, ini) = start(case, pose0);
    let mut out = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let x = xply::classic55_fig(name).ok_or_else(|| format!("{name} is not a 1955 car"))?;
        let cp = rad55_phys(name).ok_or_else(|| format!("{name} is not a 1955 car"))?;
        let p = crate::build::ai_params_cp(case, st, &cp)?;
        let at_build = settings55(st, &st.gears, st.final_drive, x, None, false);
        let mut car = warm_up(case, &u0, &p, &ini, &at_build, st.ride_h, pose0, 0.0);
        let bx = box_of(x);
        let kr = xply::kr(x);
        crate::build::set_param(&mut car, case, "final", bx.1);
        let mut gl = bx.0.clone();
        let last = *gl.last().unwrap();
        while gl.len() < st.gears.len() { gl.push(last); }
        let e0 = car.integ.p[case.param_names.iter().position(|n| *n == "ekP").unwrap()];
        let ek = engk.get(i).copied().unwrap_or(1.0);
        if ek != 1.0 { crate::build::set_param(&mut car, case, "ekP", e0 * ek); }
        let fin = settings55(st, &gl, bx.1 / kr, x, Some((&bx.0, bx.1)), false);
        car.set = Settings::from_flat(&fin);
        out.push(finish(name, case, u0.clone(), ini.clone(), fin, car));
    }
    Ok(out)
}
