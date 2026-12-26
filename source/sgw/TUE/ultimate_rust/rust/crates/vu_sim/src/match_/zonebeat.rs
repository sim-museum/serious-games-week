// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::core::ix;

pub const ZB_DEEP_GAIN: f64 = 22.0;
pub const ZB_DEEP_MARGIN: f64 = 0.8;
pub const ZB_DEEP_CLEAR: f64 = 8.0;
pub const ZB_DEEP_BEHIND: f64 = 3.0;
pub const ZB_DEEP_ACROSS: f64 = 15.0;
pub const ZB_DESPERATE: f64 = 8.0;
pub const ZB_MID_GAIN: f64 = 13.0;
pub const ZB_MID_MARGIN: f64 = 1.0;
pub const ZB_MID_COST: f64 = 2.0;
pub const ZB_GAP: f64 = 1.6;
pub const ZB_TIGHT: f64 = 2.5;
pub const ZB_LEAD_V: f64 = 2.0;
pub const ZB_DUMP_COST: f64 = 1.0;
pub const ZB_TRAP_M: f64 = 8.0;
pub const ZB_SAFE_SWING: f64 = 0.5;
pub const ZB_SAFE_DUMP: f64 = 0.3;
pub const ZB_CUP_AHEAD: f64 = 0.5;
pub const ZB_SWING_BACK: f64 = 6.0;
pub const ZB_SWING_LAT: f64 = 7.0;
pub const ZB_SWING_FWD: f64 = 4.0;
pub const ZB_SWING_HOLD: f64 = 0.9;
pub const ZB_SWING: f64 = 1.2;
pub const ZB_MIDDLE: f64 = 0.6;
pub const ZB_MIDDLE_M: f64 = 3.0;
pub const ZB_CUP_N: usize = 2;
pub const ZB_CUP_NEAR: f64 = 5.0;
pub const ZB_RESET_STALL: f64 = 5.0;
pub const ZB_RESET: f64 = 2.0;
pub const ZB_SEAM_FROM: f64 = 4.0;
pub const ZB_SEAM_ROOM: f64 = 3.0;
pub const ZB_SEAM: f64 = 1.0;
pub const ZB_SEAM_SWUNG: f64 = 1.6;
pub const ZB_CONT_WINDOW: f64 = 2.5;
pub const ZB_CONT_GAIN: f64 = 3.0;
pub const ZB_CONT: f64 = 1.5;
pub const ZB_BREAK_GAIN: f64 = 5.0;
pub const ZB_BREAK_ROOM: f64 = 3.5;
pub const ZB_GG_UP: f64 = 7.0;
pub const ZB_GG_SIDE: f64 = 3.0;
pub const ZB_GG_LEG: f64 = 1.6;
pub const ZB_GG_WINDOW: f64 = 3.5;
pub const ZB_GG: f64 = 0.8;
pub const G_DEEP_GAIN: f64 = 22.0;
pub const G_DEEP_SEP: f64 = 2.5;
pub const G_GATE_NEAR: f64 = 0.03;
pub const ZB_SWING_SEAM: f64 = 4.5;
pub const OPEN_LEAD: f64 = 1.5;
pub const ZB_TIGHT_OPEN: f64 = -0.1;
pub const ZB_TIGHT_STALL: f64 = 6.0;
pub const OPEN_PACE: f64 = 0.85;
pub const OPEN_REACT: f64 = 0.25;
pub const OPEN_TIGHT: f64 = 0.0;
pub const OPEN_RUN: f64 = 2.0;
pub const OPEN_TRAIL_M: f64 = 0.5;
pub const OPEN_TRAIL: f64 = 0.5;
pub const OPEN_OPEN: f64 = 0.8;
pub const OPEN_K_TIGHT: f64 = 1.2;
pub const OPEN_K_OPEN: f64 = 0.05;
pub const ZB_ZONE_MARK: f64 = 0.8;
pub const ZB_QUICK: f64 = 2.0;

#[derive(Default, Clone, Debug)]
pub struct ZbState {
    pub broke_until: f64,
    pub gg: Option<(PId, PId, f64)>,
    pub plan: String,
    pub margin: f64,
    pub origin: String,
    pub prev: (String, f64),
    pub n_swing_seam: i64,
    pub last_swing_seam: Option<(PId, Vec3, f64)>,
    pub open: f64,
    pub open_k: f64,
}

pub fn zb_class(gain: f64, lat: f64, broke: bool) -> &'static str {
    if gain >= ZB_DEEP_GAIN {
        "deep_shots"
    } else if gain >= ZB_MID_GAIN {
        "over_top"
    } else if gain >= ZB_SEAM_FROM {
        if broke { "continuations" } else { "seam_throws" }
    } else if gain >= -ZB_SWING_BACK && lat >= ZB_SWING_LAT {
        "swings"
    } else if gain <= -2.0 {
        "dumps"
    } else {
        "short"
    }
}

impl Match {
    pub fn zb_on(&self) -> bool {
        self.zb_game() && self.defence[ix(1 - self.offence, 2)] == "zone"
    }

    pub fn zb_game(&self) -> bool {
        self.zonebeat && self.realism_1217 && self.practice.is_empty() && !self.pickup
    }

    pub(crate) fn zb_count(&mut self, k: &str) {
        *self.rs.zone_o.entry(k.to_string()).or_default() += 1;
    }

    pub fn zb_cup_set_(&self, h: PId) -> bool {
        let hp = self.pl[h].pos;
        self.teams[ix(1 - self.offence, 2)]
            .iter()
            .filter(|&&q| !self.pl[q].benched && (self.pl[q].zone_role == "cup" || self.pl[q].role == "mark") && self.pl[q].pos.distance_to(hp) < ZB_CUP_NEAR)
            .count()
            >= ZB_CUP_N
    }

    pub(crate) fn zb_room_(&self, spot: Vec3) -> f64 {
        let mut room = 1e9;
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if self.pl[q].benched || self.pl[q].role == "mark" {
                continue;
            }
            let qp = self.pl[q].pos;
            room = minf(room, Vec3::new(qp.x as f64 - spot.x as f64, 0.0, qp.z as f64 - spot.z as f64).length());
        }
        room
    }

    pub fn zb_cup_gap_(&self, from: Vec3, spot: Vec3) -> f64 {
        let a = Vec3::new(from.x as f64, 0.0, from.z as f64);
        let v = Vec3::new(spot.x as f64, 0.0, spot.z as f64) - a;
        let n = v.length();
        let mut gap = 99.0;
        if n < 0.1 {
            return gap;
        }
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if self.pl[q].role == "mark" || self.pl[q].benched || self.pl[q].pos.distance_to(a) > CUP_RANGE + 1.0 {
                continue;
            }
            let (p, w) = (self.pl[q].pos, self.pl[q].vel);
            let qp = Vec3::new(p.x as f64 + w.x as f64 * ZB_CUP_AHEAD, 0.0, p.z as f64 + w.z as f64 * ZB_CUP_AHEAD);
            let along = clampf((qp - a).dot(v / n), 0.0, minf(n, CUP_RANGE));
            gap = minf(gap, (a + v / n * along).distance_to(qp));
        }
        gap
    }

    pub fn zb_deep_beaten_(&self, spot: Vec3) -> bool {
        let df = self.dir[ix(self.offence, 2)] as f64;
        !self.teams[ix(1 - self.offence, 2)].iter().any(|&q| {
            let qp = self.pl[q].pos;
            !self.pl[q].benched
                && (qp.x as f64 - spot.x as f64) * df > -ZB_DEEP_BEHIND
                && absf(qp.z as f64 - spot.z as f64) < ZB_DEEP_ACROSS
        })
    }

    pub fn zb_look_(&mut self, h: PId, p: PId, spot: Vec3, margin: f64, cand_kind: &str, swung: bool) -> Option<f64> {
        let hp = self.pl[h].pos;
        let df = self.dir[ix(self.offence, 2)] as f64;
        let gain = (spot.x as f64 - hp.x as f64) * df;
        let lat = absf(spot.z as f64 - hp.z as f64);
        let stall = self.ai_stall();
        if self.zb_lead_gain_(h, p, gain) >= ZB_DEEP_GAIN {
            let (dm, dc) = if self.zonec { (zonec::ZC_DEEP_MARGIN, zonec::ZC_DEEP_CLEAR) } else { (ZB_DEEP_MARGIN, ZB_DEEP_CLEAR) };
            if (margin < dm || self.zb_room_(spot) < dc || !self.zb_deep_beaten_(spot)) && stall < ZB_DESPERATE {
                return None;
            }
            return Some(0.0);
        }
        let mut sc = 0.0;
        if gain >= ZB_MID_GAIN && margin < ZB_MID_MARGIN {
            sc -= ZB_MID_COST;
        }
        if gain < ZB_MID_GAIN && cand_kind != "cloud" && cand_kind != "over" && self.zb_cup_gap_(hp, spot) < ZB_GAP {
            sc -= ZB_TIGHT;
        }
        if gain < ZB_SWING_FWD && gain >= -ZB_SWING_BACK && lat >= ZB_SWING_LAT {
            if self.hold_time >= ZB_SWING_HOLD && self.zb_cup_set_(h) {
                sc += ZB_SWING;
            }
            if absf(spot.z as f64) < absf(hp.z as f64) - ZB_MIDDLE_M {
                sc += ZB_MIDDLE;
            }
        }
        if gain < ZB_SWING_FWD && stall >= ZB_RESET_STALL {
            sc += ZB_RESET;
        } else if gain <= -2.0 && !(gain >= -ZB_SWING_BACK && lat >= ZB_SWING_LAT) && absf(hp.z as f64) < field::pitch_w() - ZB_TRAP_M {
            sc -= ZB_DUMP_COST;
        }
        if gain >= ZB_SEAM_FROM && gain < ZB_MID_GAIN && cand_kind != "cloud" && cand_kind != "over" && !self.through_cup(hp, spot) && self.zb_room_(spot) >= ZB_SEAM_ROOM {
            sc += ZB_SEAM * if swung { ZB_SEAM_SWUNG } else { 1.0 };
        }
        if self.clock < self.zb.broke_until && gain >= ZB_CONT_GAIN && margin >= 0.0 {
            sc += ZB_CONT;
        }
        if let Some((g, to, t)) = self.zb.gg {
            if to == h && g == p && self.clock - t < ZB_GG_WINDOW && gain > 0.0 {
                sc += ZB_GG;
            }
        }
        Some(sc)
    }

    fn zb_lead_gain_(&self, h: PId, p: PId, gain: f64) -> f64 {
        let v = self.pl[p].vel;
        if Vec3::f32(v.x, 0.0, v.z).length() < ZB_LEAD_V {
            return gain;
        }
        let df = self.dir[ix(self.offence, 2)] as f64;
        maxf(gain, (self.pl[p].goal.x as f64 - self.pl[h].pos.x as f64) * df)
    }

    pub fn zb_safe_k(&self, h: PId, spot: Vec3) -> f64 {
        let hp = self.pl[h].pos;
        let df = self.dir[ix(self.offence, 2)] as f64;
        let gain = (spot.x as f64 - hp.x as f64) * df;
        let lat = absf(spot.z as f64 - hp.z as f64);
        match zb_class(gain, lat, false) {
            "swings" => ZB_SAFE_SWING,
            "dumps" => -ZB_SAFE_DUMP,
            _ => 0.0,
        }
    }

    pub fn zb_look_person_(&mut self, h: PId, p: PId, spot: Vec3) -> bool {
        let hp = self.pl[h].pos;
        let df = self.dir[ix(self.offence, 2)] as f64;
        let gain = (spot.x as f64 - hp.x as f64) * df;
        if self.zb_lead_gain_(h, p, gain) < G_DEEP_GAIN || self.ai_stall() >= ZB_DESPERATE {
            return true;
        }
        let pp = self.pl[p].pos;
        let Some(q) = self.cut_defender_(Some(p)) else { return true };
        let qp = self.pl[q].pos;
        let sep = Vec3::new(qp.x as f64 - pp.x as f64, 0.0, qp.z as f64 - pp.z as f64).length();
        let goal_side = (qp.x as f64 - pp.x as f64) * df > -0.5;
        if sep < G_DEEP_SEP || goal_side {
            return false;
        }
        true
    }

    pub fn zb_veto_(&mut self, plan: &Dict) -> bool {
        if !self.zb_game() || !plan.has("r") || self.ai_stall() >= ZB_DESPERATE || self.is_pull {
            return false;
        }
        let Some(h) = self.holder else { return false };
        let Some(r) = plan.at("r").rel() else { return false };
        if let Some(p) = plan.get("best", Var::Nil).p() {
            let ft = r.borrow().flight_time;
            if self.ai_stall() < ZB_TIGHT_STALL && self.zb_open_at_(p, ft) < ZB_TIGHT_OPEN {
                self.zb_count("tight_waits");
                return true;
            }
        }
        let a = r.borrow().arrival;
        let hp = self.pl[h].pos;
        let df = self.dir[ix(self.offence, 2)] as f64;
        let gain = (a.x as f64 - hp.x as f64) * df;
        if gain < ZB_DEEP_GAIN {
            return false;
        }
        let spot = Vec3::f32(a.x, 0.0, a.z);
        let veto = if self.defence[ix(1 - self.offence, 2)] == "zone" {
            !self.zb_deep_beaten_(spot) || self.zb_room_(spot) < (if self.zonec { zonec::ZC_DEEP_CLEAR } else { ZB_DEEP_CLEAR })
        } else {
            match plan.get("best", Var::Nil).p() {
                Some(p) => !self.zb_look_person_(h, p, spot),
                None => false,
            }
        };
        if veto {
            self.zb_count("deep_vetoed");
        }
        veto
    }

    pub fn zb_open_(&mut self, to: Option<PId>, r: &Shared<Release>) {
        self.zb.open = 9.0;
        self.zb.open_k = 1.0;
        let Some(p) = to else { return };
        let ft = r.borrow().flight_time;
        let open = self.zb_open_at_(p, ft);
        self.zb.open = open;
        if self.zb_game() && !self.is_pull {
            let u = clampf((open - OPEN_TIGHT) / (OPEN_OPEN - OPEN_TIGHT), 0.0, 1.0);
            self.zb.open_k = OPEN_K_TIGHT + (OPEN_K_OPEN - OPEN_K_TIGHT) * u;
        }
    }

    pub fn zb_open_at_(&self, p: PId, ft: f64) -> f64 {
        let (pp, v) = (self.pl[p].pos, self.pl[p].vel);
        let lead = minf(ft, OPEN_LEAD);
        let spot = Vec3::new(pp.x as f64 + v.x as f64 * lead, 0.0, pp.z as f64 + v.z as f64 * lead);
        let reach = self.tune.at("def_reach").f();
        let mut open = 9.0;
        for &q in &self.teams[ix(1 - self.pl[p].team, 2)] {
            if self.pl[q].benched || self.pl[q].role == "mark" {
                continue;
            }
            let qp = self.pl[q].pos;
            let d = Vec3::new(qp.x as f64 - spot.x as f64, 0.0, qp.z as f64 - spot.z as f64).length();
            let mut t = maxf(d - reach, 0.0) / maxf(self.pl[q].speed * OPEN_PACE, 1.0) + OPEN_REACT;
            let sp = Vec3::f32(v.x, 0.0, v.z).length();
            if sp > OPEN_RUN {
                let u = Vec3::new(v.x as f64 / sp, 0.0, v.z as f64 / sp);
                let behind = (Vec3::new(pp.x as f64 - qp.x as f64, 0.0, pp.z as f64 - qp.z as f64)).dot(u);
                if behind > OPEN_TRAIL_M {
                    t += OPEN_TRAIL;
                }
            }
            open = minf(open, t - ft);
        }
        open
    }

    pub fn zb_gate_near(&self) -> f64 {
        if self.zb_game() { G_GATE_NEAR } else { GATE_NEAR }
    }

    pub fn zb_release_(&mut self, h: PId, to: Option<PId>, arrival: Vec3) {
        if !self.zb_on() || self.is_pull {
            return;
        }
        let hp = self.pl[h].pos;
        let df = self.dir[ix(self.offence, 2)] as f64;
        let gain = (arrival.x as f64 - hp.x as f64) * df;
        let lat = absf(arrival.z as f64 - hp.z as f64);
        self.zb_count("throws");
        if self.hold_time <= ZB_QUICK {
            self.zb_count("quick_releases");
        }
        let what = zb_class(gain, lat, self.clock < self.zb.broke_until);
        let swing = what == "swings";
        self.zb_count(what);
        let o = format!("{what}_by_{}", self.zb.origin);
        self.zb_count(&o);
        if (what == "seam_throws" || what == "continuations" || what == "over_top") && self.zb.prev.0 == "swings" && self.clock - self.zb.prev.1 < ZB_SWING_SEAM {
            self.zb_count("seam_after_swing");
            self.zb.n_swing_seam += 1;
            self.zb.last_swing_seam = Some((h, hp, self.clock));
        }
        self.zb.prev = (what.to_string(), self.clock);
        if gain < ZB_SWING_FWD && self.ai_stall() >= ZB_RESET_STALL {
            self.zb_count("stall_resets");
        }
        if let (Some((g, gto, t)), Some(r)) = (self.zb.gg, to) {
            if gto == h && g == r && self.clock - t < ZB_GG_WINDOW {
                self.zb_count("give_go");
            }
        }
        let Some(r) = to else { return };
        if self.is_h_(Some(h)) || self.is_human(self.offence) && !self.ai_holds() {
            return;
        }
        if !(swing || gain <= -2.0) || h >= self.pl.len() {
            return;
        }
        let side = signf(arrival.z as f64 - hp.z as f64);
        let at = hp + Vec3::new(df * ZB_GG_UP, 0.0, side * ZB_GG_SIDE);
        let d = self.dir[ix(self.offence, 2)];
        let at = self.zone_spot_in_(at);
        let spot = self.hole_near_r_(at, d, POP_SEARCH);
        self.pl[h].legs = arr![dict! {"to" => spot, "t" => ZB_GG_LEG}];
        self.pl[h].role = "cut".to_string();
        self.pl[h].sprint = true;
        self.zb.gg = Some((h, r, self.clock));
        self.zb_count("give_go_cuts");
    }

    pub fn zb_caught_(&mut self, p: PId) {
        if !self.zb_on() {
            self.zb.broke_until = 0.0;
            return;
        }
        let Some(th) = self.thrower else { return };
        if self.pl[th].team != self.pl[p].team {
            self.zb.broke_until = 0.0;
            return;
        }
        let gain = self.last_gain;
        let pp = self.pl[p].pos;
        let cup_near = self.teams[ix(1 - self.offence, 2)]
            .iter()
            .any(|&q| !self.pl[q].benched && (self.pl[q].zone_role == "cup" || self.pl[q].role == "mark") && self.pl[q].pos.distance_to(pp) < ZB_BREAK_ROOM);
        if gain >= ZB_BREAK_GAIN && !cup_near {
            self.zb.broke_until = self.clock + ZB_CONT_WINDOW;
            self.zb_count("breaks");
        } else if self.clock >= self.zb.broke_until {
            self.zb.broke_until = 0.0;
        }
    }

    pub fn zb_keeps_legs_(&self, q: PId, catcher: PId) -> bool {
        matches!(self.zb.gg, Some((g, to, t)) if g == q && to == catcher && self.clock - t < ZB_GG_WINDOW) && !self.pl[q].legs.is_empty()
    }
}
