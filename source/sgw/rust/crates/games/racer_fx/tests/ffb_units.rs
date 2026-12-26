// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_fx::ffb::*;
use racer_sim::world::*;
use std::collections::BTreeMap;

fn car(v: f64) -> Car {
    Car { gear: 3, zref: 0.0, zr_prev: [0.0; 4], x: 0.0, y: 0.0, z: 0.0, theta: 0.0, v, t: 0.0, rpm: 5000.0, gear_n: 3, lapdist: 0.0, laps: 0, lateral: 0.0,
          along: 0.0, ontrack: true, pitch: 0.0, roll: 0.0, vacc: 0.0, heave: 0.0, rh: [0.0; 4], grounded: true, toff: 0.0, vref: 0.0, vref_set: false,
          gsl: [0.0; 2], gsl_set: false, gslt: 0.0 }
}
fn world(t: f64, v: f64, steer: f64, thr: f64) -> World {
    World { session: Session { t, phase: "race".into(), go: true, done: false, restarting: false }, you: car(v), you_u: vec![],
            input: Input { throttle: thr, brake: 0.0, steer, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true },
            lap: LapClock { last: 0.0, best: 0.0, t0: 0.0, finpos: 0 }, wrecked: false, airborne: false, inc_points: BTreeMap::new(), bf_due: BTreeMap::new(),
            bf_deadline: BTreeMap::new(), bf_next: BTreeMap::new(), ai: vec![], ai_phys: vec![], ai_u: vec![], poses: vec![], extra: vec![], view: Default::default() }
}
fn extra(tau: f64) -> FfbExtra { FfbExtra { dt: 1.0 / 60.0, tau, q: None, jolt: 0.0, pedals: (0.0, 0.0), adrive: false, steer_gain: 0.0 } }

#[test]
fn no_force_before_the_drivers_first_input_then_it_arms_and_ramps() {
    let mut fx = Fx::new(Config::default());
    let e = fx.step(&world(0.0, 30.0, 0.0, 0.0), &extra(-20.0));
    assert_eq!((e.exit, e.force, e.level), (2, 0.0, 0));
    assert!(fx.held > 0.0, "the force held back is remembered");
    let e1 = fx.step(&world(1.0, 30.0, 0.1, 0.0), &extra(-20.0));
    assert_eq!(e1.exit, 3);
    assert!(fx.armed && fx.arm_t == 1.0);
    assert_eq!(e1.force, 0.0, "the ramp starts at zero");
    let mut last = 0.0;
    for k in 1..=100 { last = fx.step(&world(1.0 + k as f64 / 60.0, 30.0, 0.1, 0.0), &extra(-20.0)).force.abs(); }
    assert!(last > 0.0);
}

#[test]
fn a_wreck_keeps_only_the_centring_spring_and_damper() {
    let mut cfg = Config::default(); cfg.arm = false;
    let mut fx = Fx::new(cfg.clone());
    let mut w = world(5.0, 30.0, 0.0, 0.0);
    for _ in 0..200 { fx.step(&w, &extra(-25.0)); }
    let live = fx.step(&w, &extra(-25.0)).force;
    assert!(live.abs() > 0.1);
    let mut fx2 = Fx::new(cfg);
    w.wrecked = true;
    for _ in 0..200 { fx2.step(&w, &extra(-25.0)); }
    assert!(fx2.step(&w, &extra(-25.0)).force.abs() < 1e-9, "no column torque, wheel centred: no force");
}

#[test]
fn the_ai_driving_the_car_fades_the_force_to_zero() {
    let mut cfg = Config::default(); cfg.arm = false;
    let mut fx = Fx::new(cfg);
    let w = world(5.0, 30.0, 0.2, 0.0);
    let mut ex = extra(-25.0);
    for _ in 0..100 { fx.step(&w, &ex); }
    ex.adrive = true;
    let first = fx.step(&w, &ex).force.abs();
    for _ in 0..80 { fx.step(&w, &ex); }
    assert!(first > 0.0 && fx.aid_g < 0.01, "the gain fades over about a second, got {}", fx.aid_g);
    assert!(fx.step(&w, &ex).force.abs() < 1e-3);
}

#[test]
fn jolt_takes_priority_and_decays() {
    let mut cfg = Config::default(); cfg.arm = false;
    let mut fx = Fx::new(cfg);
    let w = world(5.0, 30.0, 0.0, 0.0);
    let mut ex = extra(0.0); ex.jolt = 0.6;
    let e = fx.step(&w, &ex);
    assert!((e.force - 0.6).abs() < 1e-9);
    let j = jolt_decay(0.6, 1.0 / 60.0);
    assert!(j < 0.6 && j > 0.4, "{j}");
    assert_eq!(ffb_level(1.5), 32767);
    assert_eq!(ffb_level(-1.0), -32767);
}

fn trail(s: f64) -> f64 { 0.05 / (1.0 + s) }

#[test]
fn the_classic_law_holds_its_level_between_36_hz_ticks_and_gates_writes_like_classicio() {
    let mut cfg = Config::default(); cfg.arm = false; cfg.classicio = true;
    let mut fx = Fx::new(cfg); fx.set_trail(trail);
    let w = world(5.0, 30.0, 0.0, 0.0);
    let q = [0.05, 0.05, 3000.0, 3000.0, 2500.0, 2500.0, 0.5, 0.5];
    let mut ex = extra(0.0); ex.q = Some(q);
    let (mut writes, mut frames) = (0, 0);
    for _ in 0..120 { let e = fx.step(&w, &ex); frames += 1; if e.write { writes += 1; assert!(e.play); } }
    assert!((writes as f64 / frames as f64 - 0.6).abs() < 0.02, "{writes}/{frames}");
}
