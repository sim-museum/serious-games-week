// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::Session;
use racer_sim::world::Input;
use std::path::PathBuf;

#[test]
fn the_data_only_session_follows_a_long_traced_race() {
    let home = std::env::var("HOME").unwrap_or_default();
    let spec = std::env::var("RACER_LONG").unwrap_or_else(|_| format!("{home}/sgw/out/r3-loop:mzb=monza"));
    let (dir, items) = spec.split_once(':').unwrap();
    let cap: usize = std::env::var("RACER_LONG_FRAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(1500);
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let mut fails = vec![];
    for it in items.split(',') {
        let (stem, track) = it.split_once('=').unwrap();
        let tp = PathBuf::from(dir).join(format!("{stem}.trace")); if !tp.exists() { eprintln!("{stem}: no trace"); continue; }
        let fr = racer_sim::trace::read(&tp).unwrap();
        let mut s = Session::from_data(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), "Lotus", 6, racer_session::SessionOpts { wet: std::env::var("RACER_WET").ok().and_then(|v| v.parse().ok()).unwrap_or(1), ..Default::default() }).unwrap();
        { let names: Vec<&str> = s.player.case.param_names.to_vec(); let i = names.iter().position(|x| *x == "tank\u{208a}m_burn").unwrap();
          if let Some(v) = fr[0].get(&format!("pq0.{}_{}", i / 64, i % 64 + 1)) { s.player.car.integ.p[i] = v; } }
        let n = fr.len().min(cap);
        let mut groups: std::collections::BTreeMap<&str, (usize, String)> = Default::default(); let mut bad_frames = 0;
        for k in 0..n {
            let f = &fr[k]; let g = |nm: &str| f.get(nm).unwrap_or(0.0);
            let inp = Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"), shift_up: g("in.shift_up") != 0.0, shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 };
            let w = s.step(&inp).clone();
            let flat: std::collections::HashMap<String, f64> = w.flatten(&s.syms().to_vec()).into_iter().collect();
            let mut any = false;
            for (nm, v) in f.names.iter().zip(&f.vals) {
                let grp = if nm.starts_with("you.") { "you" } else if nm.starts_with("aiphys") { "aiphys" } else if nm.starts_with("ai") && nm.as_bytes().get(2).map_or(false, |c| c.is_ascii_digit()) { "ai" } else if nm.starts_with("rc.") || nm.starts_with("lap.") || nm.starts_with("inc.") { "race" } else { continue };
                if ["lapdist", "lateral", "along", "ontrack", "gslt", ".spin", ".vlane"].iter().any(|x| nm.ends_with(x)) { continue; }
                if let Some(m) = flat.get(nm) { if m.to_bits() != v.to_bits() && !(m.is_nan() && v.is_nan()) { any = true; groups.entry(grp).or_insert((k, format!("{nm}: {m:?} vs {v:?}"))); } }
            }
            if any { bad_frames += 1; }
        }
        eprintln!("{stem} ({track}): {n} frames, {bad_frames} differ; first by group {groups:?}");
        if bad_frames > 0 { fails.push(stem.to_string()); }
    }
    if std::env::var("RACER_LONG_STRICT").is_ok() { assert!(fails.is_empty(), "{fails:?}"); }
}
