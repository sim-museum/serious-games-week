// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::core::ix;
use crate::match_::zonebeat::{OPEN_PACE, OPEN_REACT};

pub const ZC_DEEP_MARGIN: f64 = 1.5;
pub const ZC_DEEP_CLEAR: f64 = 12.0;
pub const ZC_PLACE: f64 = 1.0;
pub const ZC_PLACE_SPACE: f64 = 0.6;
pub const ZC_PLACE_TIGHT: f64 = 2.0;
pub const ZC_PLACE_NEAR: f64 = 3.0;
pub const ZC_PLACE_AHEAD: f64 = 0.5;
pub const ZC_SPACE_AHEAD: [f64; 4] = [4.0, 7.0, 11.0, 16.0];
pub const ZC_SPACE_FLOAT: f64 = 0.45;
pub const ZC_SPACE_PACE: f64 = 0.85;
pub const ZC_SPACE_REACT: f64 = 0.3;
pub const ZC_SPACE_MARGIN: f64 = 0.6;
pub const ZC_SPACE_LATE: f64 = 0.25;
pub const ZC_SPACE_MIN: f64 = 6.0;
pub const ZC_SPACE_RUN: f64 = 2.5;
pub const ZC_FORCED_BETTER: f64 = 0.2;

#[derive(Default, Clone, Debug)]
pub struct ZcState {
    pub pending: Option<(PId, Vec3, Vec<String>, bool)>,
}

impl Match {
    pub fn zc_game(&self) -> bool {
        self.zonec && self.zb_game()
    }

    pub fn zc_place_(&mut self, p: PId, spot: Vec3) -> Vec3 {
        if !self.zc_game() {
            return self.place_(Some(p));
        }
        let mut nd: Option<(f64, Vec3)> = None;
        for q in self.teams[ix(1 - self.offence, 2)].clone() {
            if self.pl[q].benched || self.pl[q].role == "mark" {
                continue;
            }
            let (qp, qv) = (self.pl[q].pos, self.pl[q].vel);
            let at = Vec3::new(qp.x as f64 + qv.x as f64 * ZC_PLACE_AHEAD, 0.0, qp.z as f64 + qv.z as f64 * ZC_PLACE_AHEAD);
            let d = Vec3::new(at.x as f64 - spot.x as f64, 0.0, at.z as f64 - spot.z as f64).length();
            if nd.is_none_or(|(b, _)| d < b) {
                nd = Some((d, at));
            }
        }
        match nd {
            Some((d, at)) if d < ZC_PLACE_NEAR => {
                let away = Vec3::new(spot.x as f64 - at.x as f64, 0.0, spot.z as f64 - at.z as f64);
                if away.length() > 0.05 {
                    away.normalized() * if d < ZC_PLACE_TIGHT { ZC_PLACE } else { ZC_PLACE_SPACE }
                } else {
                    Vec3::ZERO
                }
            }
            _ => self.place_(Some(p)),
        }
    }

    pub fn zc_released_(&mut self, to: Option<PId>, r: &Shared<Release>) {
        self.zc.pending = None;
        if !self.zb_game() || self.is_pull {
            return;
        }
        let Some(p) = to else { return };
        let d = if self.defence[ix(1 - self.offence, 2)] == "zone" { "z" } else { "p" };
        let pp = self.pl[p].pos;
        let mut sep = 1e9;
        for &q in &self.teams[ix(1 - self.offence, 2)] {
            if !self.pl[q].benched && self.pl[q].role != "mark" {
                sep = minf(sep, Vec3::new(self.pl[q].pos.x as f64 - pp.x as f64, 0.0, self.pl[q].pos.z as f64 - pp.z as f64).length());
            }
        }
        let bin = if sep < 1.0 { "0" } else if sep < 2.0 { "1" } else if sep < 3.0 { "2" } else { "3" };
        let keys = vec![format!("zr_{d}_sep{bin}")];
        let fl = r.borrow().floaty >= 0.3;
        for k in keys.clone() {
            self.zb_count(&format!("{k}_n"));
        }
        self.zc.pending = Some((p, pp, keys, fl));
    }

    pub fn zc_caught_(&mut self, p: PId) {
        let Some((r, at, _, fl)) = self.zc.pending.take() else { return };
        if r != p {
            return;
        }
        let d = if self.defence[ix(1 - self.offence, 2)] == "zone" { "z" } else { "p" };
        let pp = self.pl[p].pos;
        let moved = Vec3::new(pp.x as f64 - at.x as f64, 0.0, pp.z as f64 - at.z as f64).length();
        let cls = if fl && moved >= 4.0 { "space" } else if moved >= 1.5 { "led" } else { "hand" };
        self.zb_count(&format!("zr_{d}_caught_{cls}"));
    }

    pub fn zc_turned_(&mut self) {
        if let Some((_, _, keys, _)) = self.zc.pending.take() {
            for k in keys {
                self.zb_count(&format!("{k}_to"));
            }
        }
    }

    pub fn zc_space_(&mut self, h: PId, p: PId, w: f64) -> Option<(Vec3, f64)> {
        if !self.zc_game() || self.is_h_(Some(p)) || self.pl[p].benched {
            return None;
        }
        let zone = self.defence[ix(1 - self.offence, 2)] == "zone";
        let hp = self.pl[h].pos;
        let df = self.dir[ix(self.offence, 2)] as f64;
        let (pp, v) = (self.pl[p].pos, self.pl[p].vel);
        let pp = Vec3::new(pp.x as f64, 0.0, pp.z as f64);
        let sp = Vec3::f32(v.x, 0.0, v.z).length();
        let reach = self.tune.at("def_reach").f();
        let (u, react) = if sp > ZC_SPACE_RUN {
            (Vec3::new(v.x as f64 / sp, 0.0, v.z as f64 / sp), 0.0)
        } else {
            let q = self.cut_defender_(Some(p))?;
            let qp = self.pl[q].pos;
            let a = Vec3::new(pp.x as f64 - qp.x as f64, 0.0, pp.z as f64 - qp.z as f64);
            if a.length() < 0.1 {
                return None;
            }
            (a.normalized(), ZC_SPACE_REACT)
        };
        if (u.x as f64) * df < -0.3 {
            return None;
        }
        let mut best: Option<(f64, Vec3, f64)> = None;
        for ahead in ZC_SPACE_AHEAD {
            let s = self.in_field_(pp + u * ahead);
            let dist = Vec3::new(s.x as f64 - hp.x as f64, 0.0, s.z as f64 - hp.z as f64).length();
            if dist < ZC_SPACE_MIN || dist > crate::throw_solver::MAX_REACH || (s.x as f64) * df < -field::pitch_goal() + 1.0 || self.is_break(hp, s) || (zone && (self.through_cup(hp, s) || (s.x as f64 - hp.x as f64) * df < zonebeat::ZB_SEAM_FROM)) {
                continue;
            }
            let opts = dict! {"floaty" => ZC_SPACE_FLOAT};
            let t_disc = w + self.flight_time("backhand", opts, dist);
            let t_me = Vec3::new(s.x as f64 - pp.x as f64, 0.0, s.z as f64 - pp.z as f64).length() / maxf(self.pl[p].speed * ZC_SPACE_PACE, 1.0) + react;
            if t_me > t_disc + ZC_SPACE_LATE {
                continue;
            }
            let mut t_d = 1e9;
            for &q in &self.teams[ix(1 - self.offence, 2)] {
                if self.pl[q].benched || self.pl[q].role == "mark" {
                    continue;
                }
                let qp = self.pl[q].pos;
                let d = Vec3::new(qp.x as f64 - s.x as f64, 0.0, qp.z as f64 - s.z as f64).length();
                t_d = minf(t_d, maxf(d - reach, 0.0) / maxf(self.pl[q].speed * OPEN_PACE, 1.0) + OPEN_REACT);
            }
            let margin = t_d - maxf(t_disc, t_me);
            if margin < ZC_SPACE_MARGIN {
                continue;
            }
            let gain = (s.x as f64 - hp.x as f64) * df;
            if zone && gain >= zonebeat::ZB_DEEP_GAIN && (margin < ZC_DEEP_MARGIN || self.zb_room_(s) < ZC_DEEP_CLEAR || !self.zb_deep_beaten_(s)) {
                continue;
            }
            let sc = margin + 0.03 * gain;
            if best.is_none_or(|(b, ..)| sc > b) {
                best = Some((sc, s, margin));
            }
        }
        best.map(|(_, s, m)| (s, m))
    }

    pub fn zc_forced_open_(&mut self, p: PId, spot: Vec3, from: Vec3) -> Option<f64> {
        if !self.zc_game() || self.ai_stall() < zonebeat::ZB_TIGHT_STALL {
            return None;
        }
        let dist = Vec3::new(spot.x as f64 - from.x as f64, 0.0, spot.z as f64 - from.z as f64).length();
        let ft = self.flight_time("backhand", Dict::new(), dist);
        Some(self.zb_open_at_(p, ft))
    }
}
