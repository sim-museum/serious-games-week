// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::files::{FileSwitches, Recorder};
use racer_game::replay::{Jrt, JrtSource};
use racer_game::{tracks_dir, Driver, SessionSource};
use racer_session::SessionOpts;
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::collections::HashMap;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

#[test]
fn a_recorded_session_plays_back_from_the_file() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_rp_noglue_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let mut s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session").0;
    s.race.cfg.laps_r = 2;
    let dir = std::env::temp_dir().join(format!("racer_replay_play_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut src = SessionSource::new(s, Driver::Auto);
    src.rec = Some(rec);
    let mut truth: HashMap<u32, Vec<[f32; 4]>> = HashMap::new();
    for _ in 0..1800 {
        let w = src.step(&PlayerInput::default());
        let mut v = vec![[w.you.x as f32, w.you.y as f32, w.you.z as f32, w.you.theta as f32]];
        v.extend(w.poses.iter().map(|p| [p.x as f32, p.y as f32, p.z as f32, p.yaw as f32]));
        truth.insert((w.you.t as f32).to_bits(), v);
    }
    drop(src);
    let path = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "jrt")).expect("a .jrt");
    let j = Jrt::read(&path).expect("the writer's own file reads");
    assert_eq!(j.ncar, 7);
    assert!(j.nframes() > 100, "frames {}", j.nframes());
    assert_eq!(j.track, "watglen");
    for k in 0..j.nframes() {
        let want = truth.get(&(j.t[k] as f32).to_bits()).unwrap_or_else(|| panic!("frame {k}: no tick at t {}", j.t[k]));
        for c in 0..7 { assert_eq!(j.pose[k * 7 + c].map(|x| x as f32), want[c], "frame {k} car {c}"); }
    }
    assert!(((j.t[1] - j.t[0]) - 1.0 / 15.0).abs() < 0.02);
    let mut ps = JrtSource::new(Jrt::read(&path).unwrap());
    let (k, inp) = (j.nframes() / 2, PlayerInput::default());
    while ps.t < j.t[k] - 1e-9 { ps.step(&inp); }
    let w = ps.step(&inp);
    let (a, b) = (j.pose_at(w.session.t, 0), (j.pose[k * 7], j.pose[(k + 1) * 7]));
    assert!(w.session.t >= j.t[k] && w.session.t < j.t[k + 1] + 1e-9);
    assert!((w.you.x - a[0]).abs() < 1e-9 && w.you.x >= b.0[0].min(b.1[0]) - 1e-6 && w.you.x <= b.0[0].max(b.1[0]) + 1e-6, "you {} in {:?}", w.you.x, b);
    assert_eq!(w.poses.len(), 6);
    assert!(j.refline.len() > 100 && w.view.line.is_some(), "the writer's refline reaches the HUD map");
    assert_eq!(racer_view::hud::Hud::from_world(w, None).cars.len(), 7, "every car has a dot");
    let (p3, q3) = (j.pose_at(w.session.t, 3), &w.poses[2]);
    assert!((q3.x - p3[0]).abs() < 1e-9 && (q3.z - p3[2]).abs() < 1e-9);

    let shown = ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()));
    if !shown { eprintln!("SKIPPED: racer --replay --shots needs a display (no DISPLAY or WAYLAND_DISPLAY)"); let _ = std::fs::remove_dir_all(&dir); return; }
    let out = dir.join("shots");
    let (t1, t2) = (j.t[0] + 2.0, j.t[0] + 12.0);
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--data", data.to_str().unwrap(), "--replay", path.to_str().unwrap(), "--size", "800x450", "--shots", &format!("{t1}:1:a;{t2}:1:b;{t2}:0:c"), "--out", out.to_str().unwrap()])
        .env("RACER_GLUE_DIR", &empty).env("SIM_RACING_DIR", dir.join("none")).env("SGW_LOG", "verbose").output().expect("run racer");
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(r.status.success(), "racer --replay: {:?}\n{}", r.status.code(), err.lines().rev().take(15).collect::<Vec<_>>().join("\n"));
    let (a, b) = (std::fs::read(out.join("a.png")).expect("a.png"), std::fs::read(out.join("b.png")).expect("b.png"));
    assert!(a.len() > 1000 && b.len() > 1000 && a != b, "two different pictures ({} and {} bytes)", a.len(), b.len());
    assert!(out.join("c.png").is_file());
    let ts: Vec<f64> = err.lines().filter(|l| l.contains("racer_view: shot ")).filter_map(|l| l.split(" t=").nth(1)?.split(' ').next()?.parse().ok()).collect();
    assert_eq!(ts.len(), 3, "{err}");
    assert!((ts[0] - t1).abs() < 0.02 && (ts[1] - t2).abs() < 0.02, "{ts:?} vs {t1} {t2}");
    if let Ok(k) = std::env::var("RP_KEEP") { let _ = std::fs::create_dir_all(&k); let _ = std::fs::copy(&path, PathBuf::from(&k).join("keep.jrt")); for n in ["a", "b", "c"] { let _ = std::fs::copy(out.join(format!("{n}.png")), PathBuf::from(&k).join(format!("{n}.png"))); } }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn replay_option_is_known_and_a_missing_file_is_refused() {
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--data", "/nonexistent", "--replay", "/nonexistent/x.jrt"])
        .env_remove("WAYLAND_DISPLAY").env_remove("DISPLAY").output().expect("run racer");
    let err = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(2), "{err}");
    assert!(!err.contains("unknown option") && err.contains("x.jrt"), "{err}");
}
