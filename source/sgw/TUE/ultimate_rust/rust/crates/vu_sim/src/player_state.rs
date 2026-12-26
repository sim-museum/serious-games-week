// SPDX-License-Identifier: MPL-2.0

use crate::inner::Inner;
use crate::var::{Arr, PId};
use vu_gd::*;

pub const SPRINT: f64 = 7.2;
pub const ACCEL: f64 = 6.0;
pub const STOP: f64 = 9.0;
pub const PLANT_S: f64 = 0.28;
pub const PLANT_FROM_SPEED: f64 = 5.8;
pub const CUT_K: f64 = PLANT_FROM_SPEED / PLANT_S / STOP;
pub const BURST_S: f64 = 0.6;
pub const BURST_K: f64 = 1.6;
pub const JOG: f64 = 0.55;
pub const SPENT_SPEED: f64 = 0.8;
pub const SPENT_ACCEL: f64 = 0.6;
pub const HARD: f64 = 0.8;
pub const HEIGHT: f64 = 1.68;
pub const REACH_PER_M: f64 = 1.3;
pub const HIST: i64 = 360;
pub const PLANT_FROM: f64 = 3.5;
pub const DRIVE_FROM: f64 = 1.2;
pub const CROUCH_DOWN_S: f64 = 0.15;
pub const CROUCH_UP_S: f64 = 0.4;
pub const CROUCH_TURN_COS: f64 = 0.64;
pub const FV_FLOOR: f64 = 0.06;
pub const FV_ARRIVE: f64 = 3.0;
pub const FV_EASY: f64 = 2.5;
pub const FV_FOLLOW_T: f64 = 0.8;
pub const FV_CS: f64 = 4.0;
pub const FV_CS_X: f64 = 1.08;

fn move_towardf(from: f64, to: f64, d: f64) -> f64 {
    if (to - from).abs() <= d { to } else { from + (to - from).signum() * d }
}

pub fn traits(k: &str) -> [f64; 6] {
    match k {
        "quick" => [9.0, 10.0, 7.0, 12.0, 1.0, 0.4],
        "stamina" => [5.5, 8.5, 32.0, 9.0, 0.97, 0.4],
        "shuttle" => [7.0, 10.5, 18.0, 7.0, 0.98, 0.4],
        "leaper" => [6.0, 9.0, 12.0, 12.0, 0.98, 0.65],
        "shifty" => [7.5, 13.0, 12.0, 11.0, 0.95, 0.35],
        _ => [ACCEL, STOP, 14.0, 14.0, 1.0, 0.4],
    }
}
pub fn kind_name(k: &str) -> &'static str {
    match k {
        "quick" => "quick first step",
        "stamina" => "stamina",
        "shuttle" => "repeat sprinter",
        "leaper" => "leaper",
        "shifty" => "low centre of gravity",
        _ => "",
    }
}

#[derive(Clone, Debug)]
pub struct PlayerState {
    pub team: i64,
    pub idx: i64,
    pub number: i64,
    pub pos: Vec3,
    pub vel: Vec3,
    pub goal: Vec3,
    pub speed: f64,
    pub role: String,
    pub timer: f64,
    pub mark: Option<PId>,
    pub zone_role: String,
    pub steer: Vec3,
    pub hbid: bool,
    pub sprint: bool,
    pub pace_cap: f64,
    pub planting: bool,
    pub burst: f64,
    pub jog: bool,
    pub air: f64,
    pub cheer: String,
    pub cheer_n: i64,
    pub cheer_face: Vec3,
    pub plant: i64,
    pub drive: i64,
    pub plant_way: Vec3,
    pub braking: bool,
    pub driving: bool,
    pub lift: f64,
    pub kind: String,
    pub accel: f64,
    pub decel: f64,
    pub stamina: f64,
    pub recover: f64,
    pub energy: f64,
    pub jump_h: f64,
    pub quick: f64,
    pub endurance: f64,
    pub q_salt: i64,
    pub legs: Arr,
    pub hist: Vec<Vec3>,
    pub hist_i: i64,
    pub chain: i64,
    pub knew_at: f64,
    pub sold: f64,
    pub line_plan: String,
    pub cut_n: i64,
    pub was_cutting: bool,
    pub gaze: Vec3,
    pub gaze_held: bool,
    pub view_half: f64,
    pub mark_unseen: f64,
    pub glance_left: f64,
    pub benched: bool,
    pub inner: Option<crate::var::Shared<Inner>>,
    pub ethnicity: String,
    pub gender: String,
    pub look: String,
    pub height: f64,
    pub throw_k: f64,
    pub drop_k: f64,
    pub lefty: bool,
    pub crouch: f64,
    pub crouch_gain: f64,
    pub ready: f64,
    pub hand_left: f64,
    pub fv: bool,
    pub pace: f64,
    pub goal_vel: Vec3,
    pub effort: f64,
    pub was_run: bool,
    pub stopping: bool,
    pub runs: i64,
}

impl PlayerState {
    pub fn new(t: i64, i: i64, n: i64) -> PlayerState {
        PlayerState {
            team: t,
            idx: i,
            number: n,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            goal: Vec3::ZERO,
            speed: SPRINT,
            role: "stack".into(),
            timer: 0.0,
            mark: None,
            zone_role: String::new(),
            steer: Vec3::ZERO,
            hbid: false,
            sprint: false,
            pace_cap: 0.0,
            planting: false,
            burst: 0.0,
            jog: false,
            air: 0.0,
            cheer: String::new(),
            cheer_n: 0,
            cheer_face: Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY),
            plant: 0,
            drive: 0,
            plant_way: Vec3::ZERO,
            braking: false,
            driving: false,
            lift: 0.0,
            kind: String::new(),
            accel: ACCEL,
            decel: STOP,
            stamina: 14.0,
            recover: 14.0,
            energy: 1.0,
            jump_h: 0.4,
            quick: crate::qualities::AVERAGE,
            endurance: crate::qualities::AVERAGE,
            q_salt: 0,
            legs: Arr::new(),
            hist: Vec::new(),
            hist_i: 0,
            chain: 0,
            knew_at: -1.0,
            sold: 0.0,
            line_plan: String::new(),
            cut_n: 0,
            was_cutting: false,
            gaze: Vec3::f32(1.0, 0.0, 0.0),
            gaze_held: false,
            view_half: -1.0,
            mark_unseen: 0.0,
            glance_left: 0.0,
            benched: false,
            inner: None,
            ethnicity: String::new(),
            gender: "f".into(),
            look: String::new(),
            height: HEIGHT,
            throw_k: 1.0,
            drop_k: 1.0,
            lefty: false,
            crouch: 0.0,
            crouch_gain: 0.0,
            ready: 0.0,
            hand_left: 0.0,
            fv: false,
            pace: 0.0,
            goal_vel: Vec3::ZERO,
            effort: 1.0,
            was_run: false,
            stopping: false,
            runs: 0,
        }
    }

    pub fn set_kind(&mut self, k: &str) {
        let t = traits(k);
        self.kind = k.to_string();
        self.accel = t[0];
        self.decel = t[1];
        self.stamina = t[2];
        self.recover = t[3];
        self.speed *= t[4];
        self.jump_h = t[5];
    }
    pub fn quick_z(&self) -> f64 {
        crate::qualities::z(self.quick)
    }
    pub fn endurance_z(&self) -> f64 {
        crate::qualities::z(self.endurance)
    }
    pub fn set_qualities(&mut self, quick: f64, endurance: f64) {
        self.quick = quick;
        self.endurance = endurance;
        let l = if self.fv { crate::qualities::legs_fv(quick, endurance) } else { crate::qualities::legs(quick, endurance) };
        self.accel = l.accel;
        self.decel = l.decel;
        self.stamina = l.stamina;
        self.recover = l.recover;
    }
    pub fn reach_extra(&self) -> f64 {
        REACH_PER_M * (self.height - HEIGHT)
    }
    pub fn hand(&self) -> f64 {
        if self.lefty { -1.0 } else { 1.0 }
    }
    pub fn top_speed(&self) -> f64 {
        let top = self.legs_top();
        if self.pace_cap > 0.0 { minf(top, self.pace_cap) } else { top }
    }
    pub fn legs_top(&self) -> f64 {
        self.speed * lerpf(SPENT_SPEED, 1.0, self.energy)
    }

    pub fn move_(&mut self, dt: f64) {
        if self.fv {
            return self.move_fv(dt);
        }
        let mut want = Vec3::ZERO;
        let top = self.legs_top();
        let mut acc = self.accel * lerpf(SPENT_ACCEL, 1.0, self.energy);
        if self.burst > 0.0 {
            acc *= BURST_K;
            self.burst -= dt;
        }
        if self.steer.length_squared() > 0.01 {
            want = self.steer.limit_length(1.0) * top;
        } else {
            let to = Vec3::new(self.goal.x as f64 - self.pos.x as f64, 0.0, self.goal.z as f64 - self.pos.z as f64);
            let d = to.length();
            if d > 0.05 {
                let t = top * (if self.jog { JOG } else { 1.0 });
                want = to / d * (if self.sprint { t } else { minf(t, (2.0 * self.decel * d).sqrt()) });
            }
        }
        if self.pace_cap > 0.0 {
            want = want.limit_length(self.pace_cap);
        }
        let mut dv = want - self.vel;
        self.body_cues(want);
        let slowing = want.length() < self.vel.length() || want.dot(self.vel) < 0.0;
        let mut a = if slowing { self.decel } else { acc };
        if (self.planting || want.dot(self.vel) < 0.0) && self.vel.length() > 1.0 {
            a = self.decel * CUT_K;
            if self.planting || self.role == "guard" || self.role == "seat" || (self.steer.length_squared() > 0.01) {
                self.burst = BURST_S;
            }
        }
        if self.crouch_gain > 0.0 {
            let s = self.vel.length();
            let turning = s > 1.0 && want.length() > 0.3 && want.normalized().dot(self.vel / s) < CROUCH_TURN_COS;
            let target = if turning || self.planting { 1.0 } else { self.ready };
            let rate = if target > self.crouch { 1.0 / CROUCH_DOWN_S } else { 1.0 / CROUCH_UP_S };
            self.crouch = move_towardf(self.crouch, target, rate * dt);
            if slowing || turning || self.planting {
                a *= 1.0 - self.crouch_gain / 2.0 + self.crouch_gain * self.crouch;
            }
        }
        if dv.length() > a * dt {
            dv = dv.normalized() * a * dt;
        }
        self.vel += dv;
        self.pos += self.vel * dt;
        self.pos.y = 0.0;
        self.sprint = false;
        self.jog = false;
        self.planting = false;
        self.tire(dt);
        self.remember();
    }

    fn move_fv(&mut self, dt: f64) {
        let mut want = Vec3::ZERO;
        let top = self.legs_top();
        let mut acc = self.accel * lerpf(SPENT_ACCEL, 1.0, self.energy);
        if self.burst > 0.0 {
            acc *= BURST_K;
            self.burst -= dt;
        }
        let cap = if self.pace > 0.0 { minf(top, self.pace) } else { top };
        if self.steer.length_squared() > 0.01 {
            want = self.steer.limit_length(1.0) * top;
        } else {
            let to = Vec3::new(self.goal.x as f64 - self.pos.x as f64, 0.0, self.goal.z as f64 - self.pos.z as f64);
            let d = to.length();
            let gv = Vec3::new(self.goal_vel.x as f64, 0.0, self.goal_vel.z as f64);
            let t = cap * (if self.jog { JOG } else { 1.0 });
            if gv.length_squared() > 0.01 {
                let close = if d > 0.05 { to / d * minf(d / FV_FOLLOW_T, (2.0 * self.decel * d).sqrt()) } else { Vec3::ZERO };
                want = (gv + close).limit_length(maxf(t, minf(gv.length(), top)));
            } else if d > 0.05 {
                let brake = lerpf(FV_ARRIVE, self.decel, clampf((self.vel.length() - FV_EASY) / 2.5, 0.0, 1.0));
                want = to / d * (if self.sprint { t } else { minf(t, (2.0 * brake * d).sqrt()) });
            }
        }
        if self.pace_cap > 0.0 {
            want = want.limit_length(self.pace_cap);
        }
        let mut dv = want - self.vel;
        self.body_cues(want);
        let s = self.vel.length();
        let slowing = want.length() < s || want.dot(self.vel) < 0.0;
        let easy = lerpf(FV_ARRIVE, self.decel, clampf((s - FV_EASY) / 2.5, 0.0, 1.0));
        let told = self.sprint || self.steer.length_squared() > 0.01;
        let mut a = if slowing { if told { self.decel } else { easy } } else { acc };
        if !slowing && want.length() > 0.01 {
            let along = maxf(0.0, self.vel.dot(want.normalized()));
            a *= maxf(FV_FLOOR, 1.0 - along / maxf(self.speed, 1.0));
        }
        if (self.planting || want.dot(self.vel) < 0.0) && s > 1.0 {
            a = self.decel * CUT_K;
            if self.planting || self.role == "guard" || self.role == "seat" || (self.steer.length_squared() > 0.01) {
                self.burst = BURST_S;
            }
        }
        if self.crouch_gain > 0.0 {
            let turning = s > 1.0 && want.length() > 0.3 && want.normalized().dot(self.vel / s) < CROUCH_TURN_COS;
            let target = if turning || self.planting { 1.0 } else { self.ready };
            let rate = if target > self.crouch { 1.0 / CROUCH_DOWN_S } else { 1.0 / CROUCH_UP_S };
            self.crouch = move_towardf(self.crouch, target, rate * dt);
            if slowing || turning || self.planting {
                a *= 1.0 - self.crouch_gain / 2.0 + self.crouch_gain * self.crouch;
            }
        }
        if dv.length() > a * dt {
            dv = dv.normalized() * a * dt;
        }
        self.vel += dv;
        self.pos += self.vel * dt;
        self.pos.y = 0.0;
        self.sprint = false;
        self.jog = false;
        self.planting = false;
        self.goal_vel = Vec3::ZERO;
        self.tire(dt);
        self.remember();
    }

    pub fn critical_speed(&self) -> f64 {
        FV_CS * FV_CS_X.powf(self.endurance_z())
    }

    fn body_cues(&mut self, want: Vec3) {
        let s = self.vel.length();
        let braking = s > PLANT_FROM && want.dot(self.vel / s) < s / 3.0;
        if braking && !self.braking {
            self.plant += 1;
            self.plant_way = self.vel / s;
        }
        self.braking = if s > 1.0 { braking } else { false };
        let driving = s < DRIVE_FROM && want.length() > 0.6 * self.top_speed();
        if driving && !self.driving {
            self.drive += 1;
        }
        self.driving = driving || (self.driving && s < 3.0);
    }

    pub fn tire(&mut self, dt: f64) {
        let s = self.vel.length();
        if self.fv {
            let cs = self.critical_speed();
            self.energy = if s > cs {
                maxf(0.0, self.energy - (s - cs) * dt / self.stamina)
            } else {
                minf(1.0, self.energy + dt / self.recover * (1.0 - s / cs))
            };
            return;
        }
        if s > HARD * self.speed {
            self.energy = maxf(0.0, self.energy - dt / self.stamina);
        } else {
            self.energy =
                minf(1.0, self.energy + dt / self.recover * (if s < 0.5 * self.speed { 1.0 } else { 0.5 }));
        }
    }

    pub fn remember(&mut self) {
        if (self.hist.len() as i64) < HIST {
            self.hist.resize(HIST as usize, Vec3::ZERO);
            let p = self.pos;
            self.hist.fill(p);
        }
        self.hist[self.hist_i as usize] = self.pos;
        self.hist_i = (self.hist_i + 1) % HIST;
    }

    pub fn seen_at(&self, ticks: i64) -> Vec3 {
        if (self.hist.len() as i64) < HIST {
            return self.pos;
        }
        self.hist[posmod(self.hist_i - 1 - clampi(ticks, 0, HIST - 2), HIST) as usize]
    }

    pub fn stop(&mut self, dt: f64) {
        let s = self.vel.length();
        if s > 0.0 {
            self.vel = self.vel.normalized() * maxf(0.0, s - STOP * dt);
        }
        self.pos += self.vel * dt;
        self.goal = self.pos;
        self.tire(dt);
        self.remember();
    }
}
