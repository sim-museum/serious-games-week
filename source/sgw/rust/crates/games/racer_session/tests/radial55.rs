// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use std::path::PathBuf;

fn roots() -> (PathBuf, PathBuf) {
    (PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into())),
     PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into())))
}

fn run(car: &str, radial: bool, secs: f64) -> (i64, f64, f64) {
    let (tracks, packd) = roots();
    let mut s = Session::from_data(&tracks, &tracks, "spa67", Some(&packd.join("spa67.glue")), car, 0, SessionOpts { radial55: radial, ..Default::default() }).unwrap();
    let (mut top, mut vmax, mut gmax) = (0, 0.0f64, 0.0f64);
    let t0 = s.player.car.t;
    let (mut tw, mut thw) = (t0, s.player.car.theta);
    while s.player.car.t - t0 < secs {
        let mut i = s.autodrive_standin();
        i.autoshift = true;
        s.step(&i);
        let pc = &s.player.car;
        top = top.max(pc.gear); vmax = vmax.max(pc.v * 3.6);
        if ((pc.t - t0) * 2.0).fract() < 1.0 / 30.0 && std::env::var_os("R55_LOG").is_some() { eprintln!("  {car} rad {radial} t {:5.1} g{} {:6.1} km/h rpm {:5.0} th {:.2}", pc.t - t0, pc.gear, pc.v * 3.6, pc.rpm, pc.theta); }
        if pc.t - tw >= 0.5 {
            let dth = (pc.theta - thw + std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI;
            if pc.v > 20.0 { gmax = gmax.max(pc.v * dth.abs() / (pc.t - tw) / 9.80665); }
            tw = pc.t; thw = pc.theta;
        }
    }
    (top, vmax, gmax)
}

fn corner_g(car: &str, radial: bool) -> f64 {
    let (tracks, packd) = roots();
    let mut s = Session::from_data(&tracks, &tracks, "spa67", Some(&packd.join("spa67.glue")), car, 0, SessionOpts { radial55: radial, ..Default::default() }).unwrap();
    let mut guard = 0;
    while s.player.car.v < 33.3 && guard < 4000 { let mut i = s.autodrive_standin(); i.throttle = 1.0; i.brake = 0.0; s.step(&i); guard += 1; }
    let (mut gmax, t1) = (0.0f64, s.player.car.t);
    while s.player.car.t - t1 < 5.0 {
        let mut i = s.autodrive_standin(); i.throttle = 0.0; i.brake = 0.0; i.steer = 0.7 * (s.player.car.t - t1) / 5.0; i.autoshift = true; s.step(&i);
        let (u, v, r, ..) = s.player.telemetry();
        if u > 5.0 && (v / u).abs() < 0.12 { gmax = gmax.max(u * r.abs() / 9.80665); }
    }
    eprintln!("  {car} radial {radial}: tyre grip factors {:?}, mass {:.0}", s.tt.mu, s.player.car.integ.p[s.player.case.param_names.iter().position(|n| *n == "m").unwrap()]);
    gmax
}

#[test]
fn a_1955_car_on_radials_builds_drives_and_out_grips_the_cross_ply() {
    for car in ["55s0", "55s5"] {
        let x = run(car, false, 70.0);
        let r = run(car, true, 70.0);
        eprintln!("{car} spa67 70 s flat out: cross-ply top gear {} top {:.1} km/h best lateral {:.2} g | radial top gear {} top {:.1} km/h best lateral {:.2} g", x.0, x.1, x.2, r.0, r.1, r.2);
        assert!(r.0 >= 3 && r.1 > 150.0, "{car} radial: gear {} top {:.0} km/h", r.0, r.1);
        assert!(x.0 >= 3 && x.1 > 150.0, "{car} cross-ply: gear {} top {:.0} km/h", x.0, x.1);
        let (gx, gr) = (corner_g(car, false), corner_g(car, true));
        eprintln!("{car} steer ramp at 120 km/h, peak lateral: cross-ply {gx:.2} g, radial {gr:.2} g");
        assert!(gr > 0.8 && gx > 0.8 && gr < 2.0, "{car}: radial {gr:.2} g, cross-ply {gx:.2} g");
    }
}

#[test]
fn the_radial_chassis_row_is_the_cars_figures_over_the_lotus() {
    for (k, _, _) in racer_build::field::ALL55 {
        let cp = racer_build::build55::rad55_phys(k).unwrap();
        let x = racer_build::xply::classic55_fig(k).unwrap();
        assert_eq!(cp.name, k);
        assert!((cp.dm - (x.mass - 501.0)).abs() < 1e-12 && (cp.kr - x.rev_limit / 9400.0).abs() < 1e-12 && cp.kp > 0.3 && cp.kp < 1.2, "{k}: {cp:?}");
    }
    assert!(racer_build::build55::rad55_phys("Lotus").is_none());
}
