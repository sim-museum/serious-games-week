// SPDX-License-Identifier: MPL-2.0
#![allow(unused_variables, unused_mut, non_snake_case, clippy::too_many_arguments)]

use super::*;
use crate::var::Key;

impl Match {

    pub fn tp_basket(&mut self) -> bool {
        !TP_LEVELS[(clampi(self.tp_level, 1, TP_LEVELS.len() as i64) - 1) as usize].3
    }
    pub fn under_wall(kind: &str, opts: Dict) -> bool {
        kind.starts_with("low_") || opts.get("bounce", 0.0).f() > 0.0
    }
    pub fn tp_name(&mut self) -> String {
        TP_LEVELS[(clampi(self.tp_level, 1, TP_LEVELS.len() as i64) - 1) as usize].0.to_string()
    }
    pub fn tp_save_(&mut self) {
        if self._tp_saved.is_empty() {
            let speeds = Arr::new();
            for tt in 0..2usize {
                for &p in self.teams[tt].iter() {
                    speeds.push(self.pl[p].speed);
                }
            }
            let df = Arr::from_vec(self.defence.iter().map(|s| Var::from(s.as_str())).collect());
            self._tp_saved = dict! {"wind" => self.wind_base, "gust" => self.gust, "defence" => df, "speeds" => speeds};
        }
    }
    pub fn in_field_(&mut self, v: Vec3) -> Vec3 {
        Vec3::new(clampf(v.x as f64, -field::pitch_l() + 1.5, field::pitch_l() - 1.5), 0.0, clampf(v.z as f64, -field::pitch_w() + 1.5, field::pitch_w() - 1.5))
    }
    pub fn dd_start_(&mut self) {
        self.tp_save_();
        let t = 1 - self.human_team;
        self.offence = t;
        self.defence[self.human_team as usize] = "person".to_string();
        for tt in 0..2usize {
            for &p in self.teams[tt].clone().iter() {
                self.pl[p].benched = true;
                self.pl[p].mark = None;
                self.pl[p].steer = Vec3::ZERO;
                self.pl[p].vel = Vec3::ZERO;
                self.pl[p].pos = Vec3::new(-30.0 + 4.0 * self.pl[p].idx as f64, 0.0, (field::HALF_W + 40.0) * (if tt == 0 { 1.0 } else { -1.0 }));
                self.pl[p].goal = self.pl[p].pos;
            }
        }
        let ht = self.human_team as usize;
        for p in [self.teams[t as usize][0], self.teams[t as usize][1], self.teams[ht][0]] {
            self.pl[p].benched = false;
        }
        let (a, b) = (self.teams[ht][0], self.teams[t as usize][1]);
        self.pl[a].mark = Some(b);
        self.pl[b].mark = Some(a);
        self.practice_reset();
        self.say("Defence drill: a Maroon thrower and receiver; you choose whom you mark");
    }
    pub fn dd_reset_(&mut self, base: Vec3) {
        let t = self.offence;
        let d = self.dir[t as usize];
        let th = self.teams[t as usize][0];
        let r = self.teams[t as usize][1];
        let me = self.teams[self.human_team as usize][0];
        self.tp_spot = base;
        self.pl[th].pos = base;
        self.pl[r].pos = self.in_field_(base + Vec3::new(d as f64 * 12.0, 0.0, if base.z as f64 <= 0.0 { 6.0 } else { -6.0 }));
        self.pl[me].mark = Some(r);
        self.pl[r].mark = Some(me);
        self.tp_cut = Dict::new();
        for p in [th, r, me] {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].timer = 0.0;
            if p == r {
                self.pl[p].role = "stack".to_string();
            }
        }
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        self.human = Some(me);
        self.pl[me].pos = if self.pl[me].mark == Some(th) {
            base + self.mark_side() * MARK_DIST
        } else {
            self.pl[self.pl[me].mark.unwrap()].pos + Vec3::new(d as f64 * 1.5, 0.0, 0.0)
        };
        self.pl[me].goal = self.pl[me].pos;
        self.pl[r].goal = self.pl[r].pos;
        self.pl[th].goal = self.pl[th].pos;
        let msg = format!("Defence drill: {}'s disc, {}", self.names[t as usize], self.spot_kind);
        self.say(&msg);
    }

    pub fn md_start_(&mut self) {
        self.tp_save_();
        let t = 1 - self.human_team;
        self.offence = t;
        self.defence[self.human_team as usize] = "person".to_string();
        self.bench_out_();
        let ht = self.human_team as usize;
        for p in [self.teams[t as usize][0], self.teams[t as usize][1], self.teams[t as usize][2], self.teams[ht][0], self.teams[ht][1]] {
            self.pl[p].benched = false;
        }
        self.practice_reset();
        self.say("Mark drill: take the break away (square to her side, the around; further in front, the inside)");
    }
    pub fn md_reset_(&mut self, base: Vec3) {
        let mut base = base;
        let t = self.offence;
        let d = self.dir[t as usize];
        base.x = (d as f64 * clampf(base.x as f64 * d as f64, -22.0, -12.0)) as f32;
        self.tp_spot = base;
        let th = self.teams[t as usize][0];
        let me = self.teams[self.human_team as usize][0];
        let mate = self.teams[self.human_team as usize][1];
        self.pl[th].pos = base;
        self.pl[th].vel = Vec3::ZERO;
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
        for i in [1i64, 2] {
            let r = self.teams[t as usize][i as usize];
            let side = if i == 1 { open } else { -open };
            self.pl[r].pos = self.in_field_(base + Vec3::new(d as f64 * MD_DEPTH[0], 0.0, side * MD_WIDE));
            self.pl[r].vel = Vec3::ZERO;
            self.pl[r].steer = Vec3::ZERO;
            self.pl[r].role = "stack".to_string();
            self.pl[r].timer = self.rng.randf_range(0.3, MD_EVERY[0]);
            self.pl[r].goal = self.pl[r].pos;
            self.pl[r].legs = Arr::new();
        }
        self.pl[me].mark = Some(th);
        self.pl[th].mark = Some(me);
        let r1 = self.teams[t as usize][1];
        let r2 = self.teams[t as usize][2];
        self.pl[mate].mark = Some(r1);
        self.pl[r1].mark = Some(mate);
        self.pl[r2].mark = None;
        self.human = Some(me);
        self.pl[me].pos = base + self.mark_side() * MARK_DIST;
        self.pl[me].goal = self.pl[me].pos;
        self.pl[me].vel = Vec3::ZERO;
        self.pl[me].steer = Vec3::ZERO;
        self.pl[mate].pos = self.pl[r1].pos + Vec3::new(d as f64 * 1.5, 0.0, 0.0);
        self.pl[mate].goal = self.pl[mate].pos;
        self.pl[mate].vel = Vec3::ZERO;
        self.pl[th].goal = self.pl[th].pos;
        let msg = format!("Mark drill: {}'s disc; the break side's receiver is free", self.names[t as usize]);
        self.say(&msg);
    }
    pub fn cs_start_(&mut self) {
        self.tp_save_();
        let t = self.human_team;
        self.offence = t;
        self.defence[(1 - t) as usize] = "person".to_string();
        self.bench_out_();
        let tu = t as usize;
        let ou = (1 - t) as usize;
        let mut ins: Vec<PId> = vec![self.teams[tu][0], self.teams[tu][1], self.teams[ou][0]];
        if self.practice == "you_cut" {
            ins.push(self.teams[ou][1]);
        }
        if self.practice == "deep_time" {
            ins.push(self.teams[tu][2]);
        }
        for p in ins {
            self.pl[p].benched = false;
        }
        self.practice_reset();
        let msg = match self.practice.as_str() {
            "you_cut" => "You cut: away first, looking back; not thrown, plant and come under to the open side; then across to the break side",
            "deep_time" => "You cut: come under while she cuts; as she catches, turn and go deep",
            "moving_recv" => "You receive: you start 3 to 8 m in front of the thrower, the mark between you. Walk slowly so she is not in the line: the thrower passes the moment she is off it",
            other => panic!("cs_start: no practice {other}"),
        };
        self.say(msg);
    }
    pub fn cs_reset_(&mut self, base: Vec3) {
        self.cs_cut_t = 0.0;
        let t = self.offence;
        let tu = t as usize;
        let ou = (1 - t) as usize;
        let d = self.dir[tu];
        let base = Vec3::new(
            d as f64 * (if self.practice == "deep_time" { -22.0 } else { clampf(base.x as f64 * d as f64, -14.0, -6.0) }),
            0.0,
            0.0,
        );
        self.tp_spot = base;
        self.force[ou] = if self.rng.randf() < 0.5 { "forehand".to_string() } else { "backhand".to_string() };
        let th = self.teams[tu][0];
        let me = self.teams[tu][1];
        let mk = self.teams[ou][0];
        self.pl[th].pos = base;
        self.pl[th].vel = Vec3::ZERO;
        self.pl[th].goal = base;
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        self.cs_open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
        self.pl[mk].mark = Some(th);
        self.pl[th].mark = Some(mk);
        self.pl[mk].pos = base + self.mark_side() * MARK_DIST;
        self.cutter_seat = Some(me);
        self.pl[me].role = "seat".to_string();
        self.pl[me].legs = Arr::new();
        self.pl[me].vel = Vec3::ZERO;
        self.pl[me].steer = Vec3::ZERO;
        self.pl[me].chain = RECUT_MAX;
        self.cut_only = arr![Some(me)];
        self.human = None;
        match self.practice.clone().as_str() {
            "you_cut" => {
                let df = self.teams[ou][1];
                let px = d as f64 * self.rng.randf_range(8.0, 15.0);
                let pz = self.rng.randf_range(-1.5, 1.5);
                self.pl[me].pos = base + Vec3::new(px, 0.0, pz);
                self.pl[df].pos = self.pl[me].pos - Vec3::new(d as f64 * 1.5, 0.0, 0.0);
                self.pl[df].mark = Some(me);
                self.pl[me].mark = Some(df);
                self.human = if self.human_team2 >= 0 { Some(df) } else { None };
            }
            "deep_time" => {
                let b = self.teams[tu][2];
                let bx = d as f64 * self.rng.randf_range(10.0, 12.0);
                self.pl[b].pos = base + Vec3::new(bx, 0.0, -self.cs_open * 3.0);
                let mx = d as f64 * self.rng.randf_range(13.0, 15.0);
                self.pl[me].pos = base + Vec3::new(mx, 0.0, self.cs_open * 2.0);
                self.pl[b].vel = Vec3::ZERO;
                self.pl[b].steer = Vec3::ZERO;
                self.pl[b].role = "cut".to_string();
                self.pl[b].chain = RECUT_MAX;
                let away = self.in_field_(self.pl[b].pos + Vec3::new(d as f64 * 7.0, 0.0, 0.0));
                let under = self.in_field_(base + Vec3::new(d as f64 * 7.0, 0.0, self.cs_open * 5.0));
                self.pl[b].legs = arr![dict! {"to" => away, "t" => 2.5}, dict! {"to" => away, "plant" => true, "t" => PLANT_MAX}, dict! {"to" => under, "t" => 2.5}];
                self.pl[b].goal = away;
                self.cut_only = arr![Some(b)];
                self.dt_turned = false;
                self.dt_catch = -1.0;
                self.dt_away = -1.0;
                self.dt_was_fast = false;
                self.human = if self.human_team2 >= 0 { Some(mk) } else { None };
            }
            "moving_recv" => {
                let (at, side) = (WALK_AT, WALK_SIDE);
                let px = d as f64 * self.rng.randf_range(at[0], at[1]);
                let pz = self.rng.randf_range(-side, side);
                self.pl[me].pos = base + Vec3::new(px, 0.0, pz);
                self.mr_seen = self.pl[me].pos;
                self.mr_lane_deg = if self.pr_score.at("hits").i() >= MR_HARD_AT { MR_LANE_HARD } else { MR_LANE_EASY };
                self.mr_reset_left = 1.0 / MR_RESETS;
                let mp = self.pl[me].pos;
                self.mr_spot = base + Vec3::new(mp.x as f64 - base.x as f64, 0.0, mp.z as f64 - base.z as f64).normalized() * MARK_DIST;
                self.pl[mk].pos = self.mr_spot;
                self.human = if self.human_team2 >= 0 { Some(mk) } else { None };
            }
            _ => {}
        }
        for &q in self.teams[ou].clone().iter() {
            if !self.pl[q].benched {
                self.pl[q].vel = Vec3::ZERO;
                self.pl[q].steer = Vec3::ZERO;
                self.pl[q].goal = self.pl[q].pos;
            }
        }
        if self.practice == "moving_recv" {
            let msg = format!("Get more than {:.0} degrees off the mark's line and the pass comes", self.mr_lane_deg);
            self.say(&msg);
        } else {
            let msg = format!("Force {}: the open side is the {}", self.force[ou], if self.cs_open * d as f64 > 0.0 { "left" } else { "right" });
            self.say(&msg);
        }
    }
    pub fn cs_hold_(&mut self, dt: f64) -> bool {
        let hum_holds = match self.holder {
            Some(h) => self._hum.has(Key::P(h)),
            None => false,
        };
        if self.pr_result != "" || (self.multi() && hum_holds) {
            return false;
        }
        let me = match self.cutter_seat {
            Some(m) => m,
            None => return false,
        };
        let d = self.dir[self.offence as usize];
        if self.practice == "deep_time" {
            let fast = self.pl[me].vel.x as f64 * d as f64 > DT_FAST;
            let going = self.pl[me].vel.x as f64 * d as f64 > DT_TURN;
            if going && !self.dt_was_fast {
                self.dt_away = self.clock;
            }
            self.dt_was_fast = going;
            let b = self.teams[self.offence as usize][2];
            if self.holder == Some(self.teams[self.offence as usize][0]) {
                self.dt_turned = self.dt_turned || self.pl[b].legs.len() <= 1;
                if !self.dt_turned {
                    self.hold_time += dt;
                    let h = self.holder.unwrap();
                    self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
                    return true;
                }
            } else if self.holder == Some(b) {
                self.cut_only = arr![Some(me)];
                if fast && self.hold_time >= DT_LOOK && self.windup_left <= 0.0 && self.pending.is_none() {
                    let mpos = self.pl[me].pos;
                    let kind = self.side_throw(mpos);
                    self.cs_throwing = true;
                    let tgt = self.lead_for(Some(me), &kind, Dict::new());
                    self.user_throw_opts(tgt, &kind, dict! {"to" => Some(me)});
                    self.cs_throwing = false;
                    return false;
                }
                if !fast {
                    if self.clock - self.dt_catch > DT_WAIT {
                        self.pr_count_(false);
                        self.cs_over_("NOBODY DEEP: turn and cut away as she catches");
                        return true;
                    }
                    self.hold_time += dt;
                    let h = self.holder.unwrap();
                    self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
                    return true;
                }
            }
        }
        if self.pending.is_some() || self.windup_left > 0.0 {
            return false;
        }
        if self.practice == "moving_recv" && self.holder != Some(me) && self.hold_time <= self.cs_time {
            let h = self.holder.unwrap();
            if self.mr_angle_now() > self.mr_lane_deg
                && self.hold_time >= QUICK_LOOK
                && self.windup_left <= 0.0
                && self.pending.is_none()
                && self.pl[me].pos.distance_to(self.pl[h].pos) >= self.mr_near()
            {
                let mpos = self.pl[me].pos;
                let kind = self.side_throw(mpos);
                self.cs_throwing = true;
                let tgt = self.lead_for(Some(me), &kind, Dict::new());
                self.user_throw_opts(tgt, &kind, dict! {"to" => Some(me)});
                self.cs_throwing = false;
                return false;
            }
            self.hold_time += dt;
            self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
            return true;
        }
        if self.practice == "you_cut" && self.holder != Some(me) && self.hold_time <= self.cs_time {
            let mv = self.pl[me].vel;
            let going = Vec3::new(mv.x as f64, 0.0, mv.z as f64).length() >= CS_CUT_SPEED;
            if self.cs_cut_t < CS_CUT_FOR {
                self.cs_cut_t = if going { self.cs_cut_t + dt } else { 0.0 };
            }
            if self.cs_cut_t < CS_CUT_FOR || self.hold_time < QUICK_LOOK {
                self.hold_time += dt;
                let h = self.holder.unwrap();
                self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
                return true;
            }
        }
        if self.hold_time > self.cs_time + (if self.practice == "deep_time" { DT_WAIT } else { 0.0 }) {
            self.pr_count_(false);
            let text = match self.practice.as_str() {
                "you_cut" => format!("NOT OPEN: no throw in {:.0} s", self.cs_time),
                "deep_time" => "NO THROW".to_string(),
                "moving_recv" => format!("COVERED: the mark kept the lane for {:.0} s", self.cs_time),
                other => panic!("cs_hold: no practice {other}"),
            };
            self.cs_over_(&text);
            return true;
        }
        false
    }
    pub fn cs_over_(&mut self, text: &str) {
        self.pr_result = text.to_string();
        self.end_possession_();
        self.set_phase(Phase::GOAL);
    }
    pub fn cs_caught_(&mut self, p: Option<PId>) -> bool {
        let p = p.unwrap();
        let d = self.dir[self.offence as usize];
        if self.practice == "deep_time" && p == self.teams[self.offence as usize][2] {
            self.dt_catch = self.clock;
            self.take_(Some(p));
            return true;
        }
        if Some(p) != self.cutter_seat {
            return false;
        }
        let mut text = "CAUGHT".to_string();
        let mut hit = true;
        match self.practice.as_str() {
            "you_cut" => {
                let v = self.cs_vel;
                let mut cut = "standing";
                if v.length() > 1.5 {
                    if v.x as f64 * d as f64 > 0.5 * v.length() {
                        cut = "away";
                    } else if v.z as f64 * self.cs_open >= 0.0 {
                        cut = "under, to the open side";
                    } else {
                        cut = "across, to the break side";
                    }
                }
                text = format!("CAUGHT on your {} cut", cut);
            }
            "deep_time" => {
                let lag = if self.dt_away >= 0.0 && self.dt_catch >= 0.0 { self.dt_away - self.dt_catch } else { f64::INFINITY };
                hit = absf(lag) <= DT_WINDOW;
                if lag == f64::INFINITY {
                    text = "CAUGHT, but no cut away to time".to_string();
                } else if hit {
                    text = format!("CAUGHT deep: your cut {:.1} s {} her catch: on time", absf(lag), if lag >= 0.0 { "after" } else { "before" });
                } else if lag < 0.0 {
                    text = format!("CAUGHT, but your cut went {:.1} s before her catch: early (the space runs out)", -lag);
                } else {
                    text = format!("CAUGHT, but your cut went {:.1} s after her catch: late (she waits, the defence comes)", lag);
                }
            }
            "moving_recv" => {
                hit = self.mr_angle > self.mr_lane_deg;
                text = if hit {
                    format!("CAUGHT: you were where the mark was not ({:.0} degrees off her)", self.mr_angle)
                } else {
                    format!("CAUGHT, but through the mark ({:.0} degrees off her): walk to where she is not", self.mr_angle)
                };
            }
            _ => {}
        }
        self.pr_count_(hit);
        self.holder = Some(p);
        self.disc.pos = self.pl[p].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.cs_over_(&text);
        true
    }
    pub fn mr_near(&self) -> f64 {
        MR_NEAR
    }
    pub fn mr_mark_(&mut self, p: Option<PId>, dt: f64) {
        let p = p.unwrap();
        let me = match self.cutter_seat {
            Some(m) => m,
            None => return,
        };
        if self.def_model && self.dm_watch(p) == Some(me) {
            let (mut t, _) = self.dm_target(p, me);
            if self.dm[p].bitten > 0.0 {
                t += self.dm[p].bite_dir * 1.5;
            }
            let hp = self.pl[self.holder.unwrap()].pos;
            let to = Vec3::new(t.x as f64 - hp.x as f64, 0.0, t.z as f64 - hp.z as f64);
            if to.length() > 0.1 {
                self.mr_spot = hp + to.normalized() * MARK_DIST;
            }
            self.pl[p].goal = self.mr_spot;
            self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > 0.3;
            return;
        }
        self.mr_seen = self.mr_seen.lerp(self.pl[me].pos, clampf(dt / MR_SEE, 0.0, 1.0));
        self.mr_reset_left -= dt;
        if self.mr_reset_left <= 0.0 {
            self.mr_reset_left = 1.0 / MR_RESETS;
            let hp = self.pl[self.holder.unwrap()].pos;
            let to = Vec3::new(self.mr_seen.x as f64 - hp.x as f64, 0.0, self.mr_seen.z as f64 - hp.z as f64);
            if to.length() > 0.1 {
                self.mr_spot = hp + to.normalized() * MARK_DIST;
            }
        }
        if self.mr_spot != Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY) {
            self.pl[p].goal = self.mr_spot;
            self.pl[p].sprint = self.pl[p].pos.distance_to(self.pl[p].goal) > 1.0;
        }
    }
    pub fn mr_angle_now(&mut self) -> f64 {
        let mk = self.marker_();
        if self.cutter_seat.is_none() || mk.is_none() || self.holder.is_none() {
            return 180.0;
        }
        let (cs, mk, h) = (self.cutter_seat.unwrap(), mk.unwrap(), self.holder.unwrap());
        let (cp, mp, hp) = (self.pl[cs].pos, self.pl[mk].pos, self.pl[h].pos);
        let to_r = Vec3::new(cp.x as f64 - hp.x as f64, 0.0, cp.z as f64 - hp.z as f64);
        let to_m = Vec3::new(mp.x as f64 - hp.x as f64, 0.0, mp.z as f64 - hp.z as f64);
        if to_r.length() > 0.1 && to_m.length() > 0.1 { rad_to_deg(to_r.angle_to(to_m)) } else { 180.0 }
    }
    pub fn bk_start_(&mut self) {
        self.tp_save_();
        let t = self.human_team;
        self.offence = t;
        self.defence[(1 - t) as usize] = "person".to_string();
        self.bench_out_();
        for i in 0..3usize {
            let (a, b) = (self.teams[t as usize][i], self.teams[(1 - t) as usize][i]);
            self.pl[a].benched = false;
            self.pl[b].benched = false;
        }
        self.bk_best = 0;
        self.practice_reset();
        let msg = format!("Breakaway: you have the disc; your team-mates run ahead. Throw before the chasers catch up: a catch with no chaser within {:.0} m and you throw on; a chaser that close at the catch ends it", BK_CLEAR);
        self.say(&msg);
    }
    pub fn bk_reset_(&mut self, base: Vec3) {
        self.bk_ring = Dict::new();
        let t = self.offence;
        let d = self.dir[t as usize];
        let base = Vec3::new(d as f64 * -4.0, 0.0, 0.0);
        self.tp_spot = base;
        self.bk_chain = 0;
        for i in 0..3i64 {
            let a = self.teams[t as usize][i as usize];
            let c = self.teams[(1 - t) as usize][i as usize];
            self.pl[a].pos = base + Vec3::new(0.0, 0.0, (i - 1) as f64 * BK_GAP);
            self.pl[a].vel = Vec3::new(d as f64 * 2.0, 0.0, 0.0);
            self.pl[a].steer = Vec3::ZERO;
            self.pl[a].role = "lane".to_string();
            self.pl[a].legs = Arr::new();
            self.pl[c].pos = self.pl[a].pos - Vec3::new(d as f64 * (if self.bk_best >= BK_SOURCE_AT { BK_SOURCE } else { BK_BEHIND }), 0.0, 0.0);
            self.pl[c].vel = Vec3::new(d as f64 * 2.0, 0.0, 0.0);
            self.pl[c].steer = Vec3::ZERO;
            self.pl[c].mark = Some(a);
            self.pl[a].mark = Some(c);
            self.pl[c].goal = self.pl[c].pos;
        }
        let th = self.teams[t as usize][1];
        self.disc.pos = self.pl[th].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        self.human = if self.human_team2 >= 0 { Some(self.teams[(1 - t) as usize][0]) } else { None };
        self.bk_lanes();
    }
    pub fn bk_pair_(&mut self) -> Arr {
        let mut two: Vec<PId> = self.teams[self.offence as usize].iter().copied().filter(|&q| !self.pl[q].benched && Some(q) != self.holder).collect();
        {
            let pl = &self.pl;
            vu_gd::sort::sort_custom(&mut two, |a, b| pl[*a].idx < pl[*b].idx);
        }
        Arr::from_vec(two.into_iter().map(Var::P).collect())
    }
    pub fn bk_stack_tick(&mut self) {
        if self.clock - self.bk_since >= BK_SWITCH {
            self.bk_stack = if self.bk_stack == "vertical" { "horizontal".to_string() } else { "vertical".to_string() };
            self.bk_since = self.clock;
            self.bk_cuts = 0;
            let msg = format!("{}!", capitalize_(&self.bk_stack));
            self.say(&msg);
        }
        let stale = match self.bk_cutter {
            None => true,
            Some(c) => {
                Some(c) == self.holder
                    || self.pl[c].benched
                    || (self.clock - self.bk_turn_at >= BK_RECUT && !self.staying_open(c))
            }
        };
        if stale {
            let two = self.bk_pair_();
            if two.is_empty() {
                return;
            }
            let k = two.find(&Var::from(self.bk_cutter));
            self.bk_cutter = if k >= 0 { two.at((k + 1) % two.len() as i64).p() } else { two.at(0).p() };
            self.bk_turn_at = self.clock;
            self.bk_cuts += 1;
        }
    }
    pub fn bk_stack_spot(&mut self, p: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        let d = self.dir[self.offence as usize];
        let hp = self.pl[self.holder.unwrap()].pos;
        let open = if absf(hp.z as f64) > 3.0 { -signf(hp.z as f64) } else if hp.z as f64 <= 0.0 { 1.0 } else { -1.0 };
        let two = self.bk_pair_();
        let me = two.find(&Var::P(p));
        let other: Option<PId> = if two.len() == 2 && me >= 0 { two.at(1 - me).p() } else { None };
        let cutting = Some(p) == self.bk_cutter;
        let mut at: Vec3;
        if self.bk_stack == "vertical" {
            let lane_z = hp.z as f64 + open * 3.0;
            if cutting {
                at = if self.bk_cuts % 2 == 0 {
                    hp + Vec3::new(d as f64 * 10.0, 0.0, open * 9.0)
                } else {
                    Vec3::new(hp.x as f64 + d as f64 * 22.0, 0.0, lane_z + open * 4.0)
                };
            } else {
                at = Vec3::new(hp.x as f64 + d as f64 * BK_V_BACK, 0.0, lane_z);
            }
        } else {
            let mid = hp.z as f64 + open * 4.0;
            let my_z = mid + (if me == 0 { -0.5 } else { 0.5 }) * BK_H_APART;
            if cutting {
                at = Vec3::new(hp.x as f64 + d as f64 * (if self.bk_cuts % 2 == 0 { 6.0 } else { 20.0 }), 0.0, my_z);
            } else {
                at = Vec3::new(hp.x as f64 + d as f64 * BK_H_AHEAD, 0.0, my_z);
            }
        }
        at = self.in_field_(at);
        if let Some(o) = other {
            let o_at = self.pl[o].goal;
            let gap = Vec3::new(at.x as f64 - o_at.x as f64, 0.0, at.z as f64 - o_at.z as f64);
            if gap.length() < BK_APART {
                let push = if gap.length() > 0.1 { gap.normalized() } else { Vec3::new(0.0, 0.0, open) };
                at = self.in_field_(o_at + push * BK_APART);
            }
        }
        at
    }
    pub fn bk_lanes(&mut self) {
        self.bk_since = self.clock;
        self.bk_turn_at = self.clock;
        self.bk_cutter = None;
        self.bk_cuts = 0;
        let h = match self.holder {
            Some(h) => h,
            None => return,
        };
        let d = self.dir[self.offence as usize];
        let hp = self.pl[h].pos;
        let mut others: Vec<PId> = self.teams[self.offence as usize].iter().copied().filter(|&q| !self.pl[q].benched && Some(q) != self.holder).collect();
        {
            let pl = &self.pl;
            vu_gd::sort::sort_custom(&mut others, |a, b| pl[*a].pos.distance_to(hp) < pl[*b].pos.distance_to(hp));
        }
        let room = if absf(hp.z as f64) > 2.0 { -signf(hp.z as f64) } else { 1.0 };
        for k in 0..others.len() {
            let q = others[k];
            self.pl[q].role = "lane".to_string();
            self.pl[q].legs = Arr::new();
            let at = hp + (if k == 0 {
                Vec3::new(d as f64 * BK_AHEAD, 0.0, clampf(self.pl[q].pos.z as f64 - hp.z as f64, -3.0, 3.0))
            } else {
                Vec3::new(d as f64 * BK_SIDE_AHEAD, 0.0, room * BK_SIDE)
            });
            let ap = self.in_field_(at);
            self.bk_lane.set(Key::P(q), ap);
            self.bk_left.set(Key::P(q), BK_RECUT);
        }
    }

    pub fn human_attacks_(&mut self) -> bool {
        ["offence", "leg_cut", "breakaway"].contains(&self.practice.as_str()) || CUT_DRILLS.contains(&self.practice.as_str()) || O_DRILLS.contains(&self.practice.as_str())
    }
    pub fn sd_cast_(&mut self, ins: Arr) {
        for tt in 0..2usize {
            for &p in self.teams[tt].clone().iter() {
                self.pl[p].benched = true;
                self.pl[p].mark = None;
                self.pl[p].steer = Vec3::ZERO;
                self.pl[p].vel = Vec3::ZERO;
                self.pl[p].legs = Arr::new();
                self.pl[p].pos = Vec3::new(-30.0 + 4.0 * self.pl[p].idx as f64, 0.0, (field::HALF_W + 40.0) * (if tt == 0 { 1.0 } else { -1.0 }));
                self.pl[p].goal = self.pl[p].pos;
            }
        }
        for v in ins.items() {
            let p = v.p().unwrap();
            self.pl[p].benched = false;
        }
    }
    pub fn sd_throw_(&mut self, to: Option<PId>, kind: &str) {
        if self.holder.is_none() || self.pending.is_some() || self.windup_left > 0.0 {
            return;
        }
        let to = to.unwrap();
        let h = self.holder.unwrap();
        let k = if kind != "" { kind.to_string() } else { let tp = self.pl[to].pos; self.side_throw(tp) };
        let mut opts = Dict::new();
        if self.pl[to].pos.distance_to(self.pl[h].pos) > HUCK_LEN * 0.6 {
            opts = dict! {"huck" => true};
        }
        let hpos = self.pl[h].pos;
        let tgt = self.lead_for(Some(to), &k, opts.clone());
        let r = match self.user_release_(hpos, tgt, &k, opts, true) {
            Some(r) => r,
            None => return,
        };
        let w = self.windup_of(&k);
        self.meet_(r.clone(), Some(to), w);
        self.start_throw_(r, Some(to));
    }
    pub fn sd_start_(&mut self) {
        self.tp_save_();
        let t = if self.human_attacks_() { self.human_team } else { 1 - self.human_team };
        self.offence = t;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        self.defence[ou] = "person".to_string();
        let pa = |v: &Vec<PId>, a: usize, b: usize| -> Vec<PId> { v[a..b.min(v.len())].to_vec() };
        match self.practice.clone().as_str() {
            "walk_def" => {
                let ins = arr![Some(self.teams[tu][0]), Some(self.teams[tu][1]), Some(self.teams[ou][0])];
                self.sd_cast_(ins);
            }
            "deep_def" | "deep_cut" => {
                let ins = arr![Some(self.teams[tu][0]), Some(self.teams[tu][1]), Some(self.teams[ou][0])];
                self.sd_cast_(ins);
                self.dp_best = 0.0;
            }
            "wall" | "wall_throw" => {
                let ins = arr![Some(self.teams[tu][0]), Some(self.teams[tu][1]), Some(self.teams[ou][0]), Some(self.teams[ou][1]), Some(self.teams[ou][2])];
                self.sd_cast_(ins);
                self.wl_spread = WL_SPREAD;
                self.wl_best = 0.0;
            }
            "cup_pop" | "cup_def" => {
                self.defence[ou] = "zone".to_string();
                self.zone_no_shut = true;
                let mut v = pa(&self.teams[tu], 0, 4);
                v.extend(pa(&self.teams[ou], 0, 3));
                self.sd_cast_(Arr::from_vec(v.into_iter().map(Var::P).collect()));
            }
            "trap" | "trap_o" | "lanes" | "lanes_o" | "pepper" => {
                let mut v = pa(&self.teams[tu], 0, 3);
                v.extend(pa(&self.teams[ou], 0, 3));
                self.sd_cast_(Arr::from_vec(v.into_iter().map(Var::P).collect()));
            }
            "triangle" => {
                let mut v = pa(&self.teams[tu], 0, 4);
                v.extend(pa(&self.teams[ou], 0, 4));
                self.sd_cast_(Arr::from_vec(v.into_iter().map(Var::P).collect()));
            }
            "gates" | "gates_o" | "box3" | "box3_o" => {
                let mut v = pa(&self.teams[tu], 0, 3);
                v.extend(pa(&self.teams[ou], 0, 3));
                self.sd_cast_(Arr::from_vec(v.into_iter().map(Var::P).collect()));
                self.gb_pitch_();
                self.gb_rep = 0;
            }
            "cupmove" | "cupmove_o" => {
                self.defence[ou] = "zone".to_string();
                let mut v = self.teams[tu].clone();
                v.extend(self.teams[ou].clone());
                self.sd_cast_(Arr::from_vec(v.into_iter().map(Var::P).collect()));
            }
            "wzone" => {
                self.defence = vec!["zone".to_string(), "zone".to_string()];
                let mut v = self.teams[tu].clone();
                v.extend(self.teams[ou].clone());
                self.sd_cast_(Arr::from_vec(v.into_iter().map(Var::P).collect()));
                self.wz_rep = 0;
            }
            "swings" => {
                let v = pa(&self.teams[tu], 0, 4);
                self.sd_cast_(Arr::from_vec(v.into_iter().map(Var::P).collect()));
                self.tp_stats = dict! {"throws" => 0, "hits" => 0, "streak" => 0, "best" => 0};
                self.tp_turn = 0;
                self.tp_scores = Arr::new();
                if self.practice_two {
                    self.tp_scores = arr![dict! {"stats" => self.tp_stats.clone(), "score" => self.pr_score.clone()},
                        dict! {"stats" => dict! {"throws" => 0, "hits" => 0, "streak" => 0, "best" => 0}, "score" => dict! {"hits" => 0, "misses" => 0}}];
                }
            }
            _ => {}
        }
        self.practice_reset();
        let msg = match self.practice.as_str() {
            "swings" => "Swings: four handlers across the field. Swing it along with forehands, then back with backhands",
            "cup_pop" => "Against the cup: three handlers, a cup of three, a popper downfield. Swing it, and get it to the popper",
            "cup_def" => "In the cup: three of you round the disc. Keep it from the popper downfield",
            "wall" => "The wall: you are its middle. The receiver goes to any gap; a block spreads the wall, a catch closes it",
            "wall_throw" => "Through the wall: find the gap to your receiver. A block spreads the wall, a catch closes it",
            "trap" => "The sideline trap: three of you against three handlers. When the disc reaches a sideline, trap it there: no ground, no swing back",
            "trap_o" => "Out of the trap: three handlers against three. Gain ground, or work it off the trapped sideline and across the full width",
            "lanes" => "In the lanes: the mark and two in the lanes in front. Keep the disc from getting ahead of you",
            "lanes_o" => "Up the line: three handlers against the mark and two in the lanes. Gain ground with your cuts up the line",
            "pepper" => "The peppermill: two cutters. Let the first cuts go; throw the one coming back under, or the one going away",
            "triangle" => "Triangle cuts: three cutters running the pattern. Every cut is a throw on: hit the open one",
            "gates" => "Gates: two of you against three, a third in at halfway. Hold them off till she comes, or get the turn",
            "gates_o" => "Through the gates: three of you against two, a third in once the disc is past halfway. Get it over the finish",
            "box3" => "Three boxes: each of you held to your box. Work as one to slow them; a turn if you can",
            "box3_o" => "Past the boxes: three of you, a defender held in each box. Get it over the finish",
            "cupmove" => "Cup movement: a zone, the disc trapped on the line. When it gets out, move across as a cup to keep it from the middle, and trap it again",
            "cupmove_o" => "Out of the trap: against a zone, trapped on the line. Get it off the line and keep it moving: don't get trapped again",
            "wzone" => "The whole zone game: seven a side, both in the zone. After a turnover, wait till their zone is set",
            "walk_def" => "Walking, defence: you guard the receiver, seen from your own eyes. She starts 3 to 8 m in front of the thrower and walks slowly to get behind you; keep her and the thrower both in sight. Turn away from the thrower and it goes into the space",
            "deep_def" => "Deep defence: you are the last one back. Push in towards the thrower, as far off her as you dare; when it goes up, get back and make the play",
            "deep_cut" => "Deep cut: her defender plays in front of you. Go deep when you are ready: the throw comes as you go",
            other => panic!("sd_start: no practice {other}"),
        };
        self.say(msg);
    }
    pub fn sd_reset_(&mut self, base: Vec3) {
        self.sd_t0 = self.clock;
        match self.practice.clone().as_str() {
            "walk_def" => self.wd_reset_(base),
            "deep_def" | "deep_cut" => self.dp_reset_(),
            "wall" | "wall_throw" => self.wl_reset_(),
            "cup_pop" | "cup_def" => self.cp_reset_(),
            "swings" => self.bs_reset_(),
            "trap" | "trap_o" | "lanes" | "lanes_o" => self.hd_reset_(),
            "pepper" | "triangle" => self.pt_reset_(),
            "gates" | "gates_o" | "box3" | "box3_o" => self.gb_reset_(),
            "cupmove" | "cupmove_o" => self.cm_reset_(),
            "wzone" => self.wz_reset_(),
            _ => {}
        }
    }
    pub fn sd_hold_(&mut self, dt: f64) -> bool {
        let hum_holds = match self.holder {
            Some(h) => self._hum.has(Key::P(h)),
            None => false,
        };
        if self.pr_result != "" || (self.multi() && hum_holds) {
            return false;
        }
        let pr = self.practice.clone();
        let pr = pr.as_str();
        if pr == "walk_def" {
            return self.wd_hold_(dt);
        }
        if DEEP_DRILLS.contains(&pr) {
            return self.dp_hold_(dt);
        }
        if pr == "wall" || pr == "wall_throw" {
            return self.wl_hold_(dt);
        }
        if pr == "cup_pop" || pr == "cup_def" {
            return self.cp_hold_(dt);
        }
        if HD_DRILLS.contains(&pr) {
            return self.hd_hold_(dt);
        }
        if PT_DRILLS.contains(&pr) {
            return self.pt_hold_(dt);
        }
        if GB_DRILLS.contains(&pr) {
            return self.gb_hold_(dt);
        }
        if CM_DRILLS.contains(&pr) {
            return self.cm_hold_(dt);
        }
        if pr == "wzone" {
            return self.wz_hold_(dt);
        }
        false
    }
    pub fn sd_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        let pr = self.practice.clone();
        let pr = pr.as_str();
        if pr == "walk_def" {
            return self.wd_goal_(p);
        }
        if DEEP_DRILLS.contains(&pr) {
            return self.dp_goal_(p, dt);
        }
        if pr == "wall" || pr == "wall_throw" {
            return self.wl_goal_(p, dt);
        }
        if pr == "swings" {
            return self.bs_goal_(p, dt);
        }
        if HD_DRILLS.contains(&pr) {
            return self.hd_goal_(p, dt);
        }
        if PT_DRILLS.contains(&pr) {
            return self.pt_goal_(p, dt);
        }
        if GB_DRILLS.contains(&pr) {
            return self.gb_goal_(p, dt);
        }
        false
    }
    pub fn sd_caught_(&mut self, p: Option<PId>) -> bool {
        let pr = self.practice.clone();
        let pr = pr.as_str();
        if pr == "walk_def" {
            self.pr_count_(false);
            let why = self.wd_why.clone();
            self.pr_result = match why.as_str() {
                "behind" => "CAUGHT: she walked behind you, out of your sight. Stand so you see her and the thrower both",
                "turned" => "CAUGHT: you turned to her, and it went into the space. Keep the thrower in sight too",
                _ => "CAUGHT",
            }
            .to_string();
            self.holder = p;
            let pp = self.pl[p.unwrap()].pos;
            self.disc.pos = pp + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        if DEEP_DRILLS.contains(&pr) {
            let hit = pr == "deep_cut";
            self.pr_count_(hit);
            self.pr_result = if hit {
                format!("CAUGHT deep: her defender was {:.0} m off you as it went up", self.dp_gap)
            } else {
                format!("CAUGHT: you were {:.0} m off her as it went up", self.dp_gap)
            };
            if !hit && self.dp_best > 0.0 {
                let add = format!(" (your best D: from {:.0} m)", self.dp_best);
                self.pr_result += &add;
            }
            self.holder = p;
            let pp = self.pl[p.unwrap()].pos;
            self.disc.pos = pp + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        if pr == "wall" || pr == "wall_throw" {
            let s0 = self.wl_spread;
            if crate::fixes::wall_over_no_score() {
                if let Some((h, z, reach, over)) = self.wl_crossing_() {
                    self.wl_cross = (h, z);
                    if std::env::var("VU_WALL_LOG").is_ok() {
                        eprintln!("wall crossing: height {:.2} m, lateral z {:.2} m, reach {:.2} m, {}", h, z, reach, if over { "OVER" } else { "through/round" });
                    }
                    if over {
                        self.pr_result = format!("Over the wall: doesn't count. Go round an end or through a gap (the disc crossed at {:.1} m; the wall reaches {:.1} m)", h, reach);
                        self.holder = p;
                        let pp = self.pl[p.unwrap()].pos;
                        self.disc.pos = pp + Vec3::new(0.0, 1.0, 0.0);
                        self.disc.vel = Vec3::ZERO;
                        self.end_possession_();
                        self.set_phase(Phase::GOAL);
                        return true;
                    }
                }
            }
            self.wl_spread = maxf(WL_MIN, self.wl_spread - WL_STEP);
            self.pr_count_(pr == "wall_throw");
            self.pr_result = format!("CAUGHT through the wall at {:.1} m apart: it closes to {:.1} m", s0, self.wl_spread);
            self.holder = p;
            let pp = self.pl[p.unwrap()].pos;
            self.disc.pos = pp + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        if (pr == "cup_pop" || pr == "cup_def") && p == Some(self.teams[self.offence as usize][3]) {
            self.pr_count_(pr == "cup_pop");
            self.pr_result = if pr == "cup_pop" { "POPPED: the popper has it" } else { "THROUGH: the popper has it" }.to_string();
            self.holder = p;
            let pp = self.pl[p.unwrap()].pos;
            self.disc.pos = pp + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        if pr == "swings" {
            self.bs_caught_(p);
            return true;
        }
        if HD_DRILLS.contains(&pr) {
            self.hd_caught_(p);
            return true;
        }
        if PT_DRILLS.contains(&pr) {
            self.pt_caught_(p);
            return true;
        }
        if GB_DRILLS.contains(&pr) {
            self.gb_caught_(p);
            return true;
        }
        if CM_DRILLS.contains(&pr) || pr == "wzone" {
            if self.sd_scored_(p) {
                return true;
            }
            if CM_DRILLS.contains(&pr) {
                self.cm_caught_(p);
            }
            return false;
        }
        false
    }
    pub fn sd_turnover_(&mut self) -> String {
        let pr = self.practice.clone();
        let pr = pr.as_str();
        if pr == "deep_def" {
            self.dp_best = maxf(self.dp_best, self.dp_gap);
            return format!(" (you were {:.0} m off her as it went up; your best: {:.0} m)", self.dp_gap, self.dp_best);
        }
        if pr == "deep_cut" {
            return format!(" (her defender was {:.0} m off you as it went up)", self.dp_gap);
        }
        if CM_DRILLS.contains(&pr) {
            return self.cm_tally_();
        }
        if pr == "wall" || pr == "wall_throw" {
            let s0 = self.wl_spread;
            self.wl_best = maxf(self.wl_best, s0);
            self.wl_spread = minf(WL_MAX, self.wl_spread + WL_STEP);
            return format!(" (the wall {:.1} m apart: it spreads to {:.1} m)", s0, self.wl_spread);
        }
        if pr == "swings" && self.tp_turns() {
            self.tp_next_turn_();
        }
        String::new()
    }
    pub fn walk_only(&self, p: PId) -> bool {
        self.offence >= 0 && WALK_DRILLS.contains(&self.practice.as_str()) && self.teams[self.offence as usize].get(1) == Some(&p)
    }
    pub fn walk_pace(&self, p: PId) -> f64 {
        MR_WALK * self.pl[p].speed
    }
    pub fn wd_reset_(&mut self, base: Vec3) {
        let t = self.offence;
        let tu = t as usize;
        let ou = (1 - t) as usize;
        let d = self.dir[tu];
        let bz = clampf(base.z as f64, -6.0, 6.0) * 0.5 + self.rng.randf_range(-3.0, 3.0);
        let base = Vec3::new(d as f64 * -10.0, 0.0, bz);
        self.tp_spot = base;
        let th = self.teams[tu][0];
        let r = self.teams[tu][1];
        let me = self.teams[ou][0];
        self.pl[th].pos = base;
        self.pl[th].goal = base;
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        let (at, side) = (WD_AT, WALK_SIDE);
        let rx = d as f64 * self.rng.randf_range(at[0], at[1]);
        let rz = self.rng.randf_range(-side, side);
        self.pl[r].pos = self.in_field_(base + Vec3::new(rx, 0.0, rz));
        self.pl[r].role = "stack".to_string();
        self.pl[r].legs = Arr::new();
        self.pl[r].chain = RECUT_MAX;
        self.pl[me].mark = Some(r);
        self.pl[r].mark = Some(me);
        self.pl[me].role = "guard".to_string();
        let (rp, tp) = (self.pl[r].pos, self.pl[th].pos);
        let line = Vec3::new(rp.x as f64 - tp.x as f64, 0.0, rp.z as f64 - tp.z as f64).normalized();
        self.pl[me].pos = self.in_field_(rp + line * WD_OFF);
        let mp = self.pl[me].pos;
        self.pl[me].gaze = Vec3::new(tp.x as f64 - mp.x as f64, 0.0, tp.z as f64 - mp.z as f64).normalized();
        self.pl[me].glance_left = 0.0;
        self.pl[me].mark_unseen = 0.0;
        for p in [th, r, me] {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
        }
        self.cutter_seat = None;
        self.cut_only = arr![Some(r)];
        self.human = Some(me);
        self.wd_unseen = 0.0;
        self.wd_turned = 0.0;
        self.wd_why = String::new();
        self.say("Watch them both: the thrower and your receiver");
    }
    pub fn wd_hold_(&mut self, dt: f64) -> bool {
        if self.pending.is_some() || self.windup_left > 0.0 {
            return false;
        }
        let off_t = self.offence as usize;
        let r = self.teams[off_t][1];
        let me = self.teams[1 - off_t][0];
        let h = self.holder.unwrap();
        self.hold_time += dt;
        self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
        if self.hold_time < WD_SET {
            self.pl[r].steer = Vec3::ZERO;
            self.pl[r].goal = self.pl[r].pos;
            return true;
        }
        let (mp, mg, rp) = (self.pl[me].pos, self.pl[me].gaze, self.pl[r].pos);
        let mut behind = mp - mg * WD_BEHIND;
        let to_b = Vec3::new(behind.x as f64 - rp.x as f64, 0.0, behind.z as f64 - rp.z as f64);
        let to_me = Vec3::new(mp.x as f64 - rp.x as f64, 0.0, mp.z as f64 - rp.z as f64);
        if to_b.length() > 0.5 && to_me.dot(to_b.normalized()) > 0.0 && (to_me - to_b.normalized() * to_me.dot(to_b.normalized())).length() < WD_ROUND {
            let mut side = mg.cross(Vec3::UP);
            side = side * (if side.dot(rp - mp) >= 0.0 { 1.0 } else { -1.0 });
            behind = mp + side * WD_ROUND - mg * 1.0;
        }
        let hp = self.pl[h].pos;
        let mut off = Vec3::new(behind.x as f64 - hp.x as f64, 0.0, behind.z as f64 - hp.z as f64);
        if off.length() < 0.1 {
            off = Vec3::new(self.dir[off_t] as f64, 0.0, 0.0);
        }
        off = off.normalized() * clampf(off.length(), WD_ROOM[0], WD_ROOM[1]);
        let mut to = self.in_field_(hp + off) - rp;
        to.y = 0.0;
        self.pl[r].steer = if to.length() > 0.3 { to.normalized() * MR_WALK * clampf(to.length(), 0.5, 1.0) } else { Vec3::ZERO };
        if self.pl[r].steer.length_squared() < 0.01 {
            self.pl[r].steer = Vec3::ZERO;
            self.pl[r].goal = self.pl[r].pos;
        }
        self.wd_unseen = if self.in_view(Some(me), rp) { 0.0 } else { self.wd_unseen + dt };
        self.wd_turned = if self.in_view(Some(me), hp) { 0.0 } else { self.wd_turned + dt };
        if self.wd_turned >= WD_TURNED {
            let mut away = Vec3::new(rp.x as f64 - mp.x as f64, 0.0, rp.z as f64 - mp.z as f64);
            away = if away.length() > 0.3 { away.normalized() } else { Vec3::new(self.dir[off_t] as f64, 0.0, 0.0) };
            let spot = self.in_field_(rp + away * WD_SPACE_WALK);
            self.wd_why = "turned".to_string();
            self.pl[r].steer = Vec3::ZERO;
            let k = self.side_throw(spot);
            if let Some(rel) = self.user_release_(hp, spot, &k, Dict::new(), true) {
                let w = self.windup_of(&k);
                self.meet_(rel.clone(), Some(r), w);
                self.start_throw_(rel, Some(r));
                return false;
            }
        }
        if self.wd_unseen >= WD_UNSEEN && rp.distance_to(hp) >= self.mr_near() {
            self.wd_why = "behind".to_string();
            self.pl[r].steer = Vec3::ZERO;
            self.sd_throw_(Some(r), "");
            return false;
        }
        if self.hold_time > WD_TIME {
            self.pr_count_(true);
            self.pr_result = format!("YOU SAW THEM BOTH for {:.0} s: no throw was on", WD_TIME);
            self.pl[r].steer = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        true
    }
    pub fn wd_goal_(&mut self, p: Option<PId>) -> bool {
        if self.phase != Phase::HOLD || self.holder.is_none() {
            return false;
        }
        let r = self.teams[self.offence as usize][1];
        if self.is_h_(p) || (p == Some(r) && self.pl[r].role != "receive") {
            let q = p.unwrap();
            self.pl[q].goal = self.pl[q].pos;
            self.pl[q].sprint = false;
            return true;
        }
        false
    }
    pub fn dp_reset_(&mut self) {
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu];
        let bz = self.rng.randf_range(-3.0, 3.0);
        let base = Vec3::new(d as f64 * DP_BASE, 0.0, bz);
        self.tp_spot = base;
        let th = self.teams[tu][0];
        let b = self.teams[tu][1];
        let df = self.teams[ou][0];
        self.pl[th].pos = base;
        self.pl[th].goal = base;
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        let bx = d as f64 * self.rng.randf_range(DP_AT[0], DP_AT[1]);
        let bzz = self.rng.randf_range(-5.0, 5.0);
        self.pl[b].pos = self.in_field_(base + Vec3::new(bx, 0.0, bzz));
        self.pl[b].role = "stack".to_string();
        self.pl[b].chain = RECUT_MAX;
        self.pl[b].legs = Arr::new();
        self.dp_dare = self.rng.randf_range(DP_DARE[0], DP_DARE[1]);
        let bp = self.pl[b].pos;
        self.pl[df].pos = self.in_field_(bp - Vec3::new(d as f64 * (if self.practice == "deep_def" { DP_START } else { self.dp_dare }), 0.0, signf(bp.z as f64) * 1.0));
        self.pl[df].mark = Some(b);
        self.pl[b].mark = Some(df);
        self.pl[df].role = "guard".to_string();
        for p in [th, b, df] {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
        }
        self.dp_run_t = -1.0;
        self.dp_gap = 0.0;
        self.cutter_seat = None;
        self.cut_only = arr![Some(b)];
        self.human = None;
        if self.practice == "deep_def" {
            self.human = Some(df);
            if self.human_team2 >= 0 {
                self.cutter_seat = Some(b);
                self.pl[b].role = "seat".to_string();
            }
        } else {
            self.cutter_seat = Some(b);
            self.pl[b].role = "seat".to_string();
            self.human = if self.human_team2 >= 0 { Some(df) } else { None };
        }
        let msg = format!("Set up: {:.0} s", DP_SET);
        self.say(&msg);
    }
    pub fn dp_hold_(&mut self, dt: f64) -> bool {
        if self.pending.is_some() || self.windup_left > 0.0 {
            return false;
        }
        let off_t = self.offence as usize;
        let d = self.dir[off_t];
        let b = self.teams[off_t][1];
        let df = self.teams[1 - off_t][0];
        let h = self.holder.unwrap();
        self.hold_time += dt;
        self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
        let since = self.hold_time - DP_SET;
        if since < 0.0 {
            return true;
        }
        if self.dp_run_t < 0.0 {
            if Some(b) == self.cutter_seat {
                if self.pl[b].vel.x as f64 * d as f64 > DP_GO {
                    self.dp_run_t = self.clock;
                }
            } else {
                self.dp_run_t = self.clock;
                self.pl[b].role = "cut".to_string();
                let (bp, dp) = (self.pl[b].pos, self.pl[df].pos);
                let to = self.in_field_(bp + Vec3::new(d as f64 * DP_RUN, 0.0, signf(bp.z as f64 - dp.z as f64) * 3.0));
                self.pl[b].legs = arr![dict! {"to" => to, "t" => 6.0}];
                self.pl[b].goal = self.pl[b].legs.at(0).dict().at("to").v3();
                self.say("She goes deep");
            }
        }
        if (self.dp_run_t >= 0.0 && self.clock - self.dp_run_t >= DP_LOOK) || since > DP_WAIT {
            let (bp, dp) = (self.pl[b].pos, self.pl[df].pos);
            self.dp_gap = Vec3::new(dp.x as f64 - bp.x as f64, 0.0, dp.z as f64 - bp.z as f64).length();
            self.sd_throw_(Some(b), "");
            return false;
        }
        true
    }
    pub fn dp_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        if self.phase != Phase::HOLD || self.holder.is_none() {
            return false;
        }
        let off_t = self.offence as usize;
        let d = self.dir[off_t];
        let b = self.teams[off_t][1];
        if p == Some(b) && self.pl[b].role != "receive" {
            if !self.run_legs_(p, dt) {
                self.pl[b].goal = self.pl[b].pos;
            }
            return true;
        }
        if self.is_h_(p) && self.practice == "deep_def" {
            let q = p.unwrap();
            self.pl[q].goal = self.pl[q].pos;
            self.pl[q].sprint = false;
            return true;
        }
        if p == Some(self.teams[1 - off_t][0]) && self.practice == "deep_cut" {
            let q = p.unwrap();
            let bp = self.pl[b].pos;
            self.pl[q].goal = self.in_field_(bp - Vec3::new(d as f64 * self.dp_dare, 0.0, signf(bp.z as f64) * 1.0));
            self.pl[q].sprint = self.pl[q].pos.distance_to(self.pl[q].goal) > 1.0;
            return true;
        }
        false
    }
    pub fn wl_reset_(&mut self) {
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu];
        let bz = self.rng.randf_range(-3.0, 3.0);
        let base = Vec3::new(d as f64 * -10.0, 0.0, bz);
        self.tp_spot = base;
        let th = self.teams[tu][0];
        let b = self.teams[tu][1];
        self.pl[th].pos = base;
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        self.pl[b].pos = base + Vec3::new(d as f64 * WL_AT, 0.0, 0.0);
        self.pl[b].role = "stack".to_string();
        self.pl[b].legs = Arr::new();
        self.wl_mid_z = base.z as f64;
        self.wl_reset_left = 1.0 / MR_RESETS;
        self.wl_x = base.x as f64 + d as f64 * WL_AT * WL_LINE;
        for k in 0..3usize {
            let q = self.teams[ou][k];
            self.pl[q].pos = Vec3::new(self.wl_x, 0.0, base.z as f64 + (k as i64 - 1) as f64 * self.wl_spread);
            self.pl[q].mark = Some(b);
        }
        for p in [th, b, self.teams[ou][0], self.teams[ou][1], self.teams[ou][2]] {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
        }
        self.wl_left = 0.0;
        self.wl_off = 0.0;
        self.cut_only = arr![Some(b)];
        self.human = None;
        if self.practice == "wall" || self.human_team2 >= 0 {
            self.human = Some(self.teams[ou][1]);
        }
        let msg = format!("The wall: {:.1} m apart", self.wl_spread);
        self.say(&msg);
    }
    pub fn wl_mid_(&mut self) -> Option<PId> {
        Some(self.teams[(1 - self.offence) as usize][1])
    }
    pub fn wl_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        let off_t = self.offence as usize;
        let ou = 1 - off_t;
        let pu = p.unwrap();
        let idx_in_def = self.teams[ou].iter().position(|&x| x == pu).map_or(-1i64, |k| k as i64);
        if self.phase == Phase::FLIGHT && self.pl[pu].team != self.offence && idx_in_def < 3 {
            if self.is_h_(p) && self.pl[pu].steer.length_squared() >= 0.01 {
                return false;
            }
            let through = (self.disc.pos.x as f64 - self.wl_x) * self.dir[off_t] as f64 > 0.3;
            self.pl[pu].goal = self.pl[pu].pos;
            self.pl[pu].sprint = false;
            if !through && self.release.is_some() && self.disc.time >= WL_REACT {
                let cross = self.wl_cross_();
                if cross != Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY) && absf(cross.z as f64 - self.pl[pu].pos.z as f64) < 3.0 {
                    self.pl[pu].goal = Vec3::new(self.wl_x, 0.0, cross.z as f64);
                    self.pl[pu].sprint = true;
                }
            }
            return true;
        }
        if self.phase != Phase::HOLD || self.holder.is_none() {
            return false;
        }
        let h = self.holder.unwrap();
        let b = self.teams[off_t][1];
        let mid = self.wl_mid_().unwrap();
        if pu == b {
            if self.pl[pu].role == "receive" {
                return false;
            }
            self.wl_left -= dt;
            if self.wl_left <= 0.0 {
                self.wl_left = self.rng.randf_range(WL_MOVE[0], WL_MOVE[1]);
                let mut offs: Vec<f64> = vec![-1.5, -0.5, 0.5, 1.5];
                let key = self.wl_off / maxf(self.wl_spread, 0.1);
                if let Some(k) = offs.iter().position(|&x| x == key) {
                    offs.remove(k);
                }
                let ix = self.rng.randi() % offs.len() as i64;
                self.wl_off = offs[ix as usize] * self.wl_spread;
            }
            let hp = self.pl[h].pos;
            let at_wall = self.pl[mid].pos.z as f64 + self.wl_off;
            let z = hp.z as f64 + (at_wall - hp.z as f64) / WL_LINE;
            self.pl[pu].goal = self.in_field_(Vec3::new(hp.x as f64 + self.dir[off_t] as f64 * WL_AT, 0.0, z));
            self.pl[pu].sprint = self.pl[pu].pos.distance_to(self.pl[pu].goal) > 1.5;
            return true;
        }
        if self.pl[pu].team != self.offence && idx_in_def < 3 {
            if pu == mid {
                if self.is_h_(p) {
                    self.pl[pu].goal = self.pl[pu].pos;
                    self.pl[pu].sprint = false;
                    return true;
                }
                self.wl_reset_left -= dt;
                if self.wl_reset_left <= 0.0 {
                    self.wl_reset_left = 1.0 / MR_RESETS;
                    let (hp, bp) = (self.pl[h].pos, self.pl[b].pos);
                    self.wl_mid_z = hp.z as f64 + (bp.z as f64 - hp.z as f64) * WL_LINE;
                }
                self.pl[pu].goal = Vec3::new(self.wl_x, 0.0, self.wl_mid_z);
            } else {
                let side = if pu == self.teams[ou][0] { -1.0 } else { 1.0 };
                self.pl[pu].goal = Vec3::new(self.wl_x, 0.0, self.pl[mid].pos.z as f64 + side * self.wl_spread);
            }
            let g = self.pl[pu].goal;
            self.pl[pu].goal = self.in_field_(g);
            self.pl[pu].sprint = self.pl[pu].pos.distance_to(self.pl[pu].goal) > 1.0;
            return true;
        }
        false
    }
    pub fn wl_cross_(&mut self) -> Vec3 {
        let d = self.dir[self.offence as usize];
        let path = self.release.as_ref().unwrap().borrow().path.clone();
        for e in path.iter() {
            let at = e.1;
            if (at.x as f64 - self.wl_x) * d as f64 >= 0.0 {
                return Vec3::new(at.x as f64, 0.0, at.z as f64);
            }
        }
        Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY)
    }
    pub fn wl_crossing_(&self) -> Option<(f64, f64, f64, bool)> {
        let d = self.dir[self.offence as usize] as f64;
        let rel = self.release.as_ref()?;
        let path = rel.borrow().path.clone();
        let mut prev: Option<Vec3> = None;
        for e in path.iter() {
            let at = e.1;
            if (at.x as f64 - self.wl_x) * d >= 0.0 {
                let (y, z) = match prev {
                    Some(a) if (at.x as f64 - a.x as f64).abs() > 1e-9 => {
                        let u = clampf((self.wl_x - a.x as f64) / (at.x as f64 - a.x as f64), 0.0, 1.0);
                        (a.y as f64 + (at.y as f64 - a.y as f64) * u, a.z as f64 + (at.z as f64 - a.z as f64) * u)
                    }
                    _ => (at.y as f64, at.z as f64),
                };
                let ou = (1 - self.offence) as usize;
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                let (mut near, mut nd) = (self.teams[ou][0], f64::INFINITY);
                for k in 0..3usize {
                    let q = self.teams[ou][k];
                    let qz = self.pl[q].pos.z as f64;
                    lo = minf(lo, qz);
                    hi = maxf(hi, qz);
                    if (qz - z).abs() < nd {
                        nd = (qz - z).abs();
                        near = q;
                    }
                }
                let reach = crate::throw_bundle::BLOCK_JUMP * self.pl[near].height;
                let inside = z >= lo - crate::throw_bundle::SHIELD_R && z <= hi + crate::throw_bundle::SHIELD_R;
                return Some((y, z, reach, inside && y > reach));
            }
            prev = Some(at);
        }
        None
    }
    pub fn wl_lane_(&mut self, b: Option<PId>) -> f64 {
        let h = self.holder.unwrap();
        let b = b.unwrap();
        let (hp, bp) = (self.pl[h].pos, self.pl[b].pos);
        let a = Vec3::new(hp.x as f64, 0.0, hp.z as f64);
        let e = Vec3::new(bp.x as f64, 0.0, bp.z as f64);
        let mut best = f64::INFINITY;
        for k in 0..3usize {
            let q = self.teams[(1 - self.offence) as usize][k];
            let qp = self.pl[q].pos;
            let c = Vec3::new(qp.x as f64, 0.0, qp.z as f64);
            let seg = e - a;
            let u = clampf((c - a).dot(seg) / maxf(seg.length_squared(), 0.01), 0.0, 1.0);
            best = minf(best, c.distance_to(a + seg * u));
        }
        best
    }
    pub fn wl_hold_(&mut self, dt: f64) -> bool {
        if self.is_human(self.offence) || self.pending.is_some() || self.windup_left > 0.0 {
            return false;
        }
        let h = self.holder.unwrap();
        self.hold_time += dt;
        self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
        let b = self.teams[self.offence as usize][1];
        if self.hold_time >= QUICK_LOOK && (self.wl_lane_(Some(b)) >= WL_CLEAR || self.hold_time > WL_TIME) {
            self.sd_throw_(Some(b), "");
            return false;
        }
        true
    }
    pub fn cp_reset_(&mut self) {
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu];
        let side = if self.rng.randf() < 0.5 { 1.0 } else { -1.0 };
        self.cp_line = d as f64 * -8.0;
        let a = self.teams[tu][0];
        self.pl[a].pos = Vec3::new(self.cp_line, 0.0, side * (field::pitch_w() - 2.0));
        let t1 = self.teams[tu][1];
        self.pl[t1].pos = Vec3::new(self.cp_line - d as f64 * 2.0, 0.0, side * 2.0);
        let t2 = self.teams[tu][2];
        self.pl[t2].pos = Vec3::new(self.cp_line, 0.0, -side * 12.0);
        let t3 = self.teams[tu][3];
        self.pl[t3].pos = Vec3::new(self.cp_line + d as f64 * (CP_BOX[0] + CP_BOX[1]) * 0.5, 0.0, 0.0);
        self.tp_spot = self.pl[a].pos;
        for k in 0..4usize {
            let p = self.teams[tu][k];
            self.pl[p].role = "stack".to_string();
            self.pl[p].legs = Arr::new();
        }
        for k in 0..3usize {
            let q = self.teams[ou][k];
            self.pl[q].zone_role = "cup".to_string();
            self.pl[q].role = "zone".to_string();
            self.pl[q].mark = None;
            self.pl[q].pos = self.pl[a].pos + Vec3::new(d as f64 * 3.0, 0.0, (k as i64 - 1) as f64 * 2.0);
        }
        self.disc.pos = self.pl[a].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(a));
        for k in 0..3usize {
            let q = self.teams[ou][k];
            let ap = self.pl[a].pos;
            self.pl[q].pos = if self.pl[q].role == "mark" { ap + self.mark_side() * MARK_DIST } else { self.zone_spot(Some(q), ap, d) };
        }
        let mut all: Vec<PId> = self.teams[tu][0..4].to_vec();
        all.extend(self.teams[ou][0..3].iter().copied());
        for p in all {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
        }
        self.cut_only = Arr::new();
        self.human = None;
        self.last_gain = 99.0;
        self.pick_human_();
    }
    pub fn cp_clamp_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        if Some(pu) != Some(self.teams[self.offence as usize][3]) || self.pl[pu].role == "receive" {
            return;
        }
        let d = self.dir[self.offence as usize];
        let lo = self.cp_line + d as f64 * CP_BOX[0];
        let hi = self.cp_line + d as f64 * CP_BOX[1];
        let g = self.pl[pu].goal;
        self.pl[pu].goal = Vec3::new(clampf(g.x as f64, minf(lo, hi), maxf(lo, hi)), 0.0, clampf(g.z as f64, -CP_BOX_W, CP_BOX_W));
    }
    pub fn cp_hold_(&mut self, dt: f64) -> bool {
        if self.clock - self.sd_t0 > CP_TIME {
            let hit = self.practice == "cup_def";
            self.pr_count_(hit);
            self.pr_result = format!("THE CUP HOLDS: no pop in {:.0} s", CP_TIME);
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        false
    }
    pub fn bs_reset_(&mut self) {
        let t = self.offence;
        let tu = t as usize;
        let d = self.dir[tu];
        let right = Vec3::new(d as f64, 0.0, 0.0).cross(Vec3::UP);
        let x = d as f64 * -8.0;
        self.bs_spots = Arr::new();
        for k in 0..4usize {
            let z = [-BS_Z[0], -BS_Z[1], BS_Z[1], BS_Z[0]][k];
            let ahead = if k == 0 || k == 3 { BS_AHEAD } else { 0.0 };
            self.bs_spots.push(Vec3::new(x + d as f64 * ahead, 0.0, 0.0) + right * z);
        }
        for k in 0..4usize {
            let p = self.teams[tu][k];
            self.pl[p].pos = self.bs_spots.at(k as i64).v3();
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
            self.pl[p].role = "stack".to_string();
            self.pl[p].legs = Arr::new();
        }
        self.tp_spot = self.bs_spots.at(0).v3();
        self.disc.pos = self.bs_spots.at(0).v3() + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        let first = self.teams[tu][0];
        self.take_(Some(first));
        self.bs_way = 1;
        self.bs_at = 0;
        self.bs_good = 0;
        self.cut_only = Arr::new();
        self.human = None;
        self.say("Swing it along: forehands out, backhands back");
    }
    pub fn bs_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        let pu = p.unwrap();
        if self.pl[pu].team != self.offence || self.pl[pu].role == "receive" || p == self.holder || self.bs_spots.is_empty() {
            return false;
        }
        let k = self.teams[self.offence as usize].iter().position(|&x| x == pu).map_or(-1i64, |k| k as i64);
        if k < 0 || k > 3 {
            return false;
        }
        self.pl[pu].goal = self.bs_spots.at(k).v3();
        self.pl[pu].sprint = self.pl[pu].pos.distance_to(self.pl[pu].goal) > 2.0;
        true
    }
    pub fn bs_caught_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        let k = self.teams[self.offence as usize].iter().position(|&x| x == pu).map_or(-1i64, |k| k as i64);
        let kind: String = match &self.release {
            Some(r) => r.borrow().kind.clone(),
            None => String::new(),
        };
        let right_hand = if self.bs_way > 0 { "forehand" } else { "backhand" };
        let next = k == self.bs_at + self.bs_way;
        let good = next && (kind == right_hand || kind == format!("low_{}", right_hand));
        if good {
            self.bs_good += 1;
            let msg = format!("{}: a {} swing", self.bs_good, right_hand);
            self.say(&msg);
        } else if !next {
            self.say("Not counted: to the next one along");
        } else {
            let msg = format!("Not counted: {}, a {}", if self.bs_way > 0 { "out it's forehands" } else { "back it's backhands" }, right_hand);
            self.say(&msg);
        }
        self.bs_at = k;
        if self.bs_way > 0 && self.bs_at >= 3 {
            self.bs_way = -1;
            self.say("Now back: backhands");
        }
        if self.bs_way < 0 && self.bs_at <= 0 {
            let hit = self.bs_good >= 6;
            self.pr_count_(hit);
            self.pr_result = if hit { "A LAP: all six swings the right throw".to_string() } else { format!("A LAP: {} of the six swings the right throw", self.bs_good) };
            self.holder = p;
            self.disc.pos = self.pl[pu].pos + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            if self.tp_turns() {
                self.tp_next_turn_();
            }
            return;
        }
        self.take_(p);
    }
    pub fn hd_trap_(&mut self) -> bool {
        self.practice == "trap" || self.practice == "trap_o"
    }
    pub fn hd_reset_(&mut self) {
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu];
        self.hd_x0 = d as f64 * -10.0;
        self.hd_trap = 0;
        self.hd_cut = Dict::new();
        self.hd_cutting = Dict::new();
        self.force[ou] = if self.hd_trap_() { "trap".to_string() } else { "forehand".to_string() };
        for k in 0..3usize {
            let a = self.teams[tu][k];
            self.pl[a].pos = Vec3::new(self.hd_x0 - (if k != 1 { d as f64 * 1.0 } else { 0.0 }), 0.0, HD_LANES[k]);
            self.pl[a].role = "stack".to_string();
            self.pl[a].legs = Arr::new();
            let c = self.clock + self.rng.randf_range(HD_CUT_EVERY[0], HD_CUT_EVERY[1]);
            self.hd_cut.set(Key::P(a), c);
        }
        let h = self.teams[tu][1];
        for k in 0..3usize {
            let q = self.teams[ou][k];
            let a = self.teams[tu][k];
            self.pl[q].mark = Some(a);
            self.pl[a].mark = Some(q);
            self.pl[q].pos = self.pl[a].pos + Vec3::new(d as f64 * 3.0, 0.0, 0.0);
        }
        self.tp_spot = self.pl[h].pos;
        self.disc.pos = self.pl[h].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(h));
        let m = self.teams[ou][1];
        self.pl[m].pos = self.pl[h].pos + self.mark_side() * MARK_DIST;
        let mut all: Vec<PId> = self.teams[tu][0..3].to_vec();
        all.extend(self.teams[ou][0..3].iter().copied());
        for p in all {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
        }
        self.cut_only = Arr::new();
        self.human = None;
        self.pick_human_();
    }
    pub fn hd_on_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        let mut dd: Vec<PId> = self.teams[(1 - self.offence) as usize][0..3].to_vec();
        {
            let pl = &self.pl;
            let pp = pl[pu].pos;
            vu_gd::sort::sort_custom(&mut dd, |a, b| pl[*a].pos.distance_to(pp) < pl[*b].pos.distance_to(pp));
        }
        if self.hd_trap_() && absf(self.pl[pu].pos.z as f64) > field::pitch_w() - HD_LINE {
            dd.rotate_right(1);
        }
        let rest: Vec<PId> = self.teams[self.offence as usize][0..3].iter().copied().filter(|&q| q != pu).collect();
        self.pl[dd[0]].mark = Some(pu);
        self.pl[pu].mark = Some(dd[0]);
        for k in 0..2usize {
            self.pl[dd[k + 1]].mark = Some(rest[k]);
            self.pl[rest[k]].mark = Some(dd[k + 1]);
        }
    }
    pub fn hd_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        if self.phase != Phase::HOLD || self.holder.is_none() {
            return false;
        }
        let pu = p.unwrap();
        let off_t = self.offence as usize;
        let d = self.dir[off_t];
        let h = self.pl[self.holder.unwrap()].pos;
        if self.pl[pu].team == self.offence {
            let idx = self.teams[off_t].iter().position(|&x| x == pu).map_or(-1i64, |k| k as i64);
            if self.pl[pu].role == "receive" || idx > 2 {
                return false;
            }
            if self.hd_cutting.has(Key::P(pu)) {
                let to = self.hd_cutting.at(Key::P(pu)).v3();
                self.pl[pu].goal = to;
                self.pl[pu].sprint = true;
                if self.pl[pu].pos.distance_to(to) < 1.0 || self.clock > self.hd_cut.at(Key::P(pu)).f() + 2.0 {
                    self.hd_cutting.erase(Key::P(pu));
                    let c = self.clock + self.rng.randf_range(HD_CUT_EVERY[0], HD_CUT_EVERY[1]);
                    self.hd_cut.set(Key::P(pu), c);
                }
                return true;
            }
            let rest: Vec<PId> = self.teams[off_t][0..3].iter().copied().filter(|&q| Some(q) != self.holder).collect();
            let inward = if absf(h.z as f64) > 3.0 {
                -signf(h.z as f64)
            } else {
                signf(self.pl[rest[0]].pos.z as f64 + self.pl[rest[1]].pos.z as f64 - 2.0 * h.z as f64 + 0.01)
            };
            let dump = Vec3::new(h.x as f64 - d as f64 * HD_DUMP.x as f64, 0.0, h.z as f64 + inward * HD_DUMP.y as f64);
            let mut swing = Vec3::new(h.x as f64 - d as f64 * 1.0, 0.0, h.z as f64 + inward * HD_SWING);
            if self.practice == "trap" && absf(h.z as f64) <= field::pitch_w() - HD_LINE {
                let w = field::pitch_w() - HD_TRAP_IN;
                swing.z = clampf(h.z as f64 + inward * HD_TRAP_SWING, -w, w) as f32;
            }
            let other = if rest[0] == pu { rest[1] } else { rest[0] };
            let (pp, op) = (self.pl[pu].pos, self.pl[other].pos);
            let mine_dump = pp.distance_to(dump) + op.distance_to(swing) <= pp.distance_to(swing) + op.distance_to(dump);
            self.pl[pu].goal = self.in_field_(if mine_dump { dump } else { swing });
            self.pl[pu].sprint = self.pl[pu].pos.distance_to(self.pl[pu].goal) > 2.0;
            if self.clock >= self.hd_cut.get(Key::P(pu), 0.0).f() && self.pl[pu].pos.distance_to(self.pl[pu].goal) < 2.0 {
                let to = self.in_field_(self.pl[pu].pos + Vec3::new(d as f64 * HD_UPLINE, 0.0, 0.0));
                self.hd_cutting.set(Key::P(pu), to);
            }
            return true;
        }
        let idx = self.teams[1 - off_t].iter().position(|&x| x == pu).map_or(-1i64, |k| k as i64);
        if idx > 2 || self.pl[pu].role == "mark" {
            return false;
        }
        if self.is_h_(p) && self.pl[pu].steer.length_squared() >= 0.01 {
            return false;
        }
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut spot = inf;
        let a = self.pl[pu].mark;
        if self.hd_trap_() {
            let side = signf(h.z as f64);
            if absf(h.z as f64) > field::pitch_w() - HD_LINE {
                let line = Vec3::new(h.x as f64 + d as f64 * 5.0, 0.0, side * (field::pitch_w() - 2.5));
                let inside = Vec3::new(h.x as f64 + d as f64 * 7.0, 0.0, h.z as f64 - side * 6.0);
                spot = if self.hd_nearer_(p, line, inside) { line } else { inside };
            } else {
                let l = Vec3::new(h.x as f64 + d as f64 * 4.0, 0.0, h.z as f64 - 5.0);
                let r = Vec3::new(h.x as f64 + d as f64 * 4.0, 0.0, h.z as f64 + 5.0);
                spot = if self.hd_nearer_(p, l, r) { l } else { r };
            }
        } else {
            if let Some(a) = a {
                let ap = self.pl[a].pos;
                if (ap.x as f64 - h.x as f64) * d as f64 > 2.0 {
                    spot = ap + Vec3::new(d as f64 * 1.2, 0.0, signf(h.z as f64 - ap.z as f64) * 0.6);
                } else {
                    let up = ap + Vec3::new(d as f64 * 6.0, 0.0, 0.0);
                    spot = h + (up - h) * 0.5;
                }
            }
        }
        if spot == inf {
            return false;
        }
        self.pl[pu].goal = self.in_field_(spot);
        self.pl[pu].sprint = self.pl[pu].pos.distance_to(self.pl[pu].goal) > 1.0;
        true
    }
    pub fn hd_nearer_(&mut self, p: Option<PId>, x: Vec3, y: Vec3) -> bool {
        let pu = p.unwrap();
        let mut o: Option<PId> = None;
        for &q in self.teams[(1 - self.offence) as usize][0..3].iter() {
            if q != pu && self.pl[q].role != "mark" {
                o = Some(q);
            }
        }
        let o = match o {
            Some(o) => o,
            None => return true,
        };
        let (pp, op) = (self.pl[pu].pos, self.pl[o].pos);
        pp.distance_to(x) + op.distance_to(y) <= pp.distance_to(y) + op.distance_to(x)
    }
    pub fn hd_hold_(&mut self, dt: f64) -> bool {
        if self.clock - self.sd_t0 > HD_TIME {
            let c = !self.human_attacks_();
            self.pr_count_(c);
            self.pr_result = format!("HELD: no ground in {:.0} s", HD_TIME);
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        false
    }
    pub fn hd_caught_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        let d = self.dir[self.offence as usize];
        let pp = self.pl[pu].pos;
        let gain = (pp.x as f64 - self.hd_x0) * d as f64;
        let near_line = absf(pp.z as f64) > field::pitch_w() - HD_LINE;
        let full = self.hd_trap_() && self.hd_trap != 0 && near_line && signf(pp.z as f64) != self.hd_trap as f64;
        if gain >= HD_GAIN || full {
            let c = self.human_attacks_();
            self.pr_count_(c);
            self.pr_result = if gain >= HD_GAIN { format!("GROUND: caught {:.0} m up the field", gain) } else { "THE FULL WIDTH: off the trap and across".to_string() };
            self.holder = p;
            self.disc.pos = pp + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return;
        }
        if near_line {
            self.hd_trap = signf(pp.z as f64) as i64;
        }
        self.hd_on_(p);
        self.take_(p);
    }
    pub fn gb_dims_(&mut self) -> Arr {
        let sq: [f64; 2] = if self.gb_gates_() { GT_SQ } else { BX_SQ };
        arr![(sq[0] + GB_STRIP) * self.gb_scale, sq[1] * self.gb_scale, sq[0] * self.gb_scale]
    }
    pub fn gb_split_(&mut self) -> f64 {
        BX_SPLIT_SQ * self.gb_scale
    }
    pub fn gb_gates_(&mut self) -> bool {
        self.practice == "gates" || self.practice == "gates_o"
    }
    pub fn ss_on_(&mut self) -> bool {
        GB_DRILLS.contains(&self.practice.as_str()) || (self.pickup && self.small_game)
    }
    pub fn ss_att_(&mut self) -> Arr {
        let o = self.offence as usize;
        if GB_DRILLS.contains(&self.practice.as_str()) {
            Arr::from_vec(self.teams[o][0..3].iter().map(|&q| Var::P(q)).collect())
        } else {
            Arr::from_vec(self.teams[o].iter().copied().filter(|&q| !self.pl[q].benched).map(Var::P).collect())
        }
    }
    pub fn ss_def_(&mut self) -> Arr {
        let o = (1 - self.offence) as usize;
        if GB_DRILLS.contains(&self.practice.as_str()) {
            let mut dd: Vec<PId> = self.teams[o][0..3].to_vec();
            if self.gb_gates_() && !self.gt_in {
                dd.remove(2);
            }
            return Arr::from_vec(dd.into_iter().map(Var::P).collect());
        }
        Arr::from_vec(self.teams[o].iter().copied().filter(|&q| !self.pl[q].benched).map(Var::P).collect())
    }
    pub fn gb_pitch_(&mut self) {
        let d = self.dir[self.offence as usize] as f64;
        if self.gb_gates_() {
            let g = self.gb_dims_();
            let (g0, g1, g2) = (g.at(0).f(), g.at(1).f(), g.at(2).f());
            field::set_pitch(g0, g1, g2, vec![(Vec3::new(0.0, 0.0, -g1), Vec3::new(0.0, 0.0, g1))]);
        } else {
            let b = self.gb_dims_();
            let w = b.at(1).f();
            let sp = self.gb_split_();
            let b0 = b.at(0).f();
            let b2 = b.at(2).f();
            field::set_pitch(b0, w, b2, vec![(Vec3::new(d * sp, 0.0, -w), Vec3::new(d * sp, 0.0, w)), (Vec3::new(-d * b2, 0.0, 0.0), Vec3::new(d * sp, 0.0, 0.0))]);
        }
    }
    pub fn gb_box_(&mut self, k: i64) -> Arr {
        let d = self.dir[self.offence as usize] as f64;
        let bd = self.gb_dims_();
        let w = bd.at(1).f();
        let x0 = if k < 2 { -bd.at(2).f() } else { self.gb_split_() };
        let x1 = if k < 2 { self.gb_split_() } else { bd.at(2).f() };
        let mut z0 = -w;
        let mut z1 = w;
        if k < 2 {
            let left = (k == 0) == (d > 0.0);
            z0 = if left { -w } else { 0.0 };
            z1 = if left { 0.0 } else { w };
        }
        arr![minf(x0 * d, x1 * d), maxf(x0 * d, x1 * d), z0, z1]
    }
    pub fn gb_box_dist_(&mut self, k: i64, v: Vec3) -> f64 {
        let b = self.gb_box_(k);
        let dx = maxf(maxf(b.at(0).f() - v.x as f64, v.x as f64 - b.at(1).f()), 0.0);
        let dz = maxf(maxf(b.at(2).f() - v.z as f64, v.z as f64 - b.at(3).f()), 0.0);
        Vec2::new(dx, dz).length()
    }
    pub fn gb_in_box_(&mut self, k: i64, v: Vec3, inset: f64) -> Vec3 {
        let b = self.gb_box_(k);
        Vec3::new(clampf(v.x as f64, b.at(0).f() + inset, b.at(1).f() - inset), v.y as f64, clampf(v.z as f64, b.at(2).f() + inset, b.at(3).f() - inset))
    }
    pub fn gb_reset_(&mut self) {
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu] as f64;
        self.gb_rep += 1;
        self.gt_in = false;
        self.gb_lane = Dict::new();
        self.gb_left = Dict::new();
        self.gb_think = 0.0;
        let start = -self.gb_dims_().at(2).f() + 1.0;
        for k in 0..3usize {
            let a = self.teams[tu][k];
            self.pl[a].pos = Vec3::new(d * start, 0.0, (k as i64 - 1) as f64 * 6.0);
            self.pl[a].role = "stack".to_string();
            self.pl[a].legs = Arr::new();
        }
        let dd: Vec<PId> = self.teams[ou][0..3].to_vec();
        for k in 0..3usize {
            let q = dd[k];
            if self.gb_gates_() {
                self.pl[q].pos = if k < 2 { Vec3::new(-d * 4.0, 0.0, if k == 0 { -4.0 } else { 4.0 }) } else { Vec3::new(0.0, 0.0, field::pitch_w() + 2.0) };
            } else {
                let b = self.gb_box_(k as i64);
                self.pl[q].pos = Vec3::new((b.at(0).f() + b.at(1).f()) * 0.5, 0.0, (b.at(2).f() + b.at(3).f()) * 0.5);
            }
            self.pl[q].mark = Some(self.teams[tu][k]);
        }
        let mut all: Vec<PId> = self.teams[tu][0..3].to_vec();
        all.extend(dd.iter().copied());
        for p in all {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
        }
        let h = self.teams[tu][1];
        self.tp_spot = self.pl[h].pos;
        self.disc.pos = self.pl[h].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.cut_only = Arr::new();
        self.human = None;
        self.take_(Some(h));
        if !self.human_attacks_() || self.human_team2 >= 0 {
            self.human = if self.gb_gates_() { Some(dd[0]) } else { Some(dd[((self.gb_rep - 1) % 3) as usize]) };
            self.human_kept = true;
            if !self.gb_gates_() {
                let msg = format!("Box {} is yours", (self.gb_rep - 1) % 3 + 1);
                self.say(&msg);
            }
        } else {
            self.pick_human_();
        }
        self.gb_assign_();
    }
    pub fn gb_assign_(&mut self) {
        if self.holder.is_none() {
            return;
        }
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu] as f64;
        let att: Vec<PId> = self.teams[tu][0..3].to_vec();
        let dd: Vec<PId> = self.teams[ou][0..3].to_vec();
        if self.gb_gates_() {
            let mut free: Vec<PId> = dd.iter().copied().filter(|&q| self.gt_in || q != dd[2]).collect();
            let mut targets: Vec<PId> = att.iter().copied().filter(|&a| Some(a) != self.holder).collect();
            if free.len() >= 3 {
                targets.push(self.holder.unwrap());
            }
            let hums: Vec<PId> = if self.multi() {
                free.iter().copied().filter(|&q| self.is_h_(Some(q))).collect()
            } else if self.human.is_some() && free.contains(&self.human.unwrap()) {
                vec![self.human.unwrap()]
            } else {
                Vec::new()
            };
            for hp in hums {
                if targets.is_empty() {
                    break;
                }
                let mut mine = targets[0];
                for &a in targets.iter() {
                    if self.pl[a].pos.distance_to(self.pl[hp].pos) < self.pl[mine].pos.distance_to(self.pl[hp].pos) {
                        mine = a;
                    }
                }
                self.pl[hp].mark = Some(mine);
                if let Some(k) = targets.iter().position(|&x| x == mine) {
                    targets.remove(k);
                }
                if let Some(k) = free.iter().position(|&x| x == hp) {
                    free.remove(k);
                }
            }
            let fa = Arr::from_vec(free.iter().map(|&q| Var::P(q)).collect());
            let ta = Arr::from_vec(targets.iter().map(|&q| Var::P(q)).collect());
            self.gb_pair_(fa, ta);
            if !self.gt_in {
                self.pl[dd[2]].mark = Some(if Some(att[0]) != self.holder { att[0] } else { att[2] });
            }
        } else {
            let claimed = Dict::new();
            for k in 0..3usize {
                let q = dd[k];
                let mut best: Option<PId> = None;
                let mut bs = 1e9;
                for &a in att.iter() {
                    let dist = self.gb_box_dist_(k as i64, self.pl[a].pos);
                    let sc = dist + (if claimed.has(Key::P(a)) { 3.0 } else { 0.0 }) + (if Some(a) == self.holder && dist > 0.0 { 4.0 } else { 0.0 }) - 0.05 * self.pl[a].pos.x as f64 * d;
                    if sc < bs {
                        bs = sc;
                        best = Some(a);
                    }
                }
                self.pl[q].mark = best;
                claimed.set(Key::P(best.unwrap()), true);
            }
        }
        for &q in dd.iter() {
            self.def_role_(Some(q));
        }
    }
    pub fn gb_pair_(&mut self, free: Arr, targets: Arr) {
        if free.is_empty() || targets.is_empty() {
            return;
        }
        let mut best = Arr::new();
        let mut best_cost = 1e18;
        for pv in self.gb_perms_(targets.clone()).items() {
            let perm = pv.arr();
            let mut cost = 0.0;
            for i in 0..mini(free.len() as i64, perm.len() as i64) {
                cost += self.pl[free.at(i).p().unwrap()].pos.distance_to(self.pl[perm.at(i).p().unwrap()].pos);
            }
            if cost < best_cost {
                best_cost = cost;
                best = perm;
            }
        }
        for i in 0..free.len() as i64 {
            let q = free.at(i).p().unwrap();
            if i < best.len() as i64 {
                self.pl[q].mark = best.at(i).p();
            } else {
                let mut near = targets.at(0).p().unwrap();
                for av in targets.items() {
                    let a = av.p().unwrap();
                    if self.pl[a].pos.distance_to(self.pl[q].pos) < self.pl[near].pos.distance_to(self.pl[q].pos) {
                        near = a;
                    }
                }
                self.pl[q].mark = Some(near);
            }
        }
    }
    pub fn gb_perms_(&mut self, a: Arr) -> Arr {
        if a.len() <= 1 {
            return arr![a.duplicate(false)];
        }
        let out = Arr::new();
        for i in 0..a.len() {
            let rest = a.duplicate(false);
            rest.remove_at(i);
            for rv in self.gb_perms_(rest).items() {
                let r = rv.arr();
                let n = Arr::new();
                n.push(a.at(i as i64));
                for x in r.items() {
                    n.push(x);
                }
                out.push(n);
            }
        }
        out
    }
    pub fn gb_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        let off_t = self.offence as usize;
        let d = self.dir[off_t] as f64;
        let pu = p.unwrap();
        if self.pl[pu].team != self.offence {
            if self.gb_gates_() && !self.gt_in && pu == self.teams[1 - off_t][2] {
                if self.disc.pos.x as f64 * d > 0.0 {
                    self.gt_in = true;
                    self.say("The third defender is in");
                    self.gb_assign_();
                    return false;
                }
                self.pl[pu].goal = Vec3::new(0.0, 0.0, field::pitch_w() + 2.0);
                self.pl[pu].sprint = false;
                return true;
            }
            return false;
        }
        self.ss_goal_(p, dt)
    }
    pub fn ss_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        let off_t = self.offence as usize;
        let d = self.dir[off_t] as f64;
        let pu = p.unwrap();
        if self.phase != Phase::HOLD || self.holder.is_none() || p == self.holder || self.pl[pu].role == "receive" || !self.ss_att_().has(&Var::P(pu)) {
            return false;
        }
        if self.is_h_(p) && self.pl[pu].steer.length_squared() >= 0.01 {
            return false;
        }
        if !self.pl[pu].legs.is_empty() {
            self.run_legs_(p, dt);
            return true;
        }
        let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut at = self.gb_lane.get(Key::P(pu), inf).v3();
        let gl = self.gb_left.get(Key::P(pu), 0.0).f() - dt;
        self.gb_left.set(Key::P(pu), gl);
        if at == inf || self.gb_left.at(Key::P(pu)).f() <= 0.0 {
            let mut other: Option<PId> = None;
            let mut ahead = true;
            for qv in self.ss_att_().items() {
                let q = qv.p().unwrap();
                if q != pu && Some(q) != self.holder {
                    if other.is_none() || self.pl[q].goal.distance_to(self.pl[pu].pos) < self.pl[other.unwrap()].goal.distance_to(self.pl[pu].pos) {
                        other = Some(q);
                    }
                    if self.pl[q].pos.x as f64 * d > self.pl[pu].pos.x as f64 * d {
                        ahead = false;
                    }
                }
            }
            at = self.gb_space_(p, ahead, other);
            at = self.in_field_(at);
            self.gb_lane.set(Key::P(pu), at);
            let lr = GB_RECUT * self.rng.randf_range(0.8, 1.2);
            self.gb_left.set(Key::P(pu), lr);
            let pp = self.pl[pu].pos;
            let u = Vec3::new(at.x as f64 - pp.x as f64, 0.0, at.z as f64 - pp.z as f64);
            let sell = if u.length() > 0.5 { self.in_field_(pp - u.normalized() * GB_SELL) } else { pp };
            self.pl[pu].legs = arr![dict! {"to" => sell, "t" => 0.7, "fake" => true}, dict! {"to" => at, "t" => LEG_MAX}];
            self.run_legs_(p, dt);
            return true;
        }
        self.pl[pu].goal = at;
        self.pl[pu].sprint = false;
        true
    }
    pub fn gb_space_(&mut self, p: Option<PId>, ahead: bool, other: Option<PId>) -> Vec3 {
        let pu = p.unwrap();
        let d = self.dir[self.offence as usize] as f64;
        let h = self.pl[self.holder.unwrap()].pos;
        let mut best = self.pl[pu].pos;
        let mut bs = -1e9;
        let hw = field::pitch_w() - 1.5;
        for _i in 0..14 {
            let mut c: Vec3;
            if ahead {
                let cx = d * self.rng.randf_range(GB_AHEAD[0], GB_AHEAD[1]);
                c = h + Vec3::new(cx, 0.0, 0.0);
                c.z = self.rng.randf_range(-hw, hw) as f32;
            } else {
                let cx = d * self.rng.randf_range(-1.0, 4.0);
                let sg = if self.rng.randf() < 0.5 { 1.0 } else { -1.0 };
                let cz = sg * self.rng.randf_range(GB_ACROSS[0], GB_ACROSS[1]);
                c = h + Vec3::new(cx, 0.0, cz);
            }
            c = self.in_field_(c);
            let n = c.distance_to(h);
            if n < 5.0 || n > 15.0 {
                continue;
            }
            let v = (c - h) / n;
            let mut room = 1e9;
            let mut lane = 1e9;
            for xv in self.ss_def_().items() {
                let x = xv.p().unwrap();
                let xp = self.pl[x].pos;
                room = minf(room, xp.distance_to(c));
                let s = clampf((xp - h).dot(v), 0.0, n);
                lane = minf(lane, xp.distance_to(h + v * s));
            }
            let mut sc = room - 0.5 * self.pl[pu].pos.distance_to(c) + 0.5 * minf(lane, 3.0) + 0.15 * (c.x as f64 - h.x as f64) * d;
            if let Some(o) = other {
                if self.pl[o].goal.distance_to(c) < 5.0 {
                    sc -= 3.0;
                }
            }
            if sc > bs {
                bs = sc;
                best = c;
            }
        }
        best
    }
    pub fn gb_clamp_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        if self.gb_gates_() || self.pl[pu].team == self.offence {
            return;
        }
        let k = self.teams[(1 - self.offence) as usize].iter().position(|&x| x == pu).map_or(-1i64, |k| k as i64);
        if k >= 0 && k < 3 {
            let g = self.pl[pu].goal;
            self.pl[pu].goal = self.gb_in_box_(k, g, 0.4);
        }
    }
    pub fn gb_keep_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        if self.gb_gates_() || self.pl[pu].team == self.offence {
            return;
        }
        let k = self.teams[(1 - self.offence) as usize].iter().position(|&x| x == pu).map_or(-1i64, |k| k as i64);
        if k >= 0 && k < 3 {
            let g = self.pl[pu].pos;
            self.pl[pu].pos = self.gb_in_box_(k, g, 0.2);
        }
    }
    pub fn gb_hold_(&mut self, dt: f64) -> bool {
        if self.clock - self.sd_t0 > GB_TIME {
            let c = !self.human_attacks_();
            self.pr_count_(c);
            self.pr_result = format!("HELD: no finish in {:.0} s", GB_TIME);
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        self.gb_think -= dt;
        if self.gb_think <= 0.0 {
            self.gb_think = 0.5;
            self.gb_assign_();
        }
        self.ss_throw_();
        false
    }
    pub fn ss_throw_(&mut self) {
        let hum_holds = match self.holder {
            Some(h) => self._hum.has(Key::P(h)),
            None => false,
        };
        if self.multi() && hum_holds {
            return;
        }
        if (!self.is_human(self.offence) || self.ai_holds()) && self.holder.is_some() && self.hold_time >= GB_LOOK && self.pending.is_none() && self.windup_left <= 0.0 {
            let h = self.holder.unwrap();
            let need = if self.hold_time < GB_LATE { GB_OPEN[0] } else { GB_OPEN[1] };
            let d = self.dir[self.offence as usize] as f64;
            let mut best: Option<PId> = None;
            let mut best_at = Vec3::ZERO;
            let mut bs = -1e9;
            for qv in self.ss_att_().items() {
                let q = qv.p().unwrap();
                let hp = self.pl[h].pos;
                if q == h || self.pl[q].pos.distance_to(hp) < 4.0 {
                    continue;
                }
                if self.pl[q].legs.len() > 1 {
                    continue;
                }
                let at = if self.pl[q].legs.len() == 1 {
                    let qp = self.pl[q].pos;
                    let sk = self.side_throw(qp);
                    self.lead_for(Some(q), &sk, Dict::new())
                } else {
                    self.pl[q].pos
                };
                let k = self.side_throw(at);
                let w = self.windup_of(&k);
                let t_disc = w + 0.3 + at.distance_to(hp) / 16.0;
                let t_r = self.pl[q].pos.distance_to(at) / (self.pl[q].speed * 0.85) + 0.45;
                let mut t_d = 1e9;
                for xv in self.ss_def_().items() {
                    let x = xv.p().unwrap();
                    t_d = minf(t_d, maxf(self.pl[x].pos.distance_to(at) - self.tune.at("def_reach").f(), 0.0) / (self.pl[x].speed * 0.85) + 0.25);
                }
                let margin = t_d - maxf(t_disc, t_r);
                if margin < need || !self.gb_line_clear_(hp, at, w) || !field::in_bounds(at) {
                    continue;
                }
                let sc = margin * 3.0 + 0.3 * (at.x as f64 - hp.x as f64) * d;
                if sc > bs {
                    bs = sc;
                    best = Some(q);
                    best_at = at;
                }
            }
            if let Some(b) = best {
                self.gb_throw_(Some(b), best_at);
                self.gb_thrown += 1;
            }
        }
    }
    pub fn gb_throw_(&mut self, to: Option<PId>, at: Vec3) {
        let to = to.unwrap();
        let h = self.holder.unwrap();
        let k = self.side_throw(at);
        let hp = self.pl[h].pos;
        let r = match self.user_release_(hp, at, &k, Dict::new(), true) {
            Some(r) => r,
            None => return,
        };
        let w = self.windup_of(&k);
        self.meet_(r.clone(), Some(to), w);
        self.start_throw_(r, Some(to));
    }
    pub fn gb_line_clear_(&mut self, from: Vec3, to: Vec3, w: f64) -> bool {
        let mut v = Vec3::new(to.x as f64 - from.x as f64, 0.0, to.z as f64 - from.z as f64);
        let n = v.length();
        if n < 0.1 {
            return true;
        }
        v = v / n;
        for qv in self.ss_def_().items() {
            let q = qv.p().unwrap();
            if self.pl[q].role == "mark" {
                continue;
            }
            let mut s = 1.5;
            while s <= n - 3.0 {
                let t = w + s / LANE_SPEED;
                let reach = self.pl[q].speed * maxf(t - self.tune.at("react").f(), 0.0) + self.tune.at("def_reach").f();
                if self.pl[q].pos.distance_to(from + v * s) <= reach {
                    return false;
                }
                s += 1.0;
            }
        }
        true
    }
    pub fn gb_caught_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        if field::in_attacking_endzone(self.pl[pu].pos, self.dir[self.offence as usize]) {
            let c = self.human_attacks_();
            self.pr_count_(c);
            self.pr_result = format!("OVER THE LINE: #{} catches it past the finish in {:.0} s", self.pl[pu].number, self.clock - self.sd_t0);
            self.holder = p;
            self.disc.pos = self.pl[pu].pos + Vec3::new(0.0, 1.0, 0.0);
            self.disc.vel = Vec3::ZERO;
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return;
        }
        self.take_(p);
        self.gb_assign_();
    }
    pub fn cm_reset_(&mut self) {
        let t = self.offence;
        let d = self.dir[t as usize];
        let side = if self.rng.randf() < 0.5 { 1.0 } else { -1.0 };
        let w = field::pitch_w();
        let at = arr![Vec2::new(CM_X, side * (w - 1.0)), Vec2::new(CM_X - 4.0, side * (w - 7.0)), Vec2::new(CM_X + 2.0, side * 1.0),
            Vec2::new(CM_X + 1.0, -side * (w - 5.0)), Vec2::new(CM_X + 12.0, side * 2.0), Vec2::new(CM_X + 18.0, side * (w - 4.0)),
            Vec2::new(CM_X + 19.0, -side * 3.0)];
        self.force[(1 - t) as usize] = "trap".to_string();
        self.sd_lineup_(t, at);
        self.cm_out = false;
        self.cm_traps = 0;
    }
    pub fn sd_lineup_(&mut self, t: i64, at: Arr) {
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu] as f64;
        for k in 0..PLAYERS as usize {
            let a = self.teams[tu][k];
            let v = at.at(k as i64).v2();
            self.pl[a].pos = Vec3::new(d * v.x as f64, 0.0, v.y as f64);
            self.pl[a].role = "stack".to_string();
            self.pl[a].legs = Arr::new();
            self.pl[a].mark = Some(self.teams[ou][k]);
        }
        let h = self.teams[tu][0];
        self.tp_spot = self.pl[h].pos;
        self.disc.pos = self.pl[h].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.cut_only = Arr::new();
        self.human = None;
        for k in 0..PLAYERS as usize {
            let q = self.teams[ou][k];
            self.pl[q].zone_role = ZONE_ROLES[k].to_string();
            self.pl[q].mark = Some(self.teams[tu][k]);
        }
        self.take_(Some(h));
        for k in 0..PLAYERS as usize {
            let q = self.teams[ou][k];
            let hp = self.pl[h].pos;
            self.pl[q].pos = self.zone_spot(Some(q), hp, d as i64);
        }
        let mk = self.marker_();
        if let Some(m) = mk {
            self.pl[m].pos = self.pl[h].pos + self.mark_side() * MARK_DIST;
        }
        for tt in 0..2usize {
            for &p in self.teams[tt].clone().iter() {
                self.pl[p].vel = Vec3::ZERO;
                self.pl[p].steer = Vec3::ZERO;
                self.pl[p].goal = self.pl[p].pos;
            }
        }
        self.pick_human_();
    }
    pub fn cm_caught_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        let w = field::pitch_w();
        let z = self.pl[pu].pos.z as f64;
        if !self.cm_out && absf(z) < w - CM_OUT {
            self.cm_out = true;
            self.say("Out of the trap: the cup moves across, to keep it from the middle");
        } else if self.cm_out && absf(z) > w - HD_LINE {
            self.cm_out = false;
            self.cm_traps += 1;
            self.say("Trapped again on the line");
        }
    }
    pub fn cm_hold_(&mut self, _dt: f64) -> bool {
        if self.clock - self.sd_t0 > CM_TIME {
            let c = !self.human_attacks_();
            self.pr_count_(c);
            let tally = self.cm_tally_();
            self.pr_result = format!("HELD: no goal in {:.0} s{}", CM_TIME, tally);
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return true;
        }
        false
    }
    pub fn cm_tally_(&mut self) -> String {
        if self.cm_traps > 0 {
            format!(" (trapped again {} time{})", self.cm_traps, if self.cm_traps == 1 { "" } else { "s" })
        } else {
            String::new()
        }
    }
    pub fn wz_reset_(&mut self) {
        self.wz_rep += 1;
        let t = if self.wz_rep % 2 == 1 { self.human_team } else { 1 - self.human_team };
        self.offence = t;
        self.defence = vec!["zone".to_string(), "zone".to_string()];
        self.force = vec!["forehand".to_string(), "forehand".to_string()];
        self.wz_wait = false;
        self.sd_lineup_(t, arr![Vec2::new(-20.0, 0.0), Vec2::new(-22.0, -9.0), Vec2::new(-22.0, 9.0), Vec2::new(-10.0, -5.0),
            Vec2::new(-10.0, 5.0), Vec2::new(2.0, -14.0), Vec2::new(2.0, 14.0)]);
        let msg = format!("{} attack, {} set the zone", self.names[t as usize], self.names[(1 - t) as usize]);
        self.say(&msg);
    }
    pub fn wz_hold_(&mut self, _dt: f64) -> bool {
        if !self.wz_wait || self.holder.is_none() {
            return false;
        }
        let d = self.dir[self.offence as usize];
        let hp = self.pl[self.holder.unwrap()].pos;
        let mut set_up = true;
        for q in self.teams[(1 - self.offence) as usize].clone() {
            let zs = self.zone_spot(Some(q), hp, d);
            if self.pl[q].pos.distance_to(zs) > WZ_SET {
                set_up = false;
            }
        }
        if set_up || self.clock - self.wz_t > WZ_WAIT {
            self.wz_wait = false;
            self.say("The zone is set: play on");
            return false;
        }
        self.pick_left = maxf(self.pick_left, 0.05);
        false
    }
    pub fn sd_scored_(&mut self, p: Option<PId>) -> bool {
        let pu = p.unwrap();
        if !field::in_attacking_endzone(self.pl[pu].pos, self.dir[self.offence as usize]) {
            return false;
        }
        let mine = if self.practice == "wzone" { self.offence == self.human_team } else { self.human_attacks_() };
        self.pr_count_(mine);
        let tn = match self.thrower {
            Some(t) => self.pl[t].number,
            None => 0,
        };
        let tally = if CM_DRILLS.contains(&self.practice.as_str()) { self.cm_tally_() } else { String::new() };
        self.pr_result = format!("GOAL: {} #{}, from #{}{}", self.names[self.offence as usize], self.pl[pu].number, tn, tally);
        self.holder = p;
        self.disc.pos = self.pl[pu].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.end_possession_();
        self.set_phase(Phase::GOAL);
        true
    }
    pub fn pt_cutters_(&mut self) -> Arr {
        let o = self.teams[self.offence as usize].clone();
        let hi = if self.practice == "pepper" { 3 } else { 4 };
        Arr::from_vec(o[1..hi].iter().map(|&q| Var::P(q)).collect())
    }
    pub fn pt_reset_(&mut self) {
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu] as f64;
        let base = Vec3::new(d * -12.0, 0.0, 0.0);
        self.tp_spot = base;
        self.force[ou] = if self.rng.randf() < 0.5 { "forehand".to_string() } else { "backhand".to_string() };
        let th = self.teams[tu][0];
        self.pl[th].pos = base;
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        let cs: Vec<PId> = self.pt_cutters_().items().iter().map(|v| v.p().unwrap()).collect();
        for k in 0..cs.len() {
            let c = cs[k];
            let m = self.teams[ou][k + 1];
            self.pl[c].mark = Some(m);
            self.pl[m].mark = Some(c);
        }
        let m0 = self.teams[ou][0];
        self.pl[m0].mark = Some(th);
        self.pl[th].mark = Some(m0);
        self.take_(Some(th));
        self.pt_open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
        let o = self.pt_open;
        if self.practice == "pepper" {
            self.pl[cs[0]].pos = base + Vec3::new(d * 10.0, 0.0, o * 4.0);
            self.pl[cs[1]].pos = base + Vec3::new(d * 10.0, 0.0, -o * 4.0);
        } else {
            self.pl[cs[0]].pos = base + Vec3::new(d * 12.0, 0.0, 0.0);
            self.pl[cs[1]].pos = base + Vec3::new(d * 8.0, 0.0, o * 7.0);
            self.pl[cs[2]].pos = base + Vec3::new(d * 8.0, 0.0, -o * 7.0);
        }
        for &c in cs.iter() {
            self.pl[c].role = "cut".to_string();
            self.pl[c].chain = RECUT_MAX;
            self.pl[c].legs = Arr::new();
            let df = self.pl[c].mark.unwrap();
            let cp = self.pl[c].pos;
            self.pl[df].pos = cp + Vec3::new(-d * 1.0, 0.0, -signf(cp.z as f64) * 0.5);
        }
        let ms = self.mark_side();
        self.pl[m0].pos = base + ms * MARK_DIST;
        let mut all: Vec<PId> = vec![th];
        all.extend(cs.iter().copied());
        all.extend(self.teams[ou][0..(cs.len() + 1)].iter().copied());
        for p in all {
            self.pl[p].vel = Vec3::ZERO;
            self.pl[p].steer = Vec3::ZERO;
            self.pl[p].goal = self.pl[p].pos;
        }
        self.pt_phase = -1;
        self.pt_until = self.clock + 0.8;
        self.pt_cut = Dict::new();
        self.pt_cont = false;
        self.cut_only = Arr::new();
        self.human = None;
        self.pick_human_();
        let msg = format!("Force {}: the open side is the {}", self.force[ou], if self.pt_open * d > 0.0 { "left" } else { "right" });
        self.say(&msg);
    }
    pub fn pt_phase_legs_(&mut self, k: i64) -> Arr {
        let off_t = self.offence as usize;
        let d = self.dir[off_t] as f64;
        let th = self.pl[self.teams[off_t][0]].pos;
        let cs: Vec<PId> = self.pt_cutters_().items().iter().map(|v| v.p().unwrap()).collect();
        let o = self.pt_open;
        let e = |c: PId, to: Vec3, name: &str, thrown: bool| -> Var { Var::Arr(arr![Some(c), to, name, thrown]) };
        if self.practice == "pepper" {
            match k {
                0 => {
                    return arr![e(cs[0], self.pl[cs[0]].pos + Vec3::new(d * 7.0, 0.0, 0.0), "away (clearing)", false),
                        e(cs[1], th + Vec3::new(d * 5.0, 0.0, -o * 3.0), "under on the break side (clearing)", false)];
                }
                1 => {
                    return arr![e(cs[0], th + Vec3::new(d * 6.0, 0.0, o * 7.0), "back under to the open side", true),
                        e(cs[1], self.pl[cs[1]].pos + Vec3::new(d * 13.0, 0.0, -o * 2.0), "away, from the break side's under", true)];
                }
                _ => {}
            }
            return Arr::new();
        }
        match k {
            0 => {
                return arr![e(cs[0], self.pl[cs[0]].pos + Vec3::new(d * 9.0, 0.0, 0.0), "away", true),
                    e(cs[1], th + Vec3::new(d * 9.0, 0.0, o * 2.0), "across into the lane", true)];
            }
            1 => {
                return arr![e(cs[0], th + Vec3::new(d * 7.0, 0.0, o * 7.0), "away, then under to the open side", true),
                    e(cs[1], self.pl[cs[1]].pos + Vec3::new(d * 10.0, 0.0, o * 3.0), "across, then away", true),
                    e(cs[2], th + Vec3::new(d * 11.0, 0.0, 0.0), "into the middle (the break side freed)", false)];
            }
            2 => {
                return arr![e(cs[0], th + Vec3::new(d * 8.0, 0.0, -o * 8.0), "across to the break side", true),
                    e(cs[1], th + Vec3::new(d * 7.0, 0.0, o * 7.0), "away, then under to the open side", true),
                    e(cs[2], self.pl[cs[2]].pos + Vec3::new(d * 10.0, 0.0, 0.0), "away", true)];
            }
            3 => {
                return arr![e(cs[0], self.pl[cs[0]].pos + Vec3::new(d * 10.0, 0.0, 0.0), "deep again", true),
                    e(cs[1], th + Vec3::new(d * 8.0, 0.0, -o * 7.0), "to the break side", true),
                    e(cs[2], th + Vec3::new(d * 6.0, 0.0, -o * 3.0), "under", true)];
            }
            _ => {}
        }
        Arr::new()
    }
    pub fn pt_hold_(&mut self, dt: f64) -> bool {
        if self.pt_cont {
            if self.clock - self.pt_until > PT_CONT {
                self.pr_result = "CAUGHT on the under; no continuation thrown".to_string();
                self.end_possession_();
                self.set_phase(Phase::GOAL);
                return true;
            }
            return false;
        }
        if self.clock >= self.pt_until {
            self.pt_phase += 1;
            let legs = self.pt_phase_legs_(self.pt_phase);
            if legs.is_empty() {
                self.pr_count_(false);
                self.pr_result = "NO THROW: the pattern ran through".to_string();
                self.end_possession_();
                self.set_phase(Phase::GOAL);
                return true;
            }
            self.pt_cut = Dict::new();
            for ev in legs.items() {
                let e = ev.arr();
                let c = e.at(0).p().unwrap();
                let to = e.at(1).v3();
                let a = self.in_field_(to);
                let b = self.in_field_(to);
                self.pl[c].legs = arr![dict! {"to" => a, "t" => PT_PHASE - PLANT_MAX}, dict! {"to" => b, "plant" => true, "t" => PLANT_MAX}];
                self.pl[c].goal = self.pl[c].legs.at(0).dict().at("to").v3();
                self.pt_cut.set(Key::P(c), arr![e.at(2), e.at(3)]);
            }
            self.pt_until = self.clock + PT_PHASE;
        }
        false
    }
    pub fn pt_goal_(&mut self, p: Option<PId>, dt: f64) -> bool {
        let pu = p.unwrap();
        if self.phase != Phase::HOLD || self.holder.is_none() || self.pl[pu].team != self.offence || p == self.holder || self.pl[pu].role == "receive" {
            return false;
        }
        if !self.pt_cutters_().has(&Var::P(pu)) {
            return false;
        }
        if !self.run_legs_(p, dt) {
            self.pl[pu].goal = self.pl[pu].pos;
        }
        true
    }
    pub fn pt_caught_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        let cut = self.pt_cut.get(Key::P(pu), arr!["", false]).arr();
        let cut0 = cut.at(0).s().to_string();
        let first_cutter = self.pt_cutters_().at(0).p();
        if self.pt_cont {
            self.pr_count_(true);
            self.pr_result = "AND ON: the continuation to the one going away".to_string();
        } else if !cut.at(1).b() {
            self.pr_count_(false);
            self.pr_result = if cut0 != "" { format!("NOT COUNTED: caught on the {}; throw the cuts that follow", cut0) } else { "NOT COUNTED: caught before the cuts".to_string() };
        } else if self.practice == "pepper" && p == first_cutter {
            self.pr_count_(true);
            let msg = format!("CAUGHT on her {}: now on to the one going away", cut0);
            self.say(&msg);
            self.pt_cont = true;
            self.pt_until = self.clock;
            self.cut_only = arr![self.pt_cutters_().at(1).p()];
            self.take_(p);
            return;
        } else {
            self.pr_count_(true);
            self.pr_result = format!("CAUGHT on her {}", cut0);
        }
        self.holder = p;
        self.disc.pos = self.pl[pu].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.end_possession_();
        self.set_phase(Phase::GOAL);
    }
    pub fn lc_start_(&mut self) {
        self.tp_save_();
        let t = self.human_team;
        self.offence = t;
        self.defence[(1 - t) as usize] = "person".to_string();
        self.bench_out_();
        let (tu, ou) = (t as usize, (1 - t) as usize);
        for p in [self.teams[tu][0], self.teams[tu][1], self.teams[ou][0], self.teams[ou][1]] {
            self.pl[p].benched = false;
        }
        self.lc_points = 0;
        self.practice_reset();
        self.say("Cuts: she runs deep, then under to the open side, then across to the break side: throw the open leg");
    }
    pub fn lc_reset_(&mut self, base: Vec3) {
        let t = self.offence;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu] as f64;
        let base = Vec3::new(d * clampf(base.x as f64 * d, -14.0, -6.0), 0.0, 0.0);
        self.tp_spot = base;
        self.force[ou] = if self.rng.randf() < 0.5 { "forehand".to_string() } else { "backhand".to_string() };
        let th = self.teams[tu][0];
        let c = self.teams[tu][1];
        let mk = self.teams[ou][0];
        let df = self.teams[ou][1];
        self.pl[th].pos = base;
        self.pl[th].vel = Vec3::ZERO;
        self.disc.pos = base + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        let cx = d * self.rng.randf_range(LC_DEEP[0], LC_DEEP[1]);
        let cz = self.rng.randf_range(-1.5, 1.5);
        self.pl[c].pos = base + Vec3::new(cx, 0.0, cz);
        self.pl[c].vel = Vec3::ZERO;
        self.pl[c].steer = Vec3::ZERO;
        self.pl[c].role = "cut".to_string();
        self.pl[c].chain = RECUT_MAX;
        self.pl[c].timer = LC_TIME;
        let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
        let cp = self.pl[c].pos;
        let deep = self.in_field_(cp + Vec3::new(d * LC_LEG_DEEP, 0.0, 0.0));
        let under = self.in_field_(base + Vec3::new(d * LC_UNDER.x as f64, 0.0, open * LC_UNDER.y as f64));
        let across = self.in_field_(base + Vec3::new(d * LC_ACROSS.x as f64, 0.0, -open * LC_ACROSS.y as f64));
        self.pl[c].legs = arr![dict! {"to" => deep, "t" => 2.5}, dict! {"to" => deep, "plant" => true, "t" => PLANT_MAX}, dict! {"to" => under, "t" => 2.5},
            dict! {"to" => under, "plant" => true, "t" => PLANT_MAX}, dict! {"to" => across, "t" => 2.5}];
        self.pl[c].goal = deep;
        self.lc_legs_at = self.pl[c].legs.len() as i64;
        self.lc_now = 0;
        self.pl[mk].mark = Some(th);
        self.pl[th].mark = Some(mk);
        self.pl[df].mark = Some(c);
        self.pl[c].mark = Some(df);
        self.pl[mk].pos = base + self.mark_side() * MARK_DIST;
        self.pl[df].pos = self.pl[c].pos - Vec3::new(d * 1.5, 0.0, 0.0);
        for q in [mk, df] {
            self.pl[q].vel = Vec3::ZERO;
            self.pl[q].steer = Vec3::ZERO;
            self.pl[q].goal = self.pl[q].pos;
        }
        self.human = if self.human_team2 >= 0 { Some(df) } else { None };
        self.pl[th].goal = self.pl[th].pos;
        let msg = format!("Cuts: force {}; the open side is the {}", self.force[ou], if open * d > 0.0 { "left" } else { "right" });
        self.say(&msg);
    }
    pub fn lc_leg(&mut self, p: Option<PId>) -> i64 {
        let pu = p.unwrap();
        let left = self.pl[pu].legs.len() as i64;
        if left >= self.lc_legs_at - 1 {
            return 0;
        }
        if left >= self.lc_legs_at - 3 {
            return 1;
        }
        2
    }
    pub fn md_receiver_(&mut self, p: Option<PId>, dt: f64) {
        let pu = p.unwrap();
        let th = match self.holder {
            Some(h) => self.pl[h].pos,
            None => self.tp_spot,
        };
        let d = self.dir[self.offence as usize] as f64;
        self.pl[pu].timer -= dt;
        if self.pl[pu].timer <= 0.0 {
            self.pl[pu].timer = self.rng.randf_range(MD_EVERY[0], MD_EVERY[1]);
            let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
            let side = if self.pl[pu].idx == 1 { open } else { -open };
            let short = (self.pl[pu].pos.x as f64 - th.x as f64) * d > (MD_DEPTH[0] + MD_DEPTH[1]) * 0.5;
            let depth = if short { MD_DEPTH[0] } else { MD_DEPTH[1] };
            let jit = self.rng.randf_range(-2.0, 2.0);
            self.pl[pu].goal = self.in_field_(th + Vec3::new(d * depth, 0.0, side * (MD_WIDE + jit)));
        }
        self.pl[pu].sprint = self.pl[pu].pos.distance_to(self.pl[pu].goal) > 1.5;
    }
    pub fn tp_start_(&mut self, level: i64) {
        self.tp_save_();
        self.tp_level = clampi(level, 1, TP_LEVELS.len() as i64);
        let lv = TP_LEVELS[(self.tp_level - 1) as usize];
        self.tp_stats = dict! {"throws" => 0, "hits" => 0, "streak" => 0, "best" => 0};
        self.tp_last = String::new();
        self.tp_ok = false;
        self.tp_turn = 0;
        self.tp_scores = Arr::new();
        if self.practice_two {
            self.tp_scores = arr![dict! {"stats" => self.tp_stats.clone(), "score" => self.pr_score.clone()},
                dict! {"stats" => dict! {"throws" => 0, "hits" => 0, "streak" => 0, "best" => 0}, "score" => dict! {"hits" => 0, "misses" => 0}}];
        }
        let t = self.human_team;
        self.offence = t;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        self.defence[ou] = "person".to_string();
        let mut k: i64 = 0;
        for tt in 0..2usize {
            for &p in self.teams[tt].clone().iter() {
                self.pl[p].benched = true;
                self.pl[p].mark = None;
                self.pl[p].steer = Vec3::ZERO;
                self.pl[p].vel = Vec3::ZERO;
                self.pl[p].speed = self._tp_saved.at("speeds").arr().at(k).f();
                self.pl[p].pos = Vec3::new(-30.0 + 4.0 * (k % PLAYERS) as f64, 0.0, (field::HALF_W + 40.0) * (if tt == 0 { 1.0 } else { -1.0 }));
                self.pl[p].goal = self.pl[p].pos;
                k += 1;
            }
        }
        let t0 = self.teams[tu][0];
        self.pl[t0].benched = false;
        if lv.3 {
            let r = self.teams[tu][1];
            self.pl[r].benched = false;
        }
        if lv.4 {
            let q = self.teams[ou][1];
            let r = self.teams[tu][1];
            self.pl[q].benched = false;
            self.pl[q].mark = Some(r);
            self.pl[q].speed = self.pl[r].speed * TP_DEF_PACE;
        }
        let tw = lv.5;
        self.pr_plays = 1;
        self.pr_windy = tw > 0.0;
        let deg = if tw > 0.0 { self.rng.randf_range(0.0, 360.0) } else { 0.0 };
        self.set_wind(tw, deg);
        self.gust = lv.6;
        if self.pr_wind {
            self.pr_wind_roll_();
        }
        self.human = None;
        self.tp_reset_(true);
        let nm = self.tp_name();
        let msg = format!("Throw practice, level {}: {}", self.tp_level, nm);
        self.say(&msg);
    }
    pub fn tp_leave_(&mut self) {
        let mut k: i64 = 0;
        for tt in 0..2usize {
            for &p in self.teams[tt].clone().iter() {
                self.pl[p].benched = false;
                if !self._tp_saved.is_empty() {
                    self.pl[p].speed = self._tp_saved.at("speeds").arr().at(k).f();
                }
                k += 1;
            }
        }
        if !self._tp_saved.is_empty() {
            self.wind_base = self._tp_saved.at("wind").v3();
            self.wind = self.wind_base;
            let wb = self.wind_base;
            crate::throw_solver::set(|s| s.wind = wb);
            self.gust = self._tp_saved.at("gust").f();
            self.defence = self._tp_saved.at("defence").arr().items().iter().map(|v| v.s().to_string()).collect();
        }
        self._tp_saved = Dict::new();
        self.walls.0.borrow_mut().clear();
    }
    pub fn tp_reset_(&mut self, fresh: bool) {
        if !fresh && self.tp_turns() && self.tp_scores.len() == 2 {
            self.tp_next_turn_();
        }
        self.preview_path = Vec::new();
        self.previews += 1;
        let t = self.human_team;
        self.offence = t;
        let (tu, ou) = (t as usize, (1 - t) as usize);
        let d = self.dir[tu] as f64;
        self.tp_spot = self.practice_spot(t);
        let lv = TP_LEVELS[(self.tp_level - 1) as usize];
        if lv.3 {
            let r = self.teams[tu][1];
            let sp = self.tp_spot;
            self.pl[r].pos = self.in_field_(sp + Vec3::new(d * 15.0, 0.0, if sp.z as f64 <= 0.0 { 6.0 } else { -6.0 }));
            self.pl[r].vel = Vec3::ZERO;
            self.pl[r].goal = self.pl[r].pos;
            self.pl[r].role = "stack".to_string();
            self.tp_cut = Dict::new();
            if lv.4 {
                let q = self.teams[ou][1];
                self.pl[q].pos = self.pl[r].pos + Vec3::new(d * 1.5, 0.0, 0.0);
                self.pl[q].vel = Vec3::ZERO;
                self.pl[q].goal = self.pl[q].pos;
            }
        }
        let th = self.teams[tu][0];
        self.pl[th].pos = self.tp_spot;
        self.pl[th].vel = Vec3::ZERO;
        self.pl[th].goal = self.tp_spot;
        self.holder = None;
        self.receiver = None;
        self.thrower = None;
        self.is_pull = false;
        self.rolling = false;
        self.windup_by = None;
        self.pending = None;
        self.windup_left = 0.0;
        self.release = None;
        self.wall_hit = false;
        self.tp_pane = Dict::new();
        self.tp_in = false;
        if self.tp_basket() {
            self.tp_new_basket_();
        }
        self.tp_place_walls_();
        self.disc.pos = self.tp_spot + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        self.disc.time = 0.0;
        self.take_(Some(th));
        self.pivot = Vec3::ZERO;
    }
    pub fn tp_new_basket_(&mut self) {
        let d = self.dir[self.offence as usize] as f64;
        let a = self.rng.randf_range(-TP_SPREAD, TP_SPREAD);
        let rg = if self.tp_level == 1 { TP_RANGE_1 } else { TP_RANGE };
        let dist = self.rng.randf_range(rg[0], rg[1]);
        self.basket = self.tp_spot + Vec3::new(d * a.cos(), 0.0, a.sin()) * dist;
        let b = self.basket;
        self.basket = Vec3::new(
            clampf(b.x as f64, -field::pitch_l() + 2.0, field::pitch_l() - 2.0),
            0.0,
            clampf(b.z as f64, -field::pitch_w() + 2.0, field::pitch_w() - 2.0),
        );
    }
    pub fn tp_place_walls_(&mut self) {
        self.walls.0.borrow_mut().clear();
        self.tp_ways = Arr::new();
        self.wall_edge = 0.0;
        let lv = TP_LEVELS[(self.tp_level - 1) as usize];
        let n = lv.1;
        if n == 0 {
            return;
        }
        if lv.7 {
            let fh = self.rng.randf() < WALL_FH_SHARE;
            for _attempt in 0..12 {
                if self.tp_place_wall_(fh) {
                    return;
                }
                self.tp_new_basket_();
            }
            return;
        }
        let d = self.dir[self.offence as usize] as f64;
        let tsp = self.tp_spot;
        let target = if self.tp_basket() { self.basket } else { self.in_field_(tsp + Vec3::new(d * 18.0, 0.0, 0.0)) };
        let to = Vec3::new(target.x as f64 - tsp.x as f64, 0.0, target.z as f64 - tsp.z as f64);
        let dist = to.length();
        let u = to / dist;
        let across = u.cross(Vec3::UP);
        let yaw = (-(u.z as f64)).atan2(u.x as f64);
        if lv.2 {
            for _i in 0..n {
                let along = if self.tp_basket() { dist * self.rng.randf_range(0.25, 0.7) } else { self.rng.randf_range(5.0, 14.0) };
                let off = if self.tp_basket() { self.rng.randf_range(-1.5, 1.5) } else { self.rng.randf_range(-10.0, 10.0) };
                let c = tsp + u * along + across * off;
                let h = self.rng.randf_range(1.6, 3.2);
                let sz = self.rng.randf_range(1.5, 3.0);
                let am = self.rng.randf_range(1.5, 3.5);
                let amp = across * am * (if self.tp_basket() { 1.0 } else { 1.8 });
                let fq = self.rng.randf_range(0.15, 0.35);
                self.add_wall_(c, Vec3::new(WALL_THICK, h, sz), yaw, amp, fq, 0.0);
            }
            return;
        }
        let ways = self.tp_candidates_(target, tp_tries());
        for _attempt in 0..60 {
            self.walls.0.borrow_mut().clear();
            for _i in 0..n {
                match self.rng.randi_range(0, 2) {
                    0 => {
                        let s = if self.rng.randf() < 0.5 { 1.0 } else { -1.0 };
                        self.add_wall_(tsp + u * 1.3 + across * s * 0.75, Vec3::new(WALL_THICK, 2.0, 1.0), yaw, Vec3::ZERO, 0.0, 0.0);
                    }
                    1 => {
                        let f = self.rng.randf_range(0.35, 0.6);
                        let c = tsp + u * dist * f;
                        let h = self.rng.randf_range(1.3, 1.6);
                        let w = self.rng.randf_range(3.0, 5.0);
                        self.add_wall_(c, Vec3::new(WALL_THICK, h, w), yaw, Vec3::ZERO, 0.0, 0.0);
                    }
                    _ => {
                        let f = self.rng.randf_range(0.35, 0.6);
                        let g = self.rng.randf_range(-0.4, 0.4);
                        let c = tsp + u * dist * f + across * g;
                        let w = self.rng.randf_range(0.8, 1.4);
                        self.add_wall_(c, Vec3::new(WALL_THICK, 4.0, w), yaw, Vec3::ZERO, 0.0, 0.0);
                    }
                }
            }
            let mut flat_past = false;
            self.tp_ways = Arr::new();
            for wv in ways.items() {
                let w = wv.dict();
                if !self.tp_path_blocked_(w.at("path").arr()) {
                    self.tp_ways.push(arr![w.at("kind"), w.at("opts")]);
                    if w.at("flat").b() {
                        flat_past = true;
                    }
                }
            }
            if !self.tp_ways.is_empty() && !flat_past {
                return;
            }
        }
        self.tp_ways = Arr::new();
        for wv in ways.items() {
            let w = wv.dict();
            if !self.tp_path_blocked_(w.at("path").arr()) {
                self.tp_ways.push(arr![w.at("kind"), w.at("opts")]);
            }
        }
    }
    pub fn tp_place_wall_(&mut self, fh: bool) -> bool {
        self.wall_fh = false;
        let tsp = self.tp_spot;
        let bk = self.basket;
        let to = Vec3::new(bk.x as f64 - tsp.x as f64, 0.0, bk.z as f64 - tsp.z as f64);
        let u = to.normalized();
        let yaw = (-(u.z as f64)).atan2(u.x as f64);
        let across = u.cross(Vec3::UP);
        let lows = Arr::new();
        let rest = Arr::new();
        for wv in self.tp_candidates_(bk, wall_tries()).items() {
            let w = wv.dict();
            let mut h = -1.0;
            let mut side = 0.0;
            for ev in w.at("path").arr().items() {
                let e = ev.arr();
                let ep = e.at(1).v3();
                if (ep - tsp).dot(u) >= WALL_AHEAD {
                    h = ep.y as f64;
                    side = (ep - tsp).dot(across);
                    break;
                }
            }
            if h < 0.0 {
                continue;
            }
            let kind = w.at("kind");
            let opts = w.at("opts");
            let under = Match::under_wall(&kind.s(), opts.dict());
            let row = arr![kind, opts, h, w.at("path"), side];
            if under {
                lows.push(row);
            } else {
                rest.push(row);
            }
        }
        if lows.is_empty() {
            return false;
        }
        let mut lo = 0.0;
        for cv in lows.items() {
            lo = maxf(lo, cv.arr().at(2).f());
        }
        let mut hi = 1e9;
        let mut top = 0.0;
        let mut hammer = false;
        for cv in rest.items() {
            let c = cv.arr();
            hi = minf(hi, c.at(2).f());
            top = maxf(top, c.at(2).f() + WALL_OVER);
            hammer = hammer || &*c.at(0).s() == "hammer";
        }
        if !hammer {
            top = maxf(top, WALL_TOP);
        }
        if hi - lo < 2.0 * WALL_GAP {
            return false;
        }
        self.wall_edge = (lo + hi) * 0.5;
        let we = self.wall_edge;
        self.add_wall_(tsp + u * WALL_AHEAD, Vec3::new(WALL_THICK, top - we, WALL_WIDE), yaw, Vec3::ZERO, 0.0, we);
        let pane = self.walls.at(-1).dict();
        let pane_c = pane.at("c").v3();
        for sd in [-1.0f64, 1.0] {
            let at = pane_c + across * sd * (WALL_WIDE - WALL_LEG) * 0.5;
            let cc = Vec3::new(at.x as f64, we * 0.5, at.z as f64);
            self.walls.push(dict! {"c" => cc, "c0" => cc, "size" => Vec3::new(WALL_LEG, we, WALL_LEG), "yaw" => yaw, "amp" => Vec3::ZERO, "freq" => 0.0, "ph" => 0.0, "post" => true});
        }
        if fh {
            let reach = crate::disc_flight::RADIUS * 0.7 + WALL_SIDE;
            let mut fh_in = 1e9;
            let mut others = -1e9;
            for cv in lows.items() {
                let c = cv.arr();
                if &*c.at(0).s() == "low_forehand" {
                    fh_in = minf(fh_in, c.at(4).f());
                } else {
                    others = maxf(others, c.at(4).f());
                }
            }
            if fh_in - others < 2.0 * reach {
                self.walls.0.borrow_mut().clear();
                self.wall_edge = 0.0;
                return false;
            }
            let split = (fh_in + others) * 0.5;
            let pc = (pane_c - tsp).dot(across);
            let left = pc - WALL_WIDE * 0.5;
            let mut low_c = pane_c + across * ((left + split) * 0.5 - pc);
            low_c.y = (we * 0.5) as f32;
            let pt = pane_c + across * (split - WALL_LEG * 0.5 - pc);
            self.walls.push(dict! {"c" => low_c, "c0" => low_c, "size" => Vec3::new(WALL_THICK, we, split - left), "yaw" => yaw,
                "amp" => Vec3::ZERO, "freq" => 0.0, "ph" => 0.0});
            let pcv = Vec3::new(pt.x as f64, we * 0.5, pt.z as f64);
            self.walls.push(dict! {"c" => pcv, "c0" => pcv, "size" => Vec3::new(WALL_LEG, we, WALL_LEG), "yaw" => yaw, "amp" => Vec3::ZERO, "freq" => 0.0, "ph" => 0.0,
                "post" => true});
            self.wall_fh = true;
            for cv in lows.items() {
                let c = cv.arr();
                if &*c.at(0).s() != "low_forehand" && !self.tp_path_blocked_(c.at(3).arr()) {
                    self.walls.0.borrow_mut().clear();
                    self.wall_edge = 0.0;
                    self.wall_fh = false;
                    return false;
                }
            }
        }
        for cv in rest.items() {
            let c = cv.arr();
            if !self.tp_path_blocked_(c.at(3).arr()) {
                self.walls.0.borrow_mut().clear();
                self.wall_edge = 0.0;
                return false;
            }
        }
        self.tp_ways = Arr::new();
        for cv in lows.items() {
            let c = cv.arr();
            if !self.tp_path_blocked_(c.at(3).arr()) {
                self.tp_ways.push(arr![c.at(0), c.at(1)]);
            }
        }
        if self.tp_ways.is_empty() {
            self.walls.0.borrow_mut().clear();
            self.wall_edge = 0.0;
            self.wall_fh = false;
            return false;
        }
        true
    }
    pub fn add_wall_(&mut self, c: Vec3, size: Vec3, yaw: f64, amp: Vec3, freq: f64, bottom: f64) {
        let mut c = c;
        let mut amp = amp;
        let hs = size * 0.5;
        let ext = Vec2::new(absf(yaw.cos()) * hs.x as f64 + absf(yaw.sin()) * hs.z as f64, absf(yaw.sin()) * hs.x as f64 + absf(yaw.cos()) * hs.z as f64);
        let room = Vec2::new(field::pitch_l() - WALL_IN - ext.x as f64, field::pitch_w() - WALL_IN - ext.y as f64);
        for i in 0..2 {
            let lim = maxf(if i == 0 { room.x as f64 } else { room.y as f64 }, 0.0);
            let mut a = absf(if i == 0 { amp.x as f64 } else { amp.z as f64 });
            if a > lim {
                let f = lim / a;
                amp = amp * f;
                a = lim;
            }
            let ci = clampf(if i == 0 { c.x as f64 } else { c.z as f64 }, -(lim - a), lim - a);
            if i == 0 {
                c.x = ci as f32;
            } else {
                c.z = ci as f32;
            }
        }
        let centre = Vec3::new(c.x as f64, bottom + size.y as f64 * 0.5, c.z as f64);
        let ph = self.rng.randf_range(0.0, TAU);
        self.walls.push(dict! {"c" => centre, "c0" => centre, "size" => size, "yaw" => yaw, "amp" => amp, "freq" => freq, "ph" => ph});
    }
    pub fn tp_candidates_(&mut self, target: Vec3, tries: Arr) -> Arr {
        let out = Arr::new();
        let saved = crate::throw_solver::st().wind;
        let tsp = self.tp_spot;
        crate::throw_solver::set(|s| {
            s.wind = Vec3::ZERO;
            s.aim_height = BASKET_AIM;
        });
        for cv in tries.items() {
            let c = cv.arr();
            let o = c.at(1).dict();
            let kind = c.at(0).s().to_string();
            let shaped = o.has("oi") || o.has("io") || o.has("bounce") || o.has("floaty") || o.has("high");
            let io = o.get("io", false).b();
            let shape = if shaped {
                crate::throw_solver::Shape { set: true, oi: o.get("oi", false).b(), io, bounce: o.get("bounce", 0.0).f(), floaty: o.get("floaty", 0.0).f(), high: o.get("high", 0.0).f(), more: 0.0, hook: 0.0 }
            } else {
                crate::throw_solver::Shape::EMPTY
            };
            let touch = o.get("touch", false).b();
            crate::throw_solver::set(|s| {
                s.shape = shape;
                s.touch = touch;
                s.rounds = 2;
                s.iters = 9;
            });
            let r = crate::throw_solver::solve_(tsp, target, &kind, false, io, None);
            crate::throw_solver::set(|s| {
                s.rounds = 4;
                s.iters = 14;
                s.shape = crate::throw_solver::Shape::EMPTY;
                s.touch = false;
            });
            let st = r.borrow().state.clone().unwrap();
            let path = crate::disc_flight::simulate(&st.borrow(), DT, 0.0, 12.0, Vec3::ZERO);
            let cut = Arr::new();
            for e in path.iter() {
                cut.push(arr![e.0, e.1]);
                if self.tp_in_basket_(e.1) {
                    let flat = o.is_empty() && (kind == "backhand" || kind == "forehand");
                    out.push(dict! {"kind" => kind.clone(), "opts" => o.clone(), "flat" => flat, "path" => cut.clone()});
                    break;
                }
            }
        }
        crate::throw_solver::set(|s| {
            s.wind = saved;
            s.aim_height = crate::throw_solver::CATCH_HEIGHT;
        });
        out
    }
    pub fn tp_path_blocked_(&mut self, path: Arr) -> bool {
        for ev in path.items() {
            let p = ev.arr().at(1).v3();
            for wv in self.walls.items() {
                if self.tp_in_wall_(wv.dict(), p) {
                    return true;
                }
            }
        }
        false
    }
    pub fn tp_in_wall_(&mut self, w: Dict, p: Vec3) -> bool {
        let local = (p - w.at("c").v3()).rotated(Vec3::UP, -w.at("yaw").f());
        let hs = w.at("size").v3() * 0.5;
        let m = crate::disc_flight::RADIUS * 0.7;
        absf(local.x as f64) < hs.x as f64 + m && absf(local.y as f64) < hs.y as f64 + 0.02 && absf(local.z as f64) < hs.z as f64 + m
    }
    pub fn tp_in_basket_(&mut self, p: Vec3) -> bool {
        let b = self.basket;
        Vec2::new(p.x as f64 - b.x as f64, p.z as f64 - b.z as f64).length() < BASKET_R && p.y as f64 > BASKET_LOW && (p.y as f64) < BASKET_TOP
    }
    pub fn tp_repath_(&mut self) {
        self.tp_repath_in = PR_REPATH;
        let rel = match &self.release {
            Some(r) => r.clone(),
            None => return,
        };
        let path = crate::disc_flight::simulate(&self.disc, crate::throw_solver::SOLVE_DT, 0.0, self.disc.time + 8.0, self.wind);
        let arr_pos = path[path.len() - 1].1;
        let mut r = rel.borrow_mut();
        r.path = path;
        r.arrival = arr_pos;
    }
    pub fn tp_walls_(&mut self, _dt: f64) {
        for wv in self.walls.items() {
            let w = wv.dict();
            if w.at("freq").f() > 0.0 {
                let c = w.at("c0").v3() + w.at("amp").v3() * (TAU * w.at("freq").f() * self.clock + w.at("ph").f()).sin();
                w.set("c", c);
            }
        }
    }
    pub fn tp_fly_(&mut self) -> bool {
        if self.phase != Phase::FLIGHT {
            return false;
        }
        for wv in self.walls.items() {
            let w = wv.dict();
            if !Var::Dict(w.clone()).eq_gd(&Var::Dict(self.tp_pane.clone())) && self.tp_in_wall_(w.clone(), self.disc.pos) {
                self.wall_hit = true;
                self.tp_pane = w.clone();
                let yaw = w.at("yaw").f();
                let n = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
                let vn = self.disc.vel.dot(n);
                self.disc.vel = (self.disc.vel - n * vn * 1.4) * 0.3;
                self.disc.vel.y = minf(self.disc.vel.y as f64, 0.0) as f32;
                if self.tp_basket() || self.receiver.is_none() {
                    self.tp_result_(false, "off the glass");
                    return true;
                }
                self.say("Off the glass!");
                self.tp_repath_();
                return false;
            }
        }
        self.tp_repath_in -= DT;
        if self.tp_repath_in <= 0.0 {
            self.tp_repath_();
        }
        let dp = self.disc.pos;
        if self.tp_basket() && self.tp_in_basket_(dp) {
            self.tp_in = true;
            self.disc.pos = Vec3::new(self.basket.x as f64, BASKET_LOW + 0.12, self.basket.z as f64);
            self.disc.vel = Vec3::ZERO;
            self.tp_result_(true, "in the basket!");
            return true;
        }
        false
    }
    pub fn tp_result_(&mut self, ok: bool, why: &str) {
        if self.phase == Phase::GOAL {
            return;
        }
        self.tp_ok = ok;
        let ts = self.tp_stats.clone();
        ts.set("throws", ts.at("throws").i() + 1);
        self.tp_cut = Dict::new();
        if ok {
            ts.set("hits", ts.at("hits").i() + 1);
            ts.set("streak", ts.at("streak").i() + 1);
            ts.set("best", maxi(ts.at("best").i(), ts.at("streak").i()));
        } else {
            ts.set("streak", 0);
        }
        self.tp_last = format!("{}{}", if ok { "IN: " } else { "MISS: " }, why);
        self.pr_result = if ok { String::new() } else { self.tp_last.clone() };
        let msg = self.tp_last.clone();
        self.say(&msg);
        self.holder = None;
        self.set_phase(Phase::GOAL);
        self.pr_count_(ok);
    }
    pub fn tp_goal_(&mut self, p: Option<PId>, dt: f64) {
        let pu = p.unwrap();
        let off_t = self.offence as usize;
        if self.pl[pu].team == self.offence {
            if self.pl[pu].role == "receive" {
                self.ai_goal_(p, dt);
                return;
            }
            self.tp_cutting_(p, dt);
            return;
        }
        let a = match self.pl[pu].mark {
            Some(a) => a,
            None => return,
        };
        if self.reacting_(p) {
            let rel = self.release.clone().unwrap();
            self.pl[pu].goal = self.catch_spot_(p, rel);
            let (g, pp) = (self.pl[pu].goal, self.pl[pu].pos);
            let through = Vec3::new(g.x as f64 - pp.x as f64, 0.0, g.z as f64 - pp.z as f64);
            if through.length() > 0.2 {
                self.pl[pu].goal += through.normalized() * RUN_THROUGH;
            }
            self.pl[pu].sprint = true;
            return;
        }
        let wind_of = |k: &str| -> f64 { WINDUP.iter().find(|(n, _)| *n == k).map_or(0.35, |x| x.1) };
        if self.phase == Phase::HOLD && self.pending.is_some() && self.pending_to == Some(a)
            && wind_of(&self.pending.as_ref().unwrap().borrow().kind) - self.windup_left > self.tune.at("react").f() * PR_REACT
        {
            let arr_p = self.pending.as_ref().unwrap().borrow().arrival;
            let at = Vec3::new(arr_p.x as f64, 0.0, arr_p.z as f64);
            let from_th = match self.holder {
                Some(h) => self.pl[h].pos,
                None => self.tp_spot,
            };
            let back = Vec3::new(from_th.x as f64 - at.x as f64, 0.0, from_th.z as f64 - at.z as f64);
            self.pl[pu].goal = at + (if back.length() > 0.1 { back.normalized() * 1.0 } else { Vec3::ZERO });
            self.pl[pu].sprint = true;
            return;
        }
        self.pl[pu].timer -= dt;
        if !self.tp_cut.is_empty() && (&*self.tp_cut.at("stage").s() == "jab" || &*self.tp_cut.at("stage").s() == "sell") && !self.tp_cut.get("bit", false).b() {
            self.tp_cut.set("bit", true);
            let along = (self.tp_cut.at("to").v3() - self.tp_cut.at("from").v3()).normalized();
            self.pl[pu].goal = self.pl[a].pos - along * TP_BITE_STEP;
            self.pl[pu].sprint = true;
            self.pl[pu].timer = self.tune.at("react").f() + TP_BITE;
            return;
        }
        if self.pl[pu].timer <= 0.0 {
            self.pl[pu].timer = self.tune.at("react").f();
            let from = match self.holder {
                Some(h) => self.pl[h].pos,
                None => self.tp_spot,
            };
            let ap = self.pl[a].pos;
            let av = self.pl[a].vel;
            let to_thrower = Vec3::new(from.x as f64 - ap.x as f64, 0.0, from.z as f64 - ap.z as f64).normalized();
            self.pl[pu].goal = ap + Vec3::new(av.x as f64, 0.0, av.z as f64) * TP_DEF_LEAD + to_thrower * 0.8;
        }
        let _ = off_t;
    }
    pub fn tp_defender_(&mut self) -> Option<PId> {
        for &q in self.teams[(1 - self.offence) as usize].iter() {
            if !self.pl[q].benched {
                return Some(q);
            }
        }
        None
    }
    pub fn tp_cutting_(&mut self, p: Option<PId>, dt: f64) {
        let pu = p.unwrap();
        if self.tp_cut.is_empty() {
            self.tp_next_cut_(p);
        }
        let c = self.tp_cut.clone();
        let along = (c.at("to").v3() - c.at("from").v3()).normalized();
        c.set("t", c.at("t").f() - dt);
        let stage = c.at("stage").s().to_string();
        match stage.as_str() {
            "set" => {
                let from = c.at("from").v3();
                let pp = self.pl[pu].pos;
                let through = Vec3::new(from.x as f64 - pp.x as f64, 0.0, from.z as f64 - pp.z as f64);
                self.pl[pu].goal = from + (if through.length() > 0.5 { through.normalized() * 3.0 } else { Vec3::ZERO });
                self.pl[pu].sprint = true;
                if !c.has("run") {
                    c.set("run", pp.distance_to(from));
                }
                if pp.distance_to(from) < 1.0 || c.at("t").f() <= 0.0 {
                    if self.pl[pu].kind == "quick" && !c.get("stood", false).b() {
                        c.set("stood", true);
                        c.set("stage", "stand");
                        let t = self.rng.randf_range(QUICK_STAND[0], QUICK_STAND[1]);
                        c.set("t", t);
                    } else {
                        c.set("stage", "read");
                        c.set("t", CUT_READ);
                    }
                }
            }
            "read" => {
                let (pp, pv) = (self.pl[pu].pos, self.pl[pu].vel);
                self.pl[pu].goal = pp + Vec3::new(pv.x as f64, 0.0, pv.z as f64) * 0.15;
                let q = self.tp_defender_();
                let ready = self.holder.is_some() && self.windup_left <= 0.0;
                if (ready && (q.is_none() || self.pl[q.unwrap()].vel.dot(along) < 0.5)) || c.at("t").f() <= 0.0 {
                    if let Some(qq) = q {
                        let qp = self.pl[qq].pos;
                        if !c.has("sell") && qp.distance_to(pp) < 7.0 && (qp - pp).dot(along) > 1.0 {
                            let (cf, ct) = (c.at("from").v3(), c.at("to").v3());
                            let other = self.cut_in_(pp - along * cf.distance_to(ct));
                            if other.distance_to(pp) >= 6.0 {
                                c.set("to", other);
                                let k = c.at("kind").s().to_string();
                                let nk = match k.as_str() {
                                    "in" => "deep".to_string(),
                                    "deep" => "in".to_string(),
                                    _ => k,
                                };
                                c.set("kind", nk);
                            }
                        }
                    }
                    if c.has("sell") {
                        c.set("stage", "sell");
                        c.set("t", 1.6);
                    } else if c.at("run").f() >= SET_FAKE && self.pl[pu].kind != "shifty" {
                        c.set("stage", "plant");
                        c.set("t", PLANT_MAX);
                    } else {
                        c.set("stage", "jab");
                        c.set("t", CUT_JAB);
                    }
                }
            }
            "sell" => {
                let sell = c.at("sell").v3();
                self.pl[pu].goal = sell;
                self.pl[pu].sprint = true;
                if self.pl[pu].pos.distance_to(sell) < 1.0 || c.at("t").f() <= 0.0 {
                    c.set("stage", "plant");
                    c.set("t", PLANT_MAX);
                }
            }
            "plant" => {
                self.pl[pu].goal = self.pl[pu].pos;
                let pv = self.pl[pu].vel;
                if Vec3::new(pv.x as f64, 0.0, pv.z as f64).length() <= PLANT_SPEED || c.at("t").f() <= 0.0 {
                    c.set("stage", "cut");
                    c.set("t", 6.0);
                }
            }
            "stand" => {
                self.pl[pu].goal = self.pl[pu].pos;
                if c.at("t").f() <= 0.0 {
                    c.set("stage", "read");
                    c.set("t", CUT_READ);
                }
            }
            "jab" => {
                self.pl[pu].goal = c.at("from").v3() - along * CUT_STEP;
                self.pl[pu].sprint = true;
                if c.at("t").f() <= 0.0 {
                    c.set("stage", "cut");
                    c.set("t", 6.0);
                }
            }
            "cut" => {
                let to = c.at("to").v3();
                self.pl[pu].goal = to;
                self.pl[pu].sprint = self.pl[pu].pos.distance_to(to) > CUT_SLOW;
                if self.pl[pu].pos.distance_to(to) < 1.0 || c.at("t").f() <= 0.0 {
                    c.set("stage", "open");
                    let t = self.rng.randf_range(CUT_OPEN[0], CUT_OPEN[1]);
                    c.set("t", t);
                }
            }
            "open" => {
                let (pp, pv) = (self.pl[pu].pos, self.pl[pu].vel);
                self.pl[pu].goal = pp + Vec3::new(pv.x as f64, 0.0, pv.z as f64) * 0.25;
                if c.at("t").f() <= 0.0 {
                    self.tp_clear_(p);
                }
            }
            "clear" => {
                let cl = c.at("clear").v3();
                self.pl[pu].goal = cl;
                self.pl[pu].sprint = true;
                if self.pl[pu].pos.distance_to(cl) < 1.0 || c.at("t").f() <= 0.0 {
                    self.tp_next_cut_(p);
                }
            }
            _ => {}
        }
    }
    pub fn tp_next_cut_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        let last = self.tp_cut.get("kind", "").s().to_string();
        let find_next = |k: &str| -> Vec<String> { CUT_NEXT.iter().find(|(n, _)| *n == k).map(|x| x.1.iter().map(|s| s.to_string()).collect()).unwrap_or_else(|| CUT_NEXT.iter().find(|(n, _)| *n == "").unwrap().1.iter().map(|s| s.to_string()).collect()) };
        let mut opts: Vec<String> = find_next(&last);
        let th = match self.holder {
            Some(h) => self.pl[h].pos,
            None => self.tp_spot,
        };
        let d = self.dir[self.offence as usize] as f64;
        let sd = if absf(th.z as f64) > 3.0 { -signf(th.z as f64) } else if self.rng.randf() < 0.5 { 1.0 } else { -1.0 };
        let q = self.tp_defender_();
        if let Some(qq) = q {
            let (qp, pp) = (self.pl[qq].pos, self.pl[pu].pos);
            if qp.distance_to(pp) < 8.0 && self.rng.randf() < CUT_GIVEN_SHARE {
                let key = if (qp.x as f64 - pp.x as f64) * d < 0.0 { "deep" } else { "under" };
                let given: Vec<String> = CUT_GIVEN.iter().find(|(n, _)| *n == key).unwrap().1.iter().filter(|k| **k != last).map(|s| s.to_string()).collect();
                if !given.is_empty() {
                    opts = given;
                }
            }
        }
        for attempt in 0..6 {
            let kind: String = if attempt < 5 { let i = self.rng.randi_range(0, opts.len() as i64 - 1); opts[i as usize].clone() } else { "in".to_string() };
            let mut a = Vec3::ZERO;
            let mut b = Vec3::ZERO;
            match kind.as_str() {
                "in" => {
                    let ax = d * self.rng.randf_range(18.0, 24.0);
                    let az = sd * self.rng.randf_range(2.0, 6.0);
                    a = th + Vec3::new(ax, 0.0, az);
                    let bx = d * self.rng.randf_range(7.0, 10.0);
                    let bz = sd * self.rng.randf_range(4.0, 8.0);
                    b = th + Vec3::new(bx, 0.0, bz);
                }
                "deep" => {
                    let ax = d * self.rng.randf_range(9.0, 13.0);
                    let az = sd * self.rng.randf_range(3.0, 7.0);
                    a = th + Vec3::new(ax, 0.0, az);
                    let bx = d * self.rng.randf_range(24.0, 32.0);
                    let bz = sd * self.rng.randf_range(4.0, 9.0);
                    b = th + Vec3::new(bx, 0.0, bz);
                }
                "dump" => {
                    let ax = d * self.rng.randf_range(2.0, 5.0);
                    let az = -sd * self.rng.randf_range(6.0, 8.0);
                    a = th + Vec3::new(ax, 0.0, az);
                    let bx = -d * self.rng.randf_range(3.0, 5.0);
                    let bz = -sd * self.rng.randf_range(3.0, 5.0);
                    b = th + Vec3::new(bx, 0.0, bz);
                }
                "strike" => {
                    let ax = d * self.rng.randf_range(-2.0, 2.0);
                    let az = sd * self.rng.randf_range(7.0, 10.0);
                    a = th + Vec3::new(ax, 0.0, az);
                    let bx = d * self.rng.randf_range(14.0, 20.0);
                    b = a + Vec3::new(bx, 0.0, 0.0);
                }
                "lateral" => {
                    let upfield = d * self.rng.randf_range(8.0, 12.0);
                    let az = sd * self.rng.randf_range(8.0, 11.0);
                    a = th + Vec3::new(upfield, 0.0, az);
                    let bz = -sd * self.rng.randf_range(2.0, 5.0);
                    b = th + Vec3::new(upfield, 0.0, bz);
                }
                _ => {}
            }
            a = self.cut_in_(a);
            b = self.cut_in_(b);
            if a.distance_to(b) >= 6.0 || attempt == 5 {
                self.tp_cut = dict! {"kind" => kind.clone(), "stage" => "set", "from" => a, "to" => b, "t" => 5.0};
                if (kind == "in" || kind == "deep") && self.rng.randf() < CUT_DOUBLE {
                    let sl = self.rng.randf_range(CUT_SELL[0], CUT_SELL[1]);
                    let s = self.cut_in_(a - (b - a).normalized() * sl);
                    self.tp_cut.set("sell", s);
                }
                self.pl[pu].cut_n += 1;
                if self.pl[pu].pos.distance_to(a) < 2.0 {
                    self.tp_cut.set("run", 0.0);
                    self.tp_cut.set("stage", "read");
                    self.tp_cut.set("t", CUT_READ);
                }
                return;
            }
        }
    }
    pub fn tp_clear_(&mut self, p: Option<PId>) {
        let pu = p.unwrap();
        let th = match self.holder {
            Some(h) => self.pl[h].pos,
            None => self.tp_spot,
        };
        let pp = self.pl[pu].pos;
        let lane = Vec3::new(pp.x as f64 - th.x as f64, 0.0, pp.z as f64 - th.z as f64);
        let mut across = if lane.length() > 0.5 { Vec3::new(-(lane.z as f64), 0.0, lane.x as f64).normalized() } else { Vec3::new(0.0, 0.0, 1.0) };
        if across.z as f64 * pp.z as f64 > 0.0 {
            across = -across;
        }
        self.tp_cut.set("stage", "clear");
        let r = self.rng.randf_range(CUT_CLEAR[0], CUT_CLEAR[1]);
        let cl = self.cut_in_(pp + across * r);
        self.tp_cut.set("clear", cl);
        self.tp_cut.set("t", CLEAR_MAX);
    }
    pub fn planting(&mut self, p: Option<PId>) -> bool {
        let pu = p.unwrap();
        if !self.pl[pu].legs.is_empty() && self.pl[pu].legs.at(0).dict().get("plant", false).b() {
            return true;
        }
        (self.practice == "throw" || self.practice == "defence_drill") && self.pl[pu].team == self.offence && p != self.holder
            && !self.tp_cut.is_empty() && &*self.tp_cut.at("stage").s() == "plant"
    }
    pub fn cut_in_(&mut self, v: Vec3) -> Vec3 {
        Vec3::new(clampf(v.x as f64, -field::pitch_l() + 4.5, field::pitch_l() - 4.5), 0.0, clampf(v.z as f64, -field::pitch_w() + 2.5, field::pitch_w() - 2.5))
    }

    pub fn start_pickup(&mut self, small: bool) {
        let side = self.human_team;
        let side2 = self.human_team2;
        self.start_practice("", 1);
        self.small_game = small;
        self.pickup_on = if small { G4_ON } else { PICKUP_ON };
        self.pickup_slots = if small {
            Arr::from_vec(G4_SLOTS.iter().map(|x| Var::from(*x)).collect())
        } else {
            Arr::from_vec(PICKUP_SLOTS.iter().map(|x| Var::from(*x)).collect())
        };
        if small {
            field::set_pitch(G4_PITCH[0], G4_PITCH[1], G4_PITCH[2], Vec::new());
        }
        self.human_team = side;
        self.human_team2 = side2;
        if !self.pickup {
            let keep = arr![Arr::new(), Arr::new()];
            for t in 0..2usize {
                for &p in self.teams[t].clone().iter() {
                    let mult = crate::player_state::traits(&self.pl[p].kind)[4];
                    let inner = match &self.pl[p].inner {
                        Some(r) => Var::Inner(r.clone()),
                        None => Var::Nil,
                    };
                    let e = dict! {"number" => self.pl[p].number, "speed" => self.pl[p].speed / mult, "kind" => self.pl[p].kind.clone(), "inner" => inner,
                        "gender" => self.pl[p].gender.clone(), "look" => self.pl[p].look.clone(), "ethnicity" => self.pl[p].ethnicity.clone(), "height" => self.pl[p].height,
                        "lefty" => self.pl[p].lefty, "throw_k" => self.pl[p].throw_k, "drop_k" => self.pl[p].drop_k};
                    keep.at(t as i64).arr().push(e);
                }
            }
            let nm = Arr::from_vec(self.names.iter().map(|s| Var::from(s.as_str())).collect());
            let df = Arr::from_vec(self.defence.iter().map(|s| Var::from(s.as_str())).collect());
            self._match_saved = dict! {"teams" => keep, "names" => nm, "stakes" => self.stakes, "defence" => df};
        }
        self.pickup = true;
        self.names = vec!["Lights".to_string(), "Darks".to_string()];
        self.stakes = PICKUP_STAKES;
        self.defence = vec!["person".to_string(), "person".to_string()];
        self.defence_call = vec!["".to_string(), "".to_string()];
        self.score = vec![0, 0];
        self.help_used = Dict::new();
        let ends: i64 = if self.rng.randf() < 0.5 { 1 } else { -1 };
        self.dir = vec![ends, -ends];
        self.spirit_open = false;
        self.spirit_lines = Arr::new();
        self.flip = Dict::new();
        self.make_squads_();
        for t in 0..2usize {
            for i in 0..PLAYERS {
                let q = self.teams[t][i as usize];
                self.pl[q].benched = i >= self.pickup_on;
                if self.pl[q].benched {
                    self.pl[q].pos = Vec3::new(-30.0 + 4.0 * i as f64, 0.0, (field::HALF_W + 40.0) * (if t == 0 { 1.0 } else { -1.0 }));
                    self.pl[q].goal = self.pl[q].pos;
                    self.pl[q].vel = Vec3::ZERO;
                }
            }
        }
        for t in 0..2i64 {
            self.pickup_line_(t);
        }
        self.pickup_changes += 1;
        self.pk_last_snapshot_();
        let receive = self.rng.randi() % 2;
        self.start_point(1 - receive);
        let msg = format!("Pickup: the {} receive, the {} pull (chosen at random)", self.names[receive as usize], self.names[(1 - receive) as usize]);
        self.say(&msg);
    }
    pub fn end_pickup(&mut self) {
        if !self.pickup {
            return;
        }
        self.pickup = false;
        self.spirit_open = false;
        self.flip = Dict::new();
        self.small_game = false;
        self.pickup_on = PICKUP_ON;
        self.pickup_slots = Arr::from_vec(PICKUP_SLOTS.iter().map(|x| Var::from(*x)).collect());
        field::clear_pitch();
        for t in 0..2usize {
            for &q in self.teams[t].clone().iter() {
                self.pl[q].benched = false;
            }
        }
        self.names = self._match_saved.at("names").arr().items().iter().map(|v| v.s().to_string()).collect();
        self.stakes = self._match_saved.at("stakes").f();
        self.defence = self._match_saved.at("defence").arr().items().iter().map(|v| v.s().to_string()).collect();
        for t in 0..2i64 {
            for i in 0..PLAYERS {
                let e = self._match_saved.at("teams").arr().at(t).arr().at(i).dict();
                let p = self.teams[t as usize][i as usize];
                self.pl[p].number = e.at("number").i();
                self.pl[p].speed = e.at("speed").f();
                self.pl[p].set_kind(&e.at("kind").s());
                self.rate_(p, 0);
                self.pl[p].inner = e.at("inner").inner();
                self.pl[p].gender = e.at("gender").s().to_string();
                self.pl[p].look = e.at("look").s().to_string();
                self.pl[p].ethnicity = e.at("ethnicity").s().to_string();
                self.pl[p].height = e.at("height").f();
                self.pl[p].lefty = e.at("lefty").b();
                self.pl[p].throw_k = e.at("throw_k").f();
                self.pl[p].drop_k = e.at("drop_k").f();
            }
        }
        self.pickup_changes += 1;
    }
    pub fn make_squads_(&mut self) {
        for t in 0..2i64 {
            self.squads.set(t, Arr::new());
            let mut n: i64 = 1;
            for g in 0..2usize {
                for _k in 0..PICKUP_SQUAD[g] {
                    let gender = if g == 0 { "f" } else { "m" };
                    let group = crate::rosters::pickup_group(&mut self.rng);
                    let hh = PICKUP_HEIGHT.iter().find(|(k, _)| *k == gender).unwrap().1;
                    let look = crate::rosters::pickup_look(&group, gender, &mut self.rng);
                    let style = self.rng.randi() % 997;
                    let speed = crate::player_state::SPRINT * self.rng.randf_range(0.93, 1.0);
                    let kind = PICKUP_KINDS[((n + 2 * t) % PICKUP_KINDS.len() as i64) as usize];
                    let inner = crate::var::shared(crate::inner::Inner::new(&mut self.rng));
                    let height = clampf(self.rng.randfn(hh[0], hh[1]), hh[2], hh[3]);
                    let lefty = self.rng.randf() < LEFTY_SHARE_POP;
                    let e = dict! {"number" => n, "gender" => gender, "group" => group, "look" => look, "style" => style,
                        "speed" => speed, "kind" => kind, "inner" => inner, "points" => 0, "sat" => 0,
                        "height" => height, "lefty" => lefty};
                    self.squads.at(t).arr().push(e);
                    n += 1;
                }
            }
            self.squad_on.set(t, Arr::new());
        }
    }
    pub fn pickup_apply_(&mut self, t: i64, i: i64, k: i64) {
        let e = self.squads.at(t).arr().at(k).dict();
        let p = self.teams[t as usize][i as usize];
        self.pl[p].number = e.at("number").i();
        self.pl[p].speed = e.at("speed").f();
        self.pl[p].set_kind(&e.at("kind").s());
        self.rate_(p, e.at("style").i() + 1);
        self.pl[p].inner = e.at("inner").inner();
        self.pl[p].gender = e.at("gender").s().to_string();
        self.pl[p].look = e.at("look").s().to_string();
        self.pl[p].ethnicity = e.at("group").s().to_string();
        self.pl[p].height = e.at("height").f();
        self.pl[p].lefty = e.at("lefty").b();
        let man = &*e.at("gender").s() == "m";
        self.pl[p].throw_k = if man { MEN_THROW } else { 1.0 };
        self.pl[p].drop_k = if man { MEN_DROPS } else { 1.0 };
        if man {
            self.pl[p].jump_h += MEN_JUMP;
        }
    }
    pub fn pickup_bench(&mut self, t: i64) -> Arr {
        let out = Arr::new();
        let sq = self.squads.at(t).arr();
        let on = self.squad_on.at(t).arr();
        for k in 0..sq.len() as i64 {
            if !on.has(&Var::Int(k)) {
                out.push(sq.at(k));
            }
        }
        out
    }
    pub fn pickup_rotate_(&mut self) {
        for t in 0..2i64 {
            let sq = self.squads.at(t).arr();
            for k in 0..sq.len() as i64 {
                let e = sq.at(k).dict();
                if self.squad_on.at(t).arr().has(&Var::Int(k)) {
                    e.set("points", e.at("points").i() + 1);
                } else {
                    e.set("sat", e.at("sat").i() + 1);
                }
            }
            let before = self.squad_on.at(t).arr().duplicate(false);
            self.pickup_line_(t);
            let mut came: Vec<String> = Vec::new();
            let mut went: Vec<String> = Vec::new();
            let now = self.squad_on.at(t).arr();
            for kv in now.items() {
                if !before.has(&kv) {
                    came.push(format!("#{}", sq.at(kv.i()).dict().at("number").i()));
                }
            }
            for kv in before.items() {
                if !now.has(&kv) {
                    went.push(format!("#{}", sq.at(kv.i()).dict().at("number").i()));
                }
            }
            if !came.is_empty() {
                let msg = format!("{}: {} on for {}", self.names[t as usize], came.join(", "), went.join(", "));
                self.say(&msg);
            }
        }
        self.pickup_changes += 1;
    }
    pub fn pickup_line_(&mut self, t: i64) {
        let tu = t as usize;
        let sl: Vec<String> = self.pickup_slots.items().iter().map(|v| v.s().to_string()).collect();
        let mut need = [sl.iter().filter(|s| *s == "f").count() as i64, sl.iter().filter(|s| *s == "m").count() as i64];
        let sq = self.squads.at(t).arr();
        let nsq = sq.len() as i64;
        let gender_of = |k: i64| -> String { sq.at(k).dict().at("gender").s().to_string() };
        let chosen = Dict::new();
        let keep = Dict::new();
        for i in 0..sl.len() {
            let on_t = self.squad_on.at(t).arr();
            if i < on_t.len()
                && on_t.at(i as i64).i() >= 0
                && ((self.multi() && self._hum.has(Key::P(self.teams[tu][i])))
                    || (!self.multi() && self.own_on() && self.is_human(t) && i as i64 == self.own_slot))
            {
                let kk = on_t.at(i as i64).i();
                keep.set(kk, i as i64);
                chosen.set(kk, true);
                let gi = if gender_of(kk) == "f" { 0 } else { 1 };
                need[gi] = maxi(0, need[gi] - 1);
            }
        }
        for g in ["f", "m"] {
            let mut cand: Vec<i64> = Vec::new();
            for k in 0..nsq {
                if gender_of(k) == g && !keep.has(k) {
                    cand.push(k);
                }
            }
            let sat: Vec<i64> = (0..nsq).map(|k| sq.at(k).dict().at("sat").i()).collect();
            let pts: Vec<i64> = (0..nsq).map(|k| sq.at(k).dict().at("points").i()).collect();
            vu_gd::sort::sort_custom(&mut cand, |a, b| {
                let (a, b) = (*a as usize, *b as usize);
                sat[a] > sat[b] || (sat[a] == sat[b] && (pts[a] < pts[b] || (pts[a] == pts[b] && a < b)))
            });
            let ng = need[if g == "f" { 0 } else { 1 }];
            for j in 0..mini(ng, cand.len() as i64) {
                chosen.set(cand[j as usize], true);
            }
        }
        let old: Vec<i64> = self.squad_on.at(t).arr().items().iter().map(|v| v.i()).collect();
        let mut on: Vec<i64> = vec![-1; sl.len()];
        let mut placed: std::collections::HashSet<i64> = std::collections::HashSet::new();
        for i in 0..sl.len() {
            if i < old.len() && chosen.has(old[i]) && gender_of(old[i]) == sl[i] {
                on[i] = old[i];
                placed.insert(old[i]);
            }
        }
        for i in 0..sl.len() {
            if on[i] >= 0 {
                continue;
            }
            for kk in chosen.keys() {
                let k = match kk {
                    Key::I(k) => k,
                    _ => unreachable!(),
                };
                if !placed.contains(&k) && gender_of(k) == sl[i] {
                    on[i] = k;
                    placed.insert(k);
                    break;
                }
            }
        }
        for i in 0..sl.len() {
            if i < old.len() && old[i] >= 0 && old[i] != on[i] {
                let inner = match &self.pl[self.teams[tu][i]].inner {
                    Some(r) => Var::Inner(r.clone()),
                    None => Var::Nil,
                };
                sq.at(old[i]).dict().set("inner", inner);
            }
        }
        for k in 0..nsq {
            if on.contains(&k) && !old.contains(&k) {
                sq.at(k).dict().set("sat", 0);
            } else if !on.contains(&k) && old.contains(&k) {
                sq.at(k).dict().set("points", 0);
            }
        }
        self.squad_on.set(t, Arr::from_vec(on.iter().map(|x| Var::Int(*x)).collect()));
        for i in 0..sl.len() {
            if i >= old.len() || old[i] != on[i] {
                self.pickup_apply_(t, i as i64, on[i]);
            }
        }
    }
    pub fn pickup_zone_roles_(&mut self, t: i64) {
        let tu = t as usize;
        let mut on: Vec<PId> = Vec::new();
        for &q in self.teams[tu].clone().iter() {
            self.pl[q].zone_role = String::new();
            if !self.pl[q].benched {
                on.push(q);
            }
        }
        if on.is_empty() {
            return;
        }
        let mut i = on.len() as i64 - 1;
        while i > 0 {
            let j = self.rng.randi_range(0, i);
            on.swap(i as usize, j as usize);
            i -= 1;
        }
        let mut tall: Vec<PId> = on.iter().copied().filter(|&q| self.pl[q].gender == "m" && self.pl[q].height >= TALL).collect();
        {
            let pl = &self.pl;
            vu_gd::sort::sort_custom(&mut tall, |a, b| pl[*a].height > pl[*b].height);
        }
        let roles = Dict::new();
        if !tall.is_empty() && self.rng.randf() < TALL_DEEP {
            roles.set(Key::P(tall[0]), "deep");
        }
        let mut cups = 0;
        for &q in tall.iter() {
            if !roles.has(Key::P(q)) && cups < 3 && self.rng.randf() < TALL_CUP {
                roles.set(Key::P(q), "cup");
                cups += 1;
            }
        }
        let mut left: Vec<String> = PICKUP_ZONE.iter().map(|s| s.to_string()).collect();
        for k in roles.keys() {
            let r = roles.at(k).s().to_string();
            if let Some(pos) = left.iter().position(|x| *x == r) {
                left.remove(pos);
            }
        }
        for &q in on.iter() {
            if !roles.has(Key::P(q)) && !left.is_empty() {
                roles.set(Key::P(q), left.remove(0));
            }
        }
        for &q in on.iter() {
            self.pl[q].zone_role = roles.get(Key::P(q), "cup").s().to_string();
        }
    }
    pub fn spirit_start_(&mut self) {
        self.spirit_open = true;
        let w: usize = if self.score[0] > self.score[1] { 0 } else { 1 };
        self.spirit_lines = arr![format!("{} win {}-{}. Good game, everyone.", self.names[w], self.score[w], self.score[1 - w])];
        if let Some(h) = self.human {
            self.pl[h].steer = Vec3::ZERO;
        }
        for t in 0..2i64 {
            for i in 0..PLAYERS {
                let p = self.teams[t as usize][i as usize];
                if self.pl[p].benched {
                    continue;
                }
                let at = self.spirit_spot(t, i);
                self.pl[p].pos = at + at.normalized() * SPIRIT_STRIDE;
                self.pl[p].vel = Vec3::ZERO;
                self.pl[p].goal = at;
            }
        }
        self.disc.pos = Vec3::new(0.0, 0.02, 0.0);
        self.disc.vel = Vec3::ZERO;
    }
    pub fn spirit_spot(&mut self, t: i64, i: i64) -> Vec3 {
        let a = std::f64::consts::TAU * ((i * 2 + t) as f64) / ((if self.pickup { self.pickup_on } else { PLAYERS }) * 2) as f64;
        Vec3::new(a.cos(), 0.0, a.sin()) * SPIRIT_RADIUS
    }
    pub fn spirit_walk_(&mut self, dt: f64) {
        for t in 0..2i64 {
            for i in 0..PLAYERS {
                let p = self.teams[t as usize][i as usize];
                if self.pl[p].benched {
                    continue;
                }
                self.pl[p].steer = Vec3::ZERO;
                let g = self.spirit_spot(t, i);
                self.pl[p].goal = g;
                self.pl[p].jog = false;
                self.pl[p].move_(dt);
            }
        }
    }
    pub fn game_to(&mut self) -> i64 {
        if self.pickup { PICKUP_TO } else { GAME_TO }
    }
    pub fn late_from(&mut self) -> i64 {
        let to = self.game_to();
        to - maxi(1, roundi(4.0 * to as f64 / GAME_TO as f64))
    }
    pub fn pickup_tip_(&mut self, puller: i64) -> String {
        let t = self.human_team;
        let dd = |s: &Match, k: &str| -> i64 { s.stats.get(k, 0).i() - s._pk_last.get(k, 0).i() };
        let mut kind = "";
        if self.score[0] + self.score[1] > 0 {
            if dd(self, &format!("t{}_dropped", t)) + dd(self, &format!("t{}_drop", t)) > 0 {
                kind = "drop";
            } else if dd(self, &format!("t{}_stall", t)) > 0 {
                kind = "stall";
            } else if dd(self, &format!("t_team{}", t)) > 0 && self.rng.randf() < 0.6 {
                kind = "turnover";
            } else if self.rng.randf() < 0.5 {
                kind = if puller == t { "scored" } else { "conceded" };
            }
        }
        if kind == "" {
            kind = if puller == t { "pulling" } else { "receiving" };
        }
        let mates: Vec<PId> = self.teams[t as usize].iter().copied().filter(|&q| Some(q) != self.human && !self.pl[q].benched).collect();
        let who = mates[self.rng.randi_range(0, mates.len() as i64 - 1) as usize];
        let pool = TIPS.iter().find(|(k, _)| *k == kind).unwrap().1;
        let pick = pool[self.rng.randi_range(0, pool.len() as i64 - 1) as usize];
        format!("#{}: \"{}\"", self.pl[who].number, pick)
    }
    pub fn call_explain(&mut self) -> String {
        if !self.pickup {
            return String::new();
        }
        if !self.call.is_empty() {
            return "A foul: a defender's body hit the receiver as the disc came. No contest: she has it where it was. Contest: it goes back to the thrower.".to_string();
        }
        let can = self.human_can_call();
        if can == "Foul!" {
            return "Hit as the disc arrived? Call it: play stops and the other side answers (it's on your honour).".to_string();
        }
        if can == "Pick!" {
            return "Someone blocked your way to your player: call it, play stops while you catch up.".to_string();
        }
        String::new()
    }

    pub fn clear_preview(&mut self) {
        if !self.preview_path.is_empty() {
            self.preview_path = Vec::new();
            self.previews += 1;
        }
    }
    pub fn set_tp_preview(&mut self, on: bool) -> bool {
        if self.practice != "throw" || !self.tp_basket() || self.tp_preview == on {
            return false;
        }
        self.tp_preview = on;
        self.preview_path = Vec::new();
        self.last_preview = Arr::new();
        self.previews += 1;
        self.say(if on { "Preview: throws show their flight (again: throw it)" } else { "Throwing for real" });
        true
    }
    pub fn preview_again(&mut self) -> bool {
        if !self.tp_preview {
            return self.set_tp_preview(true);
        }
        if self.last_preview.is_empty() {
            return self.set_tp_preview(false);
        }
        let asked = self.last_preview.clone();
        self.set_tp_preview(false);
        let o = asked.at(2).dict().duplicate(false);
        o.erase("preview");
        self.user_throw_opts(asked.at(0).v3(), &asked.at(1).s(), o)
    }
}

impl Match {
    fn pk_last_snapshot_(&mut self) {
        self._pk_last = self.stats.duplicate(false);
    }
}

impl Match {
    fn bench_out_(&mut self) {
        for tt in 0..2usize {
            for &p in self.teams[tt].clone().iter() {
                self.pl[p].benched = true;
                self.pl[p].mark = None;
                self.pl[p].steer = Vec3::ZERO;
                self.pl[p].vel = Vec3::ZERO;
                self.pl[p].pos = Vec3::new(-30.0 + 4.0 * self.pl[p].idx as f64, 0.0, (field::HALF_W + 40.0) * (if tt == 0 { 1.0 } else { -1.0 }));
                self.pl[p].goal = self.pl[p].pos;
            }
        }
    }
}

fn capitalize_(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
        None => String::new(),
    }
}
