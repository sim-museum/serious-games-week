// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::consts::*;
use crate::player_state::HIST;
use std::collections::VecDeque;

pub const DM_LAG: f64 = 0.20;
pub const DM_LAG_QUICK: f64 = 0.2;
pub const DM_LAG_TIRED: f64 = 0.15;
pub const DM_LOOK_EVERY: [f64; 2] = [0.7, 1.3];
pub const DM_LOOK_DISC_EVERY: [f64; 2] = [1.2, 2.2];
pub const DM_LOOK_FOR: f64 = 0.35;
pub const DM_CUT_SEEN: f64 = 1.0;
pub const DM_MOVE_MIN: f64 = 0.5;
pub const DM_TURN: f64 = 45.0 * (PI / 180.0);
pub const DM_REV: f64 = 110.0 * (PI / 180.0);
pub const DM_JAB_MAX: f64 = 1.0;
pub const DM_MOVE_SHORT: f64 = 0.12;
pub const DM_STOP_GAP: f64 = 0.4;
pub const DM_LEARN: f64 = 0.3;
pub const DM_PRIOR_FAKE: [f64; 2] = [0.07, 0.25];
pub const DM_PRIOR_JAB: f64 = 0.33;
pub const DM_PRIOR_N: f64 = 2.0;
pub const DM_CONF_N: f64 = 3.0;
pub const DM_BITE: f64 = 0.6;
pub const DM_COMMIT: f64 = 0.3;
pub const CROUCH_GAIN: f64 = 0.3;
pub const DM_READY_D: f64 = 0.7;
pub const DM_READY_O: f64 = 0.4;
pub const DM_READY_NEAR: f64 = 15.0;
pub const DM_MR_AT: [f64; 2] = [2.5, 4.0];
pub const DM_MR_SIDE: f64 = 1.5;
pub const DM_MR_NEAR: f64 = 2.0;
pub const DM_WD_AT: [f64; 2] = [3.5, 5.0];

#[derive(Debug, Clone, Copy)]
pub struct Move {
    pub start: i64,
    pub end: i64,
    pub dir: Vec3,
    pub fake: Option<bool>,
    pub after_fake: bool,
}

#[derive(Debug, Clone)]
pub struct CutRead {
    pub moves: VecDeque<Move>,
    pub p_fake: [f64; 2],
    pub n: [f64; 2],
    pub jab_t: f64,
    pub fakes: i64,
    pub reals: i64,
}

impl Default for CutRead {
    fn default() -> Self {
        CutRead { moves: VecDeque::new(), p_fake: DM_PRIOR_FAKE, n: [DM_PRIOR_N; 2], jab_t: DM_PRIOR_JAB, fakes: 0, reals: 0 }
    }
}

impl CutRead {
    pub fn belief(&self, k: usize) -> (f64, f64) {
        let c = self.n[k] / (self.n[k] + DM_CONF_N);
        (c * self.p_fake[k], c * (1.0 - self.p_fake[k]))
    }
    fn learn(&mut self, k: usize, fake: bool, dur: f64) {
        let x = if fake { 1.0 } else { 0.0 };
        self.p_fake[k] += DM_LEARN * (x - self.p_fake[k]);
        self.n[k] += 1.0;
        if fake {
            self.jab_t += DM_LEARN * (dur - self.jab_t);
            self.fakes += 1;
        } else {
            self.reals += 1;
        }
    }
    pub fn move_at(&self, s: i64) -> Option<(usize, Move)> {
        for (i, m) in self.moves.iter().enumerate().rev() {
            if m.start <= s {
                if m.end >= 0 && m.end < s {
                    return None;
                }
                return Some((i, *m));
            }
        }
        None
    }
}

#[derive(Debug, Clone, Default)]
pub struct DefMind {
    pub watch: Option<PId>,
    pub seen: Vec<i64>,
    pub look_in: f64,
    pub look_left: f64,
    pub on_cutter: bool,
    pub bitten: f64,
    pub bite_dir: Vec3,
    pub bite_move: i64,
    pub bites: i64,
    pub looks: i64,
    pub turned_back_ticks: i64,
    pub ticks: i64,
}

fn hash01(a: i64, b: i64) -> f64 {
    let mut x = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x as f64, 0.0, v.z as f64)
}

impl Match {
    pub fn dm_on(&self) -> bool {
        self.def_model
    }

    pub fn dm_watch(&self, p: PId) -> Option<PId> {
        if self.practice == "moving_recv" && self.cutter_seat.is_some() && self.pl[p].team != self.offence {
            let mk = self.pl[p].mark;
            if mk.is_some() && mk == self.holder {
                return self.cutter_seat;
            }
        }
        let t = self.pl[p].team as usize;
        if self.pl[p].team == self.offence || self.is_pull || self.pl[p].role == "mark" || self.defence[t] == "zone" {
            return None;
        }
        let a = self.pl[p].mark?;
        if self.pl[a].benched || Some(a) == self.holder {
            return None;
        }
        Some(a)
    }

    pub fn dm_lag(&self, p: PId) -> f64 {
        let q = &self.pl[p];
        if self.qualities {
            DM_LAG * (1.0 - DM_LAG_QUICK * q.quick_z()) * (1.0 + DM_LAG_TIRED * (1.0 - q.energy))
        } else {
            DM_LAG * (if q.kind == "shifty" { 0.8 } else { 1.0 })
        }
    }

    fn dm_ensure(&mut self) {
        if self.dm.len() < self.pl.len() {
            self.dm.resize(self.pl.len(), DefMind::default());
        }
    }

    pub fn dm_tick_(&mut self, dt: f64) {
        self.dm_ensure();
        self.dm_tick += 1;
        let tick = self.dm_tick;
        for p in 0..self.pl.len() {
            if self.pl[p].benched {
                continue;
            }
            self.pl[p].crouch_gain = CROUCH_GAIN;
            if self.pl[p].team == self.offence && Some(p) != self.holder {
                self.dm_track(p, tick);
            }
            let m = &mut self.dm[p];
            m.bitten = maxf(0.0, m.bitten - dt);
            let near = self.pl[p].pos.distance_to(self.disc.pos) < DM_READY_NEAR;
            let slow = self.pl[p].vel.length() < 3.5;
            let hold = self.phase == Phase::HOLD;
            self.pl[p].ready = if self.dm[p].bitten > 0.0 {
                0.0
            } else if hold && near && slow && self.dm[p].watch.is_some() {
                DM_READY_D
            } else if hold && near && slow && self.pl[p].team == self.offence && Some(p) != self.holder {
                DM_READY_O
            } else {
                0.0
            };
        }
    }

    fn dm_track(&mut self, a: PId, tick: i64) {
        let v = flat(self.pl[a].vel);
        let s = v.length();
        let r = self.scout.cuts.entry(a).or_default();
        let dtk = |t0: i64, t1: i64| (t1 - t0) as f64 * DT;
        if s < DM_MOVE_MIN {
            if let Some(m) = r.moves.back_mut() {
                if m.end < 0 {
                    m.end = tick;
                }
            }
            return;
        }
        let dir = v / s;
        let last = r.moves.back().copied();
        let mut start_new = false;
        let mut after_fake = false;
        match last {
            None => start_new = true,
            Some(m) if m.end >= 0 => {
                start_new = true;
                let gap = dtk(m.end, tick);
                let dur = dtk(m.start, m.end);
                if gap <= DM_STOP_GAP && m.dir.angle_to(dir) >= DM_REV && m.fake.is_none() && dur >= DM_MOVE_SHORT {
                    let k = m.after_fake as usize;
                    let fake = dur < DM_JAB_MAX;
                    r.learn(k, fake, dur);
                    r.moves.back_mut().unwrap().fake = Some(fake);
                    after_fake = fake;
                } else if m.fake.is_none() && dur >= DM_MOVE_SHORT {
                    let k = m.after_fake as usize;
                    r.learn(k, false, dur);
                    r.moves.back_mut().unwrap().fake = Some(false);
                }
            }
            Some(m) => {
                let ang = m.dir.angle_to(dir);
                let dur = dtk(m.start, tick);
                if ang >= DM_TURN {
                    start_new = true;
                    let k = m.after_fake as usize;
                    let lm = r.moves.back_mut().unwrap();
                    lm.end = tick;
                    if lm.fake.is_none() && dur >= DM_MOVE_SHORT {
                        let fake = ang >= DM_REV && dur < DM_JAB_MAX;
                        lm.fake = Some(fake);
                        r.learn(k, fake, dur);
                        after_fake = fake;
                    } else if dur < DM_MOVE_SHORT {
                        after_fake = m.after_fake;
                    }
                } else {
                    let lm = r.moves.back_mut().unwrap();
                    lm.dir = (lm.dir * 0.9 + dir * 0.1).normalized();
                    if lm.fake.is_none() && dur >= DM_JAB_MAX {
                        lm.fake = Some(false);
                        let k = lm.after_fake as usize;
                        r.learn(k, false, dur);
                    }
                }
            }
        }
        if start_new {
            r.moves.push_back(Move { start: tick, end: -1, dir, fake: None, after_fake });
            while r.moves.len() > 8 {
                r.moves.pop_front();
            }
        }
    }

    pub fn dm_saw_(&mut self, p: PId) {
        self.dm_ensure();
        let tick = self.dm_tick;
        let w = self.dm_watch(p);
        let h = HIST as usize;
        if w != self.dm[p].watch || self.dm[p].seen.len() != h {
            let m = &mut self.dm[p];
            m.watch = w;
            m.seen = vec![tick; h];
            m.bitten = 0.0;
            m.look_left = 0.0;
            m.look_in = 0.0;
        }
        let Some(a) = w else { return };
        let ap = self.pl[a].pos;
        let sees = self.in_view(Some(p), ap);
        let m = &mut self.dm[p];
        let i = tick.rem_euclid(HIST) as usize;
        let prev = m.seen[(tick - 1).rem_euclid(HIST) as usize];
        m.seen[i] = if sees { tick } else { prev };
        m.ticks += 1;
        if !sees {
            m.turned_back_ticks += 1;
        }
    }

    pub fn dm_percept(&self, p: PId, a: PId) -> (Vec3, Vec3, i64) {
        let tick = self.dm_tick;
        let lag = self.dm_lag(p);
        let lt = (lag / DT).round() as i64;
        let s = tick - lt;
        let m = &self.dm[p];
        let s0 = if m.seen.len() == HIST as usize && s > 0 { m.seen[s.rem_euclid(HIST) as usize].min(s) } else { s };
        let n0 = clampi(tick - s0, 0, HIST - 10);
        let then = self.pl[a].seen_at(n0);
        let v0 = flat((then - self.pl[a].seen_at(n0 + 6)) / (6.0 * DT));
        let blind = (s - s0).max(0) as f64 * DT;
        let at_s = flat(then) + v0 * minf(blind, BLIND_CARRY);
        (at_s + v0 * lag, v0, s)
    }

    pub fn dm_target(&mut self, p: PId, a: PId) -> (Vec3, Vec3) {
        let (est, v0, s) = self.dm_percept(p, a);
        let lag = self.dm_lag(p);
        let Some(r) = self.scout.cuts.get(&a) else { return (est, v0) };
        let Some((i, mv)) = r.move_at(s) else { return (est, v0) };
        let u = mv.dir;
        let tau = (s - mv.start) as f64 * DT;
        let sp = maxf(0.0, v0.dot(u));
        let k = mv.after_fake as usize;
        let (q, rr) = r.belief(k);
        let mut bite = 0.0;
        if i > 0 && self.dm[p].bite_move != mv.start {
            let prev = r.moves[i - 1];
            let gap = (mv.start - if prev.end >= 0 { prev.end } else { mv.start }) as f64 * DT;
            let jab = (if prev.end >= 0 { prev.end } else { mv.start } - prev.start) as f64 * DT;
            if prev.dir.angle_to(u) >= DM_REV && gap <= DM_STOP_GAP && jab < DM_JAB_MAX {
                let (pq, pr) = r.belief(prev.after_fake as usize);
                if pr > pq {
                    bite = DM_BITE * pr;
                }
                self.dm[p].bite_move = mv.start;
                if bite > 0.0 {
                    let m = &mut self.dm[p];
                    m.bitten = bite;
                    m.bite_dir = prev.dir;
                    m.bites += 1;
                    self.pl[p].crouch = 0.0;
                }
            }
        }
        let mut t = est;
        if q > rr {
            t -= u * (sp * lag * q);
            if tau >= self.scout.cuts[&a].jab_t - lag && tau < DM_JAB_MAX {
                t -= u * (sp * lag * 2.0 * q);
            }
        } else {
            t += u * (sp * DM_COMMIT * rr);
        }
        (t, v0)
    }

    pub fn dm_bite_goal(&self, p: PId) -> Option<Vec3> {
        let m = self.dm.get(p)?;
        if m.bitten > 0.0 {
            Some(self.pl[p].pos + m.bite_dir * 1.5)
        } else {
            None
        }
    }

    pub fn dm_gaze_at(&mut self, p: PId, dt: f64) -> Option<Vec3> {
        self.dm_ensure();
        let a = self.dm_watch(p)?;
        if self.dm[p].watch != Some(a) {
            return None;
        }
        let disc = flat(self.disc.pos);
        let (_, v0, _) = self.dm_percept(p, a);
        let drill = self.practice == "moving_recv";
        let on_cutter = drill || v0.length() >= DM_CUT_SEEN;
        let ap = self.pl[a].pos;
        let tick = self.dm_tick;
        let other_in_view = if on_cutter { self.in_view(Some(p), disc) } else { self.in_view(Some(p), ap) };
        let m = &mut self.dm[p];
        m.on_cutter = on_cutter;
        m.look_left = maxf(0.0, m.look_left - dt);
        m.look_in -= dt;
        if m.look_left <= 0.0 && m.look_in <= 0.0 {
            if !other_in_view {
                m.look_left = DM_LOOK_FOR;
                m.looks += 1;
            }
            let j = hash01(p as i64, tick);
            let every = if on_cutter { DM_LOOK_DISC_EVERY } else { DM_LOOK_EVERY };
            m.look_in = every[0] + (every[1] - every[0]) * j;
        }
        let at_cutter = on_cutter != (m.look_left > 0.0);
        Some(if at_cutter { ap } else { disc })
    }
}
