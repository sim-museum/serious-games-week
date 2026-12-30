// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

pub const STEPS: [f32; 9] = [0.8, 0.9, 1.0, 1.1, 1.25, 1.4, 1.6, 1.8, 2.0];

#[derive(Clone, Debug)]
pub struct TextZoom {
    game: String,
    base: Option<f32>,
    pub zoom: f32,
    pub min_logical: (f32, f32),
    pub note: String,
    pub max: f32,
    /// The size the layout needs at 100 percent: in a smaller window the text shrinks so that all of it shows.
    pub full: Option<(f32, f32)>,
    last: f32,
    shrunk: bool,
}

fn file(game: &str) -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"));
    base.join("sgw").join(format!("text_size_{game}"))
}

pub fn load_view(view: &str, min: f32, max: f32) -> Option<f32> {
    std::fs::read_to_string(file(view)).ok().and_then(|t| t.trim().parse::<f32>().ok()).filter(|z| z.is_finite() && (min..=max).contains(z))
}

pub fn save_view(view: &str, factor: f32) {
    let p = file(view);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, format!("{factor:.2}\n"));
}

fn monitor_size(w: &slint::Window) -> Option<(u32, u32)> {
    use slint::winit_030::{winit, WinitWindowAccessor};
    w.with_winit_window(|ww: &winit::window::Window| ww.current_monitor().map(|m| (m.size().width, m.size().height))).flatten().filter(|(a, b)| *a > 0 && *b > 0)
}

pub fn set_logical_size(w: &slint::Window, lw: f32, lh: f32) {
    let sf = w.scale_factor();
    let (mut pw, mut ph) = ((lw * sf).round() as u32, (lh * sf).round() as u32);
    if let Some((mw, mh)) = monitor_size(w) {
        (pw, ph) = (pw.min(mw), ph.min(mh * 92 / 100));
    }
    w.set_size(slint::PhysicalSize::new(pw, ph));
    w.dispatch_event(slint::platform::WindowEvent::Resized { size: slint::PhysicalSize::new(pw, ph).to_logical(sf) });
}

impl TextZoom {
    pub fn load(game: &str, min_logical: (f32, f32)) -> TextZoom {
        let zoom = std::fs::read_to_string(file(game)).ok().and_then(|t| t.trim().parse::<f32>().ok()).filter(|z| STEPS.contains(z)).unwrap_or(1.0);
        TextZoom { game: game.into(), base: None, zoom, min_logical, note: String::new(), max: 2.0, full: None, last: 0.0, shrunk: false }
    }

    fn save(&self) {
        let p = file(&self.game);
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, format!("{}\n", self.zoom));
    }

    pub fn max_for(&self, w: &slint::Window) -> f32 {
        let base = self.base.unwrap_or_else(|| w.scale_factor());
        let phys = w.size();
        let (mw, mh) = self.min_logical;
        let fit = (phys.width as f32 / (base * mw)).min(phys.height as f32 / (base * mh));
        if fit.is_finite() && fit > 0.0 { fit } else { 1.0 }
    }

    pub fn with_full(mut self, full: (f32, f32)) -> TextZoom {
        self.full = Some(full);
        self
    }

    fn shrink(&self, w: &slint::Window) -> f32 {
        let Some((fw, fh)) = self.full else { return 1.0 };
        let base = self.base.unwrap_or_else(|| w.scale_factor());
        let phys = w.size();
        let s = (phys.width as f32 / (base * fw)).min(phys.height as f32 / (base * fh));
        if s.is_finite() && s > 0.0 { s.clamp(0.4, 1.0) } else { 1.0 }
    }

    /// Call now and then: follows a small window's size. Does nothing while the window is large enough.
    pub fn refit(&mut self, w: &slint::Window) {
        if self.last <= 0.0 || self.full.is_none() {
            return;
        }
        let cur = w.scale_factor();
        let moved = (cur - self.last).abs() > 1e-3;
        if moved && self.shrunk {
            self.base = Some(cur);
        }
        let s = self.shrink(w);
        if (s < 1.0 || self.shrunk) && (moved || (self.wanted(w) - self.last).abs() > 1e-3) {
            self.apply(w);
        }
    }

    fn wanted(&self, w: &slint::Window) -> f32 {
        let base = self.base.unwrap_or_else(|| w.scale_factor());
        let z = self.zoom.min(self.max_for(w).max(STEPS[0]));
        let s = self.shrink(w);
        base * if s < 1.0 { z.min(s) } else { z }
    }

    pub fn apply(&mut self, w: &slint::Window) {
        self.base.get_or_insert_with(|| w.scale_factor());
        self.shrunk = self.shrink(w) < 1.0;
        self.last = self.wanted(w);
        w.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: self.last });
        let logical = w.size().to_logical(w.scale_factor());
        w.dispatch_event(slint::platform::WindowEvent::Resized { size: logical });
    }

    pub fn follow(&mut self, w: &slint::Window) {
        let base = *self.base.get_or_insert_with(|| w.scale_factor());
        let want = base * self.zoom;
        let cur = w.scale_factor();
        if (cur - want).abs() < 1e-3 {
            return;
        }
        let logical = w.size().to_logical(cur);
        w.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: want });
        if logical.width >= 1.0 && logical.height >= 1.0 {
            set_logical_size(w, logical.width, logical.height);
        }
    }

    pub fn base(&self) -> Option<f32> {
        self.base
    }

    pub fn step(&mut self, d: i32, w: &slint::Window) -> bool {
        let i = STEPS.iter().position(|s| (*s - self.zoom).abs() < 1e-3).unwrap_or(2) as i32;
        let j = (i + d.signum()).clamp(0, STEPS.len() as i32 - 1) as usize;
        if j as i32 == i || STEPS[j] > self.max + 1e-3 {
            self.note = if d > 0 { "The text is at its largest.".into() } else { "The text is at its smallest.".into() };
            return false;
        }
        if d > 0 && STEPS[j] > self.max_for(w) + 1e-3 {
            self.note = "Make the window bigger for larger text.".into();
            return false;
        }
        self.note.clear();
        self.zoom = STEPS[j];
        self.apply(w);
        self.save();
        true
    }

    pub fn reset(&mut self, w: &slint::Window) -> bool {
        self.note.clear();
        let changed = (self.zoom - 1.0).abs() > 1e-3;
        self.zoom = 1.0;
        self.apply(w);
        self.save();
        changed
    }

    pub fn key(&mut self, text: &str, ctrl: bool, alt: bool, w: &slint::Window) -> bool {
        if !ctrl || alt {
            return false;
        }
        match text {
            "+" | "=" => {
                self.step(1, w);
                true
            }
            "-" | "_" => {
                self.step(-1, w);
                true
            }
            "0" => {
                self.reset(w);
                true
            }
            _ => false,
        }
    }
}
