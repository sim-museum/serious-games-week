// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::{build, rails};
#[test]
fn dbg_rail() {
    let Ok(track) = std::env::var("DBG_RAIL") else { return };
    let td = build::TrackData::load(&common::data_root(), &track).unwrap();
    let aligned = build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, track == "monza").unwrap();
    let curved = build::curved_mesh(&td.mesh, &td.bandtag, track == "monza", &aligned);
    let mine = if std::env::var("DBG_RAW").is_ok() { rails::dedup_rail_tris(&td.mesh) } else { rails::dedup_rail_tris(&curved) };
    let d = std::fs::read(format!("/home/user/sgw/out/r3-glue/tabs5_{track}.rail")).unwrap();
    let mut o = 0; let mut jul: Vec<(String, Vec<[f32; 3]>)> = vec![];
    while o < d.len() {
        let nl = u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) as usize; o += 4; let nm = String::from_utf8_lossy(&d[o..o + nl]).into_owned(); o += nl;
        let n = u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) as usize; o += 8;
        let v: Vec<f32> = d[o..o + 4 * n].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(); o += 4 * n;
        let pts: Vec<[f32; 3]> = v.chunks_exact(11).map(|c| [c[0], c[1], c[2]]).collect();
        jul.push((nm, pts));
    }
    eprintln!("julia parts: {:?}", jul.iter().map(|(n, p)| (n.clone(), p.len() / 3)).collect::<Vec<_>>());
    let mut mp: Vec<(String, usize)> = vec![]; for t in &mine { match mp.iter_mut().find(|(n, _)| *n == t.tex) { Some(e) => e.1 += 1, None => mp.push((t.tex.clone(), 1)) } }
    eprintln!("mine parts: {mp:?}");
    let key = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| -> [u32; 9] { [a[0].to_bits(), a[1].to_bits(), a[2].to_bits(), b[0].to_bits(), b[1].to_bits(), b[2].to_bits(), c[0].to_bits(), c[1].to_bits(), c[2].to_bits()] };
    let jset: std::collections::HashSet<[u32; 9]> = jul.iter().flat_map(|(_, p)| p.chunks_exact(3).map(|t| key(t[0], t[1], t[2]))).collect();
    let r = |p: [f32; 3]| [p[0], p[2], -p[1]];
    let mset: std::collections::HashSet<[u32; 9]> = mine.iter().map(|t| key(r(t.p[0]), r(t.p[1]), r(t.p[2]))).collect();
    eprintln!("julia tris {}, mine {}, only julia {}, only mine {}", jset.len(), mset.len(), jset.difference(&mset).count(), mset.difference(&jset).count());
    let ord_j: Vec<[u32; 9]> = jul.iter().flat_map(|(_, p)| p.chunks_exact(3).map(|t| key(t[0], t[1], t[2]))).collect();
    let ord_m: Vec<[u32; 9]> = mine.iter().map(|t| key(r(t.p[0]), r(t.p[1]), r(t.p[2]))).collect();
    let mut seen = std::collections::HashMap::new(); let mut reps = vec![];
    for (i, k) in ord_j.iter().enumerate() { if let Some(&j) = seen.get(k) { reps.push((i, j)); } else { seen.insert(*k, i); } }
    eprintln!("julia repeats {}: first few (index, first seen) {:?}", reps.len(), &reps[..reps.len().min(8)]);
    let first = ord_j.iter().zip(&ord_m).position(|(a, b)| a != b);
    eprintln!("same order up to {:?} (of {} / {})", first, ord_j.len(), ord_m.len());
}

#[test]
fn dbg_rail_mult() {
    let Ok(track) = std::env::var("DBG_RAIL") else { return };
    let td = build::TrackData::load(&common::data_root(), &track).unwrap();
    let aligned = build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, track == "monza").unwrap();
    let curved = build::curved_mesh(&td.mesh, &td.bandtag, track == "monza", &aligned);
    let r = |p: [f32; 3]| [p[0], p[2], -p[1]];
    let key = |t: &racer_data::trackbuild::MeshTri| { let (a, b, c) = (r(t.p[0]), r(t.p[1]), r(t.p[2])); [a[0].to_bits(), a[1].to_bits(), a[2].to_bits(), b[0].to_bits(), b[1].to_bits(), b[2].to_bits(), c[0].to_bits(), c[1].to_bits(), c[2].to_bits()] };
    let mut m: std::collections::HashMap<[u32; 9], usize> = Default::default();
    for t in curved.iter().filter(|t| rails::rail_tex(&t.tex)) { *m.entry(key(t)).or_default() += 1; }
    let d = std::fs::read(format!("/home/user/sgw/out/r3-glue/tabs5_{track}.rail")).unwrap();
    let mut o = 0; let mut j: std::collections::HashMap<[u32; 9], usize> = Default::default();
    while o < d.len() {
        let nl = u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) as usize; o += 4 + nl;
        let n = u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) as usize; o += 8;
        let v: Vec<f32> = d[o..o + 4 * n].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(); o += 4 * n;
        let p: Vec<[f32; 3]> = v.chunks_exact(11).map(|c| [c[0], c[1], c[2]]).collect();
        for t in p.chunks_exact(3) { *j.entry([t[0][0].to_bits(), t[0][1].to_bits(), t[0][2].to_bits(), t[1][0].to_bits(), t[1][1].to_bits(), t[1][2].to_bits(), t[2][0].to_bits(), t[2][1].to_bits(), t[2][2].to_bits()]).or_default() += 1; }
    }
    let mut hist: std::collections::BTreeMap<(usize, usize), usize> = Default::default();
    for (k, &mm) in &m { *hist.entry((mm, j.get(k).copied().unwrap_or(0))).or_default() += 1; }
    eprintln!("(multiplicity in the curved mesh, in julia's final list) -> number of distinct triangles: {hist:?}");
}
