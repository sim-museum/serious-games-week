// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cfgbuild::{jnum, jvec};
use crate::glue_ground::GlueGround;
use crate::linebuild::{find_ci, read_lp};
use racer_ai::{atan2, cfg::Cfg, cos, jmod, jsign, line::rigid_refit, mod1, pitframe::PitFrame, rint, sin};
use serde_json::{json, Map, Value};
use std::path::Path;

const TRK: f64 = 19685.03937;
const REC: f64 = 3.0;
const PIT_CLR: f64 = 0.4;
const STALL_CLEAR: f64 = 2.4;
const STALL_EASE: f64 = 25.0;
const RETIRE_S: f64 = 15.0;
const HUMAN_STALLS: i64 = 1;

pub fn trk_sections(b: &[u8]) -> Result<(Vec<f64>, Vec<f64>, f64, f64), String> {
    let u32_ = |o: usize| -> Result<u32, String> { b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or_else(|| "BoundsError".to_string()) };
    let i32_ = |o: usize| -> Result<i32, String> { u32_(o).map(|v| v as i32) };
    let traces = u32_(12)? as usize; let sections = u32_(16)? as usize; let wallsize = u32_(20)? as usize;
    if traces == 0 || traces > 16 { return Err("BoundsError".into()); }
    let secbase = 28 + 64 + sections * 4 + 32 * traces * sections + wallsize;
    let altbase = 28 + 64 + sections * 4;
    let mut ctr = 0usize; let mut best = i32::MAX as i64 + 1;
    for t in 0..traces { let a = (i32_(28 + t * 4)? as i64).abs(); if a < best { best = a; ctr = t; } }
    let x = i32_(altbase + ctr * 32 + 24)? as f64 / TRK; let y = i32_(altbase + ctr * 32 + 28)? as f64 / TRK;
    let mut l = Vec::new(); let mut th = Vec::new();
    for s in 0..sections { l.push(i32_(secbase + s * 52 + 8)? as f64 / TRK); th.push(i32_(secbase + s * 52 + 12)? as f64 * (2.0 * std::f64::consts::PI) / 4294967296.0); }
    Ok((l, th, x, y))
}

struct Chain { s0: Vec<f64>, l: Vec<f64>, th0: Vec<f64>, kap: Vec<f64>, x0: Vec<f64>, y0: Vec<f64>, gx: f64, gy: f64, lap: f64 }
fn chain(l: &[f64], th: &[f64], mut x: f64, mut y: f64) -> Chain {
    let n = l.len(); let pi = std::f64::consts::PI;
    let wrap = |d: f64| if d > pi { d - 2.0 * pi } else if d < -pi { d + 2.0 * pi } else { d };
    let (mut s0, mut kap, mut x0, mut y0) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    for k in 0..n {
        if k > 0 { s0[k] = s0[k - 1] + l[k - 1]; }
        let dth = wrap(th[(mod1(k as i64 + 2, n as i64) - 1) as usize] - th[k]); kap[k] = dth / racer_ai::max(l[k], 1e-9);
        x0[k] = x; y0[k] = y;
        if dth.abs() < 1e-9 { x += l[k] * cos(th[k]); y += l[k] * sin(th[k]); }
        else { let r = l[k] / dth; x += r * (sin(th[k] + dth) - sin(th[k])); y += r * (cos(th[k]) - cos(th[k] + dth)); }
    }
    let lap = s0[n - 1] + l[n - 1];
    Chain { gx: x0[0] - x, gy: y0[0] - y, s0, l: l.to_vec(), th0: th.to_vec(), kap, x0, y0, lap }
}
impl Chain {
    fn sec(&self, s: f64) -> (usize, f64) { let sm = jmod(s, self.lap); let last = self.s0.partition_point(|&v| v <= sm); (last.clamp(1, self.l.len()) - 1, sm) }
    fn plane(&self, s: f64) -> (f64, f64, f64) {
        let (k, sm) = self.sec(s); let u = sm - self.s0[k]; let (t0, kp) = (self.th0[k], self.kap[k]);
        let (x, y);
        if (kp * u).abs() < 1e-9 { x = self.x0[k] + u * cos(t0); y = self.y0[k] + u * sin(t0); }
        else { let r = 1.0 / kp; x = self.x0[k] + r * (sin(t0 + kp * u) - sin(t0)); y = self.y0[k] + r * (cos(t0) - cos(t0 + kp * u)); }
        let f = sm / self.lap;
        (x + self.gx * f, y + self.gy * f, t0 + kp * u)
    }
    fn world(&self, t: &Tf, s: f64, d: f64) -> (f64, f64, f64) {
        let (mut x, mut y, th) = self.plane(s);
        x += -sin(th) * t.sgn * d; y += cos(th) * t.sgn * d;
        (t.a * x - t.b * y + t.tx, t.b * x + t.a * y + t.tz, th + atan2(t.b, t.a))
    }
}
struct Tf { a: f64, b: f64, tx: f64, tz: f64, sgn: f64 }

fn fit(p: &[(f64, f64)], q: &[(f64, f64)], sgn: f64) -> Tf {
    let n = p.len().min(q.len());
    let nf = n as f64;
    let (mut px, mut py, mut qx, mut qz) = (0.0, 0.0, 0.0, 0.0);
    for k in 0..n { px += p[k].0; } for k in 0..n { py += p[k].1; } for k in 0..n { qx += q[k].0; } for k in 0..n { qz += q[k].1; }
    let (px, py, qx, qz) = (px / nf, py / nf, qx / nf, qz / nf);
    let (mut sxx, mut sxy, mut spp) = (0.0, 0.0, 0.0);
    for k in 0..n { sxx += (p[k].0 - px) * (q[k].0 - qx) + (p[k].1 - py) * (q[k].1 - qz); }
    for k in 0..n { sxy += (p[k].0 - px) * (q[k].1 - qz) - (p[k].1 - py) * (q[k].0 - qx); }
    for k in 0..n { spp += (p[k].0 - px) * (p[k].0 - px) + (p[k].1 - py) * (p[k].1 - py); }
    let (a, b) = (sxx / spp, sxy / spp);
    Tf { a, b, tx: qx - (a * px - b * py), tz: qz - (b * px + a * py), sgn }
}

fn li(v: &[f64], s: f64) -> f64 {
    let n = v.len() as i64; let x = jmod(s, n as f64 * REC) / REC; let i = x.floor(); let u = x - i; let i = i as i64;
    v[i.rem_euclid(n) as usize] * (1.0 - u) + v[(i + 1).rem_euclid(n) as usize] * u
}

pub fn read_stalls(dir: &Path) -> Vec<(f64, f64)> {
    let Some(p) = find_ci(dir, "track.ini") else { return Vec::new() };
    let Ok(b) = std::fs::read(&p) else { return Vec::new() };
    let t = String::from_utf8_lossy(&b);
    let mut st: std::collections::BTreeMap<i64, (f64, f64)> = Default::default(); let mut sec = String::new();
    for l in t.lines() {
        let tr = l.trim_start();
        if let Some(h) = tr.strip_prefix('[') { if let Some(e) = h.find(']') { let name = h[..e].trim(); if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { sec = name.to_string(); continue; } } }
        if !sec.starts_with("pit_lane") { continue; }
        let Some(r) = tr.strip_prefix("stall_") else { continue };
        let k: String = r.chars().take_while(|c| c.is_ascii_digit()).collect(); if k.is_empty() { continue; }
        let Some(r) = r[k.len()..].trim_start().strip_prefix('=') else { continue };
        let mut it = r.trim_start().split_whitespace();
        let num = |s: Option<&str>| -> Option<f64> { let s = s?; let t: String = s.chars().take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.').collect(); t.parse().ok() };
        if let (Some(a), Some(b)) = (num(it.next()), num(it.next())) { st.entry(k.parse().unwrap_or(0)).or_insert((a, b)); }
    }
    st.into_values().collect()
}

pub fn read_lane_bounds(dir: &Path) -> Option<(f64, f64)> {
    let t = String::from_utf8_lossy(&std::fs::read(find_ci(dir, "track.ini")?).ok()?).into_owned();
    let mut sec = String::new();
    for l in t.lines() {
        let tr = l.trim();
        if let Some(h) = tr.strip_prefix('[') { sec = h.trim_end_matches(']').trim().to_string(); continue; }
        if !sec.starts_with("pit_lane") { continue; }
        let Some(r) = tr.strip_prefix("lane_bounds_dlong") else { continue };
        let r = r.trim_start().strip_prefix('=')?;
        let v: Vec<f64> = r.split(';').next()?.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        return (v.len() >= 2).then(|| (v[0], v[1]));
    }
    None
}

pub fn stall_step(nst: usize, nai: usize) -> i64 {
    if nai > 1 { 1i64.clamp(1, ((nst as i64 - 2 - HUMAN_STALLS).div_euclid(nai as i64 - 1)).max(1)) } else { 1 }
}

pub struct PitData { pub keys: Map<String, Value>, pub notes: Vec<String> }

pub fn build(dir: &Path, trk: &[u8], a0: &[(f64, f64)], al: &[(f64, f64)], g: &GlueGround, nai: usize) -> Result<Option<PitData>, String> {
    let gt = g.tables();
    let mut notes = vec![];
    let mut lp = Vec::new();
    for n in ["race", "minrace", "maxrace", "pass1", "pass2"] { match find_ci(dir, &format!("{n}.lp")).and_then(|p| read_lp(&p)) { Some(l) => lp.push(l), None => { notes.push(format!("no pit frame: {n}.lp missing")); return Ok(None); } } }
    if !gt.cal.on { notes.push("no pit frame: the track calibration is off".into()); return Ok(None); }
    let race_d = lp[0].dlat.clone(); let race_v: Vec<f64> = lp[0].v_tick.iter().map(|v| v * 36.0).collect();
    let pit = find_ci(dir, "pit.lp").and_then(|p| read_lp(&p));
    let (mut pit_in, mut pit_box, mut pit_end) = (f64::NAN, f64::NAN, f64::NAN);
    let (pit_d, pit_v): (Vec<f64>, Vec<f64>) = match &pit { Some(p) => (p.dlat.clone(), p.v_tick.iter().map(|v| v * 36.0).collect()), None => (vec![], vec![]) };
    if pit.is_some() {
        let n = pit_d.len();
        let mut k = n; while k > 1 && (pit_d[k - 2] - race_d[(k - 1).min(race_d.len()) - 1]).abs() > 3.0 { k -= 1; }
        pit_in = 3.0 * (k as f64 - 1.0);
        let mut kb = k; let mut best = pit_v[k - 1]; for j in k..=n { if pit_v[j - 1] < best { best = pit_v[j - 1]; kb = j; } }
        pit_box = 3.0 * (kb as f64 - 1.0);
        let mut ke = kb; while ke < n && (pit_d[ke] - pit_d[kb - 1]).abs() < 1.5 { ke += 1; }
        pit_end = 3.0 * (ke as f64 - 1.0);
    }
    let (l, th, x, y) = trk_sections(trk)?;
    let r0 = chain(&l, &th, x, y);
    let glap = 3.0 * race_d.len() as f64;
    let mut num = 0.0;
    { let mut i = 0usize; loop { let xx = i as f64 * 3.0; if xx > glap - 3.0 { break; }
        let k = r0.kap[r0.sec(xx * r0.lap / glap).0];
        if k.abs() > 1.0 / 150.0 { num += jsign(k) * li(&race_d, xx); }
        i += 1; } }
    let raw = racer_data::trk::trk_centreline(trk, 20, true)?;
    let a_ref = rigid_refit(a0, al);
    let tf = fit(&raw, &a_ref, if num >= 0.0 { 1.0 } else { -1.0 });
    let (mut lx, mut lz, mut ls) = (vec![], vec![], vec![]);
    { let mut i = 0usize; loop { let s = i as f64; if s > r0.lap - 1e-6 { break; } let w = r0.world(&tf, s, 0.0); lx.push(w.0); lz.push(w.1); ls.push(s); i += 1; } }
    let n3 = (r0.lap / 3.0).floor().max(1.0) as usize;
    let na = al.len() as i64;
    let mut raw_d = vec![0.0; n3]; let mut hint = 1i64; let mut nrej = 0usize;
    for i in 1..=n3 {
        let sa = (i as f64 - 1.0) * 3.0;
        let w0 = r0.world(&tf, sa, 0.0); let w1 = r0.world(&tf, sa, 1.0); let (ex, ez) = (w1.0 - w0.0, w1.1 - w0.1);
        let (mut bd, mut bp) = (f64::INFINITY, (w0.0, w0.1));
        let (lo, hi) = if i == 1 { (1, na) } else { (hint - 40, hint + 40) };
        for kk in lo..=hi {
            let k = mod1(kk, na); let j = if k == na { 1 } else { k + 1 };
            let (ax, az) = al[(k - 1) as usize]; let (vx, vz) = (al[(j - 1) as usize].0 - ax, al[(j - 1) as usize].1 - az); let l2 = vx * vx + vz * vz;
            let u = if l2 > 0.0 { racer_ai::clamp(((w0.0 - ax) * vx + (w0.1 - az) * vz) / l2, 0.0, 1.0) } else { 0.0 };
            let (px, pz) = (ax + u * vx, az + u * vz); let d2 = (px - w0.0) * (px - w0.0) + (pz - w0.1) * (pz - w0.1);
            if d2 < bd { bd = d2; bp = (px, pz); hint = k; }
        }
        raw_d[i - 1] = ((bp.0 - w0.0) * ex + (bp.1 - w0.1) * ez) / racer_ai::max(ex * ex + ez * ez, 1e-9);
        if let Some(rh) = gt.roadhat.as_ref() {
            let onr = |x: f64, z: f64| rh.hat3d(x, z, f64::INFINITY).2;
            let dr = li(&race_d, sa);
            if !onr(w0.0 + (dr + raw_d[i - 1]) * ex, w0.1 + (dr + raw_d[i - 1]) * ez) && onr(w0.0 + dr * ex, w0.1 + dr * ez) { raw_d[i - 1] = 0.0; nrej += 1; }
        }
    }
    let m1 = |i: i64| -> usize { (mod1(i, n3 as i64) - 1) as usize };
    let med: Vec<f64> = (1..=n3 as i64).map(|i| { let mut v: Vec<f64> = (-3..=3).map(|q| raw_d[m1(i + q)]).collect(); v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)); v[3] }).collect();
    let sg_ = 6.0f64; let hw = (3.0 * sg_).ceil() as i64;
    let mut gk: Vec<f64> = (-hw..=hw).map(|q| racer_phys::jmath::expo::exp(-((q * q) as f64) / (2.0 * (sg_ * sg_)))).collect();
    let gs = racer_glue::build::simd_sum(&gk, 4);
    for v in gk.iter_mut() { *v /= gs; }
    let mut dsh: Vec<f64> = (1..=n3 as i64).map(|i| { let mut s = gk[0] * med[m1(i - hw)]; for q in -hw + 1..=hw { s += gk[(q + hw) as usize] * med[m1(i + q)]; } s }).collect();
    let slope = 0.05 * 3.0;
    { let mut fw = dsh.clone(); let mut bw = dsh.clone();
      for _ in 0..2 { for i in 1..=n3 as i64 { let j = m1(i - 1); let iu = m1(i); fw[iu] = racer_ai::clamp(fw[iu], fw[j] - slope, fw[j] + slope); } }
      for _ in 0..2 { for i in (1..=n3 as i64).rev() { let j = m1(i + 1); let iu = m1(i); bw[iu] = racer_ai::clamp(bw[iu], bw[j] - slope, bw[j] + slope); } }
      dsh = (0..n3).map(|i| (fw[i] + bw[i]) / 2.0).collect(); }
    notes.push(format!("pit frame: {} sections, lap {:.1} m of Classic dlong {:.0}, {} road-shift samples rejected", l.len(), r0.lap, glap, nrej));
    let mut m: Map<String, Value> = Map::new();
    m.insert("pit_ref_S0".into(), jvec(&r0.s0)); m.insert("pit_ref_L".into(), jvec(&r0.l)); m.insert("pit_ref_th0".into(), jvec(&r0.th0)); m.insert("pit_ref_kap".into(), jvec(&r0.kap));
    m.insert("pit_ref_x0".into(), jvec(&r0.x0)); m.insert("pit_ref_y0".into(), jvec(&r0.y0)); m.insert("pit_ref_lx".into(), jvec(&lx)); m.insert("pit_ref_lz".into(), jvec(&lz)); m.insert("pit_ref_ls".into(), jvec(&ls));
    m.insert("pit_ref_s".into(), jvec(&[r0.gx, r0.gy, r0.lap, tf.a, tf.b, tf.tx, tf.tz, tf.sgn]));
    m.insert("pit_T".into(), jvec(&[glap, 3.0])); m.insert("pit_dsh".into(), jvec(&dsh));
    m.insert("PIT_LAP_".into(), jnum(glap));
    for (k, v) in [("PIT_IN", pit_in), ("PIT_BOX", pit_box), ("PIT_END", pit_end)] { m.insert(k.into(), jnum(v)); }
    if pit.is_some() { m.insert("pitline_pit_v".into(), jvec(&pit_v)); m.insert("pitline_pit_d".into(), jvec(&pit_d)); }
    m.insert("pitline_race_v".into(), jvec(&race_v)); m.insert("pitline_race_d".into(), jvec(&race_d));
    let stalls0 = read_stalls(dir);
    let step = stall_step(stalls0.len(), nai);
    m.insert("PITPARK".into(), json!(true)); m.insert("PITSTALL_ON".into(), json!(true)); m.insert("PITSTALL_STEP".into(), json!(step as f64));
    m.insert("pit_misc".into(), jvec(&[HUMAN_STALLS as f64, step as f64, STALL_CLEAR, STALL_EASE, RETIRE_S]));
    let n = glap.round_ties_even() as usize;
    m.insert("pit_shift".into(), jvec(&vec![0.0; n])); m.insert("PIT_STALLS".into(), json!([]));
    let stage1 = PitFrame::from_cfg(&Cfg { m: m.clone() }).ok_or("pit frame: from_cfg refused the keys")?;
    let mut shift = vec![0.0; n];
    if let (Some(sol), true) = (g.solids(), pit_in.is_finite() && pit_end.is_finite() && pit.is_some()) {
        if !sol.solids.is_empty() {
            let gap = |sg: f64, d: f64| -> f64 {
                let (wx, wz, wt) = stage1.tworld(sg, d); let mut gm = f64::INFINITY;
                for k in 0..sol.solids.len() {
                    if (wx - sol.solids[k].x).abs() > 12.0 || (wz - sol.solids[k].z).abs() > 12.0 { continue; }
                    gm = racer_ai::min(gm, sol.car_gap(wx, wz, wt, k).0);
                }
                gm
            };
            let cand: Vec<f64> = (0..49).map(|i| -6.0 + i as f64 * 0.25).collect();
            let mut raw = vec![0.0; n]; let mut prev = 0.0f64;
            let (a, b) = (pit_in - 60.0, pit_end + 20.0);
            let cnt = (b - a).floor() as i64;
            let idx: Vec<usize> = (0..=cnt).map(|i| rint(a + i as f64).rem_euclid(n as i64) as usize).collect();
            for &j in &idx {
                let sg = j as f64; let d0 = li(&pit_d, sg);
                let cost = |dl: f64| dl.abs() + 4.0 * racer_ai::max((dl - prev).abs() - 0.25, 0.0);
                let gs: Vec<f64> = cand.iter().map(|&dl| gap(sg, d0 + dl)).collect();
                let ok: Vec<bool> = gs.iter().map(|&v| v >= PIT_CLR).collect();
                let best = if ok.iter().any(|&o| o) {
                    let mut bi = 0usize; let mut bc = f64::INFINITY; let mut first = true;
                    for m_ in 0..cand.len() { let c = if ok[m_] { cost(cand[m_]) } else { f64::INFINITY }; if first || c < bc { bc = c; bi = m_; first = false; } }
                    cand[bi]
                } else { let mut bi = 0usize; for m_ in 1..cand.len() { if gs[m_] > gs[bi] { bi = m_; } } cand[bi] };
                raw[j] = best; prev = best;
            }
            let nn = n as i64;
            for j in 0..nn { let mut s = raw[(j - 4).rem_euclid(nn) as usize]; for o in -3..=4i64 { s += raw[(j + o).rem_euclid(nn) as usize]; } shift[j as usize] = s / 9.0; }
        }
    }
    m.insert("pit_shift".into(), jvec(&shift));
    let mut stalls = stalls0.clone();
    let mut moved = 0usize; let mut stuck: Vec<usize> = vec![];
    for k in 0..stalls.len() {
        let (sl, dl) = stalls[k]; let dir = if dl < 0.0 { 1.0 } else { -1.0 }; let mut d = dl; let mut ok = false;
        for _ in 0..=30 {
            let w = stage1.tworld(sl, d); let a = stage1.tworld(sl - 1.0, d); let b = stage1.tworld(sl + 1.0, d);
            ok = g.rest_clearance(w.0, w.1, atan2(b.1 - a.1, b.0 - a.0)) >= 0.2;
            if ok { break; }
            d += 0.1 * dir;
        }
        if !ok { stuck.push(k); d = dl; }
        if d != dl { moved += 1; stalls[k] = (sl, (d * 100.0).round_ties_even() / 100.0); }
    }
    notes.push(format!("pit frame: {} stalls, {} slid clear of the walls{}", stalls.len(), moved, if stuck.is_empty() { String::new() } else { format!("; not clear within 3 m: {:?}", stuck) }));
    m.insert("PIT_STALLS".into(), Value::Array(stalls.iter().map(|s| json!([jnum(s.0), jnum(s.1)])).collect()));
    if let Some((a, b)) = read_lane_bounds(dir) { m.insert("PIT_LANE_DLONG".into(), jvec(&[a, b])); }
    Ok(Some(PitData { keys: m, notes }))
}
