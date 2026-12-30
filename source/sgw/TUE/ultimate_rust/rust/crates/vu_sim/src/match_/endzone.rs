// SPDX-License-Identifier: MPL-2.0

use super::*;
use super::core::ix;
use vu_gd::Vec2;

pub const EZ_PACE: f64 = 3.0;
pub const EZ_AT: f64 = 0.15;
pub const EZ_MAX: f64 = 20.0;
pub const EZ_IN: f64 = 0.05;
pub const EZ_KEEP: f64 = 0.5;

impl Match {
    pub fn ez_in_end_zone(p: Vec3) -> bool {
        field::in_bounds(p) && absf(p.x as f64) > field::pitch_goal()
    }

    pub fn ez_line_point(p: Vec3) -> Vec3 {
        let w = field::pitch_w();
        let x = signf(p.x as f64) * (field::pitch_goal() - EZ_IN);
        Vec3::new(x, 0.0, clampf(p.z as f64, -w + 0.5, w - 0.5))
    }

    pub fn ez_central(p: Vec3) -> Vec3 {
        let g = field::pitch_goal() - EZ_IN;
        Vec3::new(clampf(p.x as f64, -g, g), 0.0, p.z as f64)
    }

    pub fn ez_on(&self) -> bool {
        self.ez_rules && self.practice.is_empty()
    }

    pub fn ez_base(&self) -> Vec3 {
        match self.ez_line {
            Some(l) if self.ez_on() => l,
            _ => Vec3::f32(self.disc.pos.x, 0.0, self.disc.pos.z),
        }
    }

    pub fn ez_take_(&mut self, p: PId) {
        if let Some(line) = self.ez_line.filter(|_| self.ez_on()) {
            let at = self.pl[p].pos;
            if Vec2::new(at.x as f64 - line.x as f64, at.z as f64 - line.z as f64).length() > EZ_AT {
                self.ez_carry_start_(p, line);
                return;
            }
        }
        self.ez_line = None;
        self.ez_carry = None;
        self.take_(Some(p));
    }

    pub fn ez_carry_start_(&mut self, p: PId, line: Vec3) {
        if let Some(r) = self.receiver.filter(|&r| r != p) {
            self.pl[r].role = "stack".to_string();
        }
        self.receiver = Some(p);
        self.pl[p].role = "fetch".to_string();
        self.ez_line = Some(line);
        self.ez_carry = Some(p);
        self.ez_from = self.pl[p].pos;
        self.ez_t0 = self.clock;
        self.stall = 0.0;
        self.stall_called = 0;
        self.disc.vel = Vec3::ZERO;
        let n = self.stats.get("ez_carries", 0).i() + 1;
        self.stats.set("ez_carries", n);
        let msg = format!("#{} takes it to the goal line", self.pl[p].number);
        self.say(&msg);
    }

    pub fn ez_carry_step_(&mut self) {
        let (Some(c), Some(line)) = (self.ez_carry, self.ez_line) else { return };
        self.disc.pos = self.pl[c].pos + Vec3::new(0.0, 1.0, 0.0);
        self.disc.vel = Vec3::ZERO;
        let at = self.pl[c].pos;
        let d = Vec2::new(at.x as f64 - line.x as f64, at.z as f64 - line.z as f64).length();
        if d <= EZ_AT || self.clock - self.ez_t0 >= EZ_MAX {
            self.pl[c].pos = Vec3::f32(line.x, at.y, line.z);
            self.pl[c].vel = Vec3::ZERO;
            self.pl[c].goal = self.pl[c].pos;
            let s = self.stats.get("ez_carry_s", 0.0).f() + (self.clock - self.ez_t0);
            self.stats.set("ez_carry_s", s);
            let m = self.stats.get("ez_carry_m", 0.0).f()
                + Vec2::new(line.x as f64 - self.ez_from.x as f64, line.z as f64 - self.ez_from.z as f64).length();
            self.stats.set("ez_carry_m", m);
            self.ez_line = None;
            self.ez_carry = None;
            self.take_(Some(c));
        }
    }

    pub fn ez_carry_move_(&mut self, p: PId, dt: f64) {
        let line = self.ez_line.unwrap();
        let q = &mut self.pl[p];
        q.steer = Vec3::ZERO;
        q.goal = Vec3::f32(line.x, 0.0, line.z);
        q.sprint = false;
        q.goal_vel = Vec3::ZERO;
        q.pace = EZ_PACE;
        q.pace_cap = EZ_PACE;
        q.move_(dt);
        self.off_glass_(Some(p));
    }

    pub fn ez_restart_(&mut self, spot: Vec3) -> bool {
        if !self.ez_on() || !Match::ez_in_end_zone(spot) {
            return false;
        }
        self.ez_line = Some(Match::ez_line_point(spot));
        self.disc.pos = spot;
        self.disc.vel = Vec3::ZERO;
        self.pickup_by_(self.offence, spot);
        true
    }

    pub fn ez_mark_goal_(&mut self, p: PId) {
        let Some(line) = self.ez_line.filter(|_| self.ez_on() && self.phase == Phase::PICKUP) else { return };
        let Some(c) = self.receiver else { return };
        if self.pl[p].team == self.offence || self.pl[p].mark != Some(c) || self.pl[p].role == "zone" {
            return;
        }
        let df = self.dir[ix(self.offence, 2)] as f64;
        let md = self.mark_dist();
        self.pl[p].goal = line + Vec3::new(df * md, 0.0, 0.0);
        self.pl[p].goal_vel = Vec3::ZERO;
        let far = self.pl[p].pos.distance_to(self.pl[p].goal);
        self.pl[p].sprint = far > 6.0;
    }

    pub fn ez_keep_on_(&mut self, p: PId) -> bool {
        if !self.ez_on() || self.is_pull {
            return false;
        }
        let on_d = self.pl[p].team != self.offence;
        match self.phase {
            Phase::HOLD | Phase::PICKUP => on_d || (Some(p) != self.receiver && Some(p) != self.holder),
            Phase::FLIGHT => {
                if !on_d {
                    return false;
                }
                let land_in = self.release.as_ref().map_or(true, |r| {
                    let a = r.borrow().arrival;
                    field::in_bounds(Vec3::f32(a.x, 0.0, a.z))
                });
                !(land_in && self.reacting_(Some(p)))
            }
            _ => false,
        }
    }

    pub fn ez_keep_in_(&mut self, p: PId) {
        if !self.ez_keep_on_(p) {
            return;
        }
        let on_d = self.pl[p].team != self.offence;
        let (l, w) = (field::pitch_l() - EZ_KEEP, field::pitch_w() - EZ_KEEP);
        let g = self.pl[p].goal;
        let w = if on_d { w } else { f64::INFINITY };
        let kept = Vec3::new(clampf(g.x as f64, -l, l), 0.0, clampf(g.z as f64, -w, w));
        let pos = self.pl[p].pos;
        let near_x = absf(pos.x as f64) > l - 2.0;
        let near_z = absf(pos.z as f64) > w - 2.0;
        let gv = self.pl[p].goal_vel;
        let gvx = if near_x && gv.x as f64 * pos.x as f64 > 0.0 { 0.0 } else { gv.x as f64 };
        let gvz = if near_z && gv.z as f64 * pos.z as f64 > 0.0 { 0.0 } else { gv.z as f64 };
        self.pl[p].goal_vel = Vec3::new(gvx, 0.0, gvz);
        if kept.distance_to(Vec3::f32(g.x, 0.0, g.z)) > 0.01 {
            self.pl[p].goal = kept;
            let n = self.stats.get(if on_d { "ez_kept_d" } else { "ez_kept_o" }, 0).i() + 1;
            self.stats.set(if on_d { "ez_kept_d" } else { "ez_kept_o" }, n);
            if pos.distance_to(kept) < 6.0 {
                self.pl[p].sprint = false;
            }
        }
    }

    pub fn ez_hold_line_(&mut self, p: PId) {
        if !self.ez_keep_on_(p) {
            return;
        }
        let on_d = self.pl[p].team != self.offence;
        let (l, w) = (field::pitch_l() - 0.1, if on_d { field::pitch_w() - 0.1 } else { f64::INFINITY });
        let q = &mut self.pl[p];
        if absf(q.pos.x as f64) > l {
            q.pos.x = (signf(q.pos.x as f64) * l) as f32;
            if q.vel.x * q.pos.x > 0.0 {
                q.vel.x = 0.0;
            }
        }
        if absf(q.pos.z as f64) > w {
            q.pos.z = (signf(q.pos.z as f64) * w) as f32;
            if q.vel.z * q.pos.z > 0.0 {
                q.vel.z = 0.0;
            }
        }
    }

    pub fn ez_back_(&mut self, h: PId) -> bool {
        if !self.ez_on() {
            return false;
        }
        if self.ez_carry.is_none() {
            if !field::in_attacking_endzone(self.pl[h].pos, self.dir[ix(self.offence, 2)]) {
                return false;
            }
            self.ez_line = Some(Match::ez_line_point(self.pl[h].pos));
            self.ez_carry = Some(h);
            self.ez_from = self.pl[h].pos;
            self.ez_t0 = self.clock;
            let n = self.stats.get("ez_backs", 0).i() + 1;
            self.stats.set("ez_backs", n);
            let msg = format!("#{} back to the goal line", self.pl[h].number);
            self.say(&msg);
        }
        let (Some(c), Some(line)) = (self.ez_carry, self.ez_line) else { return false };
        if c != h {
            self.ez_carry = None;
            self.ez_line = None;
            return false;
        }
        self.stall = 0.0;
        self.stall_called = 0;
        self.hold_time = 0.0;
        let at = self.pl[h].pos;
        if Vec2::new(at.x as f64 - line.x as f64, at.z as f64 - line.z as f64).length() <= EZ_AT
            || self.clock - self.ez_t0 >= EZ_MAX
        {
            self.pl[h].pos = Vec3::f32(line.x, at.y, line.z);
            self.pl[h].vel = Vec3::ZERO;
            self.pl[h].goal = self.pl[h].pos;
            self.ez_carry = None;
            self.ez_line = None;
            self.disc.pos = self.pl[h].pos + Vec3::new(0.3, 1.0, 0.0);
        }
        true
    }

    pub fn ez_stop_next_(&mut self, at: Vec3, to: i64) {
        if !self.ez_on() || absf(at.x as f64) <= field::pitch_goal() {
            return;
        }
        self.stop_next = format!("Next: {}'s disc, taken to the goal line", self.team_word(to));
    }
}
