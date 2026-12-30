// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::jmath::basic::{clamp, max, min};
use racer_phys::jmath::expo::tanh;
use racer_sim::world::World;

pub fn ffb_level(f: f64) -> i16 { (clamp(f, -1.0, 1.0) * 32767.0).round_ties_even() as i16 }

#[derive(Clone, Debug)]
pub struct Config {
    pub damp: f64,
    pub arm: bool,
    pub arm_own: bool,
    pub ramp_s: f64,
    pub sign: f64,
    pub gain: f64,
    pub spring: f64,
    pub sq: f64,
    pub lp: f64,
    pub tref: f64,
    pub despike: f64,
    pub refmode: bool,
    pub maxnm: f64,
    pub spring_ir: f64,
    pub crashbody: bool,
    pub xply_torque: f64,
    pub xply_damping: f64,
    pub xply_latency: f64,
    pub xply_hz: f64,
    pub xply_fs: f64,
    pub classicio: bool,
    pub aid_keep: bool,
    pub aid_fade_s: f64,
    pub aid_hold: bool,
    pub sessreset: bool,
    pub julia_stale_first_step: bool,
}
impl Default for Config {
    fn default() -> Self {
        Config { damp: 0.25, arm: true, arm_own: true, ramp_s: 1.5, sign: -1.0, gain: 1.3, spring: 0.55, sq: 0.03, lp: 0.015, tref: 8.0,
            despike: 0.015, refmode: true, maxnm: 28.33, spring_ir: 0.0, crashbody: true, xply_torque: 200.0, xply_damping: 8.0,
            xply_latency: 0.085, xply_hz: 36.0, xply_fs: 32000.0 / 32767.0, classicio: false, aid_keep: false, aid_fade_s: 1.0,
            aid_hold: true, sessreset: true, julia_stale_first_step: false }
    }
}
impl Config {
    pub fn from_env() -> Config {
        let mut c = Config::default();
        let f = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(d);
        let on = |k: &str, d: bool| match std::env::var(k) { Ok(v) => v != "0", Err(_) => d };
        c.damp = f("JM_FFB_DAMP", c.damp); c.arm = on("JM_FFB_ARM", c.arm); c.arm_own = on("JM_FFB_ARM_OWN", c.arm_own);
        c.ramp_s = f("JM_FFB_RAMP_S", c.ramp_s).max(0.0); c.sign = f("JM_FFB_SIGN", c.sign); c.gain = f("JM_FFB_GAIN", c.gain);
        c.spring = f("JM_FFB_SPRING", c.spring); c.sq = f("JM_FFB_SQ", c.sq); c.lp = f("JM_FFB_LP", c.lp); c.tref = f("JM_FFB_TREF", c.tref);
        c.despike = f("JM_FFB_DESPIKE", c.despike); c.maxnm = f("JM_FFB_MAXNM", c.maxnm); c.spring_ir = f("JM_FFB_SPRING_IR", c.spring_ir);
        c.refmode = std::env::var("JM_FFB_MODE").map(|v| v != "legacy").unwrap_or(true);
        c.crashbody = on("JM_CRASHBODY", c.crashbody);
        c.xply_torque = f("JM_FFB_MAX_TORQUE", c.xply_torque); c.xply_damping = f("JM_FFB_DAMPING", c.xply_damping);
        c.xply_latency = f("JM_FFB_LATENCY", c.xply_latency);
        c.classicio = std::env::var("JM_FFB_CLASSICIO").map(|v| v == "1").unwrap_or(false);
        c.aid_keep = std::env::var("JM_FFB_AIDRIVE").map(|v| matches!(v.to_lowercase().as_str(), "on" | "1")).unwrap_or(false);
        c.aid_fade_s = f("JM_FFB_AIDRIVE_FADE_S", c.aid_fade_s).max(0.0); c.aid_hold = on("JM_FFB_AIDRIVE_HOLD", c.aid_hold);
        c.sessreset = on("JM_FFB_SESSRESET", c.sessreset);
        c
    }
}

#[derive(Clone, Debug, Default)]
pub struct FfbExtra {
    pub dt: f64,
    pub tau: f64,
    pub q: Option<[f64; 8]>,
    pub jolt: f64,
    pub pedals: (f64, f64),
    pub adrive: bool,
    pub steer_gain: f64,
}

pub fn jolt_decay(jolt: f64, dt: f64) -> f64 {
    jolt * racer_phys::jmath::expo::exp(-(if dt > 1e-4 { dt } else { 1.0 / 60.0 }) / 0.06)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FfbEffect {
    pub exit: u8,
    pub force: f64,
    pub level: i16,
    pub write: bool,
    pub play: bool,
}

#[derive(Clone)]
pub struct TrailFn(std::sync::Arc<dyn Fn(f64) -> f64 + Send + Sync>);
impl std::fmt::Debug for TrailFn { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("TrailFn") } }

#[derive(Clone, Debug)]
pub struct Fx {
    pub cfg: Config,
    pub fy_lp: f64,
    pub ffb_f: f64,
    pub sprev: f64,
    pub armed: bool,
    pub arm_t: f64,
    pub steer0: f64,
    pub held: f64,
    pub held_t: f64,
    pub aid_g: f64,
    pub aid_held: f64,
    pub xst: [f64; 4],
    pub xticked: bool,
    trail: Option<TrailFn>,
}

impl Fx {
    pub fn new(cfg: Config) -> Fx {
        Fx { cfg, fy_lp: 0.0, ffb_f: 0.0, sprev: 0.0, armed: false, arm_t: f64::NAN, steer0: f64::NAN, held: 0.0, held_t: 0.0,
             aid_g: 1.0, aid_held: 0.0, xst: [0.0; 4], xticked: false, trail: None }
    }
    pub fn new_session(&mut self) {
        if self.cfg.sessreset {
            self.armed = false; self.arm_t = f64::NAN; self.steer0 = f64::NAN; self.held = 0.0; self.xst = [0.0; 4];
        }
    }
    pub fn set_trail(&mut self, f: impl Fn(f64) -> f64 + Send + Sync + 'static) { self.trail = Some(TrailFn(std::sync::Arc::new(f))); }

    fn xffb_tick(&mut self, q: &[f64; 8], v: f64, dt: f64) -> f64 {
        let c = &self.cfg;
        let trail = self.trail.clone().expect("cross-ply law needs the trail table (Fx::set_trail)");
        let st = &mut self.xst;
        st[0] += dt;
        let mut n = 0;
        while st[0] >= 1.0 / c.xply_hz && n < 4 {
            st[0] -= 1.0 / c.xply_hz;
            n += 1;
            let wl = max(q[2], 0.01);
            let wr = max(q[3], 0.01);
            let alpha = (wl * q[0] + wr * q[1]) / (wl + wr);
            let mut m = (trail.0)(q[6]) * q[4] + (trail.0)(q[7]) * q[5];
            let rate = (alpha - st[1]) * c.xply_hz;
            st[1] = alpha;
            if alpha.abs() > 1e-5 {
                m *= (alpha + c.xply_latency * (1.0 - 20.0 / (v.abs() + 20.0) ) * rate) / alpha;
            }
            st[2] = 0.5 * (m - c.xply_damping * rate + st[2]);
            st[3] = clamp(st[2] / c.xply_torque, -1.0, 1.0) * c.xply_fs;
        }
        if n == 4 { st[0] = 0.0; }
        self.xticked = n > 0;
        st[3]
    }

    pub fn step(&mut self, w: &World, x: &FfbExtra) -> FfbEffect {
        let (dt, v, t) = (x.dt, w.you.v, w.session.t);
        let steer = w.input.steer;
        let cfg = self.cfg.clone();
        let mut tau_some = !x.tau.is_nan();
        let mut mz;
        {
            assert!(tau_some || x.q.is_some(), "the hand-drawn legacy law (no column torque) is not ported");
            let fy = if tau_some { -x.tau / cfg.tref } else { 0.0 };
            self.fy_lp += (fy - self.fy_lp) * clamp(dt / cfg.despike, 0.0, 1.0);
            let fy = self.fy_lp * self.fy_lp * self.fy_lp / (self.fy_lp * self.fy_lp + cfg.sq * cfg.sq);
            mz = fy * 1.0;
        }
        let wrecked_like = cfg.crashbody && (w.wrecked || w.airborne);
        if wrecked_like { mz = 0.0; tau_some = false; }
        let spd = clamp(v / 2.5, 0.0, 1.0);
        let sn = clamp(if x.steer_gain > 0.0 { steer / x.steer_gain } else { steer }, -1.0, 1.0);
        let mut spr = cfg.spring * sn;
        let srate = if dt > 0.0 { (sn - self.sprev) / dt } else { 0.0 };
        self.sprev = sn;
        let damp = cfg.damp * (1.0 - spd) * clamp(srate, -4.0, 4.0);
        spr += damp;
        let xlvl = match &x.q { Some(q) => self.xffb_tick(q, v, dt), None => 0.0 };
        let target = if x.q.is_some() {
            clamp((if wrecked_like { 0.0 } else { xlvl * spd }) + cfg.sign * damp, -1.0, 1.0)
        } else if cfg.refmode && tau_some {
            clamp(cfg.sign * (mz * spd * cfg.tref / cfg.maxnm) + cfg.sign * cfg.spring_ir * sn + cfg.sign * damp, -1.0, 1.0)
        } else {
            tanh(cfg.sign * (cfg.gain * mz * spd + spr))
        };
        if x.q.is_none() {
            self.ffb_f += (target - self.ffb_f) * clamp(dt / cfg.lp, 0.0, 1.0);
        } else {
            self.ffb_f = target;
        }
        let mut f_out = clamp(self.ffb_f * (1.0 - min(x.jolt.abs(), 1.0)) + x.jolt, -1.0, 1.0);
        let want = if x.adrive && !cfg.aid_keep { 0.0 } else { 1.0 };
        let step_ = if cfg.aid_fade_s > 0.0 { dt / cfg.aid_fade_s } else { 1.0 };
        self.aid_g = if want > self.aid_g { min(want, self.aid_g + step_) } else { max(want, self.aid_g - step_) };
        let aid = self.aid_g;
        let classic = x.q.is_some();
        let eff = |s: &Fx, exit: u8, force: f64| -> FfbEffect {
            let gated = cfg.classicio && classic;
            let write = !gated || s.xticked;
            FfbEffect { exit, force, level: ffb_level(force), write, play: gated && s.xticked }
        };
        if cfg.arm && !self.armed && x.adrive && !cfg.aid_keep {
            self.ffb_f = 0.0;
            return eff(self, 1, 0.0);
        }
        if cfg.arm && !self.armed {
            if self.steer0.is_nan() { self.steer0 = steer; }
            let (pt, pb) = if cfg.arm_own { x.pedals } else { (w.input.throttle, w.input.brake) };
            if (steer - self.steer0).abs() > 0.03 || pt > 0.1 || pb > 0.1 {
                self.armed = true;
                self.arm_t = t;
            } else {
                if f_out.abs() > self.held { self.held = f_out.abs(); self.held_t = t; }
                self.ffb_f = 0.0;
                return eff(self, 2, 0.0);
            }
        }
        if cfg.ramp_s > 0.0 && self.arm_t.is_finite() {
            f_out *= clamp((t - self.arm_t) / cfg.ramp_s, 0.0, 1.0);
        }
        if x.adrive && !cfg.aid_keep && cfg.aid_hold {
            f_out = self.aid_held;
        } else {
            self.aid_held = f_out;
        }
        f_out *= aid;
        eff(self, 3, f_out)
    }
}
