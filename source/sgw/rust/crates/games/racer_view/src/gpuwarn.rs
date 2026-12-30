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

