// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use iq_common::files::{Event, FileBrowser};
use slint::platform::{Key, WindowEvent};

pub const COMMON_KEYS: &str = "In every game of the suite\n\
F1  this card      Tab (hold)  who is playing      Esc  game menu (a dialog closes first)\n\
Enter  chat in a network game      Ctrl+K  search every command      Numpad 1-9  zoom";

pub const COMMON_PAD_GRID: &str = "On the pad, in every game\n\
Start  game menu      Back  this card      LB + RB  who is playing      Y  the next screen\n\
R3  pick with the pad: a 3x3 grid on your screen; D-pad: choose square   A: points in square   D-pad: choose point   A: press it\n\
L3  finer grid inside the square      B  back one level (on the first grid: stop picking)      the sticks are not used\n\
In a menu or dialog:  D-pad  choose      A  use      B  close      Start  OK";

pub fn card_grid(game_lines: &str) -> String {
    format!("{}\n\n{COMMON_KEYS}\n\n{COMMON_PAD_GRID}", game_lines.trim_end())
}

pub fn card_keys(game_keys: &str) -> String {
    format!("{}\n\n{COMMON_KEYS}", game_keys.trim_end())
}

pub fn card_pad(game_pad: &str) -> String {
    format!("{}\n\n{COMMON_PAD_GRID}", game_pad.trim_end())
}

pub fn card_for(game_keys: &str, game_pad: &str, pad: bool) -> String {
    if pad { card_pad(game_pad) } else { card_keys(game_keys) }
}

pub fn card_kind(game_keys: &str, game_pad: &str, kind: iq_pad::InputKind) -> String {
    card_for(game_keys, game_pad, kind.is_pad())
}

pub const WHO_FOR: Duration = Duration::from_secs(3);

pub type LbRb = (Option<Instant>, Option<Instant>);

pub fn lbrb_pair(state: &mut LbRb, name: &str, repeat: bool, now: Instant) -> bool {
    match name {
        "lb" if !repeat => state.0 = Some(now),
        "rb" if !repeat => state.1 = Some(now),
        _ => return false,
    }
    if let (Some(a), Some(b)) = *state {
        if a.max(b) - a.min(b) < Duration::from_millis(500) {
            *state = (None, None);
            return true;
        }
    }
    false
}

pub fn step_of(name: &str) -> Option<i64> {
    match name {
        "up" => Some(-1),
        "down" => Some(1),
        "lt" => Some(-8),
        "rt" => Some(8),
        _ => None,
    }
}

pub fn step_row(cur: Option<usize>, n: usize, name: &str) -> Option<usize> {
    let step = step_of(name)?;
    if n == 0 {
        return None;
    }
    Some(match cur {
        Some(c) => (c as i64 + step).clamp(0, n as i64 - 1) as usize,
        None => 0,
    })
}

pub fn send_key(w: &slint::Window, k: Key, shift: bool) {
    let text: slint::SharedString = String::from(char::from(k)).into();
    let sh: slint::SharedString = String::from(char::from(Key::Shift)).into();
    if shift {
        w.dispatch_event(WindowEvent::KeyPressed { text: sh.clone() });
    }
    w.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    w.dispatch_event(WindowEvent::KeyReleased { text });
    if shift {
        w.dispatch_event(WindowEvent::KeyReleased { text: sh });
    }
}

pub fn send_tab(w: &slint::Window, back: bool) {
    let sh: slint::SharedString = String::from(char::from(Key::Shift)).into();
    if back {
        w.dispatch_event(WindowEvent::KeyPressed { text: sh.clone() });
    }
    w.dispatch_event(WindowEvent::KeyPressed { text: "\t".into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: "\t".into() });
    if back {
        w.dispatch_event(WindowEvent::KeyReleased { text: sh });
    }
}

#[derive(Debug, PartialEq)]
pub enum FbPad {
    Event(Event),
    Cancel,
}

pub fn fb_pad(b: &FileBrowser, name: &str) -> Option<FbPad> {
    if b.confirm_text().is_some() {
        return match name {
            "a" | "start" => Some(FbPad::Event(Event::ConfirmYes)),
            "b" => Some(FbPad::Event(Event::ConfirmNo)),
            _ => None,
        };
    }
    Some(match name {
        "up" => FbPad::Event(Event::Navigate(-1)),
        "down" => FbPad::Event(Event::Navigate(1)),
        "lt" => FbPad::Event(Event::Navigate(-8)),
        "rt" => FbPad::Event(Event::Navigate(8)),
        "left" | "lb" => FbPad::Event(Event::Up),
        "a" => FbPad::Event(Event::Activate),
        "start" => FbPad::Event(Event::Accept),
        "b" => FbPad::Cancel,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lbrb_needs_both_within_half_a_second() {
        let t = Instant::now();
        let mut s: LbRb = (None, None);
        assert!(!lbrb_pair(&mut s, "lb", false, t));
        assert!(lbrb_pair(&mut s, "rb", false, t + Duration::from_millis(200)));
        assert!(!lbrb_pair(&mut s, "lb", false, t));
        assert!(!lbrb_pair(&mut s, "rb", false, t + Duration::from_secs(2)));
        assert!(!lbrb_pair(&mut s, "rb", true, t), "a repeat is no press");
    }

    #[test]
    fn steps_stay_in_the_list() {
        assert_eq!(step_row(None, 5, "down"), Some(0));
        assert_eq!(step_row(Some(4), 5, "down"), Some(4));
        assert_eq!(step_row(Some(2), 5, "up"), Some(1));
        assert_eq!(step_row(Some(0), 20, "rt"), Some(8));
        assert_eq!(step_row(Some(0), 0, "down"), None);
        assert_eq!(step_row(Some(0), 5, "a"), None);
    }

    #[test]
    fn the_card_ends_with_the_common_lines() {
        let c = card_grid("Game lines\n");
        assert!(c.starts_with("Game lines\n\nIn every game of the suite"));
        assert!(c.contains("LB + RB  who is playing") && c.contains("R3  pick with the pad"));
    }

    #[test]
    fn a_keyboard_players_card_names_no_pad_button() {
        let k = card_for("Keys: click", "Pad: A  pick", false);
        assert!(k.starts_with("Keys: click\n\nIn every game of the suite") && k.contains("F1  this card"), "{k}");
        for pad_word in ["Pad", "the pad", "R3", "LB", "Start  game menu", "D-pad"] {
            assert!(!k.contains(pad_word), "{pad_word} on a keyboard card: {k}");
        }
        let p = card_for("Keys: click", "Pad: A  pick", true);
        assert!(p.starts_with("Pad: A  pick\n\nOn the pad, in every game") && p.contains("R3  pick with the pad"), "{p}");
        assert!(!p.contains("Keys") && !p.contains("F1") && !p.contains("Esc"), "PO 12-17: a pad player's card names no key: {p}");
    }
}
