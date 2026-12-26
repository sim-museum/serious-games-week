// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::files::{FileSwitches, Recorder, AUTOSHIFT_CH};
use racer_game::replay::{Jrt, JrtSource};
use racer_game::tracks_dir;
use racer_session::SessionOpts;
use racer_view::hud::Hud;
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::collections::HashMap;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

const SWITCH_T: f64 = 10.0;

fn play(j: Jrt) -> Vec<(f32, bool, i64)> {
    let mut s = JrtSource::new(j);
    let mut v = vec![];
    while !s.finished() {
        let w = s.step(&PlayerInput::default()); let h = Hud::from_world(w, None);
        let f = s.jrt.locate(s.t).0;
        v.push((s.jrt.t[f] as f32, h.manual, h.gear));
    }
    v
}

#[test]
fn a_mid_race_switch_to_manual_shows_in_the_replay() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_ra_noglue_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let mut s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session").0;
    let dir = std::env::temp_dir().join(format!("racer_replayauto_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut live: HashMap<u32, (bool, i64)> = HashMap::new();
    let mut t0 = None;
    for _ in 0..60 * 18 {
        s.aid.on = true;
        let mut i = s.autodrive_next();
        i.autoshift = s.player.car.t < SWITCH_T;
        s.step(&i);
        rec.sample(&s, &i, s.rst_last);
        if s.race.go { t0.get_or_insert(s.world.you.t); live.insert((s.world.you.t as f32).to_bits(), (!s.world.input.autoshift, s.world.you.gear)); }
    }
    assert!(t0.is_some_and(|t| t < SWITCH_T - 5.0), "the recording starts well before the switch: {t0:?}");

    let mem = rec.replay().expect("the instant replay");
    rec.flush(true);
    let path = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "jrt")).expect("a .jrt");
    let raw = std::fs::read(&path).unwrap();
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let h: serde_json::Value = serde_json::from_slice(&raw[..nl]).unwrap();
    assert_eq!(h["gearbox"], "auto", "the header keeps the start value");
    assert!(h["tele_player"].as_array().unwrap().iter().any(|n| n == AUTOSHIFT_CH));
    assert_eq!(h["tele_ai"].as_array().unwrap().last().unwrap(), AUTOSHIFT_CH);
    let file = Jrt::read(&path).unwrap();
    for (what, j) in [("instant replay", mem), ("replay file", file)] {
        assert!((1..j.ncar).all(|c| j.other_auto_at(0, c)), "{what}: the computer drivers are automatic");
        let p = play(j);
        let (before, after): (Vec<&(f32, bool, i64)>, Vec<&(f32, bool, i64)>) = p.iter().partition(|x| (x.0 as f64) < SWITCH_T);
        assert!(before.len() > 300 && after.len() > 300, "{what}: {} ticks before, {} after", before.len(), after.len());
        for (t, manual, gear) in &p {
            let (m, g) = live[&t.to_bits()];
            assert_eq!((*manual, *gear), (m, g), "{what}: the frame at {t:.3} s");
        }
        assert!(before.iter().all(|x| !x.1), "{what}: AUTO before the switch");
        let first_man = after.iter().find(|x| x.1).map(|x| x.0 as f64).expect("MAN after the switch");
        assert!(first_man < SWITCH_T + 0.1 && after.iter().filter(|x| x.0 as f64 >= first_man).all(|x| x.1), "{what}: MAN from {first_man:.3} s on");
    }

    let old_dir = PathBuf::from(std::env::var("RACER_OLD_JRT_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/userstate/drives/juliaracer".into()));
    let old = std::fs::read_dir(&old_dir).ok().and_then(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "jrt")).min());
    match old {
        Some(f) => {
            let j = Jrt::read(&f).expect("an older recording reads");
            assert_eq!(j.player(0, AUTOSHIFT_CH), None, "{}: no gearbox channel", f.display());
            let want_manual = !j.gearbox_auto;
            let p = play(j);
            assert!(!p.is_empty() && p.iter().all(|x| x.1 == want_manual), "{}: the start gearbox all through", f.display());
        }
        None => eprintln!("no older recording in {}: that part skipped", old_dir.display()),
    }

    if let Ok(k) = std::env::var("REPLAYAUTO_SHOTS") {
        let out = dir.join("shots");
        let (a, b) = (8.0, 13.0);
        let bin = std::env::var("RACER_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_racer").to_string());
        let r = std::process::Command::new(bin)
            .args(["--data", data.to_str().unwrap(), "--replay", path.to_str().unwrap(), "--size", "1280x720", "--shots", &format!("{a}:1:auto_8s;{b}:1:manual_13s"), "--out", out.to_str().unwrap()])
            .env("RACER_GLUE_DIR", &empty).env("SIM_RACING_DIR", dir.join("none")).output().expect("run racer");
        let err = String::from_utf8_lossy(&r.stderr);
        assert!(r.status.success(), "racer --replay: {:?}\n{}", r.status.code(), err.lines().rev().take(15).collect::<Vec<_>>().join("\n"));
        let _ = std::fs::create_dir_all(&k);
        for n in ["auto_8s", "manual_13s"] { std::fs::copy(out.join(format!("{n}.png")), PathBuf::from(&k).join(format!("{n}.png"))).expect(n); }
        let _ = std::fs::copy(&path, PathBuf::from(&k).join("replayauto.jrt"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}
