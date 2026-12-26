// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::build;
use std::path::PathBuf;

pub fn light_ground(root: &std::path::Path, track: &str) -> (racer_glue::ground::Ground, Vec<(f64, f64)>, Vec<(f64, f64)>) {
    racer_glue::set_hypot_fma(false);
    let td = build::TrackData::load(root, track).unwrap();
    let monza = racer_glue::objects::Flags::for_dir(track).monza;
    let roadhat = build::road_hat(&td.mesh, monza);
    let kerbhat = build::kerb_hat(&td.mesh);
    let cfg = racer_glue::ground::GroundCfg { monza, roadhat_is_terrain0: roadhat.is_none(), ..Default::default() };
    let alt = racer_data::trk::trk_altitude(&td.trk).unwrap();
    let (a0, al) = build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, monza).unwrap();
    let (_t0, terrain) = build::terrain_from_mesh(&td.mesh, &td.bandtag, monza, &al);
    (racer_glue::ground::Ground::build(cfg, terrain, &al, alt, roadhat, kerbhat, None, 1), a0, al)
}

fn cmp(name: &str, got: &[f64], want: &serde_json::Value, bad: &mut Vec<String>) {
    let w: Vec<f64> = want.as_array().unwrap_or_else(|| panic!("{name} missing")).iter().map(|v| v.as_f64().unwrap()).collect();
    if got.len() != w.len() { bad.push(format!("{name}: length {} vs {}", got.len(), w.len())); return; }
    let nd = got.iter().zip(&w).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
    let mx = got.iter().zip(&w).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    eprintln!("    {name}: {} values, {nd} differ, max {mx:.3e}", w.len());
    if nd > 0 && !(name == "line_y" && mx < 3e-5) { bad.push(format!("{name}: {nd} differ (max {mx:.3e})")); }
}

#[test]
fn the_ai_line_and_classic_tables_match_the_packs() {
    let root = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    let mut all_bad = vec![];
    for track in tracks.split(',') {
        let cfg: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cfg.json"))).unwrap()).unwrap();
        let (g, a0, al) = light_ground(&root, track);
        let r = racer_session::linebuild::build_ai_line(&root.join(track), &g, &a0, &al);
        eprintln!("{track}: {:?}", r.notes);
        let l = &r.line; let mut bad = vec![];
        for (n, v) in [("line_s", &l.s), ("line_x", &l.x), ("line_y", &l.y), ("line_z", &l.z), ("line_\u{3b8}", &l.th), ("line_\u{3ba}", &l.k), ("line_rl", &l.rl)] { cmp(n, v, &cfg[n], &mut bad); }
        cmp("line_total", &[l.total], &serde_json::json!([cfg["line_total"].clone()]), &mut bad);
        let c = &r.classic;
        match &c.lat { Some(t) => for i in 0..3 { cmp(&format!("CLASSICLAT[{i}]"), &t[i], &cfg["CLASSICLAT"][i], &mut bad); }, None => bad.push("CLASSICLAT refused".into()) }
        match &c.band { Some(b) => { cmp("CLASSICBAND[0]", &b.0, &cfg["CLASSICBAND"][0], &mut bad); cmp("CLASSICBAND[1]", &b.1, &cfg["CLASSICBAND"][1], &mut bad); }, None => bad.push("CLASSICBAND missing".into()) }
        match &c.speed { Some(v) => cmp("CLASSICV", v, &cfg["CLASSICV"], &mut bad), None => bad.push("CLASSICV missing".into()) }
        if !bad.is_empty() { all_bad.push(format!("{track}: {bad:?}")); }
    }
    assert!(all_bad.is_empty(), "{all_bad:#?}");
}

