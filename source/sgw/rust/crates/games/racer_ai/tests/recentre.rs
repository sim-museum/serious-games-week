// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{cfg::Cfg, recentre};
use racer_data::trackbuild::{align_centreline, build_hat, HatOpts, MeshTri};
use racer_data::trk;
use std::{collections::HashSet, path::PathBuf};

fn read_mesh(path: &std::path::Path) -> Vec<MeshTri> {
    let d = std::fs::read(path).unwrap();
    let u = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
    let (n, nt) = (u(0) as usize, u(4) as usize); let mut o = 8; let mut texs = vec![];
    for _ in 0..nt { let l = u(o) as usize; texs.push(String::from_utf8_lossy(&d[o + 4..o + 4 + l]).into_owned()); o += 4 + l; }
    let mut out = Vec::with_capacity(n);
    for _ in 0..n { let mut p = [[0f32; 3]; 3]; for i in 0..3 { for j in 0..3 { p[i][j] = f32::from_bits(u(o)); o += 4; } } out.push(MeshTri { p, tex: texs[u(o) as usize].clone() }); o += 4; }
    out
}
fn road_tex(lt: &str) -> bool {
    lt.contains("asp") || lt.starts_with("groove") || lt.starts_with("curb") || lt.starts_with("kerb") || ["sline", "sgrid", "start"].contains(&lt)
        || lt.starts_with("atog") || lt.starts_with("a_l_g") || lt == "concrete" || lt.starts_with("borcem") || lt == "asfa" || lt == "griline"
}

fn rebuild(track: &str, cfg: &str) {
    let out = PathBuf::from("/home/user/sgw/out");
    let monza = track == "monza";
    let trkp = std::env::var("RACER_AI_TRK").map(PathBuf::from).unwrap_or(out.join(format!("r3-ai/{track}.trk")));
    let meshp = std::env::var("RACER_AI_MESH").map(PathBuf::from).unwrap_or(out.join(format!("r3-data/oracle/{track}.mesh.bin")));
    let cfgp = std::env::var("RACER_AI_RECENTRE_CFG").map(PathBuf::from).unwrap_or(out.join(format!("r3-ai/{cfg}.cfg.json")));
    if !(trkp.exists() && meshp.exists() && cfgp.exists()) { eprintln!("{track}: inputs not there, skipped"); return; }
    let c = Cfg::load(&cfgp).unwrap();
    if !c.has("aligned_x") { eprintln!("{track}: no aligned centreline in {}, skipped", cfgp.display()); return; }
    let mesh = read_mesh(&meshp);
    let road_pred = |lt: &str| lt.contains("asp") || lt.starts_with("groove") || lt.starts_with("kerb");
    let excl: HashSet<String> = ["br_under", "villone"].iter().map(|s| s.to_string()).collect();
    let nroad = mesh.iter().filter(|t| road_tex(&t.tex.to_lowercase())).count();
    let ex = |lt: &str| !road_tex(lt);
    let hat = build_hat(&mesh, &HatOpts { exclude: excl, exclude_pred: Some(&ex), drop_overpass: monza, road_pred: if monza { Some(&road_pred) } else { None }, ..Default::default() }).unwrap();
    let cl = trk::trk_centreline(&std::fs::read(&trkp).unwrap(), 20, true).unwrap();
    let a0 = align_centreline(&cl, &hat);
    let want0: Vec<(f64, f64)> = c.vf("aligned0_x").into_iter().zip(c.vf("aligned0_z")).collect();
    let differ = |a: &[(f64, f64)], b: &[(f64, f64)]| if a.len() != b.len() { usize::MAX } else { a.iter().zip(b).filter(|(p, q)| p.0.to_bits() != q.0.to_bits() || p.1.to_bits() != q.1.to_bits()).count() };
    let d0 = differ(&a0, &want0);
    eprintln!("{track}: aligned0: {} nodes ({nroad} road triangles), {d0} differ from Julia's", a0.len());
    let re = recentre::recentre_on_road(&a0, &hat, 4);
    let al = recentre::smooth_recentre(&a0, &re, &hat);
    let want: Vec<(f64, f64)> = c.vf("aligned_x").into_iter().zip(c.vf("aligned_z")).collect();
    let d1 = differ(&al, &want);
    eprintln!("{track}: aligned (re-centred, smoothed): {} nodes, {d1} differ from Julia's", al.len());
    assert_eq!(d0, 0); assert_eq!(d1, 0);
}

#[test]
fn monza_aligned_centreline_rebuilt_from_the_meshes() { rebuild("monza", "mzr"); }
#[test]
fn watglen_aligned_centreline_rebuilt_from_the_meshes() { rebuild("watglen", "wgp"); }
