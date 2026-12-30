// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;

pub const WHEELS: [&str; 4] = ["FL", "FR", "RL", "RR"];
pub const REC_MODES: [&str; 5] = ["FRICTION", "G-FORCE RIGHT", "G-FORCE LEFT", "G-FORCE L+R", "POWER"];
pub const DASH_PAGES: [&str; 5] = ["LAP TIME", "LAST LAP", "BEST LAP", "DELTA", "FUEL"];
pub const LEFT_MODULES: [&str; 7] = ["Dash Display", "General Information", "Trainer", "G-Force Meter", "Track Image", "Live Tyre Temps", "Debug"];
pub const TECH_MODULES: [&str; 5] = ["Differential and Brake", "Traction / Brake G-force", "Gearbox", "Wheel Lock Control", "Diff Locking"];
pub const FUEL_RESERVE_L: f64 = 0.0;
pub const RPM_YELLOW_FRAC: f64 = 0.95;
pub const RPM_RED_FRAC: f64 = 0.995;
const G0: f64 = 9.80665;

pub fn fin(x: f64) -> bool {
    x.is_finite()
}

pub fn rpm_state(rpm: f64, shift: f64, limit: f64) -> Option<&'static str> {
    if !fin(rpm) || !fin(limit) || limit <= 0.0 {
        return None;
    }
    if rpm >= RPM_RED_FRAC * limit {
        return Some("red");
    }
    let ok = fin(shift) && 0.5 * limit < shift && shift < RPM_RED_FRAC * limit;
    if rpm >= if ok { shift } else { RPM_YELLOW_FRAC * limit } { Some("yellow") } else { None }
}

pub fn fmt_lap(t: f64) -> String {
    if !fin(t) || t <= 0.0 {
        return "--:--.---".into();
    }
    let m = (t / 60.0).floor();
    format!("{}:{:06.3}", m as i64, t - 60.0 * m)
}

pub fn fmt_sec(t: f64) -> String {
    if !fin(t) || t <= 0.0 {
        return "--.---".into();
    }
    if t >= 60.0 { fmt_lap(t) } else { format!("{t:.3}") }
}

pub fn tyre_advice(i: f64, m: f64, o: f64, mode: usize, rear: bool) -> Option<&'static str> {
    if !(fin(i) && fin(m) && fin(o)) {
        return None;
    }
    let d = m - 0.5 * (i + o);
    let tol_hi = 2.0 + if rear { 1.0 } else { 0.0 };
    if d > tol_hi {
        return Some("red");
    }
    if d < -2.0 {
        return Some("cyan");
    }
    let target = if matches!(mode, 1..=3) { 0.0 } else { 1.0 };
    if ((i - o) - target).abs() > 3.0 {
        return Some("yellow");
    }
    Some("green")
}

pub fn session_name(m: &DashModel) -> &'static str {
    let ss = m.g("session");
    if fin(ss) {
        return ["Practice", "Training", "Race"][(ss.round() as i64).clamp(0, 2) as usize];
    }
    if m.gd("phase", 0.0) == 1.0 { "Race" } else { "Practice" }
}

pub fn is_55(m: &DashModel) -> bool {
    let cs = m.g("carset");
    if fin(cs) {
        return cs.round() as i64 == 55;
    }
    m.car.to_lowercase().starts_with("55")
}

type Tri = [f64; 3];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trainer {
    pub allowed: bool,
    pub armed: i64,
    pub pts: Vec<(String, f64, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapData {
    pub l: f64,
    pub secs: Vec<f64>,
    pub xy: Vec<(f64, f64)>,
    pub s: Vec<f64>,
}

pub struct DashModel {
    pub names: Vec<String>,
    idx: HashMap<String, usize>,
    pub track: String,
    pub car: String,
    pub setup: String,
    cur: Vec<f64>,
    pub n: u64,
    pub ended: bool,
    pub avg_mode: bool,
    pub rec_mode: usize,
    pub dash_page: usize,
    pub left: usize,
    pub tech: usize,
    pub trainer: Option<Trainer>,
    pub map: Option<MapData>,
    pub keys_rx: u64,
    pub logging: bool,
    t_prev: Option<f64>,
    pub armed: bool,
    pub run_s: f64,
    pub sum_s: [[Tri; 4]; 5],
    pub sum_c: [[Tri; 4]; 5],
    pub wsum: [f64; 5],
    pub diff_hits: [u32; 2],
    pub brake_hits: [u32; 4],
    pub lock_hits: [u32; 4],
    pub pink_diff: [u8; 2],
    pub pink_brake: [u8; 4],
    pub gscore: [f64; 2],
    in_diff: [bool; 2],
    in_brake: [bool; 2],
    in_lock: [bool; 4],
    pub gmax: [f64; 7],
    pub shift_led: [Option<bool>; 7],
    prev_gear: i64,
    shift: Option<(usize, f64, f64)>,
    g_hist: Vec<(f64, f64)>,
    pub brake_gmax: f64,
    braking: bool,
    brk_peak: f64,
    glap: f64,
    glap_n: f64,
    pub glap_last: f64,
    pub gbest: f64,
    laps_seen: Option<i64>,
    lap_fuel0: Option<f64>,
    pub fuel_laps: Vec<f64>,
    pub lap_times: Vec<(i64, f64, Vec<f64>)>,
    pub run_laps: u32,
    pub vmax: f64,
    pub km: f64,
    pub session_t0: Option<f64>,
    pub shift_rpm_seen: HashMap<usize, Vec<f64>>,
    pub diff_hist: Vec<(f64, f64, f64, f64)>,
    pub locked_time: [f64; 2],
    pub lsd_time: [f64; 2],
    pub g_trail: Vec<(f64, f64, f64)>,
    pub g_env: [f64; 24],
    pub g_max: [f64; 3],
    pub tt_hist: Vec<(f64, [Tri; 4])>,
    ld_prev: Option<f64>,
    jump_t: Option<f64>,
    last_rpm: f64,
}

impl Default for DashModel {
    fn default() -> Self {
        DashModel::new()
    }
}

impl DashModel {
    pub const HIT_BIG: f64 = 0.04;
    pub const HIT_HUGE: f64 = 0.10;
    pub const LOCK_K: f64 = -0.15;
    pub const SPIN_K: f64 = 0.20;
    pub const LED_RATIO: f64 = 3.0;
    pub const LED_MIN: u32 = 10;
    pub const ARM_S: f64 = 90.0;

    pub fn new() -> DashModel {
        DashModel {
            names: vec![], idx: HashMap::new(), track: String::new(), car: String::new(), setup: String::new(), cur: vec![], n: 0, ended: false,
            avg_mode: false, rec_mode: 0, dash_page: 0, left: 0, tech: 0, trainer: None, map: None, keys_rx: 0, logging: false,
            t_prev: None, armed: false, run_s: 0.0, sum_s: [[[0.0; 3]; 4]; 5], sum_c: [[[0.0; 3]; 4]; 5], wsum: [0.0; 5],
            diff_hits: [0; 2], brake_hits: [0; 4], lock_hits: [0; 4], pink_diff: [0; 2], pink_brake: [0; 4], gscore: [0.0; 2],
            in_diff: [false; 2], in_brake: [false; 2], in_lock: [false; 4], gmax: [0.0; 7], shift_led: [None; 7], prev_gear: 0, shift: None,
            g_hist: vec![], brake_gmax: 0.0, braking: false, brk_peak: 0.0, glap: 0.0, glap_n: 0.0, glap_last: 0.0, gbest: 0.0,
            laps_seen: None, lap_fuel0: None, fuel_laps: vec![], lap_times: vec![], run_laps: 0, vmax: 0.0, km: 0.0, session_t0: None,
            shift_rpm_seen: HashMap::new(), diff_hist: vec![], locked_time: [0.0; 2], lsd_time: [0.0; 2], g_trail: vec![], g_env: [0.0; 24],
            g_max: [0.0; 3], tt_hist: vec![], ld_prev: None, jump_t: None, last_rpm: 0.0,
        }
    }

    pub fn reset_session(&mut self) {
        let keep = (self.names.clone(), self.idx.clone(), self.track.clone(), self.car.clone(), self.setup.clone(), self.cur.clone(), self.n, self.ended,
                    self.avg_mode, self.rec_mode, self.dash_page, self.left, self.tech);
        let (tr, mp, kr, lg) = (self.trainer.take(), self.map.take(), self.keys_rx, self.logging);
        *self = DashModel::new();
        (self.trainer, self.map, self.keys_rx, self.logging) = (tr, mp, kr, lg);
        (self.names, self.idx, self.track, self.car, self.setup, self.cur, self.n, self.ended, self.avg_mode, self.rec_mode, self.dash_page, self.left, self.tech) = keep;
    }

    pub fn feed_trainer(&mut self, s: &str) {
        let parts: Vec<&str> = s.splitn(4, '|').collect();
        if parts.len() < 4 || parts[0] != "v1" {
            return;
        }
        let mut pts = vec![];
        for e in parts[3].split(';') {
            let f: Vec<&str> = e.split('@').collect();
            if f.len() >= 2 {
                if let Ok(sp) = f[1].trim().parse::<f64>() {
                    pts.push((f[0].to_string(), sp, f.get(2).map_or(String::new(), |x| x.to_string())));
                }
            }
        }
        let armed = parts[2].trim().parse::<i64>().unwrap_or(0);
        self.trainer = Some(Trainer { allowed: parts[1] == "1", armed, pts });
    }

    pub fn feed_map(&mut self, b: &[u8]) {
        let f = |i: usize| -> Option<f64> { b.get(4 * i..4 * i + 4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64) };
        let (Some(l), Some(ns)) = (f(0), f(1)) else { return };
        if !ns.is_finite() || ns < 0.0 { return }
        let ns = ns as usize;
        let mut secs = vec![];
        for i in 0..ns {
            let Some(v) = f(2 + i) else { return };
            secs.push(v);
        }
        let Some(n) = f(2 + ns) else { return };
        if !n.is_finite() || n < 0.0 { return }
        let n = n as usize;
        let mut xy = vec![];
        for i in 0..n {
            let (Some(x), Some(z)) = (f(3 + ns + 2 * i), f(4 + ns + 2 * i)) else { return };
            xy.push((x, z));
        }
        let mut acc = vec![0.0];
        for i in 1..n {
            let d = (xy[i].0 - xy[i - 1].0).hypot(xy[i].1 - xy[i - 1].1);
            acc.push(acc[i - 1] + d);
        }
        let tot = acc.last().copied().unwrap_or(0.0) + if n > 1 { (xy[0].0 - xy[n - 1].0).hypot(xy[0].1 - xy[n - 1].1) } else { 0.0 };
        let k = if tot > 0.0 { l / tot } else { 1.0 };
        self.map = Some(MapData { l, secs, xy, s: acc.iter().map(|a| a * k).collect() });
    }

    pub fn map_at(&self, s: f64) -> Option<(f64, f64)> {
        let mp = self.map.as_ref()?;
        if mp.xy.len() < 2 || !s.is_finite() { return None }
        let s = if mp.l > 0.0 { s.rem_euclid(mp.l) } else { s };
        let i = mp.s.partition_point(|v| *v <= s).saturating_sub(1).min(mp.s.len() - 1);
        let j = (i + 1) % mp.s.len();
        let s1 = if j > i { mp.s[j] } else { mp.l };
        let f = if s1 <= mp.s[i] { 0.0 } else { (s - mp.s[i]) / (s1 - mp.s[i]) };
        Some((mp.xy[i].0 + f * (mp.xy[j].0 - mp.xy[i].0), mp.xy[i].1 + f * (mp.xy[j].1 - mp.xy[i].1)))
    }

    pub fn trainer_next(&self) -> Option<i64> {
        let tr = self.trainer.as_ref()?;
        if tr.pts.is_empty() { return None }
        let n = tr.pts.len() as i64;
        let k = if (1..=n).contains(&tr.armed) { tr.armed } else { 1 };
        Some(k % n + 1)
    }

    pub fn feed_schema(&mut self, track: &str, car: &str, setup: &str, names: &[String]) {
        if names != self.names.as_slice() {
            self.names = names.to_vec();
            self.idx = names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
            self.cur.clear();
        }
        self.track = track.into();
        self.car = car.into();
        self.setup = setup.into();
        self.ended = false;
    }

    pub fn feed_data(&mut self, v: &[f32]) {
        if self.names.is_empty() || v.len() != self.names.len() {
            return;
        }
        self.cur = v.iter().map(|x| *x as f64).collect();
        self.n += 1;
        self.analyse();
    }

    pub fn g(&self, k: &str) -> f64 {
        self.get(k).unwrap_or(f64::NAN)
    }
    pub fn get(&self, k: &str) -> Option<f64> {
        self.idx.get(k).and_then(|i| self.cur.get(*i)).copied()
    }
    pub fn gd(&self, k: &str, d: f64) -> f64 {
        self.get(k).unwrap_or(d)
    }
    pub fn w(&self, wheel: &str, k: &str) -> f64 {
        self.g(&format!("{wheel}_{k}"))
    }

    pub fn traction_lost(&self, wheel: &str) -> bool {
        racer_telem::stream::traction_lost(self.w(wheel, "kap"), self.w(wheel, "alp"))
    }

    fn analyse(&mut self) {
        let t = self.gd("t", 0.0);
        if let Some(tp) = self.t_prev {
            if t < tp - 0.5 {
                self.reset_session();
            }
        }
        let dt = self.t_prev.map_or(0.0, |tp| (t - tp).clamp(0.0, 0.5));
        self.t_prev = Some(t);
        if self.session_t0.is_none() {
            self.session_t0 = Some(t);
        }
        let v = self.gd("speed", 0.0);
        let thr = self.gd("throttle", 0.0);
        let brk = self.gd("brake", 0.0);
        let gear = self.gd("gear", 0.0).round() as i64;
        let ax_g = self.gd("ax", 0.0) / G0;
        let ay = self.gd("ay", 0.0);
        self.vmax = self.vmax.max(v);
        self.km += v * dt / 1000.0;
        let mut surf = [[0.0; 3]; 4];
        let mut carc = [[0.0; 3]; 4];
        for (i, wh) in WHEELS.iter().enumerate() {
            for (z, k) in ["si", "sm", "so"].iter().enumerate() {
                surf[i][z] = self.w(wh, k);
            }
            for (z, k) in ["ci", "cm", "co"].iter().enumerate() {
                carc[i][z] = self.w(wh, k);
            }
        }
        let flat: Vec<f64> = surf.iter().flatten().copied().filter(|x| fin(*x)).collect();
        if !self.armed && !flat.is_empty() && (flat.iter().sum::<f64>() / flat.len() as f64 >= self.arm_temp() || self.run_s >= Self::ARM_S) {
            self.armed = true;
        }
        let moving = v > 5.0 && self.gd("ontrack", 1.0) > 0.5;
        if moving {
            self.run_s += dt;
        }
        if self.armed && moving && dt > 0.0 {
            let cond = [true, ay < -3.0, ay > 3.0, ay.abs() > 3.0, thr > 0.8 && brk < 0.05 && gear >= 1 && self.gd("clutch", 0.0) < 0.2];
            for (m, ok) in cond.iter().enumerate() {
                if !ok {
                    continue;
                }
                self.wsum[m] += dt;
                for i in 0..4 {
                    for z in 0..3 {
                        if fin(surf[i][z]) {
                            self.sum_s[m][i][z] += surf[i][z] * dt;
                        }
                        if fin(carc[i][z]) {
                            self.sum_c[m][i][z] += carc[i][z] * dt;
                        }
                    }
                }
            }
        }
        let spd: Vec<f64> = WHEELS.iter().map(|wh| self.w(wh, "spd")).collect();
        let kap: Vec<f64> = WHEELS.iter().map(|wh| self.w(wh, "kap")).collect();
        if v > 1.0 && spd.iter().all(|x| fin(*x)) {
            let axle = |a: usize, b: usize| {
                let m = (0.5 * (spd[a].abs() + spd[b].abs())).max(1.0);
                (spd[a] - spd[b]) / m
            };
            let dr = axle(2, 3);
            if thr > 0.10 && gear >= 1 {
                let big = dr.abs() > Self::HIT_BIG;
                let k = if dr > 0.0 { 0 } else { 1 };
                if big && !self.in_diff[k] {
                    self.diff_hits[k] += 1;
                }
                self.in_diff = [big && k == 0, big && k == 1];
                let mut st = [0u8; 2];
                if big {
                    st[k] = if dr.abs() > Self::HIT_HUGE { 2 } else { 1 };
                }
                for j in 0..2 {
                    let kp = kap[2 + j];
                    if fin(kp) && kp > Self::SPIN_K {
                        st[j] = st[j].max(if kp > 2.0 * Self::SPIN_K { 2 } else { 1 });
                    }
                }
                self.pink_diff = st;
            } else {
                self.in_diff = [false; 2];
            }
            if brk > 0.10 && thr < 0.02 {
                let mut st = [0u8; 4];
                for (ax_i, (a, b)) in [(0usize, 1usize), (2, 3)].into_iter().enumerate() {
                    let d = axle(a, b);
                    let big = d.abs() > Self::HIT_BIG;
                    let slow = if d > 0.0 { b } else { a };
                    if big && !self.in_brake[ax_i] {
                        self.brake_hits[slow] += 1;
                    }
                    self.in_brake[ax_i] = big;
                    if big {
                        st[slow] = if d.abs() > Self::HIT_HUGE { 2 } else { 1 };
                    }
                }
                for i in 0..4 {
                    if fin(kap[i]) && kap[i] < Self::LOCK_K {
                        st[i] = st[i].max(if kap[i] < 2.0 * Self::LOCK_K { 2 } else { 1 });
                    }
                }
                self.pink_brake = st;
                for i in 0..4 {
                    let lk = kap[i] < Self::LOCK_K;
                    if lk && !self.in_lock[i] {
                        self.lock_hits[i] += 1;
                    }
                    self.in_lock[i] = lk;
                }
            } else {
                self.in_brake = [false; 2];
                self.in_lock = [false; 4];
            }
        }
        self.g_hist.retain(|(tt, _)| t - tt < 1.0);
        self.g_hist.push((t, ax_g));
        if (1..=6).contains(&gear) && thr > 0.5 && ax_g > self.gmax[gear as usize] {
            self.gmax[gear as usize] = ax_g;
        }
        if gear == self.prev_gear + 1 && (1..=5).contains(&self.prev_gear) {
            let before = self.g_hist.iter().filter(|(tt, _)| t - tt < 0.6).map(|(_, a)| *a).fold(0.0, f64::max);
            self.shift = Some((self.prev_gear as usize, before, t));
            self.shift_rpm_seen.entry(self.prev_gear as usize).or_default().push(self.last_rpm);
        }
        if let Some((g0, before, ts)) = self.shift {
            if t - ts > 0.8 {
                let after = self.g_hist.iter().filter(|(tt, _)| tt - ts > 0.25).map(|(_, a)| *a).fold(0.0, f64::max);
                self.shift_led[g0] = if before > 0.05 { Some(after >= 0.8 * before) } else { None };
                self.shift = None;
            }
        }
        self.prev_gear = gear;
        self.last_rpm = self.gd("rpm", 0.0);
        if brk > 0.10 && thr < 0.02 {
            self.braking = true;
            self.brk_peak = self.brk_peak.max(-ax_g);
        } else if self.braking {
            self.braking = false;
            self.brake_gmax = self.brk_peak;
            self.brk_peak = 0.0;
        }
        if dt > 0.0 && v > 2.0 {
            self.glap += ax_g.hypot(ay / G0) * dt;
            self.glap_n += dt;
            if ay.abs() > 3.0 {
                self.gscore[if ay < 0.0 { 0 } else { 1 }] += ay.abs() / G0 * dt;
            }
        }
        let laps = self.gd("laps", 0.0).round() as i64;
        let fuel = self.g("fuel");
        match self.laps_seen {
            None => {
                self.laps_seen = Some(laps);
                self.lap_fuel0 = Some(fuel);
            }
            Some(ls) if laps > ls => {
                if let Some(f0) = self.lap_fuel0 {
                    if fin(fuel) && fin(f0) && f0 - fuel > 0.01 {
                        self.fuel_laps.push(f0 - fuel);
                    }
                }
                self.lap_fuel0 = Some(fuel);
                let last = self.g("lastlap");
                let ns = self.gd("nsec", 3.0);
                let secs: Vec<f64> = (1..=(if fin(ns) { ns as usize } else { 3 })).map(|k| self.g(&format!("sl{k}"))).collect();
                self.lap_times.push((laps, last, secs));
                self.run_laps += 1;
                self.glap_last = 100.0 * self.glap / self.glap_n.max(1e-6);
                self.gbest = self.gbest.max(self.glap_last);
                self.glap = 0.0;
                self.glap_n = 0.0;
                self.laps_seen = Some(laps);
            }
            Some(ls) if laps < ls => self.laps_seen = Some(laps),
            _ => {}
        }
        if self.gd("lsd", 0.0) > 0.5 && dt > 0.0 && v > 3.0 {
            let k = if self.gd("tin", 0.0) >= 0.0 { 0 } else { 1 };
            self.lsd_time[k] += dt;
            let u = self.lock_use();
            if fin(u) && u < 0.9 {
                self.locked_time[k] += dt;
            }
        }
        let ay_g = ay / G0;
        let ld = self.g("lapdist");
        let ll = self.g("laplen");
        if let (true, Some(prev)) = (fin(ld), self.ld_prev) {
            let mut d = (ld - prev).abs();
            if fin(ll) && ll > 0.0 {
                d = d.min(ll - d);
            }
            if d > 30.0f64.max(3.0 * (v + 5.0) * dt.max(0.04)) {
                self.jump_t = Some(t);
            }
        }
        if fin(ld) {
            self.ld_prev = Some(ld);
        }
        let jumping = self.jump_t.is_some_and(|j| (0.0..1.0).contains(&(t - j)));
        if fin(ax_g) && fin(ay_g) && !jumping {
            self.g_trail.retain(|e| t - e.0 < 2.0);
            self.g_trail.push((t, ay_g, ax_g));
            if v > 2.0 {
                let gc = ax_g.hypot(ay_g);
                let b = (((ax_g.atan2(ay_g)).to_degrees() + 360.0).rem_euclid(360.0) / 15.0).floor() as usize % 24;
                self.g_env[b] = self.g_env[b].max(gc);
                self.g_max[0] = self.g_max[0].max(ay_g.abs());
                self.g_max[1] = self.g_max[1].max(ax_g);
                self.g_max[2] = self.g_max[2].max(-ax_g);
            }
        }
        if self.tt_hist.last().is_none_or(|l| t - l.0 >= 0.2) {
            self.tt_hist.push((t, surf));
            while self.tt_hist.first().is_some_and(|f| t - f.0 > 60.0) {
                self.tt_hist.remove(0);
            }
        }
        let dv = (self.w("RL", "spd") - self.w("RR", "spd")) * 3.6;
        self.diff_hist.push((t, dv, self.gd("tlsd", 0.0), self.gd("tcap", f64::NAN)));
        while self.diff_hist.first().is_some_and(|f| t - f.0 > 30.0) {
            self.diff_hist.remove(0);
        }
    }

    pub fn arm_temp(&self) -> f64 {
        let lo = self.g("tlo");
        if fin(lo) { (lo - 10.0).max(40.0) } else { 60.0 }
    }

    pub fn tyre_avg(&self) -> Option<([Tri; 4], [Tri; 4])> {
        let m = self.rec_mode;
        let wt = self.wsum[m];
        if wt < 1.0 {
            return None;
        }
        let div = |a: &[Tri; 4]| {
            let mut o = [[0.0; 3]; 4];
            for i in 0..4 {
                for z in 0..3 {
                    o[i][z] = a[i][z] / wt;
                }
            }
            o
        };
        Some((div(&self.sum_s[m]), div(&self.sum_c[m])))
    }

    pub fn advice(&self) -> [Option<&'static str>; 4] {
        let Some((avg, _)) = self.tyre_avg() else { return [None; 4] };
        std::array::from_fn(|i| tyre_advice(avg[i][0], avg[i][1], avg[i][2], self.rec_mode, i >= 2))
    }

    pub fn fuel_per_lap(&self) -> f64 {
        if self.fuel_laps.is_empty() { f64::NAN } else { self.fuel_laps.iter().sum::<f64>() / self.fuel_laps.len() as f64 }
    }

    pub fn laps_with_tank(&self) -> f64 {
        let (fpl, f) = (self.fuel_per_lap(), self.g("fuel"));
        if !(fin(fpl) && fin(f)) || fpl <= 0.0 {
            return f64::NAN;
        }
        ((f - FUEL_RESERVE_L) / fpl).max(0.0)
    }

    pub fn diff_lock_factor(&self, coast: bool) -> f64 {
        if self.gd("lsd", 0.0) < 0.5 {
            return f64::INFINITY;
        }
        let ramp = self.g(if coast { "drc" } else { "drp" }).to_radians();
        let pl = self.g("dpl");
        if self.gd("dlaw", 0.0) > 0.5 {
            return pl * ramp.cos();
        }
        if ramp.tan().abs() > 1e-6 { pl / ramp.tan() } else { f64::INFINITY }
    }

    pub fn lock_use(&self) -> f64 {
        let u = self.g("luse");
        if fin(u) {
            return u.min(1.0);
        }
        let cap = self.g("tcap");
        if !fin(cap) || cap <= 1e-6 {
            return f64::NAN;
        }
        (self.gd("tlsd", 0.0).abs() / cap).min(1.0)
    }

    pub fn rpm_state(&self) -> Option<&'static str> {
        rpm_state(self.g("rpm"), self.g("shiftrpm"), self.g("revlimit"))
    }

    pub fn led_red(hits: &[u32], i: usize, j: usize) -> bool {
        hits[i] >= Self::LED_MIN && hits[i] as f64 >= Self::LED_RATIO * hits[j].max(1) as f64
    }

    pub fn car_damage(&self) -> f64 {
        if self.gd("wrecked", 0.0) > 0.5 {
            return 100.0;
        }
        let d = self.g("dmg");
        if fin(d) { 100.0 * d } else { f64::NAN }
    }

    pub fn motor_health(&self) -> f64 {
        let e = self.g("edmg");
        if fin(e) { 100.0 * (1.0 - e) } else { f64::NAN }
    }

    pub fn top_speed_kmh(&self, gear: usize) -> f64 {
        let (gr, fnl, rpm, rw) = (self.g(&format!("gr{gear}")), self.g("final"), self.g("revlimit"), self.gd("rw", 0.334));
        if ![gr, fnl, rpm, rw].iter().all(|x| fin(*x) && *x > 0.0) {
            return f64::NAN;
        }
        rpm * 2.0 * std::f64::consts::PI / 60.0 / (gr * fnl) * rw * 3.6
    }
}
