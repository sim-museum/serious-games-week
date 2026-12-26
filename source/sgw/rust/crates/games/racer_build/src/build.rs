// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::carphys::{car_phys, CarPhys};
use crate::session::SessionState;
use crate::vehicle::{vehicle_params, Params};
use racer_phys::cases::{Case, CASES};
use racer_phys::drive::{Car, Settings};
use racer_phys::integ::Integrator;

pub const CASE_FP: &str = "52ff779cd061bee7";
pub fn case67() -> &'static Case { CASES.iter().find(|c| c.fingerprint == CASE_FP).expect("the game-default case") }

pub struct BuiltCar {
    pub name: String,
    pub case: &'static Case,
    pub p: Vec<f64>,
    pub ini: Vec<f64>,
    pub u0: Vec<f64>,
    pub settings: Vec<f64>,
    pub car: Car,
}

pub type Pose = (f64, f64, f64);

const STATE_PSI: &str = "ψ(t)";
const STATE_Y: &str = "Y(t)";
const STATE_X: &str = "X(t)";

pub(crate) fn start(case: &Case, pose: Pose) -> (Vec<f64>, Vec<f64>) {
    let mut u0 = case.u0.to_vec();
    for (n, v) in [(STATE_X, pose.0), (STATE_Y, pose.1), (STATE_PSI, pose.2)] {
        let i = case.state_names.iter().position(|s| *s == n).expect("state name");
        u0[i] = v;
    }
    let mut ini = case.ini0.to_vec();
    for (n, v) in [(STATE_X, pose.0), (STATE_Y, pose.1), (STATE_PSI, pose.2)] {
        let k = ini_slot(case, n);
        ini[k] = v;
    }
    (u0, ini)
}

fn ini_slot(case: &Case, state: &str) -> usize {
    match (case.fingerprint, state) {
        (CASE_FP, STATE_X) => 383, (CASE_FP, STATE_Y) => 210, (CASE_FP, STATE_PSI) => 579,
        _ if case.n_states == 29 && case.n_initials == 704 => match state { STATE_X => 384, STATE_Y => 211, _ => 573 },
        _ => panic!("initials slots of case {} are not mapped", case.fingerprint),
    }
}

pub fn settings_flat(st: &SessionState, gears: &[f64], final_: f64, cp: &CarPhys, classic_auto: bool) -> Vec<f64> {
    let mut s = vec![0.0; 50];
    s[0] = 1.0; s[1] = 4.0; s[2] = 2.0; s[3] = final_; s[4] = 0.334; s[5] = 0.30;
    s[6] = 0.0; s[7] = 0.072; s[8] = 25.0; s[9] = 38.0; s[10] = 0.10; s[11] = 0.25; s[12] = 0.0;
    s[13] = 1.0; s[14] = 1.0; s[15] = 0.05; s[16] = 1.0; s[17] = 1.0; s[18] = st.shift_rpm; s[19] = 1.0; s[20] = 1.0;
    s[21] = if cp.gears6() { 1.0 } else { 0.0 };
    s[22] = cp.kr;
    s[29] = if classic_auto { 1.0 } else { 0.0 };
    s[30..34].copy_from_slice(&st.ride_h);
    s[34] = gears.len() as f64;
    for (i, g) in gears.iter().enumerate() { s[36 + i] = *g; }
    s[48] = 1.0;
    s
}

pub(crate) fn warm_up(case: &'static Case, u0: &[f64], p: &[f64], ini: &[f64], settings: &[f64], ride_h: [f64; 4], pose: Pose, y0: f64) -> Car {
    let integ = Integrator::new(case, u0, p, ini, 0.0, 10_000_000.0, 1.0 / 300.0, 0.0, 10_000_000.0);
    let mut c = Car::new(case, integ, Settings::from_flat(settings));
    c.x = pose.0; c.y = y0; c.z = pose.1; c.theta = pose.2; c.zref = y0;
    c.gear = 1; c.gear_n = 1; c.vacc = 9.80665; c.rh = ride_h; c.grounded = false;
    let gr = c.set.gearratio(1);
    set_gear_param(&mut c, case, gr);
    let mut flat = |_x: f64, _z: f64| 0.0;
    for _ in 0..3 { c.step(0.3, 0.0, 0.0, 1.0 / 60.0, 0.0, false, false, false, 1.0, &mut flat); }
    for _ in 0..3 { c.step(0.3, 0.0, 0.0, 1.0 / 60.0, 0.5, false, false, true, 1.0, &mut flat); }
    c.integ.reinit();
    c.gear = 0;
    set_gear_param(&mut c, case, 0.0);
    c.box_drop();
    c.zref = y0; c.zr_prev = [0.0; 4]; c.vref_clear();
    c
}
fn set_gear_param(c: &mut Car, case: &Case, v: f64) {
    let i = case.param_names.iter().position(|n| *n == "gear").expect("gear");
    c.integ.p[i] = v;
}

pub fn set_param(c: &mut Car, case: &Case, name: &str, v: f64) {
    let i = case.param_names.iter().position(|n| *n == name).unwrap_or_else(|| panic!("no parameter {name}"));
    c.integ.p[i] = v;
}

pub(crate) fn finish(name: &str, case: &'static Case, u0: Vec<f64>, ini: Vec<f64>, settings: Vec<f64>, car: Car) -> BuiltCar {
    BuiltCar { name: name.to_string(), case, p: car.integ.p.clone(), ini, u0, settings, car }
}

pub fn build_player(st: &SessionState, name: &str, pose: Pose, y0: f64, air: f64) -> Result<BuiltCar, String> {
    let case = case67();
    let cp = car_phys(name);
    let mut p = vehicle_params(case, st, cp)?;
    p[case.param_names.iter().position(|n| *n == "antistall").unwrap()] = 1.0;
    let (u0, ini) = start(case, pose);
    let at_build = settings_flat(st, &st.gears, st.final_drive, cp, false);
    let mut car = warm_up(case, &u0, &p, &ini, &at_build, st.ride_h, pose, y0);
    set_param(&mut car, case, "ρair", air);
    let fin = settings_flat(st, &st.gears, st.final_drive, cp, true);
    car.set = Settings::from_flat(&fin);
    Ok(finish(name, case, u0, ini, fin, car))
}

fn approx(x: f64, y: f64) -> bool { x == y || (x - y).abs() <= 1e-12 * x.abs().max(y.abs()) }

pub fn ai_params(case: &'static Case, st: &SessionState, name: &str) -> Result<Vec<f64>, String> {
    if name == "Lotus" || !crate::carphys::is_known(name) { return vehicle_params(case, st, car_phys("Lotus")); }
    ai_params_cp(case, st, car_phys(name))
}

pub fn ai_params_cp(case: &'static Case, st: &SessionState, cp: &CarPhys) -> Result<Vec<f64>, String> {
    let lot = vehicle_params(case, st, car_phys("Lotus"))?;
    let mut mine = vehicle_params(case, st, cp)?;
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

pub fn ai_final(track_classic_name: &str, car: &str) -> f64 {
    const FINAL0: f64 = 4.11;
    let text = include_str!("../data/ai_gearing.toml");
    let mut sec = String::new();
    for l in text.lines() {
        let t = l.trim_start();
        if let Some(rest) = t.strip_prefix('[') { if let Some(e) = rest.find(']') { sec = rest[..e].trim().to_lowercase(); continue } }
        if sec != track_classic_name { continue }
        let Some(eq) = t.find('=') else { continue };
        let (k, v) = (t[..eq].trim(), t[eq + 1..].trim());
        if k == car {
            let num: String = v.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if let Ok(x) = num.parse::<f64>() { return x; }
        }
    }
    FINAL0
}

pub fn classic_name(track: &str) -> &'static str {
    match track { "nurburgring" => "nurburg", "zandvoort" => "zandvort", "watglen" => "watglen", "monza" => "monza", "spa" => "spa67", _ => "zandvort" }
}

pub fn build_ai(st: &SessionState, names: &[&str], pose0: Pose, track: &str, engk: f64, stale_kr: Option<f64>) -> Result<Vec<BuiltCar>, String> {
    let case = case67();
    let mut out = Vec::new();
    let (u0, ini) = start(case, pose0);
    const GEARS0: [f64; 5] = [2.23, 1.72, 1.32, 1.09, 0.916];
    for name in names {
        let cp = car_phys(name);
        let registered = cp.name != "Lotus";
        let p = ai_params(case, st, name)?;
        let cp_run = if registered { cp } else { car_phys("Lotus") };
        let stale = if registered { None } else { stale_kr };
        let kr_fix = |mut v: Vec<f64>| { if let Some(k) = stale { v[22] = k; } v };
        let at_build = kr_fix(settings_flat(st, &st.gears, st.final_drive, cp_run, false));
        let mut car = warm_up(case, &u0, &p, &ini, &at_build, st.ride_h, pose0, 0.0);
        let f = ai_final(classic_name(track), name);
        set_param(&mut car, case, "final", f * if registered { cp.kr } else { 1.0 });
        let e0 = car.integ.p[case.param_names.iter().position(|n| *n == "ekP").unwrap()];
        if engk != 1.0 { set_param(&mut car, case, "ekP", e0 * engk); }
        let fin = kr_fix(settings_flat(st, &GEARS0, f, cp_run, false));
        car.set = Settings::from_flat(&fin);
        out.push(finish(name, case, u0.clone(), ini.clone(), fin, car));
    }
    Ok(out)
}
