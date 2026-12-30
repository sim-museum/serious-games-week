// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::consts::*;

#[derive(Default, Clone, Debug)]
pub struct RealismStats {
    pub cuts_started: i64,
    pub recuts: i64,
    pub continuation_cuts: i64,
    pub contested: i64,
    pub contest_recv: i64,
    pub contest_block: i64,
    pub contest_int: i64,
    pub contest_both: i64,
    pub d_how: std::collections::BTreeMap<String, i64>,
    pub cut_at: Vec<f64>,
    pub cont_delay_sum: f64,
    pub cont_delay_n: i64,
    pub cont_kind: std::collections::BTreeMap<String, i64>,
    pub float_why: std::collections::BTreeMap<String, i64>,
    pub last_cont: Option<(PId, Vec3, f64)>,
    pub zone_o: std::collections::BTreeMap<String, i64>,
}

pub const CONTEST_REACH: f64 = 1.3;
pub const CONTEST_BASE: f64 = 0.55;
pub const CONTEST_POS: f64 = 0.25;
pub const CONTEST_POS_M: f64 = 0.4;
pub const CONTEST_REACH_K: f64 = 0.15;
pub const CONTEST_REACH_M: f64 = 0.15;
pub const CONTEST_TIMING: f64 = 0.08;
pub const CONTEST_QUICK: f64 = 0.1;
pub const CONTEST_TRAIL: f64 = 0.1;
pub const CONTEST_FAST: [f64; 2] = [12.0, 22.0];
pub const CONTEST_FAST_K: f64 = 0.12;
pub const CONTEST_INT: f64 = 0.15;
pub const CONTEST_INT_CHEST: f64 = 0.12;
pub const CONTEST_INT_MAX: f64 = 0.3;
pub const CONTEST_BOTH: f64 = 0.04;

pub const PICKUP_HAMMER: f64 = 0.35;
pub const HAMMER_SKILL: f64 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Contest {
    Receiver,
    Block,
    Interception,
}

impl Match {
    pub fn contest_defender_(&mut self, o: PId, def_c: Option<PId>) -> Option<PId> {
        if def_c.is_some() {
            return def_c;
        }
        if Some(o) != self.receiver {
            return None;
        }
        let mut best: Option<(f64, PId)> = None;
        for q in self.tm(1 - self.offence) {
            if self.pl[q].benched || !self.knows_up(Some(q)) || self.cup_decided_(Some(q)) || self.glass_between_(Some(q)) {
                continue;
            }
            let d = self.def_rd_(Some(q), 0.0);
            if d < CONTEST_REACH && best.map_or(true, |b| d < b.0) {
                best = Some((d, q));
            }
        }
        best.map(|b| b.1)
    }

    pub fn contest_chance_(&mut self, o: PId, d: PId) -> f64 {
        let y = self.disc.pos.y as f64;
        let mut p = CONTEST_BASE;
        let dpos = self.def_rd_(Some(d), 0.0) - self.flat_d_(Some(o));
        p += CONTEST_POS * (dpos / CONTEST_POS_M).tanh();
        if y > CATCH_TOP - 0.6 {
            let top = |m: &Match, q: PId| m.pl[q].height + m.pl[q].jump_h + m.pl[q].reach_extra();
            let diff = top(self, o) - top(self, d);
            p += CONTEST_REACH_K * (diff / CONTEST_REACH_M).tanh();
            let (oa, da) = (self.pl[o].air > 0.0, self.pl[d].air > 0.0);
            if oa && !da {
                p += CONTEST_TIMING;
            } else if da && !oa {
                p -= CONTEST_TIMING;
            }
        }
        if self.qualities {
            p += CONTEST_QUICK * (self.pl[o].quick - self.pl[d].quick);
        }
        if self.trail_k_(Some(d)) < 1.0 {
            p += CONTEST_TRAIL;
        }
        let v = self.disc.vel.length();
        p -= CONTEST_FAST_K * clampf((v - CONTEST_FAST[0]) / (CONTEST_FAST[1] - CONTEST_FAST[0]), 0.0, 1.0);
        clampf(p, 0.1, 0.9)
    }

    pub fn contest_(&mut self, o: PId, d: PId) -> Contest {
        let p = self.contest_chance_(o, d);
        self.contest_from_(o, d, p, None)
    }

    pub fn contest_from_(&mut self, _o: PId, d: PId, p: f64, int_k: Option<f64>) -> Contest {
        let u = self.rng.randf();
        if u < p {
            return Contest::Receiver;
        }
        if (p - 0.5).abs() < 0.15 && self.rng.randf() < CONTEST_BOTH {
            self.rs.contest_both += 1;
            return Contest::Receiver;
        }
        let y = self.disc.pos.y as f64;
        let h = self.pl[d].height;
        let v = self.disc.vel.length();
        if let Some(k) = int_k {
            return if self.rng.randf() < k { Contest::Interception } else { Contest::Block };
        }
        let mut k = CONTEST_INT;
        if y > h * 0.45 && y < h * 1.1 && v < CONTEST_FAST[0] {
            k += CONTEST_INT_CHEST;
        }
        if y > h + 0.3 || v > CONTEST_FAST[1] {
            k *= 0.5;
        }
        if self.rng.randf() < minf(k, CONTEST_INT_MAX) {
            Contest::Interception
        } else {
            Contest::Block
        }
    }
}

pub const CONT2_UNDER_END: f64 = 16.0;
pub const CONT2_DEEP_SHARE: f64 = 0.5;
pub const CONT2_DEEP_AT: f64 = 26.0;
pub const CONT2_DEEP_SIDE: f64 = 6.0;
pub const CONT2_OPEN_AT: f64 = 8.0;
pub const CONT2_OPEN_SIDE: f64 = 11.0;
pub const CONT2_UNDER_AT: f64 = 10.0;
pub const CONT2_UNDER_SIDE: f64 = 6.0;

impl Match {
    pub fn cont2_ok_(&self, p: PId) -> bool {
        self.realism_1217
            && self.pace_on()
            && self.set_play.is_empty()
            && self.phase == Phase::HOLD
            && self.holder.is_some()
            && self.pl[p].legs.is_empty()
            && self.pl[p].timer <= 0.0
            && self.pl[p].chain == 0
            && self.pending_to != Some(p)
            && !self.is_h_(Some(p))
            && !self.own_human(p)
    }

    pub fn cont2_(&mut self, p: PId, base: Vec3, d: i64) {
        let df = d as f64;
        let pp = self.pl[p].pos;
        let ahead = (pp.x as f64 - base.x as f64) * df;
        let ms = self.mark_side();
        let open = if ms.z.abs() > 0.1 {
            -signf(ms.z as f64)
        } else if (pp.z as f64 - base.z as f64).abs() > 3.0 {
            signf(pp.z as f64 - base.z as f64)
        } else {
            1.0
        };
        let (kind, to) = if ahead < CONT2_UNDER_END {
            if self.rng.randf() < CONT2_DEEP_SHARE {
                ("deep", Vec3::new(base.x as f64 + df * CONT2_DEEP_AT, 0.0, pp.z as f64 + open * CONT2_DEEP_SIDE * 0.5))
            } else {
                ("open side", Vec3::new(base.x as f64 + df * CONT2_OPEN_AT, 0.0, base.z as f64 + open * CONT2_OPEN_SIDE))
            }
        } else {
            ("back under", Vec3::new(base.x as f64 + df * CONT2_UNDER_AT, 0.0, base.z as f64 + open * CONT2_UNDER_SIDE))
        };
        let to = self.in_field_(to);
        self.pl[p].legs = arr![dict! {"to" => pp, "plant" => true, "t" => PLANT_MAX}, dict! {"to" => to, "t" => LEG_MAX}];
        self.pl[p].goal = pp;
        self.pl[p].sprint = true;
        self.pl[p].chain = CHAIN_MAX;
        self.pl[p].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
        self.rs.continuation_cuts += 1;
        self.rs.last_cont = Some((p, pp, self.clock));
        *self.rs.cont_kind.entry(kind.to_string()).or_default() += 1;
        if let Some(&t0) = self.rs.cut_at.get(p) {
            if t0 >= 0.0 {
                self.rs.cont_delay_sum += self.clock - t0;
                self.rs.cont_delay_n += 1;
            }
        }
    }

    pub fn cut_started_(&mut self, p: PId) {
        self.rs.cuts_started += 1;
        self.cut_mark_(p);
    }

    pub fn cut_mark_(&mut self, p: PId) {
        if self.rs.cut_at.len() < self.pl.len() {
            self.rs.cut_at.resize(self.pl.len(), -1.0);
        }
        self.rs.cut_at[p] = self.clock;
    }

    pub fn no_ai_hammer(&self) -> bool {
        self.realism_1217 && self.practice.is_empty() && !self.pickup && self.no_hammers[0]
    }

    pub fn no_hammers_now(&self) -> bool {
        self.realism_1217 && self.practice.is_empty() && self.no_hammers[self.pickup as usize]
    }

    pub fn is_hammer_row(id: &str) -> bool {
        id == "hammer" || id.starts_with("hammer_")
    }
}

pub const INVERTED: [&str; 3] = ["hammer", "scoober", "upside_down_backhand"];
pub const INVERTED_GROUPS: [&str; 3] = ["hammer", "scoober", "udbh"];
pub const HAMMER_WIND: f64 = 3.0;
pub const OVER_NO_HAMMER: f64 = 2.0;

impl Match {
    pub fn ai_hammer_ok_(&mut self, h: PId, calls: bool) -> bool {
        if !self.realism_1217 || !self.practice.is_empty() {
            return true;
        }
        if !self.pickup && self.no_hammers[0] {
            return false;
        }
        let calls = calls || self.wind_base.length() > HAMMER_WIND;
        calls && self.pl[h].idx < HANDLERS && self.rng.randf() < PICKUP_HAMMER
    }

    pub fn ttb_hammer_filter_(&mut self, weighed: &Arr, calls: bool) -> Arr {
        let weighed = &if self.no_hammers_now() {
            let out = Arr::new();
            for x in weighed.items() {
                let id = match x.arr().at(0) {
                    Var::Arr(f) => f.at(0).s().to_string(),
                    _ => String::new(),
                };
                if !Self::is_hammer_row(&id) {
                    out.push(x);
                }
            }
            out
        } else {
            weighed.clone()
        };
        if !self.realism_1217 || !self.practice.is_empty() {
            return weighed.clone();
        }
        let Some(h) = self.holder else { return weighed.clone() };
        let has = weighed.items().iter().any(|x| Self::ttb_inverted_(&x.arr()));
        if !has || self.ai_hammer_ok_(h, calls) {
            return weighed.clone();
        }
        let out = Arr::new();
        for x in weighed.items() {
            if !Self::ttb_inverted_(&x.arr()) {
                out.push(x);
            }
        }
        out
    }

    fn ttb_inverted_(x: &Arr) -> bool {
        match x.at(0) {
            Var::Arr(f) => {
                let id = f.at(0).s();
                id.starts_with("hammer") || INVERTED_GROUPS.contains(&crate::throw_bundle::mix_group(&id))
            }
            _ => false,
        }
    }
}

pub const D_LAYOUT_ONCE: f64 = 0.1;
pub const D_LAYOUT_MAX: f64 = 0.35;
pub const D_STRETCH_ONCE: f64 = 0.1;
pub const INT_SHARE: f64 = 0.1;
pub const INT_AT_HER: f64 = 0.35;
pub const CATCH_PREP: f64 = 0.25;
pub const DROP_DAGGER: f64 = 0.5;

impl Match {
    pub fn d_once_k(&self) -> f64 {
        if self.jv { D_ONCE_JV } else { 1.0 }
    }

    pub fn d_once_(&mut self, q: PId, what: u8) -> bool {
        let key = (self.stats.at("throws").i(), q, what);
        if self.d_judged.contains(&key) {
            return true;
        }
        self.d_judged.push(key);
        false
    }

    pub fn d_layout_once_(&mut self, k: f64) -> Option<PId> {
        let t = 1 - self.offence;
        for p in self.tm(t) {
            if Some(p) == self.dive_by || Self::p_has(&self.cannot_catch, p) || !self.knows_up(Some(p)) {
                continue;
            }
            let d = self.def_d_(Some(p));
            if d >= LAYOUT_REACH || self.d_once_(p, 0) {
                continue;
            }
            let rk = self.round_k_(Some(p));
            let c = minf(D_LAYOUT_ONCE * k, D_LAYOUT_MAX) * self.d_once_k() * rk * clampf(1.2 - d / LAYOUT_REACH, 0.2, 1.0) * self.zb.open_k;
            if self.rng.randf() < c {
                return Some(p);
            }
        }
        None
    }

    pub fn d_stretch_once_(&mut self) -> Option<PId> {
        for q in self.tm(1 - self.offence) {
            if self.pl[q].benched
                || self.def_rd_(Some(q), 0.0) > PR_DEF_REACH
                || !self.passing_(Some(q))
                || !self.knows_up(Some(q))
                || self.cup_decided_(Some(q))
                || self.d_once_(q, 1)
            {
                continue;
            }
            let k = clampf((PR_DEF_REACH - self.def_rd_(Some(q), 0.0)) / (PR_DEF_REACH - PR_DEF_FULL), 0.0, 1.0);
            let rk = self.round_k_(Some(q));
            let tk = self.trail_k_(Some(q));
            if self.rng.randf() < D_STRETCH_ONCE * self.d_once_k() * k * rk * tk * self.zb.open_k {
                return Some(q);
            }
        }
        None
    }

    pub fn dagger_drop_(&self) -> f64 {
        if !self.realism_1217 || self.is_pull {
            return 0.0;
        }
        let ft = self.release.as_ref().map_or(1e9, |r| r.borrow().flight_time);
        let need = crate::match_::defence::DM_LAG + CATCH_PREP;
        DROP_DAGGER * clampf(1.0 - ft / need, 0.0, 1.0)
    }
}

pub const FLOAT_DUMP_SHARE: f64 = 0.35;
pub const FLOAT_DUMP_ROOM: f64 = 2.0;
pub const FLOAT_DUMP_MAX: f64 = 22.0;
pub const FLOAT_ALONE: f64 = 7.0;
pub const FLOAT_DEEP: f64 = 0.45;
pub const FLOAT_DEEP_LEAD: f64 = 3.0;
pub const FLOAT_SHORT: f64 = 0.45;

impl Match {
    pub fn float_plan_(&mut self, best: PId, spot: Vec3, kind: &str, swinging: bool) -> Option<(f64, Vec3, &'static str)> {
        if !self.realism_1217 || !self.practice.is_empty() || !(kind == "backhand" || kind == "forehand") {
            return None;
        }
        let h = self.holder?;
        let hp = self.pl[h].pos;
        let d = self.dir[self.offence as usize];
        let df = d as f64;
        let dist = spot.distance_to(hp);
        let gain = (spot.x as f64 - hp.x as f64) * df;
        let t_flat = self.flight_time(kind, Dict::new(), dist);
        if t_flat < crate::match_::defence::DM_LAG + CATCH_PREP {
            return Some((FLOAT_SHORT, spot, "short"));
        }
        if dist >= HUCK_LEN {
            let nd = self.nearest_(1 - self.offence, spot, None).map_or(1e9, |q| self.pl[q].pos.distance_to(spot));
            if nd >= FLOAT_ALONE {
                let v = self.pl[best].vel;
                let run = Vec3::new(v.x as f64, 0.0, v.z as f64);
                let at = if run.length() > 1.0 { spot + run.normalized() * FLOAT_DEEP_LEAD } else { spot };
                return Some((FLOAT_DEEP, self.in_field_(at), "deep"));
            }
            return None;
        }
        if self.defence[(1 - self.offence) as usize] == "zone" {
            return None;
        }
        let bp = self.pl[best].pos;
        let room = self.nearest_(1 - self.offence, bp, None).map_or(1e9, |q| self.pl[q].pos.distance_to(bp));
        if (gain < -DUMP_BEHIND || swinging) && dist <= FLOAT_DUMP_MAX && room >= FLOAT_DUMP_ROOM && self.rng.randf() < FLOAT_DUMP_SHARE {
            let mut at = spot;
            if let Some(m) = self.nearest_(1 - self.offence, bp, None) {
                let mp = self.pl[m].pos;
                let away = Vec3::new(bp.x as f64 - mp.x as f64, 0.0, bp.z as f64 - mp.z as f64);
                if away.length() > 0.1 {
                    at = Vec3::new(spot.x as f64, 0.0, spot.z as f64) + away.normalized() * DUMP_LEAD;
                }
            }
            if gain < -DUMP_BEHIND && (at.x as f64 - hp.x as f64) * df > -DUMP_BEHIND {
                at.x = (hp.x as f64 - df * DUMP_BEHIND) as f32;
            }
            return Some((DUMP_FLOAT, self.in_field_(at), "dump"));
        }
        None
    }
}

pub const D_CATCHER_ONCE: f64 = 0.1;
pub const D_ONCE_JV: f64 = 0.7;

impl Match {
    pub fn undagger_(&mut self, r: Shared<Release>, from: Vec3) -> Shared<Release> {
        if !self.realism_1217 || !self.practice.is_empty() {
            return r;
        }
        let (kind, ft, floaty, to) = {
            let b = r.borrow();
            (b.kind.clone(), b.flight_time, b.floaty, b.arrival)
        };
        if ft >= crate::match_::defence::DM_LAG + CATCH_PREP || floaty > 0.0 || !matches!(kind.as_str(), "backhand" | "forehand" | "low_backhand" | "low_forehand") {
            return r;
        }
        let flat = kind.trim_start_matches("low_");
        let to = Vec3::new(to.x as f64, 0.0, to.z as f64);
        let r2 = crate::throw_solver::solve_shaped(from, to, flat, false, false, 0.0, FLOAT_SHORT, 0.0, 0.0, 0.0);
        if r2.borrow().reachable {
            let n = self.stats.get("floaters", 0).i() + 1;
            self.stats.set("floaters", n);
            *self.rs.float_why.entry("short".into()).or_default() += 1;
            return r2;
        }
        r
    }
}
