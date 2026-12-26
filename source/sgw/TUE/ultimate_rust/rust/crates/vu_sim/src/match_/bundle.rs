// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::match_::realism;
use crate::throw_bundle as tb;
use crate::throw_solver;
use std::collections::BTreeMap;

pub const BUNDLE_27: [&str; 27] = [
    "bh", "bh_more", "bh_lt", "bh_high", "bh_low", "bh_hyzer", "bh_anhyzer", "bh_hyzer_hook", "bh_anhyzer_hook",
    "bh_hyzer_bounce", "bh_anhyzer_bounce", "fh", "fh_more", "fh_lt", "fh_high", "fh_low", "fh_hyzer", "fh_anhyzer",
    "fh_hyzer_hook", "fh_anhyzer_hook", "fh_hyzer_bounce", "fh_anhyzer_bounce", "hammer", "hammer_lt", "hammer_lb",
    "hammer_rb", "floater",
];
pub const BUNDLE_FORCE_STALL: f64 = 5.0;
pub const BUNDLE_GATE_NEAR: f64 = 0.5;
pub const BUNDLE_LOOKS: i64 = 3;
pub const BUNDLE_ALT_COST: f64 = 0.5;

#[derive(Default, Clone, Debug)]
pub struct BundleStats {
    pub drawn: BTreeMap<String, i64>,
    pub redrawn: BTreeMap<String, i64>,
    pub thrown: BTreeMap<String, i64>,
    pub forced: i64,
    pub forced_by: BTreeMap<String, i64>,
    pub waits: i64,
    pub fallback: i64,
    pub softened: i64,
    pub last: Option<(i64, String)>,
}

impl Match {
    pub fn bundle_on(&self) -> bool {
        self.realism_1217 && self.pickup && self.practice.is_empty() && self.ttb_ai
    }

    pub fn bundle_rows_for(&self) -> Vec<&'static str> {
        let mut v = BUNDLE_27.to_vec();
        if tb::udbh_on() || self.tv_on() {
            v.push("udbh");
        }
        if self.no_hammers_now() {
            v = Self::no_hammer_rows(v);
        }
        v
    }

    pub fn no_hammer_rows(rows: Vec<&'static str>) -> Vec<&'static str> {
        rows.into_iter()
            .filter_map(|r| match r {
                "hammer_lb" => Some("k_blade"),
                "hammer_rb" => Some("k_scoober"),
                r if Self::is_hammer_row(r) => None,
                r => Some(r),
            })
            .collect()
    }

    pub fn bundle_rows() -> Vec<&'static str> {
        let mut v = BUNDLE_27.to_vec();
        if tb::udbh_on() {
            v.push("udbh");
        }
        v
    }

    pub fn bundle_kept_(&self, h: PId) -> String {
        let key = (h, self.stats.at("throws").i());
        match &self.bundle_pick {
            Some((k, row)) if *k == key => row.clone(),
            _ => String::new(),
        }
    }

    pub fn bundle_row_(&mut self, h: PId) -> String {
        let kept = self.bundle_kept_(h);
        if !kept.is_empty() {
            return kept;
        }
        let key = (h, self.stats.at("throws").i());
        let rows = self.tv_rows_(h);
        let i = self.rng.randi_range(0, rows.len() as i64 - 1) as usize;
        let row = rows[i].to_string();
        *self.bs.drawn.entry(row.clone()).or_default() += 1;
        self.bundle_pick = Some((key, row.clone()));
        row
    }

    fn bundle_weigh_(&mut self, plan: &Dict, alts: &Arr, row: &str) -> Vec<(i64, Arr)> {
        let mut got: Vec<(i64, Arr)> = Vec::new();
        plan.set("bundle_only", row);
        let t0 = super::p5_possession::ticks_usec();
        for i in 0..alts.len() as i64 {
            for (k, v) in alts.at(i).dict().items() {
                plan.set(k, v);
            }
            for e in self.ttb_weigh_(plan.clone(), t0).items() {
                got.push((i, e.arr()));
            }
        }
        plan.erase("bundle_only");
        if alts.len() > 0 {
            for (k, v) in alts.at(0).dict().items() {
                plan.set(k, v);
            }
        }
        got
    }

    fn bundle_draw_(&mut self, h: PId, plan: &Dict, alts: &Arr, tried: &[String]) -> Option<(String, Vec<(i64, Arr)>)> {
        let key = (h, self.stats.at("throws").i());
        let first = tried.is_empty();
        if !self.tv_on() {
            let nh = self.no_hammers_now();
            let all = if nh { Self::no_hammer_rows(Self::bundle_rows()) } else { Self::bundle_rows() };
            let left: Vec<&str> = all.into_iter().filter(|r| !tried.iter().any(|t| t == r)).collect();
            if left.is_empty() {
                return None;
            }
            let row = if first { self.bundle_row_(h) } else { left[self.rng.randi_range(0, left.len() as i64 - 1) as usize].to_string() };
            self.bundle_pick = Some((key, row.clone()));
            let got = self.bundle_weigh_(plan, alts, &row);
            return Some((row, got));
        }
        let t = self.pl[h].team;
        let rows: Vec<&'static str> = self.bundle_rows_for().into_iter().filter(|r| !tried.iter().any(|x| x == r)).collect();
        let mut cands: Vec<(&'static str, Vec<(i64, Arr)>)> = Vec::new();
        let mut win: Vec<&'static str> = Vec::new();
        for r in rows {
            if self.tv.in_window(t, r) {
                win.push(r);
                continue;
            }
            let got = self.bundle_weigh_(plan, alts, r);
            if !got.is_empty() {
                cands.push((r, got));
            }
        }
        let out_n = cands.len();
        if cands.len() < super::team_variety::TV_MIN {
            let lu = self.tv.last_use[super::core::ix(t, 2)].clone();
            win.sort_by_key(|r| lu.get(*r).copied().unwrap_or(0));
            for r in win {
                if cands.len() >= super::team_variety::TV_MIN {
                    break;
                }
                let got = self.bundle_weigh_(plan, alts, r);
                if !got.is_empty() {
                    cands.push((r, got));
                }
            }
        }
        self.tv.drew(cands.len(), cands.len() > out_n, first);
        if cands.is_empty() {
            return None;
        }
        let i = self.rng.randi_range(0, cands.len() as i64 - 1) as usize;
        let (row, got) = cands.swap_remove(i);
        if first {
            *self.bs.drawn.entry(row.to_string()).or_default() += 1;
        }
        self.bundle_pick = Some((key, row.to_string()));
        Some((row.to_string(), got))
    }

    pub fn ai_bundle_(&mut self, plan: Dict) {
        let Some(h) = plan.at("holder").p() else { return };
        let alts = plan.get("alts", Arr::new()).arr();
        let gate = plan.get("gate", false).truthy();
        let forced = plan.at("hurried").truthy() || plan.get("stall", 0.0).f() >= BUNDLE_FORCE_STALL;
        let mut tried: Vec<String> = Vec::new();
        let strict0 = throw_solver::st().hammer_strict;
        throw_solver::set(|s| s.hammer_strict = true);
        let kept = self.bundle_kept_(h);
        let mut drawn: Option<(String, Vec<(i64, Arr)>)> = if kept.is_empty() { None } else { Some((kept, Vec::new())) };
        if drawn.is_none() {
            drawn = self.bundle_draw_(h, &plan, &alts, &tried);
        }
        loop {
            let Some((row, got0)) = drawn.take() else {
                throw_solver::set(|s| s.hammer_strict = strict0);
                return;
            };
            let mut got = got0;
            if row == "floater" && self.tv_on() && !plan.has("float_why") && self.bundle_float_(&plan, &alts) {
                got.clear();
            }
            if got.is_empty() {
                got = self.bundle_weigh_(&plan, &alts, &row);
            }
            if !got.is_empty() {
                let mut clear: Vec<(f64, i64, Arr)> = Vec::new();
                for (i, e) in &got {
                    let res = e.at(1).dict();
                    if res.at("ok").truthy() && (!gate || res.at("near_d").f() <= BUNDLE_GATE_NEAR) {
                        clear.push((res.at("score").f() - BUNDLE_ALT_COST * *i as f64, *i, e.clone()));
                    }
                }
                clear.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
                for (_, i, e) in clear.iter().take(TTB_TRIES as usize) {
                    let alt = alts.at(*i).dict();
                    for (k, v) in alt.items() {
                        plan.set(k, v);
                    }
                    if self.ttb_solve_pick_(plan.clone(), e.clone(), alt.at("spot").v3()) {
                        plan.set("bundle_row", row.as_str());
                        throw_solver::set(|s| s.hammer_strict = strict0);
                        return;
                    }
                    plan.erase("r");
                }
                if !forced {
                    plan.set("bundle_wait", true);
                    throw_solver::set(|s| s.hammer_strict = strict0);
                    return;
                }
                let mut pick: Option<(f64, i64, Arr)> = None;
                for (i, e) in &got {
                    let res = e.at(1).dict();
                    let c = if res.has("near_d") { res.at("near_d").f() + 0.2 * *i as f64 } else { 1e6 + *i as f64 };
                    if pick.as_ref().map_or(true, |p| c < p.0) {
                        pick = Some((c, *i, e.clone()));
                    }
                }
                let (_, i, e) = pick.unwrap();
                let alt = alts.at(i).dict();
                for (k, v) in alt.items() {
                    plan.set(k, v);
                }
                if self.bundle_force_(plan.clone(), &row, &e) {
                    plan.set("bundle_row", row.as_str());
                    plan.set("bundle_forced", true);
                    throw_solver::set(|s| s.hammer_strict = strict0);
                    return;
                }
            }
            *self.bs.redrawn.entry(row.clone()).or_default() += 1;
            tried.push(row.clone());
            drawn = self.bundle_draw_(h, &plan, &alts, &tried);
        }
    }

    fn bundle_float_(&mut self, plan: &Dict, alts: &Arr) -> bool {
        let Some(best) = plan.at("best").p() else { return false };
        let flat = plan.at("flat").s().to_string();
        let Some((_, at, why)) = self.float_plan_(best, plan.at("spot").v3(), &flat, plan.at("swinging").truthy()) else { return false };
        plan.set("spot", at);
        plan.set("place", Vec3::ZERO);
        plan.set("float_why", why);
        if alts.len() > 0 && alts.at(0).dict().at("best").p() == Some(best) {
            let a0 = alts.at(0).dict();
            a0.set("spot", at);
            a0.set("place", Vec3::ZERO);
        }
        true
    }

    fn bundle_force_(&mut self, plan: Dict, _row: &str, e: &Arr) -> bool {
        if self.ttb_solve_pick_(plan.clone(), e.clone(), plan.at("spot").v3()) {
            return true;
        }
        let from = plan.at("from").v3();
        let f = e.at(0).arr();
        let spot = e.at(3).v3();
        let dist = Vec3::new(spot.x as f64 - from.x as f64, 0.0, spot.z as f64 - from.z as f64).length();
        let ko = tb::opts_for(&tb::row(&f.at(0).s()), f.at(1).f(), &plan.at("flat").s(), dist);
        let mut kind = ko.at(0).s().to_string();
        let opts = ko.at(1).dict().duplicate(false);
        if opts.get("low", false).truthy() && (kind == "backhand" || kind == "forehand") {
            kind = format!("low_{}", kind);
        }
        let r = self.user_release_(from, spot, &kind, opts, true).unwrap();
        if !r.borrow().reachable {
            return false;
        }
        let (rkind, rio, rtouch) = {
            let b = r.borrow();
            (b.kind.clone(), b.inside_out, b.touch)
        };
        plan.set("r", r);
        plan.set("kind", rkind.as_str());
        plan.set("io", rio);
        plan.set("touch", rtouch);
        plan.set("ttb_pick", tb::family_key(&f));
        true
    }

    pub fn bundle_soften_(&mut self, r: Shared<Release>, plan: &Dict) -> Shared<Release> {
        let (kind, ft, floaty, to) = {
            let b = r.borrow();
            (b.kind.clone(), b.flight_time, b.floaty, b.arrival)
        };
        if ft >= crate::match_::defence::DM_LAG + realism::CATCH_PREP || floaty > 0.0 || !matches!(kind.as_str(), "backhand" | "forehand" | "low_backhand" | "low_forehand") {
            return r;
        }
        let pick = plan.get("ttb_pick", "").s().to_string();
        let mut it = pick.split('@');
        let (fid, fs) = (it.next().unwrap_or("").to_string(), it.next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0));
        let Some(h) = self.holder else { return r };
        let from = self.pl[h].pos;
        let to = Vec3::new(to.x as f64, 0.0, to.z as f64);
        let dist = Vec3::new(to.x as f64 - from.x as f64, 0.0, to.z as f64 - from.z as f64).length();
        let ko = tb::opts_for(&tb::row(&fid), fs, &plan.at("flat").s(), dist);
        let opts = ko.at(1).dict().duplicate(false);
        opts.set("floaty", realism::FLOAT_SHORT);
        opts.erase("more");
        let r2 = self.user_release_(from, to, &kind, opts, true).unwrap();
        if r2.borrow().reachable {
            self.bs.softened += 1;
            *self.rs.float_why.entry("short".into()).or_default() += 1;
            return r2;
        }
        r
    }

    pub fn bundle_thrown_(&mut self, brow: &str, plan: &Dict) {
        if !self.bundle_on() || !plan.get("bundle", false).truthy() {
            return;
        }
        let row = if brow.is_empty() {
            self.bs.fallback += 1;
            format!("(read: {})", plan.get("kind", "").s())
        } else {
            brow.to_string()
        };
        let trow = if brow.is_empty() {
            self.pending.as_ref().map_or(String::new(), |r| super::team_variety::row_of_release(&r.borrow()))
        } else {
            brow.to_string()
        };
        self.tv_note_(self.offence, &trow, true);
        if plan.get("bundle_forced", false).truthy() {
            self.bs.forced += 1;
            *self.bs.forced_by.entry(row.clone()).or_default() += 1;
        }
        if row == "floater" {
            let why = plan.get("float_why", "").s().to_string();
            *self.rs.float_why.entry(if why.is_empty() { "bundle row".to_string() } else { why }).or_default() += 1;
        }
        *self.bs.thrown.entry(row.clone()).or_default() += 1;
        self.bs.last = Some((self.windups, row));
        self.bundle_pick = None;
    }
}
