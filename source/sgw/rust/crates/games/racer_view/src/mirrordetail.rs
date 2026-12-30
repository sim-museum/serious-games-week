// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MirrorDetail { #[default] Full, Low, Auto }

impl MirrorDetail {
    pub fn parse(s: &str) -> Option<MirrorDetail> {
        match s.trim().to_ascii_lowercase().as_str() { "full" => Some(MirrorDetail::Full), "low" => Some(MirrorDetail::Low), "auto" => Some(MirrorDetail::Auto), _ => None }
    }
}

pub fn refreshes(low: bool, frame: u32, slot: usize) -> bool { !low || frame as usize % 2 == slot % 2 }

pub const LOW_OBJ_REACH: f64 = 200.0;
pub const SLOW_MS: f64 = 18.0;
pub const SLOW_HOLD_S: f64 = 2.0;
pub const CALM_MS: f64 = 15.0;
pub const VSYNC_MS: f64 = 17.5;
pub const CALM_HOLD_S: f64 = 5.0;
pub const RELAPSE_S: f64 = 30.0;
const BLOCK_S: f64 = 0.5;
const WARMUP_S: f64 = 3.0;

#[derive(Default)]
pub struct MirrorAuto { pub low: bool, t: f64, acc: f64, n: u32, slow: f64, calm: f64, since_full: f64, backoff: u32 }

impl MirrorAuto {
    pub fn new() -> MirrorAuto { MirrorAuto { since_full: f64::MAX, ..Default::default() } }
    pub fn frame(&mut self, dt: f64) -> bool {
        self.t += dt;
        if self.t < WARMUP_S { return self.low; }
        self.acc += dt.min(0.25); self.n += 1; self.since_full += dt;
        if self.acc < BLOCK_S { return self.low; }
        let ms = self.acc / self.n as f64 * 1000.0;
        let secs = self.acc;
        self.acc = 0.0; self.n = 0;
        if !self.low {
            self.slow = if ms > SLOW_MS { self.slow + secs } else { 0.0 };
            if self.slow >= SLOW_HOLD_S {
                if self.since_full < RELAPSE_S { self.backoff = (self.backoff + 1).min(6); } else { self.backoff = 0; }
                self.low = true; self.slow = 0.0; self.calm = 0.0;
            }
        } else {
            self.calm = if ms < CALM_MS { self.calm + secs } else if ms <= VSYNC_MS { self.calm + secs * 0.5 } else { 0.0 };
            if self.calm >= CALM_HOLD_S * (1u32 << self.backoff) as f64 {
                self.low = false; self.calm = 0.0; self.slow = 0.0; self.since_full = 0.0;
            }
        }
        self.low
    }
}

