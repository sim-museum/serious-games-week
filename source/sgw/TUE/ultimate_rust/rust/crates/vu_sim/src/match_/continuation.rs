// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::consts::*;
use crate::match_::core::ix;
use crate::var::Key;

pub const CONT_LEAD: f64 = 0.9;
pub const CONT_BEHIND: f64 = 6.0;
pub const CONT_AHEAD: f64 = 40.0;
pub const CONT_UNDER: f64 = 2.0;
pub const CONT_UNDER_AT: f64 = 10.0;
pub const CONT_UNDER_SIDE: f64 = 4.0;
pub const CONT_DEEP_AT: f64 = 28.0;
pub const CONT_DEEP_SIDE: f64 = 5.0;
pub const GIVE_GO_SHARE: f64 = 0.35;
pub const CONT_LOOK: f64 = 2.5;
pub const CONT_LOOK_T: f64 = 2.5;

impl Match {
    pub fn cont_plan_(&mut self, thrower: PId, to: Option<PId>, arrival: Vec3) {
        self.cont_by = None;
        self.cont_spot = arrival;
        if !self.cont_cuts || self.is_pull || !self.practice.is_empty() {
            return;
        }
        let off = self.pl[thrower].team;
        let d = self.dir[ix(off, 2)] as f64;
        let land = Vec3::new(arrival.x as f64, 0.0, arrival.z as f64);
        let mut best: Option<(f64, PId)> = None;
        for &q in &self.teams[ix(off, 2)] {
            if q == thrower || Some(q) == to || self.pl[q].benched || self.is_h_(Some(q)) || self.own_human(q) {
                continue;
            }
            if self.pl[q].role == "cut" && !self.pl[q].legs.is_empty() {
                continue;
            }
            let ahead = (self.pl[q].pos.x as f64 - land.x as f64) * d;
            if ahead < -CONT_BEHIND || ahead > CONT_AHEAD {
                continue;
            }
            let lat = (self.pl[q].pos.z as f64 - land.z as f64).abs();
            let s = lat * 0.7 + (ahead - 10.0).abs() * 0.5;
            if best.map_or(true, |b| s < b.0) {
                best = Some((s, q));
            }
        }
        self.cont_by = best.map(|b| b.1);
        self.cont_started = false;
    }

    pub fn cont_step_(&mut self) {
        if !self.cont_cuts || self.phase != Phase::FLIGHT || self.cont_started || self.is_pull {
            return;
        }
        let Some(c) = self.cont_by else { return };
        let Some(r) = self.release.clone() else { return };
        let ft = r.borrow().flight_time;
        if self.disc.time < ft - CONT_LEAD || self.pl[c].team != self.offence || self.is_h_(Some(c)) || self.own_human(c) {
            return;
        }
        self.cont_started = true;
        let d = self.dir[ix(self.offence, 2)];
        let df = d as f64;
        let spot = self.cont_spot;
        let base = Vec3::new(spot.x as f64, 0.0, spot.z as f64);
        let side = if (base.z as f64).abs() > field::pitch_w() * 0.45 {
            -signf(base.z as f64)
        } else {
            let ms = self.mark_side();
            if absf(ms.z as f64) > 0.1 { -signf(ms.z as f64) } else { 1.0 }
        };
        let came_under = self.receiver.map_or(false, |rc| -(self.pl[rc].vel.x as f64) * df > CONT_UNDER);
        let ahead = (self.pl[c].pos.x as f64 - base.x as f64) * df;
        let deep = came_under && ahead > 4.0 || ahead > 20.0;
        let to = if deep {
            Vec3::new(base.x as f64 + df * CONT_DEEP_AT, 0.0, base.z as f64 + side * CONT_DEEP_SIDE)
        } else {
            Vec3::new(base.x as f64 + df * CONT_UNDER_AT, 0.0, base.z as f64 + side * CONT_UNDER_SIDE)
        };
        let to = self.in_field_(to);
        self.cont_go.set(Key::P(c), true);
        self.pl[c].role = "cut".to_string();
        self.pl[c].legs = arr![dict! {"to" => to, "t" => LEG_MAX}];
        self.pl[c].goal = to;
        self.pl[c].sprint = true;
        self.pl[c].chain = 0;
        self.pl[c].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
        let n = self.stats.get("cont_cuts", 0).i() + 1;
        self.stats.set("cont_cuts", n);
        self.cut_mark_(c);
    }

    pub fn cont_give_go_(&mut self, w: PId, aimed: f64) -> bool {
        if !self.cont_cuts || self.is_pull || !self.practice.is_empty() || self.is_h_(Some(w)) || self.own_human(w) || self.human_threw || aimed >= GIVE_GO_LEN {
            return false;
        }
        if self.cont_rng.randf() >= GIVE_GO_SHARE {
            return false;
        }
        let off = self.pl[w].team;
        let open = if absf(self.mark_side().z as f64) > 0.1 { -signf(self.mark_side().z as f64) } else { 1.0 };
        self.pl[w].role = "cut".to_string();
        let wpos = self.pl[w].pos;
        let dd = self.dir[ix(off, 2)] as f64;
        let to_v = self.in_field_(Vec3::new(wpos.x as f64 + dd * GO_AHEAD * 0.75, 0.0, wpos.z as f64 + open * 3.0));
        self.pl[w].legs = arr![dict! {"to" => to_v, "t" => LEG_MAX}];
        self.pl[w].goal = to_v;
        self.pl[w].timer = self.rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1]);
        self.cont_go_by = Some(w);
        let n = self.stats.get("give_go", 0).i() + 1;
        self.stats.set("give_go", n);
        self.cut_mark_(w);
        true
    }

    pub fn cont_look(&self, p: PId) -> f64 {
        if !self.cont_cuts || self.hold_time > CONT_LOOK_T {
            return 0.0;
        }
        if self.cont_was == Some(p) || self.cont_go_was == Some(p) {
            CONT_LOOK
        } else {
            0.0
        }
    }
}
