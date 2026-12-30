// SPDX-License-Identifier: MPL-2.0
#![allow(unused_variables, unused_mut, non_snake_case, clippy::too_many_arguments)]

use super::*;
use super::core::ix;
use crate::var::Key;
use vu_gd::{Vec2, Vec3};

const VINF: Vec3 = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);

const TB_BLOCK_GROUND: f64 = 0.2;
const TB_BLOCK_LOW: f64 = 0.45;
const TB_BLOCK_SHOULDER: f64 = 0.82;
const TB_BLOCK_OVER: f64 = 1.2;
const TB_BLOCK_JUMP: f64 = 1.55;
const TB_BLOCK_REACH: [f64; 4] = [0.55, 1.0, 0.75, 0.45];
const TB_BLOCK_DELAY: [f64; 4] = [0.2, 0.0, 0.3, 0.45];
const TB_SHIELD_R: f64 = 0.35;
const TB_SHIELD_TOP: f64 = 1.9;
const TB_SHIELD_K: f64 = 0.25;
const TB_IN_STRIDE: f64 = 4.0;
const TB_TRAIL_COS: f64 = -0.3;
const TB_TRAIL_K: f64 = 0.2;

fn tb_round_body(a: Vec3, b: Vec3, c: Vec3) -> f64 {
    let r = TB_SHIELD_R;
    let a2 = Vec2::f32(a.x, a.z);
    let b2 = Vec2::f32(b.x, b.z);
    let c2 = Vec2::f32(c.x, c.z);
    let ab = b2 - a2;
    let l2 = ab.length_squared();
    let direct = l2.sqrt();
    if l2 < 1e-6 {
        return direct;
    }
    let u = (c2 - a2).dot(ab) / l2;
    if u <= 0.0 || u >= 1.0 {
        return direct;
    }
    let near = a2 + ab * u;
    let off = near - c2;
    let perp = off.length();
    if perp >= r {
        return direct;
    }
    let n = if perp > 1e-4 { off / perp } else { Vec2::new(-(ab.y as f64), ab.x as f64).normalized() };
    let x = c2 + n * r;
    (x - a2).length() + (b2 - x).length()
}

fn tb_block_reach(h: f64, tall: f64) -> [f64; 3] {
    if h < TB_BLOCK_GROUND || h > TB_BLOCK_JUMP * tall {
        return [0.0, 1e9, 0.0];
    }
    let mut band = 0usize;
    if h >= TB_BLOCK_LOW * tall {
        band = 1;
    }
    if h >= TB_BLOCK_SHOULDER * tall {
        band = 2;
    }
    if h >= TB_BLOCK_OVER * tall {
        band = 3;
    }
    [TB_BLOCK_REACH[band], TB_BLOCK_DELAY[band], band as f64]
}

fn tb_trailing(c: Vec3, rc: Vec3, v: Vec3, q: Vec3) -> bool {
    let vf = Vec2::f32(v.x, v.z);
    if vf.length() < TB_IN_STRIDE {
        return false;
    }
    let u = vf.normalized();
    let off = Vec2::new(c.x as f64 - rc.x as f64, c.z as f64 - rc.z as f64);
    if off.length() < 0.05 || off.normalized().dot(u) > TB_TRAIL_COS {
        return false;
    }
    Vec2::new(q.x as f64 - rc.x as f64, q.z as f64 - rc.z as f64).dot(u) >= -0.3
}

fn var_inc(v: Var, n: i64) -> Var {
    match v {
        Var::Float(f) => Var::Float(f + n as f64),
        Var::Int(i) => Var::Int(i + n),
        other => panic!("stat counter of {other:?}"),
    }
}

fn d2(ax: f32, az: f32, bx: f32, bz: f32) -> Vec2 {
    Vec2::new(ax as f64 - bx as f64, az as f64 - bz as f64)
}

impl Match {
    fn stat_inc(&self, key: &str) {
        let v = self.stats.get(key, 0);
        self.stats.set(key, var_inc(v, 1));
    }
    pub(crate) fn tm(&self, t: i64) -> Vec<PId> {
        self.teams[ix(t, 2)].clone()
    }
    fn num(&self, p: PId) -> i64 {
        self.pl[p].number
    }
    fn inner_of(&self, p: PId) -> Shared<crate::inner::Inner> {
        self.pl[p].inner.clone().unwrap()
    }
    fn tune_f(&self, k: &str) -> f64 {
        self.tune.at(k).f()
    }
    fn flat_to(&self, p: PId) -> f64 {
        d2(self.pl[p].pos.x, self.pl[p].pos.z, self.disc.pos.x, self.disc.pos.z).length()
    }
    fn release_path(&self) -> Vec<(f64, Vec3)> {
        match &self.release {
            Some(r) => r.borrow().path.clone(),
            None => Vec::new(),
        }
    }
    pub(crate) fn p_has(a: &Arr, p: PId) -> bool {
        a.has(&Var::P(p))
    }

    pub fn fly_(&mut self, dt: f64) {
        if self.rolling {
            self.roll_step_(dt);
            return;
        }
        let prev = self.disc.pos;
        if self.cont_cuts {
            self.cont_step_();
        }
        if !self.pop.is_empty() {
            if self.pop_step_(dt) {
                return;
            }
        } else {
            crate::disc_flight::step(&mut self.disc, dt, self.wind);
        }
        if self.practice == "throw" && self.tp_fly_() {
            return;
        }
        if field::in_bounds(self.disc.pos) {
            self.last_in = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
        }
        self.free_chase_(dt);
        self.awareness_();
        if let Some(rc) = self.receiver {
            if (self.disc.pos.y as f64) < CATCH_TOP && self.disc.time > 0.25 {
                let rd = d2(self.pl[rc].pos.x, self.pl[rc].pos.z, self.disc.pos.x, self.disc.pos.z).length();
                if rd < self.recv_closest {
                    self.recv_closest = rd;
                    self.recv_closest_at = arr![
                        self.disc.pos.y as f64,
                        self.disc.time,
                        self.pl[rc].vel.length(),
                        self.disc.vel.length()
                    ];
                }
            }
        }
        if !self.deflect.is_empty()
            && self.deflect.at("n").i() < 2
            && self.disc.time >= self.deflect.at("until").f()
            && self.cannot_catch.has(&self.deflect.at("by"))
        {
            let by = self.deflect.at("by");
            self.cannot_catch.erase(&by);
        }
        if self.greatest_check_() {
            return;
        }
        if self.jb_step_() {
            return;
        }
        if self.set_block_() {
            return;
        }
        if self.disc.time > CATCH_FROM && self.disc.pos.y as f64 >= CATCH_TOP && !self.is_pull {
            self.jumps_();
            let mut hi = self.leap_catch_();
            if let Some(h) = hi {
                if self.scripted && (self.pl[h].team != self.offence || Self::p_has(&self.cannot_catch, h)) {
                    hi = None;
                }
            }
            if let Some(h) = hi {
                if self.over_out_() && (self.pl[h].team != self.offence || !field::in_bounds(self.pl[h].pos)) {
                    hi = None;
                }
            }
            if let Some(h) = hi {
                if !self.glass_between_(Some(h)) {
                    if self.pl[h].team == self.offence {
                        self.caught_(Some(h), "");
                    } else {
                        self.def_how = "leap".to_string();
                        self.defended_(Some(h));
                    }
                    return;
                }
            }
        }
        let layouts_before = self.layouts;
        if self.disc.time > CATCH_FROM && (self.disc.pos.y as f64) < CATCH_TOP && self.disc.pos.y as f64 > 0.05 {
            let over = self.over_out_();
            let no_d = over || self.scripted;
            let mut off_c = self.catcher_(self.offence);
            if over {
                if let Some(o) = off_c {
                    if !field::in_bounds(self.pl[o].pos) {
                        off_c = None;
                    }
                }
            }
            let mut def_c: Option<PId> = if self.is_pull || self.disc.time < DEF_FROM || no_d {
                None
            } else {
                self.catcher_(1 - self.offence)
            };
            self.def_how = "catcher".to_string();
            if def_c.is_none() && !self.is_pull && !no_d && self.disc.time >= DEF_FROM && self.dive_reaches_() {
                def_c = self.dive_by;
                self.def_how = "hdive".to_string();
            }
            let pr = self.practice != "" && !self.is_pull;
            let eff = !self.is_pull && !no_d;
            let bid_top = if pr { PR_BID_TOP } else { LAYOUT_TOP };
            self.jumps_();
            if off_c.is_none() && !over && self.disc.vel.y < 0.0 && (self.disc.pos.y as f64) < bid_top {
                off_c = self.layout_(self.offence, LAYOUT_CHANCE * (if pr { PR_BID } else { 1.0 }));
                if let Some(o) = off_c {
                    let n = self.num(o);
                    self.say(&format!("Layout! #{}", n));
                    self.layouts += 1;
                    self.layout_by = off_c;
                }
            }
            if off_c.is_none() && self.receiver.is_some() && !self.is_pull && (self.disc.pos.y as f64) < CATCH_TOP - 0.3 {
                let rc = self.receiver.unwrap();
                if d2(self.pl[rc].pos.x, self.pl[rc].pos.z, self.disc.pos.x, self.disc.pos.z).length() < BID_REACH
                    && self.passing_(Some(rc))
                    && (!over || field::in_bounds(self.pl[rc].pos))
                    && !Self::p_has(&self.cannot_catch, rc)
                    && self.rng.randf() < BID_CHANCE
                {
                    off_c = Some(rc);
                }
            }
            if off_c.is_none() && !over {
                off_c = self.last_bid_();
            }
            if off_c.is_none() && !over && crate::fixes::receiver_commands() {
                if let Some(d) = self.dive_by {
                    if self.pl[d].team == self.offence
                        && Some(d) != self.thrower
                        && self.reach_left > 0.0
                        && self.disc.pos.y as f64 <= DIVE_TOP
                        && self.flat_d_(Some(d)) <= LAYOUT_REACH
                        && !Self::p_has(&self.cannot_catch, d)
                    {
                        off_c = Some(d);
                    }
                }
            }
            if def_c.is_none() && eff && self.disc.time >= DEF_FROM && (self.disc.pos.y as f64) < CATCH_TOP - 0.3 {
                def_c = if self.realism_1217 { self.d_stretch_once_() } else { self.pr_def_stretch_() };
                self.def_how = "stretch".to_string();
                self.def_dive_(def_c, off_c);
            }
            if def_c.is_none() && eff && self.disc.time >= DEF_FROM && self.disc.pos.y as f64 >= CATCH_TOP - 0.3 {
                def_c = self.jump_bat_();
                self.def_how = "bat".to_string();
            }
            if def_c.is_none()
                && !self.is_pull
                && !no_d
                && self.disc.vel.y < 0.0
                && (self.disc.pos.y as f64) < LAYOUT_TOP
            {
                let k = self.def_layout_k_();
                def_c = if self.realism_1217 && self.practice.is_empty() {
                    self.d_layout_once_(k)
                } else {
                    self.layout_(1 - self.offence, LAYOUT_CHANCE * 0.5 * k)
                };
                self.def_how = "layout".to_string();
                if def_c.is_some() && off_c.is_none() {
                    self.layouts += 1;
                    self.layout_by = def_c;
                }
            }
            let ints0 = self.interceptions;
            let contest = match off_c {
                Some(o) if eff && self.disc.time >= DEF_FROM && !over => self.contest_defender_(o, def_c).map(|d| (o, d)),
                _ => None,
            };
            if let Some((o, d)) = contest {
                self.rs.contested += 1;
                if self.realism_1217 {
                    match self.contest_(o, d) {
                        realism::Contest::Receiver => {
                            self.rs.contest_recv += 1;
                            let how = if self.flat_d_(Some(o)) > REACH { "stretch" } else { "" };
                            self.caught_(Some(o), how);
                        }
                        c => {
                            if c == realism::Contest::Interception {
                                self.rs.contest_int += 1;
                            } else {
                                self.rs.contest_block += 1;
                            }
                            self.def_how = "jump ball".to_string();
                            self.force_int = Some(c == realism::Contest::Interception);
                            self.defended_(Some(d));
                            self.force_int = None;
                        }
                    }
                    return;
                }
            }
            if let (Some(o), Some(d)) = (off_c, def_c) {
                if self.def_rd_(Some(d), 0.0) < self.flat_d_(Some(o)) {
                    off_c = None;
                }
            }
            if off_c.is_some() && def_c.is_none() && eff && self.disc.time >= DEF_FROM && !self.realism_1217 {
                def_c = self.jump_ball_(off_c);
                if def_c.is_some() {
                    self.def_how = "jump ball".to_string();
                    off_c = None;
                }
            }
            if off_c.is_some() && def_c.is_none() && eff && self.disc.time >= DEF_FROM && !self.realism_1217 {
                def_c = self.pr_contest_();
                self.def_how = "contest".to_string();
                if def_c.is_some() {
                    self.def_dive_(def_c, None);
                    off_c = None;
                }
            }
            if let Some(o) = off_c {
                let how = if (off_c == self.layout_by && self.layouts > layouts_before) || (crate::fixes::receiver_commands() && off_c == self.dive_by && self.dive_by.is_some()) {
                    "dive"
                } else if off_c == self.receiver && self.flat_d_(Some(o)) > REACH {
                    "stretch"
                } else {
                    ""
                };
                if contest.is_some() {
                    self.rs.contest_recv += 1;
                }
                self.caught_(Some(o), how);
                return;
            }
            if let Some(d) = def_c {
                self.defended_(Some(d));
                if contest.is_some() {
                    if self.interceptions > ints0 {
                        self.rs.contest_int += 1;
                    } else {
                        self.rs.contest_block += 1;
                    }
                }
                return;
            }
            if self.tip_away_() {
                return;
            }
        }
        if self.disc.pos.y as f64 <= 0.0 {
            self.disc.pos.y = 0.0;
            self.grounded_(prev);
        }
    }
    pub fn set_block_(&mut self) -> bool {
        if self.set_judged
            || !self.set_rule
            || self.is_pull
            || self.scripted
            || self.receiver.is_none()
            || self.practice == "throw"
            || self.disc.time < SET_HANG
            || self.disc.vel.y >= 0.0
            || self.disc.pos.y as f64 > CATCH_TOP
            || self.over_out_()
        {
            return false;
        }
        let receiver = self.receiver.unwrap();
        let mut best: Option<PId> = None;
        for q in self.tm(1 - self.offence) {
            if self.pl[q].benched
                || !self.knows_up(Some(q))
                || !self.settled_(Some(q))
                || self.flat_d_(Some(q)) > self.tune_f("def_reach") + 0.3 + BOX_ROUND
            {
                continue;
            }
            if best.is_none() || self.flat_d_(Some(q)) < self.flat_d_(best) {
                best = Some(q);
            }
        }
        if self.flat_d_(Some(receiver)) > REACH + 0.3
            && (best.is_none() || self.flat_d_(best) > self.tune_f("def_reach") + 0.3)
        {
            return false;
        }
        self.set_judged = true;
        if best.is_none() || !self.settled_(Some(receiver)) || self.flat_d_(Some(receiver)) > REACH + 0.5 + BOX_ROUND {
            return false;
        }
        let best = best.unwrap();
        if self.def_rd_(Some(best), 0.0) > self.tune_f("def_reach") + BOX_ROUND {
            return false;
        }
        let d_first = self.flat_d_(Some(best)) <= self.flat_d_(Some(receiver));
        let d_wins = (self.box_rng.randf() < BOX_WIN) == d_first;
        if d_wins {
            self.set_blocks += 1;
            let n = self.num(best);
            self.say(&format!("#{}, {}, gets a hand to it", n, if d_first { "boxing out" } else { "round her" }));
            self.def_how = "set".to_string();
            self.defended_(Some(best));
        } else {
            self.box_catches += 1;
            self.caught_(Some(receiver), "");
        }
        true
    }
    pub fn settled_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        let then = self.pl[p].seen_at(SETTLED_TICKS);
        d2(self.pl[p].pos.x, self.pl[p].pos.z, then.x, then.z).length() < SET_MOVED
    }
    pub fn over_out_(&mut self) -> bool {
        !self.is_pull && !field::in_bounds(Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z))
    }
    pub fn leap_lift(left: f64) -> f64 {
        let f = clampf(left / GREATEST_AIR, 0.0, 1.0);
        GREATEST_H * 4.0 * f * (1.0 - f)
    }
    pub fn path_at_(&mut self, t: f64) -> Vec3 {
        let Some(r) = &self.release else { return VINF };
        for e in r.borrow().path.iter() {
            if e.0 >= t {
                return e.1;
            }
        }
        VINF
    }
    pub fn greatest_check_(&mut self) -> bool {
        if self.is_pull || self.disc.time < CATCH_FROM {
            return false;
        }
        if let Some(p) = self.air_by {
            if self.holder.is_some()
                || self.air_left < GREATEST_FLIP + 0.05
                || (self.disc.pos.y as f64) < 0.4
                || self.disc.pos.y as f64 > GREATEST_TOP + 0.3
                || self.flat_d_(Some(p)) > GREATEST_HANDS
            {
                return false;
            }
            let mate = self.greatest_mate_of_(Some(p));
            if mate.is_none() {
                return false;
            }
            self.greatest_(Some(p), mate);
            return true;
        }
        if self.release.is_none() {
            return false;
        }
        let path = self.release_path();
        for p in self.tm(self.offence) {
            if Some(p) == self.thrower
                || self.pl[p].benched
                || self.pl[p].air > 0.0
                || Some(p) == self.dive_by
                || !field::in_bounds(self.pl[p].pos)
            {
                continue;
            }
            let inside = minf(
                field::pitch_l() - absf(self.pl[p].pos.x as f64),
                field::pitch_w() - absf(self.pl[p].pos.z as f64),
            );
            if inside > GREATEST_LINE {
                continue;
            }
            let mut meet: Option<(f64, Vec3, Vec3)> = None;
            for e in path.iter() {
                let tau = e.0 - self.disc.time;
                if tau < GREATEST_RISE[0] {
                    continue;
                }
                if tau > GREATEST_RISE[1] {
                    break;
                }
                let at = e.1;
                let flat = Vec3::f32(at.x, 0.0, at.z);
                if field::in_bounds(flat)
                    || at.y as f64 > GREATEST_TOP
                    || (at.y as f64) < 0.4
                    || maxf(absf(at.x as f64) - field::pitch_l(), absf(at.z as f64) - field::pitch_w()) > GREATEST_OUT
                {
                    continue;
                }
                let to = Vec3::new(
                    flat.x as f64 - self.pl[p].pos.x as f64,
                    0.0,
                    flat.z as f64 - self.pl[p].pos.z as f64,
                );
                if to.length() <= GREATEST_FLY * tau + GREATEST_HANDS * 0.8 {
                    meet = Some((tau, at, to));
                    break;
                }
            }
            let Some((tau, at, to)) = meet else { continue };
            let planned = self.pl[p].role == "receive" && self.pl[p].line_plan == "greatest";
            if !planned && self.rng.randf() > GREATEST_CHANCE {
                continue;
            }
            if self.greatest_mate_of_(Some(p)).is_none() {
                continue;
            }
            self.leaps += 1;
            self.leap_lead = tau;
            self.leap_catch_y = at.y as f64 - Self::leap_lift(GREATEST_AIR - tau);
            self.air_by = Some(p);
            self.air_left = GREATEST_AIR;
            self.pl[p].air = GREATEST_AIR;
            self.pl[p].steer = Vec3::ZERO;
            let fly = maxf(0.0, to.length() - GREATEST_HANDS * 0.6);
            self.pl[p].vel = to.normalized() * minf(fly / tau, GREATEST_FLY);
            return false;
        }
        false
    }
    pub fn greatest_mate_of_(&mut self, p: Option<PId>) -> Option<PId> {
        let p = p.unwrap();
        let mut mate: Option<PId> = None;
        for q in self.tm(self.offence) {
            if q != p
                && !self.pl[q].benched
                && field::in_bounds(self.pl[q].pos)
                && self.pl[q].pos.distance_to(self.pl[p].pos) < GREATEST_MATE
                && (mate.is_none() || self.pl[q].pos.distance_to(self.pl[p].pos) < self.pl[mate.unwrap()].pos.distance_to(self.pl[p].pos))
            {
                mate = Some(q);
            }
        }
        mate
    }
    pub fn greatest_(&mut self, p: Option<PId>, mate: Option<PId>) {
        let p = p.unwrap();
        self.greatests += 1;
        self.highlight_("The greatest", Some(p), HL_GREATEST);
        let n = self.num(p);
        self.say(&format!("The greatest! #{} leaps out, catches it in the air and throws it back in", n));
        let g = self.stats.get("greatests", 0);
        self.stats.set("greatests", var_inc(g, 1));
        self.take_(Some(p));
        let target = self.lead_for(mate, "backhand", Dict::new());
        let kind = self.side_throw(target);
        let from = self.pl[p].pos
            + Vec3::new(self.pl[p].vel.x as f64, 0.0, self.pl[p].vel.z as f64) * GREATEST_FLIP
            + Vec3::new(0.0, Self::leap_lift(self.air_left - GREATEST_FLIP), 0.0);
        let r = crate::throw_solver::solve_auto(from, target, &kind, false);
        self.start_throw_(r, mate);
        self.windup_left = GREATEST_FLIP;
    }
    pub fn passing_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        let off = d2(self.disc.pos.x, self.disc.pos.z, self.pl[p].pos.x, self.pl[p].pos.z);
        let rel = d2(self.disc.vel.x, self.disc.vel.z, self.pl[p].vel.x, self.pl[p].vel.z);
        off.dot(rel) >= 0.0
    }
    pub fn flat_d_(&mut self, p: Option<PId>) -> f64 {
        self.flat_to(p.unwrap())
    }
    pub fn def_d_(&mut self, q: Option<PId>) -> f64 {
        let q = q.unwrap();
        match self.receiver {
            Some(r)
                if self.pl[r].team != self.pl[q].team
                    && self.pl[q].team != self.offence
                    && !self.is_pull
                    && self.disc.pos.y as f64 <= TB_SHIELD_TOP =>
            {
                tb_round_body(self.pl[q].pos, self.disc.pos, self.pl[r].pos)
            }
            _ => self.flat_to(q),
        }
    }
    pub fn def_rd_(&mut self, q: Option<PId>, lift: f64) -> f64 {
        let qq = q.unwrap();
        let hk = tb_block_reach(self.disc.pos.y as f64 - lift, self.pl[qq].height)[0] / TB_BLOCK_REACH[1];
        if hk > 0.01 {
            self.def_d_(q) / hk
        } else {
            INF
        }
    }
    pub fn round_k_(&mut self, q: Option<PId>) -> f64 {
        if self.def_d_(q) > self.flat_d_(q) + 1e-3 {
            TB_SHIELD_K
        } else {
            1.0
        }
    }
    pub fn def_layout_k_(&mut self) -> f64 {
        let mut k = 1.0;
        if self.big_point() {
            k = DEF_LAYOUT_BIG;
        }
        for q in self.tm(1 - self.offence) {
            if !self.pl[q].benched
                && self.flat_d_(Some(q)) < LAYOUT_REACH
                && field::in_attacking_endzone(self.pl[q].pos, self.dir[ix(self.offence, 2)])
            {
                k = DEF_LAYOUT_BIG;
            }
        }
        k
    }
    pub fn def_dive_(&mut self, q: Option<PId>, off_c: Option<PId>) {
        let Some(qq) = q else { return };
        if Some(qq) == self.dive_by
            || off_c.is_some()
            || self.flat_d_(q) < self.tune_f("def_reach")
            || self.disc.pos.y as f64 > LAYOUT_TOP + 0.3
        {
            return;
        }
        let k = self.def_layout_k_();
        if self.rng.randf() < minf(DEF_DIVE_SHARE * k, 0.7) {
            self.layouts += 1;
            self.layout_by = q;
            let n = self.num(qq);
            self.say(&format!("Layout D! #{}", n));
        }
    }
    pub fn big_point(&mut self) -> bool {
        if self.practice != "" {
            return false;
        }
        let hi = maxi(self.score[0], self.score[1]);
        hi == self.game_to() - 1 || (hi >= self.late_from() && absi(self.score[0] - self.score[1]) <= 1)
    }
    pub fn jumps_(&mut self) {
        if (self.disc.pos.y as f64) < JUMP_FROM
            || self.disc.pos.y as f64 > CATCH_TOP + 0.3 + LEAP_MORE + TALL_MORE
            || self.disc.time < DEF_FROM
        {
            return;
        }
        for t in 0..2i64 {
            for q in self.tm(t) {
                if self.pl[q].benched
                    || self.pl[q].air > 0.0
                    || Some(q) == self.thrower
                    || Self::p_has(&self.jumped, q)
                    || self.flat_d_(Some(q)) > JUMP_REACH
                {
                    continue;
                }
                if self.disc.pos.y as f64 > CATCH_TOP + 0.3 + (self.pl[q].jump_h - JUMP_H) + self.pl[q].reach_extra() {
                    continue;
                }
                if t == self.offence && Some(q) != self.receiver {
                    continue;
                }
                if (self.over_out_() || self.scripted)
                    && (t != self.offence || !field::in_bounds(self.pl[q].pos) || Self::p_has(&self.cannot_catch, q))
                {
                    continue;
                }
                if self.is_h_(Some(q)) && t != self.offence {
                    continue;
                }
                if !self.knows_up(Some(q)) {
                    continue;
                }
                if (t == self.offence || self.jb_on()) && !self.jump_now_(Some(q)) {
                    continue;
                }
                self.jumped.push(Var::P(q));
                self.pl[q].air = JUMP_AIR;
                self.jumps += 1;
                self.jump_by = Some(q);
            }
        }
    }
    pub fn jump_now_(&mut self, q: Option<PId>) -> bool {
        let q = q.unwrap();
        let path = self.release_path();
        if self.release.is_none() || path.is_empty() {
            return true;
        }
        let top = CATCH_TOP
            + (self.pl[q].jump_h - JUMP_H)
            + (if self.pl[q].jump_h > JUMP_H + 0.1 { LEAP_MORE } else { 0.0 })
            + self.pl[q].reach_extra();
        for e in path.iter() {
            let t = e.0 - self.disc.time;
            let at = e.1;
            if t < 0.0 || d2(at.x, at.z, self.pl[q].pos.x, self.pl[q].pos.z).length() > REACH {
                continue;
            }
            if at.y as f64 > top {
                continue;
            }
            if (at.y as f64) < CATCH_TOP - JUMP_H {
                return false;
            }
            return t <= JUMP_AIR * 0.5 + 0.02;
        }
        false
    }
    pub fn leap_catch_(&mut self) -> Option<PId> {
        for t in [1 - self.offence, self.offence] {
            for q in self.tm(t) {
                if self.pl[q].benched
                    || self.pl[q].air <= 0.0
                    || Some(q) == self.thrower
                    || self.disc.pos.y as f64 > CATCH_TOP + (self.pl[q].jump_h - JUMP_H) + self.pl[q].reach_extra()
                {
                    continue;
                }
                if t == self.offence
                    && Some(q) == self.receiver
                    && self.flat_d_(Some(q)) < REACH
                    && !self.milking_(Some(q))
                    && self.rng.randf() < 0.35
                {
                    return Some(q);
                }
                if t != self.offence {
                    let lift = LEAP_MORE + maxf(self.pl[q].reach_extra(), 0.0) + self.pl[q].jump_h - JUMP_H;
                    if self.def_rd_(Some(q), lift) < self.tune_f("def_reach") && !self.jb_going_(q) && !(self.jb_on() && self.d_once_(q, 3)) && self.rng.randf() < PR_DEF_CHANCE * 2.0 {
                        return Some(q);
                    }
                }
            }
        }
        None
    }
    pub fn jump_bat_(&mut self) -> Option<PId> {
        if self.disc.pos.y as f64 > CATCH_TOP + 0.2 + TALL_MORE {
            return None;
        }
        for q in self.tm(1 - self.offence) {
            if self.disc.pos.y as f64 > CATCH_TOP + 0.2 + maxf(self.pl[q].reach_extra(), 0.0) {
                continue;
            }
            if self.pl[q].air > 0.0 && self.def_rd_(Some(q), 0.0) < self.tune_f("def_reach") && !self.jb_going_(q) && !(self.jb_on() && self.d_once_(q, 4)) && self.rng.randf() < PR_DEF_CHANCE * 2.0 {
                return Some(q);
            }
        }
        None
    }
    pub fn pr_def_stretch_(&mut self) -> Option<PId> {
        for q in self.tm(1 - self.offence) {
            if self.pl[q].benched
                || self.def_rd_(Some(q), 0.0) > PR_DEF_REACH
                || !self.passing_(Some(q))
                || !self.knows_up(Some(q))
                || self.cup_decided_(Some(q))
            {
                continue;
            }
            let rk = self.round_k_(Some(q));
            let tk = self.trail_k_(Some(q));
            if self.rng.randf() < PR_DEF_CHANCE * rk * tk {
                return Some(q);
            }
        }
        None
    }
    pub fn trail_k_(&mut self, q: Option<PId>) -> f64 {
        let q = q.unwrap();
        let Some(r) = self.receiver else { return 1.0 };
        if self.pl[q].team == self.pl[r].team {
            return 1.0;
        }
        if tb_trailing(
            self.pl[q].pos,
            self.pl[r].pos,
            Vec3::f32(self.pl[r].vel.x, 0.0, self.pl[r].vel.z),
            self.disc.pos,
        ) {
            TB_TRAIL_K
        } else {
            1.0
        }
    }
    pub fn jump_ball_(&mut self, off_c: Option<PId>) -> Option<PId> {
        if self.release.is_none()
            || !OVERHEAD_KINDS.contains(&self.release.as_ref().unwrap().borrow().kind.as_str())
            || off_c != self.receiver
            || self._jump_judged == self.stats.at("throws").i()
        {
            return None;
        }
        self._jump_judged = self.stats.at("throws").i();
        let mut near: Vec<PId> = Vec::new();
        for q in self.tm(1 - self.offence) {
            let lift = self.adapt_lift(q);
            if !self.pl[q].benched && self.knows_up(Some(q)) && self.def_rd_(Some(q), lift) < JUMP_BALL_REACH {
                near.push(q);
            }
        }
        if near.is_empty() {
            return None;
        }
        {
            let me: &mut Match = self;
            vu_gd::sort::sort_custom(&mut near, |a: &PId, b: &PId| me.def_rd_(Some(*a), 0.0) < me.def_rd_(Some(*b), 0.0));
        }
        let share = if near.len() >= 2 { JUMP_BALL_CROWD } else { JUMP_BALL_ONE };
        if self.rng.randf() < share {
            Some(near[0])
        } else {
            None
        }
    }
    pub fn pr_contest_(&mut self) -> Option<PId> {
        let mut best: Option<PId> = None;
        for q in self.tm(1 - self.offence) {
            if !self.pl[q].benched
                && self.knows_up(Some(q))
                && self.def_rd_(Some(q), 0.0) < PR_DEF_REACH
                && (best.is_none() || self.def_rd_(Some(q), 0.0) < self.def_rd_(best, 0.0))
            {
                best = Some(q);
            }
        }
        let best = best?;
        let k = clampf((PR_DEF_REACH - self.def_rd_(Some(best), 0.0)) / (PR_DEF_REACH - PR_DEF_FULL), 0.0, 1.0);
        let rk = self.round_k_(Some(best));
        let tk = self.trail_k_(Some(best));
        if self.rng.randf() < PR_CONTEST * k * rk * tk {
            Some(best)
        } else {
            None
        }
    }
    pub fn dive_busy(&mut self) -> bool {
        self.dive_by.is_some() && self.dive_by == self.human
    }
    pub fn dive_end_(&mut self) {
        self.dive_left = 0.0;
        self.reach_left = 0.0;
        self.down_left = 0.0;
        self.dive_by = None;
    }
    pub fn ctl_(&mut self) -> Option<PId> {
        if self.human.is_some() || !crate::fixes::receiver_commands() {
            return self.human;
        }
        let t = self.acting_team();
        if t >= 0 { self.own_of(t) } else { None }
    }
    pub fn recv_may_(&mut self) -> bool {
        let Some(me) = self.ctl_() else { return false };
        crate::fixes::receiver_commands()
            && self.phase == Phase::FLIGHT
            && !self.is_pull
            && self.release.is_some()
            && self.holder != Some(me)
            && self.thrower != Some(me)
            && self.pl[me].team == self.offence
    }
    pub fn human_recv_go(&mut self) -> bool {
        if !self.recv_may_() {
            return false;
        }
        let me = self.ctl_().unwrap();
        let (mp, speed) = (self.pl[me].pos, self.pl[me].speed);
        let mut best: Option<Vec3> = None;
        let mut near = (1e9, Vec3::ZERO);
        for e in self.release_path().iter() {
            let t = e.0 - self.disc.time;
            let q = e.1;
            if t < 0.1 || (q.y as f64) < 0.3 || q.y as f64 > CATCH_TOP {
                continue;
            }
            let dq = d2(q.x, q.z, mp.x, mp.z).length();
            if maxf(dq - REACH * 0.6, 0.0) / speed <= t {
                best = Some(Vec3::f32(q.x, 0.0, q.z));
                break;
            }
            if dq < near.0 {
                near = (dq, Vec3::f32(q.x, 0.0, q.z));
            }
        }
        let spot = match best {
            Some(b) => b,
            None if near.0 < 1e8 => near.1,
            None => return false,
        };
        self.recv_go_spot = self.in_field_(spot);
        self.recv_go_left = 3.0;
        true
    }
    pub fn call_stance(&mut self, kind: &str) -> bool {
        if !crate::fixes::defender_stances() || !["front", "prevent", ""].contains(&kind) {
            return false;
        }
        let Some(me) = self.ctl_() else { return false };
        if self.pl[me].team == self.offence || self.pl[me].role == "mark" {
            return false;
        }
        self.stance = kind.to_string();
        let n = self.num(me);
        if kind != "" {
            self.say(&format!("#{} plays {}", n, kind));
        }
        true
    }
    pub fn command_goal_(&mut self, p: PId, dt: f64) -> bool {
        if Some(p) != self.ctl_() {
            return false;
        }
        if self.recv_go_left > 0.0 {
            self.recv_go_left -= dt;
            if self.phase == Phase::FLIGHT && self.pl[p].team == self.offence && self.pl[p].pos.distance_to(self.recv_go_spot) > 0.3 {
                self.pl[p].goal = self.recv_go_spot;
                self.pl[p].sprint = true;
                return true;
            }
            self.recv_go_left = 0.0;
        }
        if !self.stance.is_empty() {
            let q = self.pl[p].mark;
            let ok = crate::fixes::defender_stances()
                && self.pl[p].team != self.offence
                && self.pl[p].role != "mark"
                && (self.phase == Phase::HOLD || self.phase == Phase::FLIGHT);
            let (Some(q), true) = (q, ok) else {
                if self.pl[p].team == self.offence {
                    self.stance = String::new();
                }
                return false;
            };
            if self.pl[q].team != self.offence || self.pl[q].benched {
                return false;
            }
            let qp = self.pl[q].pos;
            let d = self.dir[ix(self.offence, 2)] as f64;
            let g = if self.stance == "front" {
                let from = match self.holder {
                    Some(h) => self.pl[h].pos,
                    None => self.disc.pos,
                };
                let v = Vec3::new(from.x as f64 - qp.x as f64, 0.0, from.z as f64 - qp.z as f64);
                let v = if v.length() > 0.1 { v.normalized() } else { Vec3::new(-d, 0.0, 0.0) };
                Vec3::f32(qp.x, 0.0, qp.z) + v * FRONT_D
            } else {
                Vec3::f32(qp.x, 0.0, qp.z) + Vec3::new(d * PREVENT_D, 0.0, 0.0)
            };
            let g = self.in_field_(g);
            self.pl[p].goal = g;
            self.pl[p].sprint = self.pl[p].pos.distance_to(g) > 6.0;
            return true;
        }
        false
    }
    pub fn human_dive(&mut self, toward: Vec3, at_disc: bool) -> bool {
        let me_o = self.ctl_();
        let Some(me) = me_o else { return false };
        if self.acting_team() < 0
            || (self.offence == self.acting_team() && !self.recv_may_())
            || self.dive_busy()
            || self.pl[me].air > 0.0
        {
            return false;
        }
        let flying = self.phase == Phase::FLIGHT && !self.is_pull && self.release.is_some();
        let mut spot = VINF;
        let mut length = DIVE_DIST;
        if flying {
            let speed = DIVE_DIST / DIVE_TIME;
            let reach = self.tune_f("def_reach");
            let mut near = VINF;
            let mut near_d = 1e9;
            for e in self.release_path().iter() {
                let t = e.0 - self.disc.time;
                let q = e.1;
                if t < 0.0 || q.y as f64 > DIVE_TOP {
                    continue;
                }
                if t > DIVE_LOOK {
                    break;
                }
                let dq = d2(q.x, q.z, self.pl[me].pos.x, self.pl[me].pos.z).length();
                let need = maxf(dq - reach, 0.0) / speed;
                if dq <= DIVE_DIST + reach && need <= minf(t, DIVE_TIME) {
                    spot = Vec3::f32(q.x, 0.0, q.z);
                    length = clampf(dq, 0.5, DIVE_DIST);
                    break;
                }
                if dq < near_d {
                    near_d = dq;
                    near = Vec3::f32(q.x, 0.0, q.z);
                }
            }
            if spot == VINF && near_d <= DIVE_DIST + reach {
                spot = near;
                length = clampf(near_d, 0.5, DIVE_DIST);
            }
            if spot == VINF && self.flat_d_(Some(me)) <= DIVE_DIST + reach {
                spot = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
            }
        }
        let mpos = Vec3::f32(self.pl[me].pos.x, 0.0, self.pl[me].pos.z);
        let mut d = Vec3::ZERO;
        if at_disc {
            if spot == VINF {
                return false;
            }
            d = spot - mpos;
        } else if toward.length() > 0.1 {
            d = Vec3::f32(toward.x, 0.0, toward.z);
        } else if spot != VINF {
            d = spot - mpos;
        } else if Vec2::f32(self.pl[me].vel.x, self.pl[me].vel.z).length() > 0.5 {
            d = Vec3::f32(self.pl[me].vel.x, 0.0, self.pl[me].vel.z);
        } else if let Some(h) = self.holder {
            d = Vec3::new(
                self.pl[h].pos.x as f64 - self.pl[me].pos.x as f64,
                0.0,
                self.pl[h].pos.z as f64 - self.pl[me].pos.z as f64,
            );
        }
        if d.length() < 0.05 {
            d = Vec3::new(self.dir[ix(self.offence, 2)] as f64, 0.0, 0.0);
        }
        self.dive_dir = d.normalized();
        self.dive_by = Some(me);
        self.dive_len = if (at_disc || toward.length() <= 0.1) && spot != VINF { length } else { DIVE_DIST };
        self.dive_left = self.dive_len / (DIVE_DIST / DIVE_TIME);
        self.reach_left = DIVE_TIME;
        self.down_left = DIVE_DOWN;
        self.layouts += 1;
        self.layout_by = Some(me);
        self.layout_aim = mpos + self.dive_dir * self.dive_len;
        self.layout_aim_n = self.layouts;
        let n = self.num(me);
        self.say(&if flying { format!("Layout D! #{}", n) } else { format!("#{} lays out", n) });
        true
    }
    pub fn human_jump(&mut self) -> bool {
        let me_o = self.ctl_();
        let Some(me) = me_o else { return false };
        if self.acting_team() < 0
            || (self.offence == self.acting_team() && !self.recv_may_())
            || self.dive_busy()
            || self.pl[me].air > 0.0
        {
            return false;
        }
        self.pl[me].air = JUMP_AIR;
        self.jumps += 1;
        self.jump_by = Some(me);
        if !Self::p_has(&self.jumped, me) {
            self.jumped.push(Var::P(me));
        }
        true
    }
    pub fn dive_move_(&mut self, p: Option<PId>, dt: f64) {
        let p = p.unwrap();
        self.pl[p].steer = Vec3::ZERO;
        self.reach_left -= dt;
        if self.dive_left > 0.0 {
            let step = minf(dt, self.dive_left);
            self.pl[p].vel = self.dive_dir * (DIVE_DIST / DIVE_TIME);
            let mv = self.pl[p].vel * step;
            self.pl[p].pos += mv;
            self.pl[p].pos.x = clampf(self.pl[p].pos.x as f64, -field::pitch_l() - 3.0, field::pitch_l() + 3.0) as f32;
            self.pl[p].pos.z = clampf(self.pl[p].pos.z as f64, -field::pitch_w() - 3.0, field::pitch_w() + 3.0) as f32;
            self.dive_left -= dt;
        } else {
            self.pl[p].vel = Vec3::ZERO;
            self.down_left -= dt;
            if self.down_left <= 0.0 {
                self.dive_end_();
            }
        }
        self.pl[p].goal = self.pl[p].pos;
    }
    pub fn dive_reaches_(&mut self) -> bool {
        let Some(d) = self.dive_by else { return false };
        self.reach_left > 0.0
            && self.pl[d].team != self.offence
            && self.disc.pos.y as f64 <= DIVE_TOP
            && self.flat_d_(Some(d)) <= self.tune_f("def_reach")
    }
    pub fn last_bid_(&mut self) -> Option<PId> {
        let p = self.receiver?;
        if self.is_pull
            || Some(p) == self.thrower
            || self.pl[p].air > 0.0
            || Some(p) == self.dive_by
            || self.disc.time < CATCH_FROM
            || Self::p_has(&self.cannot_catch, p)
            || self.disc.pos.y as f64 > CATCH_TOP - 0.3
            || (self.disc.pos.y as f64) < 0.1
            || !self.passing_(Some(p))
        {
            return None;
        }
        let d = self.flat_d_(Some(p));
        let nxt = Vec2::new(
            self.disc.pos.x as f64 + self.disc.vel.x as f64 * DT - self.pl[p].pos.x as f64,
            self.disc.pos.z as f64 + self.disc.vel.z as f64 * DT - self.pl[p].pos.z as f64,
        )
        .length();
        if d > LAYOUT_REACH || nxt <= LAYOUT_REACH || d <= REACH {
            return None;
        }
        if !self.knows_up(Some(p)) || self.glass_between_(Some(p)) || self.milking_(Some(p)) {
            return None;
        }
        self.layouts += 1;
        self.layout_by = Some(p);
        let b = self.stats.get("bids", 0);
        self.stats.set("bids", var_inc(b, 1));
        if self.rng.randf() < LAST_BID {
            let n = self.num(p);
            self.say(&format!("Layout! #{}", n));
            return Some(p);
        }
        let n = self.num(p);
        self.say(&format!("#{} lays out - just short", n));
        None
    }
    pub fn layout_(&mut self, t: i64, chance: f64) -> Option<PId> {
        let huck = !self.is_pull && self.release.is_some() && self.receiver.is_some() && self.last_band.ends_with("long");
        for p in self.tm(t) {
            if Some(p) == self.thrower && !self.is_pull {
                continue;
            }
            if huck && t == self.offence && Some(p) != self.receiver {
                continue;
            }
            if Some(p) == self.dive_by || Self::p_has(&self.cannot_catch, p) {
                continue;
            }
            if !self.knows_up(Some(p)) {
                continue;
            }
            let d = if t != self.offence { self.def_d_(Some(p)) } else { self.flat_d_(Some(p)) };
            let hb = if self.multi() { self.pl[p].hbid } else { Some(p) == self.human && self.human_bid };
            let hk = if hb && self.is_h_(Some(p)) { HUMAN_BID } else { 1.0 };
            let rk = if t != self.offence { self.round_k_(Some(p)) } else { 1.0 };
            let c = chance * hk * rk;
            if d < LAYOUT_REACH && self.rng.randf() < c {
                return Some(p);
            }
        }
        None
    }
    pub fn cup_decided_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        let Some(th) = self.thrower else { return false };
        self.defence[ix(self.pl[p].team, 2)] == "zone"
            && self.pl[p].zone_role == "cup"
            && !self.is_pull
            && d2(self.disc.pos.x, self.disc.pos.z, self.pl[th].pos.x, self.pl[th].pos.z).length() < CUP_RANGE + 1.0
    }
    pub fn catcher_(&mut self, t: i64) -> Option<PId> {
        let mut best: Option<PId> = None;
        let on_d = t != self.offence;
        let mut best_d: f64 = if on_d { self.tune_f("def_reach") } else { REACH };
        let huck = !self.is_pull && self.release.is_some() && self.receiver.is_some() && self.last_band.ends_with("long");
        for p in self.tm(t) {
            if Some(p) == self.thrower && !self.is_pull {
                continue;
            }
            if huck && !on_d && Some(p) != self.receiver {
                continue;
            }
            if Self::p_has(&self.cannot_catch, p) {
                continue;
            }
            if on_d && self.cup_decided_(Some(p)) {
                continue;
            }
            if self.glass_between_(Some(p)) || self.milking_(Some(p)) {
                continue;
            }
            let d = if on_d { self.def_rd_(Some(p), 0.0) } else { self.flat_d_(Some(p)) };
            if self.is_pull && !on_d && self.pull_wait_(Some(p)) {
                continue;
            }
            let rk = if on_d { self.round_k_(Some(p)) } else { 1.0 };
            let sure = if on_d { if rk >= 1.0 { DEF_SURE } else { 0.0 } } else { 0.6 };
            let chance: f64 = if on_d { self.tune_f("def_chance") * rk } else { 0.35 };
            let tried = if on_d && self.realism_1217 && d < best_d && d >= sure { Some(self.d_once_(p, 2)) } else { None };
            let hit = match tried {
                Some(true) => false,
                Some(false) if self.jb_going_(p) => false,
                Some(false) => self.rng.randf() < realism::D_CATCHER_ONCE * self.d_once_k() * rk * self.zb.open_k,
                None => d < best_d && (d < sure || self.rng.randf() < chance),
            };
            if d < best_d && hit {
                best_d = d;
                best = Some(p);
            }
        }
        best
    }
    pub fn pull_wait_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        let chest = self.pl[p].height * PULL_CHEST;
        if self.disc.pos.y as f64 <= chest {
            return false;
        }
        let fall = (self.disc.pos.y as f64 - chest) / maxf(-(self.disc.vel.y as f64), 0.5);
        let at = Vec2::new(
            self.disc.pos.x as f64 + self.disc.vel.x as f64 * fall - self.pl[p].pos.x as f64,
            self.disc.pos.z as f64 + self.disc.vel.z as f64 * fall - self.pl[p].pos.z as f64,
        );
        at.length() < REACH * 0.8
    }
    pub fn foot_in_(&mut self, v: Vec3, into: i64) -> Vec3 {
        let mut x = clampf(v.x as f64, -field::pitch_l() + FOOT_IN, field::pitch_l() - FOOT_IN);
        if into != 0 {
            x = maxf(x * into as f64, field::pitch_goal() + FOOT_IN) * into as f64;
        }
        Vec3::new(x, 0.0, clampf(v.z as f64, -field::pitch_w() + FOOT_IN, field::pitch_w() - FOOT_IN))
    }
    pub fn uncontested_(&mut self, p: Option<PId>, spot: Vec3, t_disc: f64) -> bool {
        let p = p.unwrap();
        for q in self.tm(1 - self.pl[p].team) {
            if self.pl[q].benched {
                continue;
            }
            let t_q = maxf(
                d2(self.pl[q].pos.x, self.pl[q].pos.z, spot.x, spot.z).length() - self.tune_f("def_reach"),
                0.0,
            ) / self.pl[q].speed
                + self.tune_f("react");
            if t_q < t_disc + READ_SAFE {
                return false;
            }
        }
        true
    }
    pub fn read_alone_(&mut self, p: Option<PId>, spot: Vec3) -> bool {
        let pp = p.unwrap();
        let t = self.catch_spare
            + maxf(d2(self.pl[pp].pos.x, self.pl[pp].pos.z, spot.x, spot.z).length() - REACH * 0.6, 0.0) / self.pl[pp].speed;
        self.uncontested_(p, spot, t)
    }
    pub fn stop_room_(&mut self, p: Option<PId>) -> f64 {
        let p = p.unwrap();
        let v = Vec3::f32(self.pl[p].vel.x, 0.0, self.pl[p].vel.z).length();
        v * v / (2.0 * self.pl[p].decel) + 0.3
    }
    pub fn foot_down_(&mut self, p: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        if self.pl[p].air <= 0.0 {
            return self.pl[p].pos;
        }
        self.pl[p].pos + Vec3::f32(self.pl[p].vel.x, 0.0, self.pl[p].vel.z) * self.pl[p].air
    }
    pub fn milking_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        if self.pl[p].role != "receive"
            || self.pl[p].line_plan != "milk"
            || field::in_attacking_endzone(self.pl[p].pos, self.dir[ix(self.offence, 2)])
        {
            return false;
        }
        if (self.disc.pos.y as f64) < MILK_LOW {
            return false;
        }
        for q in self.tm(1 - self.offence) {
            if !self.pl[q].benched && self.flat_d_(Some(q)) < MILK_NEAR {
                return false;
            }
        }
        true
    }
    pub fn line_plan_(&mut self, p: Option<PId>, r: Shared<Release>, plain: Vec3) -> Dict {
        let p = p.unwrap();
        let rpath = r.borrow().path.clone();
        if self.is_pull || self.pl[p].team != self.offence || rpath.is_empty() {
            return Dict::new();
        }
        let d = self.dir[ix(self.offence, 2)];
        let df = d as f64;
        let now = if self.phase == Phase::FLIGHT || self.phase == Phase::PULL { self.disc.time } else { 0.0 };
        let pvel = self.pl[p].vel;
        let ppos = self.pl[p].pos;
        let pspeed = self.pl[p].speed;
        let pdecel = self.pl[p].decel;
        let lag = 0.3 * (1.0 - clampf(pvel.length() / pspeed, 0.0, 1.0));
        let mut ez: Option<(Vec3, f64, Vec3, Vec3, f64)> = None;
        let mut inb: Option<(Vec3, f64, Vec3, Vec3)> = None;
        let mut close_in = false;
        let mut greatest: Option<Vec3> = None;
        let mut prev = VINF;
        let (pl_, pw_) = (field::pitch_l(), field::pitch_w());
        for e in rpath.iter() {
            let t = e.0 - now;
            let q = e.1;
            let was = prev;
            prev = q;
            if t < 0.05 || (q.y as f64) < 0.3 {
                continue;
            }
            let flat = Vec3::f32(q.x, 0.0, q.z);
            if q.y as f64 <= CATCH_TOP - 0.2 {
                let stand = self.foot_in_(flat, 0);
                let in_reach = stand.distance_to(flat) <= REACH * LINE_REACH;
                let late = (ppos.distance_to(stand) - REACH * 0.6) / pspeed + lag - t;
                if in_reach && late <= LATE_DIVE {
                    close_in = true;
                }
                if in_reach && late <= 0.0 && inb.is_none() {
                    inb = Some((stand, -late, was, q));
                }
                if ez.is_none() && q.x as f64 * df > field::pitch_goal() - REACH * LINE_REACH {
                    let inside = self.foot_in_(flat, d);
                    let to_ez = (inside - Vec3::f32(ppos.x, 0.0, ppos.z)).normalized();
                    let against = maxf(0.0, -Vec3::f32(pvel.x, 0.0, pvel.z).dot(to_ez));
                    let late_ez = (ppos.distance_to(inside) - REACH * 0.6) / pspeed + lag + against / pdecel - t;
                    if inside.distance_to(flat) <= REACH * LINE_REACH && late_ez <= 0.0 {
                        ez = Some((inside, -late_ez, was, q, t));
                    }
                }
            }
            if greatest.is_none() && !field::in_bounds(flat) && q.y as f64 >= 0.4 && q.y as f64 <= GREATEST_TOP {
                let past = maxf(absf(q.x as f64) - pl_, absf(q.z as f64) - pw_);
                let off = self.foot_in_(flat, 0);
                let take_off = Vec3::new(
                    clampf(off.x as f64, -pl_ + 0.6, pl_ - 0.6),
                    0.0,
                    clampf(off.z as f64, -pw_ + 0.6, pw_ - 0.6),
                );
                let to_off = (take_off - Vec3::f32(ppos.x, 0.0, ppos.z)).normalized();
                let turn = maxf(0.0, -Vec3::f32(pvel.x, 0.0, pvel.z).dot(to_off)) / pdecel;
                if past <= GREATEST_OUT
                    && take_off.distance_to(flat) <= GREATEST_REACH
                    && (ppos.distance_to(take_off) - REACH * 0.6) / pspeed + lag + turn - t <= 0.0
                {
                    greatest = Some(take_off);
                }
            }
        }
        let use_: (Vec3, f64, Vec3, Vec3);
        let kind: &str;
        let rkind = r.borrow().kind.clone();
        if ez.is_some()
            && !field::in_attacking_endzone(plain, d)
            && self.uncontested_(Some(p), ez.unwrap().0, ez.unwrap().4)
            && rkind != "hammer"
            && rkind != "scoober"
        {
            let z = ez.unwrap();
            use_ = (z.0, z.1, z.2, z.3);
            kind = "milk";
        } else if ez.is_some() && field::in_attacking_endzone(plain, d) {
            return Dict::new();
        } else if inb.is_some() {
            if field::in_bounds(plain) && self.foot_in_(plain, 0).distance_to(plain) < 0.01 {
                return Dict::new();
            }
            use_ = inb.unwrap();
            kind = "in";
        } else if !close_in && greatest.is_some() && self.greatest_mate_(Some(p)) {
            return dict! {"kind" => "greatest", "spot" => greatest.unwrap()};
        } else if {
            let arr = r.borrow().arrival;
            !field::in_bounds(Vec3::f32(arr.x, 0.0, arr.z))
        } && !close_in
        {
            return dict! {"kind" => "hopeless"};
        } else {
            return Dict::new();
        }
        self.catch_spare = use_.1;
        self.catch_dir = Vec3::ZERO;
        if use_.2 != VINF {
            self.catch_dir = Vec3::new(
                use_.3.x as f64 - use_.2.x as f64,
                0.0,
                use_.3.z as f64 - use_.2.z as f64,
            )
            .normalized();
        }
        dict! {"kind" => kind, "spot" => use_.0}
    }
    pub fn greatest_mate_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        for q in self.tm(self.offence) {
            if q != p
                && !self.pl[q].benched
                && field::in_bounds(self.pl[q].pos)
                && self.pl[q].pos.distance_to(self.pl[p].pos) < GREATEST_MATE
            {
                return true;
            }
        }
        false
    }
    pub fn glass_between_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        if self.walls.is_empty() {
            return false;
        }
        let hand = Vec3::f32(self.pl[p].pos.x, self.disc.pos.y, self.pl[p].pos.z);
        for wv in self.walls.items() {
            let w = wv.dict();
            let c = w.at("c").v3();
            let yaw = w.at("yaw").f();
            let a = (hand - c).rotated(Vec3::UP, -yaw);
            let b = (self.disc.pos - c).rotated(Vec3::UP, -yaw);
            if a.x as f64 * b.x as f64 >= 0.0 {
                continue;
            }
            let at = a.lerp(b, a.x as f64 / (a.x as f64 - b.x as f64));
            let hs = w.at("size").v3() * 0.5;
            if absf(at.z as f64) <= hs.z as f64 && absf(at.y as f64) <= hs.y as f64 {
                return true;
            }
        }
        false
    }
    pub fn drop_chance(&mut self, p: Option<PId>, how: &str) -> Arr {
        let p = p.unwrap();
        let mut why: Vec<(String, f64)> = Vec::new();
        let mut nd = 1e9;
        for q in self.tm(1 - self.pl[p].team) {
            let v = if Some(p) == self.receiver && self.phase == Phase::FLIGHT {
                self.def_d_(Some(q))
            } else {
                self.pl[q].pos.distance_to(self.pl[p].pos)
            };
            nd = minf(nd, v);
        }
        why.push(("with her defender on her".to_string(), DROP_CONTEST * clampf(1.0 - (nd - 0.5) / 1.0, 0.0, 1.0)));
        let rel = (self.disc.vel - Vec3::f32(self.pl[p].vel.x, 0.0, self.pl[p].vel.z)).length();
        why.push(("on a fast disc".to_string(), DROP_FAST * maxf(rel - FAST_FROM, 0.0) / 5.0));
        why.push((
            "over her head".to_string(),
            DROP_HIGH * clampf((self.disc.pos.y as f64 - CATCH_OVERHEAD) / (CATCH_TOP - CATCH_OVERHEAD), 0.0, 1.0),
        ));
        why.push(("at her knees".to_string(), if (self.disc.pos.y as f64) < CATCH_KNEES { DROP_LOW } else { 0.0 }));
        why.push(("at full stretch".to_string(), if how == "stretch" { DROP_STRETCH } else { 0.0 }));
        why.push(("laid out".to_string(), if how == "dive" { DROP_DIVE } else { 0.0 }));
        why.push(("in the wind".to_string(), DROP_WIND * self.wind.length()));
        if Some(p) == self.receiver && self.phase == Phase::FLIGHT {
            why.push(("no time to react".to_string(), self.dagger_drop_()));
        }
        if !self.is_pull {
            if let Some(r) = &self.release {
                let k = r.borrow().kind.clone();
                if k == "hammer" || k == "scoober" {
                    let run = clampf(
                        Vec2::f32(self.pl[p].vel.x, self.pl[p].vel.z).length() / DROP_STRIDE_V,
                        0.0,
                        1.0,
                    );
                    let name = if k == "hammer" { "a hammer on the run" } else { "a scoober on the run" };
                    why.push((name.to_string(), (if k == "hammer" { DROP_HAMMER } else { DROP_SCOOBER }) * run));
                }
            }
        }
        let mut c = DROP;
        let mut top = String::new();
        let mut top_v = 0.0;
        for (k, v) in why.iter() {
            c += *v;
            if *v > top_v {
                top_v = *v;
                top = k.clone();
            }
        }
        let nerves = DROP_NERVES * self.inner_of(p).borrow().nerves;
        if nerves * c > top_v && nerves > 0.5 {
            top = "nerves".to_string();
        }
        let sk = self.skill_k[ix(self.pl[p].team, 2)];
        arr![c * (1.0 + nerves) * self.pl[p].drop_k / (sk * sk), top]
    }
    pub fn tip_away_(&mut self) -> bool {
        let Some(rc) = self.receiver else { return false };
        if self.tip_judged
            || self.is_pull
            || self.scripted
            || self.pl[rc].team != self.offence
            || self.practice == "throw"
            || Self::p_has(&self.cannot_catch, rc)
            || self.disc.time <= CATCH_FROM
            || self.disc.pos.y as f64 > CATCH_TOP - 0.3
            || (self.disc.pos.y as f64) < 0.3
        {
            return false;
        }
        let rd = self.flat_d_(Some(rc));
        if self.recv_closest >= BID_REACH || self.recv_closest <= REACH || rd <= self.recv_closest + 0.05 || rd > BID_REACH + 0.5 {
            return false;
        }
        self.tip_judged = true;
        if self.deflect_rng.randf() >= TIP_CHANCE {
            return false;
        }
        self.deflect_(Some(rc), true);
        self.deflect = dict! {"by" => Var::P(rc), "why" => "off her fingertips", "until" => self.disc.time + DEFLECT_LOCK, "n" => 1};
        self.cannot_catch.push(Var::P(rc));
        let n = self.num(rc);
        self.say(&format!("#{} gets a hand to it: knocked away", n));
        true
    }
    pub fn deflect_clear_(&mut self) {
        if !self.deflect.is_empty() && self.cannot_catch.has(&self.deflect.at("by")) {
            let by = self.deflect.at("by");
            self.cannot_catch.erase(&by);
        }
        self.deflect = Dict::new();
        self.tip_judged = false;
    }
    pub fn deflect_(&mut self, p: Option<PId>, knock: bool) {
        let p = p.unwrap();
        self.deflects += 1;
        let mut n = Vec3::new(
            self.disc.pos.x as f64 - self.pl[p].pos.x as f64,
            0.0,
            self.disc.pos.z as f64 - self.pl[p].pos.z as f64,
        );
        if n.length() < 0.01 {
            n = -Vec3::f32(self.disc.vel.x, 0.0, self.disc.vel.z);
        }
        n = if n.length() > 0.01 { n.normalized() } else { self.out_way_(Some(p)) };
        let mut v = self.disc.vel;
        let vn = v.dot(n);
        if vn < 0.0 {
            v -= n * vn * (1.0 + DEFLECT_E);
        }
        let keep = if knock { KNOCK_KEEP } else { DEFLECT_KEEP };
        v = Vec3::new(v.x as f64 * keep, v.y as f64 * 0.3, v.z as f64 * keep);
        let up: [f64; 2] = if knock { KNOCK_UP } else { DEFLECT_UP };
        let side = if knock { KNOCK_SIDE } else { DEFLECT_SIDE };
        let r1 = self.deflect_rng.randf_range(-side, side);
        let r2 = self.deflect_rng.randf_range(up[0], up[1]);
        v += n.cross(Vec3::UP) * r1 + Vec3::new(0.0, r2, 0.0) + n * DEFLECT_OFF;
        self.disc.vel = v;
        let ax = self.deflect_rng.randf_range(-1.0, 1.0);
        let az = self.deflect_rng.randf_range(-1.0, 1.0);
        let axis = Vec3::new(ax, 0.0, az);
        if axis.length() > 0.01 && self.disc.normal.length() > 0.01 {
            let tilt: [f64; 2] = if knock { KNOCK_TILT } else { DEFLECT_TILT };
            let ang = self.deflect_rng.randf_range(tilt[0], tilt[1]);
            self.disc.normal = self.disc.normal.rotated(axis.normalized(), ang).normalized();
        }
        self.disc.power = false;
        if (self.phase == Phase::FLIGHT || self.phase == Phase::PULL) && self.release.is_some() {
            let t0 = self.disc.time;
            let mut path = crate::disc_flight::simulate(&self.disc, crate::throw_solver::SOLVE_DT, 0.0, 6.0, self.wind);
            for e in path.iter_mut() {
                e.0 = e.0 + t0;
            }
            let rel = self.release.as_ref().unwrap();
            let mut rb = rel.borrow_mut();
            rb.arrival = path[path.len() - 1].1;
            rb.flight_time = path[path.len() - 1].0;
            rb.path = path;
        }
    }
    pub fn caught_(&mut self, p: Option<PId>, how: &str) {
        let p = p.unwrap();
        if self.adapt_d && self.pl[p].team == self.offence {
            self.scout_catch_(p);
        }
        self.three_cut.erase(Key::P(p));
        if self.stack_dbg_on && !self.is_pull && self.pl[p].team == self.offence && self.thrower.is_some() {
            let th = self.thrower.unwrap();
            let cf = self.cut_from_get(p);
            let o = ix(self.offence, 2);
            let d = dict! {
                "at" => "catch",
                "play" => self.play[o].clone(),
                "defence" => self.defence[ix(1 - self.offence, 2)].clone(),
                "k" => cf.at(0),
                "deep" => cf.at(1),
                "since" => self.clock - cf.at(2).f(),
                "gain" => (self.pl[p].pos.x as f64 - self.pl[th].pos.x as f64) * self.dir[o] as f64,
                "role" => self.pl[p].role.clone(),
                "kind" => self.pl[p].kind.clone(),
                "t" => self.clock
            };
            self.stack_dbg.push(d);
        }
        if !self.is_pull && !self.scripted {
            let mut dc = self.drop_chance(Some(p), how);
            if !self.deflect.is_empty() && how != "dive" {
                dc = arr![maxf(dc.at(0).f(), DROP_JUGGLE), "it was spinning away"];
            }
            if self.rng.randf() < dc.at(0).f() {
                let why: String = dc.at(1).s().to_string();
                let near_d = self.nearest_(1 - self.pl[p].team, self.pl[p].pos, None);
                self.contact_(Some(p), near_d);
                let dw = self.drop_why.get(why.as_str(), 0);
                self.drop_why.set(why.as_str(), var_inc(dw, 1));
                if self.practice == "" || self.practice == "offence" || self.practice == "defence" {
                    let again = !self.deflect.is_empty();
                    let knock = how == "stretch"
                        || how == "dive"
                        || why == "on a fast disc"
                        || why == "over her head"
                        || why == "with her defender on her";
                    self.deflect_(Some(p), knock);
                    let n = self.deflect.get("n", 0).i() + 1;
                    self.deflect = dict! {"by" => Var::P(p), "why" => why.clone(), "until" => self.disc.time + DEFLECT_LOCK, "n" => n};
                    if !Self::p_has(&self.cannot_catch, p) {
                        self.cannot_catch.push(Var::P(p));
                    }
                    let num = self.num(p);
                    let what = if !again {
                        if knock { "knocks it away" } else { "can't hold it: it spins away" }
                    } else {
                        "can't hold it again"
                    };
                    self.say(&format!("#{} {}", num, what));
                    return;
                }
                self.disc.vel = Vec3::f32(self.pl[p].vel.x, 0.0, self.pl[p].vel.z) * 0.3 + Vec3::new(0.0, 1.5, 0.0);
                let off = Vec3::new(
                    self.disc.pos.x as f64 - self.pl[p].pos.x as f64,
                    0.0,
                    self.disc.pos.z as f64 - self.pl[p].pos.z as f64,
                );
                let out = if off.length() > 0.01 { off.normalized() } else { self.out_way_(Some(p)) };
                self.disc.vel += out * DROP_OFF;
                self.disc.power = false;
                self.sk_resolve_(true);
                if self.human_body_(Some(p)) {
                    let tm = self.pl[p].team;
                    self.skill_("catching", false, false, tm);
                }
                let num = self.num(p);
                let spot = field::restart_point(Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z));
                let msg = format!("#{} drops it{}", num, if why != "" { format!(" ({})", why) } else { String::new() });
                self.turnover_(spot, &msg, Some(p));
                return;
            }
        }
        if self.practice == "throw" {
            let num = self.num(p);
            if self.wall_hit {
                self.tp_result_(false, &format!("off the glass, but #{} catches it", num));
            } else {
                self.tp_result_(true, &format!("#{} catches it", num));
            }
            self.holder = Some(p);
            self.disc.vel = Vec3::ZERO;
            self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
            return;
        }
        self.stats.set("catches", self.stats.at("catches").i() + 1);
        self.catch_vel = Vec3::f32(self.pl[p].vel.x, 0.0, self.pl[p].vel.z);
        if !self.is_pull {
            self.catch_highlight_(Some(p), how);
            self.pstat_(Some(p), "catches");
            let th = self.thrower;
            self.pstat_(th, "completions");
        }
        if !self.is_pull {
            self.inner_of(p).borrow_mut().touch();
            if let Some(th) = self.thrower {
                self.inner_of(th).borrow_mut().touch();
            }
        }
        if !self.is_pull {
            let k = format!("air{}", self.offence);
            let v = self.stats.get(k.as_str(), 0.0).f() + self.disc.time;
            self.stats.set(k.as_str(), v);
            let k = format!("airn{}", self.offence);
            let v = self.stats.get(k.as_str(), 0);
            self.stats.set(k.as_str(), var_inc(v, 1));
        }
        let foot = self.foot_down_(Some(p));
        if !field::in_bounds(foot) {
            self.turnover_(field::restart_point(foot), "caught out of bounds", None);
            return;
        }
        if !self.is_pull {
            self.sk_resolve_(true);
            if self.human_body_(Some(p)) {
                let tm = self.pl[p].team;
                self.skill_("catching", true, false, tm);
            }
        }
        if !self.is_pull {
            let k = format!("caught_{}", self.last_band);
            let v = self.stats.get(k.as_str(), 0);
            self.stats.set(k.as_str(), var_inc(v, 1));
        }
        if self.is_pull {
            self.is_pull = false;
            let msg = format!("{} #{} catches the pull", self.names[ix(self.offence, 2)], self.num(p));
            self.say(&msg);
            self.take_(Some(p));
            return;
        }
        if SMALL_DRILLS.contains(&self.practice.as_str()) && self.sd_caught_(Some(p)) {
            return;
        }
        let o = ix(self.offence, 2);
        if field::in_attacking_endzone(foot, self.dir[o]) {
            if self.practice == "" && self.is_human(1 - self.offence) {
                self.skill_("defence", false, false, 1 - self.offence);
            }
            self.score[o] += 1;
            self.stats.set("goals", self.stats.at("goals").i() + 1);
            self.pstat_(Some(p), "goals");
            let th = self.thrower;
            self.pstat_(th, "assists");
            if self.practice == "" {
                let hb = self.best_highlight();
                let sc = Arr::from_vec(self.score.iter().map(|x| Var::Int(*x)).collect());
                let thn = match self.thrower {
                    Some(t) => self.num(t),
                    None => 0,
                };
                let play = if !hb.is_empty() {
                    let by = hb.at("by").p().unwrap();
                    format!("{} #{}", hb.at("kind").s(), self.num(by))
                } else {
                    String::new()
                };
                let d = dict! {
                    "team" => self.offence, "by" => self.num(p), "from" => thn,
                    "start" => self.point_start, "end" => self.clock, "score" => sc,
                    "throws" => self.stats.at("throws").i() - self.point_throws,
                    "turnovers" => self.stats.at("turnovers").i() - self.point_turnovers,
                    "play" => play
                };
                self.point_log.push(d);
            }
            for q in self.tm(self.offence) {
                self.inner_of(q).borrow_mut().touch();
                self.inner_of(q).borrow_mut().touch();
            }
            let k = format!("goals{}", self.offence);
            let v = self.stats.get(k.as_str(), 0);
            self.stats.set(k.as_str(), var_inc(v, 1));
            if self.practice != "" {
                self.practice_stats.set("goals", self.practice_stats.at("goals").i() + 1);
                self.score[o] -= 1;
                let hit = if self.practice != "mark_drill" {
                    self.practice == "offence" || self.practice == "breakaway"
                } else {
                    !self.last_break
                };
                self.pr_count_(hit);
                let thn = match self.thrower {
                    Some(t) => self.num(t),
                    None => 0,
                };
                self.pr_result = format!("GOAL: {} #{}, from #{}", self.names[o], self.num(p), thn);
                if self.practice == "breakaway" {
                    self.bk_chain += BK_GOAL;
                    self.bk_best = maxi(self.bk_best, self.bk_chain);
                    self.pr_result = format!(
                        "GOAL: a chain of {} with the goal's {} (best {})",
                        self.bk_chain, BK_GOAL, self.bk_best
                    );
                }
            }
            self.end_possession_();
            let thn = self.num(self.thrower.unwrap());
            let msg = format!(
                "GOAL {} #{} (from #{}).  {} {}, {} {}",
                self.names[o],
                self.num(p),
                thn,
                self.names[0],
                self.score[0],
                self.names[1],
                self.score[1]
            );
            self.say(&msg);
            if self.practice.is_empty() {
                self.goal_stop_(p, self.thrower, false);
            }
            self.holder = Some(p);
            self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
            self.set_phase(Phase::GOAL);
            return;
        }
        let msg = format!("#{} catches", self.num(p));
        self.say(&msg);
        if self.practice != "" {
            self.practice_stats.set("completions", self.practice_stats.at("completions").i() + 1);
        }
        if self.practice == "mark_drill" {
            let hit = !self.last_break;
            self.pr_count_(hit);
            let n = self.num(p);
            self.pr_result = if self.last_break {
                format!("BROKEN: #{} catches the break", n)
            } else {
                format!("HELD: #{} catches on the open side", n)
            };
            self.holder = Some(p);
            self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return;
        }
        if self.practice == "breakaway" {
            let mut near = 1e9;
            for q in self.tm(1 - self.offence) {
                if !self.pl[q].benched {
                    near = minf(near, self.pl[q].pos.distance_to(self.pl[p].pos));
                }
            }
            self.bk_ring = dict! {"by" => Var::P(p), "clear" => near >= BK_CLEAR, "t" => self.clock};
            if near < BK_CLEAR {
                let hit = self.bk_chain > 0;
                self.pr_count_(hit);
                self.bk_best = maxi(self.bk_best, self.bk_chain);
                self.pr_result = format!(
                    "CAUGHT UP WITH: a chaser within {:.0} m at the catch. A chain of {} (best {})",
                    BK_CLEAR, self.bk_chain, self.bk_best
                );
                self.holder = Some(p);
                self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
                self.disc.vel = Vec3::ZERO;
                self.end_possession_();
                self.set_phase(Phase::GOAL);
                return;
            }
            self.bk_chain += 1;
            let msg = format!("{} clear (no chaser within {:.0} m as she caught it): throw on!", self.bk_chain, BK_CLEAR);
            self.say(&msg);
            self.take_(Some(p));
            self.bk_lanes();
            return;
        }
        if CUT_DRILLS.contains(&self.practice.as_str()) && self.cs_caught_(Some(p)) {
            return;
        }
        if self.practice == "leg_cut" {
            let leg = self.lc_now;
            self.pr_count_(true);
            self.lc_points += LC_POINTS[ix(leg, 3)];
            self.pr_result = format!(
                "CAUGHT on the {} leg: {} ({} in all)",
                LC_NAMES[ix(leg, 3)],
                LC_POINTS[ix(leg, 3)],
                self.lc_points
            );
            self.holder = Some(p);
            self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return;
        }
        if self.practice == "defence_drill" {
            self.pr_result = format!("CAUGHT: #{} catches it", self.num(p));
            self.holder = Some(p);
            self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return;
        }
        self.take_(Some(p));
    }
    fn cut_from_get(&self, p: PId) -> Arr {
        match self._cut_from.get(Key::P(p), Var::Nil) {
            Var::Arr(a) => a,
            _ => arr![-1, false, -99.0, ""],
        }
    }
    pub fn pstat_(&mut self, p: Option<PId>, key: &str) {
        let Some(p) = p else { return };
        if self.practice != "" {
            return;
        }
        let k = format!("{}#{}", self.pl[p].team, self.pl[p].number);
        if !self.pstats.has(k.as_str()) {
            self.pstats.set(k.as_str(), Dict::new());
        }
        let d = self.pstats.at(k.as_str()).dict();
        d.set(key, d.get(key, 0).i() + 1);
    }
    pub fn highlight_(&mut self, kind: &str, by: Option<PId>, sc: f64) {
        let Some(by) = by else { return };
        if self.practice != "" {
            return;
        }
        if sc >= OUTSTANDING {
            self.pstat_(Some(by), "big plays");
        }
        self.highlight_n += 1;
        let d = dict! {
            "kind" => kind, "by" => Var::P(by), "score" => sc, "t" => self.clock,
            "spot" => Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z),
            "team" => self.pl[by].team, "dir" => self.dir[ix(self.offence, 2)], "n" => self.highlight_n
        };
        self.highlights.push(d);
    }
    pub fn catch_highlight_(&mut self, p: Option<PId>, how: &str) {
        let p = p.unwrap();
        let fd = self.foot_down_(Some(p));
        let goal = field::in_attacking_endzone(fd, self.dir[ix(self.offence, 2)]);
        let mut kind = String::new();
        let mut sc = 0.0;
        if how == "dive" || (Some(p) == self.layout_by && self.layouts > self._layouts_at_release) {
            kind = "Layout catch".to_string();
            sc = HL_LAYOUT;
        } else if self.pl[p].air > 0.0 {
            let mut over = false;
            for q in self.tm(1 - self.offence) {
                if !self.pl[q].benched
                    && d2(self.pl[q].pos.x, self.pl[q].pos.z, self.pl[p].pos.x, self.pl[p].pos.z).length() < HL_OVER
                {
                    over = true;
                }
            }
            kind = (if over { "Skied over her defender" } else { "Up for it" }).to_string();
            sc = if over { HL_SKY } else { HL_SKY_ALONE };
        } else if let Some(th) = self.thrower {
            if d2(self.pl[p].pos.x, self.pl[p].pos.z, self.pl[th].pos.x, self.pl[th].pos.z).length() >= HL_HUCK_LEN {
                kind = "The huck".to_string();
                sc = HL_HUCK;
            }
        }
        if kind == "" {
            return;
        }
        if goal {
            kind += " for the goal";
            sc += HL_GOAL_MORE;
        }
        self.highlight_(&kind, Some(p), sc);
    }
    pub fn best_highlight(&mut self) -> Dict {
        let mut best = Dict::new();
        for hv in self.highlights.items() {
            let h = hv.dict();
            if h.at("score").f() >= OUTSTANDING && (best.is_empty() || h.at("score").f() >= best.at("score").f()) {
                best = h;
            }
        }
        best
    }
    pub fn defended_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        self.last_def_how = self.def_how.clone();
        if let Some(rc) = self.receiver {
            let rd = d2(self.disc.pos.x, self.disc.pos.z, self.pl[rc].pos.x, self.pl[rc].pos.z);
            let qd = d2(self.pl[p].pos.x, self.pl[p].pos.z, self.pl[rc].pos.x, self.pl[rc].pos.z);
            let a = self.flat_d_(Some(p));
            let b = self.def_d_(Some(p));
            let c = self.def_rd_(Some(p), 0.0);
            let ang = if rd.length() > 0.01 && qd.length() > 0.01 { rad_to_deg(rd.angle_to(qd)) } else { 0.0 };
            self.last_geo = format!(
                "flat {:.2} round {:.2} rd {:.2} y {:.2} recv-disc {:.2} def-recv {:.2} angle {:.0}",
                a,
                b,
                c,
                self.disc.pos.y as f64,
                rd.length(),
                qd.length(),
                ang
            );
        }
        if self.practice == "throw" {
            self.disc.vel = Vec3::f32(self.disc.vel.x, 0.0, self.disc.vel.z) * 0.15 + Vec3::new(0.0, -1.0, 0.0);
            self.disc.power = false;
            let n = self.num(p);
            self.tp_result_(false, &format!("#{} blocks it", n));
            return;
        }
        self.stats.set("blocks", self.stats.at("blocks").i() + 1);
        let dv = Vec3::f32(self.disc.vel.x, 0.0, self.disc.vel.z).normalized();
        let rpath = self.release_path();
        let has_path = self.release.is_some() && !rpath.is_empty();
        let last_t = if has_path { rpath[rpath.len() - 1].0 } else { 0.0 };
        let rkind = match &self.release {
            Some(r) => r.borrow().kind.clone(),
            None => String::new(),
        };
        let length = match (self.thrower, &self.release) {
            (Some(th), Some(r)) => self.pl[th].pos.distance_to(r.borrow().arrival),
            _ => 0.0,
        };
        let recv_d = match self.receiver {
            Some(rc) => d2(self.pl[rc].pos.x, self.pl[rc].pos.z, self.disc.pos.x, self.disc.pos.z).length(),
            None => -1.0,
        };
        self.last_block = dict! {
            "marks_receiver" => (self.receiver.is_some() && self.pl[p].mark == self.receiver),
            "role" => self.pl[p].role.clone(),
            "zone_role" => self.pl[p].zone_role.clone(),
            "frac" => if has_path { self.disc.time / maxf(last_t, 0.01) } else { 0.0 },
            "flight" => if has_path { last_t } else { 0.0 },
            "recv_d" => recv_d,
            "def_d" => d2(self.pl[p].pos.x, self.pl[p].pos.z, self.disc.pos.x, self.disc.pos.z).length(),
            "from_behind" => Vec3::new(
                    self.pl[p].pos.x as f64 - self.disc.pos.x as f64,
                    0.0,
                    self.pl[p].pos.z as f64 - self.disc.pos.z as f64,
                ).dot(dv) < 0.0,
            "height" => self.disc.pos.y as f64,
            "length" => length,
            "kind" => rkind,
            "hold" => self.hold_time,
            "stall" => self.stall
        };
        let spot = field::clamp_restart(
            Vec3::f32(self.pl[p].pos.x, 0.0, self.pl[p].pos.z),
            self.dir[ix(1 - self.offence, 2)],
        );
        self.pstat_(Some(p), "blocks");
        if Some(p) == self.layout_by && self.layouts > self._layouts_at_release {
            self.highlight_("Layout D", Some(p), HL_LAYOUT_D);
        } else if self.pl[p].air > 0.0 {
            self.highlight_("Skied for the block", Some(p), HL_SKY_D);
        }
        if let Some(rc) = self.receiver {
            if self.pl[rc].team == self.offence {
                self.contact_(Some(rc), Some(p));
            }
        }
        let at_her = self.flat_d_(Some(p)) < INTERCEPT_NEAR
            && self.disc.pos.y as f64 > self.pl[p].height * 0.45
            && (self.disc.pos.y as f64) < self.pl[p].height * 1.1
            && self.disc.vel.length() < INTERCEPT_FAST
            && (self.def_how == "catcher" || self.def_how == "contest");
        let pick = if self.force_int.is_some() { 1.0 } else if self.practice == "" { self.rng.randf() } else { 1.0 };
        let int_ok = match self.force_int {
            Some(f) => f && self.practice == "",
            None if self.realism_1217 => self.practice == "" && (pick < realism::INT_SHARE || (at_her && pick < realism::INT_AT_HER)),
            None => self.practice == "" && (pick < INTERCEPT_SHARE || (at_her && pick < INTERCEPT_AT_HER)),
        };
        {
            let k = format!("{}{}", self.def_how, if int_ok && field::in_bounds(self.pl[p].pos) { " int" } else { "" });
            *self.rs.d_how.entry(k).or_default() += 1;
        }
        if int_ok
            && field::in_bounds(self.pl[p].pos)
        {
            let msg = format!("{} #{} intercepts", self.names[ix(1 - self.offence, 2)], self.num(p));
            self.say(&msg);
            self.count_turnover_("interception");
            self.intercept_stop_(p);
            let at = self.pl[p].pos;
            if (at.x as f64) * (self.dir[ix(1 - self.offence, 2)] as f64) < 0.0 {
                self.ez_stop_next_(at, 1 - self.offence);
            }
            self.interceptions += 1;
            if let Some(th) = self.thrower {
                self.inner_of(th).borrow_mut().own_error();
            }
            self.dead_start_(dict! {"take" => Var::P(p)});
        } else {
            let msg = format!("{} #{} blocks it", self.names[ix(1 - self.offence, 2)], self.num(p));
            self.say(&msg);
            self.deflect_(Some(p), false);
            self.turnover_(spot, "block", None);
        }
    }
    pub fn grounded_(&mut self, prev: Vec3) {
        let mut spot = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
        if self.is_pull && self.pull_opts.get("roll", false).truthy() && !self.rolling && field::in_bounds(spot) {
            self.roll_start_();
            return;
        }
        if self.is_pull {
            self.is_pull = false;
            if !field::in_bounds(spot) {
                spot = field::brick(self.dir[ix(self.offence, 2)]);
                self.say("Pull out of bounds: brick");
                self.brick_stop_();
            }
            self.disc.pos = spot;
            self.disc.vel = Vec3::ZERO;
            self.pickup_by_(self.offence, spot);
            return;
        }
        let rkind = match &self.release {
            Some(r) => r.borrow().kind.clone(),
            None => String::new(),
        };
        let aim_len = match self.thrower {
            Some(th) => self.pl[th].pos.distance_to(self.aim_spot),
            None => 0.0,
        };
        self.last_miss = dict! {
            "out" => !field::in_bounds(spot),
            "recv_closest" => self.recv_closest,
            "kind" => rkind,
            "aim_len" => aim_len,
            "aim_in" => field::in_bounds(self.aim_spot),
            "aim_edge" => field::pitch_w() - absf(self.aim_spot.z as f64),
            "past" => (spot - self.aim_spot).length(),
            "time" => self.disc.time,
            "wind" => self.wind.length(),
            "at" => self.recv_closest_at.clone(),
            "aim" => self.last_aim.duplicate(false)
        };
        let dropper: Option<PId> = self.deflect.get("by", Var::Nil).p();
        if let Some(dr) = dropper {
            if self.pl[dr].team == self.offence {
                self.sk_resolve_(true);
                if self.human_body_(Some(dr)) {
                    let tm = self.pl[dr].team;
                    self.skill_("catching", false, false, tm);
                }
                let why = self.deflect.at("why").s().to_string();
                let at = if !field::in_bounds(spot) { self.last_in } else { spot };
                let msg = format!("#{} drops it{}", self.num(dr), if why != "" { format!(" ({})", why) } else { String::new() });
                self.turnover_(field::restart_point(at), &msg, Some(dr));
                return;
            }
        }
        if !field::in_bounds(spot) {
            self.turnover_(field::restart_point(self.last_in), "out of bounds", None);
        } else {
            let near = self.near_any_(self.offence, spot, 2.0);
            self.turnover_(spot, if near { "dropped" } else { "on the ground" }, None);
        }
    }
    pub fn roll_start_(&mut self) {
        self.rolling = true;
        let mut g = Vec3::f32(self.disc.vel.x, 0.0, self.disc.vel.z);
        if g.length() < 0.5 {
            g = Vec3::new(self.dir[ix(self.pulling_team(), 2)] as f64, 0.0, 0.0) * 0.5;
        }
        let mut v = g.length() * ROLL_KEEP;
        let right = g.normalized().cross(Vec3::UP);
        self.roll_side = if absf(self.disc.normal.dot(right)) > 0.01 { signf(self.disc.normal.dot(right)) } else { 1.0 };
        let d = self.dir[ix(self.pulling_team(), 2)];
        g = self.roll_way_(g, d);
        let room = maxf(0.5, (field::pitch_goal() - ROLL_SHORT) - self.disc.pos.x as f64 * d as f64)
            / maxf(absf(g.normalized().x as f64), 0.3);
        v = minf(v, (2.0 * ROLL_DECEL * room).sqrt());
        self.roll_vel = g.normalized() * v;
        self.disc.pos.y = (crate::disc_flight::H_D * 0.5) as f32;
        self.roll_end = self.roll_predict_();
        if let Some(rc) = self.receiver {
            self.pl[rc].goal = field::restart_point(self.roll_end);
        }
        self.say("It rolls");
    }
    pub fn roll_way_(&mut self, g: Vec3, d: i64) -> Vec3 {
        let df = d as f64;
        let mut gn = if Vec2::f32(g.x, g.z).length() > 0.01 { Vec3::f32(g.x, 0.0, g.z).normalized() } else { Vec3::new(df, 0.0, 0.0) };
        if gn.x as f64 * df < 0.1 {
            gn = Vec3::new(df, 0.0, gn.z as f64).normalized();
        }
        Vec3::new(gn.x as f64, 0.0, gn.z as f64 * ROLL_STRAIGHT).normalized() * g.length()
    }
    pub fn roll_meet_(&mut self, p: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        let mut at = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
        let mut v = self.roll_vel;
        let mut t = 0.0;
        let top = maxf(self.pl[p].top_speed(), 4.0);
        while v.length() > 0.05 && t < 20.0 {
            let sp = maxf(0.0, v.length() - ROLL_DECEL * DT);
            v = v.normalized() * sp;
            at += v * DT;
            t += DT;
            if !field::in_bounds(at) {
                break;
            }
            let run = d2(at.x, at.z, self.pl[p].pos.x, self.pl[p].pos.z).length() / top + 0.15;
            if run <= t {
                return at;
            }
        }
        at
    }
    pub fn roll_predict_(&mut self) -> Vec3 {
        let mut p = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
        let mut v = self.roll_vel;
        let mut t = 0.0;
        while v.length() > 0.05 && t < 20.0 {
            let sp = maxf(0.0, v.length() - ROLL_DECEL * DT);
            v = v.normalized().rotated(Vec3::UP, -ROLL_TURN * self.roll_side * DT) * sp;
            p += v * DT;
            t += DT;
            if !field::in_bounds(p) {
                break;
            }
        }
        p
    }
    pub fn roll_step_(&mut self, dt: f64) {
        let sp = maxf(0.0, self.roll_vel.length() - ROLL_DECEL * dt);
        self.roll_vel = self.roll_vel.normalized().rotated(Vec3::UP, -ROLL_TURN * self.roll_side * dt) * sp;
        self.disc.pos += self.roll_vel * dt;
        self.disc.pos.y = (crate::disc_flight::H_D * 0.5) as f32;
        self.disc.vel = self.roll_vel;
        self.disc.time += dt;
        if sp > 0.05 {
            let right = self.roll_vel.normalized().cross(Vec3::UP);
            self.disc.normal = (right * self.roll_side * deg_to_rad(ROLL_LEAN).cos()
                - Vec3::UP * deg_to_rad(ROLL_LEAN).sin())
            .normalized();
        }
        let mut spot = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
        let mut stopper: Option<PId> = None;
        if sp <= ROLL_GRAB {
            for q in self.tm(self.offence) {
                if !self.pl[q].benched && d2(self.pl[q].pos.x, self.pl[q].pos.z, spot.x, spot.z).length() <= ROLL_STOP {
                    stopper = Some(q);
                    break;
                }
            }
        }
        if !field::in_bounds(spot) || sp <= 0.05 || stopper.is_some() {
            self.rolling = false;
            self.is_pull = false;
            if !field::in_bounds(spot) {
                spot = field::restart_point(spot);
                if self.ez_on() && spot.x as f64 * (self.dir[ix(self.offence, 2)] as f64) < -field::pitch_goal() {
                    spot = Match::ez_central(spot);
                }
                self.say("The pull rolls out of bounds");
            } else if let Some(s) = stopper {
                let msg = format!("#{} stops the rolling pull", self.num(s));
                self.say(&msg);
            }
            self.disc.pos = spot;
            self.disc.vel = Vec3::ZERO;
            self.disc.normal = Vec3::UP;
            self.pickup_by_(self.offence, spot);
        }
    }
    pub fn count_turnover_(&mut self, cause: &str) {
        self.stats.set("turnovers", self.stats.at("turnovers").i() + 1);
        let bump = |m: &Match, k: String| {
            let v = m.stats.get(k.as_str(), 0);
            m.stats.set(k.as_str(), var_inc(v, 1));
        };
        bump(self, format!("t_team{}", self.offence));
        bump(self, format!("t_{}", cause));
        bump(self, format!("t{}_{}", self.offence, cause));
        if self.release.is_some() && (self.phase == Phase::FLIGHT || self.phase == Phase::HOLD) && cause != "stall" {
            let kind = self.release.as_ref().unwrap().borrow().kind.clone();
            bump(self, format!("after_{}_{}", kind, cause));
        }
        self.end_possession_();
    }
    pub fn end_possession_(&mut self) {
        let k = format!("poss{}", self.offence);
        let v = self.stats.get(k.as_str(), 0);
        self.stats.set(k.as_str(), var_inc(v, 1));
    }
    pub fn turnover_(&mut self, spot: Vec3, why: &str, culprit: Option<PId>) {
        self.zc_turned_();
        self.turn_at = self.clock;
        if !self.hlog_open.is_empty() {
            let team = self.hlog_open.at("team").i();
            let near_d = self.nearest_(1 - team, spot, None);
            let def = match near_d {
                Some(n) => format!(
                    "{} {:.1} m",
                    self.pl[n].role,
                    self.pl[n].pos.distance_to(Vec3::f32(spot.x, 0.0, spot.z))
                ),
                None => String::new(),
            };
            self.hlog_open.set("defender", def);
            self.hlog_close_(why);
        }
        let cause = if !why.starts_with('#') { why.split(' ').next().unwrap_or("") } else { "drop" };
        self.count_turnover_(cause);
        self.sk_resolve_(false);
        if self.practice == "" && self.is_human(1 - self.offence) {
            self.skill_("defence", true, false, 1 - self.offence);
        }
        let c = if culprit.is_some() { culprit } else { self.thrower };
        if self.practice == "" {
            if let Some(cc) = c {
                let key = if why.starts_with('#') {
                    "drops"
                } else if why == "stall" {
                    "stalled"
                } else {
                    "turnovers"
                };
                self.pstat_(Some(cc), key);
            }
        }
        if let Some(cc) = c {
            if self.pl[cc].team == self.offence {
                self.inner_of(cc).borrow_mut().own_error();
            }
        }
        if self.practice == "throw" {
            self.tp_result_(false, why);
            return;
        }
        if self.practice == "wzone" {
            self.practice_stats.set("turnovers", self.practice_stats.at("turnovers").i() + 1);
            self.wz_wait = true;
            self.wz_t = self.clock + DEAD_TIME;
        } else if self.practice != "" {
            self.practice_stats.set("turnovers", self.practice_stats.at("turnovers").i() + 1);
            let mut what = why.to_string();
            let n = self.events.len() as i64;
            if n > 0 {
                let last = self.events.at(n - 1).dict();
                if last.at("t").f() >= self.clock - 0.05 && !last.at("text").s().starts_with("Turnover") {
                    what = last.at("text").s().to_string();
                }
            }
            self.say(&format!("Turnover ({})", why));
            let ha = self.human_attacks_();
            self.pr_count_(!ha);
            if SMALL_DRILLS.contains(&self.practice.as_str()) {
                what += &self.sd_turnover_();
            }
            let pre = if self.practice == "offence" { "TURNOVER: " } else { "STOPPED: " };
            self.practice_result_(&format!("{}{}", pre, what));
            return;
        }
        let msg = format!("Turnover ({}): {}'s disc", why, self.names[ix(1 - self.offence, 2)]);
        let mut what = why.to_string();
        let n = self.events.len() as i64;
        if n > 0 {
            let last = self.events.at(n - 1).dict();
            if last.at("t").f() >= self.clock - 0.05 && !last.at("text").s().starts_with("Turnover") {
                what = last.at("text").s().to_string();
            }
        }
        self.turnover_stop_(why, &what);
        {
            let down = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
            let at = if why.ends_with("out of bounds") || !field::in_bounds(down) { spot } else { down };
            self.ez_stop_next_(at, 1 - self.offence);
        }
        self.say(&msg);
        if self.adapt_d {
            let t = self.offence;
            self.adapt_matchups_(t);
        }
        self.dead_start_(dict! {"spot" => spot, "why" => why});
    }
    pub fn turn_shown(&self) -> bool {
        self.clock - self.turn_at < TURN_SHOW
    }
    pub fn callahan_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        let o = ix(self.offence, 2);
        self.score[o] += 1;
        self.stats.set("goals", self.stats.at("goals").i() + 1);
        let c = self.stats.get("callahans", 0);
        self.stats.set("callahans", var_inc(c, 1));
        self.pstat_(Some(p), "goals");
        self.highlight_("Callahan", Some(p), HL_GREATEST);
        let sc = Arr::from_vec(self.score.iter().map(|x| Var::Int(*x)).collect());
        let d = dict! {
            "team" => self.offence, "by" => self.num(p), "from" => 0, "start" => self.point_start, "end" => self.clock,
            "score" => sc, "throws" => self.stats.at("throws").i() - self.point_throws,
            "turnovers" => self.stats.at("turnovers").i() - self.point_turnovers,
            "play" => format!("Callahan #{}", self.num(p))
        };
        self.point_log.push(d);
        let k = format!("goals{}", self.offence);
        let v = self.stats.get(k.as_str(), 0);
        self.stats.set(k.as_str(), var_inc(v, 1));
        for q in self.tm(self.offence) {
            self.inner_of(q).borrow_mut().touch();
        }
        self.end_possession_();
        let msg = format!(
            "CALLAHAN! {} #{} intercepts it in the end zone.  {} {}, {} {}",
            self.names[o],
            self.num(p),
            self.names[0],
            self.score[0],
            self.names[1],
            self.score[1]
        );
        self.say(&msg);
        if self.practice.is_empty() {
            self.goal_stop_(p, None, true);
        }
        self.holder = Some(p);
        self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
        self.set_phase(Phase::GOAL);
    }
    pub fn dead_start_(&mut self, d: Dict) {
        self.dead = d.clone();
        if let Some(h) = self.holder {
            if !d.has("take") {
                let side = self.out_way_(Some(h)).cross(Vec3::UP);
                let cr = self.clear_r(Some(h));
                self.disc.pos = self.pl[h].pos + Vec3::new(0.0, 1.0, 0.0) + side * cr;
                self.disc.vel = Vec3::ZERO;
            }
        }
        self.holder = None;
        self.receiver = None;
        self.set_phase(Phase::DEAD);
    }
    pub fn dead_step_(&mut self, dt: f64) {
        if let Some(p) = self.d_take() {
            self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.2, 0.0);
            self.disc.vel = Vec3::ZERO;
        } else if self.disc.pos.y as f64 > 0.0 {
            self.disc.vel += crate::disc_flight::G * dt;
            self.disc.vel.x = (self.disc.vel.x as f64 * (-DEAD_DRAG * dt).exp()) as f32;
            self.disc.vel.z = (self.disc.vel.z as f64 * (-DEAD_DRAG * dt).exp()) as f32;
            self.disc.pos += self.disc.vel * dt;
            if self.disc.pos.y as f64 <= 0.0 {
                self.disc.pos.y = 0.0;
                self.disc.vel = Vec3::ZERO;
            }
        }
        for t in 0..2i64 {
            for p in self.tm(t) {
                if !self.pl[p].benched {
                    self.pl[p].steer = Vec3::ZERO;
                    if self.pl[p].air > 0.0 {
                        self.pl[p].air = maxf(0.0, self.pl[p].air - dt);
                        if Some(p) == self.air_by {
                            let mv = Vec3::f32(self.pl[p].vel.x, 0.0, self.pl[p].vel.z) * dt;
                            self.pl[p].pos += mv;
                            continue;
                        }
                    }
                    self.pl[p].stop(dt);
                }
            }
        }
        self.keep_apart_();
        if self.d_take().is_none() {
            self.clear_bodies_(None, dt);
        }
        if self.phase_time >= DEAD_TIME && (self.disc.pos.y as f64 <= 0.0 || self.d_take().is_some()) {
            self.dead_end_();
        }
    }
    pub fn clear_r(&mut self, p: Option<PId>) -> f64 {
        let p = p.unwrap();
        BODY_R * self.pl[p].height / crate::player_state::HEIGHT + crate::disc_flight::RADIUS + BODY_GAP
    }
    pub fn out_way_(&mut self, p: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        let v = Vec3::f32(self.pl[p].vel.x, 0.0, self.pl[p].vel.z);
        if v.length() > 0.3 {
            return v.normalized();
        }
        let g = Vec3::f32(self.pl[p].gaze.x, 0.0, self.pl[p].gaze.z);
        if g.length() > 0.01 { g.normalized() } else { Vec3::new(1.0, 0.0, 0.0) }
    }
    pub fn give_way_(&mut self, dt: f64) {
        if !self.give_on {
            return;
        }
        let mut path: Vec<(f64, Vec3)> = Vec::new();
        let mut now = 0.0;
        let mut who: Option<PId> = None;
        if (self.phase == Phase::FLIGHT || self.phase == Phase::PULL)
            && self.release.is_some()
            && !self.rolling
            && self.pop.is_empty()
            && !self.wall_hit
        {
            path = self.release_path();
            now = self.disc.time;
            who = if self.disc.time < 0.3 { self.thrower } else { None };
        } else if self.phase == Phase::HOLD && self.pending.is_some() && self.windup_left > 0.0 && self.windup_left < GIVE_LOOK {
            path = self.pending.as_ref().unwrap().borrow().path.clone();
            now = -self.windup_left;
            who = self.holder;
        }
        if path.len() < 2 {
            return;
        }
        let step_t = path[1].0 - path[0].0;
        if step_t <= 0.0 {
            return;
        }
        let n = path.len() as i64;
        let i0 = maxi(0, ((now - path[0].0) / step_t) as i64);
        let mut i1 = mini(n - 1, ((now + GIVE_LOOK - path[0].0) / step_t) as i64 + 1);
        let to: Option<PId> = if self.phase == Phase::FLIGHT || self.phase == Phase::PULL { self.receiver } else { self.pending_to };
        if let Some(to) = to {
            let mut best_i = n - 1;
            let mut best_d = 1e9;
            for i in i0..n {
                let q = path[i as usize].1;
                let dd = d2(q.x, q.z, self.pl[to].pos.x, self.pl[to].pos.z).length();
                if dd < best_d {
                    best_d = dd;
                    best_i = i;
                } else if dd > best_d + 3.0 {
                    break;
                }
            }
            i1 = mini(i1, best_i + 1);
        }
        let end_at = path[ix(i1, path.len())].1;
        if i0 >= i1 {
            return;
        }
        let q0 = path[ix(i0, path.len())].1;
        let reach = 1.0 + (path[ix(i1, path.len())].1 - q0).length();
        for t in 0..2i64 {
            for p in self.tm(t) {
                if self.pl[p].benched || Some(p) == who || Some(p) == self.holder || Some(p) == self.receiver {
                    continue;
                }
                if self.phase != Phase::HOLD
                    && ((self.pl[p].team != self.offence && self.pl[p].mark.is_some() && self.pl[p].mark == self.receiver)
                        || d2(self.pl[p].goal.x, self.pl[p].goal.z, end_at.x, end_at.z).length() < GIVE_PLAYING)
                {
                    continue;
                }
                if self.phase == Phase::HOLD && self.pl[p].role != "mark" {
                    continue;
                }
                if d2(self.pl[p].pos.x, self.pl[p].pos.z, q0.x, q0.z).length() > reach {
                    continue;
                }
                let r = self.clear_r(Some(p));
                let mut need = [0.0f64, 0.0f64];
                let mut away = [Vec3::ZERO, Vec3::ZERO];
                for i in i0..i1 {
                    let q = path[ix(i, path.len())].1;
                    if q.y as f64 <= 0.0 || q.y as f64 > self.pl[p].height + 0.05 {
                        continue;
                    }
                    let off = Vec3::new(self.pl[p].pos.x as f64 - q.x as f64, 0.0, self.pl[p].pos.z as f64 - q.z as f64);
                    if off.length() >= r {
                        continue;
                    }
                    let nx = path[ix(i + 1, path.len())].1;
                    let mut d = Vec3::new(nx.x as f64 - q.x as f64, 0.0, nx.z as f64 - q.z as f64);
                    d = if d.length() > 1e-4 { d.normalized() } else { Vec3::new(1.0, 0.0, 0.0) };
                    let along = off.dot(d);
                    let perp = off - d * along;
                    let side = if perp.length() > 0.01 { perp.normalized() } else { d.cross(Vec3::UP) };
                    let nn = maxf(r * r - along * along, 0.0).sqrt() - perp.length();
                    let k = if path[ix(i, path.len())].0 - now < 2.0 * dt { 0 } else { 1 };
                    if nn > need[k] {
                        need[k] = nn;
                        away[k] = side;
                    }
                }
                if need[0] <= 0.0 && need[1] <= 0.0 {
                    continue;
                }
                let was = self.pl[p].pos;
                if need[0] > 0.0 {
                    self.pl[p].pos += away[0] * need[0];
                    if need[0] > GIVE_SPEED * dt {
                        self.gave_late += 1;
                        self.gave_late_m.push(need[0]);
                    }
                } else {
                    self.pl[p].pos += away[1] * minf(need[1], GIVE_SPEED * dt);
                }
                if let Some(h) = self.holder {
                    if p != h {
                        let keep = if self.pl[p].role == "mark" { DISC_SPACE } else { ARM };
                        let off_h = Vec3::new(
                            self.pl[p].pos.x as f64 - self.pl[h].pos.x as f64,
                            0.0,
                            self.pl[p].pos.z as f64 - self.pl[h].pos.z as f64,
                        );
                        if off_h.length() < keep
                            && Vec3::new(was.x as f64 - self.pl[h].pos.x as f64, 0.0, was.z as f64 - self.pl[h].pos.z as f64).length()
                                >= keep - 0.01
                        {
                            let dirv = if off_h.length() > 0.01 { off_h.normalized() } else { away[0] };
                            self.pl[p].pos = Vec3::f32(self.pl[h].pos.x, self.pl[p].pos.y, self.pl[h].pos.z) + dirv * keep;
                        }
                    }
                }
                self.gave_way += 1;
            }
        }
    }
    pub fn clear_bodies_(&mut self, skip: Option<PId>, dt: f64) {
        for t in 0..2i64 {
            for p in self.tm(t) {
                if self.pl[p].benched || Some(p) == skip || self.disc.pos.y as f64 > self.pl[p].height + 0.05 {
                    continue;
                }
                let off = Vec3::new(
                    self.disc.pos.x as f64 - self.pl[p].pos.x as f64,
                    0.0,
                    self.disc.pos.z as f64 - self.pl[p].pos.z as f64,
                );
                let r = self.clear_r(Some(p));
                if off.length() >= r {
                    continue;
                }
                let out = if off.length() > 0.01 { off.normalized() } else { self.out_way_(Some(p)) };
                let mv = if dt <= 0.0 { r - off.length() } else { minf(r - off.length(), CLEAR_SLIDE * dt) };
                self.disc.pos += out * mv;
                let v_in = self.disc.vel.dot(out);
                if v_in < BODY_OUT {
                    self.disc.vel += out * (BODY_OUT - v_in);
                }
            }
        }
    }
    pub fn d_take(&mut self) -> Option<PId> {
        if !self.dead.is_empty() {
            self.dead.get("take", Var::Nil).p()
        } else {
            None
        }
    }
    pub fn dead_end_(&mut self) {
        let d = self.dead.clone();
        self.dead = Dict::new();
        self.calls_over_();
        self.offence = 1 - self.offence;
        let o = ix(self.offence, 2);
        if self.ez_on() {
            self.stall = 0.0;
            self.stall_called = 0;
        }
        if d.has("take") {
            let tk = d.at("take").p().unwrap();
            if self.practice == ""
                && field::in_attacking_endzone(Vec3::f32(self.pl[tk].pos.x, 0.0, self.pl[tk].pos.z), self.dir[o])
                && field::in_bounds(self.pl[tk].pos)
            {
                self.callahan_(Some(tk));
                return;
            }
            if self.ez_on() && Match::ez_in_end_zone(self.pl[tk].pos) {
                let line = Match::ez_line_point(self.pl[tk].pos);
                let at = self.pl[tk].pos;
                self.pickup_by_(self.offence, Vec3::f32(at.x, 0.0, at.z));
                self.ez_carry_start_(tk, line);
                self.pick_human_();
                return;
            }
            if (self.pl[tk].pos.x as f64) * (self.dir[o] as f64) < -field::pitch_goal() {
                self.pl[tk].pos.x = (-field::pitch_goal() * self.dir[o] as f64 + self.dir[o] as f64 * 0.3) as f32;
                self.pl[tk].vel = Vec3::ZERO;
                self.pl[tk].goal = self.pl[tk].pos;
            }
            self.take_(Some(tk));
            self.pick_human_();
            return;
        }
        let mut spot = d.at("spot").v3();
        let rest = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z);
        let why = d.at("why").s().to_string();
        if field::in_bounds(rest) && !why.starts_with("out") && !why.ends_with("out of bounds") {
            spot = rest;
            if self.ez_restart_(rest) {
                self.pick_human_();
                return;
            }
        }
        spot = field::clamp_restart(spot, self.dir[o]);
        if self.ez_on() {
            let c = Match::ez_central(spot);
            if c.distance_to(spot) > 0.01 {
                spot = c;
                self.ez_line = Some(c);
            }
        }
        self.disc.pos = spot;
        self.disc.vel = Vec3::ZERO;
        self.pickup_by_(self.offence, spot);
        self.pick_human_();
    }
}
