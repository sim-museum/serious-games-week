// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::{start_lights_for, tracks_dir, Driver, InstantReplay, SessionSource};
use racer_session::SessionOpts;
use racer_view::input::{Key, Keys, PlayerInput};
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn ex(w: &racer_sim::world::World, k: &str) -> Option<f64> { w.extra.iter().find(|e| e.0 == k).map(|e| e.1) }

#[test]
fn who_gets_the_lights() {
    assert_eq!(start_lights_for(true, true, 6, false), Some(true), "a person's race with a field: a key starts them");
    assert_eq!(start_lights_for(true, true, 0, true), Some(false), "a network race: the host's start starts them");
    assert_eq!(start_lights_for(true, false, 6, false), None, "practice, qualifying, the skidpad: none");
    assert_eq!(start_lights_for(false, true, 6, false), None, "the AI drive or a recorded drive: none");
    assert_eq!(start_lights_for(true, true, 0, false), None, "alone on the track: none (Julia: no field, no hold)");
}

#[test]
fn the_race_waits_for_a_key_counts_down_and_goes_green() {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()));
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home.join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.join("tracks/watglen").exists() { eprintln!("no game data: skipped"); return; }
    let make = { let data = data.clone(); move || racer_session::Session::from_data(&data, &tracks_dir(&data), FLAT, None, "Lotus", 6, SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }) };
    let mut plain = SessionSource::new(make().expect("session"), Driver::Person);
    let go = PlayerInput { throttle: 1.0, ..Default::default() };
    let first = { plain.step(&PlayerInput::default()); let w = plain.step(&go); (w.you.x, w.you.z, w.poses.iter().map(|p| (p.x, p.z)).collect::<Vec<_>>(), w.you.t) };

    let mut s = make().expect("session");
    s.set_start_lights(true);
    let mut ss = SessionSource::new(s, Driver::Person);
    ss.start_lights = Some(true);
    let mut src = InstantReplay::new(ss);
    let none = Keys::default();
    let (x0, z0, t0, ai0) = { let w = src.step(&PlayerInput::default()); (w.you.x, w.you.z, w.you.t, w.poses.iter().map(|p| (p.x, p.z)).collect::<Vec<_>>()) };
    let still = PlayerInput { brake: 1.0, ..Default::default() };
    for _ in 0..600 {
        src.keys(&none);
        let w = src.step(&still);
        assert!((w.you.x - x0).hypot(w.you.z - z0) < 0.01 && w.you.t == t0, "standing at the start");
        assert_eq!(w.poses.iter().map(|p| (p.x, p.z)).collect::<Vec<_>>(), ai0, "the field held on the grid");
        assert!(ex(w, "rc.start_prompt").is_some_and(|t| t > 0.0) && ex(w, "rc.cd_left") == Some(-1.0), "the prompt, no lights yet");
    }
    src.keys(&none.clone().with(&[Key::W]));
    let mut counts = Vec::new();
    let mut green_tick = None;
    for k in 0..600 {
        src.keys(&none.clone().with(&[Key::W]));
        let w = src.step(if green_tick.is_some() { &go } else { &still });
        let cd = ex(w, "rc.cd_left").unwrap();
        if cd > 0.0 { let n = cd.ceil() as i64; if counts.last() != Some(&n) { counts.push(n); } assert_eq!(w.you.t, t0, "the clock stands while red"); assert!(ex(w, "rc.start_prompt").is_none()); }
        else if green_tick.is_none() { green_tick = Some(k); assert_eq!(cd, 0.0, "green");
            let got = (w.poses.iter().map(|p| (p.x, p.z)).collect::<Vec<_>>(), w.you.t);
            assert_eq!(got, (first.2.clone(), first.3), "the race after the green starts as the race green at once did"); }
        if let Some(g) = green_tick { if k == g + 60 { assert_eq!(cd, 0.0, "the green still shows after 1 s"); } if k == g + 120 { assert_eq!(cd, -1.0, "the lights gone after 2 s"); } }
    }
    assert_eq!(counts, vec![5, 4, 3, 2, 1], "one more red lamp each second");
    let g = green_tick.expect("the race went green");
    assert!((299..=301).contains(&g), "green 5 s after the key ({g} ticks)");
    let w = src.step(&go);
    assert!(w.you.t > 0.5 && (w.you.x, w.you.z) != (x0, z0), "you have moved");
    assert!(w.poses.iter().map(|p| (p.x, p.z)).collect::<Vec<_>>() != ai0, "the field has moved");
    let mut ss2 = SessionSource::new(make().expect("session"), Driver::Person);
    ss2.start_lights = Some(true); ss2.session.set_start_lights(true);
    ss2.session.start_arm();
    for _ in 0..400 { ss2.step(&go); }
    assert!(!ss2.session.start_holding());
    ss2.rebuild = Some(Box::new(make.clone()));
    ss2.step(&PlayerInput { restart: true, ..Default::default() });
    assert!(ss2.session.start_holding(), "a restart waits at the lights again");

    let mut n = make().expect("session");
    n.set_start_lights(false);
    let mut ns = SessionSource::new(n, Driver::Person);
    let mut t_green = None;
    for k in 0..400 { ns.step(&go); if !ns.session.start_holding() && t_green.is_none() { t_green = Some(k); } }
    assert!(t_green.is_some_and(|k| (299..=301).contains(&k)), "{t_green:?}");
}

fn data_root() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()));
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home.join("sgw/SAT/jrpkg/data/gamedata"));
    data.join("tracks/watglen").exists().then_some(data)
}
fn held_race(data: &std::path::Path, track: &str, car: &str, auto: bool, need_arm: bool) -> SessionSource {
    let mut s = racer_session::Session::from_data(data, &tracks_dir(data), track, None, car, 6, SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session");
    s.set_start_lights(need_arm);
    let mut ss = SessionSource::new(s, Driver::Person);
    ss.start_lights = Some(need_arm); ss.auto = auto;
    ss
}
const FLAT: &str = "monza";
fn poses(w: &racer_sim::world::World) -> Vec<(f64, f64)> { w.poses.iter().map(|p| (p.x, p.z)).collect() }
fn from(w: &racer_sim::world::World, p: (f64, f64)) -> f64 { (w.you.x - p.0).hypot(w.you.z - p.1) }
fn raw(ss: &mut SessionSource, i: &PlayerInput) { let si = i.to_sim(ss.auto); ss.session.step(&si); }
fn drive(ss: &mut SessionSource, n: usize, i: &PlayerInput, ai0: &[(f64, f64)], t0: f64) -> (f64, f64) {
    let p = (ss.session.world.you.x, ss.session.world.you.z);
    for _ in 0..n {
        raw(ss, i);
        let w = &ss.session.world;
        assert!(ss.session.start_holding(), "still behind the lights");
        assert_eq!(poses(w), ai0, "the field held on its slots");
        assert_eq!(w.you.t, t0, "the race clock stands");
    }
    let w = &ss.session.world;
    (from(w, p), w.you.v)
}
fn to_green(ss: &mut SessionSource, before: &PlayerInput, after: &PlayerInput, ticks: usize) -> usize {
    let mut green = None;
    for k in 0..ticks {
        ss.step(if green.is_some() { after } else { before });
        if green.is_none() && !ss.session.start_holding() { green = Some(k); }
    }
    green.expect("green")
}

#[test]
fn the_controls_are_live_on_the_grid_with_the_automatic_box() {
    let Some(data) = data_root() else { eprintln!("no game data: skipped"); return };
    for car in ["Lotus", "55s6"] { auto_grid(&data, car); }
}
fn auto_grid(data: &std::path::Path, car: &str) {
    eprintln!("grid (auto): {car}");
    let mut ss = held_race(data, FLAT, car, true, true);
    let w = ss.step(&PlayerInput::default());
    let (x0, z0, t0, ai0, idle) = (w.you.x, w.you.z, w.you.t, poses(w), w.you.rpm);
    let (lap_t0, prog0) = (ss.session.race.lap_t0, ss.session.race.prog);
    let brake = PlayerInput { brake: 1.0, ..Default::default() };
    let (d, v) = drive(&mut ss, 120, &PlayerInput::default(), &ai0, t0);
    eprintln!("grid (auto): 2 s no pedal: drifted {d:.4} m, {v:.4} m/s, gear {}, {idle:.0} rpm", ss.session.world.you.gear);
    assert!(d < 0.05 && v < 0.05, "no pedal: no creep, at most a slight drift ({d} m, {v} m/s)");
    drive(&mut ss, 30, &brake, &ai0, t0);
    let (d, v) = drive(&mut ss, 60, &brake, &ai0, t0);
    eprintln!("grid (auto): on the brake: {d:.4} m, {v:.5} m/s");
    assert!(d < 0.005 && v < 0.002, "the brake holds the car ({d} m, {v} m/s)");
    let (d, _) = drive(&mut ss, 60, &PlayerInput { brake: 1.0, steer: 0.5, ..Default::default() }, &ai0, t0);
    let delta = ss.session.player.car.ffb_obs().delta.unwrap_or(0.0);
    eprintln!("grid (auto): steering on the brake: front wheel angle {delta:.3} rad, moved {d:.4} m");
    assert!(delta > 0.05 && d < 0.005, "the steering turns the front wheels on the grid: {delta}");
    let (d_brk, _) = drive(&mut ss, 60, &PlayerInput { throttle: 1.0, brake: 1.0, ..Default::default() }, &ai0, t0);
    eprintln!("grid (auto): flat out on the brake: {:.0} rpm (idle {idle:.0}), pushed {d_brk:.3} m, gear {}", ss.session.world.you.rpm, ss.session.world.you.gear);
    drive(&mut ss, 60, &brake, &ai0, t0);
    let (d_go, v_go) = drive(&mut ss, 20, &PlayerInput { throttle: 0.3, ..Default::default() }, &ai0, t0);
    let (d_stop, _) = drive(&mut ss, 90, &brake, &ai0, t0);
    let (d, v) = drive(&mut ss, 60, &brake, &ai0, t0);
    let ahead = from(&ss.session.world, (x0, z0));
    eprintln!("grid (auto): throttle 0.3 for 1/3 s: {d_go:.2} m, {v_go:.2} m/s; braked in {d_stop:.2} m; {ahead:.2} m from the slot, gear {}", ss.session.world.you.gear);
    assert!(d_go > 0.05 && v_go > 0.3, "the throttle drives the car on the grid ({d_go} m, {v_go} m/s)");
    assert!(d < 0.005 && v < 0.002, "and the brake stops and holds it ({d} m, {v} m/s)");
    assert!(ss.session.start_holding() && ss.session.start_lights.as_ref().is_some_and(|l| !l.armed), "neither the throttle nor the brake starts the lights");
    ss.step(&PlayerInput { shift_down: true, brake: 1.0, ..Default::default() });
    assert!(ss.session.start_lights.as_ref().is_some_and(|l| l.armed), "a shift starts the lights");
    assert!(ss.session.world.you.gear >= 0, "the prompt's shift does not select reverse (gear {})", ss.session.world.you.gear);
    let g = to_green(&mut ss, &brake, &PlayerInput { throttle: 1.0, ..Default::default() }, 400);
    assert!((298..=301).contains(&g), "green 5 s after the key: {g}");
    let w = &ss.session.world;
    eprintln!("grid (auto): {:.1} s after the green: {:.1} m/s, gear {}, {:.1} m from the slot; laps {}, lap clock from {:.4} (was {:.4}), progress {:.2} m (was {:.2})",
              (400 - g) as f64 / 60.0, w.you.v, w.you.gear, from(w, (x0, z0)), ss.session.race.laps, ss.session.race.lap_t0, lap_t0, ss.session.race.prog, prog0);
    assert!(w.you.v > 5.0 && w.you.t > t0 + 1.0, "the launch at the green: {} m/s", w.you.v);
    assert_eq!(ss.session.race.laps, 0, "the creep before the green is no lap");
    assert_eq!(ss.session.race.lap_t0, lap_t0, "the lap clock runs from the start (the race clock stood behind the lights)");
}

#[test]
fn the_manual_box_on_the_grid_drives_in_gear_and_the_brake_holds_it() {
    let Some(data) = data_root() else { eprintln!("no game data: skipped"); return };
    let mut ss = held_race(&data, FLAT, "Lotus", false, true);
    let w = ss.step(&PlayerInput::default());
    let (x0, z0, t0, ai0) = (w.you.x, w.you.z, w.you.t, poses(w));
    assert_eq!(w.you.gear, 0, "the manual box stands in neutral");
    let brake = PlayerInput { brake: 1.0, ..Default::default() };
    let (d, v) = drive(&mut ss, 60, &PlayerInput { throttle: 1.0, ..Default::default() }, &ai0, t0);
    eprintln!("grid (manual): neutral, clutch out, flat out: {d:.4} m, {v:.4} m/s, {:.0} rpm", ss.session.world.you.rpm);
    assert!(d < 0.05 && v < 0.05 && ss.session.world.you.rpm > 6000.0, "neutral: the engine revs, the car is not driven ({d} m)");
    let clutch = PlayerInput { clutch: 1.0, ..Default::default() };
    raw(&mut ss, &PlayerInput { shift_up: true, ..clutch.clone() });
    assert_eq!(ss.session.world.you.gear, 1, "1st");
    let (d, v) = drive(&mut ss, 60, &PlayerInput { throttle: 1.0, ..clutch.clone() }, &ai0, t0);
    let peak = ss.session.world.you.rpm;
    eprintln!("grid (manual): 1st, clutch down, flat out: {d:.4} m, {v:.4} m/s, {peak:.0} rpm");
    assert!(d < 0.05 && v < 0.05 && peak > 6000.0, "1st, the clutch down: the engine revs, the car is not driven ({d} m, {peak:.0} rpm)");
    drive(&mut ss, 60, &clutch, &ai0, t0);
    drive(&mut ss, 30, &brake, &ai0, t0);
    let (d_idle, v_idle) = drive(&mut ss, 60, &PlayerInput::default(), &ai0, t0);
    eprintln!("grid (manual): 1st, clutch out at idle, 1 s: {d_idle:.4} m, {v_idle:.4} m/s, {:.0} rpm", ss.session.world.you.rpm);
    assert!(ss.session.world.you.rpm > 1000.0, "no stall at idle in gear");
    let thr = PlayerInput { throttle: 0.15, ..Default::default() };
    let (d_creep, v_creep) = drive(&mut ss, 60, &thr, &ai0, t0);
    eprintln!("grid (manual): 1st, clutch out, throttle 0.15, 1 s: {d_creep:.3} m, {v_creep:.3} m/s, {:.0} rpm", ss.session.world.you.rpm);
    assert!(d_creep > 0.1 && v_creep > 0.1, "in gear with the clutch out the throttle drives the car ({d_creep} m, {v_creep} m/s)");
    let thr_brk = PlayerInput { throttle: 0.15, brake: 1.0, ..Default::default() };
    drive(&mut ss, 60, &thr_brk, &ai0, t0);
    let (d, v) = drive(&mut ss, 60, &thr_brk, &ai0, t0);
    eprintln!("grid (manual): on the brake, in gear, clutch out, throttle 0.15: {d:.4} m, {v:.5} m/s, {:.0} rpm", ss.session.world.you.rpm);
    assert!(d < 0.05 && v < 0.05 && v < v_creep / 20.0, "the brake holds the car in gear against the throttle to a creep ({d} m, {v} m/s)");
    let (d, v) = drive(&mut ss, 60, &brake, &ai0, t0);
    assert!(d < 0.005 && v < 0.002, "and off the throttle ({d} m, {v} m/s)");
    raw(&mut ss, &PlayerInput { shift_down: true, clutch: 1.0, brake: 1.0, ..Default::default() });
    drive(&mut ss, 10, &PlayerInput { clutch: 1.0, brake: 1.0, ..Default::default() }, &ai0, t0);
    assert_eq!(ss.session.world.you.gear, 0, "neutral");
    assert!(ss.session.start_lights.as_ref().is_some_and(|l| !l.armed), "the lights wait for a key");
    let mut g_all = Vec::new();
    let mut green = None;
    for k in 0..400 {
        let i = match k {
            0 | 20 => PlayerInput { shift_down: true, clutch: 1.0, brake: 1.0, ..Default::default() },
            30 | 40 => PlayerInput { shift_up: true, clutch: 1.0, brake: 1.0, ..Default::default() },
            0..=49 => PlayerInput { clutch: 1.0, brake: 1.0, ..Default::default() },
            _ => match green { None => PlayerInput { throttle: 0.7, clutch: 1.0, ..Default::default() }, Some(_) => PlayerInput { throttle: 1.0, ..Default::default() } },
        };
        if k == 0 { assert!(ss.session.start_lights.as_ref().is_some_and(|l| !l.armed)); }
        ss.step(&i);
        if k == 0 { assert!(ss.session.start_lights.as_ref().is_some_and(|l| l.armed), "a shift starts the lights"); }
        if k == 10 || k == 25 || k == 50 { g_all.push(ss.session.world.you.gear); }
        if green.is_none() && !ss.session.start_holding() { green = Some(k); eprintln!("grid (manual): green: {:.0} rpm in gear {}", ss.session.world.you.rpm, ss.session.world.you.gear); }
        if ss.session.start_holding() { let w = &ss.session.world; assert_eq!(poses(w), ai0); assert_eq!(w.you.t, t0); }
    }
    assert_eq!(g_all, vec![0, -1, 1], "the lights' shift down stays in neutral, the next is reverse, then up to 1st");
    let g = green.expect("green");
    let w = &ss.session.world;
    eprintln!("grid (manual): {:.1} s after the green {:.1} m/s in gear {}, {:.1} m from the slot; laps {}", (400 - g) as f64 / 60.0, w.you.v, w.you.gear, from(w, (x0, z0)), ss.session.race.laps);
    assert!(w.you.v > 3.0, "the launch at the green: {} m/s", w.you.v);
}

#[test]
fn on_a_sloping_grid_the_car_rolls_off_the_brake_and_the_brake_holds_it() {
    let Some(data) = data_root() else { eprintln!("no game data: skipped"); return };
    let mut ss = held_race(&data, "watglen", "Lotus", false, true);
    let w = ss.step(&PlayerInput::default());
    let (t0, ai0) = (w.you.t, poses(w));
    let brake = PlayerInput { brake: 1.0, ..Default::default() };
    drive(&mut ss, 30, &brake, &ai0, t0);
    let (d, v) = drive(&mut ss, 60, &brake, &ai0, t0);
    eprintln!("sloping grid: on the brake: {d:.4} m, {v:.4} m/s");
    assert!(d < 0.02 && v < 0.02, "the brake holds the car on the slope to a creep ({d} m, {v} m/s)");
    let (d, v) = drive(&mut ss, 120, &PlayerInput::default(), &ai0, t0);
    eprintln!("sloping grid: neutral, off the brake, 2 s: rolled {d:.3} m, {v:.3} m/s");
    assert!(d > 0.2 && v > 0.2, "off the brake the car rolls down the slope ({d} m, {v} m/s)");
    drive(&mut ss, 90, &brake, &ai0, t0);
    let (d, v) = drive(&mut ss, 60, &brake, &ai0, t0);
    assert!(d < 0.02 && v < 0.02, "and the brake stops and holds it ({d} m, {v} m/s)");
}

#[test]
fn reference_manual_launch_without_the_lights() {
    let Some(data) = data_root() else { eprintln!("no game data: skipped"); return };
    let s = racer_session::Session::from_data(&data, &tracks_dir(&data), "watglen", None, "Lotus", 6, SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session");
    let mut ss = SessionSource::new(s, Driver::Person); ss.auto = false;
    let clutch = PlayerInput { clutch: 1.0, ..Default::default() };
    for _ in 0..10 { ss.step(&clutch); }
    ss.step(&PlayerInput { shift_up: true, ..clutch.clone() });
    for _ in 0..60 { ss.step(&PlayerInput { throttle: 1.0, ..clutch.clone() }); }
    eprintln!("reference (manual, no lights): {:.0} rpm in gear {} at the clutch's release, {:.2} m/s", ss.session.world.you.rpm, ss.session.world.you.gear, ss.session.world.you.v);
    for k in 0..=240 { let w = ss.step(&PlayerInput { throttle: 1.0, ..Default::default() }); if k % 30 == 0 { eprintln!("reference (manual, no lights): {:.1} s after the release: {:.1} m/s, {:.0} rpm", k as f64 / 60.0, w.you.v, w.you.rpm); } }
}

#[test]
fn without_the_lights_nothing_is_held() {
    let Some(data) = data_root() else { eprintln!("no game data: skipped"); return };
    let s = racer_session::Session::from_data(&data, &tracks_dir(&data), "watglen", None, "Lotus", 6, SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session");
    let mut ss = SessionSource::new(s, Driver::Person);
    let w = ss.step(&PlayerInput::default());
    let (x0, z0, t0) = (w.you.x, w.you.z, w.you.t);
    for _ in 0..120 { ss.step(&PlayerInput { throttle: 1.0, ..Default::default() }); }
    let w = &ss.session.world;
    eprintln!("no lights: 2 s flat out from the grid at idle: {:.1} m/s, gear {}", w.you.v, w.you.gear);
    assert!(!ss.session.start_holding() && w.you.t > t0 + 1.9 && (w.you.x, w.you.z) != (x0, z0) && w.you.v > 5.0, "no hold without the lights");
}
