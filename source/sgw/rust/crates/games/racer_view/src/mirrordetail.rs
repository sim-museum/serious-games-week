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

#[cfg(test)]
mod tests {
    use super::*;
    fn run(a: &mut MirrorAuto, ms: f64, secs: f64, flips: &mut u32) -> bool {
        let mut t = 0.0;
        while t < secs { let before = a.low; let now = a.frame(ms / 1000.0); if now != before { *flips += 1; } t += ms / 1000.0; }
        a.low
    }
    fn warm() -> MirrorAuto { let mut a = MirrorAuto::new(); a.frame(WARMUP_S); a }
    #[test]
    fn parses_the_three_choices() {
        assert_eq!(MirrorDetail::parse("full"), Some(MirrorDetail::Full));
        assert_eq!(MirrorDetail::parse("Low"), Some(MirrorDetail::Low));
        assert_eq!(MirrorDetail::parse("AUTO"), Some(MirrorDetail::Auto));
        assert_eq!(MirrorDetail::parse("medium"), None);
        assert_eq!(MirrorDetail::default(), MirrorDetail::Full);
    }
    #[test]
    fn full_refreshes_every_mirror_every_frame_and_low_takes_turns() {
        for f in 0..8u32 { for slot in 0..2 { assert!(refreshes(false, f, slot)); } }
        for f in 0..8u32 {
            assert_ne!(refreshes(true, f, 0), refreshes(true, f, 1), "exactly one of left/right per frame");
            assert_eq!(refreshes(true, f, 0), f % 2 == 0);
        }
        assert_eq!((0..8u32).filter(|f| refreshes(true, *f, 0)).count(), 4);
    }
    #[test]
    fn a_smooth_run_stays_full() {
        let mut a = warm(); let mut f = 0;
        assert!(!run(&mut a, 16.7, 60.0, &mut f)); assert_eq!(f, 0);
    }
    #[test]
    fn a_short_hitch_does_not_switch() {
        let mut a = warm(); let mut f = 0;
        run(&mut a, 16.0, 5.0, &mut f); run(&mut a, 40.0, 1.0, &mut f); run(&mut a, 16.0, 5.0, &mut f);
        assert_eq!(f, 0, "one second of slow frames is not two");
    }
    #[test]
    fn two_slow_seconds_go_low_and_it_stays_low_on_the_edge() {
        let mut a = warm(); let mut f = 0;
        assert!(!run(&mut a, 25.0, 1.4, &mut f), "not yet");
        assert!(run(&mut a, 25.0, 1.5, &mut f), "after about two seconds");
        assert!(run(&mut a, 16.5, 3.0, &mut f));
        assert_eq!(f, 1);
    }
    #[test]
    fn calm_returns_to_full_after_five_seconds() {
        let mut a = warm(); let mut f = 0;
        run(&mut a, 25.0, 3.0, &mut f); assert!(a.low);
        assert!(run(&mut a, 12.0, 4.0, &mut f), "four calm seconds are not five");
        assert!(!run(&mut a, 12.0, 1.5, &mut f));
        assert_eq!(f, 2);
    }
    #[test]
    fn the_band_between_the_thresholds_does_not_flicker() {
        let mut a = warm(); let mut f = 0;
        run(&mut a, 17.0, 120.0, &mut f); assert_eq!(f, 0);
        run(&mut a, 25.0, 3.0, &mut f); assert!(a.low); assert_eq!(f, 1);
        run(&mut a, 16.7, 9.0, &mut f); assert!(a.low, "half-rate calm needs 10 s");
        run(&mut a, 16.7, 2.0, &mut f); assert!(!a.low); assert_eq!(f, 2);
    }
    #[test]
    fn a_pc_that_swings_settles_into_low() {
        let mut a = warm(); let mut t = 0.0; let mut returns = Vec::new();
        while t < 600.0 { let ms = if a.low { 12.0 } else { 25.0 }; let before = a.low; a.frame(ms / 1000.0); t += ms / 1000.0; if before && !a.low { returns.push(t); } }
        assert!(returns.len() <= 8, "{} returns in ten minutes: {:?}", returns.len(), returns);
        let gaps: Vec<f64> = returns.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.windows(2).take(3).all(|g| g[1] > g[0]), "the gaps grow: {gaps:?}");
    }
}
