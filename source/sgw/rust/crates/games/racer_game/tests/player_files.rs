// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::files::{FileSwitches, Recorder};
use racer_game::{tracks_dir, Driver, SessionSource};
use racer_session::SessionOpts;
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }
fn names(d: &std::path::Path) -> Vec<String> { let mut v: Vec<String> = std::fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect(); v.sort(); v }

fn session(opts: SessionOpts) -> Option<racer_session::Session> {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return None; }
    let empty = std::env::temp_dir().join(format!("racer_pf_noglue_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    Some(racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", opts).expect("session").0)
}

#[test]
fn a_session_writes_its_log_replay_and_result_and_they_read_back() {
    let _turn = racer_data::names::test_switch();
    racer_data::names::force_mode(Some(racer_data::names::Names::Fictional));
    let Some(mut s) = session(SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }) else { return };
    s.race.cfg.laps_r = 2;
    let dir = std::env::temp_dir().join(format!("racer_player_files_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let sim = dir.join("Sim Racing");
    let rec = Recorder::new(sim.clone(), "watglen", "Lotus", FileSwitches::default(), &s, "auto");
    let mut src = SessionSource::new(s, Driver::Auto);
    src.rec = Some(rec); src.result_dir = Some((sim.clone(), "watglen".into()));
    let mut speeds: Vec<f32> = vec![];
    let n = 10500;
    for _ in 0..n { src.step(&PlayerInput::default()); speeds.push(src.session.world.you.v as f32); }
    assert!(!sim.exists(), "nothing is written before the end of the session");
    drop(src);
    let f = names(&sim);
    let ld = f.iter().find(|x| x.ends_with(".ld")).expect("an .ld").clone();
    assert!(f.contains(&ld.replace(".ld", ".ldx")) && f.contains(&ld.replace(".ld", ".setup.txt")) && f.contains(&ld.replace(".ld", ".session.txt")), "{f:?}");
    assert!(ld.starts_with("lotus49_watglen 20"), "{ld}");
    let jrt = f.iter().find(|x| x.ends_with(".jrt")).expect("a .jrt").clone();
    assert!(jrt.starts_with("replay_watglen 6ai 20"), "{jrt}");
    assert!(f.contains(&"last_race_result.txt".to_string()));
    let bytes = std::fs::read(sim.join(&ld)).unwrap();
    let log = racer_telem::ld::read_ld_bytes(&bytes, "log").unwrap();
    assert_eq!(log.meta.device_type, "SGW");
    assert_eq!(log.meta.vehicle, "lotus49");
    let sp = log.channels.iter().find(|c| c.name == "speed").expect("the speed channel");
    match &sp.data { racer_telem::ld::LdData::F32(d) => { assert_eq!(d.len(), n); assert_eq!(d[..], speeds[..], "the speed channel reads back as the session drove"); } o => panic!("speed is not float32: {o:?}") }
    assert_eq!(racer_telem::ld::write_ld_bytes(&log).unwrap(), bytes, "the log written again is the same file");
    let ldx = racer_telem::ldx::read_ldx(&sim.join(ld.replace(".ld", ".ldx"))).unwrap();
    assert!(ldx.details.iter().any(|d| d.0 == "Total Laps"), "{:?}", ldx.details);
    assert!(!ldx.beacons.is_empty(), "the laps' beacons");
    let rp = racer_launcher::analyser::Replay::load(&sim.join(&jrt)).expect("the analyser loads the replay");
    assert_eq!(rp.h.ncar, 7);
    assert!(rp.n > 1000 && rp.race, "frames {} race {}", rp.n, rp.race);
    assert!(rp.laps.iter().any(|l| l.car == 0 && l.time.is_some()), "a timed lap of yours: {:?}", rp.laps.iter().map(|l| (l.car, l.time)).collect::<Vec<_>>());
    let mut r = racer_launcher::replay::Replays::new(&sim);
    assert_eq!(r.files, vec![jrt.clone()]);
    assert!(r.can_analyse());
    assert!(r.labels()[0].starts_with("Watkins Glen  \u{b7}  6 AI"), "{:?}", r.labels());
    let _ = r.refresh();
    let text = std::fs::read_to_string(sim.join("last_race_result.txt")).unwrap();
    assert!(text.starts_with("track\twatglen\nlaps\t2\n") && text.contains("\nP1\t") && text.contains("You"), "{text}");
    assert!(!text.contains("Driver 1 ("), "{text}");
    let raw = std::fs::read(sim.join(&jrt)).unwrap();
    let hdr = String::from_utf8_lossy(&raw[..raw.iter().position(|&c| c == b'\n').unwrap()]).into_owned();
    assert!(hdr.contains("\"names_fictional\":true"), "{hdr}");
    assert!(rp.h.names.iter().skip(1).all(|n| !n.starts_with("Driver ") && !n.is_empty()), "{:?}", rp.h.names);
    racer_data::names::force_mode(Some(racer_data::names::Names::Off));
    let off = racer_launcher::analyser::Replay::load(&sim.join(&jrt)).expect("the analyser loads the replay");
    assert!(off.h.names.iter().skip(1).all(|n| n.starts_with("Driver ")), "{:?}", off.h.names);
    racer_data::names::force_mode(None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_switches_keep_their_file_back() {
    let Some(s) = session(SessionOpts::default()) else { return };
    let dir = std::env::temp_dir().join(format!("racer_player_files_sw_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: true }, &s, "auto");
    let mut src = SessionSource::new(s, Driver::Auto);
    src.rec = Some(rec);
    for _ in 0..300 { src.step(&PlayerInput::default()); }
    drop(src);
    let f = names(&dir);
    assert!(f.iter().any(|x| x.ends_with(".jrt")) && !f.iter().any(|x| x.ends_with(".ld")), "{f:?}");
    let _ = std::fs::remove_dir_all(&dir);
    let s = session(SessionOpts::default()).unwrap();
    let rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: true, replay: false, result: true }, &s, "auto");
    let mut src = SessionSource::new(s, Driver::Auto);
    src.rec = Some(rec);
    for _ in 0..300 { src.step(&PlayerInput::default()); }
    drop(src);
    let f = names(&dir);
    assert!(f.iter().any(|x| x.ends_with(".ld")) && !f.iter().any(|x| x.ends_with(".jrt")), "{f:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn practice_has_no_result_and_qualifying_forms_the_grid() {
    let Some(s) = session(SessionOpts { practice: true, compat: Some(racer_race::Compat::default()), ..Default::default() }) else { return };
    let mut src = SessionSource::new(s, Driver::Auto);
    for _ in 0..600 { src.step(&PlayerInput::default()); }
    assert!(src.session.race.go && !src.session.race.cfg.is_race && !src.session.race.done);
    assert!(src.session.result_text("watglen").is_none());
    drop(src);
    let s = session(SessionOpts { qual: true, practice_sec: Some(600.0), compat: Some(racer_race::Compat::default()), ..Default::default() }).unwrap();
    let mut src = SessionSource::new(s, Driver::Auto);
    for _ in 0..120 { src.step(&PlayerInput::default()); }
    assert_eq!(src.session.race.phase, "practice");
    assert!(!src.session.race.go);
    let t = PlayerInput { end_practice: true, ..Default::default() };
    src.step(&t);
    assert_eq!(src.session.race.phase, "race");
    assert!(src.session.grid_formed);
    assert_eq!(src.session.race.grid, 7, "no practice lap: last of 7");
    let far = src.session.world.ai.iter().filter(|a| a.lap == 0).count();
    assert_eq!(far, 6, "every AI car ahead of you starts on lap 0");
}
