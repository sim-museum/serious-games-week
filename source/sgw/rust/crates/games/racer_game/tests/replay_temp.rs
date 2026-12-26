// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::files::{FileSwitches, Recorder, OIL_CH, WATER_CH};
use racer_game::replay::{Jrt, JrtSource};
use racer_game::tracks_dir;
use racer_session::SessionOpts;
use racer_view::band::tach_texts;
use racer_view::hud::Hud;
use racer_view::input::PlayerInput;
use racer_view::interior::{dial_deg, dial_value, DIALS};
use racer_view::live::WorldSource;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

fn shown(font: &racer_view::hud::Font, h: &Hud) -> (String, f64, f64) {
    let (w, o) = (DIALS.iter().find(|d| d.name == "water").unwrap(), DIALS.iter().find(|d| d.name == "oiltemp").unwrap());
    (tach_texts(font, [0.0, 0.0, 200.0, 200.0], h).temp.3, dial_deg(w.scale, dial_value(w.name, h.rpm, h.engine_c())), dial_deg(o.scale, dial_value(o.name, h.rpm, h.engine_c())))
}

fn without_channels(raw: &[u8], drop: &[&str]) -> Vec<u8> {
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let mut h: serde_json::Value = serde_json::from_slice(&raw[..nl]).unwrap();
    let tp: Vec<String> = h["tele_player"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let (ncar, nta) = (h["ncar"].as_u64().unwrap() as usize, h["tele_ai"].as_array().unwrap().len());
    let np = 1 + 4 * ncar;
    let fr = np + tp.len() + nta * (ncar - 1);
    let gone: Vec<usize> = tp.iter().enumerate().filter(|(_, n)| drop.contains(&n.as_str())).map(|(k, _)| np + k).collect();
    h["tele_player"] = serde_json::json!(tp.iter().filter(|n| !drop.contains(&n.as_str())).collect::<Vec<_>>());
    let mut b = serde_json::to_vec(&h).unwrap(); b.push(b'\n');
    for (i, x) in raw[nl + 1..].chunks_exact(4).enumerate() { if !gone.contains(&(i % fr)) { b.extend(x); } }
    b
}

fn edited(raw: &[u8], f: usize, name: &str, v: f32) -> Vec<u8> {
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let h: serde_json::Value = serde_json::from_slice(&raw[..nl]).unwrap();
    let tp: Vec<&str> = h["tele_player"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
    let ncar = h["ncar"].as_u64().unwrap() as usize;
    let np = 1 + 4 * ncar;
    let fr = np + tp.len() + h["tele_ai"].as_array().unwrap().len() * (ncar - 1);
    let o = nl + 1 + 4 * (f * fr + np + tp.iter().position(|n| *n == name).unwrap());
    let mut b = raw.to_vec(); b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    b
}

fn hud_at(s: &mut JrtSource, f: usize) -> Hud {
    s.paused = true; s.t = s.jrt.t[f];
    let w = s.step(&PlayerInput::default());
    Hud::from_world(w, None)
}

#[test]
fn the_replay_shows_the_recorded_engine_temperatures() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("watglen.cars.json").exists() || !data.exists() { eprintln!("no start pack / game data: skipped"); return; }
    let empty = std::env::temp_dir().join(format!("racer_rt_noglue_{}", std::process::id())); std::fs::create_dir_all(&empty).unwrap();
    unsafe { std::env::set_var("RACER_GLUE_DIR", &empty); std::env::set_var("RACER_AD_PACE", "0.6"); std::env::set_var("RACER_AD_TRAFFIC", "1"); }
    let mut s = racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), &pack, "watglen", "Lotus", SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).expect("session").0;
    assert!(s.eng.is_some(), "the session runs the engine model");
    let dir = std::env::temp_dir().join(format!("racer_replaytemp_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut rec = Recorder::new(dir.clone(), "watglen", "Lotus", FileSwitches { drive_log: false, replay: true, result: false }, &s, "auto");
    let mut live: HashMap<u32, (f64, f64)> = HashMap::new();
    for _ in 0..60 * 18 {
        s.aid.on = true;
        let i = s.autodrive_next();
        s.step(&i);
        rec.sample(&s, &i, s.rst_last);
        if s.race.go { live.insert((s.world.you.t as f32).to_bits(), Hud::from_world(&s.world, None).engine_c.expect("live temperatures")); }
    }
    let mem = rec.replay().expect("the instant replay");
    rec.flush(true);
    let path = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "jrt")).expect("a .jrt");
    let raw = std::fs::read(&path).unwrap();
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let h: serde_json::Value = serde_json::from_slice(&raw[..nl]).unwrap();
    let names = |k: &str| h[k].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert!(names("tele_player").ends_with(&[WATER_CH.to_string(), OIL_CH.to_string()]), "{:?}", names("tele_player"));
    assert!(!names("tele_ai").iter().any(|n| n == WATER_CH || n == OIL_CH), "the other cars carry none");
    assert_eq!(h["version"], 1, "the format version is unchanged");

    let font = racer_view::hud::Font::load();
    let mut moved = (f64::MAX, f64::MIN);
    for (what, j) in [("instant replay", mem), ("replay file", Jrt::read(&path).unwrap())] {
        let n = j.nframes();
        assert!(n > 150, "{what}: {n} frames");
        for f in 0..n {
            let l = live[&(j.t[f] as f32).to_bits()];
            assert_eq!(j.engine_c_at(f), Some(Some((l.0 as f32 as f64, l.1 as f32 as f64))), "{what}: frame {f}");
        }
        let mut src = JrtSource::new(j);
        for f in 0..n {
            let l = live[&(src.jrt.t[f] as f32).to_bits()];
            let hd = hud_at(&mut src, f);
            let lf = (l.0 as f32 as f64, l.1 as f32 as f64);
            assert_eq!(hd.engine_c, Some(lf), "{what}: frame {f}");
            let want = shown(&font, &Hud { engine_c: Some(l), rpm: hd.rpm, ..Default::default() });
            let got = shown(&font, &hd);
            assert_eq!(got.0, want.0, "{what}: frame {f}: the band");
            assert!((got.1 - want.1).abs() < 1e-3 && (got.2 - want.2).abs() < 1e-3, "{what}: frame {f}: the dials {got:?} {want:?}");
            moved = (moved.0.min(lf.0), moved.1.max(lf.0));
        }
    }
    eprintln!("replaytemp: water {:.2}..{:.2} C over the recording", moved.0, moved.1);

    let k = Jrt::read(&path).unwrap().nframes() / 2;
    let ed = (k..k + 16).fold(raw.clone(), |b, f| edited(&edited(&b, f, WATER_CH, 123.4), f, OIL_CH, 111.1));
    let edp = dir.join("edited.jrt"); std::fs::write(&edp, &ed).unwrap();
    let mut src = JrtSource::new(Jrt::read(&edp).unwrap());
    let hd = hud_at(&mut src, k);
    assert_eq!(hd.engine_c, Some((123.4f32 as f64, 111.1f32 as f64)));
    assert_eq!(shown(&font, &hd).0, "123/111C");
    let before = hud_at(&mut src, k - 1).engine_c.unwrap();
    assert!(before.0 < 110.0, "the frame before is as recorded: {before:?}");

    let old = without_channels(&raw, &[WATER_CH, OIL_CH]);
    let oldp = dir.join("old.jrt"); std::fs::write(&oldp, &old).unwrap();
    let j = Jrt::read(&oldp).unwrap();
    assert_eq!(j.engine_c_at(0), None);
    let frames: Vec<(f64, f64, f64, f64)> = (0..j.nframes()).map(|f| (j.t[f], j.player(f, "rpm").unwrap(), j.player(f, "throttle").unwrap(), j.player(f, "speed").unwrap())).collect();
    let re = racer_build::carphys::engine_temps_replay("Lotus", 25.6, &frames);
    let mut src = JrtSource::new(j);
    assert_eq!(src.eng, re.iter().map(|e| Some(*e)).collect::<Vec<_>>(), "recomputed");
    let worst = (0..src.jrt.nframes()).map(|f| { let e = hud_at(&mut src, f).engine_c.unwrap(); (e.0 - re[f].0).abs().max((e.1 - re[f].1).abs()) }).fold(0.0, f64::max);
    assert!(worst < 1e-9, "the HUD shows the recomputation: {worst}");
    let rec_v: Vec<(f64, f64)> = (0..src.jrt.nframes()).map(|f| live[&(src.jrt.t[f] as f32).to_bits()]).collect();
    let gap = rec_v.iter().zip(&re).map(|(a, b)| (a.0 - b.0).abs().max((a.1 - b.1).abs())).fold(0.0, f64::max);
    eprintln!("replaytemp: the recomputation is up to {gap:.3} C off the live values");

    if let Ok(k_dir) = std::env::var("REPLAYTEMP_SHOTS") {
        let out = dir.join("shots");
        let t = 12.0;
        let bin = std::env::var("RACER_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_racer").to_string());
        let te = Jrt::read(&edp).unwrap().t[k] + 0.5;
        let shot = |file: &Path, at: f64, name: &str| {
            let r = std::process::Command::new(&bin)
                .args(["--data", data.to_str().unwrap(), "--replay", file.to_str().unwrap(), "--size", "1280x720", "--shots", &format!("{at}:0:{name}"), "--out", out.to_str().unwrap()])
                .env("RACER_GLUE_DIR", &empty).env("SIM_RACING_DIR", dir.join("none")).output().expect("run racer");
            let err = String::from_utf8_lossy(&r.stderr);
            assert!(r.status.success(), "racer --replay: {:?}\n{}", r.status.code(), err.lines().rev().take(15).collect::<Vec<_>>().join("\n"));
        };
        shot(&oldp, t, "before_recomputed");
        shot(&path, t, "after_recorded");
        shot(&edp, te, "edited_123_111");
        let _ = std::fs::create_dir_all(&k_dir);
        for n in ["before_recomputed", "after_recorded", "edited_123_111"] { std::fs::copy(out.join(format!("{n}.png")), PathBuf::from(&k_dir).join(format!("{n}.png"))).expect(n); }
        let _ = std::fs::copy(&path, PathBuf::from(&k_dir).join("replaytemp.jrt"));
        eprintln!("replaytemp: edited frame at {te:.3} s");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
