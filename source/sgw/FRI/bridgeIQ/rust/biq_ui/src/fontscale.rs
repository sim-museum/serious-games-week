// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::Ctl;
use crate::MainWindow;
use slint::platform::WindowEvent;
use slint::ComponentHandle;

pub const C_BIGGER: usize = 160;
pub const C_SMALLER: usize = 161;
pub const C_NORMAL: usize = 162;
pub const MIN: f32 = 0.8;
pub const MAX: f32 = 1.6;
pub const STEP: f32 = 0.1;
pub const DESIGN_W: f32 = 1000.0;
pub const DESIGN_H: f32 = 700.0;
pub const SCREEN_W: f32 = 760.0;
pub const SCREEN_H: f32 = 500.0;

#[derive(Clone, Debug)]
pub struct Fs {
    pub scale: f32,
    pub base: f32,
    pub used: f32,
    pub last: f32,
}

impl Fs {
    pub fn load() -> Fs {
        let mut f = Fs { scale: 1.0, base: 0.0, used: 1.0, last: 0.0 };
        if let Some(t) = crate::matchctl::settings_file().and_then(|p| std::fs::read_to_string(p).ok()) {
            f.apply_toml(&t);
        }
        f
    }

    pub fn apply_toml(&mut self, text: &str) {
        let mut in_table = false;
        for line in text.lines() {
            let l = line.trim();
            if l.starts_with('[') {
                in_table = l == "[display]";
                continue;
            }
            if in_table {
                if let Some((k, v)) = l.split_once('=') {
                    if k.trim() == "font_scale" {
                        if let Ok(x) = v.trim().trim_matches('"').parse::<f32>() {
                            self.scale = clamp(x);
                        }
                    }
                }
            }
        }
    }
}

pub fn clamp(x: f32) -> f32 {
    let x = x.clamp(MIN, MAX);
    (x * 10.0).round() / 10.0
}

pub fn used_for(choice: f32, w: f32, h: f32, base: f32) -> f32 {
    used_for_layout(choice, w, h, base, (DESIGN_W, DESIGN_H))
}

pub fn used_for_layout(choice: f32, w: f32, h: f32, base: f32, min: (f32, f32)) -> f32 {
    let base = if base > 0.0 { base } else { 1.0 };
    let limit = (w / (min.0 * base)).min(h / (min.1 * base));
    choice.min(limit).max(0.5)
}

pub fn layout_min(win: &MainWindow) -> (f32, f32) {
    if win.get_wi_open() {
        (SCREEN_W, SCREEN_H)
    } else {
        (DESIGN_W, DESIGN_H)
    }
}

impl Ctl {
    pub fn font_scale_ok(&self, dir: i32) -> bool {
        let c = self.shared.lock().unwrap().fs.scale;
        if dir > 0 { c < MAX - 0.01 } else { c > MIN + 0.01 }
    }

    pub fn font_scale(&self) -> f32 {
        self.shared.lock().unwrap().fs.scale
    }

    pub fn font_scale_used(&self) -> f32 {
        self.shared.lock().unwrap().fs.used
    }

    pub fn font_scale_step(&self, dir: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let new = if dir == 0 { 1.0 } else { clamp(s.fs.scale + STEP * dir as f32) };
            s.fs.scale = new;
            crate::prefs::write_block("display", &format!("[display]\nfont_scale = {:.1}\n", new));
        }
        if let Some(w) = self.win.upgrade() {
            self.apply_font_scale(&w);
            let (c, u) = (self.font_scale(), self.font_scale_used());
            let note = if (c - u).abs() > 0.05 { format!("Text size {:.0} percent (the window is too small for {:.0}: make it larger, or F11 for full screen).", u * 100.0, c * 100.0) } else { format!("Text size {:.0} percent.", c * 100.0) };
            self.shared.lock().unwrap().note.status = note;
        }
        self.show();
    }

    pub fn apply_font_scale(&self, win: &MainWindow) {
        let phys = win.window().size();
        if phys.width == 0 || phys.height == 0 {
            return; // no window yet: a size of 0 would ask for the smallest text and a window 2000 wide
        }
        let cur = win.window().scale_factor();
        let (choice, base) = {
            let mut s = self.shared.lock().unwrap();
            if s.fs.last <= 0.0 || (cur - s.fs.last).abs() > 0.001 {
                s.fs.base = cur;
            }
            (s.fs.scale, s.fs.base)
        };
        let used = used_for_layout(choice, phys.width as f32, phys.height as f32, base, layout_min(win));
        let want = base * used;
        {
            let mut s = self.shared.lock().unwrap();
            s.fs.used = used;
            s.fs.last = want;
        }
        win.set_zk(used);
        if (cur - want).abs() > 0.001 {
            win.window().dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: want });
            win.window().dispatch_event(WindowEvent::Resized { size: slint::LogicalSize::new(phys.width as f32 / want, phys.height as f32 / want) });
        }
    }
}

pub const C_FULL: usize = 163;
pub const C_WSIZE: usize = 164;

impl Ctl {
    pub fn toggle_full(&self) {
        let Some(w) = self.win.upgrade() else { return };
        let mut wm = self.shared.lock().unwrap().wm.clone();
        wm.toggle(w.window());
        {
            let mut s = self.shared.lock().unwrap();
            s.note.status = wm.note().into();
            s.wm = wm;
        }
        self.apply_font_scale(&w);
        self.show();
    }

    pub fn window_size_step(&self, d: i32) {
        let Some(w) = self.win.upgrade() else { return };
        let mut wm = self.shared.lock().unwrap().wm.clone();
        wm.step_size(d, w.window());
        {
            let mut s = self.shared.lock().unwrap();
            s.note.status = format!("Window size: {} (kept for the next start).", wm.size_text());
            s.wm = wm;
        }
        self.apply_font_scale(&w);
        self.show();
    }

    pub fn window_size_pick(&self, i: usize) {
        let choices = iq_ui::winmode::WinMode::choices();
        let Some(want) = choices.get(i).copied() else { return };
        let cur = self.shared.lock().unwrap().wm.size;
        let from = choices.iter().position(|c| *c == cur).unwrap_or(0);
        let steps = (i + choices.len() - from) % choices.len();
        for _ in 0..steps {
            self.shared.lock().unwrap().wm.step_size_choice(1);
        }
        if steps > 0 {
            self.window_size_step(0);
        }
        debug_assert_eq!(self.shared.lock().unwrap().wm.size, want);
    }

    pub fn seat_placed(&self, screen: i64) {
        if screen >= 0 {
            self.shared.lock().unwrap().wm.set_seat(screen);
        }
    }

    pub fn window_start(&self, win: &MainWindow) {
        let mut wm = self.shared.lock().unwrap().wm.clone();
        wm.start(win.window());
        if !wm.is_full && wm.seat.is_none() && wm.tile.is_none() {
            iq_ui::monitor::fit_on_screen(win.window());
        }
        self.shared.lock().unwrap().wm = wm;
        self.apply_font_scale(win);
        self.show();
    }

    pub fn window_remember(&self, win: &MainWindow) {
        self.shared.lock().unwrap().wm.remember(win.window());
    }

    pub fn base_scale(&self, win: &MainWindow) -> f32 {
        let b = self.shared.lock().unwrap().fs.base;
        if b > 0.0 { b } else { win.window().scale_factor() }
    }
}
