// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::dat;
use racer_data::parse3do::{parse_3do, ParseOpts};
use racer_data::surface::TrackSurface;
use racer_data::trackbuild::*;
use racer_data::trihat::{set_hypot_fma, TriangleHAT};
use racer_data::trk;
use racer_phys::jmath::trig::{cos, sin};
use std::path::PathBuf;

const DATA: &str = "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks";
fn oracle() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("RACER_ORACLE").unwrap_or("/home/user/sgw/out/r3-data/oracle".into()));
    p.join("surface.jsonl").exists().then_some(p)
}
fn hx(u: u64) -> String { format!("{u:016x}") }
fn jb(x: f64) -> String { format!("\"{:016x}\"", x.to_bits()) }
fn fh(v: &[f64]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for x in v {
        for i in 0..8 {
            h = (h ^ ((x.to_bits() >> (8 * i)) & 0xff)).wrapping_mul(0x100000001b3);
        }
    }
    hx(h)
}
fn flat2(v: &[(f64, f64)]) -> Vec<f64> { v.iter().flat_map(|p| [p.0, p.1]).collect() }
fn b(x: bool) -> f64 { x as i64 as f64 }

fn read_mesh(path: &std::path::Path) -> Vec<MeshTri> {
    let d = std::fs::read(path).unwrap();
    let u = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
    let (n, nt) = (u(0) as usize, u(4) as usize);
    let mut o = 8;
    let mut texs = vec![];
    for _ in 0..nt {
        let l = u(o) as usize;
        texs.push(String::from_utf8_lossy(&d[o + 4..o + 4 + l]).into_owned());
        o += 4 + l;
    }
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let mut p = [[0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                p[i][j] = f32::from_bits(u(o));
                o += 4;
            }
        }
        out.push(MeshTri { p, tex: texs[u(o) as usize].clone() });
        o += 4;
    }
    out
}
fn hatdump(h: &TriangleHAT) -> String {
    let tris: Vec<f64> = h.tris.iter().flat_map(|t| [t.a, t.b, t.c]).flatten().collect();
    let blen: Vec<f64> = h.buckets.iter().map(|b| b.len() as f64).collect();
    let bidx: Vec<f64> = h.buckets.iter().flatten().map(|&i| (i + 1) as f64).collect();
    format!("{{\"n\":{},\"nx\":{},\"nz\":{},\"x0\":{},\"z0\":{},\"tris\":\"{}\",\"blen\":\"{}\",\"bidx\":\"{}\"}}", h.tris.len(), h.nx, h.nz, jb(h.x0), jb(h.z0), fh(&tris), fh(&blen), fh(&bidx))
}
fn surfdump(s: &TrackSurface) -> String {
    let f3 = |v: &Vec<[f64; 3]>| -> Vec<f64> { v.iter().flatten().copied().collect() };
    let hw: Vec<f64> = s.halfwidth.iter().flatten().copied().collect();
    let blen: Vec<f64> = s.buckets.iter().map(|b| b.len() as f64).collect();
    let bidx: Vec<f64> = s.buckets.iter().flatten().map(|&i| i as f64).collect();
    format!("{{\"n\":{},\"nx\":{},\"nz\":{},\"lap\":{},\"pos\":\"{}\",\"perp\":\"{}\",\"hw\":\"{}\",\"ld\":\"{}\",\"blen\":\"{}\",\"bidx\":\"{}\"}}",
        s.pos.len(), s.nx, s.nz, jb(s.lap_length), fh(&f3(&s.pos)), fh(&f3(&s.perp)), fh(&hw), fh(&s.lapdist), fh(&blen), fh(&bidx))
}

#[test]
fn surfaces_match_julia() {
    let Some(o) = oracle() else { eprintln!("no oracle; skipped"); return };
    let theirs = std::fs::read_to_string(o.join("surface.jsonl")).unwrap();
    let mut tl = theirs.lines();
    let first = tl.next().unwrap();
    set_hypot_fma(first.contains("\"v\":true"));
    let (mut n, mut bad) = (0, 0);
    let mut check = |ours: String, name: &str| {
        let theirs = tl.next().expect("oracle ended early");
        n += 1;
        if ours != theirs {
            bad += 1;
            let i = ours.chars().zip(theirs.chars()).take_while(|(a, b)| a == b).count();
            let clip = |s: &str| s.chars().skip(i.saturating_sub(50)).take(200).collect::<String>();
            eprintln!("{name} MISMATCH at {i}\n ours  {}\n julia {}", clip(&ours), clip(theirs));
        } else {
            eprintln!("{name}: identical");
        }
    };
    for tr in ["zandvort", "watglen", "monza", "rouen", "nurburg", "spa67"] {
        let dir = PathBuf::from(DATA).join(tr);
        let datp = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == format!("{tr}.dat")).unwrap();
        let d = dat::parse_dat(&datp, false).unwrap();
        let trkb = d.file(format!("{tr}.trk").as_bytes()).unwrap().to_vec();
        let tmp = std::env::temp_dir().join(format!("racer_data_surface_{tr}"));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let p3 = tmp.join(format!("{tr}.3do"));
        std::fs::write(&p3, d.file(format!("{tr}.3do").as_bytes()).unwrap()).unwrap();
        let parsed = parse_3do(&p3, &ParseOpts::default()).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        let mesh: Vec<MeshTri> = parsed.mesh.tris.iter().map(|t| MeshTri { p: t.p, tex: t.tex.clone() }).collect();
        let jmesh = read_mesh(&o.join(format!("{tr}.mesh.bin")));
        assert_eq!(mesh.len(), jmesh.len(), "{tr}: triangle count");
        assert!(mesh.iter().zip(jmesh.iter()).all(|(a, b)| a.tex == b.tex && a.p.iter().flatten().zip(b.p.iter().flatten()).all(|(x, y)| x.to_bits() == y.to_bits())), "{tr}: mesh differs from Julia's");
        let cl = trk::trk_centreline(&trkb, 20, true).unwrap();
        let ta = trk::trk_altitude(&trkb).unwrap();
        let qb = std::fs::read(o.join(format!("{tr}.q.f64"))).unwrap();
        let q: Vec<f64> = qb.chunks(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        let pts: Vec<(f64, f64)> = q.chunks(2).map(|c| (c[0], c[1])).collect();
        let exclude_pred = |lt: &str| lt.contains("shadow");
        let road_pred = |lt: &str| !lt.contains("grass");
        for vn in ["A", "B"] {
            let hat = if vn == "A" {
                build_hat(&mesh, &HatOpts::default()).unwrap()
            } else {
                build_hat(&mesh, &HatOpts { drop_overpass: true, road_pred: Some(&road_pred), exclude_pred: Some(&exclude_pred), ..Default::default() }).unwrap()
            };
            let al = align_centreline(&cl, &hat);
            let surf = build_surface(&al, &hat, &SurfaceOpts::default()).unwrap();
            let (mut r1, mut r2, mut nf) = (vec![], vec![], 0);
            for &(x, z) in &pts {
                let h = hat.hat3d(x, z, f64::INFINITY);
                let h2 = hat.hat3d(x, z, 5.0);
                nf += h.2 as i32;
                r1.extend([h.0, h.1[0], h.1[1], h.1[2], b(h.2)]);
                r2.extend([h2.0, h2.1[0], h2.1[1], h2.1[2], b(h2.2)]);
            }
            let (mut s1, mut s2, mut non) = (vec![], vec![], 0);
            for &(x, z) in &pts {
                for (poly, out) in [(false, &mut s1), (true, &mut s2)] {
                    let r = surf.hat(x, z, poly);
                    out.extend([r.height, r.normal[0], r.normal[1], r.normal[2], b(r.on_track), r.lateral, r.lapdist, b(r.found), r.perp[0], r.perp[1]]);
                    if !poly { non += r.on_track as i32; }
                }
            }
            let hfs = match trk_height_field(&ta, &surf, &hat, 8.0, 2.0) {
                None => "null".to_string(),
                Some(hf) => {
                    let np = surf.pos.len() as i64;
                    let vals: Vec<f64> = (0..1500i64).map(|k| hf.height(1.0 + ((np - 1) * k) as f64 / 1499.0 + 0.37 * (k % 3) as f64, ((k % 13) - 6) as f64 * 0.9)).collect();
                    format!("\"{}\"", fh(&vals))
                }
            };
            let line = format!("{{\"track\":\"{tr}\",\"v\":\"{vn}\",\"hat\":{},\"nfound\":{nf},\"h3\":\"{}\",\"h3ref\":\"{}\",\"aligned\":{{\"n\":{},\"hash\":\"{}\"}},\"surf\":{},\"hat\":\"{}\",\"hatpoly\":\"{}\",\"ontrack\":{non},\"hf\":{hfs}}}",
                hatdump(&hat), fh(&r1), fh(&r2), al.len(), fh(&flat2(&al)), surfdump(&surf), fh(&s1), fh(&s2));
            check(line, &format!("{tr} {vn}"));
        }
        let syn: Vec<(f64, f64)> = (0..400).map(|k| {
            let a = 2.0 * std::f64::consts::PI * k as f64 / 400.0;
            (100.0 * cos(a) + if k == 100 { 6.0 } else { 0.0 }, 60.0 * sin(a) + if k == 250 { -5.0 } else { 0.0 })
        }).collect();
        let mut syn2 = syn.clone();
        syn2.swap(49, 50);
        for (nm, c) in [("cl", &cl), ("syn", &syn), ("syn2", &syn2)] {
            let df = defold(c, true).0;
            let dj = dejog(c, true);
            let line = format!("{{\"track\":\"{tr}\",\"k\":\"fold\",\"in\":\"{nm}\",\"defold\":{{\"n\":{},\"hash\":\"{}\"}},\"dejog\":{{\"n\":{},\"hash\":\"{}\"}}}}", df.len(), fh(&flat2(&df)), dj.len(), fh(&flat2(&dj)));
            check(line, &format!("{tr} fold {nm}"));
        }
    }
    eprintln!("surface: compared {n} lines, {bad} mismatches");
    assert_eq!(bad, 0);
}
