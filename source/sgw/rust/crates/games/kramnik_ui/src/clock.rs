// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    Untimed,
    Fischer(u32, u32),
    Game(u32),
    Moves(u32, u32),
}

pub const DEFAULT_PRESET: usize = 1;

pub const PRESETS: [(&str, Control); 7] = [
    ("Untimed", Control::Untimed),
    ("10 minutes + 3 seconds a move", Control::Fischer(10, 3)),
    ("5 minutes + 3 seconds a move", Control::Fischer(5, 3)),
    ("15 minutes + 10 seconds a move", Control::Fischer(15, 10)),
    ("3 minutes + 2 seconds a move", Control::Fischer(3, 2)),
    ("30 minutes per game", Control::Game(30)),
    ("40 moves in 90 minutes", Control::Moves(40, 90)),
];

pub type Sides = [Control; 2];

pub fn handicap_start(c: Control) -> (u32, u32) {
    match c {
        Control::Fischer(b, i) => (b, i),
        _ => (10, 3),
    }
}

pub const HANDICAP: usize = PRESETS.len();

pub fn handicap_sides(h: [u32; 4]) -> Sides {
    let h = clamp_handicap(h);
    [Control::Fischer(h[0], h[1]), Control::Fischer(h[2], h[3])]
}

pub fn clamp_handicap(h: [u32; 4]) -> [u32; 4] {
    let m = |x: u32| x.clamp(HANDICAP_MINUTES.0, HANDICAP_MINUTES.1);
    let s = |x: u32| x.clamp(HANDICAP_SECONDS.0, HANDICAP_SECONDS.1);
    [m(h[0]), s(h[1]), m(h[2]), s(h[3])]
}

pub fn handicap_label(s: Sides) -> String {
    format!("Time handicap: White {}, Black {}", short(s[0]), short(s[1]))
}

pub const HANDICAP_MINUTES: (u32, u32) = (1, 180);
pub const HANDICAP_SECONDS: (u32, u32) = (0, 60);

pub fn short(c: Control) -> String {
    match c {
        Control::Untimed => "untimed".into(),
        Control::Fischer(b, i) => format!("{b} min + {i} s"),
        Control::Game(b) => format!("{b} min"),
        Control::Moves(n, b) => format!("{n} moves in {b} min"),
    }
}

pub fn words(c: Control) -> String {
    match c {
        Control::Fischer(b, i) => format!("{b} minute{} + {i} second{} a move", if b == 1 { "" } else { "s" }, if i == 1 { "" } else { "s" }),
        Control::Game(b) => format!("{b} minutes per game"),
        Control::Moves(n, b) => format!("{n} moves in {b} minutes"),
        Control::Untimed => "untimed".into(),
    }
}

pub fn handicap_line(s: Sides) -> Option<String> {
    (s[0] != s[1]).then(|| format!("Time handicap: White {}, Black {}.", words(s[0]), words(s[1])))
}

pub fn pgn_time_control(c: Control) -> String {
    match c {
        Control::Untimed => "-".into(),
        Control::Fischer(b, i) => format!("{}+{}", b * 60, i),
        Control::Game(b) => format!("{}", b * 60),
        Control::Moves(n, b) => format!("{}/{}", n, b * 60),
    }
}

pub fn handicap_tags(s: Sides) -> Vec<(String, String)> {
    if s[0] == s[1] {
        return vec![];
    }
    vec![("WhiteTimeControl".into(), pgn_time_control(s[0])), ("BlackTimeControl".into(), pgn_time_control(s[1]))]
}

#[derive(Clone, Debug)]
pub struct Clock {
    pub control: Control,
    pub sides: Sides,
    left: [f64; 2],
    moves: [u32; 2],
    running: Option<usize>,
    since: f64,
    flagged: Option<usize>,
    held: Option<usize>,
}

impl Clock {
    pub fn new(control: Control) -> Clock {
        Clock::with_sides([control; 2])
    }

    pub fn with_sides(sides: Sides) -> Clock {
        let base = |c: Control| {
            (match c {
                Control::Untimed => 0,
                Control::Fischer(b, _) | Control::Game(b) => b * 60000,
                Control::Moves(_, b) => b * 60000,
            }) as f64
        };
        Clock {
            control: sides[0],
            sides,
            left: [base(sides[0]), base(sides[1])],
            moves: [0; 2],
            running: None,
            since: 0.0,
            flagged: None,
            held: None,
        }
    }

    pub fn timed(&self) -> bool {
        self.sides.iter().any(|c| *c != Control::Untimed)
    }

    pub fn handicap(&self) -> bool {
        self.sides[0] != self.sides[1]
    }

    pub fn increment_ms(&self) -> i64 {
        self.increment_ms_of(0)
    }

    pub fn increment_ms_of(&self, c: usize) -> i64 {
        match self.sides[c] {
            Control::Fischer(_, inc) => inc as i64 * 1000,
            _ => 0,
        }
    }

    pub fn snapshot(&self) -> ([f64; 2], [u32; 2]) {
        (self.left, self.moves)
    }

    pub fn restore(&mut self, left: [f64; 2], moves: [u32; 2]) {
        self.left = left;
        self.moves = moves;
    }

    pub fn set_left(&mut self, c: usize, ms: f64, now: f64) {
        if !self.timed() {
            return;
        }
        self.left[c] = ms.max(0.0);
        if self.running == Some(c) {
            self.since = now;
        }
        if self.flagged == Some(c) && ms > 0.0 {
            self.flagged = None;
        }
    }

    pub fn pause(&mut self, now: f64) {
        if let Some(c) = self.running {
            self.charge(now);
            if self.flagged.is_none() {
                self.running = None;
                self.held = Some(c);
            }
        }
    }

    pub fn resume(&mut self, now: f64) {
        if let Some(c) = self.held.take() {
            self.start(c, now);
        }
    }

    pub fn paused(&self) -> bool {
        self.held.is_some()
    }

    pub fn low(&self, c: usize, now: f64) -> u8 {
        match self.remaining(c, now) {
            Some(ms) if ms < 10_000.0 => 2,
            Some(ms) if ms < 30_000.0 => 1,
            _ => 0,
        }
    }

    pub fn running(&self) -> Option<usize> {
        self.running
    }

    pub fn start(&mut self, c: usize, now: f64) {
        if !self.timed() || self.flagged.is_some() {
            return;
        }
        self.running = Some(c);
        self.since = now;
    }

    pub fn stop(&mut self, now: f64) {
        if self.running.is_some() {
            self.charge(now);
            self.running = None;
        }
    }

    fn charge(&mut self, now: f64) {
        let c = self.running.unwrap();
        self.left[c] -= now - self.since;
        self.since = now;
        if self.left[c] <= 0.0 {
            self.left[c] = 0.0;
            self.flagged.get_or_insert(c);
        }
    }

    pub fn remaining(&self, c: usize, now: f64) -> Option<f64> {
        if !self.timed() {
            return None;
        }
        Some(if self.running == Some(c) { (self.left[c] - (now - self.since)).max(0.0) } else { self.left[c] })
    }

    pub fn check_flag(&mut self, now: f64) -> Option<usize> {
        if let Some(c) = self.running {
            if self.timed() && self.flagged.is_none() && self.remaining(c, now).unwrap_or(1.0) <= 0.0 {
                self.charge(now);
            }
        }
        self.flagged
    }

    pub fn moved(&mut self, c: usize, now: f64) -> Option<usize> {
        if !self.timed() {
            return None;
        }
        if self.running == Some(c) {
            self.charge(now);
        }
        if self.flagged.is_some() {
            return self.flagged;
        }
        self.moves[c] += 1;
        match self.sides[c] {
            Control::Fischer(_, inc) => self.left[c] += inc as f64 * 1000.0,
            Control::Moves(n, base) if self.moves[c] % n == 0 => self.left[c] += base as f64 * 60000.0,
            _ => {}
        }
        self.start(1 - c, now);
        None
    }
}

pub fn kind_args(c: Control) -> (&'static str, Vec<i64>) {
    match c {
        Control::Untimed => ("untimed", vec![]),
        Control::Fischer(b, i) => ("fischer", vec![b as i64, i as i64]),
        Control::Game(b) => ("game", vec![b as i64]),
        Control::Moves(n, b) => ("moves", vec![n as i64, b as i64]),
    }
}

pub fn from_kind_args(kind: &str, args: &[i64]) -> Control {
    let a = |i: usize| args.get(i).copied().unwrap_or(0).max(0) as u32;
    match kind {
        "fischer" => Control::Fischer(a(0), a(1)),
        "game" => Control::Game(a(0)),
        "moves" => Control::Moves(a(0), a(1)),
        _ => Control::Untimed,
    }
}

pub fn fmt(ms: Option<f64>) -> String {
    let Some(ms) = ms else { return String::new() };
    let s = (ms / 1000.0) as i64;
    if ms < 10000.0 { format!("{}.{}", s, ((ms as i64) % 1000) / 100) } else { format!("{}:{:02}", s / 60, s % 60) }
}

