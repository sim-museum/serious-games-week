// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::files::{FileSwitches, Recorder, PATCH_K_CH, TYRE_STATE_CH};
use racer_game::replay::{Jrt, JrtSource};
use racer_game::tracks_dir;
use racer_session::SessionOpts;
use racer_view::hud::Hud;
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::collections::HashMap;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

#[test]
fn the_replay_shows_the_recorded_tyre_states() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_rty_noglue_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let mut s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session").0;
    let dir = std::env::temp_dir().join(format!("racer_replaytyre_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut live: HashMap<u32, [i8; 4]> = HashMap::new();
    let mut live_k: HashMap<u32, [f64; 4]> = HashMap::new();
    for _ in 0..60 * 12 {
        s.aid.on = true;
        let i = s.autodrive_next();
        s.step(&i);
        rec.sample(&s, &i, s.rst_last);
        if s.race.go {
            let h = Hud::from_world(&s.world, None); let key = (s.world.you.t as f32).to_bits();
            live.insert(key, h.tyre.expect("live tyre states"));
            live_k.insert(key, h.patch_k.expect("TYREHUD3-1224: live patch areas"));
        }
    }
    rec.flush(true);
    let path = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "jrt")).expect("a .jrt");
    let j = Jrt::read(&path).unwrap();
    let n = j.nframes(); assert!(n > 100, "{n} frames");
    let mut src = JrtSource::new(j);
    for f in 0..n {
        let want = live[&(src.jrt.t[f] as f32).to_bits()];
        assert_eq!(src.jrt.tyre_state(f), Some(want), "frame {f}");
        src.paused = true; src.t = src.jrt.t[f];
        let h = Hud::from_world(src.step(&PlayerInput::default()), None);
        assert_eq!(h.tyre, Some(want), "frame {f}: the replay's band");
        let wk = live_k[&(src.jrt.t[f] as f32).to_bits()];
        let (rk, hk) = (src.jrt.patch_k(f).expect("recorded patch areas"), h.patch_k.expect("the replay's patch areas"));
        for i in 0..4 { assert!((rk[i] - wk[i]).abs() < 1e-5 * wk[i].max(1.0) && (hk[i] - rk[i]).abs() < 1e-9, "frame {f} tyre {i}: {rk:?} {hk:?} vs {wk:?}"); }
    }
    let ks: Vec<[f64; 4]> = live_k.values().copied().collect();
    assert!(ks.iter().all(|k| k.iter().all(|v| v.is_finite() && *v >= 0.0)) && ks.iter().any(|k| k.iter().any(|v| (v - 1.0).abs() > 0.05)), "patch areas {:?}", &ks[..4.min(ks.len())]);
    let raw = std::fs::read(&path).unwrap();
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let hdr = String::from_utf8_lossy(&raw[..nl]).replace(&format!("\"{TYRE_STATE_CH}_"), "\"old_").replace(&format!("\"{PATCH_K_CH}_"), "\"oldk_");
    let old = [hdr.into_bytes(), raw[nl..].to_vec()].concat();
    let oldp = dir.join("old.jrt"); std::fs::write(&oldp, &old).unwrap();
    let mut src = JrtSource::new(Jrt::read(&oldp).unwrap());
    assert_eq!(src.jrt.tyre_state(0), None);
    src.paused = true; src.t = src.jrt.t[n / 2];
    let h = Hud::from_world(src.step(&PlayerInput::default()), None);
    assert_eq!(h.tyre, None, "an older recording: grey outlines");
    assert_eq!((src.jrt.patch_k(0), h.patch_k), (None, None), "an older recording: the static base patches");
    let _ = std::fs::remove_dir_all(&dir); let _ = std::fs::remove_dir_all(&empty);
}
