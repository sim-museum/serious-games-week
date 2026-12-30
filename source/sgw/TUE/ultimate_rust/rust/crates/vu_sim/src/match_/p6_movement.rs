// SPDX-License-Identifier: MPL-2.0
#![allow(unused_variables, unused_mut, non_snake_case, clippy::too_many_arguments)]

use super::core::ix;
use super::*;
use crate::var::Key;
use vu_gd::Vec2;

impl Match {
    pub fn move_players_(&mut self, dt: f64) {
        if self.def_model {
            self.dm_tick_(dt);
        }
        self.look_(dt);
        for t in 0..2usize {
            let team = self.teams[t].clone();
            for p in team {
                if self.pl[p].benched {
                    continue;
                }
                self.pl[p].air = maxf(0.0, self.pl[p].air - dt);
                self.pl[p].sold = maxf(0.0, self.pl[p].sold - dt);
                if Some(p) == self.air_by && self.pl[p].air > 0.0 {
                    let v = self.pl[p].vel;
                    self.pl[p].pos += Vec3::f32(v.x, 0.0, v.z) * dt;
                    self.pl[p].remember();
                    continue;
                }
                let cutting = self.is_cutting(Some(p));
                if cutting && !self.pl[p].was_cutting {
                    self.pl[p].cut_n += 1;
                }
                self.pl[p].was_cutting = cutting;
                if Some(p) == self.dive_by {
                    self.dive_move_(Some(p), dt);
                    continue;
                }
                if Some(p) == self.ez_carry && (self.phase == Phase::PICKUP || self.phase == Phase::HOLD) {
                    self.ez_carry_move_(p, dt);
                    continue;
                }
                if self.pull_running() && Some(p) == Some(self.teams[ix(self.pulling_team(), 2)][3]) {
                    self.pl[p].remember();
                    continue;
                }
                if self.practice != "" && self.practice != "throw" && self.phase == Phase::GOAL {
                    self.pl[p].steer = Vec3::ZERO;
                    self.pl[p].stop(dt);
                    self.off_glass_(Some(p));
                    continue;
                }
                if Some(p) == self.holder
                    || (self.pick_left > 0.0 && self.phase == Phase::HOLD && self.pl[p].team == self.offence)
                    || (self.practice == "throw" && Some(p) == Some(self.teams[ix(self.offence, 2)][0]))
                    || (self.phase == Phase::LINE_UP && Some(p) == Some(self.teams[ix(self.pulling_team(), 2)][3]))
                {
                    self.pl[p].stop(dt);
                    self.off_glass_(Some(p));
                    continue;
                }
                let mut ai = false;
                let hd = self.hd_is_(p);
                let hd_stays = hd && !self.hd_runs_(p, dt) && self.pl[p].steer.length_squared() < 0.01;
                if Some(p) == self.cutter_seat && self.practice == "moving_recv" {
                    self.pl[p].steer = self.pl[p].steer.limit_length(MR_WALK);
                }
                if self.is_seat_(Some(p)) && self.pl[p].steer.length_squared() >= 0.01 {
                    let g = self.pl[p].pos + self.pl[p].steer.normalized() * SEAT_AHEAD;
                    self.pl[p].goal = self.in_field_(g);
                    self.pl[p].sprint = self.pl[p].steer.length() > 0.7;
                } else if self.pl[p].steer.length_squared() < 0.01 && (crate::fixes::receiver_commands() || crate::fixes::defender_stances()) && self.command_goal_(p, dt) {
                } else if hd_stays {
                    self.pl[p].goal = self.pl[p].pos;
                    self.pl[p].sprint = false;
                } else if self.is_seat_(Some(p)) && !(self.pl[p].role == "receive" || self.pl[p].role == "fetch") {
                    self.pl[p].goal = self.pl[p].pos;
                    self.pl[p].sprint = false;
                } else if !hd && self.multi() && self._hum.has(Key::P(p)) && self.pl[p].steer.length_squared() < 0.01 {
                    self.pl[p].goal = self.pl[p].pos;
                    self.pl[p].sprint = false;
                } else if !hd && crate::fixes::own_player_stays() && self.pl[p].steer.length_squared() < 0.01 && self.own_stays_(p) {
                    self.pl[p].goal = self.pl[p].pos;
                    self.pl[p].sprint = false;
                } else if self.pl[p].steer.length_squared() < 0.01 {
                    ai = true;
                    let pt = self.pl[p].team;
                    if self.practice == "throw" || (self.practice == "defence_drill" && pt == self.offence) {
                        self.tp_goal_(Some(p), dt);
                    } else if self.phase == Phase::HOLD
                        && self.deep_by.at(pt).eq_gd(&Var::P(p))
                        && (self.is_h_(Some(p)) || !self.is_human(pt))
                    {
                        let g = self.deep_spot_(Some(p));
                        self.pl[p].goal = g;
                    } else {
                        self.ai_goal_(Some(p), dt);
                        self.jb_goal_(p);
                    }
                    if self.practice == "cup_pop" || self.practice == "cup_def" {
                        self.cp_clamp_(Some(p));
                    } else if GB_DRILLS.contains(&self.practice.as_str()) {
                        self.gb_clamp_(Some(p));
                    }
                    if self.holder.is_some() && self.pl[p].role != "mark" {
                        self.round_thrower_(Some(p));
                    }
                    if self.ez_rules {
                        self.ez_mark_goal_(p);
                        self.ez_keep_in_(p);
                    }
                }
                if self.phase == Phase::LINE_UP && self.pl[p].team == self.pulling_team() && !self.pl[p].benched {
                    self.pull_lineup_goal_(Some(p));
                }
                if self.walk_only(p) {
                    self.pl[p].pace_cap = self.walk_pace(p);
                    self.pl[p].sprint = false;
                } else {
                    self.pl[p].pace_cap = 0.0;
                }
                if self.real_pace {
                    self.pace_(p, ai);
                }
                self.pl[p].move_(dt);
                if ai && self.ez_rules {
                    self.ez_hold_line_(p);
                }
                if GB_DRILLS.contains(&self.practice.as_str()) {
                    self.gb_keep_(Some(p));
                }
                if self.phase == Phase::LINE_UP && self.pl[p].team == self.pulling_team() {
                    let dp = self.dir[ix(self.pl[p].team, 2)] as f64;
                    let line = -field::pitch_goal() * dp;
                    if self.pl[p].pos.x as f64 * dp > line * dp - 0.05 {
                        self.pl[p].pos.x = (line - dp * 0.05) as f32;
                    }
                }
                self.off_glass_(Some(p));
            }
        }
        if self.holder.is_some() {
            for t in 0..2usize {
                let team = self.teams[t].clone();
                for p in team {
                    if Some(p) != self.holder
                        && !self.pl[p].benched
                        && !(self.practice == "throw" && Some(p) == Some(self.teams[ix(self.offence, 2)][0]))
                    {
                        self.keep_off_thrower_(Some(p));
                    }
                }
            }
        }
        self.keep_apart_();
    }
    pub fn own_stays_(&mut self, p: PId) -> bool {
        if !self.one_player || !self.own_on() {
            return false;
        }
        let t = self.pl[p].team;
        if self.own_of(t) != Some(p) {
            return false;
        }
        let humans = self.teams[ix(t, 2)].clone().into_iter().filter(|&q| self.is_h_(Some(q))).count();
        if humans >= 4 && self.pl[p].role == "zone" && self.pl[p].zone_role == "cup" {
            return false;
        }
        if self.phase == Phase::FLIGHT && !self.is_pull && self.receiver == Some(p) && self.flat_d_(Some(p)) <= LAYOUT_REACH {
            return false;
        }
        true
    }
    pub fn keep_apart_(&mut self) {
        if self.scripted {
            return;
        }
        let mut on: Vec<PId> = Vec::new();
        for t in 0..2usize {
            for &q in &self.teams[t] {
                if !self.pl[q].benched {
                    on.push(q);
                }
            }
        }
        for pass in 0..APART_PASSES {
            let mut moved = false;
            for i in 0..on.len() {
                let a = on[i];
                for j in (i + 1)..on.len() {
                    let b = on[j];
                    if self.holder.is_some() && (Some(a) == self.holder || Some(b) == self.holder) {
                        continue;
                    }
                    let off = Vec3::new(
                        self.pl[b].pos.x as f64 - self.pl[a].pos.x as f64,
                        0.0,
                        self.pl[b].pos.z as f64 - self.pl[a].pos.z as f64,
                    );
                    let dd = off.length();
                    if dd >= APART {
                        continue;
                    }
                    let n = if dd > 0.001 { off / dd } else { Vec3::new(0.0, 0.0, 1.0) };
                    let in_a = self.pl[a].vel.dot(n);
                    let in_b = -self.pl[b].vel.dot(n);
                    let mut share_a = 0.5;
                    if in_a > in_b + YIELD_BY {
                        share_a = 1.0;
                    } else if in_b > in_a + YIELD_BY {
                        share_a = 0.0;
                    }
                    if self.dive_by.is_some() && (Some(a) == self.dive_by || Some(b) == self.dive_by) {
                        share_a = if Some(a) == self.dive_by { 0.0 } else { 1.0 };
                    }
                    let push = APART - dd;
                    moved = true;
                    self.pl[a].pos -= n * push * share_a;
                    self.pl[b].pos += n * push * (1.0 - share_a);
                    if share_a > 0.0 && in_a > 0.0 {
                        self.pl[a].vel -= n * in_a;
                        if pass == 0 {
                            let w = self.around_(Some(a), n);
                            let av = self.pl[a].vel;
                            self.pl[a].vel = (av + w * in_a * AROUND).limit_length(maxf(av.length(), in_a));
                        }
                    }
                    if share_a < 1.0 && in_b > 0.0 {
                        self.pl[b].vel += n * in_b;
                        if pass == 0 {
                            let w = self.around_(Some(b), -n);
                            let bv = self.pl[b].vel;
                            self.pl[b].vel = (bv + w * in_b * AROUND).limit_length(maxf(bv.length(), in_b));
                        }
                    }
                }
            }
            if !moved {
                break;
            }
        }
    }
    pub fn around_(&mut self, q: Option<PId>, n: Vec3) -> Vec3 {
        let q = q.unwrap();
        let side = n.cross(Vec3::UP);
        let to_goal = Vec3::new(
            self.pl[q].goal.x as f64 - self.pl[q].pos.x as f64,
            0.0,
            self.pl[q].goal.z as f64 - self.pl[q].pos.z as f64,
        );
        if to_goal.dot(side) >= 0.0 { side } else { -side }
    }
    pub fn off_glass_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        for wv in self.walls.items() {
            let w = wv.dict();
            let size = w.at("size").v3();
            let c = w.at("c").v3();
            let yaw = w.at("yaw").f();
            let hs = size * 0.5;
            let local = (self.pl[p].pos - c).rotated(Vec3::UP, -yaw);
            let in_x = hs.x as f64 + GLASS_BODY - absf(local.x as f64);
            let in_z = hs.z as f64 + GLASS_BODY - absf(local.z as f64);
            if in_x <= 0.0 || in_z <= 0.0 {
                continue;
            }
            let n = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
            let along = Vec3::new(yaw.sin(), 0.0, yaw.cos());
            if in_x < in_z {
                let sd = if local.x != 0.0 { signf(local.x as f64) } else { 1.0 };
                self.pl[p].pos += n * sd * in_x;
                let vn = self.pl[p].vel.dot(n);
                if vn * sd < 0.0 {
                    self.pl[p].vel -= n * vn;
                }
                if absf(self.pl[p].vel.dot(along)) < 1.0 {
                    let s = if local.z != 0.0 { signf(local.z as f64) } else { 1.0 };
                    self.pl[p].vel += along * s * GLASS_SLIDE;
                }
            } else {
                let sz = if local.z != 0.0 { signf(local.z as f64) } else { 1.0 };
                self.pl[p].pos += along * sz * in_z;
                let va = self.pl[p].vel.dot(along);
                if va * sz < 0.0 {
                    self.pl[p].vel -= along * va;
                }
            }
        }
    }
    pub fn deep_spot_(&mut self, p: Option<PId>) -> Vec3 {
        let d = self.dir[ix(self.offence, 2)] as f64;
        let mut deepest = -1e9;
        for &a in &self.teams[ix(self.offence, 2)] {
            if !self.pl[a].benched {
                deepest = maxf(deepest, self.pl[a].pos.x as f64 * d);
            }
        }
        let hz = match self.holder {
            Some(h) => self.pl[h].pos.z as f64,
            None => 0.0,
        };
        let x = clampf(d * (deepest + DEEP_PAST), -field::pitch_l() + 1.5, field::pitch_l() - 1.5);
        Vec3::new(x, 0.0, clampf(hz * 0.4, -field::pitch_w() + 2.0, field::pitch_w() - 2.0))
    }
    pub fn round_thrower_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        let h = self.holder.unwrap();
        let hp = Vec3::f32(self.pl[h].pos.x, 0.0, self.pl[h].pos.z);
        if self.pl[p].team != self.offence {
            let guarding = match self.pl[p].mark {
                Some(m) => self.pl[p].role != "zone" && self.pl[m].pos.distance_to(hp) < DOUBLE_TEAM + ARM,
                None => false,
            };
            let off = Vec3::new(self.pl[p].goal.x as f64 - hp.x as f64, 0.0, self.pl[p].goal.z as f64 - hp.z as f64);
            if !guarding && off.length() < DOUBLE_TEAM {
                let dv = if off.length() > 0.1 {
                    off.normalized()
                } else {
                    Vec3::new(-(self.dir[ix(self.offence, 2)] as f64), 0.0, 0.0)
                };
                self.pl[p].goal = hp + dv * DOUBLE_TEAM;
            }
        }
        let a = Vec3::f32(self.pl[p].pos.x, 0.0, self.pl[p].pos.z);
        let seg = Vec3::f32(self.pl[p].goal.x, 0.0, self.pl[p].goal.z) - a;
        let len2 = seg.length_squared();
        if len2 < 0.01 {
            return;
        }
        let t = clampf((hp - a).dot(seg) / len2, 0.0, 1.0);
        let near = a + seg * t;
        let miss = near - hp;
        if miss.length() >= ROUND || t <= 0.0 || t >= 1.0 {
            return;
        }
        let side = if miss.length() > 0.05 { miss.normalized() } else { seg.normalized().cross(Vec3::UP) };
        self.pl[p].goal = hp + side * (ROUND + 0.4) + seg.normalized() * 0.8;
    }
    pub fn keep_off_thrower_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        let h = self.holder.unwrap();
        if crate::fixes::mark_spacing_foul() && self.pl[p].role == "mark" && self.is_h_(Some(p)) {
            return;
        }
        let r = if self.pl[p].role == "mark" { DISC_SPACE } else { ARM };
        let off = Vec3::new(
            self.pl[p].pos.x as f64 - self.pl[h].pos.x as f64,
            0.0,
            self.pl[p].pos.z as f64 - self.pl[h].pos.z as f64,
        );
        let dd = off.length();
        if dd >= r {
            return;
        }
        let n = if dd > 0.01 { off / dd } else { Vec3::new(-(self.dir[ix(self.offence, 2)] as f64), 0.0, 0.0) };
        self.pl[p].pos = Vec3::f32(self.pl[h].pos.x, 0.0, self.pl[h].pos.z) + n * r;
        let inward = self.pl[p].vel.dot(n);
        if inward < 0.0 {
            self.pl[p].vel -= n * inward;
        }
    }
    pub fn ai_goal_(&mut self, p: Option<PId>, dt: f64) {
        let p = p.unwrap();
        let on_o = self.pl[p].team == self.offence;
        let d = self.dir[ix(self.offence, 2)];
        let df = d as f64;
        if SMALL_DRILLS.contains(&self.practice.as_str()) && self.sd_goal_(Some(p), dt) {
            return;
        }
        if self.pickup && self.small_game && self.pl[p].team == self.offence && self.ss_goal_(Some(p), dt) {
            return;
        }
        if self.practice == "moving_recv" && !on_o && self.pl[p].mark == self.holder && self.holder.is_some() {
            self.mr_mark_(Some(p), dt);
            return;
        }
        if self.practice == "breakaway"
            && on_o
            && Some(p) != self.holder
            && !self.pl[p].benched
            && ["stack", "cut", "lane"].contains(&self.pl[p].role.as_str())
        {
            if self.holder.is_some() {
                self.bk_stack_tick();
                let g = self.bk_stack_spot(Some(p));
                self.pl[p].goal = g;
                self.pl[p].sprint = self.bk_cutter == Some(p) || self.pl[p].pos.distance_to(self.pl[p].goal) > 2.0;
                if let Some(e) = self.stay_open_(p) {
                    self.pl[p].goal = e;
                    self.pl[p].sprint = true;
                }
            } else {
                let pos = self.pl[p].pos;
                self.pl[p].goal = self.bk_lane.get(Key::P(p), pos).v3();
                self.pl[p].sprint = true;
            }
            return;
        }
        if self.practice == "mark_drill" && on_o && Some(p) != self.holder && ["stack", "cut"].contains(&self.pl[p].role.as_str()) {
            self.md_receiver_(Some(p), dt);
            return;
        }
        let role = self.pl[p].role.clone();
        match role.as_str() {
            "line" => {
                self.pl[p].goal = self.pl[p].pos;
            }
            "wait" => {
                let mut line_x = self.pull_line0 + df * RUN_UP * self.phase_time;
                if let Some(rel) = self.release.clone() {
                    let stop_x = rel.borrow().arrival.x as f64 - df * RUN_UP_SHORT;
                    if (line_x - stop_x) * df > 0.0 {
                        line_x = stop_x;
                    }
                }
                if (line_x - self.pl[p].pos.x as f64) * df < 0.0 {
                    line_x = self.pl[p].pos.x as f64;
                }
                self.pl[p].goal = Vec3::new(line_x, 0.0, self.pl[p].pos.z as f64);
                self.pl[p].sprint = false;
            }
            "cover" => {
                let pt = self.pl[p].team;
                if self.defence[ix(pt, 2)] == "zone" && self.release.is_some() {
                    let arr = self.release.as_ref().unwrap().borrow().arrival;
                    let g = self.zone_spot(Some(p), Vec3::f32(arr.x, 0.0, arr.z), d);
                    self.pl[p].goal = g;
                } else {
                    let m = self.pl[p].mark.unwrap();
                    self.pl[p].goal = self.pl[m].pos + Vec3::new(df * 2.0, 0.0, 0.0);
                }
                let sr = self.stop_room_(Some(p));
                self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > sr;
            }
            "receive" => {
                if self.phase == Phase::PULL && self.rolling {
                    let rm = self.roll_meet_(Some(p));
                    let g = self.in_field_(rm);
                    self.pl[p].goal = g;
                    self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > 1.0;
                    return;
                }
                if self.phase == Phase::PULL && self.release.is_some() && self.pull_opts.get("roll", false).truthy() {
                    let rel = self.release.clone().unwrap();
                    let arr = rel.borrow().arrival;
                    let land = Vec3::f32(arr.x, 0.0, arr.z);
                    let mut way = Vec3::new(-df, 0.0, 0.0);
                    let n = rel.borrow().path.len();
                    if n > 2 {
                        let a = rel.borrow().path[n - 2].1;
                        let b = rel.borrow().path[n - 1].1;
                        if Vec2::new(b.x as f64 - a.x as f64, b.z as f64 - a.z as f64).length() > 0.01 {
                            let w = self.roll_way_(Vec3::new(b.x as f64 - a.x as f64, 0.0, b.z as f64 - a.z as f64), -d);
                            way = w.normalized();
                        }
                    }
                    let g = self.in_field_(land + way * ROLL_FIELD);
                    self.pl[p].goal = g;
                    let sr = self.stop_room_(Some(p));
                    self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > sr;
                    return;
                }
                if (self.phase == Phase::FLIGHT || self.phase == Phase::PULL) && self.release.is_some() {
                    let rel = self.release.clone().unwrap();
                    let g = self.catch_spot_(Some(p), rel.clone());
                    self.pl[p].goal = g;
                    let plan = self.line_plan_(Some(p), rel.clone(), g);
                    self.pl[p].line_plan = plan.get("kind", "").s().to_string();
                    if self.pl[p].line_plan == "hopeless" {
                        let pp = self.pl[p].pos;
                        let g = self.foot_in_(pp, 0);
                        self.pl[p].goal = g;
                        return;
                    }
                    if self.pl[p].line_plan == "greatest" {
                        self.pl[p].goal = plan.at("spot").v3();
                        let sr = self.stop_room_(Some(p));
                        self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > sr;
                        return;
                    }
                    if plan.has("spot") {
                        self.pl[p].goal = plan.at("spot").v3();
                    }
                    let spot = self.pl[p].goal;
                    if self.box_holding.has(Key::P(p)) {
                        self.pl[p].sprint = self.pl[p].pos.distance_to(spot) > 2.5;
                        return;
                    }
                    if !self.is_pull
                        && self.catch_spare > READ_ATTACK
                        && !self.attacking.has(&Var::P(p))
                        && self.read_alone_(Some(p), spot)
                    {
                        self.pl[p].goal = spot + self.catch_dir * READ_BACK;
                    } else if !self.is_pull {
                        if !self.attacking.has(&Var::P(p)) {
                            self.attacking.push(Var::P(p));
                        }
                        let through = Vec3::new(
                            spot.x as f64 - self.pl[p].pos.x as f64,
                            0.0,
                            spot.z as f64 - self.pl[p].pos.z as f64,
                        );
                        if through.length() > 0.5 {
                            self.pl[p].goal += through.normalized() * RUN_THROUGH;
                        } else if self.catch_dir.length() > 0.1 {
                            self.pl[p].goal -= self.catch_dir * RUN_THROUGH;
                        }
                    }
                    self.pl[p].sprint = true;
                    if !self.is_pull && self.pl[p].team == self.offence {
                        let pg = self.pl[p].goal;
                        let kept = self.foot_in_(pg, 0);
                        if kept.distance_to(self.pl[p].goal) > 0.01 {
                            self.pl[p].goal = kept;
                            let sr = self.stop_room_(Some(p));
                            self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > sr;
                        }
                    }
                } else if self.phase == Phase::HOLD
                    && self.holder.is_some()
                    && (self.human_threw || DEEP_DRILLS.contains(&self.practice.as_str()))
                    && self.pending.is_some()
                    && self.pending_to == Some(p)
                {
                    let arr = self.pending.as_ref().unwrap().borrow().arrival;
                    let g = self.foot_in_(Vec3::f32(arr.x, 0.0, arr.z), 0);
                    self.pl[p].goal = g;
                    self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > 2.0;
                } else if self.phase == Phase::HOLD
                    && self.holder.is_some()
                    && self.pending.is_some()
                    && self.pending_to == Some(p)
                    && {
                        let arr = self.pending.as_ref().unwrap().borrow().arrival;
                        field::in_attacking_endzone(Vec3::f32(arr.x, 0.0, arr.z), d)
                    }
                {
                    let arr = self.pending.as_ref().unwrap().borrow().arrival;
                    let g = self.foot_in_(Vec3::f32(arr.x, 0.0, arr.z), d);
                    self.pl[p].goal = g;
                    let sr = self.stop_room_(Some(p));
                    self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > sr;
                } else if self.phase == Phase::HOLD
                    && self.holder.is_some()
                    && self.pending.is_some()
                    && self.pending_to == Some(p)
                    && {
                        let arr = self.pending.as_ref().unwrap().borrow().arrival;
                        Vec2::new(arr.x as f64 - self.pl[p].pos.x as f64, arr.z as f64 - self.pl[p].pos.z as f64).length()
                            > LED_FROM
                    }
                {
                    let arr = self.pending.as_ref().unwrap().borrow().arrival;
                    let g = self.foot_in_(Vec3::f32(arr.x, 0.0, arr.z), 0);
                    self.pl[p].goal = g;
                    self.pl[p].sprint = true;
                } else if self.phase == Phase::HOLD && self.holder.is_some() {
                    let h = self.holder.unwrap();
                    let to_thrower = Vec3::new(
                        self.pl[h].pos.x as f64 - self.pl[p].pos.x as f64,
                        0.0,
                        self.pl[h].pos.z as f64 - self.pl[p].pos.z as f64,
                    );
                    self.pl[p].goal =
                        self.pl[p].pos + to_thrower.normalized() * minf(ATTACK, maxf(to_thrower.length() - 4.0, 0.0));
                    self.pl[p].sprint = true;
                }
            }
            "fetch" => {}
            "hold" => {
                self.pl[p].goal = self.pl[p].pos;
            }
            "mark" => {
                let hp = match self.holder {
                    Some(h) => self.pl[h].pos,
                    None => Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z),
                };
                let ml = self.mark_leaned_(Some(p), dt);
                let md = self.mark_dist();
                self.pl[p].goal = hp + ml * md;
                let pt = self.pl[p].team;
                let dl = self.leaning(pt, "dump");
                let level = crate::fixes::mark_level() && self.holder.is_some();
                if level {
                    let lean = if dl > 0.0 && !self.is_human(pt) && self.defence[ix(pt, 2)] != "zone" { dl } else { 0.0 };
                    self.pl[p].goal = hp + Match::mark_level_side(ml, df, lean) * md;
                } else if dl > 0.0 && self.holder.is_some() && !self.is_human(pt) && self.defence[ix(pt, 2)] != "zone" {
                    self.pl[p].goal += Vec3::new(-df * LEARN_MARK * dl, 0.0, 0.0);
                }
                if self.bitten == "lunge" && self.bite_by == Some(p) {
                    self.pl[p].goal += self.bite_shift;
                } else if self.faking > 0.0 && !crate::fixes::fake_no_tells() {
                    self.pl[p].goal += self.fake_shift;
                }
                if self.pivot.length() > 0.05 && self.pivot_follow {
                    self.pl[p].goal += Vec3::f32(0.0, 0.0, self.pivot.z) * PIVOT_FOLLOW;
                }
                if level && !(self.bitten == "lunge" && self.bite_by == Some(p)) {
                    self.mark_level_goal_(p, hp, df, md);
                }
            }
            "guard" | "chase" => {
                self.defend_(Some(p));
            }
            "zone" => {
                self.zone_(Some(p));
            }
            _ => {
                if on_o {
                    self.offence_goal_(Some(p), dt);
                } else {
                    self.defend_(Some(p));
                }
            }
        }
    }
    pub fn mark_level_goal_(&mut self, p: PId, hp: Vec3, df: f64, md: f64) {
        if (self.pl[p].goal.x - hp.x) as f64 * df < 0.0 {
            self.pl[p].goal.x = hp.x;
        }
        let og = Vec3::new(self.pl[p].goal.x as f64 - hp.x as f64, 0.0, self.pl[p].goal.z as f64 - hp.z as f64);
        if og.length() > md + MARK_LEVEL_SLACK {
            self.pl[p].goal = hp + og.normalized() * (md + MARK_LEVEL_SLACK);
        }
        let pos = self.pl[p].pos;
        let on = Vec3::new(pos.x as f64 - hp.x as f64, 0.0, pos.z as f64 - hp.z as f64);
        let og = Vec3::new(self.pl[p].goal.x as f64 - hp.x as f64, 0.0, self.pl[p].goal.z as f64 - hp.z as f64);
        if on.length() < 0.05 || on.length() > COUNT_RANGE || og.length() < 0.1 {
            return;
        }
        let a_now = (on.z as f64).atan2(on.x as f64 * df);
        let a_goal = (og.z as f64).atan2(og.x as f64 * df);
        let gap = a_goal - a_now;
        let step = deg_to_rad(MARK_ROUND_STEP);
        if absf(gap) <= step {
            return;
        }
        let a = a_now + clampf(gap, -step, step);
        let r = clampf(og.length(), DISC_SPACE + 0.2, MARK_DIST_LEVEL);
        self.pl[p].goal = hp + Vec3::new(df * a.cos() * r, 0.0, a.sin() * r);
    }
    pub fn defend_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        let a = self.pl[p].mark;
        let d = self.dir[ix(self.offence, 2)];
        let df = d as f64;
        let pt = self.pl[p].team;
        if a.is_none() && crate::fixes::guard_no_mark() {
            return;
        }
        if self.phase == Phase::FLIGHT
            && self.fav_help.at(pt).eq_gd(&Var::P(p))
            && !self.is_pull
            && self.release.is_some()
            && !self.is_human(pt)
            && {
                let rel = self.release.as_ref().unwrap().borrow();
                let sp = rel.state.as_ref().unwrap().borrow().pos;
                Vec2::new(rel.arrival.x as f64 - sp.x as f64, rel.arrival.z as f64 - sp.z as f64).length() >= FAV_HUCK
            }
            && self.fav_on
            && {
                let th = self.thrower;
                !self.fav(pt, th).is_empty()
            }
        {
            let rel = self.release.clone().unwrap();
            let g = self.catch_spot_(Some(p), rel);
            self.pl[p].goal = g;
            self.pl[p].sprint = true;
            return;
        }
        if self.adapt_d {
            if let Some(g) = self.adapt_help_(p) {
                self.pl[p].goal = g;
                return;
            }
        }
        if self.reacting_(Some(p)) {
            let rel = self.release.clone().unwrap();
            let arr = rel.borrow().arrival;
            let land = Vec3::f32(arr.x, 0.0, arr.z);
            let left = {
                let r = rel.borrow();
                if r.path.len() > 0 { r.path[r.path.len() - 1].0 - self.disc.time } else { 0.0 }
            };
            let reach_t = maxf(self.pl[p].pos.distance_to(land) - self.p6_tn("def_reach"), 0.0) / self.pl[p].speed;
            let hangs = rel.borrow().flight_time >= SET_HANG;
            let huck = (self.last_band.ends_with("long") || hangs) && reach_t < left + HUCK_CONVERGE;
            if a == self.receiver || huck {
                let g = self.catch_spot_(Some(p), rel.clone());
                self.pl[p].goal = g;
                if self.box_holding.has(Key::P(p)) {
                    self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > 2.5;
                    return;
                }
                let through = Vec3::new(
                    self.pl[p].goal.x as f64 - self.pl[p].pos.x as f64,
                    0.0,
                    self.pl[p].goal.z as f64 - self.pl[p].pos.z as f64,
                );
                if through.length() > 0.2 {
                    self.pl[p].goal += through.normalized() * RUN_THROUGH;
                }
                self.pl[p].sprint = true;
                return;
            }
            if self.pl[p].pos.distance_to(land) < 6.0 {
                self.pl[p].goal = land;
                self.pl[p].sprint = true;
                return;
            }
        }
        if self.phase == Phase::HOLD
            && self.pending.is_some()
            && self.pending_to == a
            && self.holder.is_some()
            && {
                let k = self.pending.as_ref().unwrap().borrow().kind.clone();
                get(WINDUP, k.as_str()).unwrap_or(0.35) - self.windup_left > self.p6_tn("react") * PR_REACT
            }
        {
            let arr = self.pending.as_ref().unwrap().borrow().arrival;
            let at = Vec3::f32(arr.x, 0.0, arr.z);
            let h = self.holder.unwrap();
            let back = Vec3::new(self.pl[h].pos.x as f64 - at.x as f64, 0.0, self.pl[h].pos.z as f64 - at.z as f64);
            self.pl[p].goal = at + (if back.length() > 0.1 { back.normalized() } else { Vec3::ZERO });
            self.pl[p].sprint = true;
            return;
        }
        let dm = self.def_model && a.is_some() && self.dm_watch(p) == a;
        let (mut seen, sv) = if dm {
            self.dm_target(p, a.unwrap())
        } else {
            (self.seen_(Some(p), a), self.seen_vel_(Some(p), a))
        };
        let seen_now = seen;
        if !dm {
            seen += Vec3::f32(sv.x, 0.0, sv.z) * self.p6_tn("anticipate");
        }
        let to_disc = Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z) - seen;
        let mut lean = if to_disc.length() > 0.5 { to_disc.normalized() * self.p6_tn("lean") } else { Vec3::ZERO };
        let mut deep_k = self.p6_tn("goal_side") * self.p6_tn("tight");
        let in_range = match self.holder {
            Some(h) => seen.distance_to(self.pl[h].pos) < IN_RANGE,
            None => false,
        };
        let mut shade = Vec3::ZERO;
        if in_range {
            deep_k = self.p6_tn("goal_side") * self.p6_tn("tight_near");
            let ms = self.mark_side();
            let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(ms.z as f64) } else { 0.0 };
            shade = Vec3::new(0.0, 0.0, open * self.p6_tn("shade"));
        }
        let under = -(sv.x as f64) * df;
        if under > 2.0 {
            deep_k = lerpf(deep_k, self.p6_tn("under_gap"), clampf((under - 2.0) / 3.0, 0.0, 1.0));
        }
        deep_k *= 1.0 - LEARN_TIGHT * self.leaning(pt, "overhead");
        deep_k *= 1.0 - LEARN_TIGHT * self.hot(a);
        deep_k += LEARN_DEEP * self.leaning(pt, "huck");
        if self.front_stack(Some(p)) {
            deep_k += LEARN_DEEP * self.leaning(pt, "front_deep");
        }
        if let (Some(h), true) = (self.holder, self.phase == Phase::HOLD) {
            if (seen.x as f64 - self.pl[h].pos.x as f64) * df > 4.0 {
                let ms = self.mark_side();
                let brk_side = if absf(self.mark_side().z as f64) > 0.1 { signf(ms.z as f64) } else { 0.0 };
                let lk = self.leaning(pt, "swing");
                shade += Vec3::new(0.0, 0.0, brk_side * LEARN_CHEAT * lk);
            }
        }
        if self.no_deep.at(pt).truthy() {
            deep_k += NO_DEEP;
            lean = Vec3::ZERO;
            shade = Vec3::ZERO;
        }
        self.pl[p].goal = seen + Vec3::new(df * deep_k, 0.0, 0.0) + lean + shade;
        let g = self.pl[p].goal;
        let g = self.fav_lean_(Some(p), g, seen);
        self.pl[p].goal = g;
        if let Some(h) = self.holder {
            if self.phase == Phase::HOLD && (seen.x as f64 - self.pl[h].pos.x as f64) * df < -1.0 {
                let hpos = self.pl[h].pos;
                let to_h = Vec3::new(hpos.x as f64 - seen.x as f64, 0.0, hpos.z as f64 - seen.z as f64);
                let front = seen + (if to_h.length() > 1.5 { to_h.normalized() * 1.5 } else { Vec3::ZERO });
                let lk = self.leaning(pt, "dump");
                self.pl[p].goal = self.pl[p].goal.lerp(front, LEARN_DUMP * lk);
            }
        }
        if self.pace_on() && a.is_some() && self.phase == Phase::HOLD && sv.length() < pace::CUSHION_PACE {
            let off = self.pl[p].goal - seen_now;
            let off = Vec3::new(off.x as f64, 0.0, off.z as f64);
            if off.length() < pace::CUSHION {
                let way = if off.length() > 0.1 { off.normalized() } else { Vec3::new(df, 0.0, 0.0) };
                self.pl[p].goal = seen_now + way * pace::CUSHION;
            }
        }
        if self.pace_on() && a.is_some() && self.phase == Phase::HOLD {
            self.pl[p].goal_vel = Vec3::f32(sv.x, 0.0, sv.z);
            if self.pl[p].pos.distance_to(self.pl[p].goal) > pace::FOLLOW_GAP {
                self.pl[p].sprint = true;
            }
        } else if self.p6_tn("chase") > 0.0 && (sv.length() > CHASE_PACE || self.pl[p].pos.distance_to(self.pl[p].goal) > 1.2) {
            self.pl[p].sprint = true;
        }
        let fk = if self.front_stack(Some(p)) { self.front_k(pt) } else { 0.0 };
        if fk > 0.0 && !self.no_deep.at(pt).truthy() {
            let ahead = if -(sv.x as f64) * df > 0.0 {
                seen_now + Vec3::f32(sv.x, 0.0, sv.z) * self.p6_tn("anticipate")
            } else {
                seen_now
            };
            let h = self.holder.unwrap();
            let hpos = self.pl[h].pos;
            let dv = Vec3::new(hpos.x as f64 - ahead.x as f64, 0.0, hpos.z as f64 - ahead.z as f64);
            let fronted = ahead
                + (if dv.length() > 0.5 { dv.normalized() * FRONT_OFF } else { Vec3::new(-df * FRONT_OFF, 0.0, 0.0) });
            self.pl[p].goal = self.pl[p].goal.lerp(fronted, fk);
        }
        if self.poach.at(pt).truthy() && self.phase == Phase::HOLD && self.holder.is_some() && a != self.pending_to {
            let h = self.holder.unwrap();
            let Some(am) = a else { return };
            let apos = self.pl[am].pos;
            let hpos = self.pl[h].pos;
            let off = Vec3::new(hpos.x as f64 - apos.x as f64, 0.0, hpos.z as f64 - apos.z as f64);
            if off.length() > POACH_FROM {
                self.pl[p].goal = self.pl[p].goal.lerp(apos + off.normalized() * POACH_OFF, POACH_SAG);
                if self.pl[p].pos.distance_to(apos) > POACH_OFF * 0.6 {
                    self.shout_once_(a, "Poach!", true);
                }
            }
        }
        if dm {
            if let Some(g) = self.dm_bite_goal(p) {
                self.pl[p].goal = g;
                self.pl[p].sprint = true;
                self.pl[p].goal_vel = Vec3::ZERO;
            }
        }
    }
    pub fn seen_vel_(&mut self, p: Option<PId>, a: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        let Some(a) = a else { return Vec3::ZERO };
        let mut lag = self.p6_tn("react") * self.p6_tn("def_see") * (if self.pl[p].kind == "shifty" { 0.8 } else { 1.0 })
            + self.pl[a].sold;
        lag += if Some(a) == self.pl[p].mark { self.pl[p].mark_unseen } else { 0.0 };
        let n = int(lag / DT);
        (self.pl[a].seen_at(n) - self.pl[a].seen_at(n + 6)) / (6.0 * DT)
    }
    pub fn fronted_(&mut self, oth: Arr) -> bool {
        if oth.len() < 2 || self.holder.is_none() {
            return false;
        }
        let f = oth.at(1).p();
        let h = self.holder.unwrap();
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if self.pl[q].mark == f && self.pl[q].role != "mark" {
                let fp = self.pl[f.unwrap()].pos;
                return self.pl[q].pos.distance_to(self.pl[h].pos) < fp.distance_to(self.pl[h].pos);
            }
        }
        false
    }
    pub fn front_stack(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        if self.play[ix(self.offence, 2)] != "vertical"
            || self.phase != Phase::HOLD
            || self.holder.is_none()
            || self.pl[p].mark.is_none()
            || self.set_play != ""
        {
            return false;
        }
        let others = self.others_();
        others.len() > 2 && others.at(1).eq_gd(&Var::from(self.pl[p].mark))
    }
    pub fn seen_(&mut self, p: Option<PId>, a: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        let Some(a) = a else { return Vec3::ZERO };
        let lag = self.p6_tn("react") * self.p6_tn("def_see") * (if self.pl[p].kind == "shifty" { 0.8 } else { 1.0 })
            + self.pl[a].sold;
        let blind = if Some(a) == self.pl[p].mark { self.pl[p].mark_unseen } else { 0.0 };
        let n = int((lag + blind) / DT);
        let then = self.pl[a].seen_at(n);
        let before = self.pl[a].seen_at(n + 6);
        then + (then - before) / (6.0 * DT) * (lag + minf(blind, BLIND_CARRY))
    }
    pub fn zone_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        if self.adapt_d {
            if let Some(g) = self.adapt_help_(p) {
                self.pl[p].goal = g;
                return;
            }
        }
        let d = self.dir[ix(self.offence, 2)];
        let mut base = match self.holder {
            Some(h) => self.pl[h].pos,
            None => self.ez_base(),
        };
        if self.phase == Phase::FLIGHT && self.release.is_some() {
            let rel = self.release.clone().unwrap();
            let arr = rel.borrow().arrival;
            let land = Vec3::f32(arr.x, 0.0, arr.z);
            let left = {
                let r = rel.borrow();
                if r.path.len() > 0 { r.path[r.path.len() - 1].0 - self.disc.time } else { 0.0 }
            };
            let reach_t = maxf(self.pl[p].pos.distance_to(land) - self.p6_tn("def_reach"), 0.0) / self.pl[p].speed;
            let conv = if self.last_band.ends_with("long") { HUCK_CONVERGE } else { 0.3 };
            if (self.pl[p].pos.distance_to(land) < 7.0 || reach_t < left + conv) && self.reacting_(Some(p)) {
                let g = self.catch_spot_(Some(p), rel.clone());
                self.pl[p].goal = g;
                self.pl[p].sprint = true;
                return;
            }
            if !self.reacting_(Some(p)) || self.disc.time - self.pl[p].knew_at < self.p6_tn("react") {
                return;
            }
            base = land;
        }
        let g = self.zone_spot(Some(p), base, d);
        self.pl[p].goal = g;
        if self.pl[p].zone_role == "deep"
            && self.phase == Phase::HOLD
            && !self.is_human(self.pl[p].team)
            && self.pl[p].pos.distance_to(self.pl[p].goal) < 6.0
        {
            self.shout_once_(Some(p), "I've got deep!", false);
        }
    }
    pub fn crasher_near_(&mut self, spot: Vec3, base: Vec3, d: i64, r: f64) -> Option<PId> {
        let mut best: Option<PId> = None;
        for &a in &self.teams[ix(self.offence, 2)] {
            if Some(a) == self.holder || self.pl[a].benched {
                continue;
            }
            let ahead = (self.pl[a].pos.x as f64 - base.x as f64) * d as f64;
            if ahead < 0.0 || ahead > 12.0 || self.pl[a].pos.distance_to(spot) > r {
                continue;
            }
            if best.is_none() || self.pl[a].pos.distance_to(spot) < self.pl[best.unwrap()].pos.distance_to(spot) {
                best = Some(a);
            }
        }
        best
    }
    pub fn zone_spot(&mut self, p: Option<PId>, base: Vec3, d: i64) -> Vec3 {
        let p = p.unwrap();
        let df = d as f64;
        let pt = self.pl[p].team;
        let clamp_k = if self.holder.is_some() && self.hold_time > CLAMP_AFTER { 0.75 } else { 1.0 };
        let shade = clampf(base.z as f64, -field::pitch_w(), field::pitch_w());
        let mut spot = base;
        let zr = self.pl[p].zone_role.clone();
        match zr.as_str() {
            "cup" => {
                let mut cups: Vec<PId> = Vec::new();
                for &q in &self.teams[ix(pt, 2)] {
                    if self.pl[q].zone_role == "cup" && self.pl[q].role != "mark" && !self.pl[q].benched {
                        cups.push(q);
                    }
                }
                let open = -signf(self.mark_side().z as f64);
                let lk = self.leaning(pt, "swing");
                let mut across =
                    base + Vec3::new(df * CUP_ACROSS[0], 0.0, open * CUP_ACROSS[1] * (1.0 + LEARN_CUP * lk)) * clamp_k;
                let mut front = base + Vec3::new(df * CUP_FRONT[0], 0.0, open * CUP_FRONT[1]) * clamp_k;
                across = base + (across - base).normalized() * maxf((across - base).length(), DOUBLE_TEAM + CUP_MARGIN);
                front = base + (front - base).normalized() * maxf((front - base).length(), DOUBLE_TEAM + CUP_MARGIN);
                spot = across;
                if cups.len() == 2 {
                    let o = if cups[0] == p { cups[1] } else { cups[0] };
                    let straight = self.pl[p].pos.distance_to(across) + self.pl[o].pos.distance_to(front);
                    let crossed = self.pl[p].pos.distance_to(front) + self.pl[o].pos.distance_to(across);
                    spot = if straight <= crossed { across } else { front };
                }
                let crasher = self.crasher_near_(spot, base, d, 5.0);
                if let Some(c) = crasher {
                    let cp = if self.zb_game() { self.seen_(Some(p), Some(c)) } else { self.pl[c].pos };
                    let lane = cp + (base - cp).normalized() * 1.2;
                    spot = spot.lerp(lane, CUP_SHADE);
                    if spot.distance_to(base) < DOUBLE_TEAM + CUP_MARGIN {
                        spot = base + (spot - base).normalized() * (DOUBLE_TEAM + CUP_MARGIN);
                    }
                }
                return self.zone_spot_in_(spot);
            }
            "middle" => {
                spot = base + Vec3::new(df * 9.0, 0.0, 0.0);
                spot.z = (shade * 0.5) as f32;
                let pop_a = self.crasher_near_(spot, base, d, 10.0);
                if let Some(pa) = pop_a {
                    let pp = if self.zb_game() { self.seen_(Some(p), Some(pa)) } else { self.pl[pa].pos };
                    return self.zone_spot_in_(spot.lerp(pp + (base - pp).normalized() * 1.0, MIDDLE_SHADE));
                }
            }
            "wing_l" | "wing_r" => {
                let side = if zr == "wing_l" { -1.0 } else { 1.0 };
                spot = base + Vec3::new(df * 12.0, 0.0, 0.0);
                spot.z = (side * 11.0 + shade * 0.35) as f32;
            }
            "deep" => {
                spot = base + Vec3::new(df * (if self.pickup { PICKUP_DEEP } else { 26.0 }), 0.0, 0.0);
                spot.z = (shade * 0.3) as f32;
            }
            _ => {}
        }
        if zr != "cup" {
            let mut threat: Option<PId> = None;
            let area = if zr == "deep" { ZONE_DEEP_AREA } else { self.p6_tn("zone_area") };
            let lagged = self.zb_game();
            let mut threat_at = Vec3::ZERO;
            for a in self.teams[ix(1 - pt, 2)].clone() {
                if Some(a) == self.holder {
                    continue;
                }
                let ap = if lagged { self.seen_(Some(p), Some(a)) } else { self.pl[a].pos };
                let deeper = zr == "deep" && (ap.x as f64 - spot.x as f64) * df > 0.0;
                if !deeper && ap.distance_to(spot) > area {
                    continue;
                }
                if threat.is_none() || ap.x as f64 * df > threat_at.x as f64 * df {
                    threat = Some(a);
                    threat_at = ap;
                }
            }
            if threat.is_some() {
                let tp = threat_at;
                let guard = tp + Vec3::new(df * 1.5, 0.0, 0.0) + (base - tp).normalized() * 1.0;
                let k = if zr == "deep" { ZONE_DEEP_SHADE } else { self.p6_tn("zone_shade") };
                spot = spot.lerp(guard, k);
            }
            if self.pickup && zr == "deep" && (spot.x as f64 - base.x as f64) * df > PICKUP_DEEP_MAX {
                spot.x = (base.x as f64 + df * PICKUP_DEEP_MAX) as f32;
            }
        }
        if zr != "cup" {
            spot = self.fav_lean_(Some(p), spot, spot);
        }
        let back = field::pitch_l() - 1.5;
        spot.x = clampf(spot.x as f64, -back, back) as f32;
        spot.z = clampf(spot.z as f64, -field::pitch_w() + 1.0, field::pitch_w() - 1.0) as f32;
        spot
    }
    pub fn offence_goal_(&mut self, p: Option<PId>, dt: f64) {
        let p = p.unwrap();
        let d = self.dir[ix(self.offence, 2)];
        let df = d as f64;
        let mut base = match self.holder {
            Some(h) => self.pl[h].pos,
            None => self.ez_base(),
        };
        if self.phase == Phase::PULL || self.phase == Phase::LINE_UP {
            return;
        }
        if self.phase == Phase::FLIGHT && self.release.is_some() {
            let arr = self.release.as_ref().unwrap().borrow().arrival;
            base = Vec3::f32(arr.x, 0.0, arr.z);
            if Some(p) != self.receiver && self.thrower.is_some() && {
                let th = self.thrower.unwrap();
                Vec2::new(
                    arr.x as f64 - self.pl[th].pos.x as f64,
                    arr.z as f64 - self.pl[th].pos.z as f64,
                )
                .length()
                    >= HUCK_LEN
            } {
                self.pl[p].sprint = true;
            }
        }
        self.pl[p].timer -= dt;
        let zone_d = self.defence[ix(1 - self.offence, 2)] == "zone";
        let role = self.pl[p].role.clone();
        let zrole = ["stack", "cut", "clear"].contains(&role.as_str());
        if zone_d && zrole && self.run_legs_(Some(p), dt) {
            return;
        }
        if zone_d && zrole {
            let spot = self.zone_offence_spot_(Some(p), base, d);
            if self.is_zone_handler_(Some(p)) {
                self.pl[p].goal = spot;
            } else if self.pl[p].role == "cut" {
                self.pl[p].goal = spot;
            } else {
                let pp = self.pl[p].pos;
                let covered = self.near_any_(1 - self.offence, pp, LOCK_OPEN);
                if self.pl[p].timer <= 0.0
                    || self.phase == Phase::FLIGHT
                    || (covered && self.pl[p].timer < HOLE_EVERY)
                {
                    let hole = self.hole_near_(spot, d);
                    self.pl[p].timer = HOLE_EVERY * (if covered { 1.0 } else { 2.0 });
                    if covered && hole.distance_to(self.pl[p].pos) > 2.0 && self.phase == Phase::HOLD {
                        self.pl[p].legs = arr![dict! {"to" => hole, "t" => 1.5}];
                    } else {
                        self.pl[p].goal = hole;
                    }
                }
            }
            return;
        }
        match role.as_str() {
            "stack" => {
                let g = self.stack_spot_(Some(p), base, d);
                self.pl[p].goal = g;
                let behind = self.holder.is_some() && {
                    let h = self.holder.unwrap();
                    let o0 = self.others_().at(0);
                    !o0.eq_gd(&Var::P(p)) && {
                        let hp = self.pl[h].pos;
                        let pp = self.pl[p].pos;
                        (hp.x as f64 - pp.x as f64) * df > STRAGGLE
                            || ((pp.x as f64 - hp.x as f64) * df < CUT_FROM && pp.distance_to(hp) < CUT_NEAR)
                    }
                };
                if behind {
                    let sr = self.stop_room_(Some(p));
                    self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > sr;
                }
                let ff = self.pl[p].inner.as_ref().unwrap().borrow().firefighter;
                let eager = ff > 0.1;
                let pace_n = if self.pace_on() { pace::CUTTERS_PACE } else { 0 };
                if !behind
                    && self.holder.is_some()
                    && self.cutters_() < (if self.pace_on() { pace_n + 1 } else { 3 })
                    && self.may_cut_(Some(p))
                    && self.blind_cut_(Some(p), base, d)
                {
                } else if !behind
                    && (self.pl[p].timer <= 0.0 || eager)
                    && self.holder.is_some()
                    && self.cutters_() < (if self.pace_on() { pace_n + eager as i64 } else if eager { 3 } else { CUTTERS })
                    && self.may_cut_(Some(p))
                {
                    let od = self.o_drill_();
                    let base_deep = if self.play[ix(self.offence, 2)] == "horizontal" {
                        HO_DEEP
                    } else if od == "deep_time" {
                        0.6
                    } else {
                        0.3
                    };
                    let leaper = if self.pl[p].kind == "leaper" { 0.15 } else { 0.0 };
                    let route = self.route_lean_(p);
                    let deep = self.rng.randf() < base_deep + leaper + 2.0 * ff + route;
                    let ms = self.mark_side();
                    let open = if absf(self.mark_side().z as f64) > 0.1 {
                        -signf(ms.z as f64)
                    } else if self.rng.randf() < 0.5 {
                        1.0
                    } else {
                        -1.0
                    };
                    let side = if self.rng.randf() < 0.65 || self.play[ix(self.offence, 2)] == "iso" { open } else { -open };
                    self.pl[p].chain = 0;
                    self.pepper.erase(Key::P(p));
                    let od = self.o_drill_();
                    let three_k = if od == "three_cuts" {
                        1.0
                    } else if self.o_drill_() != "" {
                        0.2
                    } else {
                        THREE_CUTS
                    };
                    if self.play[ix(self.offence, 2)] == "vertical" && self.three_cuts_on && self.rng.randf() < three_k {
                        self.plan_three_cuts_(Some(p), base, d);
                    } else if deep && !self.deep_earned_(Some(p)) {
                        self.plan_earned_deep_(Some(p), base, d, side);
                    } else {
                        if deep {
                            self.deep_stat_("straight");
                        }
                        self.plan_cut_(Some(p), base, d, deep, side, f64::NAN);
                    }
                    if !deep && self.play[ix(self.offence, 2)] == "horizontal" && {
                        let pk = if self.o_drill_() == "pepper" { 1.0 } else { PEPPER_SHARE };
                        self.rng.randf() < pk
                    } {
                        self.pepper_pair_(Some(p));
                    }
                } else if self.pepper.has(Key::P(p)) {
                    self.pepper_go_(Some(p), base, d);
                }
                if self.pl[p].role == "cut" {
                    self.cut_started_(p);
                }
            }
            "cut" => {
                if crate::fixes::cut_stays_open() && self.set_play == "" && self.leg_at_defender_(p) && self.stay_open_(p).is_some() {
                    self.pl[p].legs = Arr::new();
                }
                let had_legs = !self.pl[p].legs.is_empty();
                if self.run_legs_(Some(p), dt) {
                } else if had_legs && self.realism_1217 && self.pace_on() && self.phase == Phase::HOLD {
                    self.pl[p].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
                } else if self.covered_(Some(p))
                    && self.pl[p].chain < RECUT_MAX
                    && self.holder.is_some()
                    && self.set_play == ""
                    && self.phase == Phase::HOLD
                {
                    self.pl[p].chain += 1;
                    self.rs.recuts += 1;
                    let pp = self.pl[p].pos;
                    let back_deep = (pp.x as f64 - base.x as f64) * df >= 18.0;
                    let sd = if absf(pp.z as f64 - base.z as f64) > 3.0 { -signf(pp.z as f64 - base.z as f64) } else { 1.0 };
                    let mut to = self.cut_target_(Some(p), base, d, back_deep, sd, f64::NAN);
                    if (pp.x as f64 - base.x as f64) * df >= THREE_LEG_DEEP || self.pl[p].chain == 2 {
                        let ms = self.mark_side();
                        let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(ms.z as f64) } else { 1.0 };
                        to = base
                            + (if self.pl[p].chain == 1 {
                                Vec3::new(df * LC_UNDER.x as f64, 0.0, open * LC_UNDER.y as f64)
                            } else {
                                Vec3::new(df * LC_ACROSS.x as f64, 0.0, -open * LC_ACROSS.y as f64)
                            });
                        let inf = self.in_field_(to);
                        self.pl[p].legs = arr![
                            dict! {"to" => pp, "plant" => true, "t" => PLANT_MAX},
                            dict! {"to" => inf, "t" => LEG_MAX}
                        ];
                    } else {
                        let inf = self.in_field_(to);
                        self.pl[p].legs = arr![
                            dict! {"to" => pp, "plant" => true, "t" => PLANT_MAX},
                            dict! {"to" => inf, "t" => LEG_MAX}
                        ];
                    }
                    self.pl[p].goal = self.pl[p].legs.at(0).dict().at("to").v3();
                    self.pl[p].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
                } else if self.cont2_ok_(p) {
                    self.cont2_(p, base, d);
                } else if let Some(e) = if self.set_play == ""
                    && !(self.realism_1217 && self.pace_on() && self.pl[p].timer <= 0.0 && self.phase == Phase::HOLD)
                {
                    self.stay_open_(p)
                } else {
                    None
                } {
                    self.pl[p].goal = e;
                    self.pl[p].sprint = true;
                } else if self.pl[p].timer <= 0.0 || (self.covered_(Some(p)) && self.phase == Phase::HOLD) {
                    let enduring = if self.qualities {
                        self.pl[p].endurance >= RECUT_STAMINA && self.pl[p].energy > RECUT_ENERGY
                    } else {
                        self.pl[p].kind == "stamina"
                    };
                    if enduring
                        && self.pl[p].chain < CHAIN_MAX
                        && self.holder.is_some()
                        && self.set_play == ""
                    {
                        self.pl[p].chain += 1;
                        self.rs.recuts += 1;
                        let pp = self.pl[p].pos;
                        let deep2 = (pp.x as f64 - base.x as f64) * df < 18.0;
                        let sd = if absf(pp.z as f64 - base.z as f64) > 3.0 { -signf(pp.z as f64 - base.z as f64) } else { 1.0 };
                        self.plan_cut_(Some(p), base, d, deep2, sd, f64::NAN);
                    } else {
                        self.clear_lane_(Some(p), base, d);
                    }
                }
            }
            "clear" => {
                if !self.run_legs_(Some(p), dt) {
                    let g = self.stack_spot_(Some(p), base, d);
                    self.pl[p].goal = g;
                }
                if self.pl[p].timer <= 0.0 {
                    self.pl[p].role = "stack".to_string();
                    self.pl[p].timer = self.rng.randf_range(2.0, 4.0);
                }
            }
            "dump" => {
                let g = self.dump_spot_(base, d);
                self.pl[p].goal = g;
            }
            "set_dish" | "set_dump" | "set_swing" | "set_clear" => {
                if self.set_play == "" {
                    self.pl[p].role = "stack".to_string();
                }
            }
            "set_go" => {
                self.pl[p].sprint = true;
                if self.pl[p].timer <= 0.0 {
                    self.pl[p].role = "clear".to_string();
                    self.pl[p].timer = 1.5;
                }
            }
            "set_deep" => {
                let tm = self.pl[p].timer;
                if tm <= 0.0 && tm > -dt * 1.5 {
                    self.pl[p].goal = Vec3::new(
                        clampf(base.x as f64 + df * 35.0, -field::pitch_l() + 2.0, field::pitch_l() - 2.0),
                        0.0,
                        clampf(self.pl[p].pos.z as f64, -field::pitch_w() + 4.0, field::pitch_w() - 4.0),
                    );
                }
                if self.pl[p].timer < 0.0 {
                    self.pl[p].sprint = true;
                }
                if self.pl[p].timer < -3.5 {
                    self.pl[p].role = "clear".to_string();
                    self.pl[p].timer = 1.5;
                }
            }
            _ => {}
        }
    }
    pub fn zone_offence_spot_(&mut self, p: Option<PId>, base: Vec3, d: i64) -> Vec3 {
        let p = p.unwrap();
        let df = d as f64;
        let others = self.others_();
        let k = others.find(&Var::P(p));
        let mut spot = base;
        if self.zone_few_mode == "wing" && k == 3 && others.len() <= 4 {
            let mut far = -clampf(base.z as f64 / 5.0, -1.0, 1.0);
            if absf(far) < 0.2 {
                far = 1.0;
            }
            if self.pl[p].role == "cut" {
                self.pl[p].role = "stack".to_string();
            }
            return self.zone_spot_in_(Vec3::new(base.x as f64 + df * WING_AHEAD, 0.0, far * (field::pitch_w() - 3.0)));
        }
        match k {
            0 => {
                let mid = if absf(base.z as f64) > ZONE_MIDDLE { -signf(base.z as f64) } else { 1.0 };
                spot = Vec3::new(base.x as f64 - df * CAGGER_BACK, 0.0, base.z as f64 + mid * CAGGER_SIDE);
            }
            1 => {
                let far = if absf(base.z as f64) > ZONE_MIDDLE { -signf(base.z as f64) } else { -1.0 };
                spot = Vec3::new(
                    base.x as f64 - df * SWING_BACK,
                    0.0,
                    clampf(base.z as f64 + far * SWING_ACROSS, -field::pitch_w() + 2.5, field::pitch_w() - 2.5),
                );
            }
            2 | 3 => {
                let side = if k == 2 { -1.0 } else { 1.0 };
                let cur = self.zone_moves.get(Key::P(p), Arr::new()).arr();
                if self.holder.is_some()
                    && !cur.is_empty()
                    && cur.at(0).eq_gd(&Var::from("pop"))
                    && self.clock < cur.at(1).f()
                    && self.zone_pop_at.has(Key::P(p))
                {
                    self.pl[p].role = "cut".to_string();
                    self.pl[p].sprint = true;
                    return self.zone_pop_at.at(Key::P(p)).v3();
                }
                if self.holder.is_some() && self.popping_other_(Some(p)) {
                    if self.pl[p].role == "cut" {
                        self.pl[p].role = "stack".to_string();
                    }
                    return self.zone_spot_in_(
                        base + Vec3::new(df * SOFT_SPOT, 0.0, clampf(-(base.z as f64) * 0.5, -4.0, 4.0)),
                    );
                }
                let bz = base.z as f64;
                let home = base
                    + Vec3::new(
                        df * (if k == 2 { POP_AHEAD } else { SOFT_SPOT }),
                        0.0,
                        clampf(if k == 2 { bz * 0.4 } else { -bz * 0.3 }, -6.0, 6.0),
                    );
                let mv = self.zone_move_(
                    Some(p),
                    arr!["crash", "slide", "under", "set"],
                    arr![POP_WEIGHTS[0], POP_WEIGHTS[1], POP_WEIGHTS[2], POP_WEIGHTS[3]],
                );
                if self.holder.is_some() && mv != "set" {
                    let ms = self.mark_side();
                    let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(ms.z as f64) } else { side };
                    let at_crash = base
                        + Vec3::new(
                            df * POP_IN,
                            0.0,
                            clampf(bz * 0.3, -3.0, 3.0) - signf(bz) * 1.5,
                        );
                    let at_slide = home + Vec3::new(0.0, 0.0, -side * 3.0);
                    let at_under = home + Vec3::new(-df * 2.0, 0.0, open * 3.0);
                    let at = match mv.as_str() {
                        "crash" => at_crash,
                        "slide" => at_slide,
                        _ => at_under,
                    };
                    spot = self.hole_near_r_(at, d, POP_SEARCH);
                    self.pl[p].role = "cut".to_string();
                    self.pl[p].sprint = true;
                    return self.zone_spot_in_(spot);
                }
                spot = home;
                if self.pl[p].role == "cut" {
                    self.pl[p].role = "stack".to_string();
                }
            }
            _ => {
                let side = if k == 4 { -1.0 } else { 1.0 };
                let bz = base.z as f64;
                spot = Vec3::new(base.x as f64 + df * 19.0, 0.0, clampf(bz * 0.3, -6.0, 6.0) + side * 7.0);
                let mut dmv = self.zone_move_(
                    Some(p),
                    arr!["set", "under", "deep"],
                    arr![DEEP_WEIGHTS[0], DEEP_WEIGHTS[1], DEEP_WEIGHTS[2]],
                );
                if self.holder.is_some() && (dmv == "set" || dmv == "deep") && self.fist_near_(spot) {
                    dmv = "under".to_string();
                    let u = self.clock + self.rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1]);
                    self.zone_moves.set(Key::P(p), arr!["under", u]);
                }
                if self.holder.is_some() && dmv == "under" {
                    self.pl[p].role = "cut".to_string();
                    self.pl[p].sprint = true;
                    let h = self.hole_near_r_(base + Vec3::new(df * 12.0, 0.0, side * 5.0), d, POP_SEARCH);
                    return self.zone_spot_in_(h);
                }
                if self.holder.is_some() && dmv == "deep" {
                    self.pl[p].role = "cut".to_string();
                    self.pl[p].sprint = true;
                    return self.zone_spot_in_(Vec3::new(
                        base.x as f64 + df * 30.0,
                        0.0,
                        clampf(bz * 0.3, -6.0, 6.0) + side * 9.0,
                    ));
                }
                if self.pl[p].role == "cut" {
                    self.pl[p].role = "stack".to_string();
                }
            }
        }
        self.zone_spot_in_(spot)
    }
    pub fn pop_on_swing_(&mut self, r: Shared<Release>, to: Option<PId>) {
        let Some(to) = to else { return };
        if self.holder.is_none()
            || self.defence[ix(1 - self.offence, 2)] != "zone"
            || !["", "cup_pop", "cup_def"].contains(&self.practice.as_str())
        {
            return;
        }
        let zk = self.others_();
        let sl = self.zone_slot_(zk.find(&Var::P(to)));
        if !(sl == "cagger" || sl == "swing") {
            return;
        }
        let d = self.dir[ix(self.offence, 2)] as f64;
        let arr_ = r.borrow().arrival;
        let catch_at = Vec3::f32(arr_.x, 0.0, arr_.z);
        let mut best: Option<PId> = None;
        for qv in zk.items() {
            let q = qv.p().unwrap();
            if q == to || self.pl[q].benched || self.zone_slot_(zk.find(&qv)) != "popper" {
                continue;
            }
            if best.is_none() || self.pl[q].pos.distance_to(catch_at) < self.pl[best.unwrap()].pos.distance_to(catch_at) {
                best = Some(q);
            }
        }
        let Some(best) = best else { return };
        let mid = if absf(catch_at.z as f64) > 1.0 { -signf(catch_at.z as f64) } else { 0.0 };
        let zs = self.zone_spot_in_(catch_at + Vec3::new(d * POP_AHEAD, 0.0, mid * POP_MID));
        self.zone_pop_at.set(Key::P(best), zs);
        let ft = r.borrow().flight_time;
        let until = self.clock + ft + POP_HOLD;
        self.zone_moves.set(Key::P(best), arr!["pop", until]);
        let n = self.stats.get("zone_pops", 0).i() + 1;
        self.stats.set("zone_pops", n);
    }
    pub fn popping_other_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        for k in self.zone_moves.keys() {
            let q = match k {
                Key::P(q) => q,
                _ => panic!("zone_moves key"),
            };
            let mv = self.zone_moves.at(Key::P(q)).arr();
            if q != p && self.pl[q].team == self.pl[p].team && mv.at(0).eq_gd(&Var::from("pop")) && self.clock < mv.at(1).f() {
                return true;
            }
        }
        false
    }
    pub fn next_drill_(&mut self, t: i64, table: Dict, side: &str) -> String {
        let run = self.drills_run.at(t).dict();
        let mut n: i64 = 0;
        let keys: Vec<String> = table.keys().iter().map(|k| p6_key_str(k)).collect();
        for k in &keys {
            n += run.get(format!("{}{}", side, k), 0).i();
        }
        let mut best = String::new();
        let mut best_gap = -1e9;
        for k in &keys {
            let tv = table.at(k.as_str()).arr();
            let share = tv.at(-1).f();
            let gap = share * (n + 1) as f64 - run.get(format!("{}{}", side, k), 0).f() + self.rng.randf() * 0.01;
            if gap > best_gap {
                best_gap = gap;
                best = k.clone();
            }
        }
        let key = format!("{}{}", side, best);
        let nv = run.get(key.as_str(), 0).i() + 1;
        run.set(key.as_str(), nv);
        best
    }
    pub fn pickup_tactics_(&mut self) {
        for t in 0..2i64 {
            let tu = t as usize;
            if self.small_game {
                self.pickup_d.set(t, "person");
                self.defence[tu] = "person".to_string();
                self.force[tu] = "forehand".to_string();
                self.force_hold[tu] = String::new();
                continue;
            }
            if self.is_human(t) {
                let v = if self.defence[tu] == "zone" {
                    "zone"
                } else if self.poach.at(t).truthy() {
                    "poach"
                } else {
                    "person"
                };
                self.pickup_d.set(t, v);
                continue;
            }
            let dtab = Dict::new();
            for (k, v) in PICKUP_D_DRILLS {
                dtab.set(*k, arr![v.0, v.1, v.2]);
            }
            let dd = self.next_drill_(t, dtab, "d");
            self.d_drill.set(t, dd.as_str());
            let dk = match dd.as_str() {
                "person" => "person",
                "deep_def" => "person",
                "lanes" => "poach",
                "trap" => "trap",
                "zone" => "zone",
                "cupmove" => "zone",
                _ => panic!("PICKUP_D_DRILLS key"),
            };
            self.pickup_d.set(t, dk);
            self.defence[tu] = (if dk == "zone" { "zone" } else { "person" }).to_string();
            self.force[tu] = "forehand".to_string();
            self.force_hold[tu] = String::new();
            if dk == "trap" || dd == "cupmove" {
                self.call_force(t, "trap");
            }
            self.deep_by.set(t, Var::Nil);
            if dd == "deep_def" {
                let last = self.teams[tu][(PLAYERS - 1) as usize];
                let v = if !self.pl[last].benched { Var::P(last) } else { Var::Nil };
                self.deep_by.set(t, v);
                if self.deep_by.at(t).is_nil() {
                    for q in self.teams[tu].clone() {
                        if !self.pl[q].benched {
                            self.deep_by.set(t, Var::P(q));
                        }
                    }
                }
            }
            let otab = Dict::new();
            for (k, v) in PICKUP_O_DRILLS {
                otab.set(*k, arr![v.0, v.1, v.2, v.3]);
            }
            let od = self.next_drill_(t, otab, "o");
            self.o_drill.set(t, od.as_str());
            let pl_ = PICKUP_O_DRILLS.iter().find(|(k, _)| *k == od.as_str()).unwrap().1 .0;
            self.play[tu] = pl_.to_string();
        }
    }
    pub fn weighted_(&mut self, table: Dict, zone_k: f64) -> String {
        let keys: Vec<String> = table.keys().iter().map(|k| p6_key_str(k)).collect();
        let mut tot = 0.0;
        for k in &keys {
            tot += table.at(k.as_str()).arr().at(0).f() * (if k == "zone" { zone_k } else { 1.0 });
        }
        let mut u = self.rng.randf() * tot;
        for k in &keys {
            u -= table.at(k.as_str()).arr().at(0).f() * (if k == "zone" { zone_k } else { 1.0 });
            if u <= 0.0 {
                return k.clone();
            }
        }
        keys[0].clone()
    }
    pub fn tactic_line(&mut self) -> String {
        if !self.pickup {
            return String::new();
        }
        let off = self.offence;
        let o = self.play[ix(off, 2)].clone();
        let dk = self.pickup_d.at(1 - off).s().to_string();
        let mut o_text: String = match PICKUP_O.iter().find(|(k, _)| *k == o.as_str()) {
            Some((_, v)) => v.1.to_string(),
            None => o.clone(),
        };
        let mut d_text: String = match PICKUP_D.iter().find(|(k, _)| *k == dk.as_str()) {
            Some((_, v)) => v.1.to_string(),
            None => dk.clone(),
        };
        if self.defence[ix(1 - off, 2)] == "zone" && !self.is_human(off) {
            o_text = "against the zone: swing it, the popper behind the cup, the wing round it (practice: Swings, Against the cup)".to_string();
        } else if self.o_drill.at(off).s().as_ref() != "" && !self.is_human(off) {
            let key = self.o_drill.at(off).s().to_string();
            let e = PICKUP_O_DRILLS.iter().find(|(k, _)| *k == key.as_str()).unwrap().1;
            o_text = format!("{} (practice: {})", e.1, e.2);
        }
        if self.d_drill.at(1 - off).s().as_ref() != "" && !self.is_human(1 - off) {
            let key = self.d_drill.at(1 - off).s().to_string();
            let f = PICKUP_D_DRILLS.iter().find(|(k, _)| *k == key.as_str()).unwrap().1;
            d_text = format!("{} (practice: {})", f.0, f.1);
        }
        format!(
            "{} attack: {}   \u{b7}   {} defend: {}",
            self.names[ix(off, 2)],
            o_text,
            self.names[ix(1 - off, 2)],
            d_text
        )
    }
    pub fn fist_near_(&mut self, spot: Vec3) -> bool {
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if !self.pl[q].benched
                && self.pl[q].zone_role == "deep"
                && self.defence[ix(1 - self.offence, 2)] == "zone"
                && self.pl[q].pos.distance_to(spot) < FOG_NEAR
            {
                return true;
            }
        }
        false
    }
    pub fn zone_continuation_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        if self.defence[ix(1 - self.offence, 2)] != "zone" || self.last_gain >= 3.0 {
            return;
        }
        let others = self.others_();
        let cands = Arr::new();
        for qv in others.items() {
            let q = qv.p().unwrap();
            let k = others.find(&qv);
            if q == p || self.pl[q].benched || k < 2 {
                continue;
            }
            let mut room = 1e9;
            for &x in &self.teams[ix(1 - self.offence, 2)] {
                if !self.pl[x].benched {
                    room = minf(room, self.pl[x].pos.distance_to(self.pl[q].pos));
                }
            }
            cands.push(arr![room, Var::P(q), k]);
        }
        cands.sort_custom(|a, b| a.arr().at(0).f() > b.arr().at(0).f());
        for i in 0..mini(CONT_CUTS, cands.len() as i64) {
            let q = cands.at(i).arr().at(1).p().unwrap();
            let mv: String = if cands.at(i).arr().at(2).i() >= 4 {
                "under".to_string()
            } else {
                ["crash", "slide", "under"][(self.rng.randi() % 3) as usize].to_string()
            };
            if i == 0 {
                let u = self.clock + self.rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1]);
                self.zone_moves.set(Key::P(q), arr![mv.as_str(), u]);
            } else {
                let u = self.clock + CONT_GAP * i as f64;
                self.zone_moves.set(Key::P(q), arr!["set", u]);
                self.zone_next.set(Key::P(q), arr![mv.as_str(), u]);
            }
        }
        let n = self.stats.get("zone_conts", 0).i() + 1;
        self.stats.set("zone_conts", n);
    }
    pub fn zone_spot_in_(&mut self, spot: Vec3) -> Vec3 {
        let mut spot = spot;
        let back = field::pitch_l() - 1.5;
        spot.x = clampf(spot.x as f64, -back, back) as f32;
        spot.z = clampf(spot.z as f64, -field::pitch_w() + 1.5, field::pitch_w() - 1.5) as f32;
        spot
    }
    pub fn zone_move_(&mut self, p: Option<PId>, moves: Arr, weights: Arr) -> String {
        let p = p.unwrap();
        let mut cur = self.zone_moves.get(Key::P(p), Arr::new()).arr();
        let nx = self.zone_next.get(Key::P(p), Arr::new()).arr();
        if !nx.is_empty() && self.clock >= nx.at(1).f() {
            self.zone_next.erase(Key::P(p));
            if moves.has(&nx.at(0)) {
                let u = self.clock + self.rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1]);
                cur = arr![nx.at(0), u];
                self.zone_moves.set(Key::P(p), cur.clone());
                return cur.at(0).s().to_string();
            }
        }
        if cur.is_empty() || self.clock >= cur.at(1).f() || !moves.has(&cur.at(0)) {
            let mut u = self.rng.randf();
            let mut mv: String = moves.at(-1).s().to_string();
            for i in 0..moves.len() {
                u -= weights.at(i as i64).f();
                if u < 0.0 {
                    mv = moves.at(i as i64).s().to_string();
                    break;
                }
            }
            let t = self.clock + self.rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1]);
            cur = arr![mv.as_str(), t];
            self.zone_moves.set(Key::P(p), cur.clone());
        }
        cur.at(0).s().to_string()
    }
    pub fn zone_slot_(&mut self, k: i64) -> String {
        match k {
            0 => return "cagger".to_string(),
            1 => return "swing".to_string(),
            2 | 3 => return "popper".to_string(),
            _ => {}
        }
        (if k >= 4 { "deep" } else { "" }).to_string()
    }
    pub fn is_zone_handler_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        let mut k = 0;
        for &q in &self.teams[ix(self.offence, 2)] {
            if q == p {
                return k < 2;
            }
            if Some(q) != self.holder {
                k += 1;
            }
        }
        false
    }
    pub fn hole_near_(&mut self, spot: Vec3, d: i64) -> Vec3 {
        self.hole_near_r_(spot, d, HOLE_SEARCH)
    }
    pub fn hole_near_r_(&mut self, spot: Vec3, d: i64, search: f64) -> Vec3 {
        let mut best = spot;
        let mut best_score = -1e9;
        let steps: i64 = 4;
        for i in -steps..(steps + 1) {
            for j in -steps..(steps + 1) {
                let c = spot + Vec3::new(i as f64, 0.0, j as f64) * (search / steps as f64);
                if absf(c.z as f64) > field::pitch_w() - 1.5 || absf(c.x as f64) > field::pitch_l() - 1.5 {
                    continue;
                }
                let mut near = 1e9;
                for &q in &self.teams[ix(1 - self.offence, 2)] {
                    near = minf(near, self.pl[q].pos.distance_to(c));
                }
                let mut sc = minf(near, 8.0) - 0.2 * c.distance_to(spot) + 0.05 * (c.x as f64 - spot.x as f64) * d as f64;
                if let Some(h) = self.holder {
                    let hp = self.pl[h].pos;
                    if self.through_cup(hp, c) {
                        sc -= HOLE_SEEN;
                    }
                }
                if sc > best_score {
                    best_score = sc;
                    best = c;
                }
            }
        }
        best
    }
    pub fn covered_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if self.pl[q].mark == Some(p) && !self.pl[q].benched && self.pl[q].pos.distance_to(self.pl[p].pos) < COVER_TIGHT {
                return true;
            }
        }
        false
    }
    pub fn cut_target_(&mut self, p: Option<PId>, base: Vec3, d: i64, deep: bool, side: f64, lane: f64) -> Vec3 {
        let p = p.unwrap();
        let df = d as f64;
        let mut own: Option<PId> = None;
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if self.pl[q].mark == Some(p) && self.defence[ix(1 - self.offence, 2)] != "zone" {
                own = Some(q);
            }
        }
        if own.is_none() {
            let pp = self.pl[p].pos;
            own = self.nearest_(1 - self.offence, pp, None);
        }
        let mk = self.marker_();
        let mut best = Vec3::ZERO;
        let mut best_s = -1e9;
        let depths = CUT_DEPTHS.iter().find(|(k, _)| *k == deep).unwrap().1;
        let short_k = if self.qualities {
            ROUTE_SHORT * (self.pl[p].quick_z() - self.pl[p].endurance_z()) + ROUTE_SHORT_TIRED * (1.0 - self.pl[p].energy)
        } else {
            0.0
        };
        for ahead in depths {
            for sd in [side, -side] {
                for w in CUT_WIDTHS {
                    let x = clampf(base.x as f64 + df * ahead, -field::pitch_l() + 2.0, field::pitch_l() - 2.0);
                    let mut z = base.z as f64 + sd * w;
                    if self.play[ix(self.offence, 2)] == "horizontal" {
                        z = self.pl[p].pos.z as f64 + sd * (w - 6.0) * 0.5;
                        if !lane.is_nan() {
                            z = lane + sd * (w - 6.0) * 0.25;
                        }
                    }
                    let c = Vec3::new(x, 0.0, clampf(z, -field::pitch_w() + 2.0, field::pitch_w() - 2.0));
                    let mut room = 12.0;
                    for &q in &self.teams[ix(1 - self.offence, 2)] {
                        if Some(q) != mk && !self.pl[q].benched {
                            room = minf(room, self.pl[q].pos.distance_to(c));
                        }
                    }
                    let mut spacing = 8.0;
                    for &q in &self.teams[ix(self.offence, 2)] {
                        if q != p && Some(q) != self.holder && !self.pl[q].benched {
                            let at = if self.pl[q].role == "cut" { self.pl[q].goal } else { self.pl[q].pos };
                            spacing = minf(spacing, at.distance_to(c));
                        }
                    }
                    let mut beat = 0.0;
                    if let Some(o) = own {
                        beat = clampf(self.pl[o].pos.distance_to(c) - self.pl[p].pos.distance_to(c), -6.0, 6.0);
                    }
                    let rr = self.rng.randf();
                    let mut sc = room + 0.5 * beat + 0.3 * spacing + (if sd == side { CUT_OPEN_SIDE } else { 0.0 })
                        - 0.05 * self.pl[p].pos.distance_to(c)
                        + rr * 1.0;
                    if self.qualities {
                        sc -= short_k * self.pl[p].pos.distance_to(c);
                    }
                    if sc > best_s {
                        best_s = sc;
                        best = c;
                    }
                }
            }
        }
        best
    }
    pub fn clear_lane_(&mut self, p: Option<PId>, base: Vec3, d: i64) {
        let p = p.unwrap();
        self.three_cut.erase(Key::P(p));
        self.pl[p].role = "clear".to_string();
        self.pl[p].timer = 1.5;
        let pp = self.pl[p].pos;
        let line = Vec3::new(pp.x as f64 - base.x as f64, 0.0, pp.z as f64 - base.z as f64);
        if line.length() < 1.0 {
            self.pl[p].legs = Arr::new();
            return;
        }
        let mut across = line.normalized().cross(Vec3::UP);
        let ms = self.mark_side();
        let brk = if absf(self.mark_side().z as f64) > 0.1 { signf(ms.z as f64) } else { signf(pp.z as f64 - base.z as f64) };
        if across.z as f64 * brk < 0.0 {
            across = -across;
        }
        let to = self.in_field_(pp + across * CLEAR_OUT);
        self.pl[p].legs = arr![dict! {"to" => to, "t" => 1.5}];
    }
    pub fn plan_three_cuts_(&mut self, p: Option<PId>, base: Vec3, d: i64) {
        let p = p.unwrap();
        let df = d as f64;
        self.pl[p].role = "cut".to_string();
        let ms = self.mark_side();
        let open = if absf(self.mark_side().z as f64) > 0.1 {
            -signf(ms.z as f64)
        } else if self.rng.randf() < 0.5 {
            1.0
        } else {
            -1.0
        };
        let pp = self.pl[p].pos;
        let deep_to = pp + Vec3::new(df * LC_LEG_DEEP, 0.0, open * 1.5);
        let under_to = base + Vec3::new(df * LC_UNDER.x as f64, 0.0, open * LC_UNDER.y as f64);
        let across_to = base + Vec3::new(df * LC_ACROSS.x as f64, 0.0, -open * LC_ACROSS.y as f64);
        let a = self.in_field_(deep_to);
        let b = self.in_field_(under_to);
        let c = self.in_field_(across_to);
        self.pl[p].legs = arr![
            dict! {"to" => a, "t" => LEG_MAX},
            dict! {"to" => pp, "plant" => true, "t" => PLANT_MAX},
            dict! {"to" => b, "t" => LEG_MAX},
            dict! {"to" => pp, "plant" => true, "t" => PLANT_MAX},
            dict! {"to" => c, "t" => LEG_MAX}
        ];
        self.pl[p].goal = self.pl[p].legs.at(0).dict().at("to").v3();
        self.pl[p].chain = RECUT_MAX;
        self.pl[p].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
        self.three_cut.set(Key::P(p), true);
        if self.stack_dbg_on {
            let f = self.others_().find(&Var::P(p));
            self._cut_from.set(Key::P(p), arr![f, true, self.clock, "three"]);
        }
    }
    pub fn route_lean_(&self, p: PId) -> f64 {
        if !self.qualities {
            return 0.0;
        }
        let q = &self.pl[p];
        ROUTE_DEEP * (q.endurance_z() - 0.5 * q.quick_z()) - ROUTE_TIRED * (1.0 - q.energy)
    }
    pub fn plan_cut_(&mut self, p: Option<PId>, base: Vec3, d: i64, deep: bool, side: f64, lane: f64) {
        let p = p.unwrap();
        let df = d as f64;
        if self.stack_dbg_on {
            let f = self.others_().find(&Var::P(p));
            let r = self.pl[p].role.clone();
            self._cut_from.set(Key::P(p), arr![f, deep, self.clock, r.as_str()]);
        }
        self.pl[p].role = "cut".to_string();
        let mut to = self.cut_target_(Some(p), base, d, deep, side, lane);
        if self.pace_on() && !deep {
            let at = Vec3::f32(self.pl[p].pos.x, 0.0, self.pl[p].pos.z);
            let w = Vec3::new(to.x as f64 - at.x as f64, 0.0, to.z as f64 - at.z as f64);
            if w.length() > pace::CUT_RUN_MAX {
                to = at + w * (pace::CUT_RUN_MAX / w.length());
            }
        }
        let fwd = Vec3::new(df, 0.0, 0.0);
        let at = Vec3::f32(self.pl[p].pos.x, 0.0, self.pl[p].pos.z);
        let legs = Arr::new();
        let no_fake = self.cont_go.has(Key::P(p));
        self.cont_go.erase(Key::P(p));
        let kind = if no_fake { "(continuation)".to_string() } else { self.pl[p].kind.clone() };
        match kind.as_str() {
            "(continuation)" => {}
            "quick" => {
                let h = self.rng.randf_range(QUICK_STAND[0], QUICK_STAND[1]);
                legs.push(dict! {"to" => at, "hold" => h});
            }
            "shifty" => {
                let lat = Vec3::new(0.0, 0.0, if side != 0.0 { -side } else { 1.0 });
                legs.push(dict! {"to" => at + lat * JAB, "fake" => true});
                legs.push(dict! {"to" => at - lat * JAB * 0.6, "fake" => true});
            }
            "shuttle" => {
                let way = if !deep { fwd } else { -fwd };
                for _k in 0..SHUTTLES {
                    legs.push(dict! {"to" => at + way * SHUTTLE, "fake" => true});
                    legs.push(dict! {"to" => at, "fake" => true});
                }
            }
            _ => {
                let sell = if self.rng.randf() < CUT_DOUBLE {
                    self.rng.randf_range(CUT_SELL[0], CUT_SELL[1])
                } else if deep {
                    FAKE_UNDER
                } else {
                    FAKE_DEEP
                };
                legs.push(dict! {"to" => at + (if deep { -fwd } else { fwd }) * sell, "fake" => true});
            }
        }
        if !no_fake {
            let last_to = if !legs.is_empty() { legs.at(-1).dict().at("to").v3() } else { at };
            legs.push(dict! {"to" => last_to, "read" => true});
        }
        legs.push(dict! {"to" => to});
        for lv in legs.items() {
            let l = lv.dict();
            let t = l.at("to").v3();
            let ti = self.in_field_(t);
            l.set("to", ti);
            let tv = if l.get("read", false).truthy() { CUT_READ } else { LEG_MAX };
            l.set("t", tv);
        }
        self.pl[p].legs = legs.clone();
        self.pl[p].goal = legs.at(0).dict().at("to").v3();
        self.pl[p].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
    }
    pub fn o_drill_(&mut self) -> String {
        if self.pickup && self.practice == "" && !self.is_human(self.offence) {
            self.o_drill.at(self.offence).s().to_string()
        } else {
            String::new()
        }
    }
    pub fn o_style(&mut self, t: i64) -> String {
        if self.pickup && self.practice == "" && self.o_drill.at(t).s().as_ref() == "give_go" && !self.is_human(t) {
            return "handler".to_string();
        }
        let mut tall = 0;
        let mut quick = 0;
        for &q in &self.teams[ix(t, 2)] {
            if self.pl[q].benched {
                continue;
            }
            if self.pl[q].kind == "leaper" {
                tall += 1;
            } else if self.pl[q].kind == "quick" || self.pl[q].kind == "shifty" {
                quick += 1;
            }
        }
        (if tall > quick { "cutter" } else { "handler" }).to_string()
    }
    pub fn pepper_pair_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        let others = self.others_();
        let k = others.find(&Var::P(p)) - 2;
        if k < 0 || k >= HO_LANES.len() as i64 {
            return;
        }
        let ms = self.mark_side();
        let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(ms.z as f64) } else { 1.0 };
        let mut best: Option<PId> = None;
        for j in [k - 1, k + 1] {
            if j < 0 || j >= HO_LANES.len() as i64 || j + 2 >= others.len() as i64 {
                continue;
            }
            let q = others.at(j + 2).p().unwrap();
            if self.pl[q].role != "stack" || self.pepper.has(Key::P(q)) || !self.may_cut_(Some(q)) {
                continue;
            }
            if best.is_none() || signf(HO_LANES[j as usize] - HO_LANES[k as usize]) == open {
                best = Some(q);
            }
        }
        if let Some(b) = best {
            self.pepper.set(Key::P(b), arr![Var::P(p), HO_LANES[k as usize]]);
        }
    }
    pub fn pepper_go_(&mut self, p: Option<PId>, base: Vec3, d: i64) {
        let p = p.unwrap();
        let mate = self.pepper.at(Key::P(p)).arr().at(0).p().unwrap();
        if self.pl[mate].role != "cut"
            || self.holder.is_none()
            || self.play[ix(self.offence, 2)] != "horizontal"
            || self.set_play != ""
        {
            self.pepper.erase(Key::P(p));
            return;
        }
        if self.pl[mate].legs.len() > 1 {
            return;
        }
        let lane = self.pepper.at(Key::P(p)).arr().at(1).f();
        self.pepper.erase(Key::P(p));
        self.pl[p].chain = 0;
        let pz = self.pl[p].pos.z as f64;
        let sd = if absf(lane - pz) > 0.5 { signf(lane - pz) } else { 1.0 };
        self.plan_cut_(Some(p), base, d, true, sd, lane);
        let n = self.stats.get("peppermills", 0).i() + 1;
        self.stats.set("peppermills", n);
    }
    pub fn run_legs_(&mut self, p: Option<PId>, dt: f64) -> bool {
        let p = p.unwrap();
        if self.pl[p].legs.is_empty() {
            return false;
        }
        let legs = self.pl[p].legs.clone();
        let leg = legs.at(0).dict();
        leg.set("t", leg.at("t").f() - dt);
        if leg.get("plant", false).truthy() {
            self.pl[p].goal = self.pl[p].pos;
            self.pl[p].planting = true;
            let v = self.pl[p].vel;
            if Vec3::f32(v.x, 0.0, v.z).length() <= PLANT_SPEED || leg.at("t").f() <= 0.0 {
                legs.pop_front();
            }
            return true;
        }
        if leg.get("bite", false).truthy() {
            let qb = self.cut_defender_(Some(p));
            let fw = Vec3::new(self.dir[ix(self.offence, 2)] as f64, 0.0, 0.0);
            self.pl[p].goal = self.pl[p].pos;
            if qb.is_none()
                || self.pl[qb.unwrap()].vel.dot(-fw) > BITE_SPEED
                || (self.pl[qb.unwrap()].pos.x as f64 - self.pl[p].pos.x as f64) * (self.dir[ix(self.offence, 2)] as f64) < -0.5
            {
                legs.pop_front();
                self.deep_stat_("earned");
            } else if leg.at("t").f() <= 0.0 {
                let under = leg.at("under").v3();
                self.pl[p].legs = arr![dict! {"to" => under, "t" => LEG_MAX}];
                self.deep_stat_("not earned: under");
            }
            return true;
        }
        if leg.get("read", false).truthy() {
            let v = self.pl[p].vel;
            self.pl[p].goal = self.pl[p].pos + Vec3::f32(v.x, 0.0, v.z) * 0.15;
            let next = if legs.len() > 1 { legs.at(1).dict().at("to").v3() } else { self.pl[p].pos };
            let pp = self.pl[p].pos;
            let along = Vec3::new(next.x as f64 - pp.x as f64, 0.0, next.z as f64 - pp.z as f64).normalized();
            let q = self.cut_defender_(Some(p));
            let mut ready = self.holder.is_some() && self.phase == Phase::HOLD && self.windup_left <= 0.0;
            if ready
                && (next.x as f64 - pp.x as f64) * (self.dir[ix(self.offence, 2)] as f64) > DEEP_TIMED
                && self.hold_time < QUICK_LOOK
            {
                ready = false;
                leg.set("t", leg.at("t").f() + dt);
            }
            if (ready && (q.is_none() || self.pl[q.unwrap()].vel.dot(along) < 0.5)) || leg.at("t").f() <= 0.0 {
                legs.pop_front();
            }
            return true;
        }
        let hold = leg.get("hold", 0.0).f();
        if hold > 0.0 {
            leg.set("hold", hold - dt);
            self.pl[p].goal = self.pl[p].pos;
            if leg.at("hold").f() <= 0.0 {
                legs.pop_front();
            }
            return true;
        }
        let to = leg.at("to").v3();
        self.pl[p].goal = to;
        let last = legs.len() == 1;
        self.pl[p].sprint = !last || self.pl[p].pos.distance_to(to) > CUT_SLOW;
        if self.pl[p].pos.distance_to(to) < (if !last { 1.0 } else { 1.5 }) || leg.at("t").f() <= 0.0 {
            if leg.get("fake", false).truthy() {
                let pp = self.pl[p].pos;
                let q = self.nearest_(1 - self.offence, pp, None);
                let shifty = match q {
                    Some(qq) => self.pl[qq].kind == "shifty",
                    None => false,
                };
                self.pl[p].sold = FAKE_BITE * (if shifty { 0.5 } else { 1.0 });
            }
            legs.pop_front();
            if legs.is_empty() {
                self.pl[p].goal = to;
            } else if leg.get("fake", false).truthy() {
                let pp = self.pl[p].pos;
                legs.push_front(dict! {"to" => pp, "plant" => true, "t" => PLANT_MAX});
            }
        }
        true
    }
    pub fn deep_earned_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        if self.defence[ix(1 - self.offence, 2)] != "person" {
            return true;
        }
        let Some(q) = self.cut_defender_(Some(p)) else { return true };
        let d = self.dir[ix(self.offence, 2)] as f64;
        if (self.pl[q].pos.x as f64 - self.pl[p].pos.x as f64) * d < -1.0
            || self.pl[q].pos.distance_to(self.pl[p].pos) > DEEP_ROOM
        {
            return true;
        }
        (self.pl[p].height + self.pl[p].jump_h) - (self.pl[q].height + self.pl[q].jump_h) >= DEEP_SIZE
    }
    pub fn plan_earned_deep_(&mut self, p: Option<PId>, base: Vec3, d: i64, side: f64) {
        let p = p.unwrap();
        self.pl[p].role = "cut".to_string();
        let ct = self.cut_target_(Some(p), base, d, false, side, f64::NAN);
        let under = self.in_field_(ct);
        let ct = self.cut_target_(Some(p), base, d, true, side, f64::NAN);
        let deep = self.in_field_(ct);
        let at = Vec3::f32(self.pl[p].pos.x, 0.0, self.pl[p].pos.z);
        let way = Vec3::new(under.x as f64 - at.x as f64, 0.0, under.z as f64 - at.z as f64);
        let sell = if way.length() > 0.5 {
            self.in_field_(at + way.normalized() * minf(way.length(), EARN_SELL))
        } else {
            at
        };
        self.pl[p].legs = arr![
            dict! {"to" => sell, "fake" => true, "t" => LEG_MAX},
            dict! {"to" => sell, "bite" => true, "under" => under, "t" => BITE_WAIT},
            dict! {"to" => deep, "t" => LEG_MAX}
        ];
        self.pl[p].goal = sell;
        self.pl[p].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
    }
    pub fn deep_stat_(&mut self, k: &str) {
        let ds = self.stats.get("deep_cuts", Dict::new()).dict();
        let n = ds.get(k, 0).i() + 1;
        ds.set(k, n);
        self.stats.set("deep_cuts", ds);
    }
    pub fn cut_defender_(&mut self, p: Option<PId>) -> Option<PId> {
        let p = p.unwrap();
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if self.pl[q].mark == Some(p) && !self.pl[q].benched {
                return Some(q);
            }
        }
        let pp = self.pl[p].pos;
        self.nearest_(1 - self.offence, pp, None)
    }
    pub fn stay_open_(&mut self, p: PId) -> Option<Vec3> {
        if !crate::fixes::cut_stays_open() {
            return None;
        }
        let was = self.staying_open(p);
        let at = self.stay_spot_(p, was);
        if at.is_some() {
            self.stay_open.set(Key::P(p), self.clock);
        } else {
            self.stay_open.erase(Key::P(p));
        }
        at
    }
    pub fn leg_at_defender_(&mut self, p: PId) -> bool {
        let legs = self.pl[p].legs.clone();
        if legs.is_empty() {
            return false;
        }
        let l = legs.at(0).dict();
        if l.get("bite", false).truthy() {
            return false;
        }
        if l.get("plant", false).truthy() {
            return true;
        }
        let wait = l.get("read", false).truthy() || l.get("hold", 0.0).f() > 0.0;
        let to = if wait && legs.len() > 1 { legs.at(1).dict().at("to").v3() } else { l.at("to").v3() };
        let pp = Vec3::new(self.pl[p].pos.x as f64, 0.0, self.pl[p].pos.z as f64);
        let Some(c) = self.nearest_(1 - self.offence, pp, None) else { return false };
        let cp = Vec3::new(self.pl[c].pos.x as f64, 0.0, self.pl[c].pos.z as f64);
        let w = Vec3::new(to.x as f64, 0.0, to.z as f64) - pp;
        let u = cp - pp;
        w.length() > 0.5 && u.length() > 0.01 && w.normalized().dot(u.normalized()) > 0.3
    }
    pub fn staying_open(&self, p: PId) -> bool {
        self.stay_open.has(Key::P(p)) && self.clock - self.stay_open.at(Key::P(p)).f() <= 0.05
    }
    fn stay_spot_(&mut self, p: PId, was: bool) -> Option<Vec3> {
        let h = self.holder?;
        let off = self.offence;
        if self.phase != Phase::HOLD || Some(p) == self.holder || self.pl[p].team != off || self.defence[ix(1 - off, 2)] != "person" {
            return None;
        }
        let df = self.dir[ix(off, 2)] as f64;
        let flat = |v: Vec3| Vec3::new(v.x as f64, 0.0, v.z as f64);
        let pp = flat(self.pl[p].pos);
        let hp = flat(self.pl[h].pos);
        let mut cp = Vec3::ZERO;
        let mut sep = 1e9;
        for &q in &self.teams[ix(1 - off, 2)] {
            if self.pl[q].benched || self.pl[q].role == "mark" {
                continue;
            }
            let dq = flat(self.pl[q].pos).distance_to(pp);
            if dq < sep {
                sep = dq;
                cp = flat(self.pl[q].pos);
            }
        }
        if sep < (if was { STAY_KEEP } else { STAY_SEP }) {
            return None;
        }
        if (pp.x as f64 - hp.x as f64) * df < 0.0 || pp.distance_to(hp) > STAY_REACH + (if was { 2.0 } else { 0.0 }) {
            return None;
        }
        let away = if sep < 1e8 && sep > 0.01 { (pp - cp) / sep } else { Vec3::new(df, 0.0, 0.0) };
        let v = flat(self.pl[p].vel);
        let mut way = if v.length() > 1.5 { v.normalized() } else { away };
        if way.dot(-away) > 0.3 {
            way = away;
        }
        let (lx, lz) = (field::pitch_l() - STAY_EDGE, field::pitch_w() - STAY_EDGE);
        if absf(pp.x as f64) > lx + STAY_EDGE - 1.0 || absf(pp.z as f64) > lz + STAY_EDGE - 1.0 {
            return None;
        }
        let lane_needed = !was || sep < STAY_SEP + 1.0;
        for a in [0.0, STAY_BEND, -STAY_BEND, 2.0 * STAY_BEND, -2.0 * STAY_BEND] {
            let (c, s) = (a.cos(), a.sin());
            let w = Vec3::new(way.x as f64 * c - way.z as f64 * s, 0.0, way.x as f64 * s + way.z as f64 * c);
            if w.dot(-away) > 0.3 {
                continue;
            }
            let e = self.stay_end_(pp, hp, w, v, away, df, lx, lz);
            if cp.distance_to(e) - pp.distance_to(e) < STAY_BEAT {
                continue;
            }
            if lane_needed && !self.lane_open(hp, e, STAY_WINDUP, false) {
                continue;
            }
            return Some(e);
        }
        None
    }
    fn stay_end_(&self, pp: Vec3, hp: Vec3, w: Vec3, v: Vec3, away: Vec3, df: f64, lx: f64, lz: f64) -> Vec3 {
        let ahead = pp + w * STAY_AHEAD;
        let (mut wx, mut wz) = (w.x as f64, w.z as f64);
        if absf(ahead.x as f64) > lx && wx * (pp.x as f64) > 0.0 {
            wx = if absf(pp.x as f64) > lx - STAY_EDGE && (v.x as f64) * (pp.x as f64) > 0.0 { -0.5 * signf(pp.x as f64) } else { 0.0 };
        }
        if absf(ahead.z as f64) > lz && wz * (pp.z as f64) > 0.0 {
            wz = if absf(pp.z as f64) > lz - STAY_EDGE && (v.z as f64) * (pp.z as f64) > 0.0 { -0.5 * signf(pp.z as f64) } else { 0.0 };
        }
        let bent = Vec3::new(wx, 0.0, wz);
        let w = if bent.length() > 0.2 { bent.normalized() } else { Vec3::ZERO };
        let mut e = pp + w * STAY_AHEAD;
        e = Vec3::new(clampf(e.x as f64, -lx, lx), 0.0, clampf(e.z as f64, -lz, lz));
        if (e.x as f64 - hp.x as f64) * df < 2.0 {
            e = Vec3::new(hp.x as f64 + 2.0 * df, 0.0, e.z as f64);
        }
        let out = e - hp;
        let n = out.length();
        if n > STAY_REACH {
            e = hp + out * (STAY_REACH / n);
        } else if n < STAY_NEAR && n > 0.01 {
            e = hp + out * (STAY_NEAR / n);
        }
        if (e - pp).dot(-away) > 0.5 {
            e = pp;
        }
        e
    }
    pub fn call_cut(&mut self, p: Option<PId>) -> bool {
        let Some(p) = p else { return false };
        if self.pl[p].team != self.offence
            || Some(p) == self.holder
            || self.pl[p].benched
            || self.holder.is_none()
            || self.phase != Phase::HOLD
        {
            return false;
        }
        if self.practice == "throw" || self.practice == "defence_drill" {
            if !self.tp_cut.is_empty() && self.tp_cut.at("stage").eq_gd(&Var::from("set")) {
                self.tp_cut.set("stage", "jab");
                self.tp_cut.set("t", CUT_JAB);
            }
            return true;
        }
        if self.is_cutting(Some(p)) || self.pl[p].role.starts_with("set_") {
            return false;
        }
        let d = self.dir[ix(self.offence, 2)];
        let pp = self.pl[p].pos;
        let q = self.nearest_(1 - self.offence, pp, None);
        let deep = match q {
            None => true,
            Some(qq) => ((self.pl[qq].pos.x as f64 - pp.x as f64) * (d as f64)) < 0.0,
        };
        let h = self.holder.unwrap();
        let ms = self.mark_side();
        let open = if absf(self.mark_side().z as f64) > 0.1 {
            -signf(ms.z as f64)
        } else if self.pl[p].pos.z < self.pl[h].pos.z {
            1.0
        } else {
            -1.0
        };
        self.pl[p].chain = 0;
        let hp = self.pl[h].pos;
        self.plan_cut_(Some(p), hp, d, deep, open, f64::NAN);
        self.pl[p].cut_n += 1;
        self.pl[p].was_cutting = true;
        true
    }
    pub fn may_cut_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        if self.set_play != "" || self.pl[p].benched {
            return false;
        }
        let k = self.others_().find(&Var::P(p));
        match self.play[ix(self.offence, 2)].clone().as_str() {
            "iso" | "side" => {
                return k == self.others_().len() as i64 - 1;
            }
            "horizontal" => {
                return k >= 2;
            }
            _ => {}
        }
        k != 0
    }
    pub fn others_(&mut self) -> Arr {
        let others = Arr::new();
        for &q in &self.teams[ix(self.offence, 2)] {
            if Some(q) != self.holder && !(self.pl[q].benched && self.pickup) {
                others.push(Var::P(q));
            }
        }
        if self.pk_mix_on() {
            let mut v: Vec<PId> = others.items().iter().map(|x| x.p().unwrap()).collect();
            v.sort_by_key(|&q| self.pk_rank_of(q));
            return Arr::from_vec(v.into_iter().map(Var::P).collect());
        }
        others
    }
    pub fn stack_spot_(&mut self, p: Option<PId>, base: Vec3, d: i64) -> Vec3 {
        let p = p.unwrap();
        let df = d as f64;
        let others = self.others_();
        let k = others.find(&Var::P(p));
        let on = others.len() as i64;
        let red = field::pitch_goal() - base.x as f64 * df < RED_ZONE;
        let play = self.play[ix(self.offence, 2)].clone();
        let bx = base.x as f64;
        let bz = base.z as f64;
        let (pl_, pw) = (field::pitch_l(), field::pitch_w());
        if play == "horizontal" && on >= 6 && red && k >= 2 && k - 2 < HO_LANES.len() as i64 {
            let gx = maxf(field::pitch_goal() + 1.0, bx * df + 6.0);
            return Vec3::new(clampf(df * gx, -pl_ + 2.0, pl_ - 2.0), 0.0, HO_LANES[(k - 2) as usize]);
        }
        if play == "side" && on >= 2 && k >= 1 {
            let ms = self.mark_side();
            let sd = if absf(bz) > ZONE_MIDDLE {
                signf(bz)
            } else {
                signf(if absf(self.mark_side().z as f64) > 0.1 { ms.z as f64 } else { 1.0 })
            };
            if k == on - 1 {
                return self.in_field_(Vec3::new(bx + df * 10.0, 0.0, -sd * 4.0));
            }
            let room3 = (pl_ - 2.0) - bx * df;
            let gap3 = clampf((room3 - 4.0) / maxi(on - 2, 1) as f64, 1.8, 3.5);
            return self.in_field_(Vec3::new(bx + df * (4.0 + gap3 * (k - 1) as f64), 0.0, sd * (pw - SIDE_IN)));
        }
        if play == "horizontal" && on >= 6 {
            if k <= 1 {
                let s1 = if absf(bz) > ZONE_MIDDLE { -signf(bz) } else if k == 0 { 1.0 } else { -1.0 };
                let mut zz = bz + (if k == 0 { s1 * HO_HANDLER } else { -s1 * HO_HANDLER });
                if absf(zz) > pw - 2.0 {
                    zz = bz + s1 * 2.0 * HO_HANDLER;
                }
                return Vec3::new(
                    clampf(bx - df * 1.0, -pl_ + 1.0, pl_ - 1.0),
                    0.0,
                    clampf(zz, -pw + 2.0, pw - 2.0),
                );
            }
            let lane = clampf(
                HO_LANES[mini(k - 2, HO_LANES.len() as i64 - 1) as usize] + bz * HO_FOLLOW,
                -pw + 2.0,
                pw - 2.0,
            );
            let hx = clampf(
                bx + df * (HO_DEPTH + 4.0 * maxi(k - 1 - HO_LANES.len() as i64, 0) as f64),
                -pl_ + 2.0,
                pl_ - 2.0,
            );
            return Vec3::new(hx, 0.0, lane);
        }
        if k == 0 {
            return self.dump_spot_(base, d);
        }
        if play == "iso" {
            let ms_ = self.mark_side();
            let ms = if absf(self.mark_side().z as f64) > 0.1 { signf(ms_.z as f64) } else { 1.0 };
            if k == on - 1 {
                return Vec3::new(
                    clampf(bx + df * 14.0, -pl_ + 2.0, pl_ - 2.0),
                    0.0,
                    clampf(bz - ms * 6.0, -pw + 2.0, pw - 2.0),
                );
            }
            let room2 = (pl_ - 2.0) - bx * df;
            let x2 = clampf(
                bx + df * (clampf(room2 * 0.25, 3.0, 8.0) + 3.0 * (k - 1) as f64),
                -pl_ + 1.0,
                pl_ - 1.0,
            );
            return Vec3::new(x2, 0.0, clampf(bz + ms * ISO_CLEAR, -pw + 1.5, pw - 1.5));
        }
        let room = (pl_ - 2.0) - bx * df;
        let start = minf(
            clampf(room * 0.25, STACK_OFF[0], STACK_OFF[1]),
            maxf(3.0, room - STACK_SQUEEZE * (maxi(on - 2, 0) as f64) - 1.0),
        );
        let gap = clampf(
            (room - start) / (maxi(on - 1, 1) as f64),
            if start < STACK_OFF[0] { STACK_SQUEEZE } else { STACK_GAP[0] },
            STACK_GAP[1],
        );
        let x = clampf(bx + df * (start + gap * (k - 1) as f64), -pl_ + 1.0, pl_ - 1.0);
        let ms_ = self.mark_side();
        let brk = if absf(self.mark_side().z as f64) > 0.1 { signf(ms_.z as f64) } else { 0.0 };
        Vec3::new(x, 0.0, clampf(bz + brk * STACK_BREAK, -pw + STACK_IN, pw - STACK_IN))
    }
    pub fn dump_spot_(&mut self, base: Vec3, d: i64) -> Vec3 {
        let df = d as f64;
        let bz = base.z as f64;
        let (pl_, pw) = (field::pitch_l(), field::pitch_w());
        let mut x = base.x as f64 - df * DUMP_BACK;
        if x * df < -field::pitch_goal() + 1.0 {
            x = df * (-field::pitch_goal() + 1.0);
        }
        let ms = self.mark_side();
        let sd = if absf(bz) > ZONE_MIDDLE {
            -signf(bz)
        } else if absf(self.mark_side().z as f64) > 0.1 {
            signf(ms.z as f64)
        } else {
            1.0
        };
        Vec3::new(clampf(x, -pl_ + 1.0, pl_ - 1.0), 0.0, clampf(bz + sd * DUMP_SIDE, -pw + 1.5, pw - 1.5))
    }
    pub fn cutters_(&mut self) -> i64 {
        let mut n = 0;
        for &q in &self.teams[ix(self.offence, 2)] {
            if self.pl[q].role == "cut" && !(self.cont_cuts && (Some(q) == self.cont_was || Some(q) == self.cont_go_was)) {
                n += 1;
            }
        }
        n
    }
    pub fn nearest_(&mut self, t: i64, spot: Vec3, skip: Option<PId>) -> Option<PId> {
        let mut best: Option<PId> = None;
        let mut bd = 1e9;
        for &p in &self.teams[ix(t, 2)] {
            if Some(p) == skip || self.pl[p].benched {
                continue;
            }
            let dd = self.pl[p].pos.distance_to(Vec3::f32(spot.x, 0.0, spot.z));
            if dd < bd {
                bd = dd;
                best = Some(p);
            }
        }
        best
    }
    pub fn near_any_(&mut self, t: i64, spot: Vec3, r: f64) -> bool {
        for &p in &self.teams[ix(t, 2)] {
            if self.pl[p].pos.distance_to(spot) < r {
                return true;
            }
        }
        false
    }

    fn p6_tn(&self, k: &str) -> f64 {
        self.tune.at(k).f()
    }
}

fn p6_key_str(k: &Key) -> String {
    match k {
        Key::S(s) => s.to_string(),
        other => panic!("string key expected, got {other:?}"),
    }
}
