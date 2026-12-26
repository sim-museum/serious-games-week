// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::trk_alt;
use racer_data::parse3do::{parse_3do, ParseOpts};
use racer_data::trackbuild::MeshTri;
use racer_glue::{build, ground::*, tab::Tab};
use std::path::Path;

fn nbad(a: &[f64], b: &[f64]) -> usize { if a.len() != b.len() { return usize::MAX; } a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits() && !(x.is_nan() && y.is_nan())).count() }

#[test]
fn ground_tables_match_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GROUND_TABLES").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza,watglen".into());
    let (dir, tracks) = spec.split_once(':').unwrap();
    let lanes: usize = std::env::var("RACER_SIMD_LANES").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut bad_total = 0usize; let mut n_total = 0;
    for track in tracks.split(',') {
        let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
        if !tabp.exists() { eprintln!("{track}: no tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap();
        let want = tab.ground(trk_alt(track));
        let aligned: Vec<(f64, f64)> = tab.v("aligned").chunks_exact(2).map(|c| (c[0], c[1])).collect();
        let cfg = tab.cfg();
        let terrain = tab.tris("terrain").unwrap();
        let got = Ground::build_for_test(cfg.clone(), terrain, &aligned, trk_alt(track), lanes);
        let mut rep = |name: &str, b: usize, n: usize| { eprintln!("{track}: {name}: {b} of {n} differ"); bad_total += if b == usize::MAX { 1 } else { b }; n_total += n; };
        let ribbon = |s: &racer_data::surface::TrackSurface| -> (Vec<f64>, Vec<f64>, Vec<f64>) { (s.pos.iter().flatten().copied().collect(), s.perp.iter().flatten().copied().collect(), s.lapdist.clone()) };
        for (nm, a, b) in [("TRKSURF", &got.trksurf, &want.trksurf), ("TRKSURF_G", &got.trksurf_g, &want.trksurf_g)] {
            let (ra, rb) = (ribbon(a), ribbon(b));
            rep(&format!("{nm} pos"), nbad(&ra.0, &rb.0), rb.0.len()); rep(&format!("{nm} perp"), nbad(&ra.1, &rb.1), rb.1.len()); rep(&format!("{nm} lapdist"), nbad(&ra.2, &rb.2), rb.2.len());
            rep(&format!("{nm} lap_length"), nbad(&[a.lap_length], &[b.lap_length]), 1);
        }
        rep("TRK_CAL (sign, off)", nbad(&[got.cal.sign, got.cal.off, got.cal.sscale], &[want.cal.sign, want.cal.off, want.cal.sscale]), 3);
        rep("TRK_CORR t", nbad(&got.corr.t, &want.corr.t), want.corr.t.len());
        rep("TRK_CORR cf", nbad(&got.corr.cf, &want.corr.cf), want.corr.cf.len());
        rep("TRKSURF_G_K", nbad(&[got.g_k], &[want.g_k]), 1);
        rep("TRKSURF_G_D", nbad(&got.g_d, &want.g_d), want.g_d.len());
        let dat_dir = common::data_root().join(track);
        let datp = std::fs::read_dir(&dat_dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == format!("{track}.dat")).unwrap();
        let d = racer_data::dat::parse_dat(&datp, false).unwrap();
        let tmp = std::env::temp_dir().join(format!("racer_glue_tables_{track}")); let _ = std::fs::remove_dir_all(&tmp); std::fs::create_dir_all(&tmp).unwrap();
        let p3 = tmp.join(format!("{track}.3do")); std::fs::write(&p3, d.file(format!("{track}.3do").as_bytes()).unwrap()).unwrap();
        let parsed = parse_3do(&p3, &ParseOpts::default()).unwrap(); let _ = std::fs::remove_dir_all(&tmp);
        let mesh: Vec<MeshTri> = parsed.mesh.tris.iter().map(|t| MeshTri { p: t.p, tex: t.tex.clone() }).collect();
        match (&want.roadhat, build::road_hat(&mesh, cfg.monza)) {
            (Some(w), Some(rh)) if !cfg.roadhat_is_terrain0 => rep(&format!("ROADHAT ({} tris)", w.tris.len()), if rh.tris == w.tris { 0 } else { 1 }, w.tris.len()),
            _ => eprintln!("{track}: ROADHAT is TERRAIN0 here"),
        }
        match (&want.kerbhat, build::kerb_hat(&mesh)) {
            (Some(w), Some(kh)) => rep(&format!("KERBHAT ({} tris)", w.tris.len()), if kh.tris == w.tris { 0 } else { 1 }, w.tris.len()),
            (None, None) => eprintln!("{track}: no kerb triangles"),
            _ => rep("KERBHAT presence", 1, 1),
        }
    }
    eprintln!("TABLES TOTAL: {n_total} values compared, {bad_total} differ");
    assert_eq!(bad_total, 0);
}
