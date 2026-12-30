// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ld::LdFile;

const JUMP_M: f64 = 30.0;
const MIN_DROP: f64 = 15.0 / 3.6;
const MIN_GAP_M: f64 = 120.0;
const EXIT_M: f64 = 100.0;
const WINDOW_M: f64 = 150.0;
const LIFT_THR: f64 = 0.10;
const LOOKBACK_M: f64 = 500.0;

pub struct Series { pub hz: f64, pub t: Vec<f64>, pub dist: Vec<f64>, pub speed: Vec<f64>, pub thr: Vec<f64>,
                    pub brk: Vec<f64>, pub gear: Vec<f64>, pub surface: Option<Vec<f64>> }

impl Series {
    pub fn from_ld(ld: &LdFile) -> Result<Series, String> {
        let get = |n: &str| ld.channel(n).ok_or(format!("the log has no channel {n}"));
        let t = get("session_time")?;
        let same = |n: &str| -> Result<Vec<f64>, String> {
            let c = get(n)?;
            if c.freq != t.freq || c.data.len() != t.data.len() { return Err(format!("channel {n}: rate/length differs from session_time")); }
            Ok(c.data.clone())
        };
        Ok(Series { hz: t.freq as f64, t: t.data.clone(), dist: same("lap_dist")?, speed: same("speed")?, thr: same("throttle")?,
                    brk: same("brake")?, gear: same("gear")?, surface: same("player_track_surface").ok() })
    }
}

#[derive(Debug, Clone)]
pub struct Lap {
    pub num: usize,
    pub i0: usize, pub i1: usize,
    pub time: f64,
    pub comparable: bool,
    pub reset_at: Vec<f64>,
    pub off_track_at: Vec<f64>,
    pub stopped_at: Vec<f64>,
    pub max_speed: f64,
}
impl Lap { pub fn clean(&self) -> bool { self.comparable && self.off_track_at.is_empty() && self.stopped_at.is_empty() } }

#[derive(Debug, Clone)]
pub struct CornerLap {
    pub lap: usize,
    pub lift_at: Option<f64>,
    pub max_brake: f64,
    pub v_entry: f64, pub v_min: f64, pub v_exit: f64, pub min_at: f64, pub gear: i32,
    pub seg_time: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Corner { pub num: usize, pub min_at: f64, pub seg_start: f64, pub seg_end: f64, pub laps: Vec<CornerLap> }

pub struct Session {
    pub laps: Vec<Lap>,
    pub best: Option<usize>,
    pub corners: Vec<Corner>,
    pub lap_length: f64,
}

fn runs(mask: impl Iterator<Item = bool>, min_len: usize) -> Vec<(usize, usize)> {
    let (mut out, mut start, mut i) = (vec![], None, 0usize);
    for m in mask {
        match (m, start) { (true, None) => start = Some(i), (false, Some(s)) => { if i - s >= min_len { out.push((s, i)); } start = None; } _ => {} }
        i += 1;
    }
    if let Some(s) = start { if i - s >= min_len { out.push((s, i)); } }
    out
}

fn time_at(s: &Series, l: &Lap, d: f64) -> Option<f64> {
    if d <= s.dist[l.i0] { return Some(s.t[l.i0]); }
    for i in (l.i0 + 1)..l.i1 {
        if s.dist[i - 1] <= d && s.dist[i] >= d {
            let f = if s.dist[i] > s.dist[i - 1] { (d - s.dist[i - 1]) / (s.dist[i] - s.dist[i - 1]) } else { 0.0 };
            return Some(s.t[i - 1] + f * (s.t[i] - s.t[i - 1]));
        }
    }
    if l.comparable { Some(s.t[l.i1 - 1]) } else { None }
}

pub fn analyse(s: &Series) -> Session {
    let n = s.t.len();
    let lap_length = s.dist.iter().cloned().fold(0.0, f64::max);
    let mut cross: Vec<usize> = (1..n).filter(|&i| s.dist[i] < s.dist[i - 1] - lap_length / 2.0).collect();
    cross.dedup();
    let pit = |i: usize| s.surface.as_ref().map_or(false, |sf| sf[i] == 1.0 || sf[i] == 2.0);
    let mut laps = vec![];
    for k in 1..cross.len() {
        let (i0, i1) = (cross[k - 1], cross[k]);
        let tc = |i: usize| { let a = lap_length - s.dist[i - 1]; let b = s.dist[i]; let f = if a + b > 0.0 { a / (a + b) } else { 0.0 }; s.t[i - 1] + f * (s.t[i] - s.t[i - 1]) };
        let resets: Vec<f64> = ((i0 + 1)..i1).filter(|&i| (s.dist[i] - s.dist[i - 1]).abs() > JUMP_M).map(|i| s.dist[i]).collect();
        let off: Vec<f64> = match &s.surface {
            Some(sf) => runs(sf[i0..i1].iter().map(|&v| v == 0.0), (s.hz * 0.2) as usize).iter().map(|r| s.dist[i0 + r.0]).collect(),
            None => vec![],
        };
        let stopped: Vec<f64> = runs((i0..i1).map(|i| s.speed[i] < 2.0 && !pit(i)), (s.hz * 2.0) as usize).iter().map(|r| s.dist[i0 + r.0]).collect();
        let in_pits = (i0..i1).any(pit);
        let vmax = s.speed[i0..i1].iter().cloned().fold(0.0, f64::max);
        laps.push(Lap { num: k, i0, i1, time: tc(i1) - tc(i0), comparable: resets.is_empty() && !in_pits, reset_at: resets,
                        off_track_at: off, stopped_at: stopped, max_speed: vmax });
    }
    let pick = |f: &dyn Fn(&Lap) -> bool| laps.iter().enumerate().filter(|(_, l)| f(l))
        .min_by(|a, b| a.1.time.partial_cmp(&b.1.time).unwrap()).map(|(i, _)| i);
    let best = pick(&|l: &Lap| l.clean()).or_else(|| pick(&|l: &Lap| l.comparable));
    let mut corners: Vec<Corner> = vec![];
    if let Some(bi) = best {
        let l = laps[bi].clone();
        let w = ((s.hz * 0.25) as usize).max(1);
        let v: Vec<f64> = (l.i0..l.i1).map(|i| { let a = i.saturating_sub(w).max(l.i0); let b = (i + w + 1).min(l.i1); s.speed[a..b].iter().sum::<f64>() / (b - a) as f64 }).collect();
        let mut mins: Vec<usize> = vec![];
        let (mut hi_before, mut cand): (f64, Option<usize>) = (v[0], None);
        for j in 1..v.len() {
            match cand {
                None => { if v[j] > hi_before { hi_before = v[j]; } if hi_before - v[j] >= MIN_DROP { cand = Some(j); } }
                Some(c) => {
                    if v[j] < v[c] { cand = Some(j); }
                    else if v[j] - v[c] >= MIN_DROP { mins.push(c); hi_before = v[j]; cand = None; }
                }
            }
        }
        let mut merged: Vec<usize> = vec![];
        for m in mins { if merged.last().map_or(true, |&p| s.dist[l.i0 + m] - s.dist[l.i0 + p] > MIN_GAP_M) { merged.push(m); } else if v[m] < v[*merged.last().unwrap()] { *merged.last_mut().unwrap() = m; } }
        let at: Vec<f64> = merged.iter().map(|&m| s.dist[l.i0 + m]).collect();
        for (k, &d) in at.iter().enumerate() {
            let a = if k == 0 { 0.0 } else { (at[k - 1] + d) / 2.0 };
            let b = if k + 1 == at.len() { lap_length } else { (d + at[k + 1]) / 2.0 };
            corners.push(Corner { num: k + 1, min_at: d, seg_start: a, seg_end: b, laps: vec![] });
        }
        for li in 0..laps.len() { for k in 0..corners.len() { let cl = corner_lap(s, &laps[li], &corners[k]); corners[k].laps.push(cl); } }
    }
    Session { laps, best, corners, lap_length }
}

fn corner_lap(s: &Series, l: &Lap, c: &Corner) -> CornerLap {
    let idx: Vec<usize> = (l.i0..l.i1).filter(|&i| (s.dist[i] - c.min_at).abs() <= WINDOW_M).collect();
    let imin = idx.iter().copied().min_by(|&a, &b| s.speed[a].partial_cmp(&s.speed[b]).unwrap());
    let Some(im) = imin else {
        return CornerLap { lap: l.num, lift_at: None, max_brake: 0.0, v_entry: f64::NAN, v_min: f64::NAN, v_exit: f64::NAN, min_at: f64::NAN, gear: 0, seg_time: None };
    };
    let min_at = s.dist[im];
    let off = |i: usize| s.thr[i] < LIFT_THR || s.brk[i] > 0.02;
    let within = |i: usize| i > l.i0 && s.dist[i] > min_at - LOOKBACK_M;
    let mut j = im; let mut maxb: f64 = 0.0;
    while within(j) && !off(j) { j -= 1; }
    let mut lift = None;
    if within(j) && off(j) {
        while within(j) && off(j) { maxb = maxb.max(s.brk[j]); j -= 1; }
        lift = Some(j + 1);
    }
    let lift_i = lift.filter(|&i| i <= im);
    let v_exit = ((im)..l.i1).find(|&k| s.dist[k] >= min_at + EXIT_M).map_or(f64::NAN, |k| s.speed[k]);
    let gear = (lift_i.unwrap_or(im)..=im).map(|i| s.gear[i] as i32).filter(|&g| g > 0).min().unwrap_or(0);
    let seg_time = match (time_at(s, l, c.seg_start), time_at(s, l, c.seg_end)) { (Some(a), Some(b)) if b > a && l.comparable => Some(b - a), _ => None };
    CornerLap { lap: l.num, lift_at: lift_i.map(|i| s.dist[i]), max_brake: maxb, v_entry: lift_i.map_or(f64::NAN, |i| s.speed[i]),
                v_min: s.speed[im], v_exit, min_at, gear, seg_time }
}

pub fn kmh(v: f64) -> String { if v.is_finite() { format!("{:.0} km/h", v * 3.6) } else { "n/a".into() } }
pub fn laptime(t: f64) -> String { format!("{}:{:06.3}", (t / 60.0).floor() as i64, t - 60.0 * (t / 60.0).floor()) }
