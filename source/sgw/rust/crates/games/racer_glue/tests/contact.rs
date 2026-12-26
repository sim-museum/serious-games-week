// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::tab::Tab;
use racer_glue::walls::{bump_velocity, FenceIn, FenceState, RailInfo};
use racer_sim::trace;
use std::collections::HashMap;
use std::path::Path;

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }
fn floats(p: &Path) -> Vec<f64> { std::fs::read(p).unwrap().chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect() }
fn chunked(f: &trace::Frame, idx: &HashMap<String, usize>, name: &str) -> Vec<f64> {
    let mut v = Vec::new();
    for j in 0.. { let Some(&i0) = idx.get(&format!("{name}.{j}_1")) else { break }; let m = (1..).take_while(|k| idx.contains_key(&format!("{name}.{j}_{k}"))).count(); v.extend_from_slice(&f.vals[i0..i0 + m]); }
    v
}

#[derive(Default)]
struct Tot { cf: u64, cf_push: u64, cap: u64, cap_cut: u64, sc: u64, sc_contact: u64, bm: u64, fence: u64, fence_off: u64, fence_wall: u64, fence_seal: u64, bad: u64 }

#[test]
fn contact_matches_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_CONTACT").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza=x_monza,watglen=x_watglen".into());
    let (dir, items) = spec.split_once(':').unwrap();
    let mut t = Tot::default(); let shown = std::cell::Cell::new(0u32);
    let bad = |what: String, t: &mut Tot| { t.bad += 1; if shown.get() < 12 { shown.set(shown.get() + 1); eprintln!("{what}"); } };
    for item in items.split(',') {
        let (track, stem) = item.split_once('=').unwrap();
        let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
        if !tabp.exists() { eprintln!("{track}: no tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap();
        if !tab.0.contains_key("contactcfg") { eprintln!("{track}: no contact constants in the dump, skipped"); continue; }
        let (cc, s) = (tab.contact_cfg(), tab.solids());
        let road_halfw = tab.cfg().road_halfw;
        let cfp = Path::new(dir).join(format!("sweep_{track}.bin.cf"));
        if cfp.exists() {
            for r in floats(&cfp).chunks_exact(18) {
                let o = cc.contact_force(r[0], r[1], r[2], r[3], r[4], r[5] != 0.0, r[6]);
                t.cf += 1; if o.0 != 0.0 || o.1 != 0.0 { t.cf_push += 1; }
                if !(same(o.0, r[7]) && same(o.1, r[8]) && same(o.2, r[9])) { bad(format!("{track} contact_force {:?} vs {:?}", o, &r[7..10]), &mut t); }
                let c = cc.cap_total_contact(r[10], r[11], r[12], r[13], r[14]);
                t.cap += 1; if c.2 < 1.0 { t.cap_cut += 1; }
                if !(same(c.0, r[15]) && same(c.1, r[16]) && same(c.2, r[17])) { bad(format!("{track} cap_total_contact {:?} vs {:?}", c, &r[15..18]), &mut t); }
            }
        }
        let rails = |r: &[f64], n_at: usize, base: usize| -> Vec<(usize, RailInfo)> { (0..(r[n_at] as usize).min(6)).map(|i| { let q = &r[base + 5 * i..base + 5 * i + 5]; (q[0] as usize, (q[1], q[2], q[3], q[4])) }).collect() };
        let check_sc = |r: &[f64], what: &str, t: &mut Tot| {
            let rl = rails(r, 13, 14);
            let hook = |k: usize| rl.iter().find(|(kk, _)| *kk == k + 1).map(|x| x.1);
            let o = s.solid_contact(&cc, r[0], r[1], r[2], r[4], (r[5], r[6]), &hook);
            t.sc += 1; if o[3] > 0.0 { t.sc_contact += 1; }
            if !o.iter().zip(&r[7..13]).all(|(a, b)| same(*a, *b)) { bad(format!("{what} solid_contact {:?} vs {:?}", o, &r[7..13]), t); }
        };
        let scp = Path::new(dir).join(format!("sweep_{track}.bin.sc"));
        if scp.exists() { for r in floats(&scp).chunks_exact(44) { check_sc(r, &format!("{track} sweep"), &mut t); } }
        let tp = Path::new(dir).join(format!("{stem}.bin"));
        if tp.exists() {
            let frames = trace::read(&tp).unwrap();
            let mut idx: HashMap<String, usize> = HashMap::new(); let mut last = None;
            let mut fst = FenceState::default(); let mut seeded = false;
            for f in frames.iter() {
                if last.as_ref().is_none_or(|l| !std::sync::Arc::ptr_eq(l, &f.names)) { idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect(); last = Some(f.names.clone()); }
                let Some(&isc) = idx.get("gl.nsc") else { continue };
                let n = (f.vals[isc] as usize).min(8); let v = chunked(f, &idx, "gl.sc");
                for r in v.chunks_exact(WSC_).take(n) { check_sc(r, &format!("{track} {stem}"), &mut t); }
                let nb = (f.vals[idx["gl.nbm"]] as usize).min(32); let v = chunked(f, &idx, "gl.bm");
                for r in v.chunks_exact(11).take(nb) {
                    let o = bump_velocity(r[0], r[1], r[2], r[3], r[4]); t.bm += 1;
                    if !(same(o.0, r[9]) && same(o.1, r[10])) { bad(format!("{track} bump {:?} vs {:?}", o, &r[9..11]), &mut t); }
                }
                let nf = (f.vals[idx["gl.nfn"]] as usize).min(4); let v = chunked(f, &idx, "gl.fn");
                for r in v.chunks_exact(32).take(nf) {
                    if std::env::var("RACER_FENCE_DEBUG").is_ok_and(|v| v == "far") && (!(r[2].abs() < 15.0) || r[0] == 0.0) { eprintln!("fence far: ontrack {} hr_found {} lat {} runoff {} xz ({:.1},{:.1}) v {:.1} wrecked {}", r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[11]); }
                    if std::env::var("RACER_FENCE_DEBUG").is_ok() && t.fence < 6 { eprintln!("fence in: ontrack {} hr_found {} lat {} runoff {} xz ({:.1},{:.1}) v {:.1} gx {:.1} gz {:.1}", r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[13], r[14]); }
                    if !seeded { for k in 4..9 { fst.bnd[k] = r[19 + k]; } seeded = true; }
                    fst.gx = r[13]; fst.gz = r[14]; fst.off = r[15];
                    let i = FenceIn { ontrack: r[0] != 0.0, hr_found: r[1] != 0.0, hr_lateral: r[2], runoff_lat: r[3], x: r[4], z: r[5], v: r[6], th: r[7], dt: r[8], wv: (r[9], r[10]), wrecked: r[11] != 0.0, ffb: r[12] };
                    let (ffb, seal) = cc.fence_step(road_halfw, &mut fst, &i);
                    t.fence += 1; if !i.ontrack { t.fence_off += 1; } if fst.bnd[3] > 0.0 { t.fence_wall += 1; } if seal.is_some() { t.fence_seal += 1; }
                    let want_b = &r[19..28];
                    let ok = same(fst.gx, r[16]) && same(fst.gz, r[17]) && same(fst.off, r[18]) && fst.bnd.iter().zip(want_b).all(|(a, b)| same(*a, *b)) && same(ffb, r[28]);
                    if !ok { bad(format!("{track} fence {:?} {:?} ffb {} vs [{} {} {}] {:?} ffb {}", (fst.gx, fst.gz, fst.off), fst.bnd, ffb, r[16], r[17], r[18], want_b, r[28]), &mut t); }
                    for k in 0..9 { fst.bnd[k] = want_b[k]; }
                }
            }
        }
    }
    eprintln!("CONTACT TOTAL: contact_force {} ({} pushing), cap_total_contact {} ({} cut), solid_contact {} ({} touching), bump velocity {}, fence {} ({} off the HAT, {} walling, {} seals); {} mismatches",
        t.cf, t.cf_push, t.cap, t.cap_cut, t.sc, t.sc_contact, t.bm, t.fence, t.fence_off, t.fence_wall, t.fence_seal, t.bad);
    assert_eq!(t.bad, 0);
}
const WSC_: usize = 44;
