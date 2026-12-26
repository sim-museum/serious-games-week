// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::walls::*;
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

#[test]
fn bump3d_matches_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_BUMP").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:bs_watglen,bs_monza".into());
    let (dir, stems) = spec.split_once(':').unwrap();
    let (mut n, mut bad, mut kicks) = (0u64, 0u64, [0u64; 4]);
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin"));
        if !tp.exists() { eprintln!("{stem}: not there, skipped"); continue; }
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
        let rows = |f: &trace::Frame, idx: &HashMap<String, usize>, name: &str| -> Vec<f64> {
            let mut v = Vec::new();
            for j in 0.. { let Some(&i0) = idx.get(&format!("{name}.{j}_1")) else { break }; let m = (1..).take_while(|k| idx.contains_key(&format!("{name}.{j}_{k}"))).count(); v.extend_from_slice(&f.vals[i0..i0 + m]); }
            v
        };
        for f in frames.iter() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            let Some(&i) = idx.get("gl.nbm") else { continue };
            if !idx.contains_key("gl.bs.0_1") { continue; }
            let nb = (f.vals[i] as usize).min(32);
            let (bm, bs) = (rows(f, &idx, "gl.bm"), rows(f, &idx, "gl.bs"));
            for (r, t) in bm.chunks_exact(11).zip(bs.chunks_exact(9)).take(nb) {
                let (o, sp) = bump3d(&BumpState { th: r[0], u: r[1], v: r[2], r: t[0], pp: t[1], q: t[2], w: t[3] }, r[3], r[4], r[5], r[6], r[7], r[8]);
                n += 1; for (k, d) in [r[5], r[6], r[7], r[8]].iter().enumerate() { if *d != 0.0 { kicks[k] += 1; } }
                let ok = same(o.u, r[9]) && same(o.v, r[10]) && same(o.r, t[4]) && same(o.pp, t[5]) && same(o.q, t[6]) && same(o.w, t[7]) && same(sp, t[8]);
                if !ok { bad += 1; if bad < 8 { eprintln!("{stem}: got {:?} {sp}; julia u {} v {} rates {:?} speed {}", o, r[9], r[10], &t[4..8], t[8]); } }
            }
        }
    }
    eprintln!("BUMP3D: {n} calls ({} with a yaw kick, {} heave, {} roll, {} pitch), {bad} mismatches", kicks[0], kicks[1], kicks[2], kicks[3]);
    assert!(n == 0 || bad == 0);
}
