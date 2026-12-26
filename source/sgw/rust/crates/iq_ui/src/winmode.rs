// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

pub const SIZES: [(u32, u32); 3] = [(1280, 720), (1600, 900), (1920, 1080)];

pub fn f11() -> String {
    char::from(slint::platform::Key::F11).to_string()
}

pub fn is_f11(text: &str, ctrl: bool, alt: bool) -> bool {
    !ctrl && !alt && text == f11()
}

#[derive(Clone, Debug, PartialEq)]
pub struct WinMode {
    game: String,
    pub full: bool,
    pub size: Option<(u32, u32)>,
    pub last: Option<(u32, u32)>,
    pub seat: Option<i64>,
    pub is_full: bool,
    pub tile: Option<iq_sgwplay::windows_here::Tile>,
}

fn file(game: &str) -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"));
    base.join("sgw").join(format!("window_{game}"))
}

fn parse_size(t: &str) -> Option<(u32, u32)> {
    let (w, h) = t.trim().split_once('x')?;
    let (w, h) = (w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?);
    (w >= 320 && h >= 240 && w <= 16384 && h <= 16384).then_some((w, h))
}

pub fn size_label(size: Option<(u32, u32)>) -> String {
    size.map_or_else(|| "Remember last size".into(), |(w, h)| format!("{w} x {h}"))
}

impl WinMode {
    pub fn load(game: &str) -> WinMode {
        let mut m = WinMode { game: game.into(), full: false, size: None, last: None, seat: None, is_full: false, tile: None };
        if let Ok(t) = std::fs::read_to_string(file(game)) {
            for line in t.lines() {
                match line.split_once('=') {
                    Some(("full", v)) => m.full = v.trim() == "1",
                    Some(("size", v)) => m.size = parse_size(v).filter(|s| SIZES.contains(s)),
                    Some(("last", v)) => m.last = parse_size(v),
                    _ => {}
                }
            }
        }
        m
    }

    pub fn save(&self) {
        if self.seat.is_some() {
            return;
        }
        let p = file(&self.game);
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let size = self.size.map_or_else(|| "last".into(), |(w, h)| format!("{w}x{h}"));
        let last = self.last.map_or_else(String::new, |(w, h)| format!("last={w}x{h}\n"));
        let _ = std::fs::write(p, format!("full={}\nsize={size}\n{last}", u8::from(self.full)));
    }

    pub fn choices() -> Vec<Option<(u32, u32)>> {
        std::iter::once(None).chain(SIZES.iter().copied().map(Some)).collect()
    }

    pub fn size_text(&self) -> String {
        size_label(self.size)
    }

    pub fn window_size(&self) -> Option<(u32, u32)> {
        self.size.or(self.last)
    }

    pub fn step_size_choice(&mut self, d: i32) {
        let c = Self::choices();
        let i = c.iter().position(|s| *s == self.size).unwrap_or(0) as i32;
        let n = c.len() as i32;
        self.size = c[((i + d.signum()) % n + n) as usize % c.len()];
        self.save();
    }

    pub fn set_seat(&mut self, screen: i64) {
        self.seat = Some(screen);
        self.is_full = false;
    }

    pub fn lobby(&mut self, screen: i64, w: &slint::Window) {
        let mon = if screen >= 0 { crate::monitor::rect_of(w, screen) } else { None };
        self.lobby_on(screen, mon, w);
    }

    pub fn lobby_window(&mut self, screen: i64, w: &slint::Window) {
        self.lobby(screen, w);
    }

    pub fn lobby_on(&mut self, screen: i64, mon: Option<(i32, i32, u32, u32)>, w: &slint::Window) {
        if self.is_full || is_full_now(w) {
            set_full(w, false, None);
        }
        self.is_full = false;
        if screen < 0 {
            self.seat = None;
            self.start(w);
            return;
        }
        self.seat = Some(screen);
        match mon {
            Some(m) => {
                let (x, y, ww, hh) = self.tile.unwrap_or_else(|| iq_sgwplay::windows_here::Tile::pair(0)).rect(m);
                w.set_size(slint::PhysicalSize::new(ww, hh));
                crate::monitor::move_to(w, x, y);
            }
            None => {
                if let Some((ww, hh)) = self.window_size() {
                    w.set_size(slint::PhysicalSize::new(ww, hh));
                }
            }
        }
    }

    pub fn start(&mut self, w: &slint::Window) {
        if self.seat.is_some() || matches!(iq_sgwplay::windows_here::start(self.tile), iq_sgwplay::windows_here::Start::Window(_)) {
            return;
        }
        if self.full {
            set_full(w, true, None);
            self.is_full = true;
        } else if let Some((ww, hh)) = self.window_size() {
            w.set_size(slint::PhysicalSize::new(ww, hh));
        }
    }

    pub fn step_size(&mut self, d: i32, w: &slint::Window) {
        self.step_size_choice(d);
        if !self.is_full && self.seat.is_none() {
            if let Some((ww, hh)) = self.window_size() {
                w.set_size(slint::PhysicalSize::new(ww, hh));
            }
        }
    }

    pub fn remember(&mut self, w: &slint::Window) {
        if self.is_full || self.seat.is_some() {
            return;
        }
        let s = w.size();
        self.remember_size(s.width, s.height);
    }

    pub fn remember_size(&mut self, width: u32, height: u32) {
        if self.is_full || self.seat.is_some() {
            return;
        }
        if width >= 320 && height >= 240 && self.last != Some((width, height)) {
            self.last = Some((width, height));
            self.save();
        }
    }

    pub fn toggle(&mut self, w: &slint::Window) -> bool {
        let on = !self.is_full;
        if on {
            self.remember(w);
        }
        set_full(w, on, self.seat.filter(|s| *s >= 0));
        self.is_full = on;
        if self.seat.is_none() {
            self.full = on;
            if !on {
                if let Some((ww, hh)) = self.window_size() {
                    w.set_size(slint::PhysicalSize::new(ww, hh));
                }
            }
            self.save();
        }
        on
    }

    pub fn key(&mut self, text: &str, ctrl: bool, alt: bool, w: &slint::Window) -> bool {
        if !is_f11(text, ctrl, alt) {
            return false;
        }
        self.toggle(w);
        true
    }

    pub fn note(&self) -> &'static str {
        if self.is_full {
            "Full screen: F11 for a window."
        } else {
            "A window: F11 for full screen."
        }
    }
}

pub fn set_full(w: &slint::Window, on: bool, screen: Option<i64>) {
    let s = if on { screen.unwrap_or_else(|| window_screen(w)).max(0) } else { -1 };
    if !crate::monitor::fullscreen_on(w, s) {
        w.set_fullscreen(on);
    }
}

pub fn is_full_now(w: &slint::Window) -> bool {
    use slint::winit_030::{winit, WinitWindowAccessor};
    w.with_winit_window(|ww: &winit::window::Window| ww.fullscreen().is_some()).unwrap_or_else(|| w.is_fullscreen())
}

pub fn toggle_window(w: &slint::Window) -> bool {
    let on = !is_full_now(w);
    set_full(w, on, None);
    on
}

pub fn window_screen(w: &slint::Window) -> i64 {
    let (p, sz) = (w.position(), w.size());
    if p.x == 0 && p.y == 0 {
        return 0;
    }
    let (cx, cy) = (p.x as i64 + sz.width as i64 / 2, p.y as i64 + sz.height as i64 / 2);
    iq_sgwplay::screens::monitors().iter().position(|m| cx >= m.x && cx < m.x + m.w && cy >= m.y && cy < m.y + m.h).map_or(0, |i| i as i64)
}

pub fn secondary_key(zoom: &mut crate::textzoom::TextZoom, main: &slint::Window, own: &slint::Window, text: &str, ctrl: bool, alt: bool) -> bool {
    if is_f11(text, ctrl, alt) {
        toggle_window(own);
        return true;
    }
    let used = zoom.key(text, ctrl, alt, main);
    if used {
        zoom.follow(own);
    }
    used
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_parse_and_cycle() {
        assert_eq!(parse_size("1600x900"), Some((1600, 900)));
        assert_eq!(parse_size(" 1280 x 720 "), Some((1280, 720)));
        assert_eq!(parse_size("10x10"), None);
        assert_eq!(parse_size("last"), None);
        let mut m = WinMode { game: "t".into(), full: false, size: None, last: None, seat: Some(0), is_full: true, tile: None };
        let mut seen = vec![m.size_text()];
        for _ in 0..4 {
            m.step_size_choice(1);
            seen.push(m.size_text());
        }
        assert_eq!(seen, ["Remember last size", "1280 x 720", "1600 x 900", "1920 x 1080", "Remember last size"]);
        m.step_size_choice(-1);
        assert_eq!(m.size, Some((1920, 1080)));
        assert!(is_f11(&f11(), false, false) && !is_f11(&f11(), true, false) && !is_f11("f", false, false));
    }
}
