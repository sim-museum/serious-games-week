// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::line::{gcr, reframe_w, rail_from_aligned, rigid_refit, Line};
use racer_ai::{atan2, cos, hypot, rint, sin};
use racer_glue::ground::Ground;
use std::path::{Path, PathBuf};

const CARW: f64 = 0.95;

pub struct Lp { pub v_tick: Vec<f64>, pub dlat: Vec<f64> }

pub fn read_lp(path: &Path) -> Option<Lp> {
    let b = std::fs::read(path).ok()?;
    if b.len() < 8 { return None; }
    let n = u32::from_le_bytes(b[4..8].try_into().ok()?) as usize;
    if b.len() != 8 + 20 * n { return None; }
    let f = |i: usize, k: usize| f32::from_le_bytes(b[8 + 20 * i + 4 * k..8 + 20 * i + 4 * k + 4].try_into().unwrap()) as f64;
    Some(Lp { v_tick: (0..n).map(|i| f(i, 0)).collect(), dlat: (0..n).map(|i| f(i, 2)).collect() })
}

pub fn find_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    let want = name.to_lowercase();
    std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok()).map(|e| e.path()).find(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()) == Some(want.clone()))
}

pub fn track_ini_speed(dir: &Path) -> (f64, f64) {
    let (mut adj, mut vcap) = (1.0, 2.41 * 36.0);
    if let Some(p) = find_ci(dir, "track.ini") {
        if let Ok(b) = std::fs::read(&p) {
            let t = String::from_utf8_lossy(&b);
            let key = |l: &str, k: &str| -> Option<f64> {
                let l = l.trim_start().strip_prefix(k)?.trim_start().strip_prefix('=')?.trim_start();
                let num: String = l.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
                num.parse().ok()
            };
            for l in t.lines() {
                if let Some(v) = key(l, "dlong_speed_adj_coeff") { adj = v; }
                if let Some(v) = key(l, "dlong_speed_maximum") { vcap = v * 36.0; }
            }
        }
    }
    (adj, vcap)
}

#[derive(Clone, Debug, Default)]
pub struct ClassicSet {
    pub lat: Option<[Vec<f64>; 3]>,
    pub band: Option<(Vec<f64>, Vec<f64>)>,
    pub speed: Option<Vec<f64>>,
}

pub struct AiLine { pub line: Line, pub classic: ClassicSet, pub notes: Vec<String> }

struct Frame<'a> { a: Vec<(f64, f64)>, sa: Vec<f64>, len_a: f64, nrec: usize, sgn: f64, g: &'a Ground }

impl<'a> Frame<'a> {
    fn new(a0: &[(f64, f64)], aligned: &[(f64, f64)], nrec: usize, sgn: f64, g: &'a Ground) -> Frame<'a> {
        let a = rigid_refit(a0, aligned); let na = a.len();
        let mut sa = vec![0.0; na];
        for k in 1..na { sa[k] = sa[k - 1] + hypot(a[k].0 - a[k - 1].0, a[k].1 - a[k - 1].1); }
        let len_a = sa[na - 1] + hypot(a[0].0 - a[na - 1].0, a[0].1 - a[na - 1].1);
        Frame { a, sa, len_a, nrec, sgn, g }
    }
    fn at(&self, i0: usize) -> (f64, f64, f64, f64) {
        let na = self.a.len();
        let t = i0 as f64 / self.nrec as f64 * self.len_a;
        let k = self.sa.partition_point(|&v| v <= t).clamp(1, na); let ku = k - 1; let ju = k % na;
        let f = (t - self.sa[ku]) / racer_ai::max((if ju == 0 { self.len_a } else { self.sa[ju] }) - self.sa[ku], 1e-6);
        let px = self.a[ku].0 + (self.a[ju].0 - self.a[ku].0) * f; let pz = self.a[ku].1 + (self.a[ju].1 - self.a[ku].1) * f;
        let (tx, tz) = (self.a[ju].0 - self.a[ku].0, self.a[ju].1 - self.a[ku].1);
        (px, pz, tx, tz)
    }
    fn world(&self, dlat: f64, i0: usize) -> (f64, f64) {
        let (px, pz, tx, tz) = self.at(i0); let tl = racer_ai::max(hypot(tx, tz), 1e-9);
        let d = self.sgn * dlat;
        (px - tz / tl * d, pz + tx / tl * d)
    }
    fn ours(&self, dlat: f64, i0: usize) -> f64 {
        let (px, pz, tx, tz) = self.at(i0); let tl = racer_ai::max(hypot(tx, tz), 1e-9);
        let (nx, nz) = (-tz / tl, tx / tl);
        let d = self.sgn * dlat;
        let hr = self.g.trksurf.hat(px + nx * d, pz + nz * d, self.g.cfg.polyline);
        if hr.found { hr.lateral } else { d }
    }
    fn corr(&self, v: &[f64]) -> Vec<f64> { (0..self.nrec.min(v.len())).map(|i| self.ours(v[i], i)).collect() }
}

fn onroad_frac(g: &Ground, f: &Frame, v: &[f64]) -> f64 {
    let m = f.nrec.min(v.len()); if m == 0 { return 1.0; }
    let Some(rh) = g.roadhat.as_ref() else { return 1.0 };
    let mut n_off = 0usize;
    for i in 0..m { let q = f.world(v[i], i); if !rh.hat3d(q.0, q.1, f64::INFINITY).2 { n_off += 1; } }
    1.0 - n_off as f64 / m as f64
}

fn onroad_car_frac(g: &Ground, f: &Frame, v: &[f64]) -> f64 {
    let m = f.nrec.min(v.len()); if m == 0 { return 1.0; }
    let Some(rh) = g.roadhat.as_ref() else { return 1.0 };
    let mut n_off = 0usize;
    for i in 0..m {
        let q = f.world(v[i], i);
        if rh.hat3d(q.0, q.1, f64::INFINITY).2 { continue; }
        let mut d = 2.0;
        'r: for k in 1..=40 {
            let r = k as f64 / 20.0;
            for j in 0..24 { let a = j as f64 * (std::f64::consts::PI / 12.0); if rh.hat3d(q.0 + r * cos(a), q.1 + r * sin(a), f64::INFINITY).2 { d = r; break 'r; } }
        }
        if d > CARW { n_off += 1; }
    }
    1.0 - n_off as f64 / m as f64
}

pub fn rail_ground(g: &Ground) -> impl Fn(f64, f64) -> f64 + '_ { move |x, z| { let r = g.ground_road(x, z); if r.1 { r.0 } else { f64::NAN } } }

pub fn build_ai_line(dir: &Path, g: &Ground, a0: &[(f64, f64)], aligned: &[(f64, f64)]) -> AiLine {
    let plain = rail_from_aligned(aligned, &rail_ground(g));
    let mut notes = vec![];
    let mut set = ClassicSet::default();
    let Some(race) = find_ci(dir, "race.lp").and_then(|p| read_lp(&p)) else {
        notes.push("no race.lp: the AI keep the curvature speed model".into());
        return AiLine { line: plain, classic: set, notes };
    };
    let (adj, vcap) = track_ini_speed(dir);
    set.speed = Some(race.v_tick.iter().map(|v| { let gv = v * 36.0; racer_ai::min(gv * adj, vcap) }).collect());
    let rd = |n: &str| find_ci(dir, n).and_then(|p| read_lp(&p)).map(|l| l.dlat);
    let (Some(g1), Some(g2)) = (rd("pass1.lp"), rd("pass2.lp")) else {
        notes.push("no pass1.lp / pass2.lp: the AI keep their own racing line".into());
        return AiLine { line: plain, classic: set, notes };
    };
    let gr = race.dlat.clone(); let nrec = gr.len();
    let sgn = if g.cal.on { g.cal.sign } else { 1.0 };
    let fr = Frame::new(a0, aligned, nrec, sgn, g);
    let (raw_lo, raw_hi) = (rd("minrace.lp"), rd("maxrace.lp"));
    let mut bnd = match (&raw_lo, &raw_hi) { (Some(a), Some(b)) => Some((fr.corr(a), fr.corr(b))), _ => None };
    let (mut cr, mut c1, mut c2) = (fr.corr(&gr), fr.corr(&g1), fr.corr(&g2));
    let mut refuse = false;
    if g.roadhat.is_some() {
        let mut rdv = onroad_frac(g, &fr, &gr);
        if rdv < 0.95 {
            let rc = onroad_car_frac(g, &fr, &gr);
            if rc >= 0.95 { rdv = rc; }
        }
        if rdv < 0.95 { refuse = true; notes.push(format!("Classic's line refused: {:.1} % on the road-only mesh", 100.0 * rdv)); }
    }
    if let Some((lo, hi)) = &bnd {
        let m = cr.len().min(lo.len()).min(hi.len());
        let inside = (0..m).filter(|&k| racer_ai::min(lo[k], hi[k]) - 1e-6 <= cr[k] && cr[k] <= racer_ai::max(lo[k], hi[k]) + 1e-6).count();
        let out = 1.0 - inside as f64 / m as f64;
        if out > 0.05 { refuse = true; notes.push(format!("Classic's line refused: {:.1} % of records outside the mapped corridor", 100.0 * out)); }
    } else {
        let off = cr.iter().filter(|x| x.abs() > 4.5).count() as f64 / cr.len() as f64;
        if off > 0.02 { refuse = true; notes.push(format!("Classic's line refused: no corridor files and {:.1} % beyond 4.5 m", 100.0 * off)); }
    }
    if refuse { return AiLine { line: plain, classic: set, notes }; }
    let (mut line, w) = reframe_w(&plain, &cr, &gr, sgn, a0, aligned, 0.5, 40.0, 250.0);
    if let Some(w) = &w {
        let n = plain.x.len();
        let raws: [Option<&Vec<f64>>; 5] = [Some(&gr), Some(&g1), Some(&g2), raw_lo.as_ref(), raw_hi.as_ref()];
        let at = |v: &Line, s: f64| (v.pose_at(s, 0.0), v.pose_at(s, 1.0));
        for (ti, raw) in raws.iter().enumerate() {
            let Some(raw) = raw else { continue };
            let tab: &mut Vec<f64> = match ti { 0 => &mut cr, 1 => &mut c1, 2 => &mut c2, 3 => match bnd.as_mut() { Some(b) => &mut b.0, None => continue }, _ => match bnd.as_mut() { Some(b) => &mut b.1, None => continue } };
            let len = tab.len();
            for i in 0..len {
                let si = i as f64 / len as f64 * plain.total;
                let wi = w[plain.s.partition_point(|&v| v <= si).clamp(1, n) - 1];
                if !(wi > 0.0) { continue; }
                let wd = fr.world(raw[i], i);
                let (p0, p1) = at(&line, si);
                let (nx, nz) = (p1.0 - p0.0, p1.2 - p0.2); let nl = racer_ai::max(hypot(nx, nz), 1e-9);
                let new = ((wd.0 - p0.0) * nx + (wd.1 - p0.2) * nz) / nl;
                let (c0, c1_) = at(&plain, si);
                let (onx, onz) = (c1_.0 - c0.0, c1_.2 - c0.2); let onl = racer_ai::max(hypot(onx, onz), 1e-9);
                let og = ((wd.0 - c0.0) * onx + (wd.1 - c0.2) * onz) / onl;
                tab[i] = new + (1.0 - wi) * (tab[i] - og);
            }
        }
        notes.push(format!("reframe: {} nodes moved onto Classic's line", w.iter().filter(|x| **x > 0.0).count()));
    }
    {
        let st = 2.0; let total = line.total;
        let ns = (total / st).floor() as usize; let nsi = ns as i64;
        let rl_at = |s: f64| gcr(&cr, s, total);
        let mut r_ = vec![0.0; ns]; let mut p_ = vec![(0.0, 0.0); ns]; let mut c_ = vec![(0.0, 0.0); ns]; let mut nn = vec![(0.0, 0.0); ns];
        for k in 0..ns {
            let s = k as f64 * st; r_[k] = rl_at(s);
            let q = line.pose_at(s, r_[k]); p_[k] = (q.0, q.2);
            let q0 = line.pose_at(s, 0.0); let q1 = line.pose_at(s, 1.0);
            c_[k] = (q0.0, q0.2); nn[k] = (q1.0 - q0.0, q1.2 - q0.2);
        }
        let p = |k: i64| p_[(racer_ai::mod1(k, nsi) - 1) as usize];
        let hd = |k: i64| { let (u, v) = (p(k + 1), p(k - 1)); atan2(u.1 - v.1, u.0 - v.0) };
        let mut jog = vec![false; ns]; let mut kap = vec![0.0; ns];
        for k in 1..=nsi {
            let (a, b, c) = (p(k - 2), p(k), p(k + 2));
            let cr_ = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
            let d = hypot(b.0 - a.0, b.1 - a.1) * hypot(c.0 - b.0, c.1 - b.1) * hypot(c.0 - a.0, c.1 - a.1);
            let kk = if d > 1e-9 { 2.0 * cr_ / d } else { 0.0 };
            kap[(k - 1) as usize] = kk;
            let mut dh = hd(k + 7) - hd(k - 7); dh = atan2(sin(dh), cos(dh));
            jog[(k - 1) as usize] = kk.abs() > 0.03 && dh.abs() < 10.0 * (std::f64::consts::PI / 180.0);
        }
        let js: Vec<usize> = (0..ns).filter(|&k| jog[k]).collect();
        let mut w_ = vec![0.0f64; ns];
        for k in 0..ns { for &j in &js {
            let mut dk = (k as i64 - j as i64).abs(); dk = dk.min(nsi - dk); let dk = dk as f64 * st;
            let v = if dk <= 30.0 { 1.0 } else if dk <= 50.0 { 1.0 - (dk - 30.0) / 20.0 } else { 0.0 };
            w_[k] = racer_ai::max(w_[k], v);
        } }
        let mut corr_ = vec![0.0; ns];
        for k in 1..=nsi {
            let ku = (k - 1) as usize; if !(w_[ku] > 0.0) { continue; }
            let (mut sx, mut sz) = (0.0, 0.0);
            for j in -7..=7 { let q = p(k + j); sx += q.0; sz += q.1; }
            let (qx, qz) = (sx / 15.0 - c_[ku].0, sz / 15.0 - c_[ku].1);
            corr_[ku] = w_[ku] * ((qx * nn[ku].0 + qz * nn[ku].1) - r_[ku]);
        }
        let nr = cr.len();
        let sh: Vec<f64> = (1..=nr).map(|r| { let i = rint((((r - 1) as f64) * total / nr as f64) / st) + 1; corr_[(i.clamp(1, nsi) - 1) as usize] }).collect();
        for k in 0..nr { cr[k] += sh[k]; c1[k] += sh[k]; c2[k] += sh[k]; }
        notes.push(format!("de-kink: {} jog points", js.len()));
    }
    set.band = bnd.map(|(lo, hi)| ((0..lo.len()).map(|i| racer_ai::min(lo[i], hi[i])).collect(), (0..lo.len()).map(|i| racer_ai::max(lo[i], hi[i])).collect()));
    set.lat = Some([cr, c1, c2]);
    line.pose_lerp = false;
    AiLine { line, classic: set, notes }
}
