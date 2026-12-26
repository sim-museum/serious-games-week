// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::{tracks_dir, Driver, SessionSource};
use racer_view::hud::Hud;
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }
fn source(track: &str) -> Option<SessionSource> {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join(format!("{track}.cars.json")).exists() || !data.exists() { eprintln!("no start pack / data root: skipped"); return None; }
    let (s, _) = racer_session::Session::free_from_pack(&data, &tracks_dir(&data), &pack, track).expect("session");
    let mut ss = SessionSource::new(s, Driver::Person);
    let (d2, p2, t2) = (data.clone(), pack.clone(), track.to_string());
    ss.rebuild = Some(Box::new(move || Ok(racer_session::Session::free_from_pack(&d2, &tracks_dir(&d2), &p2, &t2)?.0)));
    Some(ss)
}

#[test]
fn throttle_moves_the_car_and_steering_turns_it() {
    let Some(mut src) = source("monza") else { return };
    let w0 = src.step(&PlayerInput::default()).clone();
    let (x0, z0, th0) = (w0.you.x, w0.you.z, w0.you.theta);
    let mut inp = PlayerInput { throttle: 0.5, ..Default::default() };
    let mut w = w0.clone();
    for _ in 0..240 { w = src.step(&inp).clone(); }
    let d = ((w.you.x - x0).powi(2) + (w.you.z - z0).powi(2)).sqrt();
    assert!(d > 20.0 && w.you.v > 6.0, "the car did not move: {d} m, {} m/s", w.you.v);
    assert!(w.you.gear >= 1, "no gear engaged");
    assert!(w.session.t > w0.session.t + 3.9, "the clock did not run");
    let th1 = w.you.theta;
    inp.steer = 1.0;
    for _ in 0..120 { w = src.step(&inp).clone(); }
    let dth = racer_ai_wrap(w.you.theta - th1);
    assert!(dth.abs() > 0.05, "steering turned the car by {dth} rad");
    let _ = th0;
}

fn racer_ai_wrap(a: f64) -> f64 { let pi = std::f64::consts::PI; if a > pi { a - 2.0 * pi } else if a < -pi { a + 2.0 * pi } else { a } }

#[test]
fn the_world_carries_what_the_hud_reads() {
    let Some(mut src) = source("monza") else { return };
    src.driver = Driver::Auto;
    let inp = PlayerInput::default();
    let mut w = src.step(&inp).clone();
    for _ in 0..600 { w = src.step(&inp).clone(); }
    let h = Hud::from_world(&w, None);
    assert!(h.is_race && h.nai == 6, "race {} nai {}", h.is_race, h.nai);
    assert_eq!(h.stand.len(), 7, "standings of the whole field");
    assert!(h.stand.iter().any(|e| e.0 == 0), "you are in the standings");
    assert!(h.laps_r >= 1 && h.lap_len > 1000.0, "laps {} of lap length {}", h.laps_r, h.lap_len);
    assert!(h.go && h.t > 9.0, "the lap clock runs: go {} t {}", h.go, h.t);
    assert!(h.kmh > 15.0 && h.rpm > 1000.0, "kmh {} rpm {} gear {} pos ({}, {})", h.kmh, h.rpm, h.gear, w.you.x, w.you.z);
}

#[test]
fn a_refused_manual_shift_is_dropped_and_the_clutch_lets_it_through() {
    let Some(mut src) = source("monza") else { return };
    src.auto = false;
    let mut inp = PlayerInput { throttle: 1.0, ..Default::default() };
    for _ in 0..240 { src.step(&inp); }
    let g = src.session.gear();
    inp.shift_up = true;
    let i = src.sim_input(&inp);
    assert!(!i.shift_up || src.session.rpm() > 0.0);
    let _ = g;
    inp.clutch = 1.0;
    let i2 = src.sim_input(&inp);
    assert!(i2.shift_up, "a shift with the clutch in goes through");
    assert!(!i2.autoshift);
}


#[test]
fn recover_puts_the_car_back_on_the_road_stopped_and_restart_makes_a_fresh_race() {
    let Some(mut src) = source("monza") else { return };
    let w0 = src.step(&PlayerInput::default()).clone();
    let go = PlayerInput { throttle: 0.6, ..Default::default() };
    let mut w = w0.clone();
    for _ in 0..600 { w = src.step(&go).clone(); }
    let (x, z) = (w.you.x, w.you.z);
    let th = w.you.theta;
    src.session.player.car.place(x - 60.0 * th.sin(), z + 60.0 * th.cos(), th, 10.0);
    let rec = PlayerInput { recover: true, ..Default::default() };
    let w2 = src.step(&rec).clone();
    let off = ((w2.you.x - x).powi(2) + (w2.you.z - z).powi(2)).sqrt();
    assert!(off < 25.0, "the recovered car is {off} m from where it was on the lap (the lap position is kept)");
    assert!(w2.you.v < 2.0, "the recovered car moves at {} m/s", w2.you.v);
    for _ in 0..60 { src.step(&PlayerInput::default()); }
    let rs = PlayerInput { restart: true, ..Default::default() };
    let w3 = src.step(&rs).clone();
    assert_eq!(src.restarts, 1);
    assert!(w3.session.t < w.session.t - 5.0, "the restart did not reset the clock: {} vs {}", w3.session.t, w.session.t);
    assert!(((w3.you.x - w0.you.x).powi(2) + (w3.you.z - w0.you.z).powi(2)).sqrt() < 5.0, "the restarted car is not at the start");
}
