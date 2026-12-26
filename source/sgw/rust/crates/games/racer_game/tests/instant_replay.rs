// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::files::{FileSwitches, Recorder};
use racer_game::{instant_hint, tracks_dir, Driver, InstantReplay, SessionSource, INSTANT_HINT};
use racer_session::SessionOpts;
use racer_view::input::{Key, Keys, PlayerInput};
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

#[test]
fn i_or_left_after_the_finish_plays_the_memory_and_esc_returns() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_ir_noglue_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let mut s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session").0;
    s.race.cfg.laps_r = 1;
    let dir = std::env::temp_dir().join(format!("racer_instant_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut ss = SessionSource::new(s, Driver::Auto);
    ss.rec = Some(rec);
    let mut src = InstantReplay::new(ss);
    let (inp, none) = (PlayerInput::default(), Keys::default());
    let mut first = [0.0f32; 4];
    let mut n = 0u32;
    loop {
        let w = src.step(&inp);
        if n == 0 { first = [w.you.x as f32, w.you.y as f32, w.you.z as f32, w.you.theta as f32]; }
        let hint = w.view.net_wait.as_deref() == Some(INSTANT_HINT);
        assert_eq!(hint, src.live.replay_ready(), "the hint shows from the finish on, not before");
        if hint { break; }
        n += 1;
        if n == 600 || n == 602 { src.keys(&none); src.keys(&none.clone().with(&[Key::I, Key::Left])); assert!(!src.replaying(), "I or Left mid-race does nothing"); src.keys(&none); }
        assert!(n < 60_000, "the 1-lap race did not finish");
    }
    assert_eq!(src.step(&inp).view.net_wait.as_deref(), Some(INSTANT_HINT));
    assert!(!src.replaying());
    for key in [Key::I, Key::Left] {
        src.keys(&none);
        src.keys(&none.clone().with(&[key]));
        assert!(src.replaying(), "{key:?} on the finish screen starts the replay");
        let jt0 = src.play.as_ref().unwrap().jrt.t[0];
        let j = &src.play.as_ref().unwrap().jrt;
        assert_eq!(j.pose[0].map(|x| x as f32), first, "the replay's first pose is the session's first recorded pose");
        assert!(j.nframes() > 100);
        let w = src.step(&inp);
        assert!(w.view.net_wait.as_deref().is_some_and(|t| t.starts_with("REPLAY")), "the REPLAY label");
        assert!((w.session.t - jt0).abs() < 0.1, "it plays from the start");
        src.keys(&none);
        src.keys(&none.clone().with(&[Key::Esc]));
        assert!(!src.replaying(), "Esc returns");
        assert!(src.owns_esc(), "that Esc is not the window's to end the race with");
        src.keys(&none);
        assert!(!src.owns_esc());
        assert_eq!(src.step(&inp).view.net_wait.as_deref(), Some(INSTANT_HINT), "back on the finish screen");
    }
    src.keys(&none); src.keys(&none.clone().with(&[Key::I])); assert!(src.replaying());
    src.keys(&none.clone().with(&[Key::Left])); assert!(src.replaying());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn practice_ends_on_the_first_esc_with_the_replay_offer_and_the_second_leaves() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_ir_noglue_p_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), practice: true, no_stall_start: true, ..Default::default() }).expect("session").0;
    let dir = std::env::temp_dir().join(format!("racer_instant_p_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut ss = SessionSource::new(s, Driver::Auto);
    ss.rec = Some(rec);
    let mut src = InstantReplay::new(ss);
    let (inp, none) = (PlayerInput::default(), Keys::default());
    let (esc, i) = (none.clone().with(&[Key::Esc]), none.clone().with(&[Key::I]));
    for _ in 0..300 { src.step(&inp); }
    assert!(src.step(&inp).view.net_wait.as_deref() != Some(INSTANT_HINT));
    src.keys(&none); src.keys(&i); assert!(!src.replaying(), "I in practice before the end does nothing");
    src.keys(&none); assert!(!src.owns_esc());
    src.keys(&esc);
    assert!(src.owns_esc(), "the first Esc is not the window's");
    assert!(src.live.replay_ready());
    assert_eq!(src.step(&inp).view.net_wait.as_deref(), Some(INSTANT_HINT));
    src.keys(&none); assert!(!src.owns_esc());
    assert_eq!(src.step(&inp).view.net_wait.as_deref(), Some(INSTANT_HINT), "it stays on the finish screen");
    src.keys(&i); assert!(src.replaying());
    assert!(src.step(&inp).view.net_wait.as_deref().is_some_and(|t| t.starts_with("REPLAY")));
    src.keys(&none); src.keys(&esc); assert!(!src.replaying()); assert!(src.owns_esc());
    src.keys(&none); assert_eq!(src.step(&inp).view.net_wait.as_deref(), Some(INSTANT_HINT));
    src.keys(&esc); assert!(!src.owns_esc(), "the second Esc leaves");
    assert!(!src.replaying());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn practice_stopped_for_a_second_offers_the_replay_to_i_and_esc_returns() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_ir_noglue_s_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), practice: true, no_stall_start: true, ..Default::default() }).expect("session").0;
    let dir = std::env::temp_dir().join(format!("racer_instant_s_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut ss = SessionSource::new(s, Driver::Person);
    ss.rec = Some(rec);
    let mut src = InstantReplay::new(ss);
    let (inp, none) = (PlayerInput::default(), Keys::default());
    let (esc, i, left) = (none.clone().with(&[Key::Esc]), none.clone().with(&[Key::I]), none.clone().with(&[Key::Left]));
    for _ in 0..30 { src.step(&inp); }
    assert!(!src.live.stopped() && src.step(&inp).view.net_wait.as_deref() != Some(INSTANT_HINT));
    src.keys(&none); src.keys(&i); assert!(!src.replaying(), "I before the stop has lasted 1 s does nothing");
    for _ in 0..60 { src.step(&inp); }
    assert!(src.live.stopped());
    assert_eq!(src.step(&inp).view.net_wait.as_deref(), Some(INSTANT_HINT));
    src.keys(&none); src.keys(&left); assert!(!src.replaying());
    src.keys(&none); src.keys(&i); assert!(src.replaying(), "I plays");
    assert!(src.step(&inp).view.net_wait.as_deref().is_some_and(|t| t.starts_with("REPLAY")));
    src.keys(&none); src.keys(&esc); assert!(!src.replaying(), "Esc returns"); assert!(src.owns_esc());
    src.keys(&none); assert_eq!(src.step(&inp).view.net_wait.as_deref(), Some(INSTANT_HINT));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_wheel_has_no_force_in_the_instant_replay_and_gets_it_back_after() {
    use racer_game::fx::{FxOptions, FxRig, Switch};
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_ir_noglue_f_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), practice: true, no_stall_start: true, ..Default::default() }).expect("session").0;
    let dir = std::env::temp_dir().join(format!("racer_instant_f_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut ss = SessionSource::new(s, Driver::Auto);
    ss.rec = Some(rec);
    ss.fx = FxRig::build(&FxOptions { sound: Switch::Off, ffb: Switch::Record, offscreen: true, data_root: data.clone(), car: "Lotus".into(), out_dir: None }, &ss.session, false);
    assert!(ss.fx.is_some(), "the force rig (record sink) was not built");
    let mut src = InstantReplay::new(ss);
    let (inp, none) = (PlayerInput::default(), Keys::default());
    let level = |s: &InstantReplay| s.live.fx.as_ref().unwrap().device_level().unwrap_or(0);
    for _ in 0..600 { src.step(&inp); }
    src.keys(&none); src.keys(&none.clone().with(&[Key::Esc])); src.keys(&none);
    let mut n = 0; while level(&src) == 0 { src.step(&inp); n += 1; assert!(n < 1200, "the race never put a force on the wheel"); }
    let before = level(&src);
    eprintln!("the wheel's level when the replay starts: {before}");
    src.keys(&none.clone().with(&[Key::I]));
    assert!(src.replaying());
    assert_eq!(level(&src), 0, "the force is zeroed as the replay starts");
    let writes = |s: &InstantReplay| s.live.fx.as_ref().unwrap().stats.ffb_written;
    let w0 = writes(&src);
    for k in 0..600 {
        if k == 200 { src.keys(&none); src.keys(&none.clone().with(&[Key::Right])); }
        if k == 260 { src.keys(&none); }
        src.step(&inp);
        assert_eq!(level(&src), 0, "replay tick {k}: the device's level is not zero");
    }
    assert_eq!(writes(&src), w0, "no force law ran during the replay");
    assert_eq!(src.live.fx.as_ref().unwrap().stats.ffb_quiet, 1, "one zero write on entering the replay");
    src.keys(&none); src.keys(&none.clone().with(&[Key::Esc])); src.keys(&none);
    assert!(!src.replaying());
    let mut n = 0; while level(&src) == 0 { src.step(&inp); n += 1; assert!(n < 120, "the live force did not come back after the replay"); }
    assert!(writes(&src) > w0, "the law writes again");
    src.hold_tick();
    assert_eq!(level(&src), 0, "a pause zeroes the force");
    for _ in 0..30 { src.hold_tick(); assert_eq!(level(&src), 0); }
    let mut n = 0; while level(&src) == 0 { src.step(&inp); n += 1; assert!(n < 120, "the live force did not come back after the pause"); }
    src.live.fx.as_mut().unwrap().finish();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_instant_replay_has_every_cars_cockpit_and_c_follows_each_car_with_its_own_controls() {
    use racer_view::camera::{view_step, View};
    use racer_view::input::InputState;
    use racer_view::view::{plan_pits, PitKind};
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.join("cars").exists() { eprintln!("no game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_ir_noglue_c_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); }
    let opts = SessionOpts { compat: Some(racer_race::Compat::default()), radial55: true, ..Default::default() };
    let s = racer_session::Session::from_data(&data, &tracks_dir(&data), "watglen", None, "55s0", 8, opts).expect("session");
    let dir = std::env::temp_dir().join(format!("racer_instant_c_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = Recorder::new(dir.clone(), "watglen", "55s0", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut ss = SessionSource::new(s, Driver::Person);
    ss.rec = Some(rec);
    let mut src = InstantReplay::new(ss);
    assert!(src.replays(), "the window opens on the live race: its replay to come must already have every car's cockpit");
    let none = Keys::default();
    struct Win { input: InputState, view: View, kept: Option<View> }
    fn tick(src: &mut InstantReplay, w: &mut Win, k: &Keys) -> (usize, Option<racer_view::live::FocusDrive>, View) {
        src.keys(k);
        let i = w.input.read(1.0 / 60.0, k, None, None);
        w.view = view_step(w.view, &mut w.kept, src.replay_heading().is_some(), i.toggle_view);
        let f = src.focus_drive();
        let inp = PlayerInput::default();
        (src.step(&inp).view.focus, f, w.view)
    }
    let mut win = Win { input: InputState::keyboard(), view: View::Chase, kept: None };
    let w = &mut win;
    let mut n = 0;
    while !(src.live.replay_ready() && src.live.session.player.car.t > 15.0) { tick(&mut src, w, &none); n += 1; assert!(n < 60 * 180, "no finish screen"); }
    let ncar = 9;
    tick(&mut src, w, &none.clone().with(&[Key::I]));
    assert!(src.replaying() && src.replays());
    assert_eq!(src.play.as_ref().unwrap().jrt.ncar, ncar);
    for _ in 0..120 { tick(&mut src, w, &none.clone().with(&[Key::Right])); }
    for _ in 0..6 { if w.view == View::Cockpit { break; } tick(&mut src, w, &none.clone().with(&[Key::V])); tick(&mut src, w, &none); }
    assert_eq!(w.view, View::Cockpit);
    let names: Vec<String> = src.play.as_ref().unwrap().jrt.names.clone();
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let (_, pit_of) = plan_pits(&names, Some(PitKind::Team), src.replays(), |_| PitKind::Team);
    assert!(pit_of.iter().all(|p| p.is_some()), "every car has a cockpit: {pit_of:?}");
    for k in 1..=ncar {
        tick(&mut src, w, &none.clone().with(&[Key::C]));
        let (focus, _, v) = tick(&mut src, w, &none);
        let (_, f, _) = tick(&mut src, w, &none);
        assert_eq!(v, View::Cockpit, "C keeps the cockpit camera");
        assert_eq!(focus, k % ncar, "C follows the next car");
        if k < ncar {
            let f = f.expect("the followed car's controls");
            let j = &src.play.as_ref().unwrap().jrt;
            let (steer, rpm, gear, speed) = j.ai_inputs(src.play.as_ref().unwrap().t, k);
            assert!((f.v - speed).abs() < 3.0 && (f.rpm - rpm).abs() < 1500.0 && (f.gear - gear).abs() <= 1 && (f.steer - steer).abs() < 0.3, "car {k}: {f:?} v {speed} rpm {rpm} gear {gear}");
        } else {
            assert!(f.is_none(), "your own car: your own controls");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_finish_hint_names_the_controller_in_use() {
    assert_eq!(instant_hint(None), INSTANT_HINT);
    let p = instant_hint(Some("Y on the gamepad"));
    assert!(p.starts_with("Y on the gamepad: instant replay") && !p.contains("left arrow"), "{p}");
}
