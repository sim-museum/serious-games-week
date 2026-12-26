// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::Ground;
use crate::{clamp, cos, sin};
use racer_data::trackbuild::MeshTri;
use racer_data::trihat::TriangleHAT;
use racer_phys::jmath::trig::atan2;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RailStats { pub ntri: usize, pub cells: usize, pub nobb: usize, pub nsplit: usize, pub ntrim: usize, pub nreject: usize, pub nover: usize, pub dropped: usize }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailBox { pub x: f64, pub z: f64, pub hx: f64, pub hz: f64, pub phi: f64 }

#[derive(Clone, Copy, Debug)]
pub struct RailCfg { pub cell: f64, pub split: f64, pub obb: bool, pub overhead: f64, pub mirror_old: bool }
impl Default for RailCfg { fn default() -> Self { RailCfg { cell: 8.0, split: 1.0, obb: true, overhead: 2.0, mirror_old: false } } }

pub fn rail_tex(tx: &str) -> bool {
    let lt = tx.to_lowercase();
    ["armco", "fenc", "stfce", "sarmc", "yarmc", "gd_rail", "rail", "brdgarm", "brdgfen"].iter().any(|p| lt.starts_with(p))
}

fn sum_by(pv: &[(f64, f64)], f: impl Fn(&(f64, f64)) -> f64) -> f64 { let mut s = f(&pv[0]); for p in &pv[1..] { s += f(p); } s }
fn centroid_axis(pv: &[(f64, f64)]) -> (f64, f64, f64) {
    let n = pv.len() as f64;
    let mx = sum_by(pv, |p| p.0) / n; let mz = sum_by(pv, |p| p.1) / n;
    let sxx = sum_by(pv, |p| (p.0 - mx) * (p.0 - mx)); let szz = sum_by(pv, |p| (p.1 - mz) * (p.1 - mz)); let sxz = sum_by(pv, |p| (p.0 - mx) * (p.1 - mz));
    (mx, mz, 0.5 * atan2(2.0 * sxz, sxx - szz))
}
fn stable_perm(w: &[f64]) -> Vec<usize> { let mut o: Vec<usize> = (0..w.len()).collect(); o.sort_by(|&a, &b| w[a].partial_cmp(&w[b]).unwrap()); o }

fn railsplit(pv: &[(f64, f64)], depth: usize, split: f64) -> Vec<Vec<(f64, f64)>> {
    if !(split > 0.0 && depth < 4 && pv.len() >= 6) { return vec![pv.to_vec()]; }
    let (mx, mz, phi) = centroid_axis(pv);
    let w: Vec<f64> = pv.iter().map(|p| -sin(phi) * (p.0 - mx) + cos(phi) * (p.1 - mz)).collect();
    let o = stable_perm(&w);
    if !(w[o[o.len() - 1]] - w[o[0]] > split) { return vec![pv.to_vec()]; }
    let (mut j, mut gmax) = (0usize, f64::NEG_INFINITY);
    for k in 0..o.len() - 1 { let g = w[o[k + 1]] - w[o[k]]; if g > gmax { gmax = g; j = k + 1; } }
    if !(gmax >= 0.8 && 3 <= j && j + 3 <= pv.len()) { return vec![pv.to_vec()]; }
    let a: Vec<(f64, f64)> = o[..j].iter().map(|&i| pv[i]).collect(); let b: Vec<(f64, f64)> = o[j..].iter().map(|&i| pv[i]).collect();
    let mut r = railsplit(&a, depth + 1, split); r.extend(railsplit(&b, depth + 1, split)); r
}

fn lin_stations(hx: f64, ns: usize) -> (Vec<f64>, f64) {
    fn two_prod(a: f64, b: f64) -> (f64, f64) { let p = a * b; (p, a.mul_add(b, -p)) }
    fn two_sum(a: f64, b: f64) -> (f64, f64) { let s = a + b; let bb = s - a; (s, (a - (s - bb)) + (b - bb)) }
    let d = (ns - 1) as f64; let span = hx - (-hx);
    let sh = span / d; let (p, e) = two_prod(sh, d); let sl = ((span - p) - e) / d;
    let v = (0..ns).map(|i| {
        let k = i as f64; let (ph, pl) = two_prod(sh, k); let pl = pl + sl * k;
        let (s, e) = two_sum(-hx, ph); s + (e + pl)
    }).collect();
    (v, sh + sl)
}

pub fn dedup_rail_tris(mesh: &[MeshTri]) -> Vec<&MeshTri> {
    let tri_area = |t: &MeshTri| -> f32 {
        let (p0, p1, p2) = (t.p[0], t.p[1], t.p[2]);
        let (ux, uy, uz) = (p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]); let (vx, vy, vz) = (p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]);
        let sq = |v: f32| v * v;
        0.5f32 * ((sq(uy * vz - uz * vy) + sq(uz * vx - ux * vz)) + sq(ux * vy - uy * vx)).sqrt()
    };
    let edge = |a: [f32; 3], b: [f32; 3]| (((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])) + (a[2] - b[2]) * (a[2] - b[2])).sqrt();
    let kept: Vec<&MeshTri> = mesh.iter().filter(|t| {
        let l = edge(t.p[0], t.p[1]).max(edge(t.p[1], t.p[2])).max(edge(t.p[0], t.p[2])); let a = tri_area(t);
        let cmax = t.p.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        l.is_finite() && a.is_finite() && cmax < 5e4 && !(t.tex == "ltraymap" || t.tex == "lshad") && a >= 1e-7
    }).collect();
    if std::env::var("RAIL_DEBUG").is_ok() { eprintln!("rail tris in the mesh {}, after keep {}", mesh.iter().filter(|t| rail_tex(&t.tex)).count(), kept.iter().filter(|t| rail_tex(&t.tex)).count()); }
    if std::env::var("RAIL_DEBUG").is_ok() {
        let rails: Vec<&&MeshTri> = kept.iter().filter(|t| rail_tex(&t.tex)).collect();
        let cnt = |f: &dyn Fn(&MeshTri) -> (i64, i64, i64, i64)| { let mut h = std::collections::HashSet::new(); rails.iter().filter(|t| h.insert(f(t))).count() };
        let a32 = |t: &MeshTri| (tri_area(t) * 1e5f32).round_ties_even() as i64;
        let c32 = |t: &MeshTri, i: usize| (((t.p[0][i] + t.p[1][i]) + t.p[2][i]) / 3.0f32 * 64.0f32).round_ties_even() as i64;
        let c64 = |t: &MeshTri, i: usize| ((((t.p[0][i] as f64 + t.p[1][i] as f64) + t.p[2][i] as f64) / 3.0) * 64.0).round_ties_even() as i64;
        eprintln!("variants: f32 {} f64 {} noarea {} nocz {} noarea-nocy {}", cnt(&|t| (c32(t,0), c32(t,1), c32(t,2), a32(t))), cnt(&|t| (c64(t,0), c64(t,1), c64(t,2), a32(t))), cnt(&|t| (c32(t,0), c32(t,1), c32(t,2), 0)), cnt(&|t| (c32(t,0), c32(t,1), 0, a32(t))), cnt(&|t| (c32(t,0), 0, c32(t,2), 0)));
    }
    let mut order: Vec<&MeshTri> = kept.iter().filter(|t| !t.tex.is_empty()).chain(kept.iter().filter(|t| t.tex.is_empty())).copied().collect();
    let mut seen = std::collections::HashSet::new();
    if std::env::var("RAIL_NOGEN").is_err() { order.retain(|t| {
        let c = |i: usize| (((t.p[0][i] + t.p[1][i]) + t.p[2][i]) / 3.0f32 * 64.0f32).round_ties_even() as i64;
        seen.insert((c(0), c(1), c(2), (tri_area(t) * 1e5f32).round_ties_even() as i64))
    }); }
    let mut all_tex: Vec<&str> = vec![];
    for t in &order { if !all_tex.contains(&t.tex.as_str()) { all_tex.push(t.tex.as_str()); } }
    let hs: Vec<u64> = all_tex.iter().map(|t| racer_data::jdict::hash_str(t)).collect();
    let rank: std::collections::HashMap<&str, usize> = racer_data::jdict::dict_order(&hs).into_iter().enumerate().map(|(r, i)| (all_tex[i], r)).collect();
    let mut parts: Vec<(String, Vec<&MeshTri>)> = vec![];
    for t in order {
        if !rail_tex(&t.tex) { continue; }
        match parts.iter_mut().find(|(n, _)| *n == t.tex) { Some((_, v)) => v.push(t), None => parts.push((t.tex.clone(), vec![t])) }
    }
    parts.sort_by_key(|(n, _)| rank[n.as_str()]);
    if std::env::var("RAIL_DEBUG").is_ok() { eprintln!("rail tris after the keep filter and generic dedup: {}; parts {:?}", parts.iter().map(|p| p.1.len()).sum::<usize>(), parts.iter().map(|p| (p.0.clone(), p.1.len())).collect::<Vec<_>>()); }
    let mut out = vec![];
    for (_, v) in parts {
        let mut seen = std::collections::HashSet::new();
        for t in v {
            let r = |i: usize| [t.p[i][0], t.p[i][2], -t.p[i][1]];
            let (a, b, c) = (r(0), r(1), r(2));
            let cx = ((a[0] + b[0]) + c[0]) / 3.0f32; let cy = ((a[1] + b[1]) + c[1]) / 3.0f32; let cz = ((a[2] + b[2]) + c[2]) / 3.0f32;
            let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]); let (wx, wy, wz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
            let sq = |v: f32| v * v;
            let ar = 0.5f64 * (((sq(uy * wz - uz * wy) + sq(uz * wx - ux * wz)) + sq(ux * wy - uy * wx)).sqrt() as f64);
            let k = ((cx * 50.0f32).round_ties_even() as i64, (cy * 50.0f32).round_ties_even() as i64, (cz * 50.0f32).round_ties_even() as i64, (ar * 100.0).round_ties_even() as i64);
            if seen.insert(k) { out.push(t); }
        }
    }
    out
}

pub fn rail_boxes(mesh: &[MeshTri], g: &Ground, roadhat: &TriangleHAT, roadhat_is_terrain0: bool, terrain0: &TriangleHAT, cfg: &RailCfg) -> (Vec<RailBox>, RailStats) {
    let mut st = RailStats::default();
    let cell = cfg.cell;
    let zsign: f32 = if cfg.mirror_old { 1.0 } else { -1.0 };
    let mut acc: BTreeMap<(i64, i64), [f64; 6]> = BTreeMap::new();
    let mut railpts: BTreeMap<(i64, i64), Vec<(f64, f64)>> = BTreeMap::new();
    let mut railtexs: BTreeMap<(i64, i64), Vec<String>> = BTreeMap::new();
    let tris = dedup_rail_tris(mesh); st.ntri = tris.len();
    for t in tris {
        let xs = [t.p[0][0], t.p[1][0], t.p[2][0]]; let ys = [t.p[0][2], t.p[1][2], t.p[2][2]];
        let zs = [zsign * -t.p[0][1], zsign * -t.p[1][1], zsign * -t.p[2][1]];
        let cx = ((xs[0] + xs[1]) + xs[2]) / 3.0f32; let cz = ((zs[0] + zs[1]) + zs[2]) / 3.0f32;
        let kx = ((cx as f64) / cell).floor() as i64; let kz = ((cz as f64) / cell).floor() as i64;
        let e = acc.entry((kx, kz)).or_insert([f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY]);
        let (lo_x, hi_x, lo_z, hi_z) = (kx as f64 * cell, (kx + 1) as f64 * cell, kz as f64 * cell, (kz + 1) as f64 * cell);
        let fmin = |a: [f32; 3]| a[0].min(a[1]).min(a[2]) as f64; let fmax = |a: [f32; 3]| a[0].max(a[1]).max(a[2]) as f64;
        e[0] = e[0].min(clamp(fmin(xs), lo_x, hi_x)); e[1] = e[1].max(clamp(fmax(xs), lo_x, hi_x));
        e[2] = e[2].min(clamp(fmin(zs), lo_z, hi_z)); e[3] = e[3].max(clamp(fmax(zs), lo_z, hi_z));
        e[4] = e[4].min(fmin(ys)); e[5] = e[5].max(fmax(ys));
        let pv = railpts.entry((kx, kz)).or_default(); let pt = railtexs.entry((kx, kz)).or_default();
        for c in 0..3 { pv.push((clamp(xs[c] as f64, lo_x, hi_x), clamp(zs[c] as f64, lo_z, hi_z))); pt.push(t.tex.clone()); }
    }
    let on_road = |x: f64, z: f64| roadhat.hat3d(x, z, f64::INFINITY).2 && { let h = g.trksurf.hat(x, z, g.cfg.polyline); h.found && h.on_track };
    let mut groups: Vec<((i64, i64), [f64; 6], Vec<(f64, f64)>)> = vec![];
    for (kc, e) in &acc {
        let pv0 = &railpts[kc]; let tx0 = &railtexs[kc];
        let mut uniq: Vec<&String> = vec![]; for t in tx0 { if !uniq.contains(&t) { uniq.push(t); } }
        let bytex: Vec<Vec<(f64, f64)>> = if cfg.split > 0.0 && uniq.len() > 1 { uniq.iter().map(|u| pv0.iter().zip(tx0).filter(|(_, t)| t == u).map(|(p, _)| *p).collect()).collect() } else { vec![pv0.clone()] };
        let parts: Vec<Vec<(f64, f64)>> = if cfg.obb && pv0.len() >= 3 { bytex.iter().flat_map(|q| if q.len() >= 3 { railsplit(q, 0, cfg.split) } else { vec![q.clone()] }).collect() } else { vec![pv0.clone()] };
        if parts.len() > 1 { st.nsplit += 1; }
        for p in parts { groups.push((*kc, *e, p)); }
    }
    let mut out = vec![];
    for (_kc, e, pv) in &groups {
        let (mut hx, mut hz) = ((e[1] - e[0]) / 2.0, (e[3] - e[2]) / 2.0);
        if hx < 0.05 && hz < 0.05 { continue; }
        let (mut ox, mut oz, mut psi) = ((e[0] + e[1]) / 2.0, (e[2] + e[3]) / 2.0, 0.0);
        let cands: Vec<(f64, f64, f64, f64, f64)>;
        if cfg.obb && pv.len() >= 3 {
            let (mx, mz, phi) = centroid_axis(pv); let (c, s) = (cos(phi), sin(phi));
            let u: Vec<f64> = pv.iter().map(|p| c * (p.0 - mx) + s * (p.1 - mz)).collect(); let w: Vec<f64> = pv.iter().map(|p| -s * (p.0 - mx) + c * (p.1 - mz)).collect();
            let (umax, umin) = (u.iter().cloned().fold(f64::NEG_INFINITY, f64::max), u.iter().cloned().fold(f64::INFINITY, f64::min));
            let (wmax, wmin) = (w.iter().cloned().fold(f64::NEG_INFINITY, f64::max), w.iter().cloned().fold(f64::INFINITY, f64::min));
            ox = mx + c * (umax + umin) / 2.0 - s * (wmax + wmin) / 2.0; oz = mz + s * (umax + umin) / 2.0 + c * (wmax + wmin) / 2.0;
            hx = ((umax - umin) / 2.0).max(0.15); hz = ((wmax - wmin) / 2.0).max(0.15); psi = phi;
            st.nobb += 1;
            let ns = 3usize.max((2.0 * hx / 0.4).ceil() as usize + 1);
            let (ls, step) = lin_stations(hx, ns);
            let mut off = vec![true; ns];
            for (i, &lx) in ls.iter().enumerate() {
                for lz in [-hz, 0.0, hz] {
                    if !off[i] { continue; }
                    let (qx, qz) = (ox + c * lx - s * lz, oz + s * lx + c * lz);
                    if on_road(qx, qz) { off[i] = false; }
                }
            }
            if off.iter().all(|b| *b) { cands = vec![(ox, oz, hx, hz, psi)]; } else {
                let mut cs = vec![]; let mut i = 0usize;
                while i < ns {
                    if !off[i] { i += 1; continue; }
                    let mut j = i; while j + 1 < ns && off[j + 1] { j += 1; }
                    let l0 = ls[i] + if i > 0 { step / 2.0 } else { 0.0 }; let l1 = ls[j] - if j + 1 < ns { step / 2.0 } else { 0.0 };
                    if l1 - l0 >= 0.8 { let lm = (l0 + l1) / 2.0; cs.push((ox + c * lm, oz + s * lm, (l1 - l0) / 2.0, hz, psi)); }
                    i = j + 1;
                }
                if cs.is_empty() { st.nreject += 1 } else { st.ntrim += 1 }
                cands = cs;
            }
        } else { cands = vec![(ox, oz, hx, hz, psi)]; }
        for (ox, oz, hx, hz, psi) in cands {
            if psi == 0.0 && crate::solids_build::box_covers_tarmac(g, roadhat, roadhat_is_terrain0, ox, oz, hx, hz, 0.0) { st.nreject += 1; continue; }
            let hr = g.trksurf.hat(ox, oz, g.cfg.polyline);
            let gr = terrain0.hat3d(ox, oz, e[4] - 0.5);
            let groundy = if hr.found { hr.height } else if gr.2 { gr.0 } else { f64::NAN };
            if groundy.is_finite() && e[4] - groundy > cfg.overhead { st.nover += 1; continue; }
            out.push(RailBox { x: ox, z: oz, hx, hz, phi: psi });
        }
    }
    st.cells = acc.len();
    (out, st)
}
