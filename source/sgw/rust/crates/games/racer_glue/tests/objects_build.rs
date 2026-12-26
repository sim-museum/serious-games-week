// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::{build, objects::*, solids_build, tab::Tab};
use std::path::Path;

#[test]
fn objects_rebuilt_match_the_dump() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GLUE_DUMPS").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:tabs5_monza=monza,tabs5_watglen=watglen".into());
    let (dir, list) = spec.split_once(':').unwrap();
    let mut bad_total = 0usize;
    for item in list.split(',') {
        let (tabdir, track) = item.split_once('=').unwrap();
        let tabp = Path::new(dir).join(tabdir).join("ground.tab");
        if !tabp.exists() { eprintln!("{track}: no dump, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap(); let cfg = tab.cfg();
        let td = build::TrackData::load(&common::data_root(), track).unwrap();
        let (aligned0, aligned) = build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, cfg.monza).unwrap(); let _ = aligned0;
        let g = common::rebuilt(track, &tab);
        let t0 = build::terrain0(&td.mesh, &td.bandtag, cfg.monza);
        let rh = build::road_hat(&td.mesh, cfg.monza);
        let is0 = rh.is_none(); let roadhat = rh.as_ref().unwrap_or(&t0);
        let curved = build::curved_mesh(&td.mesh, &td.bandtag, cfg.monza, &aligned);
        let (mut zlo, mut zhi) = (f32::INFINITY, f32::NEG_INFINITY);
        for t in &curved { for p in &t.p { zlo = zlo.min(p[2]); zhi = zhi.max(p[2]); } }
        let files = Files::open(&common::data_root().join(track)).unwrap();
        let o = Objects::load(&files, &td.tdo, Flags::for_dir(track), &g, &aligned, (zlo, zhi));
        let rules = Rules { o: &o, g: &g, roadhat_is_terrain0: is0, roadhat };
        let names: Vec<String> = std::fs::read_to_string(tabdir_path(dir, tabdir, "ground.names")).unwrap().lines().map(String::from).collect();
        let rows = tab.v("dbg.inst");
        let n = rows.len() / 16;
        let mine: Vec<&str> = o.insts.iter().map(|i| i.name.as_str()).collect();
        eprintln!("{track}: {} instances, julia {}; names equal {}", o.insts.len(), n, mine.iter().zip(&names).all(|(a, b)| a == b) && mine.len() == n);
        let mut bi = 0;
        for (k, i) in o.insts.iter().enumerate().take(n) {
            let r = &rows[16 * k..16 * k + 16];
            let mine = [i.x, i.y, i.z, i.yaw, i.pitch, i.roll, i.scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, i.node as f64];
            if [0usize, 1, 2, 3, 4, 5, 6, 15].iter().any(|&q| mine[q].to_bits() != r[q].to_bits() && !(mine[q] == r[q])) { bi += 1; if bi < 6 { eprintln!("  placement differs: #{k} {} mine {:?} julia {:?}", i.name, &mine[..7], &r[..7]); } }
        }
        eprintln!("{track}: placements differ {bi}");
        bad_total += bi;
        let (mut bk, mut bp, mut bx, mut nkeep) = (0, 0, 0, 0);
        for (k, i) in o.insts.iter().enumerate().take(n) {
            let r = &rows[16 * k..16 * k + 16];
            let keep = rules.objkeep(i); if keep { nkeep += 1; }
            if keep != (r[7] != 0.0) { bk += 1; eprintln!("  keep differs: #{k} {} (julia {})", i.name, r[7]); }
            let pl = o.ploz(&g, &aligned, i);
            if (pl as f64).to_bits() != r[8].to_bits() { bp += 1; if bp < 14 { eprintln!("  ploz differs: #{k} {} z {} mine {pl} julia {} ground {}", i.name, i.z, r[8], groundz(&g, i.x, i.y)); } }
            if let Some(m) = o.mesh.get(&i.name) {
                let want = [r[9], r[10], r[11], r[12], r[13], r[14]]; let got = [m.lxmn, m.lxmx, m.lzmn, m.lzmx, m.ymn, m.ymx].map(|v| v as f64);
                if want.iter().zip(&got).any(|(a, b)| a.to_bits() != b.to_bits()) { bx += 1; if bx < 6 { eprintln!("  extents differ: #{k} {} mine {got:?} julia {want:?}", i.name); } }
            } else if !r[9].is_nan() { bx += 1; eprintln!("  no mesh but julia has one: #{k} {}", i.name); }
        }
        eprintln!("{track}: kept {nkeep}; keep flags differ {bk}, ploz differ {bp}, extents differ {bx}");
        let om = tab.v("dbg.objm"); let (mut mm, mut mc) = (0, 0);
        let kept: Vec<usize> = (0..o.insts.len()).filter(|&k| rules.objkeep(&o.insts[k])).collect();
        for (q, &k) in kept.iter().enumerate() {
            if q >= om.len() / 17 { break; }
            let i = &o.insts[k]; let m = o.matrix(o.ploz(&g, &aligned, i), i);
            let w = &om[17 * q + 1..17 * q + 17];
            mc += 1;
            if (0..4).any(|c| (0..4).any(|r| (m[r][c] as f64).to_bits() != w[4 * c + r].to_bits())) { mm += 1; if mm < 4 { eprintln!("  matrix differs: #{k} {} mine {:?} julia {:?}", i.name, m, w); } }
        }
        eprintln!("{track}: matrices compared {mc}, differ {mm} (foliage objects are set down after the build, so some differ by design)");
        let drawn = o.drawn(&rules, &aligned, &files);
        let og = o.objground(&drawn); let want_og = tab.tris("objground");
        let n_og = match (&og, &want_og) { (Some(a), Some(b)) => { let nd = a.tris.iter().zip(&b.tris).filter(|(x, y)| x != y).count() + a.tris.len().abs_diff(b.tris.len()); eprintln!("{track}: object ground {} tris (julia {}), {} differ", a.tris.len(), b.tris.len(), nd); nd } (None, None) => 0, _ => { eprintln!("{track}: object ground presence differs"); 1 } };
        bad_total += n_og;
        let mm2 = drawn.iter().zip(om.chunks_exact(17)).filter(|(d, w)| { let m = &d.m; (0..4).any(|c| (0..4).any(|r| (m[r][c] as f64).to_bits() != w[1 + 4 * c + r].to_bits())) }).count();
        eprintln!("{track}: final matrices (after the foliage pass) differ {mm2} of {}", drawn.len());
        bad_total += mm2;
        let b = solids_build::build_solids(&rules);
        let s = tab.solids(); let nobj = s.rail_lo - 1;
        eprintln!("{track}: object solids {} (julia {})", b.solids.len(), nobj);
        let mut bs = 0;
        for k in 0..nobj.max(b.solids.len()) {
            let (w, g2) = (s.solids.get(k), b.solids.get(k));
            let same = match (w, g2) { (Some(w), Some(g2)) => w.x.to_bits() == g2.x.to_bits() && w.z.to_bits() == g2.z.to_bits() && w.r.to_bits() == g2.r.to_bits() && w.soft == g2.soft && s.boxes[k].map(|q| [q.0.to_bits(), q.1.to_bits(), q.2.to_bits()]) == b.boxes[k].map(|q| [q.0.to_bits(), q.1.to_bits(), q.2.to_bits()]), _ => false };
            if !same { bs += 1; if bs < 12 { eprintln!("  solid #{k} differs: mine {:?} {:?} {:?} julia {:?} {:?}", b.names.get(k), g2, b.boxes.get(k), w, s.boxes.get(k)); } }
        }
        eprintln!("{track}: solids differ {bs}");
        bad_total += bk + bp + bx + bs;
    }
    assert_eq!(bad_total, 0);
}
fn tabdir_path(dir: &str, tabdir: &str, f: &str) -> std::path::PathBuf { Path::new(dir).join(tabdir).join(f) }

#[test]
fn wall_table_rebuilt_matches_the_dump() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GLUE_DUMPS").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:tabs5_monza=monza,tabs5_watglen=watglen".into());
    let (dir, list) = spec.split_once(':').unwrap();
    let mut bad_total = 0usize;
    for item in list.split(',') {
        let (tabdir, track) = item.split_once('=').unwrap();
        let tabp = Path::new(dir).join(tabdir).join("ground.tab");
        if !tabp.exists() || !Tab::read(&tabp).map(|t| t.0.contains_key("cw.cfg")).unwrap_or(false) { eprintln!("{track}: no wall table in the dump, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap(); let cfg = tab.cfg();
        let td = build::TrackData::load(&common::data_root(), track).unwrap();
        let (a0, a) = build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, cfg.monza).unwrap();
        let frame = racer_glue::classic::ClassicWalls::new(&a0, &a);
        let curved = build::curved_mesh(&td.mesh, &td.bandtag, cfg.monza, &a);
        let rh = build::road_hat(&td.mesh, cfg.monza);
        let got = racer_glue::wallbuild::build_wall_table(&td.trk, &frame, &curved, rh.as_ref()).unwrap();
        let want = racer_glue::classicwall::WallTable::from_tab(&tab);
        let mut bad = 0usize; let mut nvals = 0usize;
        for (si, (g, w)) in got.e.iter().zip(&want.e).enumerate() {
            nvals += w.len();
            if g.len() != w.len() { bad += w.len(); continue; }
            for (q, (x, y)) in g.iter().zip(w).enumerate() { if x.to_bits() != y.to_bits() { bad += 1; if bad < 6 { eprintln!("  E differs: section {} idx {q}: mine {x} julia {y}", si + 1); } } }
        }
        let nstrip: usize = got.strips.iter().map(|v| v.len()).sum();
        let sbad = got.strips.iter().zip(&want.strips).map(|(a, b)| a.iter().zip(b).filter(|(x, y)| x.wall != y.wall || x.height.to_bits() != y.height.to_bits() || x.l0.to_bits() != y.l0.to_bits() || x.typ != y.typ).count()).sum::<usize>();
        let lbad = got.seclen.iter().zip(&want.seclen).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        eprintln!("{track}: wall table: {} sections, {nstrip} strips ({sbad} differ), section lengths {lbad} differ, edge table {nvals} values, {bad} differ; ref_sub {} (julia {})", got.strips.len(), got.ref_sub, want.ref_sub);
        bad_total += bad + sbad + lbad;
    }
    assert_eq!(bad_total, 0);
}
