// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::files::{FileSwitches, Recorder};
use racer_game::replay::Jrt;
use racer_game::{tracks_dir, Driver, SessionSource};
use racer_session::SessionOpts;
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

#[test]
fn a_replay_draws_each_drivers_helmet_in_its_colour() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_helm_noglue_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session").0;
    let dir = std::env::temp_dir().join(format!("racer_helmets_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    rec.colour = "orange".into();
    let mut src = SessionSource::new(s, Driver::Auto);
    src.rec = Some(rec);
    for _ in 0..240 { src.step(&PlayerInput::default()); }
    drop(src);
    let path = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "jrt")).expect("a .jrt");
    let j = Jrt::read(&path).unwrap();
    assert_eq!(j.helmets.len(), j.ncar);
    assert_eq!(j.helmets[0], "orange");
    assert!(j.helmets[1..].iter().all(|h| h.is_empty()), "{:?}", j.helmets);
    let raw = std::fs::read(&path).unwrap();
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let mut h: serde_json::Value = serde_json::from_slice(&raw[..nl]).unwrap();
    let mut hel = vec!["orange".to_string(), "sky".into(), "green".into()];
    hel.resize(j.ncar, String::new());
    h["helmets"] = serde_json::json!(hel);
    let mut out_raw = serde_json::to_vec(&h).unwrap();
    out_raw.extend_from_slice(&raw[nl..]);
    std::fs::write(&path, out_raw).unwrap();
    assert_eq!(Jrt::read(&path).unwrap().helmets, hel);

    if let Ok(k) = std::env::var("HELMET_SHOTS") { let _ = std::fs::create_dir_all(&k); let _ = std::fs::copy(&path, PathBuf::from(&k).join("helmets.jrt")); }
    let out = dir.join("shots");
    let t = j.t[0] + 1.0;
    let bin = std::env::var("RACER_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_racer").to_string());
    let r = std::process::Command::new(bin)
        .args(["--data", data.to_str().unwrap(), "--replay", path.to_str().unwrap(), "--size", "1280x720", "--shots", &format!("{t}:1:chase;{t}:tv:tv;{t}:0:cockpit"), "--out", out.to_str().unwrap()])
        .env("RACER_GLUE_DIR", &empty).env("SIM_RACING_DIR", dir.join("none")).output().expect("run racer");
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(r.status.success(), "racer --replay: {:?}\n{}", r.status.code(), err.lines().rev().take(15).collect::<Vec<_>>().join("\n"));
    for n in ["chase", "tv", "cockpit"] { assert!(out.join(format!("{n}.png")).is_file(), "{n}.png"); }
    if let Ok(k) = std::env::var("HELMET_SHOTS") {
        for n in ["chase", "tv", "cockpit"] { let _ = std::fs::copy(out.join(format!("{n}.png")), PathBuf::from(&k).join(format!("helmets_replay_{n}.png"))); }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
