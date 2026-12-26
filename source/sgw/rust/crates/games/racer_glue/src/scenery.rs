// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::dat::Dat;
use racer_data::parse3do::{parse_3do_bytes, ParseOpts};
use racer_data::surface::TrackSurface;
use racer_data::trackbuild::MeshTri;
use racer_data::trackobjs::classic_placements;

const VEIL_HIDE: [&str; 15] = ["half01", "half02", "half03", "half04", "half05", "half06", "half07", "half08", "half09", "half1s", "adena-r2", "bergw-r1", "breid-ra", "wehr-r1b", "bkbill"];
const BRIDGE_TEX: [&str; 2] = ["bridge", "br_under"];

fn loose_person(nm: &str) -> bool { crate::objects::is_loose_person_pub(nm) }

fn placemat(t: &[f64; 7]) -> [[f64; 4]; 3] {
    let s = if t[6] <= 0.0 { 1.0 } else { t[6] };
    let (ca, sa) = (crate::cos(t[3]), crate::sin(t[3])); let (cb, sb) = (crate::cos(t[4]), crate::sin(t[4])); let (cc, sc) = (crate::cos(t[5]), crate::sin(t[5]));
    let ryaw = [[ca, -sa, 0.0], [sa, ca, 0.0], [0.0, 0.0, 1.0]];
    let rpit = [[cb, 0.0, sb], [0.0, 1.0, 0.0], [-sb, 0.0, cb]];
    let rrol = [[1.0, 0.0, 0.0], [0.0, cc, -sc], [0.0, sc, cc]];
    let mm = |a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]| { let mut o = [[0.0f64; 3]; 3]; for i in 0..3 { for j in 0..3 { o[i][j] = (a[i][0] * b[0][j] + a[i][1] * b[1][j]) + a[i][2] * b[2][j]; } } o };
    let r = mm(&mm(&rrol, &rpit), &ryaw);
    let mut m = [[0.0; 4]; 3];
    for i in 0..3 { for j in 0..3 { m[i][j] = r[i][j] * s; } m[i][3] = t[i]; }
    m
}

pub fn placement_matrix(t: &[f64; 7]) -> [[f64; 4]; 3] { placemat(t) }

fn dedup(tris: &[racer_data::parse3do::Tri]) -> Vec<&racer_data::parse3do::Tri> {
    let mut order: Vec<usize> = (0..tris.len()).collect();
    order.sort_by_key(|&j| tris[j].tex.is_empty() as u8);
    let mut seen = std::collections::HashSet::new(); let mut keep = vec![];
    let rnd = |x: f64| x.round_ties_even() as i64;
    for i in order {
        let t = &tris[i]; let (a, b, c) = (t.p[0], t.p[1], t.p[2]);
        let (cx, cy, cz) = ((a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0);
        let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]); let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
        let ar = 0.5f64 * ((((uy * vz - uz * vy).powi(2) + (uz * vx - ux * vz).powi(2)) + (ux * vy - uy * vx).powi(2)).sqrt() as f64);
        let key = (rnd(cx as f64 / 0.08), rnd(cy as f64 / 0.08), rnd(cz as f64 / 0.08), rnd(ar / 0.05));
        if seen.insert(key) { keep.push(t); }
    }
    keep
}

pub fn sectri(tdo: &[u8], dat: &Dat, ribbon: &TrackSurface, polyline: bool) -> Vec<MeshTri> {
    let Ok(pls) = classic_placements(tdo) else { return vec![] };
    let mut cache: std::collections::HashMap<String, Option<Vec<racer_data::parse3do::Tri>>> = Default::default();
    let mut out: Vec<MeshTri> = vec![];
    for (nm, t) in &pls {
        let low = nm.to_lowercase();
        if VEIL_HIDE.contains(&low.as_str()) || low.starts_with("treesrb") || loose_person(&low) { continue; }
        let mesh = cache.entry(low.clone()).or_insert_with(|| {
            let b = dat.file(format!("{low}.3do").as_bytes())?;
            let p = parse_3do_bytes(b, std::path::Path::new(&format!("/dev/null/{low}.3do")), &ParseOpts::default()).ok()?;
            let d: Vec<_> = dedup(&p.mesh.tris).into_iter().cloned().collect();
            Some(d)
        });
        let Some(mesh) = mesh.as_ref().filter(|m| !m.is_empty()) else { continue };
        let (mut lo3, mut hi3, mut loh, mut hih) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
        for tr in mesh { for p in &tr.p { lo3 = lo3.min(p[2]); hi3 = hi3.max(p[2]); loh = loh.min(p[0]).min(p[1]); hih = hih.max(p[0]).max(p[1]); } }
        if (hi3 - lo3) < 0.5 && (hih - loh) < 6.0 { continue; }
        let m = placemat(t);
        let ap = |q: [f32; 3]| -> [f32; 3] { std::array::from_fn(|r| (((m[r][0] * q[0] as f64 + m[r][1] * q[1] as f64) + m[r][2] * q[2] as f64) + m[r][3]) as f32) };
        let (mut xs, mut ys, mut zs) = (vec![], vec![], vec![]);
        for tr in mesh { for q in &tr.p { let w = ap(*q); xs.push(w[0]); ys.push(w[1]); zs.push(w[2]); } }
        let (mut ocx, mut ocy, mut ocz, mut objext) = (0f32, 0f32, 0f32, 1f32);
        if !xs.is_empty() {
            for v in [&mut xs, &mut ys, &mut zs] { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); }
            let md = |v: &Vec<f32>| v[(v.len() + 1) / 2 - 1];
            let q95 = |v: &Vec<f32>| v[((0.95 * v.len() as f64).ceil() as usize).clamp(1, v.len()) - 1];
            let q05 = |v: &Vec<f32>| v[((0.05 * v.len() as f64).ceil() as usize).clamp(1, v.len()) - 1];
            ocx = md(&xs); ocy = md(&ys); ocz = md(&zs);
            objext = ((q95(&xs) - q05(&xs)).max(q95(&ys) - q05(&ys)).max(q95(&zs) - q05(&zs)).max(1f32)) / 2.0;
        }
        for tr in mesh {
            let w = [ap(tr.p[0]), ap(tr.p[1]), ap(tr.p[2])];
            let e = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
            let emax = e(w[1], w[0]).max(e(w[2], w[1])).max(e(w[0], w[2]));
            let far = w.iter().fold(0f32, |f, p| f.max((p[0] - ocx).abs()).max((p[1] - ocy).abs()).max((p[2] - ocz).abs()));
            if far > 3f32 * objext + 20f32 || emax > 400f32 { continue; }
            let (cgx, cgy, cgz) = ((w[0][0] + w[1][0] + w[2][0]) / 3.0, (w[0][1] + w[1][1] + w[2][1]) / 3.0, (w[0][2] + w[1][2] + w[2][2]) / 3.0);
            let hr = ribbon.hat(cgx as f64, cgy as f64, polyline);
            let lt = tr.tex.to_lowercase();
            if hr.found && hr.lateral.abs() < 5.0 && (cgz as f64 - hr.height).abs() < 3.0 && !BRIDGE_TEX.contains(&lt.as_str()) { continue; }
            let (ux, uy, uz) = (w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]); let (vx, vy, vz) = (w[2][0] - w[0][0], w[2][1] - w[0][1], w[2][2] - w[0][2]);
            let nz = ux * vy - uy * vx;
            let nl = (((uy * vz - uz * vy).powi(2) + (uz * vx - ux * vz).powi(2)) + nz.powi(2)).sqrt();
            if lt == "pitrim" && hr.found && 1300.0 < hr.lapdist && hr.lapdist < 1800.0 && hr.lateral < -2.0 { continue; }
            if nl > 1e-6 && nz.abs() / nl > 0.4 { out.push(MeshTri { p: w, tex: tr.tex.clone() }); }
        }
    }
    out
}

fn veil_opaque_span(w: &[[f32; 3]; 3], uv: &[[f32; 2]; 3], tex: Option<&racer_data::mip::Rgba>, ribbon: &TrackSurface, polyline: bool) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let n = 16;
    for i in 0..=n { for j in 0..=(n - i) {
        let (a, b) = (i as f32 / n as f32, j as f32 / n as f32); let c = 1.0 - a - b;
        let x = a * w[0][0] + b * w[1][0] + c * w[2][0]; let y = a * w[0][1] + b * w[1][1] + c * w[2][1]; let z = a * w[0][2] + b * w[1][2] + c * w[2][2];
        let hr = ribbon.hat(x as f64, y as f64, polyline); if !hr.found { continue; }
        let dz = z as f64 - hr.height;
        if !(hr.lateral.abs() < 5.5 && 0.3 <= dz && dz <= 3.0) { continue; }
        if let Some(t) = tex {
            let u = a * uv[0][0] + b * uv[1][0] + c * uv[2][0]; let v = a * uv[0][1] + b * uv[1][1] + c * uv[2][1];
            let (tw, th) = (t.w as i64, t.h as i64);
            let px = ((u * tw as f32).floor() as i64).rem_euclid(tw); let py = ((v * th as f32).floor() as i64).rem_euclid(th);
            if t.px[(4 * (py * tw + px) + 3) as usize] < 0x0a { continue; }
        }
        lo = lo.min(hr.lateral); hi = hi.max(hr.lateral);
    } }
    if lo <= hi { Some((lo, hi)) } else { None }
}

pub fn draw_tris(tdo: &[u8], dat: &Dat, ribbon: &TrackSurface, polyline: bool, tex: &mut dyn FnMut(&str) -> Option<std::rc::Rc<racer_data::mip::Rgba>>) -> Vec<racer_data::parse3do::Tri> {
    draw_tris_src(tdo, dat, ribbon, polyline, tex).0
}

pub fn draw_tris_src(tdo: &[u8], dat: &Dat, ribbon: &TrackSurface, polyline: bool, tex: &mut dyn FnMut(&str) -> Option<std::rc::Rc<racer_data::mip::Rgba>>) -> (Vec<racer_data::parse3do::Tri>, Vec<u32>) {
    let Ok(pls) = classic_placements(tdo) else { return (vec![], vec![]) };
    let mut cache: std::collections::HashMap<String, Option<Vec<racer_data::parse3do::Tri>>> = Default::default();
    let mut out = vec![];
    let mut src: Vec<u32> = vec![];
    for (pi, (nm, t)) in pls.iter().enumerate() {
        let low = nm.to_lowercase();
        if VEIL_HIDE.contains(&low.as_str()) || low.starts_with("treesrb") || loose_person(&low) { continue; }
        let mesh = cache.entry(low.clone()).or_insert_with(|| {
            let b = dat.file(format!("{low}.3do").as_bytes())?;
            let p = parse_3do_bytes(b, std::path::Path::new(&format!("/dev/null/{low}.3do")), &ParseOpts::default()).ok()?;
            Some(dedup(&p.mesh.tris).into_iter().cloned().collect())
        });
        let Some(mesh) = mesh.as_ref().filter(|m| !m.is_empty()) else { continue };
        let (mut lo3, mut hi3, mut loh, mut hih) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
        for tr in mesh { for p in &tr.p { lo3 = lo3.min(p[2]); hi3 = hi3.max(p[2]); loh = loh.min(p[0]).min(p[1]); hih = hih.max(p[0]).max(p[1]); } }
        if (hi3 - lo3) < 0.5 && (hih - loh) < 6.0 { continue; }
        let m = placemat(t);
        let ap = |q: [f32; 3]| -> [f32; 3] { std::array::from_fn(|r| (((m[r][0] * q[0] as f64 + m[r][1] * q[1] as f64) + m[r][2] * q[2] as f64) + m[r][3]) as f32) };
        let rn = |q: [f32; 3]| -> [f32; 3] { std::array::from_fn(|r| (((m[r][0] * q[0] as f64 + m[r][1] * q[1] as f64) + m[r][2] * q[2] as f64)) as f32) };
        let (mut xs, mut ys, mut zs) = (vec![], vec![], vec![]);
        for tr in mesh { for q in &tr.p { let w = ap(*q); xs.push(w[0]); ys.push(w[1]); zs.push(w[2]); } }
        let (mut ocx, mut ocy, mut ocz, mut objext) = (0f32, 0f32, 0f32, 1f32);
        if !xs.is_empty() {
            for v in [&mut xs, &mut ys, &mut zs] { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); }
            let md = |v: &Vec<f32>| v[(v.len() + 1) / 2 - 1];
            let q95 = |v: &Vec<f32>| v[((0.95 * v.len() as f64).ceil() as usize).clamp(1, v.len()) - 1];
            let q05 = |v: &Vec<f32>| v[((0.05 * v.len() as f64).ceil() as usize).clamp(1, v.len()) - 1];
            ocx = md(&xs); ocy = md(&ys); ocz = md(&zs);
            objext = ((q95(&xs) - q05(&xs)).max(q95(&ys) - q05(&ys)).max(q95(&zs) - q05(&zs)).max(1f32)) / 2.0;
        }
        for tr in mesh {
            let w = [ap(tr.p[0]), ap(tr.p[1]), ap(tr.p[2])];
            let e = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
            let emax = e(w[1], w[0]).max(e(w[2], w[1])).max(e(w[0], w[2]));
            let far = w.iter().fold(0f32, |f, p| f.max((p[0] - ocx).abs()).max((p[1] - ocy).abs()).max((p[2] - ocz).abs()));
            if far > 3f32 * objext + 20f32 || emax > 400f32 { continue; }
            let (cgx, cgy, cgz) = ((w[0][0] + w[1][0] + w[2][0]) / 3.0, (w[0][1] + w[1][1] + w[2][1]) / 3.0, (w[0][2] + w[1][2] + w[2][2]) / 3.0);
            let hr = ribbon.hat(cgx as f64, cgy as f64, polyline);
            let lt = tr.tex.to_lowercase();
            if hr.found && hr.lateral.abs() < 5.0 && (cgz as f64 - hr.height).abs() < 3.0 && !BRIDGE_TEX.contains(&lt.as_str()) { continue; }
            let (ux, uy, uz) = (w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]); let (vx, vy, vz) = (w[2][0] - w[0][0], w[2][1] - w[0][1], w[2][2] - w[0][2]);
            let nz = ux * vy - uy * vx;
            let nl = (((uy * vz - uz * vy).powi(2) + (uz * vx - ux * vz).powi(2)) + nz.powi(2)).sqrt();
            if lt == "pitrim" && hr.found && 1300.0 < hr.lapdist && hr.lapdist < 1800.0 && hr.lateral < -2.0 { continue; }
            if nl > 1e-6 && nz.abs() / nl <= 0.4 && hr.found {
                let hv: Vec<_> = (0..3).map(|k| ribbon.hat(w[k][0] as f64, w[k][1] as f64, polyline)).collect();
                if hv.iter().all(|h| h.found) {
                    let llo = hv.iter().map(|h| h.lateral).fold(f64::INFINITY, f64::min); let lhi = hv.iter().map(|h| h.lateral).fold(f64::NEG_INFINITY, f64::max);
                    let zlo = w[0][2].min(w[1][2]).min(w[2][2]) as f64 - hr.height; let zhi = w[0][2].max(w[1][2]).max(w[2][2]) as f64 - hr.height;
                    if lhi > -5.5 && llo < 5.5 && zlo < 3.0 && zhi > 1.5 {
                        let img = tex(&tr.tex);
                        let sp = veil_opaque_span(&w, &tr.uv, img.as_deref(), ribbon, polyline);
                        let clear = sp.map_or(true, |s| !(s.0 < 0.0 && 0.0 < s.1));
                        if !clear { continue; }
                    }
                }
            }
            if nl > 1e-6 && nz / nl < -0.5 && hr.found && 5.0 < hr.lateral.abs() && hr.lateral.abs() < 30.0 && cgz as f64 > hr.height + 3.0 { continue; }
            out.push(racer_data::parse3do::Tri { p: w, n: [rn(tr.n[0]), rn(tr.n[1]), rn(tr.n[2])], uv: tr.uv, tex: tr.tex.clone(), col: tr.col, flat: tr.flat, ptype: tr.ptype });
            src.push(pi as u32);
        }
    }
    (out, src)
}
