// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::chassis::*;
use racer_data::garage::{self, GarageParams, Knobs};
use racer_data::setup_text::{read_setup_text, setup_params_of, Params};
use racer_telem::reflog::session_find;
use racer_telem::session::read_session_text;
use std::path::{Path, PathBuf};

pub const WHEELBASE: f64 = 2.41;
pub const FUEL_TANK_X_FRONT: f64 = 0.82;
pub const FUEL_KG_PER_L: f64 = 0.75;
pub const FUEL_MAX_L: f64 = 179.5;
pub const FUEL_PLAN_LPK: f64 = 0.40;

pub fn default_data_root() -> PathBuf {
    std::env::var("RACER_BUILD_DATA").map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data"))
}

pub fn official_ring(dir: &Path) -> Option<PathBuf> {
    let mut best: Option<(String, PathBuf)> = None;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p); continue }
            let Some(fname) = p.file_name().and_then(|f| f.to_str()).map(|s| s.to_string()) else { continue };
            let lf = fname.to_lowercase();
            if !(lf.starts_with("lotus49_nurburgring") && lf.ends_with(".session.txt")) { continue }
            let st = p.clone();
            let p = p.with_file_name(format!("{}.ld", &fname[..fname.len() - ".session.txt".len()]));
            if !p.with_extension("setup.txt").is_file() { continue }
            let fname = p.file_name().and_then(|f| f.to_str()).unwrap_or("").to_string();
            let Ok(secs) = read_session_text(&st) else { continue };
            let m = session_find(&secs, &["driver_setup_name"], None);
            let md = session_find(&secs, &["driver_setup_is_modified"], None);
            let cv = session_find(&secs, &["driver_car_version"], None);
            let ok = m.as_deref().is_some_and(|m| m.contains("rung_official") && !m.contains("skidpad")) && md.as_deref() == Some("0");
            if !ok { continue }
            let v = cv.map(|s| s.trim().to_string()).unwrap_or_default();
            let better = match &best {
                None => true,
                Some((bv, bp)) => v > *bv || (v == *bv && fname.as_str() > bp.file_name().and_then(|f| f.to_str()).unwrap_or("")),
            };
            if better { best = Some((v, p)); }
        }
    }
    best.map(|b| b.1)
}

pub fn reference_dir(data_root: &Path) -> PathBuf {
    let at = |r: &Path| r.join("reference").join("reference logs");
    let d = at(data_root);
    if d.is_dir() { return d; }
    match data_root.parent().map(|p| at(p)) { Some(u) if u.is_dir() => u, _ => d }
}

fn knob_close(a: &Knobs, b: &Knobs) -> bool {
    let c4 = |x: &[f64; 4], y: &[f64; 4]| x.iter().zip(y).all(|(p, q)| (p - q).abs() <= 1e-6);
    c4(&a.perch, &b.perch) && c4(&a.spring, &b.spring) && c4(&a.packer, &b.packer) && c4(&a.camber, &b.camber) && c4(&a.pressure, &b.pressure)
        && a.bump == b.bump && a.rebound == b.rebound && (a.toe_front - b.toe_front).abs() <= 1e-6 && (a.toe_rear - b.toe_rear).abs() <= 1e-6
        && (a.farb_dia - b.farb_dia).abs() <= 1e-6 && a.farb_arm == b.farb_arm && (a.rarb_dia - b.rarb_dia).abs() <= 1e-6 && a.rarb_arm == b.rarb_arm
        && (a.fuel - b.fuel).abs() <= 1e-6 && (a.brake_bias - b.brake_bias).abs() <= 1e-6 && (a.steering_ratio - b.steering_ratio).abs() <= 1e-6
        && (a.final_drive - b.final_drive).abs() <= 1e-6 && a.gears.len() == b.gears.len() && a.gears.iter().zip(&b.gears).all(|(p, q)| (p - q).abs() <= 1e-6)
        && a.diff_plates == b.diff_plates && (a.diff_preload - b.diff_preload).abs() <= 1e-6 && (a.diff_drive - b.diff_drive).abs() <= 1e-6
        && (a.diff_coast - b.diff_coast).abs() <= 1e-6
}

pub fn session_params(setup_txt: &Path, key: &str) -> Result<Params, String> {
    let pp = setup_params_of(&read_setup_text(setup_txt)?)?;
    let p = GarageParams::shipped();
    let ks = garage::calibrate_session(&pp, &p)?;
    let k0 = garage::julia_setup(&ks, key)?;
    if knob_close(&k0, &ks) { return Ok(pp); }
    garage::apply_garage(&pp, &k0, Some(&ks), &p)
}

#[derive(Clone, Debug)]
pub struct SessionState {
    pub gears: Vec<f64>,
    pub final_drive: f64,
    pub shift_rpm: f64,
    pub corner_w: [f64; 4],
    pub mass: f64,
    pub front_frac: f64,
    pub ride_h: [f64; 4],
    pub ks: [f64; 4],
    pub chassis: Chassis,
    pub fuel_l: f64,
    pub steering_ratio: f64,
}

fn sum4(w: [f64; 4]) -> f64 { ((w[0] + w[1]) + w[2]) + w[3] }

impl SessionState {
    pub fn from_setup(pp: &Params) -> Result<SessionState, String> {
        let g = gears(pp)?;
        if g.len() != 5 || !g.iter().all(|x| *x > 0.0) { return Err(format!("set_transmission!: bad gears {g:?}")); }
        let fin = num(pp, "final_drive")?;
        if !(fin > 0.0) { return Err("set_transmission!: bad final drive".into()); }
        let sr = num(pp, "shift_rpm")?;
        let shift_rpm = if sr.is_finite() { if 4000.0 < sr && sr < 12000.0 { sr } else { return Err("set_shift_rpm!: implausible".into()) } } else { 8900.0 };
        let cw = corner(pp, "corner_weight_N")?;
        if !cw.iter().all(|x| *x > 0.0) { return Err("set_corner_weights!: bad weights".into()); }
        let fl = num(pp, "fuel_L")?;
        let rh = corner(pp, "ride_height_mm")?;
        let ride_h = if rh.iter().all(|x| x.is_finite() && *x > 0.0) { [rh[0] / 1000.0, rh[1] / 1000.0, rh[2] / 1000.0, rh[3] / 1000.0] }
            else { [0.075; 4] };
        let sp = corner(pp, "spring_rate_Npmm")?;
        let ks = if sp.iter().all(|x| x.is_finite() && *x > 0.0) { [wheel_rate(sp[0], false), wheel_rate(sp[1], false), wheel_rate(sp[2], true), wheel_rate(sp[3], true)] }
            else { [19_677.0, 19_677.0, 21_470.0, 21_470.0] };
        let mut st = SessionState { gears: g, final_drive: fin, shift_rpm, corner_w: [0.0; 4], mass: 0.0, front_frac: 0.0, ride_h, ks,
            chassis: chassis_from_setup(pp)?, fuel_l: if fl.is_finite() { fl } else { 43.2 }, steering_ratio: num(pp, "steering_ratio")? };
        st.set_corner_weights(cw);
        Ok(st)
    }
    pub fn set_corner_weights(&mut self, w: [f64; 4]) {
        self.corner_w = w;
        self.mass = sum4(w) / 9.81;
        self.front_frac = (w[0] + w[1]) / sum4(w);
    }
    pub fn with_start_fuel(&mut self, litres: f64) {
        let share = 1.0 - FUEL_TANK_X_FRONT / WHEELBASE;
        let d_w = (litres - self.fuel_l) * FUEL_KG_PER_L * 9.81;
        let w = self.corner_w;
        let nw = [w[0] + d_w * share / 2.0, w[1] + d_w * share / 2.0, w[2] + d_w * (1.0 - share) / 2.0, w[3] + d_w * (1.0 - share) / 2.0];
        self.set_corner_weights(nw);
        self.fuel_l = litres;
    }
}

pub fn fuel_start_litres(laps: f64, laplen_m: f64) -> f64 {
    ((laps + 2.0) * FUEL_PLAN_LPK * laplen_m / 1000.0).clamp(1.0, FUEL_MAX_L)
}

pub fn air_density(track: &str) -> f64 {
    let alt = match track { "monza" => 182.7, "skidpad" => 302.0, "watglen" => 469.2, "nurburgring" => 620.7, "spa" => 410.0, "zandvoort" => 5.0, _ => return 1.10 };
    let p = |h: f64| racer_phys::jmath::expo::pow(1.0 - 2.25577e-5 * h, 5.25588);
    1.1509 * p(alt) / p(182.7)
}

#[cfg(test)]
mod reference_dir_tests {
    use super::*;
    #[test]
    fn the_store_beside_the_gamedata_folder_is_found() {
        let t = std::env::temp_dir().join(format!("racer_refdir_{}", std::process::id()));
        std::fs::create_dir_all(t.join("gamedata")).unwrap();
        std::fs::create_dir_all(t.join("reference/reference logs")).unwrap();
        assert_eq!(reference_dir(&t.join("gamedata")), t.join("reference/reference logs"));
        assert_eq!(reference_dir(&t), t.join("reference/reference logs"));
        std::fs::create_dir_all(t.join("gamedata/reference/reference logs")).unwrap();
        assert_eq!(reference_dir(&t.join("gamedata")), t.join("gamedata/reference/reference logs"), "a store in the root wins");
        std::fs::remove_dir_all(&t).ok();
    }
}
