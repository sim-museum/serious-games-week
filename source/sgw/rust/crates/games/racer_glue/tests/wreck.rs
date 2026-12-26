// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::wreck::*;
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

pub fn rows(f: &trace::Frame, idx: &HashMap<String, usize>, name: &str) -> Vec<f64> {
    let mut v = Vec::new();
    for j in 0.. { let Some(&i0) = idx.get(&format!("{name}.{j}_1")) else { break }; let m = (1..).take_while(|k| idx.contains_key(&format!("{name}.{j}_{k}"))).count(); v.extend_from_slice(&f.vals[i0..i0 + m]); }
    v
}
const W: usize = 38 + 2 + 56 + 5 + 47;

fn body_from(s: &[f64], dmu: &[f64], extra: &[f64], m: f64) -> Body {
    let mut b = Body::new(Geometry::new(m));
    b.p = [s[0], s[1], s[2]]; b.v = [s[3], s[4], s[5]];
    for c in 0..3 { for r in 0..3 { b.r[c][r] = s[6 + 3 * c + r]; } }
    b.w = [s[15], s[16], s[17]];
    for i in 0..4 { b.spin[i] = s[18 + i]; b.angle[i] = s[22 + i]; b.on[i] = s[26 + i] != 0.0; b.dmu[i] = dmu[i]; }
    b.still = extra[0]; b.rest = extra[1] != 0.0; b.t = extra[2]; b.brake = extra[3];
    b
}
fn compare(b: &Body, o: &[f64]) -> [f64; 6] {
    let mx = |a: &[f64], c: &[f64]| a.iter().zip(c).map(|(x, y)| if x.is_nan() && y.is_nan() { 0.0 } else { (x - y).abs() }).fold(0.0, f64::max);
    let r: Vec<f64> = b.r.iter().flatten().copied().collect();
    [mx(&b.p, &o[0..3]), mx(&b.v, &o[3..6]), mx(&r, &o[6..15]), mx(&b.w, &o[15..18]), mx(&b.spin, &o[18..22]), mx(&b.angle, &o[22..26])]
}

#[test]
fn wreck_body_matches_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_WRECK").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:watglen:wb1".into());
    let tol: f64 = std::env::var("RACER_WRECK_TOL").ok().and_then(|s| s.parse().ok()).unwrap_or(1e-9);
    let (dir, rest) = spec.split_once(':').unwrap(); let (track, stems) = rest.split_once(':').unwrap();
    let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
    if !tabp.exists() { eprintln!("{track}: no tables, skipped"); return; }
    let tab = racer_glue::tab::Tab::read(&tabp).unwrap();
    let ground = common::rebuilt(track, &tab);
    let th = terrain_query(&ground);
    let solids = if tab.0.contains_key("solids") && tab.0.contains_key("cw.cfg") { Some(tab.solids()) } else { None };
    let cw_off = false; let (mut wchk, mut wbad) = (0u64, 0u64);
    let cwt = if tab.0.contains_key("cw.cfg") {
        let td = racer_glue::build::TrackData::load(&common::data_root(), track).unwrap();
        let (a0, a) = racer_glue::build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, tab.cfg().monza).unwrap();
        Some((racer_glue::classic::ClassicWalls::new(&a0, &a), racer_glue::classicwall::WallTable::from_tab(&tab)))
    } else { None };
    let (mut cchk, mut cbad2, mut cmoved) = (0u64, 0u64, 0u64);
    let obstacles = racer_glue::obstacles::Obstacles::from_tab(&tab, tab.solids().cfg.carlf, tab.solids().cfg.carw, 0.3);
    let (mut n, mut bad, mut kn, mut kbad, mut worst) = (0u64, 0u64, 0u64, 0u64, [0.0f64; 6]);
    let (mut nrest, mut nwalls, mut nflags) = (0u64, 0u64, [0u64; 4]);
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin"));
        if !tp.exists() { eprintln!("{stem}: not there, skipped"); continue; }
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
        let mut pending: Option<(Body, usize, [f64; 3])> = None;
        for (fi, f) in frames.iter().enumerate() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            let Some(&i) = idx.get("gl.nwb") else { continue };
            let m = tab_mass(&idx, f);
            if f.vals[i] as usize == 1 {
                let wb = rows(f, &idx, "gl.wb"); assert_eq!(wb.len() % W, 0);
                let wb = &wb[..W];
                if let Some((mut pb, pf, pmoved)) = pending.take() { if pf + 1 == fi {
                    if let Some(&ik) = idx.get("gl.nwk") { for r in rows(f, &idx, "gl.wk").chunks_exact(28).take((f.vals[ik] as usize).min(8)) { kick(&mut pb, [r[0], r[1], r[2]], r[3]); } }
                    let d = pb.p.iter().zip(&wb[0..3]).chain(pb.v.iter().zip(&wb[3..6])).map(|(a, c)| (a - c).abs()).fold(0.0, f64::max);
                    cchk += 1; if d > 1e-9 { cbad2 += 1; if cbad2 < 4 { eprintln!("{stem} frame {fi}: post-step clamp: body differs by {d} (p {:?} v {:?} vs julia {:?}; moved {:?}; gl.nob {} gl.nwc {})", pb.p, pb.v, &wb[0..6], pmoved, idx.get("gl.nob").map_or(-1.0, |&i| f.vals[i]), idx.get("gl.nwc").map_or(-1.0, |&i| f.vals[i])); } }
                } }
                let mut b = body_from(&wb[0..30], &wb[30..34], &wb[34..38], m);
                let was_rest = b.rest; let gdt = wb[38]; let nw = wb[39] as usize;
                let walls: Vec<WallPlane> = (0..nw.min(8)).map(|k| { let q = &wb[40 + 7 * k..47 + 7 * k]; WallPlane { p0: [q[0], q[1], q[2]], n: [q[3], q[4], q[5]], soft: q[6] != 0.0 } }).collect();
                if let (Some(sol), true) = (&solids, nw <= 8) {
                    let cw = rows(f, &idx, "gl.cw"); let ncw = idx.get("gl.ncw").map_or(0, |&i| (f.vals[i] as usize).min(16));
                    let gx = b.p[0]; let gz = -b.p[2];
                    let rec = cw.chunks_exact(25).take(ncw).find(|r| r[0].to_bits() == gx.to_bits() && r[1].to_bits() == gz.to_bits());
                    if let Some(r) = rec.or(if cw_off { None } else { Some(&[][..]) }).filter(|r| !r.is_empty()) {
                        let g = racer_glue::classicwall::Gaps { lat: r[7], lo: r[8], hi: r[9], glo: r[10], ghi: r[11], gx: r[12], gz: r[13], nlo: (r[14], r[15]), nhi: (r[16], r[17]), gend: r[18], nend: (r[19], r[20]) };
                        let mine = wreck_walls(b.p, r[2], Some(&g), sol);
                        wchk += 1;
                        let ok = mine.len() == walls.len() && mine.iter().zip(&walls).all(|(a, c)| a.soft == c.soft && a.p0.iter().chain(a.n.iter()).zip(c.p0.iter().chain(c.n.iter())).all(|(x, y)| (x - y).abs() < 1e-9));
                        if !ok { wbad += 1; if wbad < 4 { eprintln!("{stem} frame {fi}: walls {} vs julia {}", mine.len(), walls.len()); } }
                    }
                }
                let pl = &wb[96..101]; let plane = Plane { x0: pl[0], z0: pl[1], h0: pl[2], gx: pl[3], gz: pl[4] };
                let post = &wb[101..148];
                let g = GroundRef::Terrain(Terrain { h: &th, plane });
                step(&mut b, gdt, &g, &walls);
                if let (Some((frame, table)), true) = (&cwt, nw <= 8) {
                    let cw = rows(f, &idx, "gl.cw"); let ncw = idx.get("gl.ncw").map_or(0, |&i| (f.vals[i] as usize).min(16));
                    let gx = wb[0]; let gz = -wb[2];
                    if let Some(r) = cw.chunks_exact(25).take(ncw).find(|r| r[0].to_bits() == gx.to_bits() && r[1].to_bits() == gz.to_bits()) {
                        let sc = tab.solids();
                        let phys = racer_glue::classicwall::ClassicWallsPhys { frame, table, carlf: sc.cfg.carlf, carw: sc.cfg.carw };
                        let mut st = racer_glue::classicwall::CwState { last: (r[21], r[22]), prev: r[23], hint: r[24] as i64 };
                        let w = writeback(&b); let p0 = b.p;
                        let mut b3 = b.clone();
                        let ob = idx.get("gl.nob").map_or(0, |&i| (f.vals[i] as usize).min(8)); let obr = rows(f, &idx, "gl.ob");
                        let mut oprev = if ob > 0 { (obr[6], obr[7]) } else { (f64::NAN, f64::NAN) };
                        let obs = obstacles.as_ref().filter(|_| ob > 0).map(|o| (o, &mut oprev));
                        clamp_body(&mut b3, &w, &mut st, &phys, obs);
                        if b3.p != p0 { cmoved += 1; }
                        pending = Some((b3.clone(), fi, [b3.p[0] - p0[0], b3.p[1] - p0[1], b3.p[2] - p0[2]]));
                    }
                }
                n += 1; nwalls += (nw > 0) as u64;
                let d = compare(&b, post);
                let extra_ok = (b.still - post[30]).abs() < tol && (b.rest as u8 as f64 == post[31]) && (was_rest || (b.contacts as f64 == post[33] && (b.wall_peak - post[35]).abs() < tol * 1e3
                    && b.gnd_v.iter().zip(&post[39..43]).all(|(a, c)| (a - c).abs() < tol * 10.0) && b.inv_f.iter().zip(&post[43..47]).all(|(a, c)| (a - c).abs() < tol * 1e4)));
                for k in 0..6 { worst[k] = worst[k].max(d[k]); }
                if b.rest && !was_rest { nrest += 1; } if b.gnd_v.iter().any(|x| *x > 0.0) { nflags[0] += 1; } if b.contacts > 0 { nflags[1] += 1; } if b.wall_peak > 0.0 { nflags[2] += 1; }
                if d.iter().any(|x| !(*x <= tol)) || !extra_ok {
                    bad += 1; if bad <= 6 { eprintln!("{stem} frame {fi}: diffs {d:?} extra_ok {extra_ok} (contacts {} julia {}, walls {nw}, rest {})", b.contacts, post[33], b.rest); }
                }
            }
            if let Some(&ik) = idx.get("gl.nwk") {
                let nk = (f.vals[ik] as usize).min(8); let wk = rows(f, &idx, "gl.wk");
                for r in wk.chunks_exact(28).take(nk) {
                    let mut b = Body::new(Geometry::new(m));
                    b.v = [r[4], r[5], r[6]]; b.w = [r[7], r[8], r[9]];
                    for c in 0..3 { for rr in 0..3 { b.r[c][rr] = r[10 + 3 * c + rr]; } }
                    b.rest = r[19] != 0.0; b.still = 7.0;
                    kick(&mut b, [r[0], r[1], r[2]], r[3]);
                    kn += 1;
                    let ok = b.v.iter().chain(b.w.iter()).zip(&r[20..26]).all(|(a, c)| a.to_bits() == c.to_bits()) && !b.rest && b.still == 0.0 && r[26] == 0.0 && r[27] == 0.0;
                    if !ok { kbad += 1; if kbad < 4 { eprintln!("{stem}: kick got {:?} {:?}, julia {:?}", b.v, b.w, &r[20..26]); } }
                }
            }
        }
    }
    eprintln!("WRECK body: {n} frames ({nwalls} with walls, {nrest} coming to rest, {} with a tyre strike, {} touching, {} on a wall), worst diffs p/v/R/w/spin/angle {worst:?}, {bad} mismatches; kicks {kn}, {kbad} mismatches; walls rebuilt on {wchk} frames, {wbad} mismatches; post-step clamp {cchk} frames ({cmoved} moved the body), {cbad2} mismatches", nflags[0], nflags[1], nflags[2]);
    assert!(bad == 0 && kbad == 0 && wbad == 0 && cbad2 == 0);
}
fn tab_mass(idx: &HashMap<String, usize>, f: &trace::Frame) -> f64 { idx.get("gl.wmass").map(|&i| f.vals[i]).unwrap_or(584.0) }
