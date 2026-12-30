// SPDX-License-Identifier: MPL-2.0

use super::*;

pub const PACE_JOG: f64 = 3.0;
pub const PACE_SETTLE: f64 = 1.0;
pub const PACE_FAR: f64 = 5.0;
pub const HUSTLE_O: f64 = 0.05;
pub const HUSTLE_D: f64 = 0.3;
pub const ZONE_FAR: f64 = 2.0;
pub const HUSTLE_Z: f64 = 0.8;
pub const EFFORT_LO: f64 = 0.85;
pub const FOLLOW_GAP: f64 = 8.0;
pub const FOLLOW_EXTRA: f64 = 0.5;
pub const CUTTERS_PACE: i64 = 1;
pub const ZONE_NEED: f64 = 0.3;
pub const CUT_RUN_MAX: f64 = 12.0;
pub const CUSHION: f64 = 1.8;
pub const CUSHION_PACE: f64 = 2.0;

impl Match {
    pub fn pace_on(&self) -> bool {
        self.real_pace && self.practice.is_empty()
    }

    pub fn pace_(&mut self, p: PId, ai: bool) {
        let live = matches!(self.phase, Phase::HOLD | Phase::FLIGHT | Phase::PICKUP) && !self.is_pull;
        if !ai || !live || !self.pace_on() {
            self.pl[p].pace = 0.0;
            self.pl[p].was_run = false;
            return;
        }
        let settle = self.pl[p].role == "cut" && self.pl[p].legs.is_empty() && self.staying_open(p);
        if self.pl[p].role == "clear" || self.pl[p].role == "stack" || settle {
            self.pl[p].sprint = false;
        }
        let run = self.pl[p].sprint;
        if run && !self.pl[p].was_run {
            let q = &mut self.pl[p];
            q.runs += 1;
            let key = (q.team as u64) << 56 ^ (q.number as u64) << 40 ^ (q.q_salt as u64) << 24 ^ q.runs as u64;
            q.effort = EFFORT_LO + (1.0 - EFFORT_LO) * crate::qualities::draw(key ^ 0x9ace);
            if self.phase == Phase::FLIGHT {
                self.pl[p].burst = crate::player_state::BURST_S;
            }
        }
        if self.pl[p].was_run && !run {
            self.pl[p].stopping = true;
        }
        if run || self.pl[p].vel.length() < 1.5 {
            self.pl[p].stopping = false;
        }
        self.pl[p].was_run = run;
        let top = self.pl[p].legs_top();
        let role = self.pl[p].role.as_str();
        if self.pl[p].goal_vel.length_squared() > 0.01 {
            self.pl[p].pace = minf(top, maxf(PACE_JOG, self.pl[p].goal_vel.length() + FOLLOW_EXTRA));
            return;
        }
        if run {
            let all_out = role == "receive" || role == "fetch" || self.receiver == Some(p) || self.phase == Phase::FLIGHT;
            self.pl[p].pace = if all_out { top } else { self.pl[p].effort * top };
            return;
        }
        let d = {
            let (a, b) = (self.pl[p].pos, self.pl[p].goal);
            Vec3::new(b.x as f64 - a.x as f64, 0.0, b.z as f64 - a.z as f64).length()
        };
        if settle || self.pl[p].stopping {
            self.pl[p].pace = PACE_SETTLE;
            return;
        }
        let (k, far) = if self.pl[p].team == self.offence {
            (HUSTLE_O, PACE_FAR)
        } else if self.pl[p].role == "zone" {
            (HUSTLE_Z, ZONE_FAR)
        } else {
            (HUSTLE_D, PACE_FAR)
        };
        self.pl[p].pace = minf(top, PACE_JOG + k * maxf(0.0, d - far));
    }
}
