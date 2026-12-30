// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{clamp, hypot, max};
use racer_data::surface::{mod1, TrackSurface};
use racer_data::trackbuild::MeshTri;
use racer_data::trk::jmod;
use racer_phys::jmath::basic::pow2;
use racer_phys::jmath::expo::exp;
use racer_phys::jmath::trig::tan;
use std::collections::HashMap;

const MAXNODE_LAT: f64 = 12.0;
const MAXNODE: f64 = 25.0;

pub struct Curve { pub p: Vec<(f64, f64)>, pub sgn: f64 }

pub fn cpoint(c: &Curve, u: f64) -> (f64, f64, f64, f64) {
    let i = u.floor() as i64; let f = u - i as f64; let n = c.p.len();
    let (p0, p1, p2, p3) = (c.p[mod1(i, n) - 1], c.p[mod1(i + 1, n) - 1], c.p[mod1(i + 2, n) - 1], c.p[mod1(i + 3, n) - 1]);
    let (f2, f3) = (f * f, f * f * f);
    let x = 0.5 * (2.0 * p1.0 + (-p0.0 + p2.0) * f + (2.0 * p0.0 - 5.0 * p1.0 + 4.0 * p2.0 - p3.0) * f2 + (-p0.0 + 3.0 * p1.0 - 3.0 * p2.0 + p3.0) * f3);
    let y = 0.5 * (2.0 * p1.1 + (-p0.1 + p2.1) * f + (2.0 * p0.1 - 5.0 * p1.1 + 4.0 * p2.1 - p3.1) * f2 + (-p0.1 + 3.0 * p1.1 - 3.0 * p2.1 + p3.1) * f3);
    let dx = 0.5 * ((-p0.0 + p2.0) + 2.0 * (2.0 * p0.0 - 5.0 * p1.0 + 4.0 * p2.0 - p3.0) * f + 3.0 * (-p0.0 + 3.0 * p1.0 - 3.0 * p2.0 + p3.0) * f2);
    let dy = 0.5 * ((-p0.1 + p2.1) + 2.0 * (2.0 * p0.1 - 5.0 * p1.1 + 4.0 * p2.1 - p3.1) * f + 3.0 * (-p0.1 + 3.0 * p1.1 - 3.0 * p2.1 + p3.1) * f2);
    (x, y, dx, dy)
}
fn fmap(c: &Curve, u: f64, lat: f64) -> (f64, f64) {
    let q = cpoint(c, u - 1.0); let t = hypot(q.2, q.3);
    (q.0 - c.sgn * lat * q.3 / t, q.1 + c.sgn * lat * q.2 / t)
}
pub fn project(c: &Curve, x: f64, y: f64, maxlat: f64) -> (f64, f64, bool) {
    let n = c.p.len(); let (mut best, mut bd) = (0usize, f64::INFINITY);
    for k in 1..=n { let d = pow2(c.p[k - 1].0 - x) + pow2(c.p[k - 1].1 - y); if d < bd { bd = d; best = k; } }
    if bd.sqrt() > maxlat + 20.0 { return (0.0, 0.0, false); }
    let mut u = best as f64;
    for _ in 0..12 {
        let q = cpoint(c, u - 1.0); let tt = pow2(q.2) + pow2(q.3);
        let du = ((x - q.0) * q.2 + (y - q.1) * q.3) / tt;
        let du = clamp(du, -1.0, 1.0); u += du;
        if du.abs() < 1e-9 { break; }
    }
    let q = cpoint(c, u - 1.0); let t = hypot(q.2, q.3);
    let lat = c.sgn * ((y - q.1) * q.2 - (x - q.0) * q.3) / t;
    let along = ((x - q.0) * q.2 + (y - q.1) * q.3) / t;
    if lat.abs() <= maxlat && along.abs() < 0.05 { (jmod(u - 1.0, n as f64) + 1.0, lat, true) } else { (0.0, 0.0, false) }
}

#[derive(Clone, Copy)]
struct V { p: [f32; 3], n: [f32; 3], uv: [f32; 2], u: f64, lat: f64, ok: bool }

type Out = ([[f32; 3]; 3], [[f32; 3]; 3], [[f32; 2]; 3]);

fn lex_gt(a: &[f32; 3], b: &[f32; 3]) -> bool { for j in 0..3 { if a[j] != b[j] { return a[j] > b[j]; } } false }

fn edge_mid(c: &Curve, oblique_tan: f64, a: V, b: V, tol: f64) -> Option<V> {
    if !(a.ok && b.ok) { return None; }
    let (a, b) = if lex_gt(&a.p, &b.p) { (b, a) } else { (a, b) };
    let l = hypot((b.p[0] - a.p[0]) as f64, (b.p[1] - a.p[1]) as f64);
    if l < 0.5 { return None; }
    let n = c.p.len(); let nf = n as f64; let mut du = b.u - a.u;
    if du > nf / 2.0 { du -= nf; } if du < -nf / 2.0 { du += nf; }
    if du.abs() > (if max(a.lat.abs(), b.lat.abs()) <= MAXNODE_LAT { MAXNODE } else { 12.0 }) { return None; }
    {
        let i0 = (a.u.floor() as i64).clamp(1, n as i64) as usize; let j0 = mod1(i0 as i64 + 1, n);
        let ds = max(hypot(c.p[j0 - 1].0 - c.p[i0 - 1].0, c.p[j0 - 1].1 - c.p[i0 - 1].1), 1e-3);
        if (b.lat - a.lat).abs() > oblique_tan * du.abs() * ds { return None; }
    }
    let um = jmod(a.u + du / 2.0 - 1.0, nf) + 1.0; let lm = (a.lat + b.lat) / 2.0;
    let m = fmap(c, um, lm);
    let cx = (a.p[0] as f64 + b.p[0] as f64) / 2.0; let cy = (a.p[1] as f64 + b.p[1] as f64) / 2.0;
    let dev = hypot(m.0 - cx, m.1 - cy);
    if dev < tol || dev > 0.2 * l { return None; }
    let av = [(a.n[0] as f64 + b.n[0] as f64) / 2.0, (a.n[1] as f64 + b.n[1] as f64) / 2.0, (a.n[2] as f64 + b.n[2] as f64) / 2.0];
    let l = (av[0] * av[0] + av[1] * av[1] + av[2] * av[2]).sqrt();
    let nn = if l > 0.0 { [(av[0] / l) as f32, (av[1] / l) as f32, (av[2] / l) as f32] } else { [av[0] as f32, av[1] as f32, av[2] as f32] };
    Some(V { p: [m.0 as f32, m.1 as f32, ((a.p[2] as f64 + b.p[2] as f64) / 2.0) as f32], n: nn, uv: [(a.uv[0] + b.uv[0]) / 2.0, (a.uv[1] + b.uv[1]) / 2.0], u: um, lat: lm, ok: true })
}

fn subdiv(out: &mut Vec<Out>, c: &Curve, ot: f64, a: V, b: V, d: V, tol: f64, depth: i32) {
    let (mab, mbd, mda) = if depth > 0 { (edge_mid(c, ot, a, b, tol), edge_mid(c, ot, b, d, tol), edge_mid(c, ot, d, a, tol)) } else { (None, None, None) };
    let k = mab.is_some() as i32 + mbd.is_some() as i32 + mda.is_some() as i32;
    if k == 0 { out.push(([a.p, b.p, d.p], [a.n, b.n, d.n], [a.uv, b.uv, d.uv])); return; }
    let mut r = |x: V, y: V, z: V| subdiv(out, c, ot, x, y, z, tol, depth - 1);
    if k == 3 {
        let (mab, mbd, mda) = (mab.unwrap(), mbd.unwrap(), mda.unwrap());
        r(a, mab, mda); r(mab, b, mbd); r(mda, mbd, d); r(mab, mbd, mda);
    } else if k == 1 {
        if let Some(m) = mab { r(a, m, d); r(m, b, d); }
        else if let Some(m) = mbd { r(b, m, a); r(m, d, a); }
        else { let m = mda.unwrap(); r(d, m, b); r(m, a, b); }
    } else if mab.is_none() {
        let (mda, mbd) = (mda.unwrap(), mbd.unwrap()); r(d, mda, mbd); r(mda, a, b); r(mda, b, mbd);
    } else if mbd.is_none() {
        let (mab, mda) = (mab.unwrap(), mda.unwrap()); r(a, mab, mda); r(mab, b, d); r(mab, d, mda);
    } else {
        let (mab, mbd) = (mab.unwrap(), mbd.unwrap()); r(b, mbd, mab); r(mab, mbd, d); r(mab, d, a);
    }
}

fn smooth_loop(p: &[(f64, f64)], sig: f64) -> Vec<(f64, f64)> {
    if sig <= 0.0 { return p.to_vec(); }
    let n = p.len(); let k = (3.0 * sig).ceil() as i64;
    let mut w: Vec<f64> = (-k..=k).map(|j| exp(-0.5 * pow2(j as f64 / sig))).collect();
    let mut s = w[0]; for x in &w[1..] { s += *x; }
    for x in w.iter_mut() { *x /= s; }
    (1..=n).map(|i| {
        let (mut sx, mut sz) = (0.0, 0.0);
        for j in -k..=k { let q = p[mod1(i as i64 + j, n) - 1]; let wj = w[(j + k) as usize]; if j == -k { sx = wj * q.0; sz = wj * q.1 } else { sx += wj * q.0; sz += wj * q.1 } }
        (sx, sz)
    }).collect()
}

fn curve_core(src: &[Out], p0: &[(f64, f64)], perp1: (f64, f64), tol: f64, sig: f64, heights: &[f64]) -> (Vec<Out>, Vec<usize>) {
    let (maxlat, maxdepth, overhead, overlat) = (25.0, 5, 4.0, 12.0);
    let p = smooth_loop(p0, sig);
    let c0 = Curve { p: p.clone(), sgn: 1.0 };
    let q = cpoint(&c0, 0.0); let t = hypot(q.2, q.3);
    let sgn = if (-q.3 / t) * perp1.0 + (q.2 / t) * perp1.1 >= 0.0 { 1.0 } else { -1.0 };
    let c = Curve { p, sgn };
    let ot = tan(25.0f64.clamp(1.0, 89.9) * (std::f64::consts::PI / 180.0));
    let mut cache: HashMap<[u32; 3], (f64, f64, bool)> = HashMap::new();
    let mut out: Vec<Out> = Vec::new(); let mut texs: Vec<usize> = Vec::new();
    for (ti, (t, tn, tuv)) in src.iter().enumerate() {
        let mut vs = [V { p: [0.0; 3], n: [0.0; 3], uv: [0.0; 2], u: 0.0, lat: 0.0, ok: false }; 3];
        for (i, pp) in t.iter().enumerate() {
            let key = [pp[0].to_bits(), pp[1].to_bits(), pp[2].to_bits()];
            let pr = *cache.entry(key).or_insert_with(|| {
                let pr = project(&c, pp[0] as f64, pp[1] as f64, maxlat);
                if pr.2 && !heights.is_empty() && pr.1.abs() < overlat {
                    let nh = heights.len(); let u = pr.0; let i = u.floor() as i64; let f = u - i as f64;
                    let h = heights[mod1(i, nh) - 1] * (1.0 - f) + heights[mod1(i + 1, nh) - 1] * f;
                    if pp[2] as f64 - h > overhead { return (0.0, 0.0, false); }
                }
                pr
            });
            vs[i] = V { p: *pp, n: tn[i], uv: tuv[i], u: pr.0, lat: pr.1, ok: pr.2 };
        }
        let n0 = out.len();
        subdiv(&mut out, &c, ot, vs[0], vs[1], vs[2], tol, maxdepth);
        for _ in n0..out.len() { texs.push(ti); }
    }
    (out, texs)
}

pub fn curve_mesh(tris: &[MeshTri], p0: &[(f64, f64)], perp1: (f64, f64), tol: f64, sig: f64, heights: &[f64]) -> Vec<MeshTri> {
    let src: Vec<Out> = tris.iter().map(|t| (t.p, [[0.0; 3]; 3], [[0.0; 2]; 3])).collect();
    let (out, texs) = curve_core(&src, p0, perp1, tol, sig, heights);
    out.into_iter().zip(texs).map(|(o, ti)| MeshTri { p: o.0, tex: tris[ti].tex.clone() }).collect()
}

pub fn curve_tris(tris: &[racer_data::parse3do::Tri], p0: &[(f64, f64)], perp1: (f64, f64), tol: f64, sig: f64, heights: &[f64]) -> (Vec<racer_data::parse3do::Tri>, Vec<usize>) {
    let src: Vec<Out> = tris.iter().map(|t| (t.p, t.n, t.uv)).collect();
    let (out, texs) = curve_core(&src, p0, perp1, tol, sig, heights);
    (out.into_iter().zip(texs.iter()).map(|(o, &ti)| { let mut t = tris[ti].clone(); t.p = o.0; t.n = o.1; t.uv = o.2; t }).collect(), texs)
}

pub fn drop_overhang(mesh: &[MeshTri], ribbon0: &TrackSurface) -> Vec<bool> {
    mesh.iter().map(|t| {
        if t.tex.to_lowercase().starts_with("br") { return true; }
        let (p0, p1, p2) = (t.p[0], t.p[1], t.p[2]);
        let cx = (p0[0] + p1[0] + p2[0]) / 3.0f32; let cy = (p0[1] + p1[1] + p2[1]) / 3.0f32; let cz = (p0[2] + p1[2] + p2[2]) / 3.0f32;
        let n1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]]; let n2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let nx = n1[1] * n2[2] - n1[2] * n2[1]; let ny = n1[2] * n2[0] - n1[0] * n2[2]; let nz = n1[0] * n2[1] - n1[1] * n2[0];
        let nn = (nx * nx + ny * ny + nz * nz).sqrt();
        if !(nn as f64 > 40.0 && (nz.abs() / nn) as f64 > 0.5) { return true; }
        let hr = ribbon0.hat(cx as f64, cy as f64, false);
        !(hr.found && hr.lateral.abs() < 4.0 && 2.5 < cz as f64 - hr.height && (cz as f64 - hr.height) < 6.0)
    }).collect()
}
