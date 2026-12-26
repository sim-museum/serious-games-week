// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_ai::{cfg::Cfg, pitframe::PitFrame};
use racer_glue::barrier::*;
use racer_glue::tab::Tab;
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }
const W: usize = 13;

#[test]
fn barrier_clamp_matches_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_BARRIER").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:watglen=bc_watglen".into());
    let (dir, items) = spec.split_once(':').unwrap();
    let (mut n, mut bad, mut moved) = (0u64, 0u64, 0u64); let mut by = [0u64; 6];
    for item in items.split(',') {
        let (track, stem) = item.split_once('=').unwrap();
        let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab")); let tp = Path::new(dir).join(format!("{stem}.bin")); let cp = Path::new(dir).join(format!("{stem}.cfg.json.pit.json"));
        if !(tabp.exists() && tp.exists() && cp.exists()) { eprintln!("{track}: inputs not there, skipped"); continue; }
        let s = Tab::read(&tabp).unwrap().solids();
        let pf = PitFrame::from_cfg(&Cfg::load(&cp).unwrap()).expect("no pit frame in the dump");
        let tworld = |s: f64, d: f64| pf.tworld(s, d);
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None; let mut shown = 0;
        let mut st = BarrierClamp::default();
        for f in frames.iter() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            let Some(&i) = idx.get("gl.nbc") else { continue };
            let nrec = (f.vals[i] as usize).min(24);
            let mut v = Vec::new();
            for j in 0.. { let Some(&i0) = idx.get(&format!("gl.bc.{j}_1")) else { break }; let m = (1..).take_while(|k| idx.contains_key(&format!("gl.bc.{j}_{k}"))).count(); v.extend_from_slice(&f.vals[i0..i0 + m]); }
            for r in v.chunks_exact(W).take(nrec) {
                let car = r[0] as usize;
                let mut c = ClampCar { s: r[1], d: r[2], dv: r[3], yaw: r[4], lo: r[5], hi: r[6], in_pit: r[7] != 0.0 };
                if r[8].is_nan() { st.prev.remove(&car); } else { st.prev.insert(car, r[8]); }
                let br = st.step(car, &mut c, false, &s, &tworld, &|_, _, _| None);
                let pv = st.prev.get(&car).copied().unwrap_or(f64::NAN);
                n += 1; by[br as usize] += 1; if br.moved() { moved += 1; }
                let ok = (br as u8 as f64) == r[9] && same(c.d, r[10]) && same(c.dv, r[11]) && same(pv, r[12]);
                if !ok { bad += 1; if shown < 8 { shown += 1; eprintln!("{track}: car {car} s {:.1}: got branch {:?} d {} dv {} prev {}; julia branch {} d {} dv {} prev {}", r[1], br, c.d, c.dv, pv, r[9], r[10], r[11], r[12]); } }
            }
        }
    }
    eprintln!("BARRIER CLAMP: {n} decisions ({} clear, {} never clear, {} eased, {} blocked, {} bisected), {bad} mismatches", by[1], by[2], by[3], by[4], by[5]);
    let _ = moved;
    assert_eq!(bad, 0);
}
