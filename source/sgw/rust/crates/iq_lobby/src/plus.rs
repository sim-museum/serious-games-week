// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Task {
    pub name: String,
    pub detail: String,
}

impl Task {
    pub fn new(name: &str, detail: &str) -> Task {
        Task { name: name.into(), detail: detail.into() }
    }

    pub fn wire(&self) -> String {
        format!("{}|{}", self.name.replace('|', " "), self.detail.replace('|', " "))
    }

    pub fn from_wire(s: &str) -> Task {
        let (n, d) = s.split_once('|').unwrap_or((s, ""));
        Task::new(n.trim(), d.trim())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Controller {
    #[default]
    Unknown,
    Keyboard,
    Device { kind: String, calibrated: bool },
    Kind(String),
}

impl Controller {
    pub fn device(kind: &str, calibrated: bool) -> Controller {
        Controller::Device { kind: kind.into(), calibrated }
    }

    pub fn words(&self) -> String {
        match self {
            Controller::Unknown => String::new(),
            Controller::Keyboard => "keyboard".into(),
            Controller::Device { kind, calibrated: true } => format!("{kind}: calibrated"),
            Controller::Device { kind, calibrated: false } => format!("{kind}: not calibrated"),
            Controller::Kind(kind) => kind.clone(),
        }
    }

    pub fn ok(&self) -> bool {
        !matches!(self, Controller::Device { calibrated: false, .. })
    }

    pub fn calibratable(&self) -> bool {
        matches!(self, Controller::Device { .. } | Controller::Kind(_))
    }

    pub fn wire(&self) -> String {
        match self {
            Controller::Unknown => String::new(),
            Controller::Keyboard => "keyboard".into(),
            Controller::Device { kind, calibrated } => format!("{}{}", kind.replace(['+', '-', '?', '|', ',', ';', '='], " ").trim(), if *calibrated { '+' } else { '-' }),
            Controller::Kind(kind) => format!("{}?", kind.replace(['+', '-', '?', '|', ',', ';', '='], " ").trim()),
        }
    }

    pub fn from_wire(s: &str) -> Controller {
        let s = s.trim();
        match s {
            "" => Controller::Unknown,
            "keyboard" => Controller::Keyboard,
            _ if s.ends_with('+') => Controller::device(&s[..s.len() - 1], true),
            _ if s.ends_with('-') => Controller::device(&s[..s.len() - 1], false),
            _ if s.ends_with('?') => Controller::Kind(s[..s.len() - 1].to_string()),
            _ => Controller::device(s, false),
        }
    }
}

pub const SIZES: [(u32, u32); 4] = [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440)];

pub const TEXT: [f32; 6] = [0.8, 0.9, 1.0, 1.15, 1.3, 1.5];

#[derive(Clone, Debug, PartialEq)]
pub struct Display {
    pub full: bool,
    pub size: Option<(u32, u32)>,
    pub monitor: Option<usize>,
    pub view: String,
    pub text: f32,
}

impl Default for Display {
    fn default() -> Self {
        Display { full: false, size: None, monitor: None, view: String::new(), text: 1.0 }
    }
}

fn config_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"));
    base.join("sgw")
}

fn slug(s: &str) -> String {
    let t: String = s.trim().chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    if t.is_empty() { "player".into() } else { t }
}

fn parse_size(t: &str) -> Option<(u32, u32)> {
    let (w, h) = t.trim().split_once('x')?;
    let (w, h) = (w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?);
    (w >= 320 && h >= 240 && w <= 16384 && h <= 16384).then_some((w, h))
}

pub const ENV_FULL: &str = "SGW_DISPLAY_FULL";
pub const ENV_SIZE: &str = "SGW_DISPLAY_SIZE";
pub const ENV_MONITOR: &str = "SGW_DISPLAY_MONITOR";
pub const ENV_VIEW: &str = "SGW_DISPLAY_VIEW";
pub const ENV_TEXT: &str = "SGW_DISPLAY_TEXT";

impl Display {
    pub fn file(game: &str, player: &str) -> PathBuf {
        config_dir().join(format!("display_{}_{}", slug(game), slug(player)))
    }

    pub fn load(game: &str, player: &str) -> Display {
        let mut d = Display::default();
        if let Ok(t) = std::fs::read_to_string(Self::file(game, player)) {
            d.read(&t);
        }
        d
    }

    fn read(&mut self, t: &str) {
        for line in t.lines() {
            match line.split_once('=') {
                Some(("full", v)) => self.full = v.trim() == "1",
                Some(("size", v)) => self.size = parse_size(v),
                Some(("monitor", v)) => self.monitor = v.trim().parse().ok(),
                Some(("view", v)) => self.view = v.trim().into(),
                Some(("text", v)) => self.text = v.trim().parse::<f32>().ok().filter(|f| (0.5..=3.0).contains(f)).unwrap_or(1.0),
                _ => {}
            }
        }
    }

    pub fn text_of(&self) -> String {
        let size = self.size.map_or_else(|| "game".into(), |(w, h)| format!("{w}x{h}"));
        let mon = self.monitor.map_or_else(|| "auto".into(), |m| m.to_string());
        format!("full={}\nsize={size}\nmonitor={mon}\nview={}\ntext={}\n", u8::from(self.full), self.view, self.text)
    }

    pub fn save(&self, game: &str, player: &str) {
        let p = Self::file(game, player);
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, self.text_of());
    }

    pub fn env(&self) -> Vec<(String, String)> {
        let mut v = vec![(ENV_FULL.to_string(), if self.full { "1" } else { "0" }.to_string())];
        if let Some((w, h)) = self.size {
            v.push((ENV_SIZE.into(), format!("{w}x{h}")));
        }
        if let Some(m) = self.monitor {
            v.push((ENV_MONITOR.into(), m.to_string()));
        }
        if !self.view.is_empty() {
            v.push((ENV_VIEW.into(), self.view.clone()));
        }
        if (self.text - 1.0).abs() > 1e-3 {
            v.push((ENV_TEXT.into(), format!("{}", self.text)));
        }
        v
    }

    pub fn from_env() -> Option<Display> {
        let full = std::env::var(ENV_FULL).ok()?;
        let mut d = Display { full: full.trim() == "1", ..Default::default() };
        d.size = std::env::var(ENV_SIZE).ok().and_then(|s| parse_size(&s));
        d.monitor = std::env::var(ENV_MONITOR).ok().and_then(|s| s.trim().parse().ok());
        d.view = std::env::var(ENV_VIEW).unwrap_or_default();
        d.text = std::env::var(ENV_TEXT).ok().and_then(|s| s.trim().parse::<f32>().ok()).filter(|f| (0.5..=3.0).contains(f)).unwrap_or(1.0);
        Some(d)
    }

    pub fn summary(&self, views: &[(String, String)], monitors: &[String]) -> String {
        let mut s = if self.full { "Full screen".to_string() } else { format!("Window {}", self.size.map_or_else(|| "(the game's size)".into(), |(w, h)| format!("{w} x {h}"))) };
        if let Some(m) = self.monitor {
            s.push_str(&format!(" on {}", monitors.get(m).cloned().unwrap_or_else(|| format!("Monitor {}", m + 1))));
        }
        if let Some((_, w)) = views.iter().find(|(k, _)| *k == self.view) {
            s.push_str(&format!(", {w}"));
        }
        if (self.text - 1.0).abs() > 1e-3 {
            s.push_str(&format!(", text {}%", (self.text * 100.0).round()));
        }
        s
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayRow {
    Who,
    Mode,
    Size,
    Monitor,
    View,
    Text,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayPanel {
    pub game: String,
    pub players: Vec<String>,
    pub at_player: usize,
    pub display: Display,
    pub views: Vec<(String, String)>,
    pub monitors: Vec<String>,
    pub at: usize,
    pub open: bool,
    pub no_text: bool,
}

impl DisplayPanel {
    pub fn new(game: &str, players: &[String], views: Vec<(String, String)>, monitors: Vec<String>) -> DisplayPanel {
        let first = players.first().cloned().unwrap_or_default();
        DisplayPanel { game: game.into(), players: players.to_vec(), display: Display::load(game, &first), views, monitors, ..Default::default() }
    }

    pub fn player(&self) -> String {
        self.players.get(self.at_player).cloned().unwrap_or_default()
    }

    pub fn rows(&self) -> Vec<DisplayRow> {
        let mut v = vec![];
        if self.players.len() > 1 {
            v.push(DisplayRow::Who);
        }
        v.push(DisplayRow::Mode);
        v.push(DisplayRow::Size);
        if self.monitors.len() > 1 {
            v.push(DisplayRow::Monitor);
        }
        if !self.views.is_empty() {
            v.push(DisplayRow::View);
        }
        if !self.no_text {
            v.push(DisplayRow::Text);
        }
        v
    }

    pub fn lines(&self) -> Vec<(String, String)> {
        let d = &self.display;
        self.rows()
            .into_iter()
            .map(|r| match r {
                DisplayRow::Who => ("For".into(), self.player()),
                DisplayRow::Mode => ("Screen".into(), if d.full { "Full screen" } else { "Window" }.into()),
                DisplayRow::Size => ("Window size".into(), d.size.map_or_else(|| "the game's own".into(), |(w, h)| format!("{w} x {h}"))),
                DisplayRow::Monitor => ("Monitor".into(), d.monitor.and_then(|m| self.monitors.get(m).cloned()).unwrap_or_else(|| "where it opens".into())),
                DisplayRow::View => ("View at the start".into(), self.views.iter().find(|(k, _)| *k == d.view).or(self.views.first()).map(|(_, w)| w.clone()).unwrap_or_default()),
                DisplayRow::Text => ("Text size".into(), format!("{}%", (d.text * 100.0).round())),
            })
            .collect()
    }

    pub fn open(&mut self) {
        self.open = true;
        self.at = 0;
    }

    pub fn close(&mut self) {
        self.display.save(&self.game, &self.player());
        self.open = false;
    }

    pub fn move_row(&mut self, d: i32) {
        let n = self.rows().len() as i32;
        self.at = (((self.at as i32 + d) % n + n) % n) as usize;
    }

    pub fn step(&mut self, row: usize, d: i32) {
        let Some(r) = self.rows().get(row).copied() else { return };
        let wrap = |i: i32, n: usize| -> usize { ((i % n as i32 + n as i32) % n as i32) as usize };
        let d = d.signum();
        match r {
            DisplayRow::Who => {
                self.display.save(&self.game, &self.player());
                self.at_player = wrap(self.at_player as i32 + d, self.players.len());
                self.display = Display::load(&self.game, &self.player());
            }
            DisplayRow::Mode => self.display.full = !self.display.full,
            DisplayRow::Size => {
                let c: Vec<Option<(u32, u32)>> = std::iter::once(None).chain(SIZES.iter().copied().map(Some)).collect();
                let i = c.iter().position(|s| *s == self.display.size).unwrap_or(0) as i32;
                self.display.size = c[wrap(i + d, c.len())];
            }
            DisplayRow::Monitor => {
                let n = self.monitors.len() + 1;
                let i = self.display.monitor.map_or(0, |m| m + 1) as i32;
                let j = wrap(i + d, n);
                self.display.monitor = (j > 0).then(|| j - 1);
            }
            DisplayRow::View => {
                let i = self.views.iter().position(|(k, _)| *k == self.display.view).unwrap_or(0) as i32;
                self.display.view = self.views[wrap(i + d, self.views.len())].0.clone();
            }
            DisplayRow::Text => {
                let i = TEXT.iter().position(|t| (t - self.display.text).abs() < 1e-3).unwrap_or(2) as i32;
                self.display.text = TEXT[wrap(i + d, TEXT.len())];
            }
        }
    }

    pub fn summary(&self) -> String {
        self.display.summary(&self.views, &self.monitors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_words_and_wire() {
        assert_eq!(Controller::Keyboard.words(), "keyboard");
        assert_eq!(Controller::device("wheel", true).words(), "wheel: calibrated");
        assert_eq!(Controller::device("gamepad", false).words(), "gamepad: not calibrated");
        for c in [Controller::Unknown, Controller::Keyboard, Controller::device("wheel", true), Controller::device("joystick", false), Controller::Kind("gamepad".into())] {
            assert_eq!(Controller::from_wire(&c.wire()), c);
        }
        assert!(!Controller::device("pad", false).ok() && Controller::Keyboard.ok() && !Controller::Keyboard.calibratable());
        assert_eq!(Task::from_wire(&Task::new("Race", "Coast road, 5 laps").wire()), Task::new("Race", "Coast road, 5 laps"));
    }

    #[test]
    fn the_display_panel_steps_saves_and_gives_the_environment() {
        let dir = std::env::temp_dir().join(format!("iq_lobby_display_{}", std::process::id()));
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
        let views = vec![("".to_string(), "the game's own view".to_string()), ("cockpit".into(), "cockpit view".into()), ("chase".into(), "chase view".into())];
        let mons = vec!["Monitor 1 (1920 x 1080)".to_string(), "Monitor 2 (2560 x 1440)".to_string()];
        let mut p = DisplayPanel::new("Sim Racing", &["Ann".into(), "Bo".into()], views.clone(), mons.clone());
        assert_eq!(p.rows(), vec![DisplayRow::Who, DisplayRow::Mode, DisplayRow::Size, DisplayRow::Monitor, DisplayRow::View, DisplayRow::Text]);
        p.open();
        p.step(1, 1);
        p.step(2, 1);
        p.step(2, 1);
        p.step(3, 1);
        p.step(3, 1);
        p.step(4, 1);
        p.step(5, 1);
        assert_eq!(p.display, Display { full: true, size: Some((1600, 900)), monitor: Some(1), view: "cockpit".into(), text: 1.15 });
        assert_eq!(p.lines()[3], ("Monitor".to_string(), mons[1].clone()));
        assert_eq!(p.summary(), "Full screen on Monitor 2 (2560 x 1440), cockpit view, text 115%");
        p.step(0, 1);
        assert_eq!((p.player().as_str(), p.display.clone()), ("Bo", Display::default()));
        p.step(0, 1);
        assert_eq!(p.display.view, "cockpit");
        p.close();
        let d = Display::load("Sim Racing", "Ann");
        assert_eq!(d, p.display);
        let env = d.env();
        assert!(env.contains(&(ENV_SIZE.into(), "1600x900".into())) && env.contains(&(ENV_VIEW.into(), "cockpit".into())) && env.contains(&(ENV_FULL.into(), "1".into())));
        let _ = std::fs::remove_dir_all(dir);
    }
}
