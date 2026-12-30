// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::contact::{car_contact_impulse, contact_d};
use racer_sim::world::World;

use crate::hud::Hud;

pub const BLUE: u8 = 1; pub const YELLOW: u8 = 2; pub const MEATBALL: u8 = 3; pub const BLACK: u8 = 4; pub const WHITE: u8 = 5; pub const CHEQUER: u8 = 6;
const BOARD: u8 = 7;
const WRECK_CLEAR: f64 = 5.0; const YELLOW_AFTER: f64 = 2.0; const INC_YELLOW: f64 = 6.0; const BAND_SECS: f64 = 6.0;

fn ex(w: &World, k: &str) -> Option<f64> { w.extra.iter().find(|(n, _)| n == k).map(|e| e.1) }
fn jmod(a: f64, m: f64) -> f64 { a - m * (a / m).floor() }

#[derive(Clone, Debug)]
pub struct FlagTracker {
    yellow: (f64, f64), inc_last: f64, player_yellowed: bool,
    blue_until: f64,
    band: (u8, f64), band_laps: i64,
    meatball_until: f64, test_fired: bool,
    prev_theta: Option<(f64, f64)>,
    pub log: Vec<(f64, String)>,
}
impl Default for FlagTracker {
    fn default() -> Self {
        FlagTracker { yellow: (f64::NEG_INFINITY, f64::NEG_INFINITY), inc_last: f64::NEG_INFINITY, player_yellowed: false, blue_until: f64::NEG_INFINITY,
            band: (0, -1e9), band_laps: -1, meatball_until: f64::NEG_INFINITY, test_fired: false, prev_theta: None, log: Vec::new() }
    }
}

impl FlagTracker {
    pub fn new() -> Self { Self::default() }
    fn yellow_on(&self, t: f64) -> bool { self.yellow.0 <= t && t < self.yellow.1 }
    fn yellow_start(&mut self, t: f64, secs: f64) { let (t0, t1) = self.yellow; self.yellow = (if t1 > t { t0 } else { t }, t1.max(t + secs)); }
    fn incident(&mut self, t: f64, what: String) {
        if self.yellow_on(t) && t - self.inc_last < 2.0 { self.yellow.1 = self.yellow.1.max(t + INC_YELLOW); } else { self.yellow_start(t, INC_YELLOW); }
        self.inc_last = t; self.log.push((t, what));
    }

    pub fn feed(&mut self, w: &World, estimate_meatball: bool) {
        let t = w.you.t;
        let me = &w.you;
        if !self.test_fired {
            static HOOK: std::sync::OnceLock<Option<(f64, u8)>> = std::sync::OnceLock::new();
            let h = HOOK.get_or_init(|| std::env::var("RV_FLAG_AT").ok().and_then(|v| { let (a, b) = v.split_once(':')?; Some((a.parse().ok()?, match b { "flag" => WHITE, "finish" => CHEQUER, "board" => BOARD, _ => return None })) }));
            if let Some((ht, kind)) = h { if t >= *ht { self.test_fired = true; self.band = (*kind, t); } }
        }
        let field = ex(w, "rc.cfg.nai").map_or(!w.ai.is_empty(), |n| n > 0.0);
        if w.wrecked && !self.player_yellowed && (field || w.view.pad) { self.player_yellowed = true; self.yellow_start(t, WRECK_CLEAR + YELLOW_AFTER); self.log.push((t, "your car wrecked".into())); }
        if !w.wrecked { self.player_yellowed = false; }
        let dt = 1.0 / 60.0;
        let yaw_rate = match self.prev_theta { Some((pt, th0)) if t > pt => { let mut d = me.theta - th0; while d > std::f64::consts::PI { d -= std::f64::consts::TAU; } while d < -std::f64::consts::PI { d += std::f64::consts::TAU; } d / (t - pt).max(dt * 0.5) } _ => 0.0 };
        self.prev_theta = Some((t, me.theta));
        let (pvx, pvz) = (me.v * me.theta.cos(), me.v * me.theta.sin());
        let live = ex(w, "rc.cfg.is_race").map_or(false, |v| v != 0.0) && w.session.go;
        for (k, q) in w.poses.iter().enumerate() {
            if !live { break; }
            let (dx, dz) = (q.x - me.x, q.z - me.z); let d = dx.hypot(dz);
            if d < 1e-3 || d > 3.8 + 0.8 { continue; }
            let av = w.ai.get(k).map_or(0.0, |a| a.v);
            let (avx, avz) = (av * q.yaw.cos(), av * q.yaw.sin());
            let Some(imp) = car_contact_impulse(me.x, me.z, me.theta, pvx, pvz, yaw_rate, q.x, q.z, avx, avz, q.yaw, 0.0, false) else { continue };
            if imp[0].hypot(imp[1]) > 1.5 {
                self.incident(t, format!("you and AI {} touched", k + 1));
                if estimate_meatball { self.meatball_until = t + 8.0; }
            }
        }
        if live {
            for a in 0..w.poses.len() {
                for b in a + 1..w.poses.len() {
                    let (pa, pb) = (&w.poses[a], &w.poses[b]);
                    let (dx, dz) = (pb.x - pa.x, pb.z - pa.z); let dd = dx.hypot(dz);
                    if dd < 1e-3 || dd > 6.0 || dd > contact_d(dx, dz, dd, pa.yaw, pb.yaw) { continue; }
                    let (va, vb) = (w.ai.get(a).map_or(0.0, |c| c.v), w.ai.get(b).map_or(0.0, |c| c.v));
                    let (nx, nz) = (dx / dd, dz / dd);
                    let vrel = (va * pa.yaw.cos() - vb * pb.yaw.cos()) * nx + (va * pa.yaw.sin() - vb * pb.yaw.sin()) * nz;
                    if vrel > 5.0 { self.incident(t, format!("AI {} and AI {} touched", a + 1, b + 1)); }
                }
            }
        }
        if self.yellow.1.is_finite() && t >= self.yellow.1 { self.yellow = (f64::NEG_INFINITY, f64::NEG_INFINITY); }

        if me.v > 15.0 {
            let (lt, ct) = (ex(w, "rc.cfg.ail_total").unwrap_or(0.0), ex(w, "rc.cfg.cl_total").unwrap_or(0.0));
            let ps = ex(w, "rc.in.ps").unwrap_or(me.lapdist);
            if lt > 1.0 && ct > 1.0 {
                let pp = jmod(ps, ct) * lt / ct;
                let mut hit = false; let mut bd = f64::INFINITY;
                for (k, a) in w.ai.iter().enumerate() {
                    if ex(w, &format!("decc{}.gone", k + 1)).map_or(false, |v| v != 0.0) || ex(w, &format!("decc{}.inpit", k + 1)).map_or(false, |v| v != 0.0) { continue; }
                    let gap = jmod(jmod(a.s, lt) - pp, lt);
                    if !(4.0 < gap && gap < 200.0) { continue; }
                    let cl = me.v - a.v;
                    if ((cl > 8.0 && gap / cl < 5.0) || a.v < 0.6 * me.v) && gap < bd { bd = gap; hit = true; }
                }
                if hit { self.blue_until = t + 2.0; }
            }
        }

        let (laps_r, laps) = (ex(w, "rc.cfg.laps_r").map_or(0, |v| v as i64), me.laps);
        if self.band_laps < 0 || !w.session.go { self.band_laps = laps; }
        else if laps > self.band_laps {
            self.band_laps = laps;
            if ex(w, "rc.cfg.is_race").map_or(false, |v| v != 0.0) {
                let nxt = laps + 1;
                if laps == laps_r { self.band = (CHEQUER, t); }
                else if !w.session.done { if nxt == laps_r { self.band = (WHITE, t); } else if nxt < laps_r { self.band = (BOARD, t); } }
            }
        }
    }

    pub fn cloth(&self, t: f64, black: bool, meatball: bool) -> u8 {
        let (what, t0) = self.band;
        let secs = if what == CHEQUER { BAND_SECS.max(10.0) } else { BAND_SECS };
        if (what == WHITE || what == CHEQUER) && 0.0 <= t - t0 && t - t0 <= secs { return what; }
        if black { return BLACK; }
        if meatball { return MEATBALL; }
        if self.yellow_on(t) { return YELLOW; }
        if t <= self.blue_until { return BLUE; }
        0
    }

    pub fn apply(&self, w: &World, hud: &mut Hud, estimate_meatball: bool) {
        let t = w.you.t;
        let black = w.bf_due.get(&0).is_some_and(|d| *d > 0.0);
        let meat = if estimate_meatball { t < self.meatball_until } else { hud.meatball };
        hud.meatball = meat;
        hud.flag = self.cloth(t, black, meat);
        hud.board = self.band.0 == BOARD && 0.0 <= t - self.band.1 && t - self.band.1 <= BAND_SECS;
        hud.countdown = ex(w, "rc.cd_left").filter(|v| *v >= 0.0);
        hud.start_prompt = ex(w, "rc.start_prompt").filter(|v| *v >= 0.0);
    }
}
