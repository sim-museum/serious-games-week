// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::throw_solver;

pub const REACH_TOL: f64 = 1.5;
pub const REACH_MIN: f64 = 4.0;
pub const REACH_MAX: f64 = 70.0;
const REACH_STEPS: usize = 8;
const REACH_PROBE: f64 = 2.0;
pub const FREE_LEAD_MIN: f64 = 0.5;
pub const FREE_LEAD_RUN: f64 = 2.0;
const REACH_WIND_DEG: f64 = 15.0;

pub const SIZE_THROWS: &[(&str, bool)] = &[("scoober", false), ("blade", false), ("cloud", false), ("backhand", false), ("forehand", false), ("hammer", false), ("backhand", true)];

pub const SIZE_MIN: f32 = 0.55;

pub fn aim_size(reaching: usize) -> f32 {
    let n = SIZE_THROWS.len();
    let k = reaching.clamp(1, n) - 1;
    SIZE_MIN + (1.0 - SIZE_MIN) * k as f32 / (n - 1) as f32
}

const SHAPE_KEYS: &[&str] = &["io", "oi", "bounce", "floaty", "high", "more", "hook", "huck", "touch", "arc", "roll", "no_force", "low"];

impl Match {
    pub fn free_on_mate_(&mut self, target: Vec3) -> Option<(PId, Vec3)> {
        let h = self.holder?;
        let flat = Vec3::new(target.x as f64, 0.0, target.z as f64);
        let mut best: Option<(PId, f64)> = None;
        for &q in &self.teams[self.offence as usize] {
            if q == h || self.pl[q].benched {
                continue;
            }
            let p = self.pl[q].pos;
            let d = Vec3::new(p.x as f64, 0.0, p.z as f64).distance_to(flat) as f64;
            if d < AIM_AT && best.is_none_or(|b| d < b.1) {
                best = Some((q, d));
            }
        }
        let (q, _) = best?;
        let p = self.pl[q].pos;
        let mut off = flat - Vec3::new(p.x as f64, 0.0, p.z as f64);
        let v = Vec3::new(self.pl[q].vel.x as f64, 0.0, self.pl[q].vel.z as f64);
        let sp = v.length() as f64;
        if sp < FREE_LEAD_MIN {
            return None;
        }
        {
            let along = v / sp;
            let k = clampf(sp / FREE_LEAD_RUN, 0.0, 1.0);
            off = off - along * off.dot(along) * k;
        }
        Some((q, off))
    }

    fn reach_key(&mut self, kind: &str, opts: &Dict, dir: Vec3) -> String {
        let mut key = format!("{kind}|{}", opts.has("to") && !self.no_lock());
        for k in SHAPE_KEYS {
            let v = opts.get(*k, Var::Nil);
            if v.truthy() {
                key += &format!("|{k}={:.1}", v.f());
            }
        }
        let windy = throw_solver::st().wind.length() > 0.01 || self.wind.length() > 0.01;
        if windy {
            let deg = (dir.z as f64).atan2(dir.x as f64).to_degrees();
            key += &format!("|w{}", (deg / REACH_WIND_DEG).round() as i64);
        }
        key
    }

    fn reaches_(&mut self, kind: &str, opts: &Dict, dir: Vec3, d: f64) -> bool {
        let Some(h) = self.holder else { return true };
        let hp = self.pl[h].pos;
        let t = hp + dir * d;
        let t = Vec3::new(t.x as f64, 0.0, t.z as f64);
        match self.user_release_(hp, t, kind, opts.clone(), false) {
            Some(r) => {
                let rb = r.borrow();
                let near = |q: &Vec3| Vec3::new(q.x as f64, 0.0, q.z as f64).distance_to(t) as f64 <= REACH_TOL;
                rb.path.iter().any(|(_, q)| (0.4..CATCH_TOP - 0.2).contains(&(q.y as f64)) && near(q)) || (rb.reachable && near(&rb.arrival))
            }
            None => false,
        }
    }

    pub fn past_reach(&mut self, kind: &str, opts: &Dict, toward: Vec3, d: f64) -> Option<f64> {
        let h = self.holder?;
        if self.reach_holder != Some(h) {
            self.reach_cache.clear();
            self.reach_holder = Some(h);
        }
        let hp = self.pl[h].pos;
        let mut dir = Vec3::new(toward.x as f64 - hp.x as f64, 0.0, toward.z as f64 - hp.z as f64);
        if dir.length() < 1e-3 {
            dir = Vec3::new(self.dir[self.offence as usize] as f64, 0.0, 0.0);
        }
        let dir = dir.normalized();
        let key = self.reach_key(kind, opts, dir);
        let top = REACH_MAX.min(throw_solver::range_of(kind));
        let at = match self.reach_cache.iter().position(|e| e.0 == key) {
            Some(i) => i,
            None => {
                if self.reach_cache.len() >= 32 {
                    self.reach_cache.remove(0);
                }
                self.reach_cache.push((key, REACH_MIN, f64::NAN));
                self.reach_cache.len() - 1
            }
        };
        let (ok_upto, known) = (self.reach_cache[at].1, self.reach_cache[at].2);
        if !known.is_nan() {
            return (d > known).then_some(known);
        }
        if d <= ok_upto {
            return None;
        }
        let probe = ((d / REACH_PROBE).ceil() * REACH_PROBE).min(top);
        if d <= top && self.reaches_(kind, opts, dir, probe) {
            self.reach_cache[at].1 = probe;
            return None;
        }
        let (mut lo, mut hi) = (ok_upto, probe.max(ok_upto));
        if hi >= top && self.reaches_(kind, opts, dir, top) {
            lo = top;
        } else {
            for _ in 0..REACH_STEPS {
                if hi - lo < 0.4 {
                    break;
                }
                let mid = 0.5 * (lo + hi);
                if self.reaches_(kind, opts, dir, mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
        }
        self.reach_cache[at] = (self.reach_cache[at].0.clone(), lo, lo);
        (d > lo).then_some(lo)
    }

    pub fn known_reach(&mut self, kind: &str, opts: &Dict, toward: Vec3) -> Option<f64> {
        let h = self.holder?;
        if self.reach_holder != Some(h) {
            return None;
        }
        let hp = self.pl[h].pos;
        let mut dir = Vec3::new(toward.x as f64 - hp.x as f64, 0.0, toward.z as f64 - hp.z as f64);
        if dir.length() < 1e-3 {
            dir = Vec3::new(self.dir[self.offence as usize] as f64, 0.0, 0.0);
        }
        let key = self.reach_key(kind, opts, dir.normalized());
        self.reach_cache.iter().find(|e| e.0 == key).map(|e| e.2).filter(|r| !r.is_nan() && *r < REACH_MAX)
    }

    pub fn reach_known(&mut self, kind: &str, opts: &Dict, toward: Vec3, d: f64) -> Option<bool> {
        let h = self.holder?;
        if self.reach_holder != Some(h) {
            return None;
        }
        let hp = self.pl[h].pos;
        let mut dir = Vec3::new(toward.x as f64 - hp.x as f64, 0.0, toward.z as f64 - hp.z as f64);
        if dir.length() < 1e-3 {
            dir = Vec3::new(self.dir[self.offence as usize] as f64, 0.0, 0.0);
        }
        let key = self.reach_key(kind, opts, dir.normalized());
        let e = self.reach_cache.iter().find(|e| e.0 == key)?;
        if !e.2.is_nan() {
            return Some(d <= e.2);
        }
        (d <= e.1).then_some(true)
    }

    pub fn reach_of(&mut self, kind: &str, opts: &Dict, toward: Vec3) -> f64 {
        self.past_reach(kind, opts, toward, f64::INFINITY).unwrap_or(REACH_MAX)
    }

    pub fn clamp_to_reach(&mut self, target: Vec3, kind: &str, opts: &Dict) -> (Vec3, bool) {
        let Some(h) = self.holder else { return (target, false) };
        if !self.reach_clamp || (self.practice == "throw" && self.tp_basket()) {
            return (target, false);
        }
        let hp = self.pl[h].pos;
        let off = Vec3::new(target.x as f64 - hp.x as f64, 0.0, target.z as f64 - hp.z as f64);
        let d = off.length() as f64;
        if d <= REACH_MIN {
            return (target, false);
        }
        let Some(r) = self.past_reach(kind, opts, target, d) else {
            let at = self.known_reach(kind, opts, target).is_some_and(|r| d >= r - 0.05);
            return (target, at);
        };
        let at = Vec3::new(hp.x as f64, 0.0, hp.z as f64) + off * (r / d);
        (Vec3::new(at.x as f64, target.y as f64, at.z as f64), true)
    }
}
