// SPDX-License-Identifier: MPL-2.0
#![allow(unused_variables, unused_mut, non_snake_case, clippy::too_many_arguments)]

use super::*;
use crate::throw_bundle as tb;
use crate::throw_solver;
use crate::var::Key;

fn flat(v: Vec3) -> Vec3 {
    Vec3::f32(v.x, 0.0, v.z)
}
fn start_instant() -> std::time::Instant {
    use std::sync::OnceLock;
    static T0: OnceLock<std::time::Instant> = OnceLock::new();
    *T0.get_or_init(std::time::Instant::now)
}
fn ticks_msec() -> i64 {
    start_instant().elapsed().as_millis() as i64
}
pub(crate) fn ticks_usec() -> i64 {
    start_instant().elapsed().as_micros() as i64
}
fn path_arr(p: &[(f64, Vec3)]) -> Arr {
    Arr::from_vec(p.iter().map(|(t, v)| Var::Arr(arr![*t, *v])).collect())
}
fn windup_get(kind: &str, default: f64) -> f64 {
    get(WINDUP, kind).unwrap_or(default)
}

impl Match {
    fn hum_has(&self, p: Option<PId>) -> bool {
        match p {
            Some(p) => self._hum.has(Key::P(p)),
            None => false,
        }
    }
    fn team_of_off(&self) -> Vec<PId> {
        self.teams[self.offence as usize].clone()
    }
    fn team_of_def(&self) -> Vec<PId> {
        self.teams[(1 - self.offence) as usize].clone()
    }
    fn firefighter_of(&self, p: PId) -> f64 {
        self.pl[p].inner.as_ref().unwrap().borrow().firefighter
    }
    fn manager_of(&self, p: PId) -> f64 {
        self.pl[p].inner.as_ref().unwrap().borrow().manager
    }

    pub fn pickup_by_(&mut self, t: i64, spot: Vec3) {
        self.holder = None;
        let own = self.own_of(t);
        self.receiver = if self.own_of(t).is_some() { self.nearest_(t, spot, own) } else { self.nearest_(t, spot, None) };
        if self.multi() && self.hum_has(self.receiver) {
            let mut best = 1e9;
            for q in self.teams[t as usize].clone() {
                if !self.pl[q].benched && !self.hum_has(Some(q)) && self.pl[q].pos.distance_to(spot) < best {
                    best = self.pl[q].pos.distance_to(spot);
                    self.receiver = Some(q);
                }
            }
        }
        let r = self.receiver.unwrap();
        self.pl[r].role = "fetch".to_string();
        self.pl[r].goal = spot;
        for q in self.teams[t as usize].clone() {
            if Some(q) != self.receiver {
                self.pl[q].role = "stack".to_string();
                self.pl[q].timer = self.rng.randf_range(1.0, 3.0);
            }
        }
        for q in self.teams[(1 - t) as usize].clone() {
            self.pl[q].role = if self.defence[(1 - t) as usize] == "zone" { "zone" } else { "guard" }.to_string();
        }
        self.set_phase(Phase::PICKUP);
    }
    pub fn pickup_(&mut self, _dt: f64) {
        if self.ez_carry.is_some() {
            self.ez_carry_step_();
            return;
        }
        let dp = flat(self.disc.pos);
        if crate::fixes::pickup_retarget() {
            if let Some(r) = self.receiver {
                if self.pl[r].goal.distance_to(dp) > 0.3 {
                    self.pl[r].goal = dp;
                }
            }
        }
        if self.multi() {
            for q in self.team_of_off() {
                if self.hum_has(Some(q)) && Some(q) != self.receiver && self.pl[q].pos.distance_to(dp) < 0.5 {
                    self.ez_take_(q);
                    return;
                }
            }
        }
        let mine = self.own_of(self.offence);
        if mine.is_some() && mine != self.receiver && self.pl[mine.unwrap()].pos.distance_to(dp) < 0.5 {
            self.ez_take_(mine.unwrap());
            return;
        }
        if self.pl[self.receiver.unwrap()].pos.distance_to(dp) < 0.5 {
            let r = self.receiver.unwrap();
            self.ez_take_(r);
        }
    }
    pub fn take_(&mut self, p: Option<PId>) {
        let p = p.unwrap();
        self.three_cut.erase(Key::P(p));
        self.pop = Dict::new();
        self.holder = Some(p);
        self.receiver = None;
        self.pl[p].role = "hold".to_string();
        self.pl[p].steer = Vec3::ZERO;
        self.disc.vel = Vec3::ZERO;
        self.stall = 0.0;
        self.stall_called = 0;
        self._count_by = None;
        self._infraction = "".to_string();
        self.hold_time = 0.0;
        self.look_again = 0.0;
        self.faking = 0.0;
        self.fake_then = Arr::new();
        self.pivot = Vec3::ZERO;
        self.pivot_ang = 0.0;
        self.space_foul = false;
        self.fake_bite_pending = false;
        self.fakes_left = self.rng.randi_range(1, 2);
        self.auto_fakes = 0;
        self.ai_fakes = 0;
        self.hold_fakes = 0;
        self.bitten = "".to_string();
        self.bite_left = 0.0;
        self.bite_by = None;
        self.bite_shift = Vec3::ZERO;
        let u = self.body_rng.randf();
        self.ai_fake_in = self.fake_gap(u);
        self.look_left = 0.0;
        self.dump_faked = false;
        let u = self.rng.randf();
        self.auto_fake_in = self.fake_gap(u);
        self.prompt_to = None;
        self._cut_seen = Dict::new();
        self.huck_fake = self.last_break
            && self.last_gain >= BIG_GAIN
            && self.thrower.is_some()
            && self.pl[self.thrower.unwrap()].team == self.pl[p].team;
        if self.huck_fake {
            self.auto_fake_in = 0.35;
        }
        self.last_break = false;
        self.set_phase(Phase::HOLD);
        if self.pick_pending {
            self.pick_pending = false;
            self.pick_left = PICK_STOP;
        }
        let cont_c = if self.cont_cuts && self.cont_started { self.cont_by } else { None };
        if self.cont_cuts {
            self.cont_was = cont_c.filter(|&c| c != p);
            self.cont_go_was = self.cont_go_by.take().filter(|&c| c != p);
            self.cont_by = None;
            self.cont_started = false;
        }
        let mut cont: Option<PId> = None;
        let mut cont_room = -1.0;
        self.cont_go.clear();
        for q in self.team_of_off() {
            if q != p && self.run_on && self.runs_on_(Some(q), Some(p)) {
                continue;
            }
            if q != p && cont_c == Some(q) && self.pl[q].role == "cut" && !self.pl[q].legs.is_empty() {
                continue;
            }
            if q != p && self.zb_keeps_legs_(q, p) {
                continue;
            }
            self.pl[q].legs = Arr::new();
            self.pl[q].chain = 0;
            if q != p {
                self.pl[q].role = "stack".to_string();
                self.pl[q].timer = self.rng.randf_range(0.8, 2.8);
                let mut room = 1e9;
                for x in self.team_of_def() {
                    if !self.pl[x].benched {
                        room = minf(room, self.pl[x].pos.distance_to(self.pl[q].pos));
                    }
                }
                if room > cont_room && !self.pl[q].benched {
                    cont_room = room;
                    cont = Some(q);
                }
            }
        }
        if let Some(c) = cont {
            self.pl[c].timer = self.rng.randf_range(0.2, 0.5);
            if self.run_on {
                self.cont_go.set(Key::P(c), true);
            }
        }
        self.zone_continuation_(Some(p));
        self.zb_caught_(p);
        self.zc_caught_(p);
        self.trap_check_(1 - self.offence);
        self.defence_roles_(1 - self.offence);
    }
    pub fn runs_on_(&mut self, q: Option<PId>, catcher: Option<PId>) -> bool {
        let q = q.unwrap();
        let c = catcher.unwrap();
        let (qp, vel) = (&self.pl[q], self.pl[q].vel);
        if qp.role != "cut" || qp.benched || qp.legs.is_empty() || Vec2::f32(vel.x, vel.z).length() < RUN_ON_SPEED {
            return false;
        }
        let l0 = qp.legs.at(0).dict();
        if l0.get("fake", false).truthy() || l0.get("plant", false).truthy() || l0.get("read", false).truthy() || l0.get("bite", false).truthy() {
            return false;
        }
        let end = qp.legs.at(-1).dict().at("to").v3();
        let cp = self.pl[c].pos;
        end.distance_to(flat(cp)) >= RUN_ON_CLEAR && (end.x as f64 - cp.x as f64) * self.dir[self.offence as usize] as f64 > -3.0
    }
    pub fn marker_(&mut self) -> Option<PId> {
        for q in self.team_of_def() {
            if self.pl[q].benched {
                continue;
            }
            if self.pl[q].role == "mark" || (self.pl[q].mark == self.holder && self.defence[(1 - self.offence) as usize] == "person") {
                return Some(q);
            }
        }
        None
    }
    pub fn count_legal_(&mut self, m: Option<PId>) -> bool {
        if m != self._count_by {
            if self._count_by.is_some() && self.stall_called > 0 {
                self.say("Stalling one: a new marker");
            }
            self._count_by = m;
            self.stall = 0.0;
            self.stall_called = 0;
        }
        let m = m.unwrap();
        let h = self.holder.unwrap();
        let (mp, hp) = (self.pl[m].pos, self.pl[h].pos);
        let gap = Vec2::new(mp.x as f64 - hp.x as f64, mp.z as f64 - hp.z as f64).length();
        if gap >= COUNT_RANGE {
            if self.stall_called > 0 || self.stall > 0.0 {
                self.stall = 0.0;
                self.stall_called = 0;
            }
            self._infraction = "".to_string();
            return false;
        }
        let bad = self.marking_infraction(Some(m));
        if bad == "" {
            self._infraction = "".to_string();
            return true;
        }
        if self._infraction == "" {
            self._infraction = bad.clone();
            let n = self.stats.get("marking", 0i64).i() + 1;
            self.stats.set("marking", n);
            let mut back = maxi(self.stall_called - 1, 0);
            let cap = if bad == "disc space" { "Disc Space" } else if bad == "double team" { "Double Team" } else { &bad };
            let mut msg = format!("\"{}\": the count back to {}", cap, back);
            if bad == "disc space" && crate::fixes::mark_spacing_foul() {
                back = 0;
                msg = "\"Disc Space\": foul, the stall count restarts".to_string();
            }
            self.say(&msg);
            self.stall = back as f64;
            self.stall_called = if back > 0 { back - 1 } else { 0 };
        }
        false
    }
    pub fn marking_infraction(&mut self, m: Option<PId>) -> String {
        if self.holder.is_none() || m.is_none() {
            return "".to_string();
        }
        let h = self.holder.unwrap();
        let mu = m.unwrap();
        let (mpos, hpos, hvel) = (self.pl[mu].pos, self.pl[h].pos, self.pl[h].vel);
        let to_m = Vec3::new(mpos.x as f64 - hpos.x as f64, 0.0, mpos.z as f64 - hpos.z as f64);
        if to_m.length() < DISC_SPACE - DS_SLACK {
            let thrower_in = Vec3::new(hvel.x as f64, 0.0, hvel.z as f64).dot(if to_m.length() > 0.01 { to_m.normalized() } else { Vec3::ZERO });
            if thrower_in < 0.5 {
                return "disc space".to_string();
            }
        }
        for q in self.team_of_def() {
            if q == mu || self.pl[q].benched || self.pl[q].pos.distance_to(hpos) >= DOUBLE_TEAM - DT_SLACK {
                continue;
            }
            let sp = Vec2::new(self.pl[q].vel.x as f64, self.pl[q].vel.z as f64).length();
            if sp >= RUN_ACROSS || (sp > 0.8 && self.pl[q].goal.distance_to(hpos) >= DOUBLE_TEAM - DT_SLACK) {
                continue;
            }
            let qm = self.pl[q].mark;
            let guarding = qm.is_some()
                && qm != self.holder
                && self.pl[qm.unwrap()].team == self.offence
                && self.pl[qm.unwrap()].pos.distance_to(self.pl[q].pos) < GUARD_NEAR;
            if !guarding {
                return "double team".to_string();
            }
        }
        "".to_string()
    }
    pub fn count_every(&mut self) -> f64 {
        if self.pickup { PICKUP_COUNT } else { 1.0 }
    }
    pub fn ai_stall(&mut self) -> f64 {
        self.stall * self.count_every()
    }
    pub fn hold_(&mut self, dt: f64) {
        let off = self.offence;
        if CUT_DRILLS.contains(&self.practice.as_str()) && self.cs_hold_(dt) {
            return;
        }
        if SMALL_DRILLS.contains(&self.practice.as_str()) && self.sd_hold_(dt) {
            return;
        }
        if self.pickup && self.small_game {
            self.ss_throw_();
        }
        if self.practice == "leg_cut" && self.holder == Some(self.teams[off as usize][0]) && !self.pl[self.teams[off as usize][1]].legs.is_empty() {
            let q = self.teams[off as usize][1];
            self.lc_now = self.lc_leg(Some(q));
        }
        if self.practice == "leg_cut" && self.hold_time > LC_TIME && self.pr_result == "" {
            self.pr_count_(false);
            self.pr_result = "NO THROW: all three legs gone by".to_string();
            self.end_possession_();
            self.set_phase(Phase::GOAL);
            return;
        }
        let h = self.holder.unwrap();
        self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
        if self.ez_back_(h) {
            return;
        }
        if self.pick_left > 0.0 {
            return;
        }
        if self.practice == "mark_drill" && !self.is_human(off) && self.hold_time < MD_WAIT {
            self.hold_time += dt;
            return;
        }
        self.hold_time += dt;
        self.bite_tick_(dt);
        let m = self.marker_();
        if DEF_COUNT.contains(&self.practice.as_str()) && !self.is_human(off) && self.hold_time > 0.8 {
            self.stall += dt / self.count_every();
            let nc = self.stall as i64;
            if nc > self.stall_called && nc >= 1 {
                self.stall_called = nc;
                if nc >= STALL {
                    let n = self.stats.at("stalls").i() + 1;
                    self.stats.set("stalls", n);
                    self.say("\"Ten\": stall");
                    let hp = self.pl[h].pos;
                    self.turnover_(hp, "stall", Some(h));
                    return;
                }
                self.say(&format!("Stalling {}", nc));
            }
        } else if self.practice != "" {
            if (!self.is_human(off) || self.ai_holds()) && self.hold_time > 0.8 {
                let cap = if self.cutter_seat.is_some() { 7.0 } else { (STALL - 1) as f64 };
                self.stall = minf(self.stall + dt, cap);
            }
        } else if m.is_some() && self.hold_time > 0.8 && self.count_legal_(m) {
            self.stall += dt / self.count_every();
            let n = self.stall as i64;
            if n > self.stall_called && n >= 1 {
                self.stall_called = n;
                if n >= STALL {
                    let c = self.stats.at("stalls").i() + 1;
                    self.stats.set("stalls", c);
                    self.say("\"Ten\": stall");
                    let hp = self.pl[h].pos;
                    self.turnover_(hp, "stall", Some(h));
                    return;
                }
                self.say(&format!("Stalling {}", n));
            }
        }
        self.holder_body_(dt);
        if self.windup_left > 0.0 {
            self.windup_left -= dt;
            if self.windup_left <= 0.0 {
                let r = self.pending.take();
                let to = self.pending_to.take();
                self.throw_(r.unwrap(), to);
            }
            return;
        }
        if !self.is_human(off) || self.ai_holds() {
            self.ai_throw_();
        } else if self.faking > 0.0 {
            self.faking -= dt;
            self.fake_end_();
            if self.faking <= 0.0 && !self.fake_then.is_empty() {
                let f = self.fake_then.clone();
                self.fake_then = Arr::new();
                self.user_throw_opts(f.at(0).v3(), &f.at(1).s(), f.at(2).dict());
            }
        } else {
            self.auto_fake_(dt);
            if self.human_aiming && !(crate::fixes::thrower_pivot() && self.pivot_ang != 0.0) {
                let hp = self.pl[h].pos;
                let to_aim = Vec3::new(self.human_aim.x as f64 - hp.x as f64, 0.0, self.human_aim.z as f64 - hp.z as f64);
                self.pivot = if to_aim.length() > 2.0 { to_aim.normalized() * PIVOT_AIM } else { Vec3::ZERO };
            }
        }
    }
    pub fn pivot_turn(&mut self, dir: f64, dt: f64) -> bool {
        if !crate::fixes::thrower_pivot() || self.phase != Phase::HOLD || dir.abs() < 0.05 {
            return false;
        }
        let Some(h) = self.holder else { return false };
        if !self.is_human(self.offence) || self.ai_holds() || self.offence != self.acting_team() || self.windup_left > 0.0 || self.faking > 0.0 || self.pick_left > 0.0 {
            return false;
        }
        let tau = std::f64::consts::TAU;
        let a = (self.pivot_ang + clampf(dir, -1.0, 1.0) * PIVOT_RATE * dt).rem_euclid(tau);
        self.pivot_ang = if a < 0.01 || a > tau - 0.01 { 0.0 } else { a };
        true
    }
    pub fn start_throw_(&mut self, r: Shared<Release>, to: Option<PId>) {
        let off = self.offence;
        self.from_pull = false;
        if !self.is_human(off) || self.ai_holds() {
            self.human_threw = false;
            self.free_throw = false;
            self.aimed_at = None;
        }
        if self.practice == "you_cut" && self.cutter_seat.is_some() {
            self.cs_vel = self.pl[self.cutter_seat.unwrap()].vel;
        }
        if self.practice == "moving_recv" && self.cutter_seat.is_some() && self.marker_().is_some() {
            self.mr_angle = self.mr_angle_now();
        }
        if let Some(t) = to {
            self.pl[t].legs = Arr::new();
        }
        let r = self.rub_it_in_(r, to).unwrap();
        self.pending = Some(r.clone());
        self.pending_to = to;
        self.clear_preview();
        self.dishing = self.set_play == "give_and_go" && to.is_some() && self.pl[to.unwrap()].role == "set_dish";
        if let Some(t) = to {
            self.pl[t].role = "receive".to_string();
        }
        self.windup_kind = r.borrow().kind.clone();
        self.windup_by = self.holder;
        self.windup_left = self.windup_for(r.clone());
        self.windups += 1;
        self.sk_pending = if self.is_human(off) && !self.ai_holds() && !self.cs_throwing { self.throw_skills_(r.clone(), to) } else { Arr::new() };
    }
    pub fn over_time_(&mut self, dist: f64) -> f64 {
        if dist <= BLADE_RANGE { 0.4 + 0.085 * dist } else { 0.55 + 0.14 * dist }
    }
    pub fn open_at_(&mut self, spot: Vec3) -> bool {
        let nd = self.nearest_(1 - self.offence, spot, None);
        nd.is_none() || self.pl[nd.unwrap()].pos.distance_to(spot) >= IO_NEAR
    }
}

#[derive(Clone)]
struct Cand {
    sc: f64,
    p: PId,
    spot: Vec3,
    margin: f64,
    progress: f64,
    zrole: String,
    kind: String,
    blocked: bool,
}

impl Match {
    pub fn ai_throw_(&mut self) {
        let h = self.holder.unwrap();
        if self.from_pull && self.hold_time < PULL_SET_MAX && !self.d_set_() {
            return;
        }
        let fire = self.firefighter_of(h);
        let mgr = self.manager_of(h);
        let hurried = fire > 0.1;
        if self.ai_task >= 0 {
            self.ai_task = -1;
            let done = self.ai_plan.clone();
            self.ai_plan = Dict::new();
            self.ai_delay = lerpf(self.ai_delay, (ticks_msec() - done.at("t0").i()) as f64 / 1000.0, 0.3);
            if done.at("holder").p() == self.holder && self.faking <= 0.0 {
                self.ai_finish_(done);
            }
            return;
        }
        if self.hold_time < (if hurried { 0.3 } else { QUICK_LOOK }) {
            return;
        }
        if self.faking > 0.0 {
            self.faking -= DT;
            self.fake_end_();
            return;
        }
        if self.look_again > 0.0 {
            self.look_again -= DT;
            if !self.look_quiet {
                self.ai_look_fake_();
            }
            return;
        }
        self.look_quiet = false;
        let off = self.offence;
        let d: i64 = self.dir[off as usize];
        let df = d as f64;
        let zone = self.defence[(1 - off) as usize] == "zone";
        let w = 0.5 * (windup_get("backhand", 0.35) + windup_get("forehand", 0.35));
        let mut best: Option<PId> = None;
        let mut best_score = -1e9;
        let mut best_margin = -1e9;
        let mut best_spot = Vec3::ZERO;
        let mut best_kind = String::new();
        let mut safe: Option<PId> = None;
        let mut safe_margin = -1e9;
        let mut safe_key = -1e9;
        let mut safe_spot = Vec3::ZERO;
        let zk = self.others_();
        let swung = zone && self.last_gain < 3.0 && self.hold_time < 2.5;
        let mut cands: Vec<Cand> = Vec::new();
        let seen_pose = self.mark_pose_seen();
        let hpos = self.pl[h].pos;
        for p in self.team_of_off() {
            if Some(p) == self.holder || self.pl[p].benched || (!self.cut_only.is_empty() && !self.cut_only.has(&Var::P(p))) {
                continue;
            }
            let zrole = if zone { let k = zk.find(&Var::P(p)); self.zone_slot_(k) } else { String::new() };
            let spaces: Vec<f64> = if self.practice == "moving_recv" {
                vec![0.0]
            } else if hurried {
                vec![0.0, 4.0, DEEP_SPACE]
            } else {
                vec![0.0, 4.0]
            };
            if let Some((s_spot, s_margin)) = self.zc_space_(h, p, w) {
                let mut progress = (s_spot.x as f64 - hpos.x as f64) * df;
                if progress < 0.0 {
                    progress *= BACK_COST;
                }
                let mut sc = clampf(s_margin, -2.0, 2.0) * 3.0 * (1.0 - minf(1.0, 2.0 * fire)) + 0.06 * (1.0 - 0.6 * mgr) * progress;
                if field::in_attacking_endzone(s_spot, d) {
                    sc += 2.0;
                }
                cands.push(Cand { sc, p, spot: s_spot, margin: s_margin, progress, zrole: zrole.clone(), kind: "space".to_string(), blocked: false });
                if sc > best_score {
                    best_score = sc;
                    best = Some(p);
                    best_margin = s_margin;
                    best_spot = s_spot;
                    best_kind = "space".to_string();
                }
            }
            for space in spaces {
                let mut spot = self.pl[p].pos;
                let mut t = 0.8 + w;
                for _k in 0..2 {
                    let (pp, pg) = (self.pl[p].pos, self.pl[p].goal);
                    let to_goal = Vec3::new(pg.x as f64 - pp.x as f64, 0.0, pg.z as f64 - pp.z as f64);
                    let mut ahead = Vec3::ZERO;
                    if to_goal.length() > 0.1 {
                        let pace = maxf(self.pl[p].vel.length(), if self.pl[p].role == "cut" { 0.8 * self.pl[p].speed } else { 2.0 });
                        ahead = to_goal.normalized() * minf(to_goal.length(), pace * t);
                    }
                    ahead += Vec3::new(df * space, 0.0, 0.0);
                    spot = pp + ahead;
                    spot = Vec3::new(
                        clampf(spot.x as f64, -field::pitch_l() + 1.0, field::pitch_l() - 1.0),
                        0.0,
                        clampf(spot.z as f64, -field::pitch_w() + 1.5, field::pitch_w() - 1.5),
                    );
                    t = w + 0.3 + spot.distance_to(hpos) / 16.0;
                }
                let dist = spot.distance_to(hpos);
                let near = if zone { ZONE_SHORT } else if self.practice == "moving_recv" { self.mr_near() } else { 5.0 };
                if dist < near || dist > throw_solver::MAX_REACH {
                    continue;
                }
                if (spot.x as f64) * df < -field::pitch_goal() + 1.0 || (spot.x as f64 - hpos.x as f64) * df < -BACK_MOST {
                    continue;
                }
                let r_t = self.pl[p].pos.distance_to(spot) / (self.pl[p].speed * 0.85) + 0.45;
                let mut d_t = 1e9;
                for q in self.team_of_def() {
                    if self.pl[q].role == "mark" {
                        continue;
                    }
                    let turn = if zone && self.pl[q].zone_role == "cup" && (spot.x as f64 - self.pl[q].pos.x as f64) * df > 0.5 { ZONE_CUP_TURN } else { 0.0 };
                    d_t = minf(
                        d_t,
                        maxf(self.pl[q].pos.distance_to(spot) - self.tune.at("def_reach").f(), 0.0) / (self.pl[q].speed * 0.85) + 0.25 + turn,
                    );
                }
                let breaking = self.is_break(hpos, spot);
                let mut lane_shut = (dist >= (if zone { ZONE_LANE_MIN } else { LANE_MIN }) || !zone) && !self.lane_open(hpos, spot, w, false);
                let mut cup = zone && self.through_cup(hpos, spot);
                let mut cand_kind = String::new();
                if cup && !breaking && dist <= THROUGH_RANGE && self.cup_gap(hpos, spot) >= THROUGH_GAP {
                    let t_thr = w + 0.3 + dist / 16.0;
                    let t_ovr = w + 0.2 + self.over_time_(dist);
                    if d_t - maxf(t_thr, r_t) >= d_t - maxf(t_ovr, r_t) {
                        cand_kind = "through".to_string();
                        cup = false;
                        lane_shut = false;
                        t = t_thr;
                    }
                }
                if cand_kind == "through" {
                } else if cup && !breaking && dist <= CLOUD_RANGE {
                    cand_kind = "cloud".to_string();
                    cup = false;
                    t = w + 0.2 + self.over_time_(dist);
                } else if cup && !breaking && dist <= OVER_RANGE {
                    cand_kind = "over".to_string();
                    cup = false;
                    t = w + 0.2 + self.over_time_(dist);
                } else if breaking
                    && self.handler_slot_(h)
                    && dist <= LEFTY_RANGE
                    && (spot - hpos).dot(Vec3::new(df, 0.0, 0.0).cross(Vec3::UP)) < 0.0
                    && (spot.x as f64 - hpos.x as f64) * df > LEFTY_GAIN
                {
                    cand_kind = "lefty".to_string();
                } else if breaking {
                    cand_kind = "high".to_string();
                }
                let margin = d_t - maxf(t, r_t);
                let blocked = breaking || cup || lane_shut;
                if zone
                    && self.zone_no_shut
                    && !(cand_kind == "cloud" || cand_kind == "over")
                    && dist >= ZONE_SHORT
                    && !self.lane_open(hpos, spot, w, true)
                {
                    continue;
                }
                if self.zone_look_log && zone {
                    let key = format!(
                        "{}{}{}",
                        zrole,
                        if cand_kind != "" { format!("/{}", cand_kind) } else { String::new() },
                        if lane_shut { "/shut" } else { "" }
                    );
                    let cur = self.zone_look.get(key.as_str(), -9.0).f();
                    self.zone_look.set(key.as_str(), maxf(cur, margin));
                }
                let safe_k = if zone && self.zb_on() { margin + self.zb_safe_k(h, spot) } else { margin };
                if safe_k > safe_key && !blocked {
                    safe_key = safe_k;
                    safe_margin = margin;
                    safe = Some(p);
                    safe_spot = spot;
                }
                if r_t > t + self.tune.at("late").f() + (if dist >= 30.0 { HOPE * fire } else { 0.0 }) {
                    continue;
                }
                let mut progress = (spot.x as f64 - hpos.x as f64) * df;
                if progress < 0.0 {
                    progress *= BACK_COST;
                }
                let wind_cost = WIND_RISK * self.wind_base.length() * maxf(t - w, 0.0);
                let mut sc = clampf(margin, -2.0, 2.0) * 3.0 * (1.0 - minf(1.0, 2.0 * fire)) + 0.06 * (1.0 - 0.6 * mgr) * progress
                    - (if dist > 40.0 { 1.0 } else { 0.0 })
                    - wind_cost;
                if dist >= 30.0 {
                    sc += self.tune.at("huck_urge").f() * fire;
                }
                if blocked {
                    let mut over_k = 0.5;
                    if cand_kind == "high" {
                        over_k = match seen_pose.as_str() {
                            "tight" => 0.3,
                            "deny_high" => 0.8,
                            _ => 0.5,
                        };
                    }
                    let nb = if self.no_break_on() { 2.0 } else { 1.0 };
                    sc -= self.tune.at("break_penalty").f()
                        * (if cand_kind == "high" || cand_kind == "lefty" { over_k } else { 1.0 })
                        * (1.0 + mgr)
                        * nb
                        * (if breaking { BREAK_CARE } else { 1.0 });
                }
                if lane_shut {
                    sc -= self.tune.at("lane_penalty").f() * (1.0 - minf(1.0, 3.0 * fire));
                }
                if field::in_attacking_endzone(spot, d) {
                    sc += 2.0;
                }
                if cand_kind == "through" {
                    sc -= THROUGH_RISK;
                }
                if cand_kind == "over" && self.no_ai_hammer() {
                    sc -= realism::OVER_NO_HAMMER;
                }
                if zone {
                    if zrole == "popper" {
                        sc += ZONE_POPPER;
                    }
                    if !(cand_kind == "cloud" || cand_kind == "over") && self.ring_through_(spot) {
                        sc += ZONE_THROUGH;
                    }
                    if swung && (zrole == "popper" || zrole == "deep") && progress > 5.0 {
                        sc += ZONE_CONTINUE;
                    }
                }
                if !zone && self.handler_slot_(p) && !self.handler_slot_(h) && self.o_style(off) == "handler" {
                    sc += HANDLER_TOUCH;
                }
                sc += self.cont_look(p);
                if !zone && self.zb_game() && !self.zb_look_person_(h, p, spot) {
                    continue;
                }
                if zone && self.zb_on() {
                    match self.zb_look_(h, p, spot, margin, &cand_kind, swung) {
                        Some(x) => sc += x,
                        None => continue,
                    }
                }
                cands.push(Cand { sc, p, spot, margin, progress, zrole: zrole.clone(), kind: cand_kind.clone(), blocked });
                if zone && self.ring_dbg && (cand_kind == "through" || self.ring_through_(spot)) {
                    let n = self.ring_n.at(0).i() + 1;
                    self.ring_n.set(0, n);
                }
                if sc > best_score {
                    best_score = sc;
                    best = Some(p);
                    best_margin = margin;
                    best_spot = spot;
                    best_kind = cand_kind.clone();
                }
            }
        }
        if self.zone_dbg_on && zone {
            if self._zd_holder != self.holder {
                self._zd_holder = self.holder;
                self._zd_best = Dict::new();
            }
            for c in cands.iter() {
                if c.progress >= 5.0 && c.margin > self._zd_best.get("margin", -99.0).f() {
                    self._zd_best = dict! {"margin" => c.margin, "gain" => c.progress, "role" => c.zrole.as_str(), "kind" => c.kind.as_str(), "blocked" => c.blocked, "at" => self.hold_time, "score" => c.sc};
                }
            }
        }
        let mut swing_at = (if zone { self.tune.at("zone_swing").f() } else { self.tune.at("swing").f() }) - 2.0 * mgr;
        if !zone && self.o_style(off) == "cutter" {
            swing_at = maxf(swing_at, RESET_LATE - 2.0 * mgr);
        }
        let mut swinging = false;
        if self.ai_stall() >= swing_at
            && (best.is_none() || best_margin < self.tune.at("margin").f() * (if zone { ZONE_MARGIN } else { 1.0 }))
            && safe.is_some()
            && safe_margin >= self.tune.at("swing_margin").f()
        {
            best = safe;
            best_spot = safe_spot;
            best_margin = safe_margin;
            best_kind = String::new();
            swinging = true;
        }
        if let (Some(b), false) = (best, swinging) {
            if let Some(bo) = self.zc_forced_open_(b, best_spot, hpos) {
                if bo < zonebeat::ZB_TIGHT_OPEN {
                    let mut pick: Option<(f64, usize)> = None;
                    for (i, c) in cands.iter().enumerate() {
                        if c.blocked || c.p == b {
                            continue;
                        }
                        let o = self.zc_forced_open_(c.p, c.spot, hpos).unwrap_or(-9.0);
                        if o > bo + zonec::ZC_FORCED_BETTER && pick.is_none_or(|(x, _)| o > x) {
                            pick = Some((o, i));
                        }
                    }
                    if let Some((_, i)) = pick {
                        let c = cands[i].clone();
                        best = Some(c.p);
                        best_spot = c.spot;
                        best_margin = c.margin;
                        best_kind = c.kind.clone();
                    }
                }
            }
        }
        if zone && self.ring_dbg {
            let n = self.ring_n.at(1).i() + 1;
            self.ring_n.set(1, n);
            if best.is_some() && (best_kind == "through" || self.ring_through_(best_spot)) {
                let n = self.ring_n.at(2).i() + 1;
                self.ring_n.set(2, n);
            }
        }
        if best.is_none() {
            return;
        }
        let best = best.unwrap();
        self.zb.margin = best_margin;
        if zone && self.zb_on() {
            self.zb.plan = if !best_kind.is_empty() {
                best_kind.clone()
            } else if self.ring_through_(best_spot) {
                "ring".to_string()
            } else {
                "flat".to_string()
            };
        }
        let mut need = self.tune.at("margin").f() * (if zone { ZONE_MARGIN } else { 1.0 });
        if zone && self.pace_on() {
            need *= pace::ZONE_NEED;
        }
        if best_kind == "through" || (zone && self.ring_through_(best_spot)) {
            need *= THROUGH_NEED;
        }
        if field::small_pitch() {
            need = SMALL_MARGIN;
        }
        let mut gate = false;
        if best_margin < need - 4.0 * fire && self.ai_stall() < 8.0 && !swinging {
            if !(self.ttb_gate && self.practice == "" && self.ttb_ai) {
                return;
            }
            gate = true;
        }
        if zone && self.zb_on() {
            self.zb.origin = if swinging { "stall" } else if gate { "gate" } else { "look" }.to_string();
        }
        if self.hold_time < (if zone { ZONE_LOOK } else { 1.0 })
            && !hurried
            && (best_margin < self.tune.at("margin").f() + WIDE_OPEN || best_kind != "")
            && self.cont_look(best) <= 0.0
        {
            return;
        }
        let right = Vec3::new(df, 0.0, 0.0).cross(Vec3::UP);
        let side = (best_spot - hpos).dot(right) * self.pl[h].hand();
        let flat_k = if side > 0.0 { "forehand" } else { "backhand" };
        let mut kind = flat_k.to_string();
        let mut io = false;
        let mut touch = false;
        let marker0 = self.marker_();
        let marked = marker0.is_some() && self.pl[marker0.unwrap()].pos.distance_to(hpos) < COUNT_RANGE;
        let b_dist = best_spot.distance_to(hpos);
        let b_gain = (best_spot.x as f64 - hpos.x as f64) * df;
        if best_kind == "space" {
        } else if best_kind == "cloud" {
            let mut u = self.rng.randf();
            if b_dist > BLADE_RANGE {
                u = OVER_BLADE + u * (1.0 - OVER_BLADE);
            }
            if u < OVER_BLADE {
                kind = "blade".to_string();
            } else if u < OVER_BLADE + OVER_HAMMER {
                kind = "hammer".to_string();
            } else if u < OVER_BLADE + OVER_HAMMER + OVER_HIGH {
                kind = format!("high_{}", flat_k);
            } else {
                kind = "cloud".to_string();
            }
        } else if best_kind == "high" {
            let give_around = 2.0 * (1.0 - self.mark_around());
            let u = self.rng.randf();
            let seen = self.mark_pose_seen();
            let low_k0 = BREAK_LOW * give_around * (if seen == "deny_high" { BREAK_LOW_DENY } else { 1.0 });
            let high_k = if seen == "tight" { BREAK_HIGH_TIGHT } else if seen == "deny_high" { 0.0 } else { BREAK_HIGH };
            let low_k = if seen == "tight" { 0.0 } else { low_k0 };
            if flat_k == "backhand"
                && !self.pl[h].lefty
                && self.handler_slot_(h)
                && b_dist <= LEFTY_RANGE
                && seen != "tight"
                && self.rng.randf() < LEFTY_SHARE * give_around
            {
                kind = "lefty_forehand".to_string();
            } else if u < low_k {
                kind = format!("low_{}", flat_k);
            } else if u < low_k + high_k {
                kind = format!("high_{}", flat_k);
            } else {
                kind = if flat_k == "forehand" { "backhand" } else { "forehand" }.to_string();
                io = true;
            }
        } else if best_kind == "lefty" {
            kind = "lefty_forehand".to_string();
        } else if best_kind == "through" {
            if self.rng.randf() < THROUGH_LOW {
                kind = format!("low_{}", flat_k);
            } else {
                kind = if flat_k == "forehand" { "backhand" } else { "forehand" }.to_string();
                io = true;
            }
        } else if best_kind == "over" {
            let u2 = self.rng.randf();
            if u2 < OVER_SCOOBER && b_dist <= throw_solver::range_of("scoober") {
                kind = "scoober".to_string();
            } else if u2 < OVER_SCOOBER + OVER_TOP_HIGH {
                kind = format!("high_{}", flat_k);
            } else {
                kind = "hammer".to_string();
            }
        } else if zone
            && absf((best_spot - hpos).dot(right)) >= ZONE_OVER_SWING
            && best_margin - maxf(self.over_time_(b_dist) - (0.3 + b_dist / 16.0), 0.0) > ZONE_OVER_SPARE
            && self.rng.randf() < ZONE_OVER_SHARE
        {
            let u3 = self.rng.randf();
            if u3 < 0.4 && b_dist <= throw_solver::range_of("cloud") {
                kind = "cloud".to_string();
            } else if u3 < 0.6 && b_dist <= BLADE_RANGE {
                kind = "blade".to_string();
            } else if u3 < 0.8 {
                kind = "hammer".to_string();
            } else {
                kind = format!("high_{}", flat_k);
            }
        } else if (b_gain > SWING_GAIN
            || (zone && self.zb_on() && zonebeat::zb_class(b_gain, absf(best_spot.z as f64 - hpos.z as f64), false) == "swings"))
            && b_dist <= throw_solver::TOUCH_RANGE
            && self.open_at_(best_spot)
        {
            touch = true;
        } else if marked
            && self.mark_pose_seen() != "deny_high"
            && self.rng.randf() < (if self.mark_pose_seen() == "tight" { OPEN_HIGH_TIGHT } else { OPEN_HIGH })
        {
            kind = format!("high_{}", flat_k);
        } else {
            let nd = self.nearest_(1 - off, best_spot, None);
            if nd.is_some() && self.pl[nd.unwrap()].pos.distance_to(best_spot) < IO_NEAR {
                let throw_right = (best_spot - hpos).normalized().cross(Vec3::UP);
                let offv = (self.pl[nd.unwrap()].pos - best_spot).dot(throw_right);
                io = if flat_k == "backhand" { offv < 0.0 } else { offv > 0.0 };
            }
        }
        let bundle = self.bundle_on();
        let brow = if !bundle {
            String::new()
        } else if self.tv_on() {
            self.bundle_kept_(h)
        } else {
            self.bundle_row_(h)
        };
        if self.realism_1217 && !bundle && realism::INVERTED.contains(&kind.as_str()) {
            let calls = best_kind == "over" || best_kind == "cloud" || (zone && self.through_cup(hpos, best_spot));
            if (kind == "hammer" && self.no_hammers_now()) || !self.ai_hammer_ok_(h, calls) {
                kind = if b_dist <= BLADE_RANGE {
                    "blade".to_string()
                } else if b_dist <= throw_solver::range_of("cloud") {
                    "cloud".to_string()
                } else {
                    format!("high_{}", flat_k)
                };
            }
        }
        if self.zone_dbg_on && zone {
            let mut fw = Dict::new();
            for c in cands.iter() {
                if c.progress >= 5.0 && c.margin > fw.get("margin", -99.0).f() {
                    fw = dict! {"margin" => c.margin, "gain" => c.progress, "role" => c.zrole.as_str(), "kind" => c.kind.as_str(), "blocked" => c.blocked, "score" => c.sc};
                }
            }
            let role = { let k = zk.find(&Var::P(best)); self.zone_slot_(k) };
            let entry = dict! {"gain" => (best_spot.x as f64 - hpos.x as f64) * df, "margin" => best_margin, "score" => best_score,
                "role" => role.as_str(), "kind" => kind.as_str(), "swinging" => swinging, "swung" => swung, "hold" => self.hold_time,
                "stall" => self.ai_stall(), "fw_now" => fw, "fw_hold" => self._zd_best.duplicate(false), "hurried" => hurried, "gate" => gate};
            self.zone_dbg.push(entry);
        }
        let float = if bundle {
            if brow == "floater" { self.float_plan_(best, best_spot, flat_k, swinging) } else { None }
        } else if best_kind == "space" {
            Some((zonec::ZC_SPACE_FLOAT, best_spot, "space"))
        } else if best_kind.is_empty() && !touch && !io {
            self.float_plan_(best, best_spot, &kind, swinging)
        } else {
            None
        };
        let mut best_spot = best_spot;
        if let Some((_, at, _)) = float {
            best_spot = at;
        }
        let bp = self.pl[best].pos;
        let bv = self.pl[best].vel;
        let to_goal = self.cut_end_(Some(best));
        let stall_now = self.ai_stall();
        let place = self.zc_place_(best, best_spot);
        let plan = dict! {"from" => hpos, "spot" => best_spot, "kind" => kind.as_str(), "io" => io, "touch" => touch, "flat" => flat_k,
            "to_pos" => bp, "to_goal" => to_goal, "to_vel" => bv, "extra" => 0.0, "best" => Some(best),
            "best_kind" => best_kind.as_str(), "side" => side, "swinging" => swinging, "hurried" => hurried, "zone" => zone, "fire" => fire,
            "stall" => stall_now,
            "mgr" => mgr, "holder" => self.holder, "place" => place, "gate" => gate};
        if let Some((fl, _, why)) = float {
            if !bundle {
                plan.set("floaty", fl);
            }
            plan.set("float_why", why);
            plan.set("place", Vec3::ZERO);
        }
        if self.practice == "" && self.ttb_ai && (float.is_none() || bundle) {
            self.ttb_plan_(plan.clone(), Some(best), w);
            if bundle {
                plan.set("bundle", true);
            }
            if gate || bundle {
                let mut cs = cands.clone();
                vu_gd::sort::sort_custom(&mut cs, |a, b| a.sc > b.sc);
                if bundle {
                    let first = Cand { sc: best_score, p: best, spot: best_spot, margin: best_margin, progress: 0.0, zrole: String::new(), kind: best_kind.clone(), blocked: false };
                    cs.insert(0, first);
                }
                let alts = Arr::new();
                let seen = Dict::new();
                for c in cs.iter() {
                    let cp = c.p;
                    if seen.has(Key::P(cp)) {
                        continue;
                    }
                    seen.set(Key::P(cp), true);
                    let csp = c.spot;
                    let cside = (csp - hpos).dot(right) * self.pl[h].hand();
                    let cp_pos = self.pl[cp].pos;
                    let cp_vel = self.pl[cp].vel;
                    let ce = self.cut_end_(Some(cp));
                    let pl_ = if bundle && cp == best { plan.at("place").v3() } else { self.zc_place_(cp, csp) };
                    let rv = self.ttb_recv_(Some(cp), csp);
                    let rs = self.recv_src_(Some(cp));
                    alts.push(dict! {"best" => Some(cp), "spot" => csp, "to_pos" => cp_pos, "to_goal" => ce, "to_vel" => cp_vel, "side" => cside,
                        "flat" => if cside > 0.0 { "forehand" } else { "backhand" }, "place" => pl_, "recv" => rv,
                        "recv_src" => rs,
                        "best_kind" => if cp == best { best_kind.as_str() } else { "" }});
                    if alts.len() as i64 >= (if bundle { bundle::BUNDLE_LOOKS } else { GATE_LOOKS }) {
                        break;
                    }
                }
                plan.set("alts", alts);
            }
        }
        if self.async_ai {
            plan.set("extra", self.ai_delay);
            plan.set("t0", ticks_msec());
            self.ai_plan = plan.clone();
            self.ai_solve_(plan);
            self.ai_task = 0;
            return;
        }
        self.ai_solve_(plan.clone());
        self.ai_finish_(plan);
    }
}

impl Match {
    pub fn ai_solve_(&mut self, plan: Dict) {
        if plan.get("bundle", false).truthy() {
            self.ai_bundle_(plan.clone());
            if plan.has("r") || plan.get("bundle_wait", false).truthy() {
                return;
            }
            plan.set("bundle_fallback", true);
        }
        if plan.get("ttb", false).truthy() && plan.get("gate", false).truthy() {
            let alts = plan.get("alts", Arr::new()).arr();
            let pool = Arr::new();
            let t0 = ticks_usec();
            for i in 0..alts.len() as i64 {
                let alt = alts.at(i).dict();
                for (k, v) in alt.items() {
                    plan.set(k, v);
                }
                for ev in self.ttb_weigh_(plan.clone(), t0).items() {
                    let e = ev.arr();
                    let res = e.at(1).dict();
                    if res.at("ok").truthy() && res.at("near_d").f() <= self.zb_gate_near() {
                        let mut items = e.items();
                        items.push(Var::Int(i));
                        pool.push(Var::Arr(Arr::from_vec(items)));
                    }
                }
            }
            let bk = plan.get("best_kind", "").s();
            if plan.get("zone", false).truthy() && !(&*bk == "cloud" || &*bk == "over" || &*bk == "high") {
                let flat_f = Arr::new();
                for ev in pool.items() {
                    if !self.over_family_(ev.arr().at(0)) {
                        flat_f.push(ev);
                    }
                }
                if !flat_f.is_empty() {
                    return self.ai_solve_gate_(plan, alts, flat_f);
                }
            }
            return self.ai_solve_gate_(plan, alts, pool);
        }
        if plan.get("ttb", false).truthy() {
            self.ai_ttb_(plan.clone());
            if plan.has("r") {
                return;
            }
            plan.set("ttb_none", true);
        }
        let mut kind = plan.at("kind").s().to_string();
        let mut io = plan.at("io").b();
        let mut touch = plan.at("touch").b();
        let flat_k = plan.at("flat").s().to_string();
        let from = plan.at("from").v3();
        let best_spot = plan.at("spot").v3() + plan.get("place", Vec3::ZERO).v3();
        let mut r: Option<Shared<Release>> = None;
        let floaty = plan.get("floaty", 0.0).f();
        if floaty > 0.0 {
            let rr = throw_solver::solve_shaped(from, best_spot, &kind, false, false, 0.0, floaty, 0.0, 0.0, 0.0);
            if rr.borrow().reachable {
                plan.set("r", rr);
                plan.set("kind", kind.as_str());
                plan.set("io", false);
                plan.set("touch", false);
                return;
            }
            plan.set("floaty", 0.0);
        }
        if touch {
            let rr = throw_solver::solve_touch(from, best_spot, &kind);
            touch = rr.borrow().reachable;
            r = Some(rr);
        }
        if !touch {
            r = Some(throw_solver::solve_auto(from, best_spot, &kind, io));
        }
        let mut r = r.unwrap();
        if !r.borrow().reachable && (kind != flat_k || io) {
            kind = flat_k.clone();
            io = false;
            r = throw_solver::solve_auto(from, best_spot, &kind, false);
        }
        let t_real = windup_get(&kind, 0.35) + r.borrow().flight_time + plan.at("extra").f();
        let to_pos = plan.at("to_pos").v3();
        let to_goal3 = plan.at("to_goal").v3();
        let to_vel = plan.at("to_vel").v3();
        let to_goal = Vec3::new(to_goal3.x as f64 - to_pos.x as f64, 0.0, to_goal3.z as f64 - to_pos.z as f64);
        if to_goal.length() > 0.1 && to_vel.length() > 1.0 {
            let mut lead = to_pos + to_goal.normalized() * minf(to_goal.length(), to_vel.length() * t_real);
            lead = Vec3::new(
                clampf(lead.x as f64, -field::pitch_l() + 1.0, field::pitch_l() - 1.0),
                0.0,
                clampf(lead.z as f64, -field::pitch_w() + 1.5, field::pitch_w() - 1.5),
            );
            lead += plan.get("place", Vec3::ZERO).v3();
            if lead.distance_to(best_spot) > 1.0 && lead.distance_to(from) > 5.0 {
                let r2 = if touch {
                    throw_solver::solve_touch(from, lead, &kind)
                } else {
                    throw_solver::solve_auto(from, lead, &kind, io)
                };
                if r2.borrow().reachable {
                    r = r2;
                }
            }
        }
        plan.set("r", r);
        plan.set("kind", kind.as_str());
        plan.set("io", io);
        plan.set("touch", touch);
    }

    fn ai_solve_gate_(&mut self, plan: Dict, alts: Arr, pool: Arr) {
        if plan.get("best_kind", "").s().as_ref() == "through" {
            let thr = Arr::new();
            for ev in pool.items() {
                if self.through_family_(ev.arr().at(0)) {
                    thr.push(ev);
                }
            }
            if !thr.is_empty() {
                return self.ai_solve_gate2_(plan, alts, thr);
            }
        }
        self.ai_solve_gate2_(plan, alts, pool)
    }
    fn ai_solve_gate2_(&mut self, plan: Dict, alts: Arr, pool: Arr) {
        let calls = matches!(&*plan.get("best_kind", "").s(), "over" | "cloud");
        let pool = self.ttb_hammer_filter_(&pool, calls);
        self.mix_cost_(pool.clone(), plan.clone());
        for _try in 0..TTB_TRIES {
            let over_alone = self.over_alone_(plan.clone());
            let choice = tb::pick(
                &pool,
                &plan.at("history").arr(),
                over_alone,
                &plan.get("style", "").s(),
                &plan.get("rows", Dict::new()).dict(),
            );
            if choice.is_empty() {
                break;
            }
            let alt = alts.at(choice.at(4).i()).dict();
            for (k, v) in alt.items() {
                plan.set(k, v);
            }
            if self.ttb_solve_pick_(plan.clone(), choice.clone(), alt.at("spot").v3()) && plan.at("ttb_near").f() <= self.zb_gate_near() {
                return;
            }
            plan.erase("r");
            pool.erase(&Var::Arr(choice));
        }
        plan.set("gate_none", true);
    }

    pub fn ai_finish_(&mut self, plan: Dict) {
        let h = self.holder.unwrap();
        if plan.get("gate_none", false).truthy() {
            let n = self.stats.get("gate_waits", 0i64).i() + 1;
            self.stats.set("gate_waits", n);
            self.look_again = LOOK_AGAIN;
            self.look_quiet = true;
            return;
        }
        if plan.get("bundle_wait", false).truthy() {
            self.bs.waits += 1;
            self.look_again = LOOK_AGAIN;
            self.look_quiet = true;
            return;
        }
        let forced = plan.get("bundle_forced", false).truthy();
        if plan.get("gate", false).truthy() {
            let n = self.stats.get("gate_throws", 0i64).i() + 1;
            self.stats.set("gate_throws", n);
        }
        if plan.get("ttb_none", false).truthy() && !plan.at("hurried").truthy() && self.ai_stall() < 7.0 && self.ttb_gate {
            let n = self.stats.get("none_waits", 0i64).i() + 1;
            self.stats.set("none_waits", n);
            self.look_again = LOOK_AGAIN;
            self.look_quiet = true;
            return;
        }
        if self.async_ai && !forced && plan.get("ttb", false).truthy() && plan.has("r") && !plan.at("hurried").truthy() && self.ai_stall() < 7.0 {
            let r0 = plan.at("r").rel().unwrap();
            let (arr_p, rpath, rkind) = {
                let b = r0.borrow();
                (b.arrival, path_arr(&b.path), b.kind.clone())
            };
            let live = self.ttb_snapshot_(plan.at("best").p(), Vec3::f32(arr_p.x, 0.0, arr_p.z));
            live.set("from", plan.at("from"));
            let w = self.windup_for(r0.clone());
            let mk = if rkind == "lefty_forehand" { LEFTY_HAND } else { 1.0 };
            if !self.ttb_weigh_one_(live, rpath, w, mk, "").at("ok").truthy() {
                let n = self.stats.get("stale_waits", 0i64).i() + 1;
                self.stats.set("stale_waits", n);
                self.look_again = LOOK_AGAIN;
                self.look_quiet = true;
                return;
            }
        }
        if self.zb_veto_(&plan) {
            self.look_again = LOOK_AGAIN;
            self.look_quiet = true;
            return;
        }
        let stall_now = self.ai_stall();
        self.last_src = format!(
            "{}{} near {:.2} stall {:.1}{}",
            if plan.get("gate", false).truthy() { "gate" } else { "read" },
            if plan.get("ttb_none", false).truthy() { "/none" } else { "" },
            plan.get("ttb_near", -1.0).f(),
            stall_now,
            if plan.at("swinging").truthy() { "/swing" } else { "" }
        );
        let r = plan.at("r").rel().unwrap();
        let kind = plan.at("kind").s().to_string();
        let best = plan.at("best").p().unwrap();
        let best_kind = plan.at("best_kind").s().to_string();
        let best_spot = plan.at("spot").v3();
        let side = plan.at("side").f();
        let swinging = plan.at("swinging").b();
        let hurried = plan.at("hurried").b();
        let zone = plan.at("zone").b();
        let fire = plan.at("fire").f();
        let mgr = plan.at("mgr").f();
        let (arrival, flight_time) = {
            let b = r.borrow();
            (b.arrival, b.flight_time)
        };
        let meet = Vec3::f32(arrival.x, 0.0, arrival.z);
        let r_meet = self.pl[best].pos.distance_to(meet) / (self.pl[best].speed * 0.85) + 0.45;
        if !zone && !hurried && !forced && self.ai_stall() < 7.0 && r_meet > windup_get(&kind, 0.35) + flight_time - self.tune.at("late").f() {
            let n = self.stats.get("late_waits", 0i64).i() + 1;
            self.stats.set("late_waits", n);
            self.look_again = LOOK_AGAIN;
            return;
        }
        let hpos = self.pl[h].pos;
        if !zone && !hurried && !forced && self.ai_stall() < 7.0 && !self.path_open(hpos, r.clone(), windup_get(&kind, 0.35)) {
            let n = self.stats.get("lane_waits", 0i64).i() + 1;
            self.stats.set("lane_waits", n);
            self.look_again = LOOK_AGAIN;
            return;
        }
        let marker = self.marker_();
        if (best_kind == "high" || best_kind == "lefty")
            && self.fakes_left > 0
            && !hurried
            && self.ai_stall() < FAKE_LATEST
            && marker.is_some()
            && self.pl[marker.unwrap()].pos.distance_to(hpos) < COUNT_RANGE
        {
            self.fakes_left -= 1;
            let sd = if side != 0.0 { -signf(side) } else { 1.0 };
            let low = self.body_rng.randf() < FAKE_LOW;
            self.fake_("pivot", sd, low);
            return;
        }
        let tk = plan.get("ttb_pick", "").s().to_string();
        if plan.get("ttb", false).truthy() {
            let picks = self.stats.get("ttb_picks", Dict::new()).dict();
            let pk = if tk != "" { tk.clone() } else { format!("(none: {})", plan.get("ttb_why", "").s()) };
            let n = picks.get(pk.as_str(), 0i64).i() + 1;
            picks.set(pk.as_str(), n);
            self.stats.set("ttb_picks", picks);
            let ms = Arr::from_vec(self.stats.get("ttb_ms", Arr::new()).arr().items());
            ms.push(plan.get("ttb_ms", 0.0).f());
            self.stats.set("ttb_ms", ms);
            if tk != "" {
                let rid = tk.split('@').next().unwrap().to_string();
                let rows = self.ai_rows.at(self.offence).dict();
                let n = rows.get(rid.as_str(), 0i64).i() + 1;
                rows.set(rid.as_str(), n);
                let rec = self.ai_recent.at(self.offence).arr();
                rec.push(tk.as_str());
                if rec.len() as i64 > AI_RECENT {
                    rec.pop_front();
                }
            }
        }
        if fire > 0.1 && best_spot.distance_to(hpos) >= 30.0 {
            let m = format!("#{} can't wait: the huck", self.pl[h].number);
            self.say(&m);
        } else if mgr > 0.3 && swinging {
            let m = format!("#{} plays it safe", self.pl[h].number);
            self.say(&m);
        }
        if plan.get("floaty", 0.0).f() > 0.0 && r.borrow().floaty > 0.0 {
            let n = self.stats.get("floaters", 0).i() + 1;
            self.stats.set("floaters", n);
            let why = plan.get("float_why", "").s().to_string();
            *self.rs.float_why.entry(why).or_default() += 1;
        }
        let brow = plan.get("bundle_row", "").s().to_string();
        let r = if !brow.is_empty() {
            self.bundle_soften_(r, &plan)
        } else {
            self.undagger_(r, self.pl[h].pos)
        };
        self.start_throw_(r, Some(best));
        self.bundle_thrown_(&brow, &plan);
    }
}

impl Match {

    pub fn ttb_plan_(&mut self, plan: Dict, best: Option<PId>, _w: f64) {
        let snap = self.ttb_snapshot_(best, plan.at("spot").v3());
        plan.merge(&snap, true);
        plan.set("ttb", true);
        let lv = Dict::new();
        for tg in ["overhead", "huck", "dump", "swing"] {
            let v = self.leaning(1 - self.offence, tg);
            lv.set(tg, v);
        }
        plan.set("leans", lv);
        let holder = self.holder;
        let fv = self.fav(1 - self.offence, holder);
        plan.set("fav", if fv.get("lean", 0.0).f() > 0.0 { fv } else { Dict::new() });
        plan.set("ttb_rot", self._ttb_rot);
        self._ttb_rot += AI_TTB_NEW;
        plan.set("history", self.ai_recent.at(self.offence).arr().duplicate(false));
        plan.set("style", if self.pickup { "show" } else { "match" });
        plan.set("rows", self.ai_rows.at(self.offence).dict().duplicate(false));
        plan.set("handler", self.handler_slot_(holder.unwrap()));
        let ok = self.mark_on_left_();
        plan.set("udbh_ok", ok);
    }
    pub fn rub_it_in_(&mut self, r: Shared<Release>, to: Option<PId>) -> Option<Shared<Release>> {
        let off = self.offence;
        if !self.pickup
            || self.practice != ""
            || self.bundle_on()
            || to.is_none()
            || (self.is_human(off) && !self.ai_holds())
            || r.borrow().kind == throw_solver::UDBH
        {
            return Some(r);
        }
        let arr_ = r.borrow().arrival;
        let at = Vec3::f32(arr_.x, 0.0, arr_.z);
        let hp = self.pl[self.holder.unwrap()].pos;
        let dd = Vec2::new(at.x as f64 - hp.x as f64, at.z as f64 - hp.z as f64).length();
        if !field::in_attacking_endzone(at, self.dir[off as usize])
            || !self.wide_open_(at)
            || dd < 12.0
            || dd > 25.0
            || self.rng.randf() >= UDBH_RUB
        {
            return Some(r);
        }
        let u = self
            .user_release_(hp, Vec3::new(at.x as f64, throw_solver::CATCH_HEIGHT, at.z as f64), throw_solver::UDBH, dict! {"roll" => 1.0}, true)
            .unwrap();
        if u.borrow().reachable { Some(u) } else { Some(r) }
    }
    pub fn wide_open_(&mut self, spot: Vec3) -> bool {
        let nd = self.nearest_(1 - self.offence, spot, None);
        match nd {
            None => true,
            Some(n) => {
                let p = self.pl[n].pos;
                Vec2::new(p.x as f64 - spot.x as f64, p.z as f64 - spot.z as f64).length() >= UDBH_OPEN
            }
        }
    }
    pub fn mark_on_left_(&mut self) -> bool {
        let h = match self.holder {
            None => return false,
            Some(h) => h,
        };
        let right = Vec3::new(self.dir[self.offence as usize] as f64, 0.0, 0.0).cross(Vec3::UP);
        let hp = self.pl[h].pos;
        for q in self.team_of_def() {
            if !self.pl[q].benched && self.pl[q].role == "mark" && self.pl[q].pos.distance_to(hp) < COUNT_RANGE {
                return (self.pl[q].pos - hp).dot(right) * self.pl[h].hand() < -0.3;
            }
        }
        true
    }
    pub fn ttb_snapshot_(&mut self, best: Option<PId>, spot: Vec3) -> Dict {
        let defs = Arr::new();
        let hp = self.pl[self.holder.unwrap()].pos;
        for q in self.team_of_def() {
            if self.pl[q].benched {
                continue;
            }
            let pq = &self.pl[q];
            let (pos, vel, speed, tall) = (flat(pq.pos), flat(pq.vel), pq.speed, pq.height);
            let is_mark = pq.role == "mark" && pq.pos.distance_to(hp) < COUNT_RANGE;
            let leap = (if pq.jump_h > JUMP_H + 0.1 { LEAP_MORE } else { 0.0 }) + maxf(pq.reach_extra(), 0.0) + (pq.jump_h - JUMP_H);
            let of = pq.mark;
            let pose = self.mark_pose_seen();
            defs.push(dict! {"pos" => pos, "vel" => vel, "speed" => speed, "tall" => tall, "mark" => is_mark, "of" => of,
                "leap" => leap, "pose" => pose.as_str()});
        }
        let recv = self.ttb_recv_(best, spot);
        let recv_src = self.recv_src_(best);
        let react = self.tune.at("react").f();
        let cup = self.cup_snapshot_();
        dict! {"defs" => defs, "recv" => recv, "recv_src" => recv_src, "react" => react, "react_wind" => react * PR_REACT, "cup" => cup}
    }
    pub fn ttb_recv_(&mut self, best: Option<PId>, spot: Vec3) -> Dict {
        let src = self.recv_src_(best);
        Self::recv_at_(src, spot)
    }
    pub fn cut_end_(&mut self, p: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        if self.pl[p].role == "cut" && !self.pl[p].legs.is_empty() {
            return self.pl[p].legs.at(-1).dict().at("to").v3();
        }
        self.pl[p].goal
    }
    pub fn recv_src_(&mut self, best: Option<PId>) -> Dict {
        let b = best.unwrap();
        let goal = self.cut_end_(best);
        let pb = &self.pl[b];
        dict! {"pos" => flat(pb.pos), "vel" => flat(pb.vel), "goal" => goal, "cut" => (pb.role == "cut"), "speed" => pb.speed,
            "vmax" => pb.top_speed(), "acc" => pb.accel, "decel" => pb.decel, "top" => CATCH_TOP + pb.reach_extra(), "who" => best}
    }
    pub fn recv_at_(src: Dict, spot: Vec3) -> Dict {
        let pos = src.at("pos").v3();
        let v = src.at("vel").v3();
        let goal = src.at("goal").v3();
        let run = Vec3::new(spot.x as f64 - pos.x as f64, 0.0, spot.z as f64 - pos.z as f64);
        let dir = if run.length() > 0.1 { run.normalized() } else { Vec3::ZERO };
        let on = Vec3::new(goal.x as f64 - pos.x as f64, 0.0, goal.z as f64 - pos.z as f64).dot(dir);
        let pace = maxf(v.length(), if src.at("cut").truthy() { 0.8 * src.at("speed").f() } else { 2.0 });
        dict! {"pos" => pos, "dir" => dir, "lag" => maxf(0.0, -v.dot(dir)) / src.at("decel").f(),
            "pace" => pace,
            "v0" => maxf(v.dot(dir), 0.0), "vmax" => src.at("vmax"), "acc" => src.at("acc"),
            "stop" => maxf(run.length(), on), "who" => src.at("who"), "speed" => src.at("speed"), "top" => src.at("top"), "reach" => REACH}
    }
    pub fn place_(&mut self, p: Option<PId>) -> Vec3 {
        let p = p.unwrap();
        let mut nd: Option<PId> = None;
        let mut nd_d = PLACE_NEAR;
        let pp = self.pl[p].pos;
        for q in self.team_of_def() {
            if self.pl[q].benched || self.pl[q].role == "mark" {
                continue;
            }
            let qp = self.pl[q].pos;
            let dd = Vec2::new(qp.x as f64 - pp.x as f64, qp.z as f64 - pp.z as f64).length();
            if dd < nd_d {
                nd_d = dd;
                nd = Some(q);
            }
        }
        let nd = match nd {
            None => return Vec3::ZERO,
            Some(n) => n,
        };
        let np = self.pl[nd].pos;
        let away = Vec3::new(pp.x as f64 - np.x as f64, 0.0, pp.z as f64 - np.z as f64);
        if away.length() > 0.05 { away.normalized() * PLACE } else { Vec3::ZERO }
    }
    pub fn ai_ttb_(&mut self, plan: Dict) {
        let weighed = self.ttb_weigh_(plan.clone(), ticks_usec());
        let calls = matches!(&*plan.get("best_kind", "").s(), "over" | "cloud");
        let weighed = self.ttb_hammer_filter_(&weighed, calls);
        self.mix_cost_(weighed.clone(), plan.clone());
        for _try in 0..TTB_TRIES {
            let over_alone = self.over_alone_(plan.clone());
            let choice = tb::pick(
                &weighed,
                &plan.at("history").arr(),
                over_alone,
                &plan.get("style", "").s(),
                &plan.get("rows", Dict::new()).dict(),
            );
            if choice.is_empty() {
                let why = if _try == 0 && !weighed.is_empty() {
                    "none ok"
                } else if _try == 0 {
                    "none solved"
                } else {
                    "none ok in full"
                };
                plan.set("ttb_why", why);
                return;
            }
            let spot = plan.at("spot").v3();
            if self.ttb_solve_pick_(plan.clone(), choice.clone(), spot) {
                return;
            }
            weighed.erase(&Var::Arr(choice));
        }
        plan.set("ttb_why", "none ok in full");
    }
    pub fn over_alone_(&mut self, plan: Dict) -> bool {
        plan.get("hurried", false).truthy() || plan.get("stall", 0.0).f() >= OVER_ALONE_STALL
    }
    pub fn mix_cost_(&mut self, weighed: Arr, plan: Dict) {
        let leans = plan.get("leans", Dict::new()).dict();
        let fv = plan.get("fav", Dict::new()).dict();
        if leans.is_empty() && fv.is_empty() {
            return;
        }
        let from = plan.at("from").v3();
        let d = self.dir[self.offence as usize];
        for i in 0..weighed.len() as i64 {
            let x = weighed.at(i).arr();
            if !x.at(1).dict().at("ok").truthy() {
                continue;
            }
            let sp = x.at(3).v3();
            let kind = match x.at(2) {
                Var::Dict(m) => m.get("kind", "").s().to_string(),
                _ => String::new(),
            };
            let long = Vec2::new(sp.x as f64 - from.x as f64, sp.z as f64 - from.z as f64).length() >= HUCK_LEN;
            let tags = self.play_tags_(&kind, from, sp, d, long, false);
            let mut cost = 0.0;
            for tg in tags.items() {
                cost = maxf(cost, leans.get(tg.as_key(), 0.0).f());
            }
            if !fv.is_empty() && matches!(x.at(0), Var::Arr(_)) {
                let f0 = x.at(0).arr();
                let ko = tb::opts_for(&tb::row(&f0.at(0).s()), f0.at(1).f(), "backhand", 10.0);
                let o = ko.at(1).dict();
                let long2 = Vec2::new(sp.x as f64 - from.x as f64, sp.z as f64 - from.z as f64).length() >= FAV_HUCK;
                let io = o.get("io", false).truthy();
                let oi = o.get("oi", false).truthy();
                if Self::fav_key(&ko.at(0).s(), io, oi && !io, long2) == *fv.at("key").s() {
                    cost = maxf(cost, fv.at("lean").f());
                }
            }
            if cost > 0.0 {
                let res = x.at(1).dict().duplicate(false);
                res.set("score", res.at("score").f() - MIX_COST * cost);
                x.set(1, res);
            }
        }
    }
    pub fn ttb_weigh_(&mut self, plan: Dict, t0: i64) -> Arr {
        let from = plan.at("from").v3();
        let spot0 = plan.at("spot").v3();
        let place = plan.get("place", Vec3::ZERO).v3();
        let spots = vec![spot0 + place];
        let windy = throw_solver::st().wind.length() > 0.5;
        let saved = (throw_solver::st().rounds, throw_solver::st().iters);
        throw_solver::set(|s| {
            s.rounds = AI_TTB_ROUNDS[0];
            s.iters = AI_TTB_ROUNDS[1];
        });
        if self._ttb_memo.len() > 6000 {
            self._ttb_memo.clear();
        }
        let weighed = Arr::new();
        let mut skipped: i64 = 0;
        for spot in spots {
            let to = Vec3::new(spot.x as f64 - from.x as f64, 0.0, spot.z as f64 - from.z as f64);
            let dist = to.length();
            if dist < 1.0 {
                continue;
            }
            let yaw = (to.z as f64).atan2(to.x as f64);
            let nf = tb::AI_FAMILIES.len() as i64;
            let rot = plan.get("ttb_rot", 0i64).i() % nf;
            let only = plan.get("bundle_only", "").s().to_string();
            for fi in 0..nf {
                let (fid, fs) = tb::AI_FAMILIES[((fi + rot) % nf) as usize];
                let f = arr![fid, fs];
                if !only.is_empty() {
                    if fid != only.as_str() {
                        continue;
                    }
                } else if dist > tb::AI_LONG && !tb::AI_LONG_FAMILIES.contains(&fid) {
                    continue;
                }
                let ko = tb::opts_for(&tb::row(fid), fs, &plan.at("flat").s(), dist);
                let mut kind = ko.at(0).s().to_string();
                let opts = ko.at(1).dict().duplicate(false);
                if dist > throw_solver::range_of(&kind) {
                    continue;
                }
                if kind == "lefty_forehand" && !plan.at("handler").truthy() {
                    continue;
                }
                if kind == throw_solver::UDBH && !(tb::udbh_on() && plan.get("udbh_ok", false).truthy()) && only != "udbh" {
                    continue;
                }
                if kind == throw_solver::UDBH && only == "udbh" && dist < super::team_variety::DEMO_MIN {
                    continue;
                }
                if opts.get("low", false).truthy() && (kind == "backhand" || kind == "forehand") {
                    kind = format!("low_{}", kind);
                }
                let st = throw_solver::st();
                let wsn = st.wind.snapped(Vec3::ONE * 0.5);
                let mut key = format!("{}|{}|{:.0}|({}, {}, {})", tb::family_key(&f), roundi(dist), st.hand, wsn.x, wsn.y, wsn.z);
                if windy {
                    key += &format!("|{}", roundi(rad_to_deg(yaw) / 15.0));
                }
                if st.hammer_strict {
                    key += "|strict";
                }
                let mv = self._ttb_memo.get(key.as_str(), Var::Nil);
                let m: Dict;
                if mv.is_nil() {
                    if plan.get("ttb_new", 0i64).i() >= AI_TTB_NEW && only.is_empty() {
                        skipped += 1;
                        continue;
                    }
                    plan.set("ttb_new", plan.get("ttb_new", 0i64).i() + 1);
                    let r = self.user_release_(from, spot, &kind, opts.clone(), true).unwrap();
                    if !r.borrow().reachable {
                        self._ttb_memo.set(key.as_str(), dict! {"ok" => false});
                        continue;
                    }
                    let (full, rkind, ft) = {
                        let rb = r.borrow();
                        let sref = rb.state.as_ref().unwrap().borrow();
                        (
                            crate::disc_flight::simulate(&sref, throw_solver::SOLVE_DT, 0.0, rb.flight_time + 0.8, throw_solver::st().wind),
                            rb.kind.clone(),
                            rb.flight_time,
                        )
                    };
                    let local = Arr::new();
                    for (et, ep) in full {
                        let p = ep - from;
                        local.push(arr![et, Vec3::f32(p.x, p.y, p.z).rotated(Vec3::UP, yaw)]);
                    }
                    let w = self.windup_for(r.clone());
                    m = dict! {"ok" => true, "kind" => rkind.as_str(), "path" => local, "d" => dist, "ft" => ft, "w" => w,
                        "mark_k" => if rkind == "lefty_forehand" || rkind == throw_solver::UDBH { LEFTY_HAND } else { 1.0 }};
                    self._ttb_memo.set(key.as_str(), m.clone());
                } else {
                    m = mv.dict();
                }
                if !m.at("ok").truthy() {
                    continue;
                }
                let k = dist / m.at("d").f();
                let path = Arr::new();
                for e in m.at("path").arr().items() {
                    let e = e.arr();
                    let lp = e.at(1).v3();
                    let wp = Vec3::new(lp.x as f64 * k, lp.y as f64, lp.z as f64 * k).rotated(Vec3::UP, -yaw);
                    path.push(arr![e.at(0).f(), from + wp]);
                }
                let mkind = m.at("kind").s();
                let w = m.get("w", windup_get(&mkind, 0.35)).f();
                let mark_k = m.get("mark_k", 1.0).f();
                let res = self.ttb_weigh_one_(plan.clone(), path, w, mark_k, &mkind);
                weighed.push(arr![f.clone(), res, m.clone(), spot]);
            }
        }
        throw_solver::set(|s| {
            s.rounds = saved.0;
            s.iters = saved.1;
        });
        plan.set("ttb_ms", (ticks_usec() - t0) as f64 / 1000.0);
        plan.set("ttb_n", weighed.len() as i64);
        plan.set("ttb_skipped", skipped);
        plan.set("ttb_weighed", weighed.clone());
        weighed
    }
    pub fn ttb_solve_pick_(&mut self, plan: Dict, choice: Arr, spot0: Vec3) -> bool {
        let from = plan.at("from").v3();
        let f = choice.at(0).arr();
        let spot = choice.at(3).v3();
        let dist = Vec3::new(spot.x as f64 - from.x as f64, 0.0, spot.z as f64 - from.z as f64).length();
        plan.set("ttb_near", choice.at(1).dict().at("near_d").f());
        let ko2 = tb::opts_for(&tb::row(&f.at(0).s()), f.at(1).f(), &plan.at("flat").s(), dist);
        let mut kind2 = ko2.at(0).s().to_string();
        let opts2 = ko2.at(1).dict().duplicate(false);
        if opts2.get("low", false).truthy() && (kind2 == "backhand" || kind2 == "forehand") {
            kind2 = format!("low_{}", kind2);
        }
        let mut target = spot;
        let cm = choice.at(2).dict();
        let t_real = cm.get("w", windup_get(&cm.at("kind").s(), 0.35)).f() + cm.at("ft").f() + plan.at("extra").f();
        let to_pos = plan.at("to_pos").v3();
        let tg = plan.at("to_goal").v3();
        let to_goal = Vec3::new(tg.x as f64 - to_pos.x as f64, 0.0, tg.z as f64 - to_pos.z as f64);
        let to_vel = plan.at("to_vel").v3();
        if to_goal.length() > 0.1 && to_vel.length() > 1.0 {
            let mut lead = to_pos + to_goal.normalized() * minf(to_goal.length(), to_vel.length() * t_real);
            lead = Vec3::new(
                clampf(lead.x as f64, -field::pitch_l() + 1.0, field::pitch_l() - 1.0),
                0.0,
                clampf(lead.z as f64, -field::pitch_w() + 1.5, field::pitch_w() - 1.5),
            );
            lead += spot - spot0;
            if lead.distance_to(spot) > 1.0 && lead.distance_to(from) > 5.0 {
                target = lead;
            }
        }
        let mut r2 = self.user_release_(from, target, &kind2, opts2.clone(), true).unwrap();
        if !r2.borrow().reachable && target != spot {
            r2 = self.user_release_(from, spot, &kind2, opts2.clone(), true).unwrap();
        }
        if !r2.borrow().reachable {
            plan.set("ttb_why", "the pick did not get there in full");
            return false;
        }
        let mut as_thrown = plan.clone();
        if target != spot && plan.has("recv_src") {
            as_thrown = plan.duplicate(false);
            as_thrown.set("recv", Self::recv_at_(plan.at("recv_src").dict(), target));
        }
        let (rpath, rkind, rio, rtouch) = {
            let b = r2.borrow();
            (path_arr(&b.path), b.kind.clone(), b.inside_out, b.touch)
        };
        let w = self.windup_for(r2.clone());
        let mk = if rkind == "lefty_forehand" { LEFTY_HAND } else { 1.0 };
        let res2 = self.ttb_weigh_one_(as_thrown, rpath, w, mk, &rkind);
        if !res2.at("ok").truthy() || res2.at("near_d").f() > choice.at(1).dict().at("near_d").f() + GATE_NEAR {
            return false;
        }
        plan.set("ttb_near", res2.at("near_d").f());
        plan.set("r", r2);
        plan.set("kind", rkind.as_str());
        plan.set("io", rio);
        plan.set("touch", rtouch);
        plan.set("ttb_pick", tb::family_key(&f));
        true
    }
}

impl Match {

    pub fn start_ttb(&mut self, advanced: bool) {
        self.start_practice("throw", 1);
        self.ttb = true;
        self.ttb_advanced = advanced;
        self.set_wind(0.0, 0.0);
        self.gust = 0.0;
        self.pr_windy = false;
        self.pr_wait_start = false;
        self.ttb_done = false;
        self.ttb_tries = 0;
        self.ttb_rounds = 0;
        self.ttb_new_();
        let msg = format!(
            "The throw bundle{}: every throw to the basket in blue, in still air; make each one's command until none is left",
            if advanced { "" } else { ": the backhand, the forehand, the hammer" }
        );
        self.say(&msg);
        self.pr_intro = "Every throw to the basket in blue: make each one's command once. Scored on the presses it takes".to_string();
    }
    pub fn ttb_new_(&mut self) {
        self.ttb_rows = Arr::new();
        self.ttb_todo = Arr::new();
        self.ttb_last = "".to_string();
        self.ttb_next_in = 0.0;
        for f in self.ttb_fakes.iter_mut() {
            f.1 = false;
        }
        let rows = tb::rows();
        for i in 0..rows.len() as i64 {
            let r = rows.at(i).dict();
            let n = tb::samples(&r).len();
            let paths = Arr::new();
            for k in 0..n as i64 {
                paths.push(Var::PV3(std::rc::Rc::new(Vec::new())));
                if self.ttb_advanced || TTB_BASIC.contains(&&*r.at("id").s()) {
                    self.ttb_todo.push(arr![i, k]);
                }
            }
            let done = Arr::new();
            for _ in 0..tb::slices(&r) {
                done.push(false);
            }
            self.ttb_rows.push(dict! {"paths" => paths, "done" => done});
        }
        self.ttb_changes += 1;
    }
    pub fn ttb_work(&mut self, dt: f64, threaded: bool) {
        if !self.ttb {
            return;
        }
        self.ttb_drain_();
        if self.ttb_next_in > 0.0 {
            self.ttb_next_in -= dt;
            if self.ttb_next_in <= 0.0 && self._ttb_task < 0 {
                self.tp_reset_(false);
                self.ttb_new_();
            }
            return;
        }
        if self.holder.is_none() || self.ttb_todo.is_empty() {
            return;
        }
        if !threaded {
            self.ttb_solve_all_(self.ttb_todo.duplicate(false));
            self.ttb_drain_();
            return;
        }
        if self._ttb_task < 0 {
            self._ttb_cancel = false;
            self.ttb_solve_all_(self.ttb_todo.duplicate(false));
        }
    }
    pub fn ttb_work_budgeted(&mut self, dt: f64, budget_ms: f64) {
        if !self.ttb {
            return;
        }
        self.ttb_drain_();
        if self.ttb_next_in > 0.0 {
            self.ttb_next_in -= dt;
            if self.ttb_next_in <= 0.0 && self._ttb_task < 0 {
                self.tp_reset_(false);
                self.ttb_new_();
            }
            return;
        }
        if self.holder.is_none() || self.ttb_todo.is_empty() {
            return;
        }
        let t0 = std::time::Instant::now();
        let todo = self.ttb_todo.duplicate(false);
        for job in todo.items() {
            if t0.elapsed().as_secs_f64() * 1000.0 >= budget_ms {
                break;
            }
            self.ttb_solve_all_(arr![job.clone()]);
            self.ttb_drain_();
        }
    }
    pub fn ttb_solve_all_(&mut self, jobs: Arr) {
        let saved = (throw_solver::st().rounds, throw_solver::st().iters);
        throw_solver::set(|s| {
            s.rounds = AI_TTB_ROUNDS[0];
            s.iters = AI_TTB_ROUNDS[1];
        });
        for jv in jobs.items() {
            let job = jv.arr();
            if self._ttb_cancel {
                break;
            }
            let r = tb::rows().at(job.at(0).i()).dict();
            let s = tb::samples(&r)[super::core::ix(job.at(1).i(), tb::samples(&r).len())];
            let p = self.ttb_flight_(r, s);
            self._ttb_out.push(arr![job.at(0), job.at(1), Var::PV3(std::rc::Rc::new(p))]);
        }
        throw_solver::set(|s| {
            s.rounds = saved.0;
            s.iters = saved.1;
        });
    }
    pub fn ttb_drain_(&mut self) {
        let got = self._ttb_out.clone();
        self._ttb_out = Arr::new();
        for xv in got.items() {
            let x = xv.arr();
            if x.at(0).i() < self.ttb_rows.len() as i64 {
                let paths = self.ttb_rows.at(x.at(0).i()).dict().at("paths").arr();
                paths.set(x.at(1).i(), x.at(2));
            }
            self.ttb_todo.erase(&Var::Arr(arr![x.at(0), x.at(1)]));
        }
        if !got.is_empty() {
            self.ttb_changes += 1;
            self.ttb_check_all_();
        }
    }
    pub fn ttb_stop(&mut self) {
        if self._ttb_task >= 0 {
            self._ttb_cancel = true;
            self._ttb_task = -1;
        }
        self._ttb_out = Arr::new();
    }
    pub fn ttb_ready(&mut self) -> bool {
        self.ttb && self.ttb_todo.is_empty() && self._ttb_task < 0
    }
    pub fn ttb_flight_(&mut self, r: Dict, s: f64) -> Vec<Vec3> {
        let h = self.holder.unwrap();
        let hp = self.pl[h].pos;
        let dist = Vec2::new(self.basket.x as f64 - hp.x as f64, self.basket.z as f64 - hp.z as f64).length();
        let side = self.side_throw(self.basket);
        let ko = tb::opts_for(&r, s, &side, dist);
        let basket = self.basket;
        let rel = self.bundle_release(basket, &ko.at(0).s(), ko.at(1).dict(), true);
        let mut out: Vec<Vec3> = Vec::new();
        let rel = match rel {
            None => return out,
            Some(r) => r,
        };
        let path = {
            let rb = rel.borrow();
            let st = rb.state.as_ref().unwrap().borrow();
            crate::disc_flight::simulate(&st, DT, 0.0, 12.0, self.wind)
        };
        for (_, p) in path {
            out.push(p);
            if self.tp_in_basket_(p) {
                return out;
            }
        }
        Vec::new()
    }
    pub fn bundle_release(&mut self, target: Vec3, kind: &str, opts: Dict, basket_lock: bool) -> Option<Shared<Release>> {
        let h = self.holder?;
        let mut kind = kind.to_string();
        if opts.get("low", false).truthy() && (kind == "backhand" || kind == "forehand") {
            kind = format!("low_{}", kind);
        }
        let hp = self.pl[h].pos;
        let r = self.user_release_(hp, target, &kind, opts, false);
        if basket_lock && self.practice == "throw" && self.tp_basket() {
            self.into_basket_(r.clone().unwrap());
        }
        r
    }
    pub fn ttb_live(&mut self, i: i64) -> Arr {
        let r = tb::rows().at(i).dict();
        let paths = self.ttb_rows.at(i).dict().at("paths").arr();
        let out = Arr::new();
        let empty = |v: Var| -> bool {
            match v {
                Var::PV3(a) => a.is_empty(),
                _ => true,
            }
        };
        if !tb::is_band(&r) {
            out.push(!empty(paths.at(0)));
            return out;
        }
        for k in 0..tb::SLICES {
            out.push(!empty(paths.at(k)) && !empty(paths.at(k + 1)));
        }
        out
    }
    pub fn ttb_goal(&mut self, i: i64) -> bool {
        let r = tb::rows().at(i).dict();
        let id = r.at("id").s();
        if !self.ttb_advanced && !TTB_BASIC.contains(&&*id) {
            return false;
        }
        if &*id == "udbh" && !tb::udbh_on() {
            return false;
        }
        tb::made_with(&r, &self.ttb_device) && self.ttb_live(i).has(&Var::Bool(true))
    }
    pub fn ttb_count(&mut self) -> Arr {
        let mut goals: i64 = 0;
        let mut cleared: i64 = 0;
        for i in 0..self.ttb_rows.len() as i64 {
            if !self.ttb_goal(i) {
                continue;
            }
            goals += 1;
            if self.ttb_row_clear(i) {
                cleared += 1;
            }
        }
        if self.ttb_fakes_on() {
            goals += self.ttb_fakes.len() as i64;
            cleared += self.ttb_fakes.iter().filter(|f| f.1).count() as i64;
        }
        arr![cleared, goals]
    }
    pub fn ttb_fakes_on(&self) -> bool {
        self.ttb && self.ttb_advanced && self.ttb_device == "kbd" && !self.ttb_fakes.is_empty()
    }
    pub fn ttb_credit_fake(&mut self, id: &str) -> bool {
        if !self.ttb_fakes_on() || self.ttb_next_in > 0.0 {
            return false;
        }
        let Some(k) = self.ttb_fakes.iter().position(|f| f.0 == id) else { return false };
        if self.ttb_last != id {
            self.ttb_last = id.to_string();
            self.ttb_changes += 1;
        }
        if self.ttb_fakes[k].1 {
            return false;
        }
        self.ttb_fakes[k].1 = true;
        self.ttb_changes += 1;
        self.ttb_check_all_();
        true
    }
    pub fn ttb_row_clear(&mut self, i: i64) -> bool {
        let live = self.ttb_live(i);
        let done = self.ttb_rows.at(i).dict().at("done").arr();
        for k in 0..live.len() as i64 {
            if live.at(k).truthy() && !done.at(k).truthy() {
                return false;
            }
        }
        true
    }
    pub fn ttb_credit(&mut self, id: &str, s: f64) -> bool {
        if !self.ttb || id == "" || self.ttb_next_in > 0.0 {
            return false;
        }
        let mut i: i64 = -1;
        let rows = tb::rows();
        for j in 0..rows.len() as i64 {
            if &*rows.at(j).dict().at("id").s() == id {
                i = j;
            }
        }
        if i < 0 || i >= self.ttb_rows.len() as i64 {
            return false;
        }
        if self.ttb_last != id {
            self.ttb_last = id.to_string();
            self.ttb_changes += 1;
        }
        let k = tb::slice_of(&rows.at(i).dict(), s);
        let done = self.ttb_rows.at(i).dict().at("done").arr();
        if done.at(k).truthy() {
            return false;
        }
        done.set(k, true);
        self.ttb_changes += 1;
        self.ttb_check_all_();
        self.ttb_live(i).at(k).truthy()
    }
    pub fn ttb_credit_range(&mut self, id: &str, s0: f64, s1: f64) -> bool {
        let mut i: i64 = -1;
        let rows = tb::rows();
        for j in 0..rows.len() as i64 {
            if &*rows.at(j).dict().at("id").s() == id {
                i = j;
            }
        }
        if i < 0 {
            return false;
        }
        let r = rows.at(i).dict();
        let a = tb::slice_of(&r, minf(s0, s1));
        let b = tb::slice_of(&r, maxf(s0, s1));
        let mut got = false;
        for k in a..(b + 1) {
            let s = if tb::is_band(&r) { (k as f64 + 0.5) / tb::SLICES as f64 } else { 0.0 };
            let c = self.ttb_credit(id, s);
            got = c || got;
        }
        got
    }
    pub fn ttb_check_all_(&mut self) {
        if self.ttb_next_in > 0.0 || !self.ttb_todo.is_empty() {
            return;
        }
        let c = self.ttb_count();
        let (c0, c1) = (c.at(0).i(), c.at(1).i());
        if c1 > 0 && c0 == c1 && !self.ttb_done {
            self.ttb_rounds += 1;
            let pts = 100.0 * c1 as f64 / maxf(self.ttb_tries as f64, c1 as f64);
            let hits = self.pr_score.at("hits").i() + 1;
            self.pr_score.set("hits", hits);
            self.pr_points.push(pts);
            let sc = self.session_score();
            let book = self.score_book.get("ttb", dict! {"best" => 0, "last" => 0, "plays" => 0}).dict();
            book.set("last", sc);
            let best = maxi(book.get("best", 0i64).i(), sc);
            book.set("best", best);
            let plays = book.get("plays", 0i64).i() + 1;
            book.set("plays", plays);
            self.score_book.set("ttb", book);
            self.pr_run.set("ttb", sc);
            self.skill_("the throws' commands", pts >= 90.0, false, -1);
            self.level_next = true;
            self.ttb_done = true;
            let msg = format!(
                "Every throw made: {} of {} in {} presses, {} of 100. Next play: a new basket",
                c0,
                c1,
                self.ttb_tries,
                pts.round() as i64
            );
            self.say(&msg);
        }
    }

    pub fn windup_of(&mut self, kind: &str) -> f64 {
        if self.practice == "throw" {
            if let Some(v) = get(UNHURRIED, kind) {
                return v;
            }
        }
        windup_get(kind, 0.35)
    }
    pub fn windup_for(&mut self, r: Shared<Release>) -> f64 {
        let rb = r.borrow();
        let kind = rb.kind.as_str();
        if kind == "forehand" && rb.bounce > 0.0 && !rb.huck {
            return OVERHAND_WINDUP[if self.practice == "throw" { 1 } else { 0 }];
        }
        if self.practice == "throw" && has(UNHURRIED, kind) && !rb.huck {
            return get(UNHURRIED, kind).unwrap();
        }
        let mut w = windup_get(kind, 0.35);
        if rb.huck && kind == "forehand" {
            w = FOREHAND_HUCK;
        }
        if rb.huck && (kind == "backhand" || kind == "forehand" || kind == "pull" || kind == "pull_forehand") { w * HUCK_WINDUP } else { w }
    }
    pub fn huck_length(&mut self, target: Vec3) -> bool {
        match self.holder {
            None => false,
            Some(h) => {
                let hp = self.pl[h].pos;
                Vec2::new(target.x as f64 - hp.x as f64, target.z as f64 - hp.z as f64).length() > HUCK_LEN
            }
        }
    }
    pub fn needs_huck_(&mut self, from: Vec3, target: Vec3, kind: &str) -> bool {
        let r = throw_solver::solve(from, target, kind, false, false);
        let rb = r.borrow();
        !rb.reachable || rb.speed > throw_solver::HUCK_OVER
    }

    pub fn holder_body_(&mut self, dt: f64) {
        let h = match self.holder {
            None => return,
            Some(h) => h,
        };
        let d = self.dir[self.offence as usize];
        let fwd = Vec3::new(d as f64, 0.0, 0.0);
        let right = fwd.cross(Vec3::UP);
        let mut want = self.pivot;
        if self.windup_left > 0.0 && self.pending.is_some() {
            let pk = self.pending.as_ref().unwrap().borrow().kind.clone();
            let side = match throw_solver::kinds(&pk) {
                Some(k) => signf(k[4]) * self.pl[h].hand(),
                None => 0.0,
            };
            if pk.starts_with("low_") {
                return;
            }
            want = right * side * WINDUP_STEP + fwd * 0.2;
            self.pivot_follow = true;
        } else if self.faking > 0.0 && crate::fixes::fake_no_tells() {
            let pk = self.fake_throw_kind.clone();
            if pk.starts_with("low_") {
                return;
            }
            let side = match throw_solver::kinds(&pk) {
                Some(k) => signf(k[4]) * self.pl[h].hand(),
                None => 0.0,
            };
            want = right * side * WINDUP_STEP + fwd * 0.2;
            self.pivot_follow = true;
        } else if self.faking > 0.0 {
            self.pivot_follow = true;
            match self.fake_kind.as_str() {
                "huck" => want = fwd * FAKE_STEP * 0.8,
                "over" => want = fwd * FAKE_STEP * 0.5,
                _ => want = right * self.fake_side * FAKE_STEP + fwd * (if self.fake_low { 0.3 } else { 0.15 }),
            }
        } else if crate::fixes::thrower_pivot() && self.pivot_ang != 0.0 && self.is_human(self.offence) && !self.ai_holds() {
            self.pivot_follow = true;
            want = (fwd * self.pivot_ang.cos() + right * self.pivot_ang.sin()) * PIVOT_FACE;
        } else if self.is_human(self.offence) && self.human_aiming {
            self.pivot_follow = true;
            return;
        } else {
            self.pivot_follow = false;
            self.look_left -= dt;
            if self.look_left <= 0.0 {
                self.look_left = self.body_rng.randf_range(LOOK_HOLD[0], LOOK_HOLD[1]);
                if self.body_rng.randf() < LOOK_MIDDLE {
                    self.look_to = fwd * 0.15;
                } else {
                    self.look_sign = -self.look_sign;
                    let step = self.body_rng.randf_range(LOOK_STEP[0], LOOK_STEP[1]);
                    self.look_to = right * self.look_sign * step + fwd * 0.15 * step;
                }
            }
            want = self.look_to;
        }
        self.pivot = self.pivot.lerp(want, 1.0 - (-PIVOT_EASE * dt).exp());
    }
    pub fn ai_look_fake_(&mut self) {
        let m = self.marker_();
        let h = self.holder.unwrap();
        if m.is_none()
            || self.faking > 0.0
            || self.ai_fakes >= AI_FAKES
            || self.ai_stall() >= FAKE_LATEST
            || self.pl[m.unwrap()].pos.distance_to(self.pl[h].pos) > COUNT_RANGE
        {
            return;
        }
        let m = m.unwrap();
        let prompted = self.fake_prompted_(DT);
        self.ai_fake_in -= DT;
        if self.ai_fake_in > 0.0 && !prompted {
            return;
        }
        let u = self.body_rng.randf();
        self.ai_fake_in = self.fake_gap(u);
        self.ai_fakes += 1;
        let right = Vec3::new(self.dir[self.offence as usize] as f64, 0.0, 0.0).cross(Vec3::UP);
        if prompted {
            let pt = self.prompt_to.unwrap();
            let cs = signf((self.pl[pt].pos - self.pl[h].pos).dot(right));
            let low = self.body_rng.randf() < FAKE_LOW;
            self.fake_("pivot", if cs != 0.0 { cs } else { 1.0 }, low);
            self.prompt_to = None;
            return;
        }
        let side = (self.pl[m].pos - self.pl[h].pos).dot(right);
        let sd = if absf(side) > 0.1 { -signf(side) } else if self.ai_fakes % 2 == 0 { 1.0 } else { -1.0 };
        let low = self.body_rng.randf() < FAKE_LOW;
        self.fake_("pivot", sd, low);
    }

    pub fn cycle_realism(&mut self) -> f64 {
        let i = REALISMS.iter().position(|x| *x == self.realism).map_or(-1, |p| p as i64);
        self.realism = REALISMS[((i + 1) % REALISMS.len() as i64) as usize];
        self.realism
    }
    pub fn wind_mode_now(&mut self) -> String {
        if self.wind_mode == "none" && self.realism > 0.0 { "gusting".to_string() } else { self.wind_mode.clone() }
    }
    pub fn wind_max_now(&mut self) -> f64 {
        if self.wind_mode == "none" && self.realism > 0.0 { self.wind_max * self.realism } else { self.wind_max }
    }
    pub fn speed_side(&mut self) -> String {
        let o = self.offence;
        let on_d = (self.human_team >= 0 && o != self.human_team) || (self.human_team2 >= 0 && o != self.human_team2);
        let on_o = (self.human_team >= 0 && o == self.human_team) || (self.human_team2 >= 0 && o == self.human_team2);
        if on_d && !on_o { "defence" } else { "offence" }.to_string()
    }
    pub fn speed_now(&mut self) -> f64 {
        if self.speed_side() == "defence" { self.game_speed_d } else { self.game_speed }
    }
    pub fn set_speed_now(&mut self, v: f64) {
        if self.speed_side() == "defence" {
            self.game_speed_d = v;
        } else {
            self.game_speed = v;
        }
    }
    pub fn cycle_speed(&mut self) -> f64 {
        let cur = self.speed_now();
        let i = SPEEDS.iter().position(|x| *x == cur).map_or(-1, |p| p as i64);
        self.set_speed_now(SPEEDS[((i + 1) % SPEEDS.len() as i64) as usize]);
        let side = self.speed_side();
        let sn = self.speed_now();
        let msg = format!("Speed on {} {}%", side, (sn * 100.0).round() as i64);
        self.say(&msg);
        self.speed_now()
    }
    pub fn cycle_speed_of(&mut self, side: &str) -> f64 {
        if side == "defence" {
            let i = SPEEDS.iter().position(|x| *x == self.game_speed_d).map_or(-1, |p| p as i64);
            self.game_speed_d = SPEEDS[((i + 1) % SPEEDS.len() as i64) as usize];
            return self.game_speed_d;
        }
        let i = SPEEDS.iter().position(|x| *x == self.game_speed).map_or(-1, |p| p as i64);
        self.game_speed = SPEEDS[((i + 1) % SPEEDS.len() as i64) as usize];
        self.game_speed
    }
    pub fn time_scale(&mut self) -> f64 {
        let sn = self.speed_now();
        maxf(sn * (if self.practice != "" { self.rep_speed } else { 1.0 }), self.realism)
    }
    pub fn apply_wind_setting(&mut self) {
        if self.practice == "throw" {
            return;
        }
        let top = self.wind_max_now();
        match self.wind_mode_now().as_str() {
            "steady" => {
                let deg = self.wind_from_deg();
                self.set_wind(top, deg);
                self.gust = 0.0;
            }
            "gusting" => {
                let deg = self.wind_from_deg();
                self.set_wind(top / (1.0 + GUSTING), deg);
                self.gust = GUSTING;
            }
            _ if self.natural_wind && self.practice.is_empty() && !self.pickup => self.light_wind(),
            _ => {
                self.set_wind(0.0, 0.0);
                self.gust = GUST;
            }
        }
    }
    pub fn light_wind(&mut self) {
        const MPH: f64 = 0.44704;
        let mph = if self.rng.randf() < 0.8 { self.rng.randf_range(1.0, 3.0) } else { self.rng.randf_range(3.0, 7.0) };
        let deg = self.wind_from_deg();
        self.set_wind(mph * MPH, deg);
        self.gust = 0.0;
        self.wind_still = true;
    }
    pub fn wind_from_deg(&mut self) -> f64 {
        let drawn = self.rng.randf_range(0.0, 360.0);
        self.wind_dir.map_or(drawn, |d| d.rem_euclid(360.0))
    }
    pub fn wind_on(&mut self) -> bool {
        if self.practice != "" {
            return self.wind_base.length() > 0.1;
        }
        self.wind_mode_now() != "none"
    }
    pub fn no_lock(&mut self) -> bool {
        self.wind_on()
    }
    pub fn pr_wind_roll_(&mut self) {
        let w = get(PR_WIND_SPEED, self.pr_wind_kind.as_str()).unwrap_or(0.0);
        self.pr_windy = w > 0.0;
        let deg = if self.pr_windy { self.rng.randf_range(0.0, 360.0) } else { 0.0 };
        self.set_wind(w, deg);
        self.gust = get(PR_WIND_GUST, self.pr_wind_kind.as_str()).unwrap_or(0.0);
    }
}
