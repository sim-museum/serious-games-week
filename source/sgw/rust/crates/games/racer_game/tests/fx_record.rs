// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::fx::{FxOptions, FxRig, Switch};
use racer_game::{tracks_dir, Driver, SessionSource};
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

#[test]
fn a_free_run_streams_sound_and_force_to_the_recording_sinks() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.join("sound").exists() { eprintln!("no start pack / sound folder: skipped"); return; }
    let (s, _) = racer_session::Session::free_from_pack(&data, &tracks_dir(&data), &pack, "watglen").expect("session");
    let mut src = SessionSource::new(s, Driver::Auto);
    let o = FxOptions { sound: Switch::Record, ffb: Switch::Record, offscreen: true, data_root: data.clone(), car: "Lotus".into(), out_dir: None };
    src.fx = FxRig::build(&o, &src.session, false);
    assert!(src.fx.is_some(), "the rig was not built");
    let inp = PlayerInput::default();
    let n = 1200;
    for _ in 0..n { src.step(&inp); }
    let st = src.fx.as_ref().unwrap().stats.clone();
    assert_eq!(st.snd_frames, n as u64);
    assert_eq!(st.snd_buffers, n as u64, "one recorded buffer a tick");
    assert!(st.snd_hashes.len() > 200, "the stream barely changes: {} distinct buffers", st.snd_hashes.len());
    assert!(st.rpm_max > 3000.0 && st.rpm_max > st.rpm_min + 1000.0, "engine rpm {}..{}", st.rpm_min, st.rpm_max);
    assert!(st.load_max > 0.0, "no loudness");
    assert_eq!(st.ffb_frames, n as u64, "the force law ran every tick (the snapshot is taken each frame)");
    assert!(st.ffb_nonzero > 100 && st.ffb_max > 0.01 && st.ffb_max <= 1.0, "force: {} non-zero frames, max {}", st.ffb_nonzero, st.ffb_max);
    assert!(st.ffb_exit[3] > 600, "the law should be past its arming: exits {:?}", st.ffb_exit);
    src.fx.as_mut().unwrap().finish();
}

#[test]
fn the_switches_turn_both_halves_off() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() { return; }
    let (s, _) = racer_session::Session::free_from_pack(&data, &tracks_dir(&data), &pack, "watglen").expect("session");
    let o = FxOptions { sound: Switch::Off, ffb: Switch::Off, offscreen: true, data_root: data, car: "Lotus".into(), out_dir: None };
    assert!(FxRig::build(&o, &s, false).is_none());
    assert!(Switch::parse("record").is_ok() && Switch::parse("loud").is_err());
}

#[test]
fn the_result_goes_to_the_sim_racing_folder_and_the_glue_folder_is_honoured() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() { return; }
    let dir = std::env::temp_dir().join(format!("racer_game_simdir_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let empty = dir.join("noglue"); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); }
    let (s, _) = racer_session::Session::free_from_pack(&data, &tracks_dir(&data), &pack, "watglen").expect("session with the glue folder empty");
    let mut src = SessionSource::new(s, Driver::Auto);
    src.result_dir = Some((dir.join("Sim Racing"), "watglen".into()));
    for _ in 0..120 { src.step(&PlayerInput::default()); }
    drop(src);
    let p = dir.join("Sim Racing").join("last_race_result.txt");
    let text = std::fs::read_to_string(&p).expect("the result file");
    assert!(text.starts_with("track\twatglen"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}
