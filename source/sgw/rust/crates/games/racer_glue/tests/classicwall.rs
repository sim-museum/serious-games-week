// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::classicwall::*;
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn rows(f: &trace::Frame, idx: &HashMap<String, usize>, name: &str) -> Vec<f64> {
    let mut v = Vec::new();
    for j in 0.. { let Some(&i0) = idx.get(&format!("{name}.{j}_1")) else { break }; let m = (1..).take_while(|k| idx.contains_key(&format!("{name}.{j}_{k}"))).count(); v.extend_from_slice(&f.vals[i0..i0 + m]); }
    v
}
fn same(a: f64, b: f64, tol: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) || (a - b).abs() <= tol || (a.is_infinite() && a == b) }

#[test]
fn classic_walls_match_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_CWALL").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza:wb6".into());
    let (dir, rest) = spec.split_once(':').unwrap(); let (track, stems) = rest.split_once(':').unwrap();
    let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
    if !tabp.exists() { eprintln!("{track}: no tables, skipped"); return; }
    let tab = racer_glue::tab::Tab::read(&tabp).unwrap();
    if !tab.0.contains_key("cw.cfg") { eprintln!("{track}: no wall table in the dump, skipped"); return; }
    let td = racer_glue::build::TrackData::load(&common::data_root(), track).unwrap();
    let (a0, a) = racer_glue::build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, tab.cfg().monza).unwrap();
    let frame = racer_glue::classic::ClassicWalls::new(&a0, &a);
    let table = WallTable::from_tab(&tab); let sc = tab.solids();
    let phys = ClassicWallsPhys { frame: &frame, table: &table, carlf: sc.cfg.carlf, carw: sc.cfg.carw };
    let (mut n, mut bad, mut kinds) = (0u64, 0u64, [0u64; 4]);
    let (mut cn, mut cbad, mut cpush) = (0u64, 0u64, 0u64);
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin"));
        if !tp.exists() { eprintln!("{stem}: not there, skipped"); continue; }
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
        for f in frames.iter() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            let Some(&i) = idx.get("gl.ncw") else { continue };
            let k = (f.vals[i] as usize).min(16);
            for r in rows(f, &idx, "gl.cw").chunks_exact(25).take(k) {
                let mut st = CwState { last: (r[3], r[4]), prev: r[5], hint: r[6] as i64 };
                let g = phys.gaps(&mut st, r[0], r[1], r[2]);
                let got = [g.lat, g.lo, g.hi, g.glo, g.ghi, g.gx, g.gz, g.nlo.0, g.nlo.1, g.nhi.0, g.nhi.1, g.gend, g.nend.0, g.nend.1];
                n += 1;
                if g.gend.is_finite() { kinds[0] += 1; } if g.glo < 0.0 || g.ghi < 0.0 { kinds[1] += 1; } if g.nlo != (g.gx, g.gz) { kinds[2] += 1; } if g.lat < g.lo || g.lat > g.hi { kinds[3] += 1; }
                let ok = got.iter().zip(&r[7..21]).all(|(a, b)| same(*a, *b, 1e-12)) && same(st.last.0, r[21], 0.0) && same(st.last.1, r[22], 0.0) && same(st.prev, r[23], 0.0) && st.hint as f64 == r[24];
                if !ok { bad += 1; if bad < 6 { eprintln!("{stem}: gaps got {got:?} {:?}, julia {:?} {:?}", st, &r[7..21], &r[21..25]); } }
            }
            let Some(&ic) = idx.get("gl.nwc") else { continue };
            let k = (f.vals[ic] as usize).min(8);
            for r in rows(f, &idx, "gl.wc").chunks_exact(20).take(k) {
                let mut st = CwState { last: (r[5], r[6]), prev: r[7], hint: r[8] as i64 };
                let mut car = CwCar::from_world(r[0], r[1], r[2], r[10], r[3], r[4]);
                let c0 = r[9];
                let pushes = phys.clamp(&mut st, &mut car);
                let (wx, wz) = car.world_velocity();
                cn += 1; cpush += (pushes > 0) as u64;
                let ok = same(car.x, r[11], 1e-9) && same(car.z, r[12], 1e-9) && same(wx, r[13], 1e-9) && same(wz, r[14], 1e-9) && same(st.last.0, r[15], 1e-9) && same(st.prev, r[17], 1e-9)
                    && st.hint as f64 == r[18] && (c0 + pushes as f64 == r[19]);
                if !ok { cbad += 1; if cbad < 6 { eprintln!("{stem}: clamp got ({}, {}) v ({wx}, {wz}) {:?} pushes {pushes}; julia {:?}; in {:?}", car.x, car.z, st, &r[11..20], &r[0..11]); } }
            }
        }
    }
    eprintln!("CLASSIC WALLS: gaps {n} calls ({} with an end face, {} inside a wall gap, {} oblique, {} outside the free interval), {bad} mismatches; clamp {cn} calls ({cpush} pushed), {cbad} mismatches", kinds[0], kinds[1], kinds[2], kinds[3]);
    assert!(bad == 0 && cbad == 0);
}
