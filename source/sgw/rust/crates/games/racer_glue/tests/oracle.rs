// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::{contact, ledger};
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn bits(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

fn vec_of(f: &trace::Frame, idx: &HashMap<String, usize>, name: &str) -> Vec<f64> {
    let mut o = Vec::new();
    for j in 0.. {
        let Some(&i0) = idx.get(&format!("{name}.{j}_1")) else { break };
        let n = (1..).take_while(|k| idx.contains_key(&format!("{name}.{j}_{k}"))).count();
        o.extend_from_slice(&f.vals[i0..i0 + n]);
    }
    o
}

#[derive(Default)]
struct Tot { frames: u64, cc: u64, cc_hit: u64, pairs: u64, pair_contact: u64, ev: [u64; 4], abs_cmp: u64, bad: u64, cleared: u64, limp: u64, crash: u64 }

#[test]
fn glue_matches_julia() {
    let spec = std::env::var("RACER_GLUE_TRACES").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:g2,g3,g4".into());
    let (dir, stems) = spec.split_once(':').unwrap();
    let mut t = Tot::default();
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin"));
        if !tp.exists() { eprintln!("{stem}: no trace, skipped"); continue; }
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
        let mut led = ledger::Ledger::default(); let mut shown = 0;
        let before = t.bad;
        for (fi, f) in frames.iter().enumerate() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            let g = |n: &str| f.vals[idx[n]];
            let Some(&ci) = idx.get("gl.ncc") else { continue };
            t.frames += 1;
            let cfg = ledger::Cfg { abs_on: g("gl.cfg.abs_on") != 0.0, onset: g("gl.cfg.onset"), limp_ms: g("gl.cfg.limp_ms"), hit_out_ms: g("gl.cfg.hit_out_ms") };
            let mut miss = |what: String, t: &mut Tot| { t.bad += 1; if shown < 12 { shown += 1; eprintln!("{stem} frame {fi}: {what}"); } };
            let ncc = f.vals[ci] as usize; let ccv = vec_of(f, &idx, "gl.cc");
            for s in 0..ncc {
                let v = &ccv[s * 22..(s + 1) * 22];
                let r = contact::car_contact_impulse(v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13] != 0.0);
                t.cc += 1;
                let got = v[14] != 0.0;
                match (&r, got) {
                    (None, false) => {}
                    (Some(o), true) => { t.cc_hit += 1; if !o.iter().zip(&v[15..22]).all(|(a, b)| bits(*a, *b)) { miss(format!("cc {s}: {:?} vs {:?}", o, &v[15..22]), &mut t); } }
                    _ => miss(format!("cc {s}: got {} vs port {:?}", got, r), &mut t),
                }
            }
            let npr = f.vals[idx["gl.npr"]] as usize;
            if npr > 0 {
                let prv = vec_of(f, &idx, "gl.pr");
                for s in 0..npr {
                    let v = &prv[s * 14..(s + 1) * 14];
                    let o = contact::ai_pair((v[2], v[3], v[4], v[5]), (v[6], v[7], v[8], v[9]));
                    t.pairs += 1; if o.state == 2 { t.pair_contact += 1; }
                    if !(bits(o.cd, v[10]) && o.state as f64 == v[11] && bits(o.vrel, v[12]) && bits(o.imp, v[13])) { miss(format!("pair {s}: {:?} vs {:?}", o, &v[10..14]), &mut t); }
                }
            }
            let nev = f.vals[idx["gl.nev"]] as usize;
            if nev > 0 {
                let evv = vec_of(f, &idx, "gl.ev");
                for s in 0..nev {
                    let v = &evv[s * 10..(s + 1) * 10];
                    let (kind, clock, i, elig) = (v[0] as usize, v[1], v[2] as i64, v[6] != 0.0);
                    let o = match kind {
                        1 => led.dmg_add(&cfg, clock, i, v[3] as i64, v[4], elig),
                        2 => led.solid_hit(&cfg, i, v[3], elig),
                        3 => led.dmg_at(i, v[3]),
                        _ => { miss(format!("ev {s}: unknown kind {kind}"), &mut t); continue }
                    };
                    t.ev[kind] += 1; if o.flag == 1 { t.limp += 1; } if o.flag == 2 { t.crash += 1; }
                    if !(bits(o.sum, v[7]) && o.hits as f64 == v[8] && o.flag as f64 == v[9]) { miss(format!("ev {s} kind {kind}: {:?} vs {:?}", o, &v[7..10]), &mut t); }
                }
            }
            if let Some(&a0) = idx.get("gl.abs_1") {
                let h0 = idx["gl.hits_1"]; let n = (0..).take_while(|k| idx.contains_key(&format!("gl.abs_{}", k + 1))).count();
                for k in 0..n {
                    let (sum, hits) = (f.vals[a0 + k], f.vals[h0 + k]);
                    let mine = led.abs.get(&(k as i64 + 1)).copied();
                    if hits == 0.0 && mine.is_some() { led.clear(k as i64 + 1); t.cleared += 1; continue; }
                    t.abs_cmp += 1;
                    let (ms, mh) = mine.unwrap_or((0.0, 0));
                    if !(bits(ms, sum) && mh as f64 == hits) { miss(format!("ledger car {}: {:?} vs ({sum}, {hits})", k + 1, (ms, mh)), &mut t); }
                }
            }
        }
        eprintln!("{stem}: {} frames, {} mismatches so far {}", frames.len(), t.bad, t.bad - before);
    }
    eprintln!("TOTAL: {} frames, {} impulse calls ({} hit), {} pairs ({} contacts), ledger calls {:?} (limps {}, crash-outs {}), {} ledger values compared ({} clears), {} mismatches",
              t.frames, t.cc, t.cc_hit, t.pairs, t.pair_contact, &t.ev[1..], t.limp, t.crash, t.abs_cmp, t.cleared, t.bad);
    assert_eq!(t.bad, 0);
    assert!(t.frames > 0, "no traced frames with a gl record");
}
