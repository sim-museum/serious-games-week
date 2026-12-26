// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::consts::*;
use crate::match_::realism::*;

pub const JB_APEX: f64 = 3.0;
pub const JB_LOW: f64 = 1.8;
pub const JB_ATTACK: f64 = 3.0;
pub const JB_SHORT: f64 = 0.7;
pub const JB_RUN_K: f64 = 0.85;
pub const JB_LUNGE: f64 = 1.1;
pub const JB_D_REACH: f64 = 1.1;
pub const JB_SURE: f64 = 0.6;
pub const JB_CLOSE_T: f64 = 0.25;
pub const JB_CROWD: f64 = 0.1;
pub const JB_HANG: f64 = 0.05;
pub const JB_HANG_T: f64 = 1.5;
pub const JB_TOP_MARGIN: f64 = 0.3;
pub const JB_INT: f64 = 0.19;
pub const NH_ATTACK: f64 = 6.0;
pub const JB_ATTACK_HANG: f64 = 5.5;
pub const JB_HANG_LEFT: f64 = 1.0;
pub const JB_HANG_APEX: f64 = 5.0;
pub const JB_OVERHEADS: [&str; 3] = ["hammer", "scoober", "blade"];
pub const NH_D_REACH: f64 = 2.2;
pub const NH_RECV: f64 = 0.15;
pub const STAND_TOP: f64 = CATCH_TOP - JUMP_H;

#[derive(Default, Clone, Debug)]
pub struct JbStats {
    pub pass: i64,
    pub judged: bool,
    pub sky: Vec<(PId, Vec3, f64)>,
    pub asked: Vec<PId>,
    pub went: i64,
    pub sky_jumps: i64,
    pub by_n: [[i64; 2]; 3],
    pub low: i64,
    pub alone: i64,
    pub last: (f64, f64, f64),
    pub out: std::collections::BTreeMap<&'static str, i64>,
    pub swat: [i64; 2],
    pub over: std::collections::BTreeMap<&'static str, i64>,
}

impl Match {
    pub fn jb_on(&self) -> bool {
        self.jv && self.realism_1217 && self.practice.is_empty() && !self.is_pull && !self.scripted
    }

    pub fn jb_top(&self, q: PId, jumping: bool) -> f64 {
        let x = self.pl[q].reach_extra();
        if jumping {
            CATCH_TOP + (self.pl[q].jump_h - JUMP_H) + x
        } else {
            STAND_TOP + x
        }
    }

    fn jb_can_jump(&self, q: PId) -> bool {
        if self.pl[q].air > 0.0 {
            return true;
        }
        let human_d = self.is_h_(Some(q)) && self.pl[q].team != self.offence;
        !human_d && !Self::p_has(&self.jumped, q)
    }

    fn jb_flat(&self, q: PId, at: Vec3) -> f64 {
        Vec2::new(self.pl[q].pos.x as f64 - at.x as f64, self.pl[q].pos.z as f64 - at.z as f64).length()
    }

    pub fn jb_overhead(&self) -> bool {
        self.release.as_ref().is_some_and(|r| JB_OVERHEADS.contains(&r.borrow().kind.as_str()))
    }

    fn jb_arcing(&self) -> bool {
        self.jb_overhead() && self.release.as_ref().is_some_and(|r| r.borrow().path.iter().any(|e| e.1.y as f64 >= JB_HANG_APEX))
    }

    pub fn jb_swat(&self) -> bool {
        self.no_hammers_now() && self.human_threw && self.release.as_ref().is_some_and(|r| r.borrow().kind == "hammer")
    }

    fn jb_arced(&self) -> bool {
        self.release.as_ref().is_some_and(|r| r.borrow().path.iter().any(|e| e.1.y as f64 >= JB_APEX))
    }

    pub fn jb_step_(&mut self) -> bool {
        if !self.jb_on() || self.release.is_none() || self.disc.time < DEF_FROM {
            return false;
        }
        let pass = self.stats.at("throws").i();
        if self.jb.pass != pass {
            self.jb.pass = pass;
            self.jb.judged = false;
            self.jb.sky.clear();
            self.jb.asked.clear();
        }
        if self.jb.judged || !self.jb_arced() {
            return false;
        }
        self.jb_note_();
        self.jb_jumps_();
        self.jb_decide_()
    }

    fn jb_note_(&mut self) {
        let path = match &self.release {
            Some(r) => r.borrow().path.clone(),
            None => return,
        };
        let overhead = self.jb_overhead();
        let arcing = self.jb_arcing();
        let spot_for = |m: &Match, top: f64| -> Option<(Vec3, f64)> {
            let mut prev = f64::NEG_INFINITY;
            for e in path.iter() {
                let y = e.1.y as f64;
                let down = y < prev;
                prev = y;
                if e.0 < m.disc.time || !down || y > top {
                    continue;
                }
                return (y >= JB_LOW).then(|| (Vec3::f32(e.1.x, 0.0, e.1.z), e.0));
            }
            None
        };
        for q in self.tm(1 - self.offence) {
            if self.jb.asked.contains(&q) || self.pl[q].benched || !self.knows_up(Some(q)) {
                continue;
            }
            self.jb.asked.push(q);
            let top = self.jb_top(q, true);
            let spot = spot_for(self, top);
            let mut note = |m: &mut Match, why: &'static str| {
                if overhead && spot.is_some_and(|(at, _)| m.jb_flat(q, at) <= JB_ATTACK_HANG) {
                    *m.jb.over.entry(why).or_default() += 1;
                }
            };
            if self.is_h_(Some(q)) && !self.auto_def_for(q) {
                note(self, "the human's own (her RT)");
                continue;
            }
            if self.cup_decided_(Some(q)) || Some(q) == self.dive_by {
                note(self, "the cup's or diving");
                continue;
            }
            let Some((at, t)) = spot else { continue };
            let d = self.jb_flat(q, at);
            let left = t - self.disc.time;
            let can = (d - JB_LUNGE).max(0.0) <= self.pl[q].top_speed() * JB_RUN_K * left;
            let attack = if self.jb_swat() {
                NH_ATTACK
            } else if arcing && left >= JB_HANG_LEFT && self.jb_hang_rule() {
                JB_ATTACK_HANG
            } else {
                JB_ATTACK
            };
            if d > attack {
                note(self, "further than she goes for it");
            } else if !can {
                note(self, "cannot get there in time");
            } else if !field::in_bounds(at) {
                note(self, "it comes down out of bounds");
            } else {
                note(self, "went for it");
                self.jb.sky.push((q, at, self.clock + left));
                self.jb.went += 1;
            }
        }
    }

    pub fn jb_hang_rule(&self) -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var("VU_JB_HANG").map_or(true, |v| v != "0"))
    }

    pub fn jb_going_(&self, q: PId) -> bool {
        self.jb_on() && !self.jb.judged && self.jb.pass == self.stats.at("throws").i() && self.jb.sky.iter().any(|s| s.0 == q)
    }

    pub fn jb_goal_(&mut self, p: PId) {
        if self.phase != Phase::FLIGHT || !self.jb_on() || self.jb.judged || self.jb.pass != self.stats.at("throws").i() {
            return;
        }
        if let Some(&(_, at, _)) = self.jb.sky.iter().find(|s| s.0 == p) {
            let back = Vec3::new(self.pl[p].pos.x as f64 - at.x as f64, 0.0, self.pl[p].pos.z as f64 - at.z as f64);
            self.pl[p].goal = if back.length() > JB_SHORT { at + back.normalized() * JB_SHORT } else { self.pl[p].pos };
            self.pl[p].sprint = true;
        }
    }

    fn jb_jumps_(&mut self) {
        let path = match &self.release {
            Some(r) => r.borrow().path.clone(),
            None => return,
        };
        for i in 0..self.jb.sky.len() {
            let q = self.jb.sky[i].0;
            if self.pl[q].air > 0.0 || Self::p_has(&self.jumped, q) || Some(q) == self.dive_by {
                continue;
            }
            let top = self.jb_top(q, true);
            let mut go = false;
            let mut prev = f64::NEG_INFINITY;
            for e in path.iter() {
                let t = e.0 - self.disc.time;
                let down = (e.1.y as f64) < prev;
                prev = e.1.y as f64;
                if t < 0.0 || !down || self.jb_flat(q, e.1) > JB_LUNGE || e.1.y as f64 > top {
                    continue;
                }
                go = (e.1.y as f64) >= JB_LOW - 0.3 && t <= JUMP_AIR * 0.5 + 0.02;
                break;
            }
            if go {
                self.jb_up_(q);
                self.jb.sky_jumps += 1;
            }
        }
    }

    fn jb_up_(&mut self, q: PId) {
        self.jumped.push(Var::P(q));
        self.pl[q].air = JUMP_AIR;
        self.jumps += 1;
        self.jump_by = Some(q);
    }

    fn jb_decide_(&mut self) -> bool {
        let Some(o) = self.receiver else { return false };
        let y = self.disc.pos.y as f64;
        if self.pl[o].team != self.offence
            || self.disc.vel.y >= 0.0
            || Some(o) == self.thrower
            || Self::p_has(&self.cannot_catch, o)
            || self.over_out_()
            || self.air_by.is_some()
        {
            return false;
        }
        let at = self.disc.pos;
        let r_up = self.jb_can_jump(o);
        let r_top = self.jb_top(o, r_up);
        if self.jb_flat(o, at) > REACH || y > r_top + JB_TOP_MARGIN || self.glass_between_(Some(o)) || self.milking_(Some(o)) {
            return false;
        }
        if y < JB_LOW {
            self.jb.judged = true;
            self.jb.low += 1;
            return false;
        }
        let mut ds: Vec<(f64, PId)> = Vec::new();
        let mut first = y <= r_top;
        let mut outs: Vec<&'static str> = Vec::new();
        let swat = self.jb_swat();
        let d_reach = if swat { NH_D_REACH } else { JB_D_REACH };
        for q in self.tm(1 - self.offence) {
            let d = self.jb_flat(q, at);
            let why = if self.pl[q].benched || d > d_reach {
                ""
            } else if !self.knows_up(Some(q)) {
                "does not know it is up"
            } else if self.cup_decided_(Some(q)) {
                "the cup's (decided)"
            } else if self.glass_between_(Some(q)) {
                "glass"
            } else if y > self.jb_top(q, self.jb_can_jump(q)) + JB_TOP_MARGIN {
                if self.jb_can_jump(q) { "over her jumping reach" } else if self.is_h_(Some(q)) { "over her standing reach (the human's, no RT)" } else { "over her standing reach (jump spent)" }
            } else {
                first |= y <= self.jb_top(q, self.jb_can_jump(q));
                ds.push((d, q));
                ""
            };
            if !why.is_empty() {
                outs.push(why);
            }
        }
        if !first {
            return false;
        }
        self.jb.judged = true;
        for w in outs {
            *self.jb.out.entry(w).or_default() += 1;
        }
        let nd = self.tm(1 - self.offence).iter().map(|&q| self.jb_flat(q, at)).fold(f64::INFINITY, f64::min);
        self.jb.last = (nd, y, self.jb_flat(o, at));
        if ds.is_empty() {
            self.jb.alone += 1;
            return false;
        }
        ds.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let d = ds[0].1;
        let mut p = self.jb_chance_(o, d, ds.len());
        if swat {
            p = p.min(NH_RECV);
            self.jb.swat[0] += 1;
        }
        if self.pl[o].air <= 0.0 && r_up {
            self.jb_up_(o);
        }
        for &(_, q) in &ds {
            if self.pl[q].air <= 0.0 && self.jb_can_jump(q) {
                self.jb_up_(q);
            }
        }
        self.rs.contested += 1;
        let k = ds.len().min(3) - 1;
        self.jb.by_n[k][0] += 1;
        let v = self.disc.vel.length();
        let ik = if v > CONTEST_FAST[1] { JB_INT * 0.5 } else { JB_INT };
        match self.contest_from_(o, d, p, Some(ik)) {
            Contest::Receiver => {
                self.rs.contest_recv += 1;
                self.jb.by_n[k][1] += 1;
                let how = if self.flat_d_(Some(o)) > REACH { "stretch" } else { "" };
                self.caught_(Some(o), how);
            }
            c => {
                if swat {
                    self.jb.swat[1] += 1;
                }
                if c == Contest::Interception {
                    self.rs.contest_int += 1;
                } else {
                    self.rs.contest_block += 1;
                }
                self.def_how = "jump ball".to_string();
                self.force_int = Some(c == Contest::Interception);
                self.defended_(Some(d));
                self.force_int = None;
            }
        }
        true
    }

    pub fn jb_chance_(&mut self, o: PId, d: PId, n: usize) -> f64 {
        let mut p = CONTEST_BASE;
        let at = self.disc.pos;
        let r0 = self.jb_flat(o, at);
        let to = Vec2::new(at.x as f64 - self.pl[o].pos.x as f64, at.z as f64 - self.pl[o].pos.z as f64);
        let rv = Vec2::new(self.pl[o].vel.x as f64 - self.disc.vel.x as f64, self.pl[o].vel.z as f64 - self.disc.vel.z as f64);
        let closing = if to.length() > 1e-3 { rv.dot(to / to.length()) } else { 0.0 };
        let tau = if r0 > JB_SURE && closing > 0.1 { clampf((r0 - JB_SURE) / closing, 0.0, JB_CLOSE_T) } else { 0.0 };
        let proj = |m: &Match, q: PId| {
            let a = Vec2::new(m.disc.pos.x as f64 + m.disc.vel.x as f64 * tau, m.disc.pos.z as f64 + m.disc.vel.z as f64 * tau);
            let b = Vec2::new(m.pl[q].pos.x as f64 + m.pl[q].vel.x as f64 * tau, m.pl[q].pos.z as f64 + m.pl[q].vel.z as f64 * tau);
            (a - b).length()
        };
        let dpos = proj(self, d) - proj(self, o);
        p += CONTEST_POS * (dpos / CONTEST_POS_M).tanh();
        let (oj, dj) = (self.jb_can_jump(o), self.jb_can_jump(d));
        let diff = self.jb_top(o, oj) - self.jb_top(d, dj);
        p += CONTEST_REACH_K * (diff / CONTEST_REACH_M).tanh();
        let (oa, da) = (self.pl[o].air > 0.0, self.pl[d].air > 0.0);
        if oa && !da {
            p += CONTEST_TIMING;
        } else if da && !oa {
            p -= CONTEST_TIMING;
        }
        if self.qualities {
            p += CONTEST_QUICK * (self.pl[o].quick - self.pl[d].quick);
        }
        if self.trail_k_(Some(d)) < 1.0 {
            p += CONTEST_TRAIL;
        }
        p -= JB_CROWD * (n.saturating_sub(1)) as f64;
        let ft = self.release.as_ref().map_or(0.0, |r| r.borrow().flight_time);
        p -= JB_HANG * clampf((ft - SET_HANG) / JB_HANG_T, 0.0, 1.0);
        let v = self.disc.vel.length();
        p -= CONTEST_FAST_K * clampf((v - CONTEST_FAST[0]) / (CONTEST_FAST[1] - CONTEST_FAST[0]), 0.0, 1.0);
        clampf(p, 0.1, 0.9)
    }
}
