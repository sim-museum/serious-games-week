// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const EVEN: f64 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lean {
    Even,
    Over,
    Under,
}

impl Lean {
    pub fn code(self) -> i32 {
        match self {
            Lean::Even => 0,
            Lean::Over => 1,
            Lean::Under => 2,
        }
    }
}

pub fn lean(real: f64, thinks: f64) -> Lean {
    let d = thinks - real;
    if d > EVEN {
        Lean::Over
    } else if d < -EVEN {
        Lean::Under
    } else {
        Lean::Even
    }
}

pub fn random_share(players_in: usize) -> f64 {
    1.0 / players_in.max(1) as f64
}

pub fn points(real: f64, thinks: f64) -> i64 {
    ((thinks - real) * 100.0).round().abs() as i64
}

pub fn words(real: f64, thinks: f64) -> String {
    let p = points(real, thinks);
    match lean(real, thinks) {
        Lean::Over => format!("\u{25b2} over-confident by {p} point{}", if p == 1 { "" } else { "s" }),
        Lean::Under => format!("\u{25bc} under-confident by {p} point{}", if p == 1 { "" } else { "s" }),
        Lean::Even => "\u{25cf} about right".to_string(),
    }
}

pub fn words_plain(real: f64, thinks: f64) -> String {
    let p = points(real, thinks);
    match lean(real, thinks) {
        Lean::Over => format!("over by {p}"),
        Lean::Under => format!("under by {p}"),
        Lean::Even => "about right".to_string(),
    }
}

pub fn figures(real: Option<f64>, thinks: Option<f64>, random: Option<f64>) -> String {
    let pc = |v: f64| format!("{:.0}%", v * 100.0);
    let mut v = vec![];
    if let Some(r) = real {
        v.push(format!("really {}", pc(r)));
    }
    if let Some(t) = thinks {
        v.push(format!("thinks {}", pc(t)));
    }
    if let Some(r) = random {
        v.push(format!("random hand {}", pc(r)));
    }
    v.join(" \u{b7} ")
}

pub fn street_letter(street: &str) -> &'static str {
    match street {
        "Flop" => "F",
        "Turn" => "T",
        "River" => "R",
        _ => "P",
    }
}

pub const LEGEND: &str = "Dot: how strong the hand really is. Ring: how strong the player thinks it is (from the betting). Tick: what a random hand would have. Red with \u{25b2}: thinks it is stronger than it is. Blue with \u{25bc}: thinks it is weaker. F T R: the same gap on the flop, turn and river.";

