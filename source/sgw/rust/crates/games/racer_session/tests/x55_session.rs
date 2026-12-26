// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::Session;
use racer_sim::world::Input;
use std::path::PathBuf;

#[test]
fn the_1955_car_warms_its_cross_ply_tyres_and_heats_its_drums() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    if !tracks.is_dir() { eprintln!("skip: no {tracks:?}"); return; }
    let mut s = Session::from_data(&tracks, &tracks, "watglen", Some(&packd.join("watglen.glue")), "55s6", 2, racer_session::SessionOpts { radial55: false, ..Default::default() }).unwrap();
    assert!(s.x55.is_some() && s.ai_x55.len() == 2 && s.ai_x55.iter().all(|x| x.is_some()), "the 1955 car and its field carry the cross-ply thermal model");
    let go = |thr: f64, brk: f64| Input { throttle: thr, brake: brk, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true };
    for _ in 0..900 { s.step(&go(1.0, 0.0)); }
    let x = s.x55.as_ref().unwrap();
    assert!(x.stepped);
    let hot = x.tyres.iter().map(|t| t.tc.iter().chain(t.ts.iter()).cloned().fold(0.0, f64::max)).fold(0.0, f64::max);
    assert!(hot > 295.0, "the tyres warmed: {hot} K");
    for i in 0..4 { assert!(x.mu[i] >= 0.3 && x.mu[i] <= 1.0, "grip {}", x.mu[i]); assert!(x.kp[i] > 0.5 && x.kp[i] < 1.5, "kp {}", x.kp[i]); }
    let p = s.player.case.params;
    for (i, ix) in [p.FL_kp, p.FR_kp, p.RL_kp, p.RR_kp].into_iter().enumerate() { assert_eq!(s.player.car.integ.p[ix.unwrap()].to_bits(), x.kp[i].to_bits()); }
    for (i, ix) in [p.FL_mu_yv, p.FR_mu_yv, p.RL_mu_yv, p.RR_mu_yv].into_iter().enumerate() { assert_eq!(s.player.car.integ.p[ix.unwrap()].to_bits(), x.muyv[i].to_bits()); }
    assert!(x.muyv.iter().all(|m| *m < 1.0 && *m >= 0.3), "the lateral speed factor of the mod's tyre law: {:?}", x.muyv);
    for a in &s.ai_x55 { assert!(a.as_ref().unwrap().stepped, "an AI car's tyres ran"); }
    let t0 = s.x55.as_ref().unwrap().brake_t;
    for _ in 0..240 { s.step(&go(0.0, 1.0)); }
    assert!(s.x55.as_ref().unwrap().brake_t > t0, "braking heats the drums: {} -> {}", t0, s.x55.as_ref().unwrap().brake_t);
    eprintln!("tyres up to {hot:.1} K, grip {:?}, drums {t0:.1} -> {:.1} C", s.x55.as_ref().unwrap().mu, s.x55.as_ref().unwrap().brake_t);
}
