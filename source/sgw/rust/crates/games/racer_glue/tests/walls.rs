// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::tab::Tab;
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }
const W: usize = 54;
const WSC: usize = 44;

#[derive(Default)]
struct Tot { n: u64, hits: u64, rail: u64, crash: u64, bad: u64, soft: u64, bad_built: u64, hook_diff: u64 }

fn check(s: &racer_glue::walls::Solids, cw: Option<&racer_glue::classic::ClassicWalls>, r: &[f64], t: &mut Tot, what: &str, shown: &mut u32) {
    let rails: Vec<(usize, (f64, f64, f64, f64))> = (0..(r[23] as usize).min(6)).map(|i| { let q = &r[24 + 5 * i..29 + 5 * i]; (q[0] as usize, (q[1], q[2], q[3], q[4])) }).collect();
    let hook = |k: usize| rails.iter().find(|(kk, _)| *kk == k + 1).map(|x| x.1);
    let o = s.solid_hit(r[0], r[1], r[2], r[3], (r[4], r[5]), r[6] != 0.0, &hook);
    t.n += 1;
    if let Some(cw) = cw {
        let o2 = s.solid_hit(r[0], r[1], r[2], r[3], (r[4], r[5]), r[6] != 0.0, &cw.rail_hook(s, r[0], r[1]));
        let same_o = match (&o, &o2) { (None, None) => true, (Some(a), Some(b)) => a.iter().zip(b).all(|(x, y)| same(*x, *y)), _ => false };
        if !same_o { t.hook_diff += 1; if *shown < 10 { *shown += 1; eprintln!("{what}: built rail hook {:?} vs traced hook {:?}", o2, o); } }
        for (k, info) in &rails {
            if let Some(b) = cw.rail_hook(s, r[0], r[1])(k - 1) { if !(same(b.0, info.0) && same(b.1, info.1) && same(b.2, info.2) && same(b.3, info.3)) { t.bad_built += 1; if *shown < 10 { *shown += 1; eprintln!("{what}: rail {k}: built {:?} vs traced {:?}", b, info); } } } else { t.bad_built += 1; }
        }
    }
    let ok = match (&o, r[7] != 0.0) {
        (None, false) => true,
        (Some(h), true) => {
            t.hits += 1; if !rails.is_empty() { t.rail += 1; }
            let hk = s.nearest(r[0], r[1], r[2]).map(|k| k + 1).unwrap_or(0) as f64;
            let (ho, cl, crash) = s.ai_hit_scale(*h);
            if crash { t.crash += 1; } if s.solids[hk as usize - 1].soft { t.soft += 1; }
            h.iter().zip(&r[8..14]).all(|(a, b)| same(*a, *b)) && same(hk, r[14]) && ho.iter().zip(&r[15..21]).all(|(a, b)| same(*a, *b)) && same(cl, r[21]) && (crash as u8 as f64) == r[22]
        }
        _ => false,
    };
    if !ok { t.bad += 1; if *shown < 10 { *shown += 1; eprintln!("{what}: {:?} vs {:?}", o, &r[7..23]); } }
}

#[test]
fn walls_match_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_WALLS").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza=x_monza,watglen=x_watglen".into());
    let (dir, items) = spec.split_once(':').unwrap();
    let mut t = Tot::default(); let mut shown = 0;
    for item in items.split(',') {
        let (track, stem) = item.split_once('=').map(|(a, b)| (a, Some(b))).unwrap_or((item, None));
        let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
        if !tabp.exists() { eprintln!("{track}: no tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap();
        if !tab.0.contains_key("solids") { eprintln!("{track}: no solids in the dump, skipped"); continue; }
        let s = tab.solids();
        let cw = { let td = racer_glue::build::TrackData::load(&common::data_root(), track).ok();
            td.and_then(|td| racer_glue::build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, tab.cfg().monza).ok()).map(|(a0, a)| racer_glue::classic::ClassicWalls::new(&a0, &a)) };
        let wp = Path::new(dir).join(format!("sweep_{track}.bin.walls"));
        if wp.exists() {
            let d = std::fs::read(&wp).unwrap();
            let v: Vec<f64> = d.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
            let before = (t.n, t.bad, t.hits, t.rail);
            for r in v.chunks_exact(W) { check(&s, cw.as_ref(), r, &mut t, &format!("{track} sweep"), &mut shown); }
            eprintln!("{track} sweep: {} queries, {} hits ({} with a Classic rail normal), {} mismatches (solids {}, rail block {}..{})", t.n - before.0, t.hits - before.2, t.rail - before.3, t.bad - before.1, s.solids.len(), s.rail_lo, s.rail_hi);
        }
        if let Some(stem) = stem {
            let tp = Path::new(dir).join(format!("{stem}.bin"));
            if !tp.exists() { continue; }
            let frames = trace::read(&tp).unwrap();
            let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None; let before = (t.n, t.bad, t.hits);
            for f in frames.iter() {
                if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
                let Some(&i) = idx.get("gl.nsh") else { continue };
                let n = (f.vals[i] as usize).min(24);
                let mut v = Vec::new();
                for j in 0.. { let Some(&i0) = idx.get(&format!("gl.sh.{j}_1")) else { break }; let m = (1..).take_while(|k| idx.contains_key(&format!("gl.sh.{j}_{k}"))).count(); v.extend_from_slice(&f.vals[i0..i0 + m]); }
                for r in v.chunks_exact(W).take(n) { check(&s, cw.as_ref(), r, &mut t, &format!("{track} {stem}"), &mut shown); }
            }
            eprintln!("{track} {stem}: {} traced solid_hit calls, {} hits, {} mismatches", t.n - before.0, t.hits - before.2, t.bad - before.1);
        }
    }
    let _ = &mut t;
    eprintln!("BUILT CLASSIC RAIL FRAME: {} rail answers differ from the traced ones, {} solid_hit results differ", t.bad_built, t.hook_diff);
    assert_eq!(t.bad_built + t.hook_diff, 0);
    eprintln!("WALLS TOTAL: {} calls, {} hits ({} with a rail normal, {} soft, {} crashes), {} mismatches", t.n, t.hits, t.rail, t.soft, t.crash, t.bad);
    assert_eq!(t.bad, 0);
}
