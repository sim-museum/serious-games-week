// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const RESTART: &str = "Restart calibration";
pub const RESTART_NOTE: &str = "throw these results away and start again from the first step";
pub const CANCEL: &str = "Cancel";
pub const CANCEL_NOTE: &str = "keep the calibration you had before";
pub const KEYS_HINT: &str = "Up / Down and Enter choose, R restarts the calibration, Esc cancels";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Keep,
    Restart,
    Cancel,
    Extra(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Prev,
    Next,
    Activate,
    Restart,
    Cancel,
    Click(usize),
}

pub fn press_for_key(name: &str) -> Option<Press> {
    Some(match name {
        "Up" | "Left" | "BackTab" | "ArrowUp" | "ArrowLeft" => Press::Prev,
        "Down" | "Right" | "Tab" | "ArrowDown" | "ArrowRight" => Press::Next,
        "Enter" | "Return" | "Space" | " " | "\n" | "\r" | "NumpadEnter" => Press::Activate,
        "r" | "R" | "KeyR" => Press::Restart,
        "Escape" | "Esc" | "\u{1b}" => Press::Cancel,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct DoneMenu {
    pub items: Vec<(Choice, String, String)>,
    pub focus: usize,
}

impl DoneMenu {
    pub fn new(keep: &str, keep_note: &str) -> DoneMenu {
        DoneMenu {
            items: vec![
                (Choice::Keep, keep.into(), keep_note.into()),
                (Choice::Restart, RESTART.into(), RESTART_NOTE.into()),
                (Choice::Cancel, CANCEL.into(), CANCEL_NOTE.into()),
            ],
            focus: 0,
        }
    }
    pub fn focused(&self) -> Choice {
        self.items[self.focus.min(self.items.len() - 1)].0
    }
    pub fn index_of(&self, c: Choice) -> usize {
        self.items.iter().position(|x| x.0 == c).unwrap_or(0)
    }
    pub fn press(&mut self, p: Press) -> Option<Choice> {
        let n = self.items.len();
        match p {
            Press::Prev => { self.focus = (self.focus + n - 1) % n; None }
            Press::Next => { self.focus = (self.focus + 1) % n; None }
            Press::Activate => Some(self.focused()),
            Press::Restart => { self.focus = self.index_of(Choice::Restart); Some(Choice::Restart) }
            Press::Cancel => { self.focus = self.index_of(Choice::Cancel); Some(Choice::Cancel) }
            Press::Click(i) => {
                let c = self.items.get(i)?.0;
                self.focus = i;
                Some(c)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run<T: Clone> {
    before: T,
    pub restarts: u32,
}

impl<T: Clone> Run<T> {
    pub fn new(before: &T) -> Run<T> {
        Run { before: before.clone(), restarts: 0 }
    }
    pub fn before(&self) -> &T {
        &self.before
    }
    pub fn restart(&mut self, work: &mut T) {
        *work = self.before.clone();
        self.restarts += 1;
    }
    pub fn cancel(&self, work: &mut T) {
        *work = self.before.clone();
    }
}

pub const NAV_PUSH: f64 = 0.6;
pub const NAV_BACK: f64 = 0.3;

#[derive(Clone, Debug, Default)]
pub struct StickNav {
    held_at_start: Option<Vec<u16>>,
    pushed: Vec<u16>,
    down: Vec<u16>,
}

impl StickNav {
    pub fn new() -> StickNav {
        StickNav::default()
    }
    pub fn read(&mut self, axes: &[(u16, f64, f64)], buttons: &[u16]) -> Option<Press> {
        let first = self.held_at_start.is_none();
        if first {
            self.held_at_start = Some(buttons.to_vec());
            self.down = buttons.to_vec();
            self.pushed = axes.iter().filter(|(_, v, r)| (v - r).abs() >= NAV_PUSH).map(|a| a.0).collect();
            return None;
        }
        let mut out = None;
        for (code, v, rest) in axes {
            let d = v - rest;
            if self.pushed.contains(code) {
                if d.abs() < NAV_BACK { self.pushed.retain(|c| c != code); }
            } else if d.abs() >= NAV_PUSH {
                self.pushed.push(*code);
                if out.is_none() { out = Some(if d > 0.0 { Press::Next } else { Press::Prev }); }
            }
        }
        let new = buttons.iter().any(|b| !self.down.contains(b));
        self.down = buttons.to_vec();
        if new { Some(Press::Activate) } else { out }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_choices_in_order_with_the_same_words() {
        let m = DoneMenu::new("Save", "use these controls");
        let w: Vec<&str> = m.items.iter().map(|x| x.1.as_str()).collect();
        assert_eq!(w, vec!["Save", "Restart calibration", "Cancel"]);
        assert_eq!(m.focused(), Choice::Keep);
    }

    #[test]
    fn keyboard_mouse_and_controller_reach_restart() {
        let mut m = DoneMenu::new("Keep", "");
        assert_eq!(m.press(press_for_key("Down").unwrap()), None);
        assert_eq!(m.press(press_for_key("Enter").unwrap()), Some(Choice::Restart));
        let mut m = DoneMenu::new("Keep", "");
        assert_eq!(m.press(press_for_key("r").unwrap()), Some(Choice::Restart));
        assert_eq!(m.press(press_for_key("Escape").unwrap()), Some(Choice::Cancel));
        let mut m = DoneMenu::new("Keep", "");
        assert_eq!(m.press(Press::Click(1)), Some(Choice::Restart));
        assert_eq!(m.press(Press::Click(9)), None);
        let mut m = DoneMenu::new("Keep", "");
        m.press(Press::Prev);
        assert_eq!(m.focused(), Choice::Cancel);
        let mut m = DoneMenu::new("Keep", "");
        let mut s = StickNav::new();
        assert_eq!(s.read(&[(1, 0.0, 0.0)], &[5]), None);
        assert_eq!(s.read(&[(1, 0.0, 0.0)], &[5]), None, "still held");
        assert_eq!(s.read(&[(1, 0.0, 0.0)], &[]), None, "let go");
        let p = s.read(&[(1, 0.9, 0.0)], &[]).unwrap();
        assert_eq!(m.press(p), None);
        assert_eq!(s.read(&[(1, 0.8, 0.0)], &[]), None, "held over: no repeat");
        assert_eq!(s.read(&[(1, 0.1, 0.0)], &[]), None, "back near rest");
        assert_eq!(s.read(&[(1, 0.1, 0.0)], &[3]).map(|p| m.press(p)), Some(Some(Choice::Restart)));
    }

    #[test]
    fn restart_discards_the_results_and_cancel_puts_the_old_back() {
        let old = vec![("steer", 1)];
        let mut work = old.clone();
        let mut run = Run::new(&work);
        work.push(("brake", 2));
        work[0].1 = 7;
        run.restart(&mut work);
        assert_eq!(work, old, "the run's results are gone");
        assert_eq!(run.restarts, 1);
        work.push(("gas", 3));
        run.cancel(&mut work);
        assert_eq!(work, old, "cancel after a restart: still the calibration from before the run");
    }
}
