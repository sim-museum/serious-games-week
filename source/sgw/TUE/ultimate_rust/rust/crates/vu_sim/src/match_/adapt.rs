// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::consts::*;
use crate::match_::core::ix;
use std::collections::{BTreeMap, VecDeque};

pub const SCOUT_N: usize = 12;
pub const SCOUT_MIN: usize = 6;
pub const SCOUT_STEP: f64 = 0.12;
pub const HAM_BASE: f64 = 0.35;
pub const HAM_FULL: f64 = 0.7;
pub const SIDE_BASE: f64 = 0.8;
pub const SIDE_FULL: f64 = 0.95;
pub const CATCH_N: usize = 8;
pub const CATCH_MIN: usize = 4;
pub const CATCH_BASE: f64 = 0.3;
pub const CATCH_FULL: f64 = 0.65;
pub const SWITCH_AT: f64 = 0.45;
pub const SWITCH_KEEP: f64 = 0.25;
pub const FORCE_AT: f64 = 0.5;
pub const ADAPT_JUMP: f64 = 2.0;
pub const ADAPT_SIDE: f64 = 1.5;
pub const HELP_R: f64 = 20.0;
pub const NOTE_GAP: f64 = 25.0;

#[derive(Debug, Clone, Copy)]
pub struct Shot {
    pub over: bool,
    pub side: i8,
    pub to: Option<PId>,
}

#[derive(Debug, Clone, Default)]
pub struct Habit {
    pub throws: VecDeque<Shot>,
    pub hammer: f64,
    pub side: f64,
    pub told: [bool; 2],
}

#[derive(Debug, Clone, Default)]
pub struct Catches {
    pub recent: VecDeque<bool>,
    pub lvl: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Scout {
    pub habits: BTreeMap<i64, Habit>,
    pub catches: BTreeMap<PId, Catches>,
    pub switched: Vec<(PId, PId)>,
    pub helper: Option<(i64, Option<PId>)>,
    pub last_note: f64,
    pub last_switch_note: f64,
    pub left_zone: [bool; 2],
    pub n_switch: i64,
    pub n_help: i64,
    pub cuts: BTreeMap<PId, crate::match_::defence::CutRead>,
}

fn step_to(cur: f64, target: f64) -> f64 {
    cur + (target - cur).clamp(-SCOUT_STEP, SCOUT_STEP)
}

fn ramp(share: f64, base: f64, full: f64) -> f64 {
    ((share - base) / (full - base)).clamp(0.0, 1.0)
}

fn is_over(kind: &str) -> bool {
    OVERHEAD_KINDS.contains(&kind)
}

impl Match {
    pub fn scout_key(&self, p: PId) -> i64 {
        if self.multi() || self.own_on() {
            p as i64
        } else {
            100 + self.pl[p].team
        }
    }

    pub fn adapt_on(&self) -> bool {
        self.adapt_d && self.practice.is_empty()
    }

    fn human_holder(&self) -> Option<(PId, &Habit)> {
        let h = self.holder?;
        if !self.is_human(self.pl[h].team) || (self.multi() && !self.is_h_(Some(h))) {
            return None;
        }
        if self.own_on() && !self.multi() && self.own_of_ro(self.pl[h].team) != Some(h) {
            return None;
        }
        self.scout.habits.get(&self.scout_key(h)).map(|x| (h, x))
    }

    fn own_of_ro(&self, t: i64) -> Option<PId> {
        if t >= 0 && self.own_on() && self.is_human(t) && self.own_plays(t) {
            Some(self.teams[t as usize][(self.own_slot.clamp(0, 6)) as usize])
        } else {
            None
        }
    }

    fn human_thrower(&self) -> Option<&Habit> {
        if self.holder.is_some() {
            return self.human_holder().map(|x| x.1);
        }
        let th = self.thrower?;
        if !self.human_threw || !self.is_human(self.pl[th].team) || (self.multi() && !self.is_h_(Some(th))) {
            return None;
        }
        self.scout.habits.get(&self.scout_key(th))
    }

    pub fn leap_of(&self, q: PId) -> f64 {
        let p = &self.pl[q];
        p.height + p.reach_extra() + p.jump_h
    }

    pub fn scout_throw_(&mut self, p: PId, kind: &str, to: Option<PId>) {
        if !self.adapt_on() || self.is_pull || !self.human_threw || !self.is_human(self.pl[p].team) {
            return;
        }
        let k = kind.strip_prefix("low_").or_else(|| kind.strip_prefix("high_")).unwrap_or(kind);
        let side: i8 = if k == "forehand" || k == "pull_forehand" {
            1
        } else if k == "backhand" {
            -1
        } else {
            0
        };
        let to = to.filter(|&r| self.pl[r].team == self.pl[p].team && r != p);
        let key = self.scout_key(p);
        let h = self.scout.habits.entry(key).or_default();
        h.throws.push_back(Shot { over: is_over(kind), side, to });
        while h.throws.len() > SCOUT_N {
            h.throws.pop_front();
        }
        let n = h.throws.len();
        let (mut ham_t, mut side_t) = (0.0, 0.0);
        if n >= SCOUT_MIN {
            let over = h.throws.iter().filter(|s| s.over).count() as f64 / n as f64;
            ham_t = ramp(over, HAM_BASE, HAM_FULL);
            let fh = h.throws.iter().filter(|s| s.side > 0).count() as f64;
            let bh = h.throws.iter().filter(|s| s.side < 0).count() as f64;
            if fh + bh >= SCOUT_MIN as f64 {
                let s = fh / (fh + bh);
                side_t = if s >= 0.5 { ramp(s, SIDE_BASE, SIDE_FULL) } else { -ramp(1.0 - s, SIDE_BASE, SIDE_FULL) };
            }
        }
        h.hammer = step_to(h.hammer, ham_t);
        h.side = step_to(h.side, side_t);
        self.scout_note_(p, key);
    }

    pub fn own_human(&self, p: PId) -> bool {
        if self.multi() {
            self.is_h_(Some(p))
        } else {
            self.own_on() && self.own_of_ro(self.pl[p].team) == Some(p)
        }
    }

    pub fn scout_catch_(&mut self, p: PId) {
        if !self.adapt_on() || self.is_pull || !self.own_human(p) {
            return;
        }
        let Some(r) = self.release.clone() else { return };
        let over = is_over(&r.borrow().kind);
        let c = self.scout.catches.entry(p).or_default();
        c.recent.push_back(over);
        while c.recent.len() > CATCH_N {
            c.recent.pop_front();
        }
        let n = c.recent.len();
        let t = if n >= CATCH_MIN { ramp(c.recent.iter().filter(|x| **x).count() as f64 / n as f64, CATCH_BASE, CATCH_FULL) } else { 0.0 };
        c.lvl = step_to(c.lvl, t);
    }

    fn scout_note_(&mut self, p: PId, key: i64) {
        let t = 1 - self.pl[p].team;
        if self.is_human(t) && !self.multi() {
            return;
        }
        let Some(h) = self.scout.habits.get(&key).cloned() else { return };
        let who = if key >= 100 { String::from("your") } else { format!("#{}'s", self.pl[p].number) };
        let tn = self.names[t as usize].clone();
        let mut msg: Option<String> = None;
        let mut told = h.told;
        let reads = [h.hammer, h.side.abs()];
        for i in 0..2 {
            if told[i] && reads[i] < SWITCH_KEEP {
                told[i] = false;
            }
            if !told[i] && reads[i] >= FORCE_AT && msg.is_none() && self.clock - self.scout.last_note >= NOTE_GAP {
                told[i] = true;
                msg = Some(match i {
                    0 => format!("{tn} adjust to {who} hammers: hands high on the mark, help over the top"),
                    _ => format!("{tn} adjust: take away {who} {}", if h.side > 0.0 { "forehand" } else { "backhand" }),
                });
            }
        }
        if let Some(e) = self.scout.habits.get_mut(&key) {
            e.told = told;
        }
        if let Some(m) = msg {
            self.scout.last_note = self.clock;
            self.say(&m);
        }
    }

    fn hammer_need(&self, a: PId) -> f64 {
        let mut k: f64 = self.scout.catches.get(&a).map_or(0.0, |c| c.lvl);
        let key = self.scout_key(a);
        if let Some(h) = self.scout.habits.get(&key) {
            if key == a as i64 {
                k = k.max(h.hammer);
            } else {
                let n = h.throws.iter().filter(|s| s.over).count();
                let to_a = h.throws.iter().filter(|s| s.over && s.to == Some(a)).count();
                if n > 0 {
                    k = k.max(h.hammer * (2.0 * to_a as f64 / n as f64).min(1.0));
                }
            }
        }
        k
    }

    pub fn adapt_matchups_(&mut self, t: i64) {
        if !self.adapt_on() || t < 0 {
            return;
        }
        let o = 1 - t;
        if !self.is_human(o) || (self.is_human(t) && !self.multi()) {
            return;
        }
        if self.defence[ix(t, 2)] != "person" {
            return;
        }
        let mut need: Vec<(f64, PId)> = Vec::new();
        for &a in &self.teams[o as usize] {
            if self.pl[a].benched {
                continue;
            }
            let k = self.hammer_need(a);
            let kept = self.scout.switched.iter().any(|e| e.1 == a);
            if k >= SWITCH_AT || (kept && k >= SWITCH_KEEP) {
                need.push((k, a));
            }
        }
        need.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap().then(x.1.cmp(&y.1)));
        need.truncate(2);
        self.scout.switched.retain(|e| need.iter().any(|n| n.1 == e.1));
        let mut used: Vec<PId> = Vec::new();
        for (_, a) in need {
            let mut tall: Vec<PId> = self.teams[t as usize]
                .iter()
                .copied()
                .filter(|&q| !self.pl[q].benched && !self.is_h_(Some(q)) && !used.contains(&q))
                .collect();
            tall.sort_by(|&x, &y| self.leap_of(y).partial_cmp(&self.leap_of(x)).unwrap().then(x.cmp(&y)));
            let Some(&tq) = tall.first() else { break };
            used.push(tq);
            let cur = self.teams[t as usize].iter().copied().find(|&q| self.pl[q].mark == Some(a) && !self.pl[q].benched);
            if cur == Some(tq) {
                if !self.scout.switched.iter().any(|e| e.1 == a) {
                    self.scout.switched.push((tq, a));
                }
                continue;
            }
            if let Some(d) = cur {
                if self.is_h_(Some(d)) {
                    continue;
                }
            }
            let old = self.pl[tq].mark;
            self.pl[tq].mark = Some(a);
            self.pl[a].mark = Some(tq);
            if let Some(d) = cur {
                self.pl[d].mark = old;
                if let Some(y) = old {
                    self.pl[y].mark = Some(d);
                }
            }
            self.def_role_(Some(tq));
            if let Some(d) = cur {
                self.def_role_(Some(d));
            }
            let news = !self.scout.switched.contains(&(tq, a));
            self.scout.switched.retain(|e| e.1 != a);
            self.scout.switched.push((tq, a));
            self.scout.n_switch += 1;
            if news && self.clock - self.scout.last_switch_note >= NOTE_GAP {
                self.scout.last_switch_note = self.clock;
                self.scout.last_note = self.clock;
                let msg = format!(
                    "{} switch: #{} (tall) picks up #{} to challenge the hammers",
                    self.names[t as usize],
                    self.pl[tq].number,
                    self.pl[a].number
                );
                self.say(&msg);
            }
        }
    }

    pub fn adapt_zone_call_(&mut self, t: i64) {
        if !self.adapt_on() || t < 0 || self.pickup {
            return;
        }
        let o = 1 - t;
        if !self.is_human(o) || self.is_human(t) {
            return;
        }
        let need = self.teams[o as usize].iter().map(|&a| self.hammer_need(a)).fold(0.0, f64::max);
        let team_k = self.scout.habits.get(&(100 + o)).map_or(0.0, |h| h.hammer);
        let need = need.max(team_k);
        let tn = self.names[t as usize].clone();
        if self.defence[ix(t, 2)] == "zone" && need >= SWITCH_AT {
            self.defence[ix(t, 2)] = "person".to_string();
            self.scout.left_zone[t as usize] = true;
            self.scout.last_note = self.clock;
            self.say(&format!("{tn}: Man! Out of the zone: the hammers are beating the cup"));
        } else if self.scout.left_zone[t as usize] && need < SWITCH_KEEP && self.defence[ix(t, 2)] == "person" {
            self.defence[ix(t, 2)] = "zone".to_string();
            self.scout.left_zone[t as usize] = false;
            self.say(&format!("{tn}: Zone! Back in it"));
        }
    }

    pub fn adapt_force_(&self, t: i64, f: &str) -> Option<String> {
        if !self.adapt_on() || (f != "forehand" && f != "backhand") || t == self.offence || self.defence[ix(t, 2)] == "zone" {
            return None;
        }
        let (h, hb) = self.human_holder()?;
        let hand = self.pl[h].hand();
        let stand = if hb.hammer >= FORCE_AT {
            hand
        } else if hb.side.abs() >= FORCE_AT {
            hand * hb.side.signum()
        } else {
            return None;
        };
        Some(if stand > 0.0 { "backhand" } else { "forehand" }.to_string())
    }

    pub fn adapt_deny_high(&self) -> f64 {
        if !self.adapt_on() {
            return 0.0;
        }
        self.human_holder().map_or(0.0, |x| 0.6 * x.1.hammer)
    }

    pub fn adapt_hand_k(&self, marker: Option<PId>) -> f64 {
        if !self.adapt_on() {
            return 1.0;
        }
        let Some(m) = marker else { return 1.0 };
        if self.is_h_(Some(m)) {
            return 1.0;
        }
        let Some(hb) = self.human_thrower() else { return 1.0 };
        let reach = (1.0 + 2.5 * (self.leap_of(m) - self.avg_leap(self.pl[m].team))).clamp(0.6, 1.6);
        1.0 + ADAPT_JUMP * hb.hammer * reach
    }

    pub fn adapt_side_k(&self, marker: Option<PId>, kind: &str) -> f64 {
        if !self.adapt_on() || marker.map_or(true, |m| self.is_h_(Some(m))) {
            return 1.0;
        }
        let Some(hb) = self.human_thrower() else { return 1.0 };
        if hb.side.abs() < FORCE_AT || hb.hammer >= FORCE_AT {
            return 1.0;
        }
        let k = kind.strip_prefix("low_").or_else(|| kind.strip_prefix("high_")).unwrap_or(kind);
        let s = if k == "forehand" { 1.0 } else if k == "backhand" { -1.0 } else { 0.0 };
        if s * hb.side > 0.0 {
            1.0 + ADAPT_SIDE * hb.side.abs()
        } else {
            1.0
        }
    }

    fn avg_leap(&self, t: i64) -> f64 {
        let v: Vec<f64> = self.teams[ix(t, 2)].iter().map(|&q| self.leap_of(q)).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    }

    pub fn adapt_help_(&mut self, p: PId) -> Option<Vec3> {
        if !self.adapt_on() || self.is_pull || self.is_h_(Some(p)) || self.pl[p].role == "mark" {
            return None;
        }
        let ham = self.human_thrower().map_or(0.0, |h| h.hammer);
        if ham < SWITCH_KEEP {
            return None;
        }
        let (r, to) = if self.phase == Phase::HOLD {
            let r = self.pending.clone()?;
            let kind = r.borrow().kind.clone();
            if get(WINDUP, kind.as_str()).unwrap_or(0.35) - self.windup_left <= self.tune.at("react").f() * PR_REACT {
                return None;
            }
            (r, self.pending_to)
        } else if self.phase == Phase::FLIGHT {
            if !self.reacting_(Some(p)) {
                return None;
            }
            (self.release.clone()?, self.receiver)
        } else {
            return None;
        };
        if !is_over(&r.borrow().kind) {
            return None;
        }
        let a = r.borrow().arrival;
        let land = Vec3::f32(a.x, 0.0, a.z);
        let id = self.stats.at("throws").i() + if self.phase == Phase::HOLD { 1 } else { 0 };
        if self.scout.helper.map(|e| e.0) != Some(id) {
            let pt = self.pl[p].team;
            let avg = self.avg_leap(pt);
            let mut best: Option<(f64, PId)> = None;
            for &q in &self.teams[ix(pt, 2)] {
                if self.pl[q].benched || self.pl[q].role == "mark" || self.is_h_(Some(q)) || (to.is_some() && self.pl[q].mark == to) {
                    continue;
                }
                let d = self.pl[q].pos.distance_to(land);
                if d > HELP_R * ham {
                    continue;
                }
                let s = d - 4.0 * (self.leap_of(q) - avg);
                if best.map_or(true, |b| s < b.0) {
                    best = Some((s, q));
                }
            }
            self.scout.helper = Some((id, best.map(|b| b.1)));
            if best.is_some() {
                self.scout.n_help += 1;
            }
        }
        if self.scout.helper.and_then(|e| e.1) != Some(p) {
            return None;
        }
        let g = self.catch_spot_(Some(p), r);
        self.pl[p].sprint = true;
        Some(g)
    }

    pub fn adapt_lift(&self, q: PId) -> f64 {
        if !self.adapt_on() || self.is_h_(Some(q)) {
            return 0.0;
        }
        let k_thr = self.human_thrower().map_or(0.0, |h| h.hammer);
        let k_rec = self.receiver.and_then(|r| self.scout.catches.get(&r)).map_or(0.0, |c| c.lvl);
        let tall = self.scout.switched.iter().any(|e| e.0 == q && Some(e.1) == self.receiver);
        let mut k = k_thr.max(k_rec);
        if tall && k > 0.0 {
            k = k.max(0.75);
        }
        self.pl[q].jump_h * k
    }
}
