// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::line::{build_line, BuildOpts, Line};
use racer_glue::classic::ClassicWalls;
use racer_glue::classicwall::WallTable;

pub fn read_lp_dlat(path: &std::path::Path) -> Option<Vec<f64>> {
    let b = std::fs::read(path).ok()?;
    if b.len() < 8 { return None; }
    let n = u32::from_le_bytes(b[4..8].try_into().ok()?) as usize;
    if b.len() != 8 + 20 * n { return None; }
    Some((0..n).map(|i| f32::from_le_bytes(b[8 + 20 * i + 8..8 + 20 * i + 12].try_into().unwrap()) as f64).collect())
}

#[derive(Clone, Copy, PartialEq)]
enum Kind { Road, Near, Lane, Narrow }

struct Cls { step: f64, n: usize, lat: Vec<f64>, sg: Vec<f64>, road: Vec<Option<(f64, f64)>>, kind: Vec<Option<Kind>>, ok: Vec<usize>, sec_: Vec<usize>, f_: Vec<f64> }

fn classify(cline: &Line, walls: &ClassicWalls, tab: &WallTable, dl: &[f64], margin: f64, inner: f64, narrow: f64) -> Cls {
    let step = 2.0f64;
    let n = ((cline.total / step).floor() as usize).max(1);
    let mut c = Cls { step, n, lat: vec![f64::NAN; n], sg: vec![0.0; n], road: vec![None; n], kind: vec![None; n], ok: vec![], sec_: vec![0usize; n], f_: vec![0.0; n] };
    let nn = dl.len() as i64;
    if nn == 0 { return c; }
    let seclen = &tab.seclen;
    let mut c0 = Vec::with_capacity(seclen.len()); let mut acc = 0.0;
    for l in seclen { acc += l; c0.push(acc - l); }
    let lap = acc;
    let racelat = |sec: usize, f: f64| dl[(racer_ai::rint((c0[sec - 1] + f * seclen[sec - 1]) / lap * nn as f64) as i64).rem_euclid(nn) as usize];
    let fi = |sec: usize, f: f64, lat: f64| tab.free_interval(sec, f, lat, lat);
    let sub = tab.ref_sub as f64;
    let locate = |x: f64, z: f64| walls.locate_any_u(x, z).map(|r| { let node = r.4; (((node - 1) / tab.ref_sub + 1), ((((node - 1) % tab.ref_sub) as f64) + r.5) / sub, r.0) });
    let (lat, sg, sec_, f_) = (&mut c.lat, &mut c.sg, &mut c.sec_, &mut c.f_);
    for k in 0..n {
        let s = k as f64 * step;
        let p0 = cline.pose_at(s, 0.0); let p1 = cline.pose_at(s, 1.0);
        let (Some(l0), Some(l1)) = (locate(p0.0, p0.2), locate(p1.0, p1.2)) else { continue };
        if l0.0 != l1.0 { continue; }
        let g = l1.2 - l0.2; if g.abs() < 0.5 { continue; }
        lat[k] = l0.2; sg[k] = g; sec_[k] = l0.0; f_[k] = l0.1;
    }
    let ok: Vec<usize> = (0..n).filter(|&k| lat[k].is_finite()).collect();
    if ok.is_empty() { return c; }
    let same = |sgn: f64| ok.iter().filter(|&&k| { let a = fi(sec_[k], f_[k], lat[k]); let b = fi(sec_[k], f_[k], sgn * racelat(sec_[k], f_[k])); a.0 == b.0 && a.1 == b.1 }).count();
    let sgn = if same(1.0) >= same(-1.0) { 1.0 } else { -1.0 };
    if std::env::var("RACER_SESSION_ADDEBUG").is_ok() { eprintln!("  [adline] n {n} located {} same(+1) {} same(-1) {} tab sgn {} sub {} nsec {} lap {lap:.1} ndl {nn}", ok.len(), same(1.0), same(-1.0), tab.sgn, tab.ref_sub, seclen.len()); }
    if std::env::var("RACER_SESSION_ADDEBUG").is_ok() { for k in (160..230).step_by(5) { if lat[k].is_finite() { let a = fi(sec_[k], f_[k], lat[k]); let b = fi(sec_[k], f_[k], racelat(sec_[k], f_[k])); eprintln!("  [adline] s {} sec {} f {:.2} lat {:.2} fi(lat) [{:.2},{:.2}] racelat {:.2} fi(race) [{:.2},{:.2}]", k * 2, sec_[k], f_[k], lat[k], a.0, a.1, racelat(sec_[k], f_[k]), b.0, b.1); } } }
    let (road, kind) = (&mut c.road, &mut c.kind);
    for &k in &ok {
        let (lo, hi, _, _) = fi(sec_[k], f_[k], sgn * racelat(sec_[k], f_[k]));
        if !(lo.is_finite() && hi.is_finite() && hi - lo > 2.0 * margin + 1.0) { continue; }
        road[k] = Some((lo, hi));
        let (wlo, whi, _, _) = fi(sec_[k], f_[k], lat[k]);
        kind[k] = Some(if lo + inner <= lat[k] && lat[k] <= hi - inner { Kind::Road } else if wlo == lo && whi == hi { Kind::Near } else if whi - wlo >= narrow { Kind::Lane } else { Kind::Narrow });
    }
    if std::env::var("RACER_SESSION_ADDEBUG").is_ok() { let c = |kd: Kind| kind.iter().filter(|x| **x == Some(kd)).count(); eprintln!("  [adline] road {} near {} lane {} narrow {} kinds-set {}", c(Kind::Road), c(Kind::Near), c(Kind::Lane), c(Kind::Narrow), kind.iter().filter(|x| x.is_some()).count()); }
    c.ok = ok;
    c
}

pub fn offsets(cline: &Line, walls: &ClassicWalls, tab: &WallTable, dl: &[f64]) -> (f64, Vec<f64>) {
    let (margin, inner, narrow, hold, ramp) = (2.5f64, 1.0f64, 9.0f64, 120.0f64, 120.0f64);
    let Cls { step, n, lat, sg, road, kind, ok, .. } = classify(cline, walls, tab, dl, margin, inner, narrow);
    let mut off = vec![0.0; n];
    if ok.is_empty() { return (step, off); }
    let want = |k: usize| { let (lo, hi) = road[k].unwrap(); lat[k].max(lo + margin).min(hi - margin) };
    let mut tg: Vec<Option<f64>> = vec![None; n];
    let ni = n as i64; let m1 = |k: i64| (k.rem_euclid(ni)) as usize;
    for k in 0..n {
        if !matches!(kind[k], Some(Kind::Near) | Some(Kind::Narrow)) { continue; }
        tg[k] = Some(want(k)); let mut j = m1(k as i64 - 1);
        while kind[j] == Some(Kind::Lane) && tg[j].is_none() { tg[j] = Some(want(j)); j = m1(j as i64 - 1); }
    }
    if tg.iter().all(|x| x.is_none()) { return (step, off); }
    let nh = racer_ai::rint(hold / step) as usize;
    let keys: Vec<usize> = (0..n).filter(|&k| tg[k].is_some()).collect();
    for &k in &keys { for d in [-1i64, 1] {
        if tg[m1(k as i64 + d)].is_some() { continue; }
        let v = tg[k].unwrap(); let mut j = m1(k as i64 + d);
        for _ in 0..nh {
            let Some((lo, hi)) = road[j] else { break };
            if !(tg[j].is_none() && lo + margin <= v && v <= hi - margin) { break; }
            tg[j] = Some(v); j = m1(j as i64 + d);
        }
    } }
    let nr = racer_ai::rint(ramp / step) as i64;
    for &k in &ok {
        if !(-nr..=nr).any(|d| tg[m1(k as i64 + d)].is_some()) { continue; }
        let (mut m, mut c) = (0.0, 0usize);
        for d in -nr..=nr { let j = m1(k as i64 + d); if !lat[j].is_finite() { continue; } m += tg[j].unwrap_or(lat[j]); c += 1; }
        off[k] = (m / c as f64 - lat[k]) / sg[k];
    }
    (step, off)
}

pub fn line(cline: &Line, off: &(f64, Vec<f64>)) -> Option<Line> {
    if off.1.iter().all(|&o| o == 0.0) { return None; }
    let pts: Vec<(f64, f64)> = off.1.iter().enumerate().map(|(k, &o)| { let p = cline.pose_at(k as f64 * off.0, o); (p.0, p.2) }).collect();
    Some(build_line(&pts, &|_, _| 0.0, &BuildOpts::default()))
}

pub fn fork_line(cline: &Line, walls: &ClassicWalls, tab: &WallTable, dl: &[f64], off: &(f64, Vec<f64>)) -> Option<(Line, Vec<(f64, f64)>)> {
    let (margin, inner, narrow, pad, maxrun) = (2.5f64, 1.0f64, 9.0f64, 60.0f64, 400.0f64);
    let c = classify(cline, walls, tab, dl, margin, inner, narrow);
    if c.ok.is_empty() || off.1.len() != c.n || off.0 != c.step { return None; }
    let (n, step) = (c.n, c.step); let ni = n as i64; let m1 = |k: i64| (k.rem_euclid(ni)) as usize;
    let dbg = std::env::var("RACER_SESSION_ADDEBUG").is_ok();
    let mut tgt: Vec<Option<f64>> = vec![None; n]; let mut seen = vec![false; n]; let mut spans = vec![];
    let np = racer_ai::rint(pad / step) as i64;
    for k0 in 0..n {
        if c.kind[k0] != Some(Kind::Lane) || seen[k0] { continue; }
        let (mut a, mut b) = (k0 as i64, k0 as i64);
        while c.kind[m1(a - 1)] == Some(Kind::Lane) && b - a < ni { a -= 1; }
        while c.kind[m1(b + 1)] == Some(Kind::Lane) && b - a < ni { b += 1; }
        for j in a..=b { seen[m1(j)] = true; }
        let len = (b - a + 1) as f64 * step;
        let side = |from: i64, d: i64| (1..=10).map(|q| from + d * q).find(|&j| c.kind[m1(j)].is_some()).and_then(|j| c.kind[m1(j)]);
        let (ka, kb) = (a - np, b + np);
        let road_pt = |j: i64| c.kind[m1(j)] == Some(Kind::Road) && c.road[m1(j)].is_some();
        let clear = (ka..=kb).all(|j| off.1[m1(j)] == 0.0 && c.kind[m1(j)] != Some(Kind::Near) && c.kind[m1(j)] != Some(Kind::Narrow));
        let ok = len <= maxrun && side(a, -1) == Some(Kind::Road) && side(b, 1) == Some(Kind::Road) && road_pt(ka) && road_pt(kb) && clear;
        if dbg { eprintln!("  [adline] lane run s {:.0}..{:.0} ({len:.0} m): {}", m1(a) as f64 * step, m1(b) as f64 * step, if ok { "a detour, bypassed" } else { "driven as it is" }); }
        if !ok { continue; }
        let (la, lb) = (c.lat[m1(ka)], c.lat[m1(kb)]);
        for j in ka + 1..kb {
            let u = m1(j); let t = (j - ka) as f64 / (kb - ka) as f64;
            let mut v = la + (lb - la) * t;
            if let Some((lo, hi)) = c.road[u] { v = v.max(lo + margin).min(hi - margin); }
            tgt[u] = Some(v);
        }
        spans.push((m1(ka) as f64 * step, m1(kb) as f64 * step));
    }
    if spans.is_empty() { return None; }
    let latat = |x: f64, z: f64| walls.locate_any_u(x, z).map(|r| r.0);
    let place = |x0: f64, z0: f64, want: f64| -> Option<(f64, f64)> {
        let (mut x, mut z) = (x0, z0); let e = 0.5;
        for _ in 0..4 {
            let (l, lx1, lx0, lz1, lz0) = (latat(x, z)?, latat(x + e, z)?, latat(x - e, z)?, latat(x, z + e)?, latat(x, z - e)?);
            let (gx, gz) = ((lx1 - lx0) / (2.0 * e), (lz1 - lz0) / (2.0 * e)); let g2 = gx * gx + gz * gz;
            if !(g2 > 0.5 && g2 < 2.0) { return None; }
            let d = want - l; x += d * gx / g2; z += d * gz / g2;
            if d.abs() < 0.01 { break; }
        }
        let l = latat(x, z)?; if (l - want).abs() > 0.25 { None } else { Some((x, z)) }
    };
    let mut pts = Vec::with_capacity(n);
    for k in 0..n {
        let s = k as f64 * step;
        let p = cline.pose_at(s, off.1[k]);
        let q = tgt[k].and_then(|v| { let p0 = cline.pose_at(s, 0.0); place(p0.0, p0.2, v) });
        if tgt[k].is_some() && q.is_none() { if dbg { eprintln!("  [adline] detour point s {s:.0} not placed: the detour dropped"); } return None; }
        pts.push(q.unwrap_or((p.0, p.2)));
    }
    if let Some((a, b)) = std::env::var("RACER_SESSION_ADDEBUG_AT").ok().and_then(|r| r.split_once(':').map(|(a, b)| (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0)))) {
        for k in 0..n { let s = k as f64 * step; if s < a || s > b || (k % 2) != 0 { continue; }
            let kd = match c.kind[k] { Some(Kind::Road) => "road", Some(Kind::Near) => "near", Some(Kind::Lane) => "lane", Some(Kind::Narrow) => "narrow", None => "-" };
            eprintln!("  [adline@] s {s:.0} lat {:.2} road {:?} kind {kd} target {:?} at ({:.1}, {:.1})", c.lat[k], c.road[k].map(|r| ((r.0 * 100.0).round() / 100.0, (r.1 * 100.0).round() / 100.0)), tgt[k].map(|v| (v * 100.0).round() / 100.0), pts[k].0, pts[k].1);
        }
    }
    Some((build_line(&pts, &|_, _| 0.0, &BuildOpts::default()), spans))
}
