// SPDX-License-Identifier: MPL-2.0
#![allow(unused_variables, unused_mut, non_snake_case, clippy::too_many_arguments)]

use super::*;
use crate::var::Key;

impl Match {

    pub fn half_at(&mut self) -> i64 {
        (self.game_to() as f64 / 2.0).ceil() as i64
    }
    pub fn start_point(&mut self, puller: i64) {
        if self.score[0] == 0 && self.score[1] == 0 {
            self.half_done = false;
            self.first_puller = puller;
            self.first_dirs = arr![self.dir[0], self.dir[1]];
        }
        self.human_kept = false;
        self.from_pull = false;
        self.ez_line = None;
        self.ez_carry = None;
        self.dive_end_();
        if self.pull_task >= 0 {
            self.pull_task = -1;
        }
        self.pull_job = Dict::new();
        self.pull_preview_drop_();
        self.calls_over_();
        self.offence = 1 - puller;
        self.point_pull = puller;
        self.refresh_seats();
        for t in 0..2i64 {
            if self.own_on() && self.is_human(t) && !self.multi() {
                self.own_slot_ident_(t);
                if self.own_line != "both" {
                    let tn = self.names[t as usize].clone();
                    let ln = if self.own_line == "o" { "O" } else { "D" };
                    if self.own_plays(t) {
                        self.say(&format!("{}: you play this point (your {} line)", tn, ln));
                    } else {
                        self.say(&format!("{}: your {} line rests this point", tn, ln));
                    }
                }
            }
        }
        for t in 0..2usize {
            let mut team_self = 0.0;
            for &q in self.teams[t].clone().iter() {
                team_self += self.pl[q].inner.as_ref().unwrap().borrow().self_energy / PLAYERS as f64;
            }
            for &q in self.teams[t].clone().iter() {
                let inn = self.pl[q].inner.clone().unwrap();
                inn.borrow_mut().huddle(team_self);
                inn.borrow_mut().new_point();
            }
        }
        for t in 0..2usize {
            if self.defence_call[t] != "" {
                self.defence[t] = self.defence_call[t].clone();
                self.defence_call[t] = "".to_string();
            }
        }
        if self.practice == "" {
            let rt = 1 - puller;
            if !self.is_human(rt) {
                let n = self.o_points.at(rt).i() + 1;
                self.o_points.set(rt, n);
                let kind = if self.o_points.at(rt).i() % 2 == 0 { "horizontal" } else { "vertical" };
                self.call_play(rt, kind);
            }
        }
        if self.pickup && self.practice == "" {
            self.pickup_tactics_();
        }
        self.ai_poach_();
        self.holder = None;
        self.receiver = None;
        self.thrower = None;
        self.is_pull = false;
        self.rolling = false;
        self.windup_by = None;
        self.highlights = Arr::new();
        self.point_start = self.clock;
        self.point_throws = self.stats.at("throws").i();
        self.point_turnovers = self.stats.at("turnovers").i();
        for t in 0..2usize {
            let x = -field::pitch_goal() * self.dir[t] as f64;
            let mut on_n: i64 = 0;
            for &q in self.teams[t].clone().iter() {
                on_n += if self.pl[q].benched && self.pickup { 0 } else { 1 };
            }
            let mut on_k: i64 = 0;
            for i in 0..PLAYERS {
                let p = self.teams[t][i as usize];
                if self.pl[p].benched && self.pickup {
                    continue;
                }
                self.pl[p].pos = Vec3::new(x, 0.0, -15.0 + 5.0 * i as f64);
                if field::small_pitch() {
                    let gap = minf(5.0, (2.0 * field::pitch_w() - 3.0) / maxf((on_n - 1) as f64, 1.0));
                    self.pl[p].pos.z = ((on_k as f64 - (on_n - 1) as f64 * 0.5) * gap) as f32;
                }
                on_k += 1;
                if t as i64 == puller {
                    let back = if i == 3 { PULL_BEHIND + self.runup_() } else { LINE_BACK };
                    self.pl[p].pos.x = (self.pl[p].pos.x as f64 - self.dir[t] as f64 * back) as f32;
                }
                self.pl[p].vel = Vec3::ZERO;
                self.pl[p].goal = self.pl[p].pos;
                self.pl[p].role = "line".to_string();
                self.pl[p].steer = Vec3::ZERO;
                self.pl[p].energy = 1.0;
                self.pl[p].legs = Arr::new();
            }
        }
        for t in 0..2usize {
            for i in 0..PLAYERS as usize {
                let a = self.teams[t][i];
                let b = self.teams[1 - t][i];
                self.pl[a].mark = Some(b);
                self.pl[a].zone_role = ZONE_ROLES[i].to_string();
            }
            if self.pickup {
                self.pickup_zone_roles_(t as i64);
            }
        }
        self.pk_line_up_();
        let pu = self.teams[puller as usize][3];
        self.disc = State::new(self.pl[pu].pos + Vec3::new(0.0, 1.0, 0.0), Vec3::ZERO, Vec3::UP);
        self.set_phase(Phase::LINE_UP);
        self.three_cut.clear();
        self.choose_pull_();
        if self.pull_stands() {
            let pf = self.pull_from();
            self.pl[pu].pos = pf;
            self.pl[pu].goal = self.pl[pu].pos;
        }
        self.pick_human_();
        self.callable = Dict::new();
        self.call = Dict::new();
        self.pull_aiming = false;
        self.pull_spot = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        self.pull_aimed = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        self.huddle_open = self.huddles && self.human_team >= 0 && self.practice == "";
        self.huddle_in = vec![false, false];
        if self.pickup && self.human_team >= 0 {
            self.pickup_tip = self.pickup_tip_(puller);
            self._pk_last = self.stats.duplicate(false);
        }
        self.breath_time = 0.0;
        self.breaths_done = 0;
        let msg = format!(
            "{} pull to {}.  {} {}, {} {}",
            self.names[puller as usize],
            self.names[self.offence as usize],
            self.names[0],
            self.score[0],
            self.names[1],
            self.score[1]
        );
        self.say(&msg);
        if self.adapt_d {
            for t in 0..2 {
                self.adapt_zone_call_(t);
                self.adapt_matchups_(t);
            }
        }
    }
    pub fn set_phase(&mut self, p: i64) {
        self.phase = p;
        self.phase_time = 0.0;
        if p == Phase::GOAL && !self.practice.is_empty() {
            self.practice_stop_();
        }
        if p != Phase::HOLD {
            self.clear_preview();
            self.pending = None;
            self.pending_to = None;
            self.windup_left = 0.0;
        }
    }
    pub fn pick_human_(&mut self) {
        if self.human_team < 0 {
            self.human = None;
            return;
        }
        if let Some(h) = self.human {
            self.pl[h].steer = Vec3::ZERO;
        }
        if self.multi() {
            let sp = if self.cur_seat >= 0 { self.seat_player(self.cur_seat) } else { None };
            self.human = if self.cur_seat >= 0 && sp.is_some() && self.pl[sp.unwrap()].team != self.offence {
                sp
            } else {
                self.step_human_()
            };
            return;
        }
        if self.own_on() {
            let dt_h = self.d_human();
            self.human = if dt_h >= 0 { self.own_of(dt_h) } else { None };
            return;
        }
        let ht = self.d_human();
        if ht < 0 {
            self.human_kept = false;
        } else if self.human_kept
            && self.human.is_some()
            && self.pl[self.human.unwrap()].team == ht
            && !self.pl[self.human.unwrap()].benched
        {
            return;
        }
        self.human = None;
        if ht < 0 {
            return;
        }
        if self.phase == Phase::LINE_UP && self.pulling_team() == ht {
            self.human = Some(self.teams[ht as usize][3]);
            return;
        }
        if let Some(h) = self.holder {
            if self.pl[h].team == self.offence {
                self.human = self.marker_();
                if self.human.is_some() {
                    return;
                }
            }
        }
        let mut best = 1e9;
        let at = Vec3::new(self.disc.pos.x as f64, 0.0, self.disc.pos.z as f64);
        for p in self.teams[ht as usize].clone() {
            if self.pl[p].benched {
                continue;
            }
            let d = self.pl[p].pos.distance_to(at);
            if d < best {
                best = d;
                self.human = Some(p);
            }
        }
    }
    pub fn switch_human(&mut self) {
        self.pick_human_();
    }
    pub fn tab_switch(&mut self) {
        if self.multi() {
            self.seat_switch(self.cur_seat, 1);
            return;
        }
        let t = self.acting_team();
        if t >= 0 && self.offence == t && !self.own_on() && self.cutter_seat.is_none() {
            self.cycle_chosen(t);
            return;
        }
        if t >= 0 && self.offence != t && !self.own_on() {
            let mut mates: Vec<PId> = Vec::new();
            for &q in self.teams[t as usize].iter() {
                if !self.pl[q].benched {
                    mates.push(q);
                }
            }
            if !mates.is_empty() {
                let i = mates.iter().position(|&q| Some(q) == self.human).map_or(-1, |k| k as i64);
                let nxt = mates[((i + 1) % mates.len() as i64) as usize];
                self.switch_to(Some(nxt));
                return;
            }
        }
        self.pick_human_();
    }
    pub fn step(&mut self, dt: f64) {
        if self.multi() && self.cur_seat < 0 {
            self.human = self.step_human_();
        }
        if self.hlog_open.get("released", false).truthy()
            && self.phase == Phase::HOLD
            && self.holder.is_some()
            && self.pl[self.holder.unwrap()].team == self.hlog_open.at("team").i()
        {
            let h = self.holder.unwrap();
            let by = self.hlog_open.get("by", Var::Nil);
            let why = if !by.eq_gd(&Var::P(h)) { "caught" } else { "back to the thrower" };
            self.hlog_close_(why);
        }
        if self.pr_wait_start && !self.ttb {
            return;
        }
        if self.phase == Phase::OVER {
            if self.pickup && self.spirit_open {
                self.spirit_walk_(dt);
            }
            return;
        }
        self.clock += dt;
        {
            let who = if self.holder.is_some() {
                self.holder
            } else if self.phase == Phase::LINE_UP {
                Some(self.teams[self.pulling_team() as usize][3])
            } else {
                None
            };
            crate::throw_solver::for_thrower(who.map(|w| &self.pl[w]), self.practice == "throw");
        }
        self.calls_step_();
        if !self.call.is_empty() {
            return;
        }
        if !self.flip.is_empty() && self.flip.at("open").truthy() {
            return;
        }
        if self.huddle_open {
            return;
        }
        if self.practice != "" {
            self.session_time += dt / maxf(self.time_scale(), 0.05);
            let nm = self.session_name();
            self.session_rec.set(nm, dict! {"points" => self.pr_score.at("hits"), "time" => self.session_time});
        }
        if self.practice == "throw" {
            self.tp_walls_(dt);
        }
        if self.wind_base != Vec3::ZERO && !self.wind_still {
            let g = 1.0
                + self.gust
                    * (0.6 * (self.clock * 0.53).sin() + 0.4 * (self.clock * 1.71 + 1.3).sin());
            let turn = 0.15 * (self.clock * 0.31).sin()
                + GUST_TURN
                    * maxf(self.gust - GUST, 0.0)
                    * (0.6 * (self.clock * 0.47 + 0.7).sin() + 0.4 * (self.clock * 1.13 + 2.1).sin());
            self.wind = self.wind_base.rotated(Vec3::UP, turn) * g;
        }
        {
            let wb = self.wind_base;
            crate::throw_solver::set(|s| {
                s.wind = wb;
                s.wind_tilt = wb;
            });
        }
        for t in 0..2i64 {
            let v = maxf(0.0, self.strike_left.at(t).f() - dt);
            self.strike_left.set(t, v);
        }
        if self.pick_left > 0.0 && self.pick_left - dt <= 0.0 && self.stall_called >= 6 {
            self.stall_called = 5;
            self.stall = 5.0;
        }
        self.pick_left = maxf(0.0, self.pick_left - dt);
        self.pk_mix_step_(dt);
        if self.phase == Phase::HOLD && self.practice != "throw" {
            self.ai_mark_pose_(dt);
            self.help_calls_(dt);
        }
        self.guess_lock = maxf(0.0, self.guess_lock - dt);
        self.air_left = maxf(0.0, self.air_left - dt);
        if self.air_left <= 0.0 {
            self.air_by = None;
        }
        let mp = self.moment_pressure();
        for t in 0..2usize {
            let team = self.teams[t].clone();
            for &q in team.iter() {
                let own = if Some(q) == self.holder {
                    STALL_PRESSURE * maxf(self.stall - STALL_FELT, 0.0) / (10.0 - STALL_FELT)
                } else {
                    0.0
                };
                let mut calm = 0.0;
                for &o in team.iter() {
                    let (nerves, se) = {
                        let oi = self.pl[o].inner.as_ref().unwrap().borrow();
                        (oi.nerves, oi.self_energy)
                    };
                    if o != q && nerves < 0.2 && self.pl[o].pos.distance_to(self.pl[q].pos) < crate::inner::CALM_NEAR {
                        calm = maxf(calm, se);
                    }
                }
                let inn = self.pl[q].inner.clone().unwrap();
                inn.borrow_mut().calm_near = calm;
                inn.borrow_mut().update(dt, clampf(mp + own, 0.0, 1.0));
            }
        }
        self.phase_time += dt;
        if self.ai_task >= 0
            && (self.phase != Phase::HOLD
                || !self.ai_plan.get("holder", Var::Nil).eq_gd(&Var::from(self.holder)))
        {
            self.ai_task = -1;
            self.ai_plan = Dict::new();
        }
        if self.set_left > 0.0 {
            self.set_left -= dt;
            if self.set_left <= 0.0 {
                self.set_play = "".to_string();
            }
        }
        let ph = self.phase;
        if ph == Phase::LINE_UP {
            if self.pull_aiming {
                self.phase_time = 0.0;
                self.pull_preview_step_();
                self.move_players_(dt);
                return;
            }
            self.pull_runup_(dt);
            if self.windup_by.is_none() && self.phase_time > PULL_AT - self.pull_windup() {
                self.windup_by = Some(self.teams[self.pulling_team() as usize][3]);
                self.windup_kind = self.pull_kind.clone();
                self.windups += 1;
            }
            if self.async_ai && self.pull_job.is_empty() {
                let from = self.pull_from();
                let target = self.pull_target_now_();
                self.pull_job = dict! {"from" => from, "target" => target, "kind" => self.pull_kind.clone(), "opts" => self.pull_opts.clone()};
                let job = self.pull_job.clone();
                self.pull_solve_(job);
                self.pull_task = -1;
            }
            if self.phase_time > PULL_AT {
                if self.pull_task >= 0 {
                    self.pull_task = -1;
                }
                self.throw_pull_();
            }
        } else if ph == Phase::FLIGHT || ph == Phase::PULL {
            self.fly_(dt);
        } else if ph == Phase::PICKUP {
            self.pickup_(dt);
        } else if ph == Phase::DEAD {
            self.dead_step_(dt);
            return;
        } else if ph == Phase::HOLD {
            self.hold_(dt);
        } else if ph == Phase::GOAL {
            if self.practice == "throw" {
                if let Some(h) = self.holder {
                    self.disc.pos = self.pl[h].pos + Vec3::new(0.0, 1.0, 0.0);
                } else if !self.tp_in && self.disc.pos.y > 0.0 {
                    self.disc.vel += crate::disc_flight::G * dt;
                    self.disc.pos += self.disc.vel * dt;
                    self.disc.pos.y = maxf(self.disc.pos.y as f64, 0.0) as f32;
                }
                if (self.phase_time > TP_WAIT && !self.pr_hold) || self.pr_go {
                    self.practice_reset();
                    return;
                }
            }
            if self.practice != ""
                && ((!self.pr_hold
                    && self.phase_time
                        > (if self.practice == "defence_drill" || self.practice == "mark_drill" {
                            maxf(TP_WAIT, PR_PAUSE * 0.8)
                        } else {
                            PR_PAUSE
                        }))
                    || self.pr_go)
            {
                self.practice_reset();
                self.reset_stop_();
                return;
            }
            if self.phase_time > GOAL_PAUSE && self.practice == "" {
                let gt = self.game_to();
                if self.score[0] >= gt || self.score[1] >= gt {
                    self.set_phase(Phase::OVER);
                    let w: usize = if self.score[0] > self.score[1] { 0 } else { 1 };
                    let msg = format!("{} win {}-{}", self.names[w], self.score[w], self.score[1 - w]);
                    self.say(&msg);
                    if self.pickup {
                        self.spirit_start_();
                    }
                    return;
                }
                if self.pickup {
                    self.pickup_rotate_();
                }
                if !self.half_done && maxi(self.score[0], self.score[1]) >= self.half_at() {
                    self.half_done = true;
                    let msg = format!("Half time: {}-{}", self.score[0], self.score[1]);
                    self.say(&msg);
                    self.dir[0] = -self.first_dirs.at(0).i();
                    self.dir[1] = -self.first_dirs.at(1).i();
                    self.start_point(1 - self.first_puller);
                    return;
                }
                self.dir[0] = -self.dir[0];
                self.dir[1] = -self.dir[1];
                self.start_point(self.offence);
                return;
            }
        }
        self.move_players_(dt);
        self.give_way_(dt);
    }

    pub fn fake_gap(&mut self, u: f64) -> f64 {
        maxf(FAKE_GAP_MIN, -(maxf(1.0 - u, 1e-4)).ln() * FAKE_GAP_MEAN)
    }
    pub fn fake_lane_open_(&mut self, to: Vec3) -> bool {
        let h = self.holder.unwrap();
        let hpos = self.pl[h].pos;
        let lane = Vec3::new(to.x as f64 - hpos.x as f64, 0.0, to.z as f64 - hpos.z as f64);
        if lane.length() < 3.0 {
            return false;
        }
        let m = self.marker_();
        if let Some(m) = m {
            let mp = self.pl[m].pos;
            let at_m = Vec3::new(mp.x as f64 - hpos.x as f64, 0.0, mp.z as f64 - hpos.z as f64);
            if at_m.length() > 0.2 && lane.normalized().dot(at_m.normalized()) > FAKE_SIGHT {
                return false;
            }
        }
        if self.defence[(1 - self.offence) as usize] == "zone" {
            for q in self.teams[(1 - self.offence) as usize].clone() {
                if self.pl[q].zone_role == "cup" && Some(q) != m && !self.pl[q].benched {
                    let qp = self.pl[q].pos;
                    let t = clampf((qp - hpos).dot(lane.normalized()), 0.0, lane.length());
                    let near = hpos + lane.normalized() * t;
                    if Vec2::new(qp.x as f64 - near.x as f64, qp.z as f64 - near.z as f64).length() < FAKE_CUP {
                        return false;
                    }
                }
            }
        }
        true
    }
    pub fn fake_pick_(&mut self, what: &str, side: f64) {
        let h = match self.holder {
            Some(h) => h,
            None => return,
        };
        let hpos = self.pl[h].pos;
        let d: i64 = self.dir[self.offence as usize];
        let fwd = Vec3::new(d as f64, 0.0, 0.0);
        let right = fwd.cross(Vec3::UP);
        let mut kind = String::new();
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut at = inf;
        let mut to: Option<PId> = None;
        match what {
            "huck" => {
                let sv = if side != 0.0 { side } else { 1.0 };
                at = hpos + fwd * 32.0 + right * sv * 5.0;
            }
            "over" => {
                let zz = if hpos.z != 0.0 { hpos.z as f64 } else { 1.0 };
                at = hpos + fwd * 12.0 - right * signf(zz) * 10.0;
                kind = "hammer".to_string();
            }
            "dump" => {
                at = self.dump_spot_(hpos, d);
            }
            _ => {}
        }
        if at == inf {
            let mut best_s = -1e9;
            let mut mates: Vec<PId> = if let Some(pt) = self.prompt_to { vec![pt] } else { vec![] };
            for q in self.teams[self.offence as usize].clone() {
                if Some(q) != self.holder && !self.pl[q].benched && !mates.contains(&q) {
                    mates.push(q);
                }
            }
            for q in mates {
                if Some(q) == self.holder || self.pl[q].benched {
                    continue;
                }
                let qp = self.pl[q].pos;
                let qv = self.pl[q].vel;
                let spot = qp + Vec3::new(qv.x as f64, 0.0, qv.z as f64) * FAKE_LEAD;
                let off = spot - hpos;
                if side != 0.0 && signf(off.dot(right)) != signf(side) {
                    continue;
                }
                if off.length() > 35.0 || !self.fake_lane_open_(spot) {
                    continue;
                }
                let sc = qv.length() - 0.05 * off.length() + (if Some(q) == self.prompt_to { 5.0 } else { 0.0 });
                if sc > best_s {
                    best_s = sc;
                    to = Some(q);
                    at = spot;
                }
            }
        }
        if at == inf {
            let mut sd = if side != 0.0 {
                side
            } else if self.body_rng.randf() < 0.5 {
                1.0
            } else {
                -1.0
            };
            for _k in 0..2 {
                let r1 = self.body_rng.randf_range(FAKE_IMAGINED[0] * 0.7, FAKE_IMAGINED[0]);
                let r2 = self.body_rng.randf_range(FAKE_IMAGINED[1] * 0.5, FAKE_IMAGINED[1]);
                let tries = hpos + right * sd * r1 + fwd * r2;
                at = tries;
                if self.fake_lane_open_(tries) {
                    break;
                }
                sd = -sd;
            }
        }
        at.x = clampf(at.x as f64, -field::pitch_l(), field::pitch_l()) as f32;
        at.z = clampf(at.z as f64, -field::pitch_w(), field::pitch_w()) as f32;
        if kind == "" {
            kind = self.side_throw(at);
        }
        if self.fake_low && (kind == "backhand" || kind == "forehand") {
            kind = format!("low_{}", kind);
        }
        self.fake_to = to;
        self.fake_at = at;
        self.fake_throw_kind = kind.clone();
        self.fake_heading = Vec3::new(at.x as f64 - hpos.x as f64, 0.0, at.z as f64 - hpos.z as f64).normalized();
        self.fake_release = crate::throw_solver::release_point(hpos, self.fake_heading, &kind, -1.0);
        let ks: f64 = match crate::throw_solver::kinds(&kind) {
            Some(row) => row[4] * self.pl[h].hand(),
            None => 0.0,
        };
        if (what == "pivot" || what == "the other way") && ks != 0.0 {
            self.fake_side = signf(ks);
        }
    }
    pub fn fake_prompted_(&mut self, dt: f64) -> bool {
        for q in self.teams[self.offence as usize].clone() {
            if Some(q) == self.holder || self.pl[q].benched {
                continue;
            }
            let cn = self.pl[q].cut_n;
            let was: i64 = self._cut_seen.get(Key::P(q), cn).i();
            self._cut_seen.set(Key::P(q), cn);
            if cn != was && self.prompt_to.is_none() && self.body_rng.randf() < FAKE_PROMPT {
                self.prompt_to = Some(q);
                self.prompt_in = self.body_rng.randf_range(FAKE_PROMPT_DELAY[0], FAKE_PROMPT_DELAY[1]);
            }
        }
        if self.prompt_to.is_none() {
            return false;
        }
        self.prompt_in -= dt;
        self.prompt_in <= 0.0
    }

    pub fn user_fake_throw(&mut self, kind: &str, low: bool) -> bool {
        if self.phase != Phase::HOLD
            || self.offence != self.acting_team()
            || self.holder.is_none()
            || self.windup_left > 0.0
            || self.faking > 0.0
            || self.ai_holds()
        {
            return false;
        }
        let h = self.holder.unwrap();
        let d: i64 = self.dir[self.offence as usize];
        let right = Vec3::new(d as f64, 0.0, 0.0).cross(Vec3::UP);
        match kind {
            "forehand" => {
                let hd = self.pl[h].hand();
                self.fake_("pivot", hd, low);
            }
            "backhand" => {
                let hd = self.pl[h].hand();
                self.fake_("pivot", -hd, low);
            }
            "hammer" => {
                self.fake_("over", 0.0, false);
            }
            "dump" => {
                let hpos = self.pl[h].pos;
                let dump = self.dump_spot_(hpos, d);
                self.fake_("dump", signf((dump - hpos).dot(right)), false);
            }
            _ => return false,
        }
        self.fake_throw = kind.to_string();
        true
    }
    pub fn user_fake_away(&mut self, low: bool) -> bool {
        if self.phase != Phase::HOLD
            || self.offence != self.acting_team()
            || self.holder.is_none()
            || self.windup_left > 0.0
            || self.faking > 0.0
            || self.ai_holds()
        {
            return false;
        }
        let h = self.holder.unwrap();
        let right = Vec3::new(self.dir[self.offence as usize] as f64, 0.0, 0.0).cross(Vec3::UP);
        let looking = if self.human_aiming { signf((self.human_aim - self.pl[h].pos).dot(right)) } else { 0.0 };
        let side = if looking != 0.0 {
            -looking
        } else if self.fakes % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        self.fake_("pivot", side, low);
        self.fake_throw = "".to_string();
        true
    }

    pub fn start_pop(&mut self, to: Vec3, time: f64, by: Option<PId>) {
        self.pop = dict! {"from" => self.disc.pos, "to" => to, "time" => time, "t" => 0.0, "by" => by};
        self.disc.normal = Vec3::UP;
    }
    pub fn pop_step_(&mut self, dt: f64) -> bool {
        let t = self.pop.at("t").f() + dt;
        self.pop.set("t", t);
        let f = clampf(self.pop.at("t").f() / self.pop.at("time").f(), 0.0, 1.0);
        let a: Vec3 = self.pop.at("from").v3();
        let b: Vec3 = self.pop.at("to").v3();
        let h = 9.8 * self.pop.at("time").f() * self.pop.at("time").f() / 8.0;
        let was = self.disc.pos;
        self.disc.pos = a.lerp(b, f) + Vec3::new(0.0, 4.0 * h * f * (1.0 - f), 0.0);
        self.disc.vel = (self.disc.pos - was) / maxf(dt, 1e-4);
        self.disc.time += dt;
        if f >= 1.0 {
            let by: Option<PId> = self.pop.at("by").p();
            self.pop = Dict::new();
            self.caught_(by, "");
            return true;
        }
        false
    }
    pub fn contact_(&mut self, fouled: Option<PId>, by: Option<PId>) {
        if !self.calls_on || self.practice != "" || fouled.is_none() || by.is_none() || self.is_pull {
            return;
        }
        let (fo, bo) = (fouled.unwrap(), by.unwrap());
        let (fp, bp) = (self.pl[fo].pos, self.pl[bo].pos);
        if Vec2::new(fp.x as f64 - bp.x as f64, fp.z as f64 - bp.z as f64).length() > CONTACT {
            return;
        }
        let mut from = if let Some(th) = self.thrower { self.pl[th].pos } else { fp };
        if let Some(r) = &self.release {
            if let Some(st) = &r.borrow().state {
                let sp = st.borrow().pos;
                from = Vec3::new(sp.x as f64, 0.0, sp.z as f64);
            }
        }
        self.callable = dict! {
            "kind" => "foul", "team" => self.pl[fo].team, "fouled" => fouled, "by" => by, "thrower" => self.thrower,
            "from" => from, "spot" => Vec3::new(fp.x as f64, 0.0, fp.z as f64), "snap" => self.stats.duplicate(true),
            "until" => self.clock + CALL_WINDOW, "ai_at" => self.clock + CALL_AI_AFTER,
            "d" => Vec2::new(fp.x as f64 - bp.x as f64, fp.z as f64 - bp.z as f64).length()
        };
    }
    pub fn pick_possible(&mut self) -> bool {
        let me = self.human;
        let me = match me {
            Some(m) => m,
            None => return false,
        };
        if self.pl[me].team != self.acting_team() || self.offence == self.acting_team() || self.pick_left > 0.0 {
            return false;
        }
        for tt in 0..2usize {
            for &q in self.teams[tt].iter() {
                if q != me
                    && Some(q) != self.pl[me].mark
                    && !self.pl[q].benched
                    && self.pl[q].pos.distance_to(self.pl[me].pos) < PICK_NEAR
                {
                    return true;
                }
            }
        }
        false
    }
    pub fn human_call(&mut self) -> String {
        let t = self.acting_team();
        if t < 0 || !self.call.is_empty() {
            return "".to_string();
        }
        if !self.callable.is_empty() && self.callable.at("team").i() == t && self.clock <= self.callable.at("until").f() {
            self.make_call_(t);
            return "foul".to_string();
        }
        if self.pick_possible() {
            return if self.call_pick(t) { "pick".to_string() } else { "".to_string() };
        }
        "".to_string()
    }
    pub fn human_can_call(&mut self) -> String {
        let t = self.acting_team();
        if t < 0 || !self.call.is_empty() {
            return "".to_string();
        }
        if !self.callable.is_empty() && self.callable.at("team").i() == t && self.clock <= self.callable.at("until").f() {
            return "Foul!".to_string();
        }
        if self.pick_possible() {
            return "Pick!".to_string();
        }
        "".to_string()
    }
    pub fn make_call_(&mut self, t: i64) {
        self.call = self.callable.duplicate(false);
        self.callable = Dict::new();
        self.call.set("caller", t);
        self.call.set("answer_at", self.clock + CALL_THINK);
        self.call.set("asked", self.clock);
        self.calls_made += 1;
        let n = self.stats.get("calls", 0).i() + 1;
        self.stats.set("calls", n);
        let f = self.call.at("fouled").p().unwrap();
        let by = self.call.at("by").p().unwrap();
        let msg = format!(
            "{} #{}: Foul! (on {} #{}) Play stops",
            self.names[self.pl[f].team as usize], self.pl[f].number, self.names[self.pl[by].team as usize], self.pl[by].number
        );
        self.say(&msg);
        for tt in 0..2usize {
            for q in self.teams[tt].clone() {
                self.pl[q].vel = Vec3::ZERO;
                self.pl[q].steer = Vec3::ZERO;
            }
        }
        self.disc.vel = Vec3::ZERO;
        self.dive_end_();
    }
    pub fn human_answers(&mut self) -> bool {
        !self.call.is_empty() && self.acting_team() >= 0 && self.call.at("caller").i() != self.acting_team()
    }
    pub fn human_answers_any_(&mut self) -> bool {
        !self.call.is_empty() && self.is_human(1 - self.call.at("caller").i())
    }
    pub fn answer_call(&mut self, accept: bool) -> bool {
        if !self.human_answers() {
            return false;
        }
        self.settle_(accept, "");
        true
    }
    pub fn retract_call(&mut self) -> bool {
        if self.call.is_empty() || self.acting_team() < 0 || self.call.at("caller").i() != self.acting_team() {
            return false;
        }
        let f = self.call.at("fouled").p().unwrap();
        let msg = format!("#{} retracts the call: the turnover stands", self.pl[f].number);
        self.say(&msg);
        let n = self.stats.get("calls_retracted", 0).i() + 1;
        self.stats.set("calls_retracted", n);
        self.call = Dict::new();
        true
    }
    pub fn ai_accepts_(&mut self) -> bool {
        let by = self.call.at("by").p().unwrap();
        let nerves = self.pl[by].inner.as_ref().unwrap().borrow().nerves;
        self.call.at("d").f() <= CALL_CLEAR && nerves < crate::inner::BLEND_AT
    }
    pub fn settle_(&mut self, accept: bool, why: &str) {
        let f = self.call.at("fouled").p().unwrap();
        let th: Option<PId> = self.call.at("thrower").p();
        let snap: Dict = self.call.at("snap").dict();
        self.stats = snap.duplicate(true);
        self.stats.set("calls", snap.get("calls", 0).i() + 1);
        let key = if accept { "calls_accepted" } else { "calls_contested" };
        self.stats.set(key, snap.get(key, 0).i() + 1);
        self.calls_over_();
        self.dead = Dict::new();
        self.offence = self.pl[f].team;
        let spot: Vec3 = self.call.at("spot").v3();
        if accept || th.is_none() {
            let msg = format!("No contest{}: #{}'s disc where she was fouled", why, self.pl[f].number);
            self.say(&msg);
            self.pl[f].pos = spot;
            self.disc.pos = spot + Vec3::new(0.0, 1.0, 0.0);
            self.call = Dict::new();
            self.take_(Some(f));
        } else {
            let th = th.unwrap();
            let msg = format!("Contested{}: the disc goes back to #{}", why, self.pl[th].number);
            self.say(&msg);
            self.pl[th].pos = self.call.at("from").v3();
            self.disc.pos = self.pl[th].pos + Vec3::new(0.0, 1.0, 0.0);
            self.call = Dict::new();
            self.take_(Some(th));
        }
        self.pick_human_();
    }
    pub fn calls_step_(&mut self) {
        if !self.callable.is_empty() {
            if self.clock > self.callable.at("until").f() {
                self.callable = Dict::new();
            } else if !self.is_human(self.callable.at("team").i()) && self.clock >= self.callable.at("ai_at").f() {
                let t = self.callable.at("team").i();
                self.make_call_(t);
            }
        }
        if self.call.is_empty() {
            return;
        }
        if self.human_answers_any_() {
            if self.clock >= self.call.at("asked").f() + CALL_ANSWER {
                let a = self.ai_accepts_();
                self.settle_(a, " (your player answers)");
            }
        } else if self.clock >= self.call.at("answer_at").f() {
            let a = self.ai_accepts_();
            self.settle_(a, "");
        }
    }
    pub fn practice_hint(&mut self) -> String {
        if self.practice != "" || self.human_team < 0 || !(self.phase == Phase::HOLD || self.phase == Phase::FLIGHT) {
            return "".to_string();
        }
        let t = self.human_team;
        if self.offence == t {
            let mine = self.pick_of(t);
            if mine.is_some() && mine != self.holder {
                if self.defence[(1 - t) as usize] == "zone" {
                    return "Against the zone (Against the cup): find the hole behind the cup, pop into it as the swing goes".to_string();
                }
                return "Three cuts (Cuts): deep, plant, under to the open side, plant, across to the break side, then clear".to_string();
            }
            if let Some(h) = self.holder {
                if self.pl[h].team == t && !self.ai_holds() {
                    if self.defence[(1 - t) as usize] == "zone" {
                        return "Against the zone (Swings): dump, swing, and look downfield the moment the swing is caught".to_string();
                    }
                    return "Read the cut (Cuts): throw the leg her defender has not taken".to_string();
                }
            }
            return "".to_string();
        }
        let me = match self.human {
            Some(m) if !self.pl[m].benched => m,
            _ => return "".to_string(),
        };
        if self.defence[t as usize] == "zone" {
            return "The cup (In the cup): move as one, keep it off the popper behind you".to_string();
        }
        if Some(me) == self.marker_() {
            return "Marking (Mark): a step off, on the force side; stop the break, give the open side".to_string();
        }
        if self.front_stack(Some(me)) && self.front_k(t) > 0.0 {
            return "Front her (Defence 1): she has been coming back under; take that away".to_string();
        }
        if self.deep_by.at(t).eq_gd(&Var::P(me)) {
            return "Deep defence: as far off her as you dare, still make the play when it goes up".to_string();
        }
        "Walking, defence: keep her and the thrower both in sight".to_string()
    }
    pub fn call_prompt(&mut self) -> String {
        self.call_prompt_with(["A", "B", "B"])
    }

    pub fn call_prompt_with(&mut self, keys: [&str; 3]) -> String {
        let [yes, no, back] = keys;
        if !self.call.is_empty() {
            let f = self.call.at("fouled").p().unwrap();
            let by = self.call.at("by").p().unwrap();
            let (ft, fnum) = (self.pl[f].team as usize, self.pl[f].number);
            let (bt, bnum) = (self.pl[by].team as usize, self.pl[by].number);
            if self.two_players() {
                return format!(
                    "{} #{} calls a foul on #{}.   {}, {yes}: no contest   {no}: contest  ({}, {back}: retract)",
                    self.names[ft], fnum, bnum, self.names[bt], self.names[ft]
                );
            }
            if self.human_answers() {
                return format!("{} #{} calls a foul on #{}.   {yes}: no contest   {no}: contest", self.names[ft], fnum, bnum);
            }
            if self.human_team >= 0 && self.call.at("caller").i() == self.human_team {
                return format!("You call a foul on {} #{}: waiting for their answer.   {back}: retract", self.names[bt], bnum);
            }
            return format!("{} #{} calls a foul on #{}", self.names[ft], fnum, bnum);
        }
        "".to_string()
    }

    pub fn make_lines_(&mut self) {
        for t in 0..2usize {
            let first = Arr::new();
            for q in self.teams[t].clone() {
                let mult: f64 = crate::player_state::traits(&self.pl[q].kind)[4];
                let inner = self.pl[q].inner.clone().unwrap();
                first.push(dict! {"number" => self.pl[q].number, "speed" => self.pl[q].speed / mult, "kind" => self.pl[q].kind.clone(), "inner" => inner});
            }
            let second = Arr::new();
            for i in 0..PLAYERS as usize {
                let speed = crate::player_state::SPRINT * self.rng.randf_range(0.93, 1.0);
                let inner = crate::var::shared(crate::inner::Inner::new(&mut self.rng));
                second.push(dict! {"number" => BENCH_NUMBERS[t][i], "speed" => speed, "kind" => LINE_KINDS[t][i], "inner" => inner});
            }
            self.lines.set(t as i64, arr![first, second]);
        }
    }
    pub fn put_line(&mut self, t: i64, k: i64) {
        let tu = t as usize;
        if self.lines.at(t).arr().is_empty() {
            self.make_lines_();
        }
        let k = posmod(k, self.lines.at(t).arr().len() as i64);
        if k == self.line_on.at(t).i() {
            return;
        }
        let out = self.lines.at(t).arr().at(self.line_on.at(t).i()).arr();
        let keep = self.own_of(t);
        for i in 0..PLAYERS as usize {
            let q = self.teams[tu][i];
            if Some(q) != keep {
                let inn = self.pl[q].inner.clone().unwrap();
                out.at(i as i64).dict().set("inner", inn);
            }
        }
        let into = self.lines.at(t).arr().at(k).arr();
        for i in 0..PLAYERS as usize {
            let p = self.teams[tu][i];
            if Some(p) == keep {
                continue;
            }
            let e = into.at(i as i64).dict();
            self.pl[p].number = e.at("number").i();
            self.pl[p].speed = e.at("speed").f();
            let kind = e.at("kind").s();
            self.pl[p].set_kind(&kind);
            self.rate_(p, 0);
            self.pl[p].inner = e.at("inner").inner();
        }
        self.line_on.set(t, k);
        self.line_changes += 1;
        self.own_slot_ident_(t);
        let nums: Vec<String> = self.teams[tu].iter().map(|&q| format!("#{}", self.pl[q].number)).collect();
        let msg = format!("{}: line {} on ({})", self.names[tu], k + 1, nums.join(", "));
        self.say(&msg);
    }
    pub fn bench_numbers(&mut self, t: i64) -> Arr {
        if self.lines.at(t).arr().is_empty() {
            return Arr::from_vec(BENCH_NUMBERS[t as usize].iter().map(|&n| Var::Int(n)).collect());
        }
        let ln = self.lines.at(t).arr();
        let other = ln.at((self.line_on.at(t).i() + 1) % ln.len() as i64).arr();
        Arr::from_vec(other.items().iter().map(|e| e.dict().at("number")).collect())
    }
    pub fn huddle_line(&mut self, step_by: i64) {
        if self.multi() {
            return;
        }
        if self.huddle_open && !self.pickup {
            let at = self.acting_team();
            let k = self.line_on.at(at).i() + step_by;
            self.put_line(at, k);
        }
    }
    pub fn huddle_choose(&mut self, button: &str) -> String {
        if !self.huddle_open {
            return "".to_string();
        }
        let t = self.acting_team();
        if self.offence == t {
            let kind = if button == "Y" { "horizontal" } else { "vertical" };
            self.call_play(t, kind);
            return kind.to_string();
        }
        let dk = if button == "Y" { "zone" } else { "person" };
        self.defence[t as usize] = dk.to_string();
        self.defence_call[t as usize] = "".to_string();
        let msg = format!("{}: {} this point", self.names[t as usize], if dk == "zone" { "a zone" } else { "person to person" });
        self.say(&msg);
        dk.to_string()
    }
    pub fn breathe(&mut self, dt: f64) {
        if !self.huddle_open || self.breaths_done >= BREATHS {
            return;
        }
        self.breath_time += dt;
        if self.breath_time >= BREATH * (self.breaths_done + 1) as f64 {
            self.breaths_done += 1;
            let at = self.acting_team();
            for q in self.teams[at as usize].clone() {
                let inn = self.pl[q].inner.clone().unwrap();
                inn.borrow_mut().nerves *= BREATH_KEEP;
            }
            let msg = format!("{} breathe together ({})", self.names[at as usize], self.breaths_done);
            self.say(&msg);
        }
    }
    pub fn breath_phase(&mut self) -> f64 {
        let t = fmod(self.breath_time, BREATH);
        if t < BREATH_IN {
            t / BREATH_IN
        } else {
            1.0 - (t - BREATH_IN) / (BREATH - BREATH_IN)
        }
    }
    pub fn huddle_ready(&mut self) -> bool {
        if !self.huddle_open {
            return false;
        }
        if self.two_players() {
            let at = self.acting_team();
            self.huddle_in[at as usize] = true;
            if !(self.huddle_in[0] && self.huddle_in[1]) {
                let msg = format!("{} ready: waiting for {}", self.names[at as usize], self.names[(1 - at) as usize]);
                self.say(&msg);
                return true;
            }
        }
        self.huddle_in = vec![false, false];
        self.huddle_open = false;
        self.phase_time = 0.0;
        if self.multi() {
            let puller = self.teams[self.pulling_team() as usize][3];
            if self._hum.has(Key::P(puller)) {
                self.open_pull_menu_();
            }
        } else if self.is_human(self.pulling_team())
            && (!self.own_on() || (self.own_slot == 3 && self.own_of(self.pulling_team()).is_some()))
        {
            self.open_pull_menu_();
        }
        true
    }
    pub fn pull_clamp(&mut self, spot: Vec3) -> Vec3 {
        let d: i64 = self.dir[self.pulling_team() as usize];
        let rigid = crate::disc_flight::rigid();
        let mut near = if rigid { PULL_AIM[0] - field::pitch_goal() } else { field::pitch_goal() - 24.0 };
        let mut far = if rigid { PULL_AIM[1] - field::pitch_goal() } else { field::pitch_goal() - 6.0 };
        if field::small_pitch() {
            near = 0.0;
            far = field::pitch_goal() - 1.0;
        }
        Vec3::new(
            d as f64 * clampf(spot.x as f64 * d as f64, near, far),
            0.0,
            clampf(spot.z as f64, -field::pitch_w() + 3.0, field::pitch_w() - 3.0),
        )
    }
    pub fn user_pull(&mut self, spot: Vec3) -> bool {
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        if !self.pull_aiming || self.phase != Phase::LINE_UP {
            return false;
        }
        if self.pull_self && spot != inf {
            self.pull_spot = self.pull_clamp(spot);
        }
        self.pull_aimed = if self.pull_self { self.pull_spot } else { inf };
        self.pull_aiming = false;
        self.pull_spot = inf;
        self.pull_pref = self.pull_style.clone();
        let style = self.pull_style.clone();
        self.set_pull_(&style);
        self.pull_job = Dict::new();
        let nm = get(PULL_STYLE_NAMES, style.as_str()).unwrap().to_lowercase();
        let msg = format!("{}: {}", self.names[self.pulling_team() as usize], nm);
        self.say(&msg);
        self.pull_preview_drop_();
        self.clear_preview();
        self.phase_time = PULL_AT - self.pull_windup() - PULL_RUN_T;
        true
    }
    pub fn no_break_on(&mut self) -> bool {
        if self.no_break.at(1 - self.offence).truthy() {
            return true;
        }
        false
    }
    pub fn cycle_human(&mut self, step: i64) -> Option<PId> {
        if self.multi() {
            return if self.offence != self.acting_team() { self.seat_switch(self.cur_seat, step) } else { None };
        }
        let t = self.acting_team();
        if t < 0 || self.offence == t {
            return None;
        }
        let at = Vec3::new(self.disc.pos.x as f64, 0.0, self.disc.pos.z as f64);
        let mut ds: Vec<PId> = self.teams[t as usize].iter().copied().filter(|&q| !self.pl[q].benched).collect();
        if ds.is_empty() {
            return None;
        }
        {
            let pl = &self.pl;
            sort::sort_custom(&mut ds, |&a, &b| pl[a].pos.distance_to(at) < pl[b].pos.distance_to(at));
        }
        let i = ds.iter().position(|&q| Some(q) == self.human).map_or(-1, |k| k as i64);
        let p = if i >= 0 { ds[posmod(i + step, ds.len() as i64) as usize] } else { ds[0] };
        self.switch_to(Some(p));
        self.human_kept = Some(p) != self.marker_();
        Some(p)
    }
    pub fn back_on_mark(&mut self) -> bool {
        if self.acting_team() < 0 || self.offence == self.acting_team() {
            return false;
        }
        self.human_kept = false;
        self.pick_human_();
        self.human.is_some()
    }
    pub fn human_to_nearest(&mut self) -> bool {
        if self.acting_team() < 0 || self.offence == self.acting_team() {
            return false;
        }
        let at = self.acting_team();
        let sp = self.disc.pos;
        let p = self.nearest_(at, sp, None);
        if p.is_none() {
            return false;
        }
        self.switch_to(p);
        self.human_kept = true;
        true
    }
}
