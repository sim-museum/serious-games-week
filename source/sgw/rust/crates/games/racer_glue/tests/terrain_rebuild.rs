// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_data::parse3do::{parse_3do, ParseOpts};
use racer_data::trackbuild::MeshTri;
use racer_data::trihat::TriangleHAT;
use racer_glue::tab::Tab;
use std::path::Path;

fn diff(a: &TriangleHAT, b: &TriangleHAT) -> (usize, usize, usize) {
    let n = a.tris.len().min(b.tris.len());
    let first = (0..n).find(|&i| a.tris[i] != b.tris[i]).unwrap_or(n);
    let nd = (0..n).filter(|&i| a.tris[i] != b.tris[i]).count();
    (a.tris.len().abs_diff(b.tris.len()) + nd, first, nd)
}

#[test]
fn terrain_rebuilt_from_the_mesh() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GROUND_TABLES").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza,watglen".into());
    let (dir, tracks) = spec.split_once(':').unwrap();
    let mut bad_total = 0;
    for track in tracks.split(',') {
        let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
        if !tabp.exists() { eprintln!("{track}: no tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap(); let cfg = tab.cfg();
        let dat_dir = common::data_root().join(track);
        let datp = std::fs::read_dir(&dat_dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == format!("{track}.dat")).unwrap();
        let d = racer_data::dat::parse_dat(&datp, false).unwrap();
        let tmp = std::env::temp_dir().join(format!("racer_glue_terrain_{track}")); let _ = std::fs::remove_dir_all(&tmp); std::fs::create_dir_all(&tmp).unwrap();
        let p3 = tmp.join(format!("{track}.3do")); std::fs::write(&p3, d.file(format!("{track}.3do").as_bytes()).unwrap()).unwrap();
        let parsed = parse_3do(&p3, &ParseOpts::default()).unwrap(); let _ = std::fs::remove_dir_all(&tmp);
        let mesh: Vec<MeshTri> = parsed.mesh.tris.iter().map(|t| MeshTri { p: t.p, tex: t.tex.clone() }).collect();
        let aligned: Vec<(f64, f64)> = tab.v("aligned").chunks_exact(2).map(|c| (c[0], c[1])).collect();
        let (t0, t1) = racer_glue::build::terrain_from_mesh(&mesh, &parsed.bandtag, cfg.monza, &aligned);
        let (want0, want1) = (tab.tris("terrain0").unwrap(), tab.tris("terrain").unwrap());
        let (b0, f0, _) = diff(&t0, &want0);
        eprintln!("{track}: TERRAIN0: {} tris, julia {}, {} differ (first at {})", t0.tris.len(), want0.tris.len(), b0, f0);
        let (b1, f1, nd1) = diff(&t1, &want1);
        eprintln!("{track}: TERRAIN (overhang filter + road-curve rounding): {} tris, julia {}, {} differ ({} in place, first at {})", t1.tris.len(), want1.tris.len(), b1, nd1, f1);
        bad_total += b0 + b1;
    }
    eprintln!("TERRAIN TOTAL: {bad_total} differ");
    assert_eq!(bad_total, 0);
}
