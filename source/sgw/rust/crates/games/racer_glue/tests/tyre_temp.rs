// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::tyre_temp::*;
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn rows(f: &trace::Frame, idx: &HashMap<String, usize>, name: &str) -> Vec<f64> {
    let mut v = Vec::new();
    for j in 0.. { let Some(&i0) = idx.get(&format!("{name}.{j}_1")) else { break }; let m = (1..).take_while(|k| idx.contains_key(&format!("{name}.{j}_{k}"))).count(); v.extend_from_slice(&f.vals[i0..i0 + m]); }
    v
}
fn load(t: &mut TyreTemp, s: &[f64]) {
    for i in 0..4 { for z in 0..3 { t.surf[i][z] = s[3 * i + z]; t.carc[i][z] = s[12 + 3 * i + z]; t.wear[i][z] = s[24 + 3 * i + z]; } }
    t.dist = s[36];
}
#[test]
fn tyre_temps_match_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_TYRE").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:wb4".into());
    let tol: f64 = std::env::var("RACER_TYRE_TOL").ok().and_then(|s| s.parse().ok()).unwrap_or(1e-9);
    let (dir, stems) = spec.split_once(':').unwrap();
    let (mut n, mut bad, mut worst, mut mu_min) = (0u64, 0u64, 0.0f64, 1.0f64);
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin"));
        if !tp.exists() { eprintln!("{stem}: not there, skipped"); continue; }
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
        let mut carried = TyreTemp::new(TyreCfg::default());
        for (fi, f) in frames.iter().enumerate() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            if !idx.contains_key("gl.tt.0_1") { continue; }
            let r = rows(f, &idx, "gl.tt");
            if r.len() < 1 || r[0] == 0.0 { continue; }
            let mut tc = [[0.0; 3]; 4]; for i in 0..4 { tc[i] = [r[1 + 3 * i], r[2 + 3 * i], r[3 + 3 * i]]; }
            let (v, dt, wet) = (r[13], r[14], r[15] as i32);
            let cam: [f64; 4] = [r[16], r[17], r[18], r[19]]; let prs: [f64; 4] = [r[20], r[21], r[22], r[23]];
            let cam = if cam[0].is_nan() { None } else { Some(cam) }; let prs = if prs[0].is_nan() { None } else { Some(prs) };
            let pre = &r[24..61]; let post = &r[61..102];
            let mut t = TyreTemp::new(TyreCfg::default()); load(&mut t, pre);
            t.step(&tc, v, dt, wet, cam, prs);
            let mut d = 0.0f64;
            for i in 0..4 { for z in 0..3 { for (a, b) in [(t.surf[i][z], post[3 * i + z]), (t.carc[i][z], post[12 + 3 * i + z]), (t.wear[i][z], post[24 + 3 * i + z])] { d = d.max((a - b).abs()); } } }
            d = d.max((t.dist - post[36]).abs());
            for i in 0..4 { d = d.max((t.mu[i] - post[37 + i]).abs()); mu_min = mu_min.min(t.mu[i]); }
            if n == 0 { load(&mut carried, pre); }
            carried.step(&tc, v, dt, wet, cam, prs);
            let dc = (0..4).flat_map(|i| (0..3).map(move |z| (i, z))).map(|(i, z)| (carried.carc[i][z] - post[12 + 3 * i + z]).abs().max((carried.surf[i][z] - post[3 * i + z]).abs())).fold(0.0, f64::max);
            n += 1; worst = worst.max(d);
            if !(d <= tol) || !(dc <= 1e-6) { bad += 1; if bad < 6 { eprintln!("{stem} frame {fi}: step diff {d}, carried diff {dc}"); } }
        }
    }
    eprintln!("TYRE TEMP: {n} steps, worst difference {worst:e} (zone temperatures, wear, distance, grip), lowest grip factor {mu_min:.4}, {bad} mismatches");
    assert!(bad == 0);
}
