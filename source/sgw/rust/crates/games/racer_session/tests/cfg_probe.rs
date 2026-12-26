// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "line_probe.rs"] mod lp;
use std::path::PathBuf;

#[test]
fn the_track_derived_cfg_items_match_the_packs() {
    let root = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    let mut all_bad = vec![];
    for track in tracks.split(',') {
        let cfg: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cfg.json"))).unwrap()).unwrap();
        let cars: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cars.json"))).unwrap()).unwrap();
        let names: Vec<&str> = cars["cars"][0]["params"].as_str().unwrap().split('\n').collect();
        let mass = cars["cars"][0]["p"][names.iter().position(|n| *n == "m").unwrap()].as_f64().unwrap();
        let (g, a0, al) = lp::light_ground(&root, track);
        let ai = racer_session::linebuild::build_ai_line(&root.join(track), &g, &a0, &al);
        let glue = packd.join(format!("{track}.glue"));
        let tg = racer_glue::trackglue::TrackGlue::load_built(&root, track, &glue).unwrap();
        let mut base = serde_json::Map::new();
        base.insert("AI_PCT".into(), cfg["AI_PCT"].clone());
        for (k, v) in racer_session::start::cfg_constants() { base.insert(k, v); }
        let specs = cfg["AISPECS"].as_array().unwrap();
        let chassis: Vec<&str> = specs.iter().map(|s| s[0].as_str().unwrap()).collect();
        let m = racer_session::cfgbuild::derived(&ai, &base, &chassis, mass, Some(&tg.solids));
        let mut bad = vec![];
        for k in ["line_s", "line_x", "line_y", "line_z", "line_\u{3b8}", "line_\u{3ba}", "line_rl", "line_total", "CLASSICLAT", "CLASSICBAND", "CLASSICV", "CLASSICV_", "RAI_BRAKE_K", "RAI_ENGK",
                  "RAI_PROF", "RAI_PROF_", "RAI_PROF_LATE", "RAI_PROF_LATE_", "RAI_PROFS", "RAI_PROFS_", "RAI_OBSLIM", "RAI_OBSLIM_"] {
            let same = m.get(k) == cfg.get(k);
            let note = if same { String::new() } else if k == "RAI_ENGK" { format!(" ({} vs {})", m[k], cfg[k]) } else { String::new() };
            eprintln!("  {track} {k}: {}{note}", if same { "equal" } else { "DIFFERS" });
            let known = (track == "watglen" && k.starts_with("RAI_PROF")) || (track == "nurburg" && k == "line_y");
            if !same && !known { bad.push(format!("{k}{note}")); }
        }
        if !bad.is_empty() { all_bad.push(format!("{track}: {bad:?}")); }
    }
    assert!(all_bad.is_empty(), "{all_bad:#?}");
}

