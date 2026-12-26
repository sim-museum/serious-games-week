// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_data::parse3do::{parse_3do_bytes, ParseOpts};
use racer_data::trackbuild::MeshTri;
use racer_data::trihat::{Tri, TriangleHAT};
use racer_glue::{build, ground::Ground};

const VERTICAL: [&str; 7] = ["wiref_s", "hayba_s", "hayba_t", "hayba_e", "armco_s", "armco_t", "armco_e"];
fn drawn_hat(tris: impl Iterator<Item = ([[f32; 3]; 3], String)>) -> TriangleHAT {
    let v: Vec<Tri> = tris.filter(|(_, t)| !VERTICAL.contains(&t.to_lowercase().as_str()))
        .map(|(p, _)| { let g = |q: [f32; 3]| [q[0] as f64, q[2] as f64, q[1] as f64]; Tri { a: g(p[0]), b: g(p[1]), c: g(p[2]) } }).collect();
    TriangleHAT::new(v, 20.0).unwrap()
}

#[test]
fn drawn_track_is_the_rounded_road_under_the_car() {
    racer_glue::set_hypot_fma(false);
    let root = common::data_root();
    let track = "watglen";
    let td = build::TrackData::load(&root, track).unwrap();
    let dir = root.join(track);
    let datp = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == "watglen.dat").unwrap();
    let parsed = parse_3do_bytes(&td.tdo, &datp, &ParseOpts::default()).unwrap();
    let curved = build::curved_track(&root, track, &parsed.mesh).unwrap();
    let (_a0, aligned) = build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, false).unwrap();
    let phys: Vec<MeshTri> = build::curved_mesh(&td.mesh, &td.bandtag, false, &aligned);
    assert_eq!(curved.tris.len(), phys.len(), "triangle count");
    assert_eq!(curved.groups.len(), curved.tris.len());
    let bad = curved.tris.iter().zip(&phys).filter(|(a, b)| a.p.iter().flatten().map(|x| x.to_bits()).ne(b.p.iter().flatten().map(|x| x.to_bits())) || a.tex != b.tex).count();
    assert_eq!(bad, 0, "positions differ from curved_mesh");
    assert!(curved.tris.len() > parsed.mesh.tris.len(), "the rounding inserted nothing");
    assert!(curved.tris.iter().all(|t| t.n.iter().flatten().all(|x| x.is_finite()) && t.uv.iter().flatten().all(|x| x.is_finite())));
    let roadhat = build::road_hat(&td.mesh, false);
    let kerbhat = build::kerb_hat(&td.mesh);
    let cfg = racer_glue::ground::GroundCfg { monza: false, roadhat_is_terrain0: roadhat.is_none(), ..Default::default() };
    let (_t0, terrain) = td.terrain(false, &aligned);
    let g = Ground::build(cfg, terrain, &aligned, common::trk_alt(track), roadhat, kerbhat, None, 1);
    let drawn_new = drawn_hat(curved.tris.iter().map(|t| (t.p, t.tex.clone())));
    let drawn_old = drawn_hat(parsed.mesh.tris.iter().map(|t| (t.p, t.tex.clone())));
    let (mut worst_new, mut worst_old) = ([0.0f64; 3], [0.0f64; 3]);
    let windows = [(0.0, 100.0), (1600.0, 1900.0), (100.0, 400.0)];
    for lat in [-1.5, 0.0, 1.5] {
        for (i, w) in aligned.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let (dx, dz) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dz * dz).sqrt(); if l < 1e-6 { continue; }
            let (x, z) = (a.0 - dz / l * lat, a.1 + dx / l * lat);
            let s = g.trksurf.hat(x, z, false).lapdist;
            let (y, ok) = g.ground_road(x, z); if !ok { continue; }
            for (k, &(s0, s1)) in windows.iter().enumerate() {
                if s < s0 || s > s1 { continue; }
                let (n, o) = (drawn_new.hat3d(x, z, y), drawn_old.hat3d(x, z, y));
                if n.2 { worst_new[k] = f64::max(worst_new[k], n.0 - y); }
                if o.2 { worst_old[k] = f64::max(worst_old[k], o.0 - y); }
            }
            let _ = i;
        }
    }
    eprintln!("drawn road over the physics road (max, m): off the line {:.3} -> {:.3}; Carousel {:.3} -> {:.3}; s 100-400 {:.3} -> {:.3}   (raw parse -> rounded)", worst_old[0], worst_new[0], worst_old[1], worst_new[1], worst_old[2], worst_new[2]);
    for k in 0..2 { assert!(worst_new[k] < worst_old[k] - 0.03, "window {k}: the rounded road is not nearer the car ({:.3} against {:.3})", worst_new[k], worst_old[k]); }
    assert!(worst_new[0] < 0.07 && worst_new[1] < 0.09, "the drawn road stands over the car: {:?}", worst_new);
}
