// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::rules::Color;
use std::rc::Rc;

pub const PRESETS: [(&str, &str, &[i64]); 7] = [
    ("Untimed", "untimed", &[]),
    ("Fischer 10+3", "fischer", &[10, 3]),
    ("Fischer 5+3", "fischer", &[5, 3]),
    ("Fischer 15+10", "fischer", &[15, 10]),
    ("Fischer 3+2", "fischer", &[3, 2]),
    ("30 minutes per game", "game", &[30]),
    ("40 moves in 90 minutes", "moves", &[40, 90]),
];

fn idx(c: Color) -> usize {
    if c == Color::W { 0 } else { 1 }
}

pub struct Clock {
    pub kind: String,
    pub args: Vec<i64>,
    now: Rc<dyn Fn() -> f64>,
    pub left: [f64; 2],
    pub moves: [i64; 2],
    pub running: Option<Color>,
    since: f64,
    pub flagged: Option<Color>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UciTimes {
    pub wtime: i64,
    pub btime: i64,
    pub winc: i64,
    pub binc: i64,
}

impl Clock {
    pub fn new(kind: &str, args: &[i64], now: Option<Rc<dyn Fn() -> f64>>) -> Clock {
        let now = now.unwrap_or_else(|| {
            let t0 = std::time::Instant::now();
            Rc::new(move || t0.elapsed().as_secs_f64() * 1000.0)
        });
        let base = match kind {
            "fischer" | "game" => args[0] * 60000,
            "moves" => args[1] * 60000,
            _ => 0,
        };
        Clock {
            kind: kind.into(),
            args: args.to_vec(),
            now,
            left: [base as f64; 2],
            moves: [0; 2],
            running: None,
            since: 0.0,
            flagged: None,
        }
    }

    pub fn timed(&self) -> bool {
        self.kind != "untimed"
    }

    pub fn increment_ms(&self) -> i64 {
        if self.kind == "fischer" { self.args[1] * 1000 } else { 0 }
    }

    pub fn start(&mut self, colour: Color) {
        if !self.timed() || self.flagged.is_some() {
            return;
        }
        self.running = Some(colour);
        self.since = (self.now)();
    }

    pub fn stop(&mut self) {
        if self.running.is_some() {
            self.charge();
            self.running = None;
        }
    }

    fn charge(&mut self) {
        let t = (self.now)();
        let c = self.running.expect("running");
        self.left[idx(c)] -= t - self.since;
        self.since = t;
        if self.left[idx(c)] <= 0.0 {
            self.left[idx(c)] = 0.0;
            if self.flagged.is_none() {
                self.flagged = Some(c);
            }
        }
    }

    pub fn remaining(&self, colour: Color) -> Option<f64> {
        if !self.timed() {
            return None;
        }
        if Some(colour) == self.running {
            return Some((self.left[idx(colour)] - ((self.now)() - self.since)).max(0.0));
        }
        Some(self.left[idx(colour)])
    }

    pub fn check_flag(&mut self) -> Option<Color> {
        if self.timed() && self.running.is_some() && self.flagged.is_none() {
            if self.remaining(self.running.unwrap()).unwrap() <= 0.0 {
                self.charge();
            }
        }
        self.flagged
    }

    pub fn moved(&mut self, colour: Color) -> Option<Color> {
        if !self.timed() {
            return None;
        }
        if self.running == Some(colour) {
            self.charge();
        }
        if self.flagged.is_some() {
            return self.flagged;
        }
        self.moves[idx(colour)] += 1;
        if self.kind == "fischer" {
            self.left[idx(colour)] += self.increment_ms() as f64;
        } else if self.kind == "moves" && self.moves[idx(colour)] % self.args[0] == 0 {
            self.left[idx(colour)] += (self.args[1] * 60000) as f64;
        }
        self.start(colour.opp());
        None
    }

    pub fn uci(&self) -> Option<UciTimes> {
        Some(UciTimes {
            wtime: self.remaining(Color::W)? as i64,
            btime: self.remaining(Color::B)? as i64,
            winc: self.increment_ms(),
            binc: self.increment_ms(),
        })
    }
}

pub fn fmt(ms: Option<f64>) -> String {
    let Some(ms) = ms else { return String::new() };
    let s = (ms / 1000.0).floor() as i64;
    if ms < 10000.0 {
        return format!("{}.{}", s, ((ms % 1000.0) as i64) / 100);
    }
    format!("{}:{:02}", s / 60, s % 60)
}
