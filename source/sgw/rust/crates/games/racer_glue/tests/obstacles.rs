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
fn same(a: f64, b: f64, tol: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) || (a - b).abs() <= tol }

#[test]
fn obstacles_match_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_OBS").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue/t3:watglen:wb10".into());
    let (dir, rest) = spec.split_once(':').unwrap(); let (track, stems) = rest.split_once(':').unwrap();
    let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
    if !tabp.exists() { eprintln!("{track}: no tables, skipped"); return; }
    let tab = racer_glue::tab::Tab::read(&tabp).unwrap();
    let sc = tab.solids();
    let Some(obs) = racer_glue::obstacles::Obstacles::from_tab(&tab, sc.cfg.carlf, sc.cfg.carw, 0.3) else { eprintln!("{track}: no obstacle table, skipped"); return; };
    let cc = tab.contact_cfg();
    let td = racer_glue::build::TrackData::load(&common::data_root(), track).unwrap();
    let (a0, a) = racer_glue::build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, tab.cfg().monza).unwrap();
    let frame = racer_glue::classic::ClassicWalls::new(&a0, &a); let table = WallTable::from_tab(&tab);
    let phys = ClassicWallsPhys { frame: &frame, table: &table, carlf: sc.cfg.carlf, carw: sc.cfg.carw };
    let (mut nc, mut cbad, mut cpush, mut no, mut obad, mut ohit, mut nw, mut wbad, mut whit) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin"));
        if !tp.exists() { eprintln!("{stem}: not there, skipped"); continue; }
        let frames = trace::read(&tp).unwrap();
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
        for f in frames.iter() {
            if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
            let n = |k: &str, m: usize| idx.get(k).map_or(0, |&i| (f.vals[i] as usize).min(m));
            if idx.contains_key("gl.nob") {
                for r in rows(f, &idx, "gl.ob").chunks_exact(14).take(n("gl.nob", 8)) {
                    let mut car = CwCar::from_world(r[0], r[1], r[2], r[5], r[3], r[4]); let mut prev = (r[6], r[7]);
                    let p = obs.clamp(&mut prev, &mut car); let (wx, wz) = car.world_velocity();
                    nc += 1; cpush += (p > 0) as u64;
                    let ok = same(car.x, r[8], 1e-9) && same(car.z, r[9], 1e-9) && same(wx, r[10], 1e-9) && same(wz, r[11], 1e-9) && same(prev.0, r[12], 1e-9) && same(prev.1, r[13], 1e-9);
                    if !ok { cbad += 1; if cbad < 4 { eprintln!("{stem}: obs_clamp got ({}, {}) v ({wx}, {wz}) prev {prev:?}; julia {:?}", car.x, car.z, &r[8..14]); } }
                }
                for r in rows(f, &idx, "gl.oc").chunks_exact(15).take(n("gl.noc", 4)) {
                    let (a, near) = obs.contact(&cc, r[0], r[1], r[2], r[3], (r[4], r[5]), (r[6], r[7]));
                    no += 1; ohit += (a[0] != 0.0 || a[1] != 0.0) as u64;
                    let ok = a.iter().zip(&r[8..14]).all(|(x, y)| same(*x, *y, 1e-9)) && (!near || r[14] != 0.0);
                    if !ok { obad += 1; if obad < 4 { eprintln!("{stem}: obs_contact got {a:?} {near}; julia {:?}", &r[8..15]); } }
                }
            }
            if idx.contains_key("gl.nwf") {
                let cw = rows(f, &idx, "gl.cw"); let ncw = n("gl.ncw", 16);
                for r in rows(f, &idx, "gl.wf").chunks_exact(13).take(n("gl.nwf", 4)) {
                    let Some(g) = cw.chunks_exact(25).take(ncw).find(|q| q[0].to_bits() == r[0].to_bits() && q[1].to_bits() == r[1].to_bits()) else { continue };
                    let (gl, gh, ge) = (g[10], g[11], g[18]);
                    let (mut fx, mut fy, mut mz, mut peak, mut closing) = (0.0, 0.0, 0.0, 0.0f64, 0.0f64);
                    for (gap, nx, nz) in [(gl, g[14], g[15]), (gh, g[16], g[17]), (ge, g[19], g[20])] {
                        if gap >= 0.0 { continue; }
                        let vn = r[4] * nx + r[5] * nz;
                        let (a, b, c) = cc.contact_force(-gap, nx, nz, vn, r[2], false, r[3]);
                        fx += a; fy += b; mz += c; peak = racer_glue::max(peak, racer_glue::hypot(a, b)); closing = racer_glue::max(closing, -vn);
                    }
                    let near = racer_glue::min(racer_glue::min(gl, gh), ge) < 2.0;
                    nw += 1; whit += (fx != 0.0 || fy != 0.0) as u64;
                    let got = [fx, fy, mz, peak, peak, closing];
                    let ok = got.iter().zip(&r[6..12]).all(|(x, y)| same(*x, *y, 1e-9)) && near == (r[12] != 0.0);
                    if !ok { wbad += 1; if wbad < 4 { eprintln!("{stem}: classicwall_contact got {got:?} {near}; julia {:?}", &r[6..13]); } }
                }
            }
        }
    }
    let _ = &phys;
    eprintln!("OBSTACLES: obs_clamp! {nc} calls ({cpush} pushed), {cbad} mismatches; obs_contact {no} calls ({ohit} with a force), {obad} mismatches; classicwall_contact {nw} calls ({whit} with a force), {wbad} mismatches");
    assert!(cbad == 0 && obad == 0 && wbad == 0);
}
