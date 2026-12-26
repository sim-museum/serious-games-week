// SPDX-License-Identifier: MPL-2.0

use super::*;

pub const AUTO_DEF_GRACE: f64 = 1.0;
pub const AUTO_DEF_REACH: f64 = LAYOUT_REACH;

impl Match {
    pub fn hd_is_(&self, p: PId) -> bool {
        self.def_by_stick
            && self.human_team >= 0
            && self.pl[p].team != self.offence
            && self.phase != Phase::LINE_UP
            && self.is_h_(Some(p))
    }

    pub fn auto_def_for(&self, p: PId) -> bool {
        if self.multi() {
            let si = self.seat_of(Some(p));
            if si < 0 || si >= self.seats.len() as i64 {
                return false;
            }
            return self.seats.at(si).dict().get("auto_def", false).b();
        }
        let t = self.pl[p].team;
        if t == self.human_team {
            self.auto_def[0]
        } else if t == self.human_team2 {
            self.auto_def[1]
        } else {
            false
        }
    }

    pub fn disc_near_(&self, p: PId) -> bool {
        if self.phase != Phase::FLIGHT || self.is_pull {
            return false;
        }
        let at = self.pl[p].pos;
        let near = |q: Vec3| {
            let dx = q.x as f64 - at.x as f64;
            let dz = q.z as f64 - at.z as f64;
            (dx * dx + dz * dz).sqrt() <= AUTO_DEF_REACH
        };
        if near(self.disc.pos) {
            return true;
        }
        let Some(rel) = self.release.as_ref() else { return false };
        let r = rel.borrow();
        let now = self.disc.time;
        r.path.iter().any(|&(t, q)| t >= now && near(q)) || (r.path.is_empty() && near(r.arrival))
    }

    pub fn hd_runs_(&mut self, p: PId, dt: f64) -> bool {
        if self.pl[p].steer.length_squared() >= 0.01 {
            self.pl[p].hand_left = AUTO_DEF_GRACE;
            return false;
        }
        self.pl[p].hand_left = maxf(0.0, self.pl[p].hand_left - dt);
        if self.disc_near_(p) {
            return true;
        }
        self.auto_def_for(p) && self.pl[p].hand_left <= 0.0
    }

    pub fn set_seat_auto_def(&mut self, i: usize, on: bool) {
        if i < self.seats.len() {
            let d = self.seats.at(i as i64).dict();
            if d.get("auto_def", false).b() != on {
                d.set("auto_def", on);
            }
        }
    }

    pub fn hd_who(&self, p: PId) -> Option<bool> {
        if !self.hd_is_(p) {
            return None;
        }
        Some(self.auto_def_for(p) && self.pl[p].hand_left <= 0.0 && self.pl[p].steer.length_squared() < 0.01)
    }
}

