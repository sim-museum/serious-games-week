// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::{Arc, Mutex};

pub const CONSTANT: u32 = 1 << 0;
pub const SINE: u32 = 1 << 1;
pub const LEFTRIGHT: u32 = 1 << 2;
pub const TRIANGLE: u32 = 1 << 3;
pub const SAWTOOTHUP: u32 = 1 << 4;
pub const SAWTOOTHDOWN: u32 = 1 << 5;
pub const RAMP: u32 = 1 << 6;
pub const SPRING: u32 = 1 << 7;
pub const DAMPER: u32 = 1 << 8;
pub const INERTIA: u32 = 1 << 9;
pub const FRICTION: u32 = 1 << 10;
pub const CUSTOM: u32 = 1 << 11;
pub const GAIN: u32 = 1 << 12;
pub const AUTOCENTER: u32 = 1 << 13;
pub const STATUS: u32 = 1 << 14;
pub const PAUSE: u32 = 1 << 15;
pub const INFINITY: u32 = u32::MAX;
pub const DIR_CARTESIAN: u8 = 1;

pub const NAMES: [(u32, &str); 16] = [
    (CONSTANT, "constant force"), (SINE, "sine"), (LEFTRIGHT, "rumble (left/right motors)"), (TRIANGLE, "triangle"),
    (SAWTOOTHUP, "sawtooth up"), (SAWTOOTHDOWN, "sawtooth down"), (RAMP, "ramp"), (SPRING, "spring"), (DAMPER, "damper"),
    (INERTIA, "inertia"), (FRICTION, "friction"), (CUSTOM, "custom"), (GAIN, "overall strength (gain)"),
    (AUTOCENTER, "autocentre on/off"), (STATUS, "effect status"), (PAUSE, "pause"),
];

pub const RAMP_MS: u64 = 500;
pub const STALE_MS: u64 = 500;
pub const REZERO_MS: u64 = 250;
pub const LIMIT: i16 = 32767;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    Spring,
    Damper,
    Inertia,
    Friction,
}
impl Cond {
    pub fn bit(self) -> u32 {
        match self {
            Cond::Spring => SPRING,
            Cond::Damper => DAMPER,
            Cond::Inertia => INERTIA,
            Cond::Friction => FRICTION,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spec {
    Constant { level: i16 },
    Condition { kind: Cond, coeff: i16, sat: u16 },
    Sine { period_ms: u16, magnitude: i16, length_ms: u32 },
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct EffectBuf(pub [u8; 128]);

fn put16(b: &mut [u8], o: usize, v: u16) {
    b[o..o + 2].copy_from_slice(&v.to_le_bytes());
}
fn put32(b: &mut [u8], o: usize, v: u32) {
    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

impl Spec {
    pub fn bit(&self) -> u32 {
        match self {
            Spec::Constant { .. } => CONSTANT,
            Spec::Condition { kind, .. } => kind.bit(),
            Spec::Sine { .. } => SINE,
        }
    }
    pub fn bytes(&self) -> EffectBuf {
        let mut e = EffectBuf([0; 128]);
        let b = &mut e.0;
        put16(b, 0, self.bit() as u16);
        b[4] = DIR_CARTESIAN;
        put32(b, 8, 1);
        match *self {
            Spec::Constant { level } => {
                put32(b, 20, INFINITY);
                put16(b, 30, clamp_level(level as i32) as u16);
            }
            Spec::Condition { coeff, sat, .. } => {
                put32(b, 20, INFINITY);
                let c = clamp_level(coeff as i32) as u16;
                for a in 0..3 {
                    put16(b, 30 + 2 * a, sat);
                    put16(b, 36 + 2 * a, sat);
                    put16(b, 42 + 2 * a, c);
                    put16(b, 48 + 2 * a, c);
                }
            }
            Spec::Sine { period_ms, magnitude, length_ms } => {
                put32(b, 20, length_ms);
                put16(b, 30, period_ms.max(1));
                put16(b, 32, clamp_level(magnitude as i32) as u16);
            }
        }
        e
    }
}

pub fn clamp_level(v: i32) -> i16 {
    v.clamp(-(LIMIT as i32), LIMIT as i32) as i16
}

#[derive(Clone, Debug, Default)]
pub struct Guard {
    ramp_t0: Option<u64>,
    zero_t0: Option<u64>,
    pub sent: i16,
}
impl Guard {
    pub fn restart(&mut self) {
        self.ramp_t0 = None;
        self.zero_t0 = None;
        self.sent = 0;
    }
    pub fn out(&mut self, target: i16, stamp: u64, now: u64) -> i16 {
        if now.saturating_sub(stamp) > STALE_MS {
            self.ramp_t0 = None;
            return 0;
        }
        let target = clamp_level(target as i32);
        if target == 0 {
            let z = *self.zero_t0.get_or_insert(now);
            if now.saturating_sub(z) >= REZERO_MS { self.ramp_t0 = None; }
            return 0;
        }
        self.zero_t0 = None;
        let t0 = *self.ramp_t0.get_or_insert(now);
        let k = (now.saturating_sub(t0) as f64 / RAMP_MS as f64).clamp(0.0, 1.0);
        clamp_level((target as f64 * k).round() as i32)
    }
    pub fn worth(&self, out: i16) -> bool {
        out != self.sent && (out == 0 || (out as i32 - self.sent as i32).abs() >= 32)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FfWant {
    pub level: i16,
    pub stamp: u64,
    pub constant_on: bool,
    pub conds: Vec<(u16, Cond, i16, u16, bool)>,
    pub gain: Option<u8>,
    pub autocenter: Option<u8>,
    pub sine: Option<(u16, i16, u32)>,
}
impl Default for FfWant {
    fn default() -> Self {
        FfWant { level: 0, stamp: 0, constant_on: false, conds: vec![], gain: None, autocenter: None, sine: None }
    }
}

pub fn now_ms() -> u64 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

pub fn secs(ms: u64) -> String {
    format!("{:.1} s", ms as f64 / 1000.0)
}

pub fn wait_words(ms: u64) -> String {
    if ms < 1000 { format!("{ms} ms") } else { secs(ms) }
}

pub const EVENTS_KEPT: usize = 200;
pub const ERRORS_KEPT: usize = 20;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FfStatus {
    pub driving: String,
    pub supported: u32,
    pub binds: u32,
    pub errors: Vec<String>,
    pub error_count: u64,
    pub last_error: String,
    pub max_sent: i16,
    pub updates: u64,
    pub level_now: i16,
    pub recoveries: u32,
    pub restarts: u32,
    pub effect: String,
    pub off_ms: u64,
    pub note: String,
    pub events: Vec<String>,
    pub event_count: u64,
}
impl FfStatus {
    pub fn event(&mut self, now: u64, what: &str) {
        self.events.push(format!("{}: {what}", secs(now)));
        if self.events.len() > EVENTS_KEPT { self.events.remove(0); }
        self.event_count += 1;
        self.note = what.to_string();
    }
    pub fn error(&mut self, now: u64, what: &str) {
        self.last_error = format!("{}: {what}", secs(now));
        self.errors.push(self.last_error.clone());
        if self.errors.len() > ERRORS_KEPT { self.errors.remove(0); }
        self.error_count += 1;
        self.event(now, &format!("error: {what}"));
    }
    pub fn events_since(&self, seen: u64) -> &[String] {
        let new = self.event_count.saturating_sub(seen).min(self.events.len() as u64) as usize;
        &self.events[self.events.len() - new..]
    }
    pub fn diag(&self, now: u64) -> String {
        format!("{}: {}; {} level updates, level now {}, effect {}, watchdog restarts {}, recoveries {}, taken {} time{}, errors {}{}, force wanted but off {}",
            secs(now), if self.driving.is_empty() { "no wheel driven" } else { "driving" }, self.updates, self.level_now,
            if self.effect.is_empty() { "-" } else { &self.effect }, self.restarts, self.recoveries, self.binds, if self.binds == 1 { "" } else { "s" },
            self.error_count, if self.last_error.is_empty() { String::new() } else { format!(" (last {})", self.last_error) }, secs(self.off_ms))
    }
}

#[derive(Default)]
pub struct FfShared {
    pub want: Mutex<FfWant>,
    pub status: Mutex<FfStatus>,
}

pub trait FfPort {
    fn set_level(&mut self, level: i16);
    fn constant_on(&mut self, on: bool);
    fn set_condition(&mut self, id: u16, kind: Cond, coeff: i16, sat: u16);
    fn condition_on(&mut self, id: u16, on: bool);
    fn remove_condition(&mut self, id: u16);
    fn set_gain(&mut self, pct: u8);
    fn set_autocenter(&mut self, pct: u8);
    fn close(&mut self);
}

pub trait HapticDev {
    fn supported(&self) -> u32;
    fn new_effect(&mut self, e: &Spec) -> Result<i32, String>;
    fn update(&mut self, id: i32, e: &Spec) -> Result<(), String>;
    fn run(&mut self, id: i32) -> Result<(), String>;
    fn stop(&mut self, id: i32);
    fn destroy(&mut self, id: i32);
    fn set_gain(&mut self, pct: u8) -> Result<(), String>;
    fn set_autocenter(&mut self, pct: u8) -> Result<(), String>;
    fn status(&mut self, id: i32) -> Result<bool, String>;
    fn stop_all(&mut self);
    fn close(&mut self);
}

pub const MIN_UPDATE_MS: u64 = 15;
pub const KEEPALIVE_MS: u64 = 1000;
pub const WATCHDOG_MS: u64 = 500;
pub const RERUN_MS: u64 = 2000;
pub const RECOVER_MS: u64 = 250;
pub const RECOVER_MAX_MS: u64 = 2000;
pub const STRIKES: u32 = 3;
pub const CALM_MS: u64 = 10_000;

pub struct FfEngine<D: HapticDev> {
    pub dev: D,
    constant: Option<i32>,
    playing: bool,
    conds: Vec<(u16, i32, Cond, i16, u16, bool)>,
    gain: Option<u8>,
    autocenter: Option<u8>,
    touched_gain: bool,
    touched_autocenter: bool,
    pub guard: Guard,
    sine: Option<i32>,
    last_update: u64,
    last_watch: u64,
    status_broken: bool,
    down_until: Option<u64>,
    strikes: u32,
    last_error_t: u64,
}

impl<D: HapticDev> FfEngine<D> {
    pub fn new(mut dev: D) -> Result<FfEngine<D>, (D, String)> {
        if dev.supported() & CONSTANT == 0 {
            return Err((dev, NO_CONSTANT.into()));
        }
        match dev.new_effect(&Spec::Constant { level: 0 }) {
            Ok(id) => Ok(FfEngine { dev, constant: Some(id), playing: false, conds: vec![], gain: None, autocenter: None, touched_gain: false,
                touched_autocenter: false, guard: Guard::default(), sine: None, last_update: 0, last_watch: 0, status_broken: false,
                down_until: None, strikes: 0, last_error_t: 0 }),
            Err(e) => {
                dev.stop_all();
                Err((dev, format!("the constant force was refused: {e}")))
            }
        }
    }

    pub fn is_down(&self) -> bool {
        self.down_until.is_some()
    }

    pub fn step(&mut self, w: &mut FfWant, now: u64, st: &mut FfStatus) -> Result<(), String> {
        if self.strikes > 0 && now.saturating_sub(self.last_error_t) >= CALM_MS { self.strikes = 0; }
        if let Some(t) = self.down_until {
            if now < t { st.level_now = 0; return Ok(()); }
            if let Err(e) = self.rebuild() {
                st.error(now, &format!("the effects could not be made again: {e}"));
                self.dev.stop_all();
                return Err(e);
            }
            self.down_until = None;
            st.recoveries += 1;
            st.event(now, "the effects were made again: the force is back (ramping in)");
        }
        match self.step_inner(w, now, st) {
            Ok(()) => {
                st.level_now = if self.playing { self.guard.sent } else { 0 };
                Ok(())
            }
            Err(e) => {
                self.dev.stop_all();
                st.level_now = 0;
                st.error(now, &e);
                self.strikes += 1;
                self.last_error_t = now;
                if self.strikes > STRIKES {
                    return Err(e);
                }
                let wait = (RECOVER_MS << (self.strikes - 1).min(8)).min(RECOVER_MAX_MS);
                self.down_until = Some(now + wait);
                st.event(now, &format!("every effect stopped; made again in {}", wait_words(wait)));
                Ok(())
            }
        }
    }

    fn rebuild(&mut self) -> Result<(), String> {
        for c in std::mem::take(&mut self.conds) { self.dev.destroy(c.1); }
        if let Some(s) = self.sine.take() { self.dev.destroy(s); }
        if let Some(id) = self.constant.take() { self.dev.destroy(id); }
        self.playing = false;
        self.gain = None;
        self.autocenter = None;
        self.guard.restart();
        self.last_update = 0;
        self.constant = Some(self.dev.new_effect(&Spec::Constant { level: 0 }).map_err(|e| format!("constant force: {e}"))?);
        Ok(())
    }

    fn step_inner(&mut self, w: &mut FfWant, now: u64, st: &mut FfStatus) -> Result<(), String> {
        let sup = self.dev.supported();
        if w.gain != self.gain {
            if let Some(g) = w.gain.filter(|_| sup & GAIN != 0) {
                self.dev.set_gain(g.min(100)).map_err(|e| format!("gain: {e}"))?;
                self.touched_gain = true;
            }
            self.gain = w.gain;
        }
        if w.autocenter != self.autocenter {
            if let Some(a) = w.autocenter.filter(|_| sup & AUTOCENTER != 0) {
                self.dev.set_autocenter(a.min(100)).map_err(|e| format!("autocentre: {e}"))?;
                self.touched_autocenter = true;
            }
            self.autocenter = w.autocenter;
        }
        let id = self.constant.ok_or("no constant force")?;
        let out = if w.constant_on { self.guard.out(w.level, w.stamp, now) } else { 0 };
        let since = now.saturating_sub(self.last_update);
        let change = self.guard.worth(out) && (since >= MIN_UPDATE_MS || self.last_update == 0);
        let keepalive = self.playing && w.constant_on && since >= KEEPALIVE_MS;
        if change || keepalive {
            self.dev.update(id, &Spec::Constant { level: out }).map_err(|e| format!("constant force update to {out}: {e}"))?;
            self.guard.sent = out;
            self.last_update = now;
            st.updates += 1;
            st.max_sent = st.max_sent.max(out.saturating_abs());
        }
        if w.constant_on != self.playing {
            if w.constant_on {
                self.dev.run(id).map_err(|e| format!("constant force start: {e}"))?;
                self.last_watch = now;
            } else {
                self.dev.stop(id);
                self.guard.restart();
            }
            self.playing = w.constant_on;
        }
        if self.playing {
            let by_status = sup & STATUS != 0 && !self.status_broken;
            let due = now.saturating_sub(self.last_watch) >= if by_status { WATCHDOG_MS } else { RERUN_MS };
            if due {
                self.last_watch = now;
                let stopped = if by_status {
                    match self.dev.status(id) {
                        Ok(p) => { st.effect = if p { "playing" } else { "stopped" }.into(); !p }
                        Err(e) => {
                            self.status_broken = true;
                            st.effect = "not known".into();
                            st.event(now, &format!("the wheel cannot say whether the force plays ({e}): it is started again every {}", secs(RERUN_MS)));
                            false
                        }
                    }
                } else {
                    st.effect = "not known".into();
                    true
                };
                if stopped {
                    self.dev.run(id).map_err(|e| format!("constant force restart: {e}"))?;
                    self.dev.update(id, &Spec::Constant { level: self.guard.sent }).map_err(|e| format!("constant force update to {}: {e}", self.guard.sent))?;
                    self.last_update = now;
                    for c in self.conds.iter().filter(|c| c.5) { self.dev.run(c.1).map_err(|e| format!("condition restart: {e}"))?; }
                    if by_status {
                        st.restarts += 1;
                        st.effect = "playing".into();
                        st.event(now, "the wheel had stopped the force on its own: started again");
                    }
                }
            }
        }
        let mut k = 0;
        while k < self.conds.len() {
            if !w.conds.iter().any(|c| c.0 == self.conds[k].0) {
                let c = self.conds.remove(k);
                self.dev.stop(c.1);
                self.dev.destroy(c.1);
            } else {
                k += 1;
            }
        }
        for &(gid, kind, coeff, sat, on) in &w.conds {
            if sup & kind.bit() == 0 {
                continue;
            }
            let coeff = clamp_level(coeff as i32);
            let spec = Spec::Condition { kind, coeff, sat };
            let i = match self.conds.iter().position(|c| c.0 == gid) {
                Some(i) => {
                    let c = &mut self.conds[i];
                    if (c.2, c.3, c.4) != (kind, coeff, sat) {
                        self.dev.update(c.1, &spec).map_err(|e| format!("condition update: {e}"))?;
                        (c.2, c.3, c.4) = (kind, coeff, sat);
                    }
                    i
                }
                None => {
                    let sid = self.dev.new_effect(&spec).map_err(|e| format!("condition effect: {e}"))?;
                    self.conds.push((gid, sid, kind, coeff, sat, false));
                    self.conds.len() - 1
                }
            };
            let c = &mut self.conds[i];
            if c.5 != on {
                if on { self.dev.run(c.1).map_err(|e| format!("condition start: {e}"))?; } else { self.dev.stop(c.1); }
                c.5 = on;
            }
        }
        if let Some((period_ms, magnitude, length_ms)) = w.sine.take() {
            if sup & SINE != 0 {
                if let Some(s) = self.sine.take() { self.dev.destroy(s); }
                let s = self.dev.new_effect(&Spec::Sine { period_ms, magnitude, length_ms: length_ms.min(3000) }).map_err(|e| format!("sine: {e}"))?;
                self.dev.run(s).map_err(|e| format!("sine start: {e}"))?;
                self.sine = Some(s);
            }
        }
        Ok(())
    }

    pub fn close(mut self) -> D {
        self.dev.stop_all();
        for c in std::mem::take(&mut self.conds) { self.dev.destroy(c.1); }
        if let Some(s) = self.sine.take() { self.dev.destroy(s); }
        if let Some(id) = self.constant.take() { self.dev.destroy(id); }
        let sup = self.dev.supported();
        if self.touched_autocenter && sup & AUTOCENTER != 0 { let _ = self.dev.set_autocenter(100); }
        if self.touched_gain && sup & GAIN != 0 { let _ = self.dev.set_gain(100); }
        self.dev.close();
        self.dev
    }
}

pub const NO_CONSTANT: &str = "the device has no constant force";

#[derive(Clone, Debug, Default)]
pub struct Backoff {
    pub next: u64,
    pub fails: u32,
}
impl Backoff {
    pub const STEPS_MS: [u64; 4] = [500, 1000, 2000, 2000];
    pub const LAST_MS: u64 = 5000;
    pub fn due(&self, now: u64) -> bool {
        now >= self.next
    }
    pub fn failed(&mut self, now: u64) -> u64 {
        let wait = Self::STEPS_MS.get(self.fails as usize).copied().unwrap_or(Self::LAST_MS);
        self.fails += 1;
        self.next = now + wait;
        wait
    }
    pub fn later(&mut self, now: u64, ms: u64) {
        self.next = now + ms;
    }
}

pub struct FfSlot<D: HapticDev> {
    pub engine: Option<FfEngine<D>>,
    pub back: Backoff,
    pub dead: bool,
    last_pass: Option<u64>,
    taken_at: u64,
}
impl<D: HapticDev> Default for FfSlot<D> {
    fn default() -> Self {
        FfSlot { engine: None, back: Backoff::default(), dead: false, last_pass: None, taken_at: 0 }
    }
}
impl<D: HapticDev> FfSlot<D> {
    pub fn wants_device(&self, now: u64) -> bool {
        !self.dead && self.engine.is_none() && self.back.due(now)
    }
    pub fn take(&mut self, dev: D, now: u64, label: &str, st: &mut FfStatus) -> Result<(), (D, String, bool)> {
        match FfEngine::new(dev) {
            Ok(e) => {
                self.engine = Some(e);
                self.taken_at = now;
                st.driving = label.to_string();
                st.supported = self.engine.as_ref().map(|e| e.dev.supported()).unwrap_or(0);
                st.binds += 1;
                st.event(now, &format!("driving {label}"));
                Ok(())
            }
            Err((d, why)) => {
                let never = why == NO_CONSTANT;
                if !never {
                    let wait = self.back.failed(now);
                    st.error(now, &format!("{label} not taken: {why}; tried again in {}", wait_words(wait)));
                }
                Err((d, why, never))
            }
        }
    }
    pub fn account(&mut self, now: u64, w: &FfWant, st: &mut FfStatus) {
        if let Some(t) = self.last_pass {
            let off = self.engine.as_ref().is_none_or(|e| e.is_down());
            if off && w.constant_on && now.saturating_sub(w.stamp) <= STALE_MS { st.off_ms += now.saturating_sub(t); }
        }
        self.last_pass = Some(now);
    }
    pub fn pass(&mut self, w: &mut FfWant, now: u64, st: &mut FfStatus) -> Option<String> {
        let eng = self.engine.as_mut()?;
        if self.back.fails > 0 && now.saturating_sub(self.taken_at) >= CALM_MS && !eng.is_down() { self.back.fails = 0; }
        match eng.step(w, now, st) {
            Ok(()) => None,
            Err(e) => {
                if let Some(e) = self.engine.take() { e.close(); }
                st.driving.clear();
                st.level_now = 0;
                let wait = self.back.failed(now);
                st.event(now, &format!("the wheel was let go after errors in a row; opened again in {}", wait_words(wait)));
                Some(e)
            }
        }
    }
    pub fn release(&mut self, now: u64, why: &str, st: &mut FfStatus) {
        if let Some(e) = self.engine.take() {
            e.close();
            st.driving.clear();
            st.level_now = 0;
            st.event(now, why);
        }
        self.back.later(now, 500);
    }
    pub fn close_for_good(&mut self) {
        if let Some(e) = self.engine.take() { e.close(); }
        self.dead = true;
    }
}

pub struct FfWheel {
    pub shared: Arc<FfShared>,
    closer: Option<Box<dyn FnOnce() + Send>>,
}

impl FfWheel {
    pub fn new(shared: Arc<FfShared>, closer: Box<dyn FnOnce() + Send>) -> FfWheel {
        FfWheel { shared, closer: Some(closer) }
    }
    fn with(&self, f: impl FnOnce(&mut FfWant)) {
        if let Ok(mut w) = self.shared.want.lock() { f(&mut w); }
    }
    pub fn status(&self) -> FfStatus {
        self.shared.status.lock().map(|s| s.clone()).unwrap_or_default()
    }
    pub fn sine(&mut self, period_ms: u16, magnitude: i16, length_ms: u32) {
        self.with(|w| w.sine = Some((period_ms, magnitude, length_ms)));
    }
}

impl FfPort for FfWheel {
    fn set_level(&mut self, level: i16) {
        self.with(|w| { w.level = clamp_level(level as i32); w.stamp = now_ms(); });
    }
    fn constant_on(&mut self, on: bool) {
        self.with(|w| { w.constant_on = on; w.stamp = now_ms(); });
    }
    fn set_condition(&mut self, id: u16, kind: Cond, coeff: i16, sat: u16) {
        self.with(|w| match w.conds.iter_mut().find(|c| c.0 == id) {
            Some(c) => { c.1 = kind; c.2 = coeff; c.3 = sat; }
            None => w.conds.push((id, kind, coeff, sat, false)),
        });
    }
    fn condition_on(&mut self, id: u16, on: bool) {
        self.with(|w| if let Some(c) = w.conds.iter_mut().find(|c| c.0 == id) { c.4 = on; });
    }
    fn remove_condition(&mut self, id: u16) {
        self.with(|w| w.conds.retain(|c| c.0 != id));
    }
    fn set_gain(&mut self, pct: u8) {
        self.with(|w| w.gain = Some(pct.min(100)));
    }
    fn set_autocenter(&mut self, pct: u8) {
        self.with(|w| w.autocenter = Some(pct.min(100)));
    }
    fn close(&mut self) {
        self.with(|w| { w.level = 0; w.constant_on = false; w.conds.clear(); });
        if let Some(c) = self.closer.take() { c(); }
    }
}

impl Drop for FfWheel {
    fn drop(&mut self) {
        FfPort::close(self);
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FfInfo {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub haptic: bool,
    pub opened: bool,
    pub supported: u32,
    pub axes: i32,
    pub max_effects: i32,
    pub max_playing: i32,
    pub rumble: bool,
    pub held: bool,
    pub error: String,
}

impl FfInfo {
    pub fn effects(&self) -> Vec<&'static str> {
        NAMES.iter().filter(|(b, _)| self.supported & b != 0).map(|(_, n)| *n).collect()
    }
    pub fn wheel_force(&self) -> bool {
        self.opened && self.supported & CONSTANT != 0
    }
    pub fn lines(&self) -> String {
        let mut s = format!("  {}  \"{}\"  read through {}\n", self.id, self.name, self.driver);
        if self.held {
            return s + &format!("      force feedback: not known: {}\n", self.error);
        }
        if !self.haptic {
            s += &format!("      force feedback: no{}\n", if self.rumble { " (rumble motors: yes; the racer does not use them, as on Linux)" } else { "" });
            if !self.error.is_empty() { s += &format!("      {}\n", self.error); }
            return s;
        }
        if !self.opened {
            s += &format!("      force feedback: the device says yes, but it could not be opened: {}\n", self.error);
            return s;
        }
        s += &format!("      force feedback: {}  ({} axis{}, up to {} effects, {} at once)\n",
            if self.wheel_force() { "yes, the racer can drive it" } else { "yes, but no constant force: the racer cannot drive it" },
            self.axes, if self.axes == 1 { "" } else { "es" }, self.max_effects, self.max_playing);
        s += &format!("      effects: {}\n", self.effects().join(", "));
        s
    }
}

pub fn driver_of_guid(guid: &str) -> &'static str {
    match guid.get(28..30) {
        Some("78") => "XInput",
        Some("68") => "HIDAPI",
        Some("76") => "SDL virtual device",
        Some("72") => "Raw Input",
        Some("77") => "Windows.Gaming.Input",
        _ => "DirectInput",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        sup: u32,
        log: Vec<String>,
        next: i32,
        fail_update: bool,
    }
    impl HapticDev for Mock {
        fn supported(&self) -> u32 { self.sup }
        fn new_effect(&mut self, e: &Spec) -> Result<i32, String> {
            self.log.push(format!("new {e:?}"));
            self.next += 1;
            Ok(self.next - 1)
        }
        fn update(&mut self, id: i32, e: &Spec) -> Result<(), String> {
            if self.fail_update { return Err("DIERR_INPUTLOST".into()); }
            self.log.push(format!("update {id} {e:?}"));
            Ok(())
        }
        fn run(&mut self, id: i32) -> Result<(), String> { self.log.push(format!("run {id}")); Ok(()) }
        fn stop(&mut self, id: i32) { self.log.push(format!("stop {id}")); }
        fn destroy(&mut self, id: i32) { self.log.push(format!("destroy {id}")); }
        fn set_gain(&mut self, p: u8) -> Result<(), String> { self.log.push(format!("gain {p}")); Ok(()) }
        fn set_autocenter(&mut self, p: u8) -> Result<(), String> { self.log.push(format!("autocenter {p}")); Ok(()) }
        fn status(&mut self, _id: i32) -> Result<bool, String> { Ok(true) }
        fn stop_all(&mut self) { self.log.push("stop_all".into()); }
        fn close(&mut self) { self.log.push("close".into()); }
    }

    fn wheel() -> Mock { Mock { sup: CONSTANT | SPRING | DAMPER | INERTIA | GAIN | AUTOCENTER | SINE, ..Default::default() } }

    #[test]
    fn the_effect_bytes_follow_sdls_layout() {
        let b = Spec::Constant { level: -1234 }.bytes().0;
        assert_eq!(u16::from_le_bytes([b[0], b[1]]), 1);
        assert_eq!(b[4], DIR_CARTESIAN);
        assert_eq!(i32::from_le_bytes(b[8..12].try_into().unwrap()), 1);
        assert_eq!(u32::from_le_bytes(b[20..24].try_into().unwrap()), INFINITY);
        assert_eq!(i16::from_le_bytes([b[30], b[31]]), -1234);
        let b = Spec::Condition { kind: Cond::Damper, coeff: 20000, sat: 0xffff }.bytes().0;
        assert_eq!(u16::from_le_bytes([b[0], b[1]]), DAMPER as u16);
        for a in 0..3 {
            assert_eq!(u16::from_le_bytes([b[30 + 2 * a], b[31 + 2 * a]]), 0xffff, "right_sat[{a}]");
            assert_eq!(u16::from_le_bytes([b[36 + 2 * a], b[37 + 2 * a]]), 0xffff, "left_sat[{a}]");
            assert_eq!(i16::from_le_bytes([b[42 + 2 * a], b[43 + 2 * a]]), 20000, "right_coeff[{a}]");
            assert_eq!(i16::from_le_bytes([b[48 + 2 * a], b[49 + 2 * a]]), 20000, "left_coeff[{a}]");
            assert_eq!(u16::from_le_bytes([b[54 + 2 * a], b[55 + 2 * a]]), 0, "deadband");
        }
        let b = Spec::Sine { period_ms: 50, magnitude: 3000, length_ms: 800 }.bytes().0;
        assert_eq!((u16::from_le_bytes([b[0], b[1]]), u32::from_le_bytes(b[20..24].try_into().unwrap()), u16::from_le_bytes([b[30], b[31]]), i16::from_le_bytes([b[32], b[33]])), (SINE as u16, 800, 50, 3000));
        assert_eq!(i16::from_le_bytes([Spec::Constant { level: i16::MIN }.bytes().0[30], Spec::Constant { level: i16::MIN }.bytes().0[31]]), -32767);
    }

    #[test]
    fn the_force_ramps_in_over_half_a_second_and_stops_when_stale() {
        let mut g = Guard::default();
        assert_eq!(g.out(32767, 1000, 1000), 0, "the ramp starts at zero");
        assert_eq!(g.out(32767, 1250, 1250), 16384, "half way at 250 ms");
        assert_eq!(g.out(32767, 1500, 1500), 32767);
        assert_eq!(g.out(-32768, 1600, 1600), -32767, "clamped to the Linux full scale");
        assert_eq!(g.out(20000, 1600, 1600 + STALE_MS + 1), 0, "not written for half a second: zero");
        assert_eq!(g.out(20000, 3000, 3000), 0);
        assert_eq!(g.out(20000, 3100, 3100), 4000);
        assert_eq!(g.out(0, 3200, 3200), 0);
        assert_eq!(g.out(20000, 3600, 3600), 20000);
        assert_eq!(g.out(0, 3700, 3700), 0);
        assert_eq!(g.out(0, 3950, 3950), 0);
        assert_eq!(g.out(20000, 4000, 4000), 0);
        assert_eq!(g.out(20000, 4250, 4250), 10000);
        g.restart();
        assert_eq!(g.out(10000, 5000, 5000), 0);
    }

    #[test]
    fn the_engine_plays_the_linux_stream_and_lets_go_cleanly() {
        let mut e = FfEngine::new(wheel()).ok().unwrap();
        let mut st = FfStatus::default();
        let mut w = FfWant { constant_on: true, autocenter: Some(0), stamp: 0, ..Default::default() };
        e.step(&mut w, 0, &mut st).unwrap();
        assert_eq!(e.dev.log, ["new Constant { level: 0 }", "autocenter 0", "run 0"]);
        for t in (0..=600).step_by(16) {
            w.level = 16000;
            w.stamp = t;
            e.step(&mut w, t, &mut st).unwrap();
        }
        assert_eq!(e.guard.sent, 16000);
        assert!(st.updates >= 10 && st.max_sent == 16000, "{st:?}");
        let ups: Vec<i16> = e.dev.log.iter().filter_map(|l| l.strip_prefix("update 0 Constant { level: ").and_then(|x| x.strip_suffix(" }")).and_then(|x| x.parse().ok())).collect();
        assert!(ups.windows(2).all(|p| p[1] >= p[0]), "monotone ramp {ups:?}");
        w.conds.push((1, Cond::Damper, 24575, 0xffff, true));
        e.step(&mut w, 620, &mut st).unwrap();
        w.conds.clear();
        e.step(&mut w, 640, &mut st).unwrap();
        let tail: Vec<&str> = e.dev.log.iter().rev().take(4).map(String::as_str).collect();
        assert_eq!(tail, ["destroy 1", "stop 1", "run 1", "new Condition { kind: Damper, coeff: 24575, sat: 65535 }"]);
        let d = e.close();
        let n = d.log.len();
        assert_eq!(&d.log[n - 4..], ["stop_all", "destroy 0", "autocenter 100", "close"], "the centring given back; the gain was never touched");
    }

    #[test]
    fn an_error_stops_every_effect_and_they_come_back() {
        let mut e = FfEngine::new(wheel()).ok().unwrap();
        let mut st = FfStatus::default();
        let mut w = FfWant { constant_on: true, level: 30000, stamp: 0, ..Default::default() };
        e.step(&mut w, 0, &mut st).unwrap();
        e.dev.fail_update = true;
        w.stamp = 400;
        e.step(&mut w, 400, &mut st).unwrap();
        assert_eq!(e.dev.log.last().map(String::as_str), Some("stop_all"));
        assert!(e.is_down() && st.error_count == 1 && st.last_error.contains("DIERR_INPUTLOST") && st.last_error.starts_with("0.4 s: "), "{st:?}");
        e.dev.fail_update = false;
        w.stamp = 400 + RECOVER_MS;
        e.step(&mut w, 400 + RECOVER_MS, &mut st).unwrap();
        assert!(!e.is_down() && st.recoveries == 1);
        let tail: Vec<&str> = e.dev.log.iter().rev().take(3).map(String::as_str).collect();
        assert_eq!(tail, ["run 1", "new Constant { level: 0 }", "destroy 0"]);
        e.dev.fail_update = true;
        let mut t = 400 + RECOVER_MS;
        let mut gave_up = 0;
        for _ in 0..200 {
            t += 20;
            w.stamp = t;
            if e.step(&mut w, t, &mut st).is_err() { gave_up += 1; break; }
        }
        assert_eq!(gave_up, 1);
        assert_eq!(st.error_count, STRIKES as u64 + 1, "{:?}", st.events);
        assert!(st.events.iter().any(|e| e == "0.4 s: every effect stopped; made again in 250 ms"), "{:?}", st.events);
    }

    #[test]
    fn levels_are_sent_at_most_about_60_times_a_second_and_kept_alive() {
        let mut e = FfEngine::new(wheel()).ok().unwrap();
        let mut st = FfStatus::default();
        let mut w = FfWant { constant_on: true, level: 0, stamp: 0, ..Default::default() };
        e.step(&mut w, 0, &mut st).unwrap();
        for t in 1..=2000u64 {
            w.level = if t % 2 == 0 { 20000 } else { -20000 };
            w.stamp = t;
            e.step(&mut w, t, &mut st).unwrap();
        }
        assert!(st.updates <= 2000 / MIN_UPDATE_MS + 2, "{} updates in 2 s", st.updates);
        let n = st.updates;
        for t in (2004..=6000u64).step_by(4) {
            w.level = 20000;
            w.stamp = t;
            e.step(&mut w, t, &mut st).unwrap();
        }
        let resent = st.updates - n;
        assert!((3..=6).contains(&resent), "{resent} updates of a still level in 4 s");
    }

    #[derive(Default)]
    struct Di {
        sup: u32,
        t: std::rc::Rc<std::cell::Cell<u64>>,
        fx: std::collections::HashMap<i32, (i16, Option<u64>)>,
        next: i32,
        expire_ms: Option<u64>,
        fail_at_flip: bool,
        stop_at_flip: bool,
        gone: std::rc::Rc<std::cell::Cell<bool>>,
        last: i16,
    }
    impl Di {
        fn up(&self) -> Result<(), String> { if self.gone.get() { Err("Unable to update effect: DIERR_INPUTLOST".into()) } else { Ok(()) } }
        fn plays(&self, id: i32) -> bool {
            self.fx.get(&id).and_then(|f| f.1).is_some_and(|t0| self.expire_ms.is_none_or(|x| self.t.get() < t0 + x))
        }
        fn felt(&self) -> i16 {
            if self.gone.get() { return 0; }
            self.fx.iter().find(|(id, _)| self.plays(**id)).map(|(_, f)| f.0).unwrap_or(0)
        }
    }
    impl HapticDev for Di {
        fn supported(&self) -> u32 { self.sup }
        fn new_effect(&mut self, e: &Spec) -> Result<i32, String> {
            self.up()?;
            let Spec::Constant { level } = *e else { return Ok(-1) };
            self.next += 1;
            self.fx.insert(self.next, (level, None));
            Ok(self.next)
        }
        fn update(&mut self, id: i32, e: &Spec) -> Result<(), String> {
            self.up()?;
            let Spec::Constant { level } = *e else { return Ok(()) };
            let flip = (level as i32) * (self.last as i32) < 0;
            if level != 0 { self.last = level; }
            if flip && self.fail_at_flip { self.fail_at_flip = false; return Err("Unable to update effect: E_FAIL".into()); }
            if flip && self.stop_at_flip { self.stop_at_flip = false; for f in self.fx.values_mut() { f.1 = None; } }
            let f = self.fx.get_mut(&id).ok_or("no such effect")?;
            f.0 = level;
            Ok(())
        }
        fn run(&mut self, id: i32) -> Result<(), String> {
            self.up()?;
            let t = self.t.get();
            self.fx.get_mut(&id).ok_or("no such effect")?.1 = Some(t);
            Ok(())
        }
        fn stop(&mut self, id: i32) { if let Some(f) = self.fx.get_mut(&id) { f.1 = None; } }
        fn destroy(&mut self, id: i32) { self.fx.remove(&id); }
        fn set_gain(&mut self, _p: u8) -> Result<(), String> { self.up() }
        fn set_autocenter(&mut self, _p: u8) -> Result<(), String> { self.up() }
        fn status(&mut self, id: i32) -> Result<bool, String> { self.up()?; Ok(self.plays(id)) }
        fn stop_all(&mut self) { for f in self.fx.values_mut() { f.1 = None; } }
        fn close(&mut self) {}
    }

    struct Soak { worst_gap: u64, gap_at: u64, last_felt: i16, last_want: i16, st: FfStatus }

    fn soak(secs: u64, open: &dyn Fn() -> Option<Di>, at: &dyn Fn(u64)) -> Soak {
        let mut slot: FfSlot<Di> = FfSlot::default();
        let mut st = FfStatus::default();
        let mut w = FfWant { constant_on: true, autocenter: Some(0), ..Default::default() };
        let (mut worst_gap, mut gap_at, mut gap0) = (0u64, 0u64, None::<u64>);
        let mut felt = 0;
        let want = |t: u64| if (t / 5000) % 2 == 0 { 20000i16 } else { -20000 };
        for t in (0..=secs * 1000).step_by(4) {
            at(t);
            if t % 16 == 0 { w.level = want(t); w.stamp = t; }
            if let Some(e) = slot.engine.as_ref() { e.dev.t.set(t); }
            slot.account(t, &w, &mut st);
            if slot.wants_device(t) {
                match open() {
                    Some(d) => { d.t.set(t); let _ = slot.take(d, t, "sdl:0 wheel", &mut st); }
                    None => slot.back.later(t, 1000),
                }
            }
            slot.pass(&mut w, t, &mut st);
            felt = slot.engine.as_ref().map(|e| e.dev.felt()).unwrap_or(0);
            let ok = (felt as i32) * (want(t) as i32) > 0;
            if t > RAMP_MS {
                if ok { if let Some(g) = gap0.take() { if t - g > worst_gap { worst_gap = t - g; gap_at = g; } } } else if gap0.is_none() { gap0 = Some(t); }
            }
        }
        if let Some(g) = gap0 { let end = secs * 1000; if end - g > worst_gap { worst_gap = end - g; gap_at = g; } }
        Soak { worst_gap, gap_at, last_felt: felt, last_want: want(secs * 1000), st }
    }

    fn di(sup: u32) -> Di { Di { sup, ..Default::default() } }
    const DI_WHEEL: u32 = CONSTANT | SPRING | DAMPER | GAIN | AUTOCENTER | STATUS;

    #[test]
    fn one_error_at_a_force_reversal_costs_well_under_a_second() {
        let used = std::cell::Cell::new(false);
        let s = soak(120, &|| { let first = !used.replace(true); Some(Di { fail_at_flip: first, ..di(DI_WHEEL) }) }, &|_| {});
        assert_eq!(s.st.error_count, 1, "{:?}", s.st.events);
        assert_eq!(s.st.recoveries, 1);
        assert!(s.worst_gap < 1000, "force off for {} ms from {} ms: {:?}", s.worst_gap, s.gap_at, s.st.events);
        assert_eq!(s.last_felt, s.last_want, "the force is on at the end");
        assert!(s.st.events.iter().any(|e| e.contains("E_FAIL")) && s.st.last_error.starts_with("5.0 s: "), "{:?}", s.st.events);
    }

    #[test]
    fn a_wheel_that_stops_the_force_on_its_own_is_started_again() {
        let used = std::cell::Cell::new(false);
        let s = soak(60, &|| { let first = !used.replace(true); Some(Di { stop_at_flip: first, ..di(DI_WHEEL) }) }, &|_| {});
        assert!(s.worst_gap <= WATCHDOG_MS + 20, "force off for {} ms from {} ms", s.worst_gap, s.gap_at);
        assert_eq!((s.st.restarts, s.st.error_count), (1, 0), "{:?}", s.st.events);
        let used = std::cell::Cell::new(false);
        let s = soak(60, &|| { let first = !used.replace(true); Some(Di { stop_at_flip: first, ..di(DI_WHEEL & !STATUS) }) }, &|_| {});
        assert!(s.worst_gap <= RERUN_MS + 20, "force off for {} ms from {} ms", s.worst_gap, s.gap_at);
        assert_eq!(s.last_felt, s.last_want);
    }

    #[test]
    fn effects_that_run_out_keep_playing() {
        let s = soak(120, &|| Some(Di { expire_ms: Some(30_000), ..di(DI_WHEEL) }), &|_| {});
        assert!(s.worst_gap <= WATCHDOG_MS + 20, "force off for {} ms from {} ms", s.worst_gap, s.gap_at);
        assert!(s.st.restarts >= 3, "{:?}", s.st.events);
        assert_eq!(s.last_felt, s.last_want);
        assert_eq!(s.st.error_count, 0);
    }

    #[test]
    fn a_wheel_lost_for_20_s_is_driven_again_when_it_is_back() {
        let gone = std::rc::Rc::new(std::cell::Cell::new(false));
        let g2 = gone.clone();
        let s = soak(120, &|| Some(Di { gone: gone.clone(), ..di(DI_WHEEL) }), &|t| g2.set((40_000..60_000).contains(&t)));
        assert!(s.worst_gap < 20_000 + Backoff::LAST_MS + RAMP_MS, "force off for {} ms from {} ms: {:?}", s.worst_gap, s.gap_at, s.st.events);
        assert!(s.gap_at >= 40_000 && s.gap_at < 40_100, "{}", s.gap_at);
        assert!(s.st.binds >= 2, "{:?}", s.st);
        assert_eq!(s.last_felt, s.last_want, "{:?}", s.st.events);
        assert!(s.st.off_ms >= 19_000 && s.st.off_ms < 27_000, "{}", s.st.off_ms);
        assert!(s.st.events.iter().any(|e| e.contains("let go after errors")), "{:?}", s.st.events);
        assert_eq!(s.st.events_since(s.st.event_count - 1), &s.st.events[s.st.events.len() - 1..]);
        let d = s.st.diag(120_000);
        assert!(d.starts_with("120.0 s: driving;") && d.contains("taken 2 times") && d.contains("(last 5"), "{d}");
    }

    #[test]
    fn no_wheel_in_reach_is_looked_for_again_and_a_rumble_pad_never_taken() {
        let mut slot: FfSlot<Mock> = FfSlot::default();
        let mut st = FfStatus::default();
        let r = slot.take(Mock { sup: LEFTRIGHT, ..Default::default() }, 0, "sdl:1 pad", &mut st);
        let Err((_, why, never)) = r else { panic!("taken") };
        assert!(never && why == NO_CONSTANT && st.error_count == 0);
        slot.back.later(0, 1000);
        assert!(!slot.wants_device(999) && slot.wants_device(1000));
        let mut b = Backoff::default();
        let waits: Vec<u64> = (0..7).map(|_| b.failed(0)).collect();
        assert_eq!(waits, [500, 1000, 2000, 2000, 5000, 5000, 5000]);
    }

    #[test]
    fn a_device_without_constant_force_is_not_taken() {
        let r = FfEngine::new(Mock { sup: LEFTRIGHT, ..Default::default() });
        let Err((d, why)) = r else { panic!("taken") };
        assert!(why.contains("no constant force") && d.log.is_empty());
    }

    #[test]
    fn the_report_names_the_effects() {
        let i = FfInfo { id: "sdl:1".into(), name: "Thrustmaster TX Racing Wheel".into(), driver: "DirectInput".into(), haptic: true, opened: true, supported: CONSTANT | SPRING | DAMPER | GAIN | AUTOCENTER, axes: 1, max_effects: 16, max_playing: 16, ..Default::default() };
        let l = i.lines();
        assert!(l.contains("yes, the racer can drive it") && l.contains("constant force, spring, damper, overall strength (gain), autocentre on/off") && l.contains("1 axis,"), "{l}");
        let p = FfInfo { id: "sdl:0".into(), name: "Xbox 360 Controller".into(), driver: "XInput".into(), rumble: true, ..Default::default() };
        assert!(p.lines().contains("force feedback: no (rumble motors: yes"));
        assert_eq!(driver_of_guid("03000000de280000ff11000001007800"), "XInput");
        assert_eq!(driver_of_guid("030000004f04000069b6000000000000"), "DirectInput");
    }

    #[test]
    fn the_handle_writes_without_waiting_and_close_runs_once() {
        let shared = Arc::new(FfShared::default());
        let n = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let n2 = n.clone();
        let mut h = FfWheel::new(shared.clone(), Box::new(move || { n2.fetch_add(1, std::sync::atomic::Ordering::SeqCst); }));
        h.constant_on(true);
        h.set_level(i16::MIN);
        assert_eq!(shared.want.lock().unwrap().level, -32767);
        h.set_condition(3, Cond::Spring, 1000, 0xffff);
        h.condition_on(3, true);
        assert_eq!(shared.want.lock().unwrap().conds, [(3, Cond::Spring, 1000, 0xffff, true)]);
        FfPort::close(&mut h);
        drop(h);
        assert_eq!(n.load(std::sync::atomic::Ordering::SeqCst), 1);
        let w = shared.want.lock().unwrap();
        assert!(!w.constant_on && w.level == 0 && w.conds.is_empty());
    }
}
