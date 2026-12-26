// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::trk_alt;
use racer_glue::{ground::*, tab::Tab};
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }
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
struct Tot { frames: u64, gp: u64, gp_guard: u64, gp_off: u64, ga: u64, ga_off: u64, mu: u64, mu_grass: u64, bad: u64, resync: u64 }

#[test]
fn ground_matches_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GROUND_TRACES").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:s2m=monza,s2w=watglen".into());
    let (dir, items) = spec.split_once(':').unwrap();
    let mut t = Tot::default();
    for item in items.split(',') {
        let (stem, track) = item.split_once('=').unwrap();
        let (tp, tabp) = (Path::new(dir).join(format!("{stem}.bin")), Path::new(dir).join(format!("tabs_{track}/ground.tab")));
        if !tp.exists() || !tabp.exists() { eprintln!("{stem}: no trace or tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap();
        let g = if std::env::var("RACER_GROUND_DUMPED").is_ok() { tab.ground(trk_alt(track)) } else { common::rebuilt(track, &tab) };
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
        let (mut shown, before) = (0, t.bad);
        let mut carried: Option<PlayerGround> = None;
        let mut closed_bad = 0u64;
        for (fi, f) in frames.iter().enumerate() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            let Some(&ig) = idx.get("gl.ngp") else { continue };
            t.frames += 1;
            let mut miss = |what: String, t: &mut Tot| { t.bad += 1; if shown < 12 { shown += 1; eprintln!("{stem} frame {fi}: {what}"); } };
            let ngp = (f.vals[ig] as usize).min(64);
            let gp = vec_of(f, &idx, "gl.gp");
            for s in 0..ngp {
                let v = &gp[s * 10..(s + 1) * 10];
                let pre = PlayerGround { last_z: v[4], on_track: v[5] != 0.0, player_g: v[3], hdg: v[2], guard_hits: 0 };
                let mut st = pre;
                let r = g.groundz_phys(&mut st, v[0], v[1]);
                t.gp += 1; if st.guard_hits > 0 { t.gp_guard += 1; } if r.is_nan() { t.gp_off += 1; }
                if !(same(r as f64, v[6]) && same(st.player_g, v[7]) && same(st.last_z, v[8]) && st.on_track == (v[9] != 0.0)) {
                    miss(format!("gp {s} ({}, {}): {} / {} / {} / {} vs {:?}", v[0], v[1], r, st.player_g, st.last_z, st.on_track, &v[6..10]), &mut t);
                }
                let mut c = carried.unwrap_or(pre); c.hdg = v[2];
                if !(same(c.player_g, v[3]) && same(c.last_z, v[4]) && c.on_track == (v[5] != 0.0)) { t.resync += 1; c = pre; }
                let r2 = g.groundz_phys(&mut c, v[0], v[1]);
                if !(same(r2 as f64, v[6]) && same(c.player_g, v[7])) { closed_bad += 1; }
                carried = Some(c);
            }
            let nga = (f.vals[idx["gl.nga"]] as usize).div_ceil(3).min(100);
            let ga = vec_of(f, &idx, "gl.ga");
            for s in 0..nga {
                let v = &ga[s * 3..(s + 1) * 3];
                let r = g.groundz_ai(v[0], v[1]);
                t.ga += 1; if r.is_nan() { t.ga_off += 1; }
                if !same(r as f64, v[2]) { miss(format!("ga {s} ({}, {}): {} vs {}", v[0], v[1], r, v[2]), &mut t); }
            }
            let nmu = f.vals[idx["gl.nmu"]] as usize;
            let mu = vec_of(f, &idx, "gl.mu");
            for s in 0..nmu {
                let v = &mu[s * 7..(s + 1) * 7];
                let r = g.wheel_mu(v[0], v[1], v[2], v[3], v[4], v[5]);
                t.mu += 1; if r != 1.0 { t.mu_grass += 1; }
                if !same(r, v[6]) { miss(format!("mu {s}: {} vs {}", r, v[6]), &mut t); }
            }
        }
        eprintln!("{stem} ({track}): {} frames, {} mismatches; closed-loop player ground differs {closed_bad}", frames.len(), t.bad - before);
    }
    eprintln!("TOTAL: {} frames; player ground {} calls ({} step-guard holds, {} off the HAT, {} state resyncs), AI ground {} samples ({} off), wheel_mu {} calls ({} not 1.0); {} mismatches",
              t.frames, t.gp, t.gp_guard, t.gp_off, t.resync, t.ga, t.ga_off, t.mu, t.mu_grass, t.bad);
    assert_eq!(t.bad, 0);
    assert!(t.frames > 0, "no traced frames with a ground record");
}
