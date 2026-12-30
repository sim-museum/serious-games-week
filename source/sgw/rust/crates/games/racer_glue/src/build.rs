// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::*;
use crate::{clamp, max};
use racer_data::surface::{mod1, TrackSurface};
use racer_data::trackbuild::{build_surface, SurfaceOpts};
use racer_data::trihat::{hypot, TriangleHAT};
use racer_data::trk::{jmod, searchsortedlast, TrkAlt};
use racer_phys::jmath::expo::exp;

fn med(v: &[f64]) -> f64 {
    if v.is_empty() { return 0.0; }
    let mut u = v.to_vec();
    u.sort_by(|a, b| a.partial_cmp(b).unwrap());
    u[(u.len() + 1) / 2 - 1]
}

pub fn calibrate(alt: &TrkAlt, ribbon: &TrackSurface, terrain: &TriangleHAT) -> TrkCal {
    let laplen = ribbon.lap_length;
    if (alt.total - laplen).abs() > 0.02 * laplen { return TrkCal { on: false, sign: 1.0, off: 0.0, sscale: 1.0 }; }
    let n = ribbon.pos.len();
    let (mut r1, mut rm, mut off0): (Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![]);
    for i in (0..n).step_by(6) {
        let (p, q, s) = (ribbon.pos[i], ribbon.perp[i], ribbon.lapdist[i]);
        let h0 = terrain.hat3d(p[0], p[2], f64::INFINITY);
        if h0.2 { off0.push(h0.0 - alt.height(s, 0.0)); }
        for lat in [-4.0, 4.0] {
            let hm = terrain.hat3d(p[0] + lat * q[0], p[2] + lat * q[2], f64::INFINITY);
            if !hm.2 { continue; }
            let o = off0.last().copied().unwrap_or(0.0);
            r1.push((hm.0 - alt.height(s, lat) - o).abs());
            rm.push((hm.0 - alt.height(s, -lat) - o).abs());
        }
    }
    let off = med(&off0);
    let sign = if med(&r1) <= med(&rm) { 1.0 } else { -1.0 };
    TrkCal { on: true, sign, off, sscale: 1.0 }
}

pub fn corr_table(alt: &TrkAlt, cal: &TrkCal, sscale: f64, ribbon: &TrackSurface, terrain: &TriangleHAT, layer: bool) -> Corr {
    let laplen = ribbon.lap_length;
    let n = 8usize.max((laplen / 2.0).round_ties_even() as usize);
    let ds = laplen / n as f64;
    let (ld, np) = (&ribbon.lapdist, ribbon.pos.len());
    let mut raw = vec![f64::NAN; n * 5];
    for i in 1..=n {
        let s = (i - 1) as f64 * ds;
        let k = searchsortedlast(ld, s).clamp(1, np - 1);
        let fr = (s - ld[k - 1]) / max(ld[k] - ld[k - 1], 1e-6);
        let (p, q, pp) = (ribbon.pos[k - 1], ribbon.pos[k], ribbon.perp[k - 1]);
        let x = p[0] + (q[0] - p[0]) * fr; let z = p[2] + (q[2] - p[2]) * fr;
        for (j, &lat) in TRK_CORR_LAT.iter().enumerate() {
            let hs = alt.height(s * sscale, cal.sign * lat) + cal.off;
            let (qx, qz) = (x + lat * pp[0], z + lat * pp[2]);
            let mut h = terrain.hat3d(qx, qz, hs + 3.0);
            if !h.2 { h = terrain.hat3d(qx, qz, f64::INFINITY); }
            if layer && h.2 {
                let top = h.0; let mut best = h; let mut cur = top;
                for _ in 0..3 {
                    let h2 = terrain.hat3d(qx, qz, cur - 0.55);
                    if !(h2.2 && top - h2.0 < 0.6) { break; }
                    cur = h2.0;
                    if (cur - hs).abs() < (best.0 - hs).abs() { best = h2; }
                }
                if best != h && (best.0 - hs).abs() < (top - hs).abs() - 0.05 { h = best; }
            }
            if h.2 { raw[i - 1 + n * j] = h.0 - hs; }
        }
    }
    let sig = 8.0f64; let kw = (3.0 * sig / ds).ceil() as i64;
    let w: Vec<f64> = (-kw..=kw).map(|m| { let u = m as f64 * ds / sig; exp(-0.5 * (u * u)) }).collect();
    let mut t = vec![0.0; n * 5];
    for j in 0..5 {
        for i in 1..=n {
            let (mut a, mut b) = (0.0, 0.0);
            for m in -kw..=kw {
                let v = raw[mod1(i as i64 + m, n) - 1 + n * j];
                if v.is_nan() { continue; }
                a += w[(m + kw) as usize] * v; b += w[(m + kw) as usize];
            }
            t[i - 1 + n * j] = if b > 0.0 { a / b } else { 0.0 };
        }
    }
    let kc = (10.0 / ds).round_ties_even() as i64;
    let mut cf = vec![1.0; n * 5];
    for j in 0..5 {
        for i in 1..=n {
            let mut mx = 0.0;
            for m in -kc..=kc {
                let ix = mod1(i as i64 + m, n) - 1 + n * j;
                let v = raw[ix];
                if !v.is_nan() { mx = max(mx, (v - t[ix]).abs()); }
            }
            cf[i - 1 + n * j] = clamp(1.0 - (mx - 0.3) / 0.5, 0.0, 1.0);
        }
    }
    Corr { ds, n, t, cf }
}

pub fn simd_sum(w: &[f64], lanes: usize) -> f64 {
    if w.len() < 16 || lanes <= 1 { let mut s = w[0]; for x in &w[1..] { s += *x; } return s; }
    let mut acc = vec![0.0; lanes]; let rest = &w[2..]; let nv = rest.len() / lanes * lanes;
    for (k, x) in rest[..nv].iter().enumerate() { acc[k % lanes] += *x; }
    let mut v = w[0] + w[1];
    let mut tot = if lanes == 4 { (acc[0] + acc[2]) + (acc[1] + acc[3]) } else { acc.iter().sum::<f64>() };
    tot += 0.0; v += tot;
    for x in &rest[nv..] { v += *x; }
    v
}

fn gauss_weights(si: f64, lanes: usize) -> (i64, Vec<f64>) {
    let wi = (3.0 * si).ceil() as i64;
    let mut w: Vec<f64> = (-wi..=wi).map(|q| { let u = q as f64 / si; exp(-(u * u) / 2.0) }).collect();
    let s = simd_sum(&w, lanes);
    for x in w.iter_mut() { *x /= s; }
    (wi, w)
}

pub fn ground_ribbon(aligned: &[(f64, f64)], terrain: &TriangleHAT, sigma: f64, lanes: usize) -> TrackSurface {
    let n = aligned.len();
    let mut ds = 0.0;
    for i in 1..=n { let j = mod1(i as i64 + 1, n); ds += hypot(aligned[j - 1].0 - aligned[i - 1].0, aligned[j - 1].1 - aligned[i - 1].1); }
    let ds = ds / n as f64;
    let si = max(sigma / ds, 0.5);
    let (wi, w) = gauss_weights(si, lanes);
    let q: Vec<(f64, f64)> = (1..=n).map(|i| {
        let (mut sx, mut sz) = (0.0, 0.0);
        for k in -wi..=wi { let p = aligned[mod1(i as i64 + k, n) - 1]; let wk = w[(k + wi) as usize]; if k == -wi { sx = wk * p.0; sz = wk * p.1; } else { sx += wk * p.0; sz += wk * p.1; } }
        (sx, sz)
    }).collect();
    build_surface(&q, terrain, &SurfaceOpts::default()).unwrap()
}

pub fn ground_drift(ribbon: &TrackSurface, g: &TrackSurface, sigma: f64, polyline: bool, lanes: usize) -> (f64, Vec<f64>) {
    let k = ribbon.lap_length / g.lap_length;
    let n = g.lapdist.len(); let l = ribbon.lap_length;
    let mut d: Vec<f64> = (0..n).map(|i| {
        let p = g.pos[i]; let h = ribbon.hat(p[0], p[2], polyline);
        if h.found { jmod(h.lapdist - k * g.lapdist[i] + l / 2.0, l) - l / 2.0 } else { f64::NAN }
    }).collect();
    let ok: Vec<usize> = (0..n).filter(|&i| d[i].is_finite()).collect();
    for i in 0..n {
        if d[i].is_finite() { continue; }
        let (mut bj, mut bd) = (ok[0], usize::MAX);
        for &j in &ok { let dd = j.abs_diff(i).min(n - j.abs_diff(i)); if dd < bd { bd = dd; bj = j; } }
        d[i] = d[bj];
    }
    let si = max(sigma / (l / n as f64), 0.5);
    let (wi, w) = gauss_weights(si, lanes);
    let ds: Vec<f64> = (1..=n).map(|i| {
        let mut s = 0.0;
        for q in -wi..=wi { let t = w[(q + wi) as usize] * d[mod1(i as i64 + q, n) - 1]; if q == -wi { s = t } else { s += t } }
        s
    }).collect();
    (k, ds)
}

impl Ground {
    pub fn build(cfg: GroundCfg, terrain: TriangleHAT, aligned: &[(f64, f64)], alt: TrkAlt, roadhat: Option<TriangleHAT>, kerbhat: Option<TriangleHAT>,
                 objground: Option<TriangleHAT>, lanes: usize) -> Ground {
        let trksurf = build_surface(aligned, &terrain, &SurfaceOpts::default()).unwrap();
        let laplen = trksurf.lap_length;
        let mut cal = calibrate(&alt, &trksurf, &terrain);
        let corr_on = cal.on;
        let sscale = if corr_on { alt.total / laplen } else { cal.sscale };
        cal.sscale = sscale;
        let corr = if corr_on { corr_table(&alt, &cal, sscale, &trksurf, &terrain, true) } else { Corr { ds: 1.0, n: 1, t: vec![0.0; 5], cf: vec![1.0; 5] } };
        let trksurf_g = ground_ribbon(aligned, &terrain, 10.0, lanes);
        let (g_k, g_d) = ground_drift(&trksurf, &trksurf_g, 10.0, cfg.polyline, lanes);
        Ground { cfg, terrain, roadhat, kerbhat, objground, trksurf, trksurf_g, g_d, g_k, alt, cal, corr_on, corr, laplen }
    }
}

impl Ground {
    pub fn build_for_test(cfg: GroundCfg, terrain: TriangleHAT, aligned: &[(f64, f64)], alt: TrkAlt, lanes: usize) -> Ground {
        Ground::build(cfg, terrain, aligned, alt, None, None, None, lanes)
    }
}

use racer_data::trackbuild::{build_hat, HatOpts, MeshTri};
use std::collections::{HashMap, HashSet};

pub fn road_tex(lt: &str) -> bool {
    lt.contains("asp") || lt.starts_with("groove") || lt.starts_with("curb") || lt.starts_with("kerb") || ["sline", "sgrid", "start"].contains(&lt)
        || lt.starts_with("atog") || lt.starts_with("a_l_g") || lt == "concrete" || lt.starts_with("borcem") || lt == "asfa" || lt == "griline"
}
fn hat_exclude() -> HashSet<String> { ["br_under", "villone"].iter().map(|s| s.to_string()).collect() }
fn monza_road_pred(lt: &str) -> bool { lt.contains("asp") || lt.starts_with("groove") || lt.starts_with("kerb") }

pub fn road_hat(mesh: &[MeshTri], monza: bool) -> Option<TriangleHAT> {
    if mesh.iter().filter(|t| road_tex(&t.tex.to_lowercase())).count() < 200 { return None; }
    let ex = |lt: &str| !road_tex(lt);
    Some(build_hat(mesh, &HatOpts { exclude: hat_exclude(), exclude_pred: Some(&ex), drop_overpass: monza, road_pred: if monza { Some(&monza_road_pred) } else { None }, ..Default::default() }).unwrap())
}
pub fn kerb_hat(mesh: &[MeshTri]) -> Option<TriangleHAT> {
    let is_kerb = |lt: &str| lt.starts_with("curb") || lt.starts_with("kerb");
    if !mesh.iter().any(|t| is_kerb(&t.tex.to_lowercase())) { return None; }
    let ex = |lt: &str| !is_kerb(lt);
    Some(build_hat(mesh, &HatOpts { exclude: hat_exclude(), exclude_pred: Some(&ex), ..Default::default() }).unwrap())
}
pub fn band_drop(bandtag: &Option<HashMap<[i32; 3], i32>>) -> impl Fn(&MeshTri) -> bool + '_ {
    move |t: &MeshTri| {
        let Some(bt) = bandtag else { return false };
        if bt.is_empty() { return false; }
        let k: [i32; 3] = std::array::from_fn(|j| (100.0 * (t.p[0][j] as f64 + t.p[1][j] as f64 + t.p[2][j] as f64)).round_ties_even() as i32);
        let tg = bt.get(&k).copied().unwrap_or(0);
        tg != 0 && (tg & 1) == 0
    }
}
pub fn terrain_from_mesh(mesh: &[MeshTri], bandtag: &Option<HashMap<[i32; 3], i32>>, monza: bool, aligned: &[(f64, f64)]) -> (TriangleHAT, TriangleHAT) {
    terrain_from_mesh_with(mesh, bandtag, monza, aligned, None)
}
pub fn terrain_from_mesh_with(mesh: &[MeshTri], bandtag: &Option<HashMap<[i32; 3], i32>>, monza: bool, aligned: &[(f64, f64)], scenery: Option<(&[u8], &racer_data::dat::Dat)>) -> (TriangleHAT, TriangleHAT) {
    let bd = band_drop(bandtag);
    let mk = |m: &[MeshTri]| build_hat(m, &HatOpts { exclude: hat_exclude(), drop_overpass: monza, road_pred: if monza { Some(&monza_road_pred) } else { None }, drop_tri: Some(&bd), ..Default::default() }).unwrap();
    let t0 = terrain0(mesh, bandtag, monza);
    let ribbon0 = build_surface(aligned, &t0, &SurfaceOpts::default()).unwrap();
    let keep = crate::roadcurve::drop_overhang(mesh, &ribbon0);
    let mesh2: Vec<MeshTri> = mesh.iter().zip(&keep).filter(|(_, k)| **k).map(|(t, _)| t.clone()).collect();
    let mut pts: Vec<(f64, f64)> = ribbon0.pos.iter().map(|p| (p[0], p[2])).collect();
    let mut hs: Vec<f64> = ribbon0.pos.iter().map(|p| p[1]).collect();
    if pts.len() > 2 && crate::hypot(pts[pts.len() - 1].0 - pts[0].0, pts[pts.len() - 1].1 - pts[0].1) < 0.5 { pts.pop(); hs.pop(); }
    let q = ribbon0.perp[0];
    let curved = crate::roadcurve::curve_mesh(&mesh2, &pts, (q[0], q[2]), 0.05, 2.0, &hs);
    let mut curved = curved;
    if let Some((tdo, dat)) = scenery { curved.extend(crate::scenery::sectri(tdo, dat, &ribbon0, false)); }
    let t1 = mk(&curved);
    (t0, t1)
}

pub fn curved_mesh(mesh: &[MeshTri], bandtag: &Option<HashMap<[i32; 3], i32>>, monza: bool, aligned: &[(f64, f64)]) -> Vec<MeshTri> {
    let t0 = terrain0(mesh, bandtag, monza);
    let ribbon0 = build_surface(aligned, &t0, &SurfaceOpts::default()).unwrap();
    let keep = crate::roadcurve::drop_overhang(mesh, &ribbon0);
    let mesh2: Vec<MeshTri> = mesh.iter().zip(&keep).filter(|(_, k)| **k).map(|(t, _)| t.clone()).collect();
    let mut pts: Vec<(f64, f64)> = ribbon0.pos.iter().map(|p| (p[0], p[2])).collect();
    let mut hs: Vec<f64> = ribbon0.pos.iter().map(|p| p[1]).collect();
    if pts.len() > 2 && crate::hypot(pts[pts.len() - 1].0 - pts[0].0, pts[pts.len() - 1].1 - pts[0].1) < 0.5 { pts.pop(); hs.pop(); }
    let q = ribbon0.perp[0];
    crate::roadcurve::curve_mesh(&mesh2, &pts, (q[0], q[2]), 0.05, 2.0, &hs)
}

pub fn curved_track(root: &std::path::Path, track: &str, parsed: &racer_data::parse3do::Mesh3do) -> Result<racer_data::parse3do::Mesh3do, String> {
    curved_track_lap(root, track, parsed).map(|r| r.0)
}
pub fn curved_track_lap(root: &std::path::Path, track: &str, parsed: &racer_data::parse3do::Mesh3do) -> Result<(racer_data::parse3do::Mesh3do, crate::lapwin::LapLine), String> {
    curved_track_sec(root, track, parsed).map(|r| (r.0, r.1))
}
pub fn curved_track_sec(root: &std::path::Path, track: &str, parsed: &racer_data::parse3do::Mesh3do) -> Result<(racer_data::parse3do::Mesh3do, crate::lapwin::LapLine, usize), String> {
    curved_track_banded(root, track, parsed, None).map(|r| (r.0, r.1, r.3.len()))
}
pub fn curved_track_banded(root: &std::path::Path, track: &str, parsed: &racer_data::parse3do::Mesh3do, band_groups: Option<&[i64]>) -> Result<(racer_data::parse3do::Mesh3do, crate::lapwin::LapLine, Option<std::collections::HashMap<[i32; 3], i32>>, Vec<u32>), String> {
    let td = TrackData::load(root, track)?;
    if td.mesh.len() != parsed.tris.len() { return Err(format!("{track}: the parse holds {} triangles, the track data {}", parsed.tris.len(), td.mesh.len())); }
    let monza = crate::objects::Flags::for_dir(track).monza;
    let (_a0, aligned) = aligned_pair(&td.trk, &td.mesh, &td.bandtag, monza)?;
    let t0 = terrain0(&td.mesh, &td.bandtag, monza);
    let ribbon0 = build_surface(&aligned, &t0, &SurfaceOpts::default()).map_err(|e| format!("{e:?}"))?;
    let keep = crate::roadcurve::drop_overhang(&td.mesh, &ribbon0);
    let kept: Vec<usize> = (0..keep.len()).filter(|&i| keep[i]).collect();
    let tris: Vec<racer_data::parse3do::Tri> = kept.iter().map(|&i| parsed.tris[i].clone()).collect();
    let mut pts: Vec<(f64, f64)> = ribbon0.pos.iter().map(|p| (p[0], p[2])).collect();
    let mut hs: Vec<f64> = ribbon0.pos.iter().map(|p| p[1]).collect();
    if pts.len() > 2 && crate::hypot(pts[pts.len() - 1].0 - pts[0].0, pts[pts.len() - 1].1 - pts[0].1) < 0.5 { pts.pop(); hs.pop(); }
    let q = ribbon0.perp[0];
    let (out, src) = crate::roadcurve::curve_tris(&tris, &pts, (q[0], q[2]), 0.05, 2.0, &hs);
    let mut groups: Vec<_> = src.iter().map(|&k| parsed.groups.get(kept[k]).copied().unwrap_or(0)).collect();
    let banded = band_groups.filter(|g| g.len() == parsed.groups.len()).map(|g| {
        let bg: Vec<i64> = src.iter().map(|&k| g.get(kept[k]).copied().unwrap_or(0)).collect();
        racer_data::parse3do::band_tags(&out, &bg)
    });
    let mut out = out;
    let mut secsrc: Vec<u32> = Vec::new();
    if td.nurb && std::env::var_os("RACER_NO_SCENERY").is_none() {
        let files = racer_data::folder::Folder::open(&root.join(track))?;
        let (sec, src) = crate::scenery::draw_tris_src(&td.tdo, &td.dat, &ribbon0, false, &mut |n: &str| files.texture(n));
        groups.extend(std::iter::repeat(0).take(sec.len()));
        secsrc = src;
        out.extend(sec);
    }
    let line = crate::lapwin::LapLine::new(&ribbon0.pos, &ribbon0.lapdist, ribbon0.lap_length);
    Ok((racer_data::parse3do::Mesh3do { tris: out, textures: parsed.textures.clone(), groups }, line, banded, secsrc))
}

pub fn terrain0(mesh: &[MeshTri], bandtag: &Option<HashMap<[i32; 3], i32>>, monza: bool) -> TriangleHAT {
    let bd = band_drop(bandtag);
    build_hat(mesh, &HatOpts { exclude: hat_exclude(), drop_overpass: monza, road_pred: if monza { Some(&monza_road_pred) } else { None }, drop_tri: Some(&bd), ..Default::default() }).unwrap()
}

pub fn aligned_centreline(trk: &[u8], mesh: &[MeshTri], bandtag: &Option<HashMap<[i32; 3], i32>>, monza: bool) -> Result<Vec<(f64, f64)>, String> {
    aligned_pair(trk, mesh, bandtag, monza).map(|p| p.1)
}
pub fn aligned_pair(trk: &[u8], mesh: &[MeshTri], bandtag: &Option<HashMap<[i32; 3], i32>>, monza: bool) -> Result<(Vec<(f64, f64)>, Vec<(f64, f64)>), String> {
    let cl = racer_data::trk::trk_centreline(trk, 20, true)?;
    let (hat, passes) = match road_hat(mesh, monza) { Some(h) => (h, 4), None => (terrain0(mesh, bandtag, monza), 1) };
    let a0 = racer_data::trackbuild::align_centreline(&cl, &hat);
    let re = racer_ai::recentre::recentre_on_road(&a0, &hat, passes);
    let al = racer_ai::recentre::smooth_recentre(&a0, &re, &hat);
    Ok((a0, al))
}

pub struct TrackData { pub mesh: Vec<MeshTri>, pub bandtag: Option<HashMap<[i32; 3], i32>>, pub trk: Vec<u8>, pub tdo: Vec<u8>, pub dat: racer_data::dat::Dat, pub nurb: bool }
impl TrackData {
    pub fn terrain(&self, monza: bool, aligned: &[(f64, f64)]) -> (TriangleHAT, TriangleHAT) {
        terrain_from_mesh_with(&self.mesh, &self.bandtag, monza, aligned, if self.nurb { Some((&self.tdo[..], &self.dat)) } else { None })
    }
    pub fn load(root: &std::path::Path, track: &str) -> Result<TrackData, String> {
        let dir = root.join(track);
        let datp = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|e| e.ok()).map(|e| e.path())
            .find(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()) == Some(format!("{track}.dat"))).ok_or_else(|| format!("{track}.dat not found"))?;
        let d = racer_data::dat::parse_dat(&datp, false)?;
        let loose = |ext: &str| -> Option<Vec<u8>> {
            let want = format!("{track}.{ext}");
            std::fs::read_dir(&dir).ok()?.filter_map(|e| e.ok()).map(|e| e.path()).find(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()) == Some(want.clone())).and_then(|p| std::fs::read(p).ok())
        };
        let tdo = match loose("3do") { Some(b) => b, None => d.file(format!("{track}.3do").as_bytes()).ok_or("no .3do in the archive")?.to_vec() };
        let trk = match loose("trk") { Some(b) => b, None => d.file(format!("{track}.trk").as_bytes()).ok_or("no .trk in the archive")?.to_vec() };
        let parsed = racer_data::parse3do::parse_3do_bytes(&tdo, &datp, &racer_data::parse3do::ParseOpts::default())?;
        let mesh = parsed.mesh.tris.iter().map(|t| MeshTri { p: t.p, tex: t.tex.clone() }).collect();
        Ok(TrackData { mesh, bandtag: parsed.bandtag, trk, tdo, dat: d, nurb: track == "nurburg" })
    }
}
