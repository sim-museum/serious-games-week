// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub fn software_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["llvmpipe", "softpipe", "swrast", "software rasterizer", "lavapipe"].iter().any(|s| n.contains(s))
}

pub const LOW_FPS: f64 = 8.0;
pub const LOW_SECS: f64 = 5.0;
pub const WARM_SECS: f64 = 4.0;
pub const STALL_SECS: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cause { Software, LowFps(f64) }

#[derive(Clone, Debug, Default)]
pub struct GpuWatch {
    pub renderer: String,
    pub software: bool,
    pub cause: Option<Cause>,
    pub dismissed: bool,
    warm: f64,
    win_t: f64,
    win_n: u32,
    low: f64,
}

impl GpuWatch {
    pub fn new(renderer: &str, cpu_type: bool) -> GpuWatch {
        GpuWatch { renderer: renderer.to_string(), software: cpu_type || software_name(renderer), ..Default::default() }
    }

    pub fn frame(&mut self, dt: f64, counts: bool) -> Option<Cause> {
        if self.cause.is_some() || self.dismissed { return None; }
        if !counts || !dt.is_finite() || dt > STALL_SECS { self.restart(); return None; }
        if self.warm < WARM_SECS { self.warm += dt; return None; }
        if self.software { self.cause = Some(Cause::Software); return self.cause; }
        self.win_t += dt; self.win_n += 1;
        if self.win_t >= 1.0 {
            let fps = self.win_n as f64 / self.win_t;
            if fps < LOW_FPS { self.low += self.win_t; } else { self.low = 0.0; }
            self.win_t = 0.0; self.win_n = 0;
            if self.low >= LOW_SECS { self.cause = Some(Cause::LowFps(fps)); return self.cause; }
        }
        None
    }

    fn restart(&mut self) { self.warm = 0.0; self.win_t = 0.0; self.win_n = 0; self.low = 0.0; }

    pub fn dismiss(&mut self) { if self.cause.is_some() { self.cause = None; self.dismissed = true; } }

    pub fn lines(&self) -> Vec<String> { self.cause.map_or_else(Vec::new, |c| lines(c, self.software)) }
}

pub fn lines(c: Cause, software: bool) -> Vec<String> {
    let mut v = match c {
        Cause::LowFps(fps) if !software => vec![format!("GRAPHICS WARNING: very low frame rate ({fps:.0} per second)."), "The game may not be running on the graphics card (GPU).".to_string()],
        _ => vec!["GRAPHICS WARNING: the CPU draws the game, not the graphics card (GPU).".to_string(), "It runs very slowly.".to_string()],
    };
    v.extend(["Check that the graphics card's driver is installed.".to_string(), "Press X to close this message.".to_string()]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(w: &mut GpuWatch, secs: f64, fps: f64, counts: bool) -> Option<Cause> {
        let mut fired = None;
        for _ in 0..(secs * fps).round() as usize { if let Some(c) = w.frame(1.0 / fps, counts) { fired = Some(c); } }
        fired
    }

    #[test]
    fn software_renderers_are_known_by_name_or_type() {
        for n in ["llvmpipe (LLVM 17.0.6, 256 bits)", "softpipe", "Mesa swrast", "Microsoft Basic Render Driver Software Rasterizer", "lavapipe"] { assert!(GpuWatch::new(n, false).software, "{n}"); }
        assert!(!GpuWatch::new("NVIDIA GeForce RTX 3070", false).software);
        assert!(GpuWatch::new("some adapter", true).software, "wgpu's adapter type Cpu");
    }

    #[test]
    fn a_software_renderer_warns_after_loading_and_says_cpu() {
        let mut w = GpuWatch::new("llvmpipe", false);
        assert_eq!(run(&mut w, 3.0, 30.0, true), None, "not while loading");
        assert_eq!(run(&mut w, 2.0, 30.0, true), Some(Cause::Software));
        let l = w.lines();
        assert!(l[0].contains("CPU") && !l.concat().contains("may"), "{l:?}");
        assert!(l[2].contains("driver") && l[3].contains("X"), "{l:?}");
    }

    #[test]
    fn four_fps_on_a_gpu_warns_with_may() {
        let mut w = GpuWatch::new("NVIDIA GeForce RTX 3070", false);
        assert_eq!(run(&mut w, 4.0, 4.0, true), None, "loading");
        assert_eq!(run(&mut w, 4.0, 4.0, true), None, "not yet several seconds");
        assert!(matches!(run(&mut w, 3.0, 4.0, true), Some(Cause::LowFps(f)) if (3.5..4.5).contains(&f)));
        assert!(w.lines()[1].contains("may not be running"), "{:?}", w.lines());
        w.dismiss();
        assert!(w.lines().is_empty());
        assert_eq!(run(&mut w, 20.0, 4.0, true), None, "closed stays closed");
    }

    #[test]
    fn a_good_frame_rate_never_warns() {
        let mut w = GpuWatch::new("AMD Radeon", false);
        assert_eq!(run(&mut w, 60.0, 60.0, true), None);
        assert_eq!(run(&mut w, 60.0, 12.0, true), None, "12 fps is slow but not the CPU's 4-5");
    }

    #[test]
    fn pause_focus_loss_cover_and_stalls_do_not_count() {
        let mut w = GpuWatch::new("NVIDIA", false);
        run(&mut w, 5.0, 60.0, true);
        assert_eq!(run(&mut w, 60.0, 1.0, false), None);
        assert_eq!(run(&mut w, 3.0, 4.0, true), None);
        for _ in 0..20 { assert_eq!(w.frame(3.0, true), None); }
        for _ in 0..10 { assert_eq!(run(&mut w, 3.0, 4.0, true), None); run(&mut w, 1.0, 60.0, true); }
        let mut sw = GpuWatch::new("llvmpipe", false);
        assert_eq!(run(&mut sw, 30.0, 1.0, false), None, "a software renderer behind another window waits too");
    }
}
