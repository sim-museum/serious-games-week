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

#[cfg(test)]
mod tests {
    use super::*;

    fn ann(lost: bool, host: bool) -> Left {
        Left { name: "Ann".into(), colour: "Black".into(), at: "21:04".into(), move_no: 12, host, lost }
    }

    #[test]
    fn the_offer_says_who_when_and_at_which_move() {
        let o = Offer { left: ann(false, false), computer: "Daniel (1500)".into(), clocks: "The clocks go on as they stood.".into(), rated: "The game stays unrated.".into(), ..Default::default() };
        let (title, text) = prompt_text(&o);
        assert_eq!(title, "Ann has left the game");
        assert!(text.starts_with("Ann (Black) left at 21:04, at move 12."), "{text}");
        assert!(text.contains("Continue against a computer player: Daniel (1500) plays Black from this position, move 12."), "{text}");
        assert!(text.contains("The clocks go on as they stood. The game stays unrated."), "{text}");
        assert!(text.contains("Quit to the menu: this game ends here"), "{text}");
        assert_eq!(ann(false, false).record_note(), "Ann left at move 12; computer opponent continued");
    }

    #[test]
    fn a_lost_host_is_named_with_the_allowance() {
        let o = Offer { left: ann(true, true), computer: "the computer".into(), board: "the same 7 x 7 board".into(), ..Default::default() };
        let (title, text) = prompt_text(&o);
        assert_eq!(title, "Ann lost the connection");
        assert!(text.contains("who was hosting this game, lost the connection at 21:04, at move 12, and did not come back within"), "{text}");
        assert!(text.contains("without the host") && text.contains("on the same 7 x 7 board."), "{text}");
    }

    #[test]
    fn keys_only_for_a_keyboard_player_and_escape_does_nothing() {
        assert!(!keys_line(false).contains("D-pad") && keys_line(true).starts_with("D-pad"));
        assert!(!keys_line(true).contains("Enter") && !keys_line(true).contains("Keys"), "a pad player reads no key: {}", keys_line(true));
        assert_eq!(key_act("\u{1b}"), KeyAct::Nothing);
        assert_eq!(key_act("c"), KeyAct::Continue);
        assert_eq!(key_act("Q"), KeyAct::Quit);
        assert_eq!(key_act("\u{F703}"), KeyAct::Move);
        assert_eq!(key_act("\n"), KeyAct::Press);
        assert_eq!(pad_act("b"), KeyAct::Nothing, "B does not quit either");
    }

    #[test]
    fn waiting_runs_out_into_the_offer() {
        let mut l = Leaving::lost(ann(false, false), true);
        assert!(l.waiting() && l.left.lost && l.next_try.is_some());
        assert!(!l.expire(Instant::now()));
        assert!(l.expire(Instant::now() + allowance() + Duration::from_millis(1)));
        assert!(l.prompt_up() && l.next_try.is_none());
    }
}
