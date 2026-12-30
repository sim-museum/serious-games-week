// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

pub fn allowance() -> Duration {
    Duration::from_millis(std::env::var("SGW_RECONNECT_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(30_000))
}

pub fn allowance_words() -> String {
    let s = allowance().as_secs_f64();
    if s >= 1.0 && (s - s.round()).abs() < 1e-9 { format!("{} second{}", s as u64, if s as u64 == 1 { "" } else { "s" }) } else { format!("{s:.1} seconds") }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Left {
    pub name: String,
    pub colour: String,
    pub at: String,
    pub move_no: usize,
    pub host: bool,
    pub lost: bool,
}

impl Left {
    pub fn who(&self) -> String {
        if self.name.trim().is_empty() { "The other player".into() } else { self.name.trim().to_string() }
    }

    pub fn line(&self) -> String {
        let role = if self.host { ", who was hosting this game," } else { "" };
        let col = if self.colour.is_empty() { String::new() } else { format!(" ({})", self.colour) };
        if self.lost {
            format!("{}{col}{role} lost the connection at {}, at move {}, and did not come back within {}.", self.who(), self.at, self.move_no, allowance_words())
        } else {
            format!("{}{col}{role} left at {}, at move {}.", self.who(), self.at, self.move_no)
        }
    }

    pub fn record_note(&self) -> String {
        format!("{} {} at move {}; computer opponent continued", self.who(), if self.lost { "lost the connection" } else { "left" }, self.move_no)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leaving {
    pub left: Left,
    pub until: Option<Instant>,
    pub next_try: Option<Instant>,
    pub sel: usize,
}

impl Leaving {
    pub fn now(left: Left) -> Leaving {
        Leaving { left, until: None, next_try: None, sel: 0 }
    }

    pub fn lost(mut left: Left, guest: bool) -> Leaving {
        left.lost = true;
        let now = Instant::now();
        Leaving { left, until: Some(now + allowance()), next_try: guest.then_some(now + Duration::from_millis(500)), sel: 0 }
    }

    pub fn waiting(&self) -> bool {
        self.until.is_some()
    }

    pub fn prompt_up(&self) -> bool {
        self.until.is_none()
    }

    pub fn expire(&mut self, now: Instant) -> bool {
        if self.until.is_some_and(|u| now >= u) {
            self.until = None;
            self.next_try = None;
            return true;
        }
        false
    }

    pub fn seconds_left(&self, now: Instant) -> u64 {
        self.until.map_or(0, |u| u.saturating_duration_since(now).as_secs_f64().ceil() as u64)
    }

    pub fn waiting_text(&self, now: Instant) -> String {
        format!(
            "{} lost the connection at {} (move {}). Waiting {} more second{} for them to come back; the clocks stand.",
            self.left.who(),
            self.left.at,
            self.left.move_no,
            self.seconds_left(now),
            if self.seconds_left(now) == 1 { "" } else { "s" }
        )
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    pub left: Left,
    pub computer: String,
    pub board: String,
    pub clocks: String,
    pub rated: String,
    pub quit: String,
}

pub fn prompt_text(o: &Offer) -> (String, String) {
    let l = &o.left;
    let title = if l.lost { format!("{} lost the connection", l.who()) } else { format!("{} has left the game", l.who()) };
    let mut t = l.line();
    if l.host {
        t.push_str(" Every move is on your board too, so the game can go on here without the host.");
    }
    t.push_str("\n\n");
    let board = if o.board.is_empty() { String::new() } else { format!(", on {}", o.board) };
    t.push_str(&format!("Continue against a computer player: {} plays {} from this position, move {}{board}.", o.computer, if l.colour.is_empty() { "the other side".into() } else { l.colour.clone() }, l.move_no));
    for s in [&o.clocks, &o.rated] {
        if !s.is_empty() {
            t.push(' ');
            t.push_str(s);
        }
    }
    t.push_str(&format!(" The game record notes that {} left and the computer continued.", l.who()));
    t.push_str("\n\n");
    t.push_str(if o.quit.is_empty() { "Quit to the menu: this game ends here, and the lobby opens." } else { &o.quit });
    (title, t)
}

pub fn button_texts() -> (String, String) {
    ("Continue against a computer player (C)".into(), "Quit to the menu (Q)".into())
}

pub fn keys_line(pad: bool) -> String {
    if pad { "D-pad left/right to move, A to press.".into() } else { "Keys: Left / Right to move, Enter to press, C continue, Q quit.".into() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAct {
    Move,
    Press,
    Continue,
    Quit,
    Nothing,
}

pub fn key_act(text: &str) -> KeyAct {
    const LEFT: char = '\u{F702}';
    const RIGHT: char = '\u{F703}';
    const UP: char = '\u{F700}';
    const DOWN: char = '\u{F701}';
    const BACKTAB: char = '\u{19}';
    match text {
        "\n" | "\r" | " " => KeyAct::Press,
        "c" | "C" => KeyAct::Continue,
        "q" | "Q" => KeyAct::Quit,
        "\t" => KeyAct::Move,
        t if t.chars().count() == 1 && matches!(t.chars().next(), Some(LEFT | RIGHT | UP | DOWN | BACKTAB)) => KeyAct::Move,
        _ => KeyAct::Nothing,
    }
}

pub fn pad_act(name: &str) -> KeyAct {
    match name {
        "left" | "right" | "up" | "down" | "lb" | "rb" => KeyAct::Move,
        "a" => KeyAct::Press,
        _ => KeyAct::Nothing,
    }
}

