// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

fn go(thr: f64, brk: f64) -> Input { Input { throttle: thr, brake: brk, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true } }

fn dirs() -> Option<(PathBuf, PathBuf)> {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    (tracks.is_dir() && packd.join("monza.glue").exists()).then_some((tracks, packd))
}

fn input(k: usize) -> Input { match k % 360 { 0..=119 => go(1.0, 0.0), 120..=299 => go(0.0, 1.0), _ => go(0.0, 0.0) } }

#[test]
fn the_car_moves_the_same_with_the_model_on_or_off_and_the_temperatures_rise() {
    let Some((tracks, packd)) = dirs() else { eprintln!("skip: no game data or glue"); return };
    let race = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 0, SessionOpts { no_stall_start: true, ..Default::default() }).unwrap();
    let r = race.eng.expect("the model is on by default");
    assert!(!r.spec.set55 && r.water() == r.spec.warm_c && r.oil() == r.spec.warm_o, "a race starts after its warm-up lap: {:?}", r.st);
    drop(race);
    let opts = SessionOpts { practice: true, no_stall_start: true, ..Default::default() };
    let mut on = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 0, opts.clone()).unwrap();
    let mut off = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 0, opts).unwrap();
    off.eng = None;
    let e0 = on.eng.expect("the model is on by default");
    let n = 1800;
    let mut vmax = 0.0f64;
    for k in 0..n {
        let i = input(k);
        on.step(&i); off.step(&i);
        let (a, b) = (&on.player.car, &off.player.car);
        let same = a.integ.u.iter().zip(&b.integ.u).all(|(x, y)| x.to_bits() == y.to_bits())
            && [a.x, a.z, a.v, a.rpm, a.t, a.theta].iter().zip([b.x, b.z, b.v, b.rpm, b.t, b.theta]).all(|(x, y)| x.to_bits() == y.to_bits());
        assert!(same, "frame {k}: the car's state differs with the engine model on");
        vmax = vmax.max(a.v);
        assert!(on.world.you == off.world.you && on.world.you_u == off.world.you_u, "frame {k}: the world's car differs");
    }
    let e = on.eng.unwrap();
    let (wc, oc) = on.world.view.engine_c.expect("the view carries the temperatures");
    assert_eq!((wc, oc), (e.water(), e.oil()));
    assert!(off.world.view.engine_c.is_none());
    eprintln!("enginetemp: {n} frames on Monza: water {:.1} -> {wc:.1} C, oil {:.1} -> {oc:.1} C, fuel {:.3} kg, top speed {vmax:.1} m/s", e0.water(), e0.oil(), e.st.fuel);
    assert!(vmax > 10.0 && on.world.view.wheels_off == [false; 4] && !on.wreck.active, "the car drove and is whole");
    assert!(wc > e0.water() + 3.0 && oc > e0.oil() + 3.0 && wc < 100.0 && oc < 115.0, "the load warms the engine from cold: water {wc}, oil {oc}");
}

#[test]
fn a_practice_starts_cold_at_the_air_and_a_1955_car_has_its_own_engine() {
    let Some((tracks, packd)) = dirs() else { eprintln!("skip: no game data or glue"); return };
    let s = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "55s6", 0, SessionOpts { practice: true, no_stall_start: true, radial55: false, ..Default::default() }).unwrap();
    let e = s.eng.expect("model");
    assert!(e.spec.set55 && (e.spec.kp - 0.8).abs() < 1e-3 && (e.spec.kr - 0.9894).abs() < 1e-3, "{:?}", e.spec);
    assert!(e.water() == e.ta && e.oil() == e.ta && e.ta > 15.0 && e.ta < 35.0, "a practice starts cold at the air: {:?}", e.st);
    assert!(!e.spec.has_thermostat() && racer_phys::enginetemp::thermostat_open(&e.spec, 20.0) == 1.0, "the 1955 radiator takes the whole flow");
    let l = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 0, SessionOpts { practice: true, no_stall_start: true, ..Default::default() }).unwrap();
    assert!(l.eng.expect("model").spec.has_thermostat());
}

#[test]
fn a_qualifying_starts_warm() {
    let Some((tracks, packd)) = dirs() else { eprintln!("skip: no game data or glue"); return };
    let s = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 3, SessionOpts { qual: true, ..Default::default() }).unwrap();
    let e = s.eng.expect("model");
    assert!(e.water() == e.spec.warm_c && e.oil() == e.spec.warm_o, "the qualifying starts warm: {:?}", e.st);
}
