// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::match_::consts::*;
use crate::match_::core::ix;

pub const PK_SW_TALK: f64 = 10.0;
pub const PK_SW_GAIN: f64 = 2.0;
pub const PK_SW_COOL: f64 = 2.5;
pub const PK_SW_EVERY: f64 = 0.25;
pub const PK_BEATEN: f64 = 4.0;
pub const PK_HELP: f64 = 4.0;
pub const PK_RESET_SWAP: f64 = 0.4;
pub const PK_RESET_COST: f64 = 1.0;
pub const PK_SW_NEAR: f64 = 6.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PkPoint {
    pub you_role: String,
    pub you_mark_role: String,
    pub swaps: [i64; 2],
    pub picked: [i64; 2],
    pub you_changes: i64,
    pub defended: [bool; 2],
}

impl PkPoint {
    pub fn switches(&self, t: usize) -> i64 {
        self.swaps[t] + (self.picked[t] + 1) / 2
    }
}

pub fn pk_role(r: i64, n: i64, h: i64) -> &'static str {
    if r < h {
        "handler"
    } else if r == n - 1 {
        "deep"
    } else {
        "cutter"
    }
}

pub fn pk_handlers(n: i64) -> i64 {
    if n >= 7 {
        HANDLERS
    } else {
        2.min(n)
    }
}

pub fn pk_shuffle<T>(rng: &mut GdRng, v: &mut [T]) {
    for i in (1..v.len()).rev() {
        let j = rng.randi_range(0, i as i64) as usize;
        v.swap(i, j);
    }
}

pub fn pk_pair_random(rng: &mut GdRng, ds: &[(PId, String)], atts: &[(PId, String)]) -> Vec<(PId, PId)> {
    let mut out = Vec::new();
    let mut left_d: Vec<PId> = Vec::new();
    let mut left_a: Vec<PId> = Vec::new();
    for g in ["f", "m", ""] {
        let mut d: Vec<PId> = ds.iter().filter(|x| if g.is_empty() { x.1 != "f" && x.1 != "m" } else { x.1 == g }).map(|x| x.0).collect();
        let mut a: Vec<PId> = atts.iter().filter(|x| if g.is_empty() { x.1 != "f" && x.1 != "m" } else { x.1 == g }).map(|x| x.0).collect();
        pk_shuffle(rng, &mut a);
        let n = d.len().min(a.len());
        for k in 0..n {
            out.push((d[k], a[k]));
        }
        left_d.extend(d.drain(n..));
        left_a.extend(a.drain(n..));
    }
    pk_shuffle(rng, &mut left_a);
    for (d, a) in left_d.into_iter().zip(left_a) {
        out.push((d, a));
    }
    out
}

pub fn pk_pair_nearest(ds: &[(PId, String)], atts: &[(PId, String)], dist: &dyn Fn(PId, PId) -> f64) -> Vec<(PId, PId)> {
    let mut out: Vec<(PId, PId)> = Vec::new();
    for same in [true, false] {
        let mut cand: Vec<(f64, PId, PId)> = Vec::new();
        for d in ds {
            for a in atts {
                if !same || d.1 == a.1 {
                    cand.push((dist(d.0, a.0), d.0, a.0));
                }
            }
        }
        cand.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal).then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2)));
        for (_, d, a) in cand {
            if out.iter().any(|e| e.0 == d || e.1 == a) {
                continue;
            }
            out.push((d, a));
        }
    }
    out
}

impl Match {
    pub fn pk_mix_on(&self) -> bool {
        self.pk_mix && self.pickup && !self.small_game && self.practice.is_empty()
    }

    pub fn pk_rank_of(&self, p: PId) -> i64 {
        if self.pk_mix_on() {
            self.pk_rank[ix(self.pl[p].team, 2)][ix(self.pl[p].idx, 7)]
        } else {
            self.pl[p].idx
        }
    }

    pub fn handler_slot_(&self, p: PId) -> bool {
        if self.pk_mix_on() {
            let n = self.on_field_(self.pl[p].team).len() as i64;
            self.pk_rank_of(p) < pk_handlers(n)
        } else {
            self.pl[p].idx < HANDLERS
        }
    }

    pub fn pk_role_of(&self, p: PId) -> &'static str {
        let n = self.on_field_(self.pl[p].team).len() as i64;
        pk_role(self.pk_rank_of(p), n, pk_handlers(n))
    }

    fn on_field_(&self, t: i64) -> Vec<PId> {
        self.teams[ix(t, 2)].iter().copied().filter(|&q| !(self.pl[q].benched && self.pickup)).collect()
    }

    pub fn pk_you(&self) -> Option<PId> {
        let t = self.human_team;
        if t < 0 {
            return None;
        }
        let mut slot = self.own_slot;
        for i in 0..self.seats.len() as i64 {
            let e = self.seats.at(i).dict();
            if e.at("team").i() == t {
                slot = e.at("slot").i();
                break;
            }
        }
        let p = self.teams[ix(t, 2)][ix(slot, 7)];
        (!self.pl[p].benched).then_some(p)
    }

    pub fn pk_line_up_(&mut self) {
        if !self.pk_mix_on() {
            return;
        }
        self.pk_log_point();
        for t in 0..2i64 {
            let mut on: Vec<i64> = self.on_field_(t).iter().map(|&q| self.pl[q].idx).collect();
            pk_shuffle(&mut self.pk_rng, &mut on);
            let mut rank = [0i64; 7];
            for i in 0..7 {
                rank[i] = 7 + i as i64;
            }
            for (r, &i) in on.iter().enumerate() {
                rank[ix(i, 7)] = r as i64;
            }
            self.pk_rank[t as usize] = rank;
        }
        let ds: Vec<(PId, String)> = self.on_field_(0).iter().map(|&q| (q, self.pl[q].gender.clone())).collect();
        let atts: Vec<(PId, String)> = self.on_field_(1).iter().map(|&q| (q, self.pl[q].gender.clone())).collect();
        for (a, b) in pk_pair_random(&mut self.pk_rng, &ds, &atts) {
            self.pl[a].mark = Some(b);
            self.pl[b].mark = Some(a);
        }
        self.pk_off_seen = self.offence;
        self.pk_calls_seen = self.calls_made;
        self.pk_scan = 0.0;
        self.pk_holder_seen = None;
        self.pk_cool = vec![-1e9; self.pl.len()];
        let mut pt = PkPoint::default();
        if let Some(y) = self.pk_you() {
            pt.you_role = self.pk_role_of(y).to_string();
            pt.you_mark_role = self.pl[y].mark.map(|m| self.pk_role_of(m).to_string()).unwrap_or_default();
        }
        self.pk_you_mark = self.pk_you().and_then(|y| self.pl[y].mark);
        self.pk_points.push(pt);
    }

    fn pk_note(&mut self) -> Option<&mut PkPoint> {
        self.pk_points.last_mut()
    }

    pub fn pk_pick_up_(&mut self, t: i64) -> i64 {
        if self.defence[ix(t, 2)] == "zone" {
            return 0;
        }
        let ds: Vec<(PId, String)> = self.on_field_(t).iter().map(|&q| (q, self.pl[q].gender.clone())).collect();
        let atts: Vec<(PId, String)> = self.on_field_(1 - t).iter().map(|&q| (q, self.pl[q].gender.clone())).collect();
        let pos: Vec<Vec3> = self.pl.iter().map(|q| q.pos).collect();
        let pairs = pk_pair_nearest(&ds, &atts, &|d, a| pos[d].distance_to(pos[a]));
        let mut changed = 0;
        for (d, a) in pairs {
            if self.pl[d].mark != Some(a) {
                changed += 1;
                self.pl[d].mark = Some(a);
                self.pk_cool[d] = self.clock;
            }
            self.def_role_(Some(d));
        }
        if self.adapt_d {
            self.adapt_matchups_(t);
        }
        changed
    }

    pub fn pk_mix_step_(&mut self, dt: f64) {
        if !self.pk_mix_on() || self.pk_points.is_empty() || self.phase == Phase::LINE_UP || self.phase == Phase::GOAL || self.phase == Phase::OVER {
            return;
        }
        if self.pk_cool.len() < self.pl.len() {
            self.pk_cool.resize(self.pl.len(), -1e9);
        }
        let d = 1 - self.offence;
        if self.phase == Phase::HOLD && (0..2).contains(&d) {
            if let Some(p) = self.pk_note() {
                p.defended[d as usize] = true;
            }
        }
        if self.offence != self.pk_off_seen {
            self.pk_off_seen = self.offence;
            let n = self.pk_pick_up_(d);
            if let Some(p) = self.pk_note() {
                p.picked[d as usize] += n;
            }
        }
        if self.calls_made != self.pk_calls_seen {
            self.pk_calls_seen = self.calls_made;
            let n = self.pk_pick_up_(d);
            if let Some(p) = self.pk_note() {
                p.picked[d as usize] += n;
            }
        }
        if self.phase == Phase::HOLD && self.holder != self.pk_holder_seen {
            if self.holder.is_some() && self.pk_holder_seen.is_some() {
                self.pk_reset_swap_(d);
            }
            self.pk_holder_seen = self.holder;
        }
        self.pk_scan -= dt;
        if self.pk_scan <= 0.0 {
            self.pk_scan = PK_SW_EVERY;
            if self.phase == Phase::HOLD {
                self.pk_switch_calls_(d);
            }
        }
        let you = self.pk_you();
        let now = you.and_then(|y| self.pl[y].mark);
        if you.is_some() && self.pl[you.unwrap()].team == d && now != self.pk_you_mark {
            if let Some(p) = self.pk_note() {
                p.you_changes += 1;
            }
        }
        if you.is_some() && self.pl[you.unwrap()].team == d {
            self.pk_you_mark = now;
        }
    }

    fn pk_tune(&self) -> [f64; 7] {
        [PK_SW_TALK, PK_SW_GAIN, PK_SW_NEAR, PK_SW_COOL, PK_BEATEN, PK_HELP, PK_RESET_SWAP]
    }

    fn pk_best_swap_(&self, t: i64, talk: f64, near: f64, gain: f64) -> Option<(f64, PId, PId)> {
        let ds = self.on_field_(t);
        let cool = self.pk_tune()[3];
        let mut best: Option<(f64, PId, PId)> = None;
        for i in 0..ds.len() {
            for j in (i + 1)..ds.len() {
                let (d1, d2) = (ds[i], ds[j]);
                if !self.pk_may_switch(d1, d2, cool) {
                    continue;
                }
                let (a1, a2) = (self.pl[d1].mark.unwrap(), self.pl[d2].mark.unwrap());
                let (p1, p2, q1, q2) = (self.pl[d1].pos, self.pl[d2].pos, self.pl[a1].pos, self.pl[a2].pos);
                if p1.distance_to(p2) > talk || p1.distance_to(q2).min(p2.distance_to(q1)) > near {
                    continue;
                }
                let g = p1.distance_to(q1) + p2.distance_to(q2) - p1.distance_to(q2) - p2.distance_to(q1);
                if g >= gain && best.is_none_or(|b| g > b.0) {
                    best = Some((g, d1, d2));
                }
            }
        }
        best
    }

    fn pk_may_switch(&self, d1: PId, d2: PId, cool: f64) -> bool {
        let (Some(a1), Some(a2)) = (self.pl[d1].mark, self.pl[d2].mark) else { return false };
        Some(a1) != self.holder
            && Some(a2) != self.holder
            && a1 != a2
            && self.clock - self.pk_cool[d1] >= cool
            && self.clock - self.pk_cool[d2] >= cool
            && self.pl[a1].gender == self.pl[a2].gender
    }

    fn pk_help_switch_(&self, t: i64) -> Option<(f64, PId, PId)> {
        let [_, _, _, cool, beaten, help, _] = self.pk_tune();
        let ds = self.on_field_(t);
        let mut best: Option<(f64, PId, PId)> = None;
        for &d1 in &ds {
            let Some(a1) = self.pl[d1].mark else { continue };
            let lost = self.pl[d1].pos.distance_to(self.pl[a1].pos);
            if lost < beaten {
                continue;
            }
            for &d2 in &ds {
                if d2 == d1 || !self.pk_may_switch(d1, d2, cool) {
                    continue;
                }
                let h = self.pl[d2].pos.distance_to(self.pl[a1].pos);
                if h <= help && h < lost - 2.0 && best.is_none_or(|b| lost - h > b.0) {
                    best = Some((lost - h, d2, d1));
                }
            }
        }
        best
    }

    fn pk_switch_calls_(&mut self, t: i64) {
        if self.defence[ix(t, 2)] == "zone" {
            return;
        }
        let [talk, gain, near, ..] = self.pk_tune();
        let pick = self.pk_best_swap_(t, talk, near, gain).or_else(|| self.pk_help_switch_(t));
        if let Some((_, d1, d2)) = pick {
            self.pk_swap_(t, d1, d2);
        }
    }

    fn pk_reset_swap_(&mut self, t: i64) {
        if self.defence[ix(t, 2)] == "zone" {
            return;
        }
        let [talk, _, _, _, _, _, p] = self.pk_tune();
        if self.pk_rng.randf() >= p {
            return;
        }
        if let Some((_, d1, d2)) = self.pk_best_swap_(t, talk * 1.5, f64::INFINITY, -PK_RESET_COST) {
            self.pk_swap_(t, d1, d2);
        }
    }

    fn pk_swap_(&mut self, t: i64, d1: PId, d2: PId) {
        let (a1, a2) = (self.pl[d1].mark, self.pl[d2].mark);
        self.pl[d1].mark = a2;
        self.pl[d2].mark = a1;
        self.pk_cool[d1] = self.clock;
        self.pk_cool[d2] = self.clock;
        self.def_role_(Some(d1));
        self.def_role_(Some(d2));
        if let Some(p) = self.pk_note() {
            p.swaps[t as usize] += 1;
        }
        for d in [d1, d2] {
            if self.is_h_(Some(d)) || Some(d) == self.pk_you() {
                let n = self.pl[d].mark.map(|m| self.pl[m].number).unwrap_or(0);
                self.say(&format!("Switch! #{} takes #{}", self.pl[d].number, n));
            }
        }
    }

    pub fn pk_log_point(&self) {
        if std::env::var_os("VU_PK_LOG").is_none() {
            return;
        }
        if let Some(p) = self.pk_points.last() {
            eprintln!(
                "[pickup] point {}: you {} marking a {} | switch calls {}/{} pick-ups {}/{} | your mark changed {}",
                self.pk_points.len(),
                p.you_role,
                p.you_mark_role,
                p.swaps[0],
                p.swaps[1],
                p.picked[0],
                p.picked[1],
                p.you_changes
            );
        }
    }
}
