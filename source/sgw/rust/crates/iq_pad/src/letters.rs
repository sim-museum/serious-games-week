// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const MAX: usize = 20;
pub const COLS: usize = 10;

pub const CHARS: [char; 40] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
    'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T',
    'U', 'V', 'W', 'X', 'Y', 'Z', '-', '\'', '.', '_',
    '1', '2', '3', '4', '5', '6', '7', '8', '9', '0',
];

pub const SPECIAL: [&str; 5] = ["Shift", "Space", "Rub out", "OK", "Cancel"];
pub const SHIFT: usize = 40;
pub const SPACE: usize = 41;
pub const RUB_OUT: usize = 42;
pub const OK: usize = 43;
pub const CANCEL: usize = 44;
pub const N_KEYS: usize = 45;

pub fn key_place(i: usize) -> (usize, usize, usize) {
    if i < CHARS.len() { (i / COLS, i % COLS, 1) } else { (4, (i - CHARS.len()) * 2, 2) }
}

fn key_at(row: usize, col: usize) -> usize {
    if row < 4 { row * COLS + col.min(COLS - 1) } else { CHARS.len() + (col.min(COLS - 1) / 2) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardOut {
    Typing,
    Done(String),
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LetterBoard {
    chars: Vec<char>,
    pub sel: usize,
    shift: bool,
}

impl LetterBoard {
    pub fn new(text: &str) -> LetterBoard {
        LetterBoard { chars: text.chars().take(MAX).collect(), sel: 0, shift: false }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn shown(&self) -> String {
        format!("{}_", self.text())
    }

    pub fn capitals(&self) -> bool {
        let start = self.chars.last().is_none_or(|c| *c == ' ' || *c == '-');
        start != self.shift
    }

    pub fn label(&self, i: usize) -> String {
        match i {
            _ if i < CHARS.len() => {
                let c = CHARS[i];
                if c.is_ascii_alphabetic() && !self.capitals() { c.to_ascii_lowercase().to_string() } else { c.to_string() }
            }
            SHIFT => if self.capitals() { "Shift: a".into() } else { "Shift: A".into() },
            _ => SPECIAL.get(i - CHARS.len()).map_or(String::new(), |s| s.to_string()),
        }
    }

    pub fn labels(&self) -> Vec<String> {
        (0..N_KEYS).map(|i| self.label(i)).collect()
    }

    pub fn step(&mut self, dx: i32, dy: i32) {
        let (row, col, _) = key_place(self.sel);
        if dy != 0 {
            let r = (row as i32 + dy).rem_euclid(5) as usize;
            self.sel = key_at(r, col);
            return;
        }
        if row < 4 {
            let c = (col as i32 + dx).rem_euclid(COLS as i32) as usize;
            self.sel = row * COLS + c;
        } else {
            let k = ((self.sel - CHARS.len()) as i32 + dx).rem_euclid(SPECIAL.len() as i32) as usize;
            self.sel = CHARS.len() + k;
        }
    }

    pub fn activate(&mut self, i: usize) -> BoardOut {
        match i {
            _ if i < CHARS.len() => {
                if self.chars.len() < MAX {
                    let c = CHARS[i];
                    let c = if c.is_ascii_alphabetic() && !self.capitals() { c.to_ascii_lowercase() } else { c };
                    self.chars.push(c);
                    self.shift = false;
                }
            }
            SHIFT => self.shift = !self.shift,
            SPACE => {
                if self.chars.len() < MAX && self.chars.last().is_some_and(|c| *c != ' ') {
                    self.chars.push(' ');
                    self.shift = false;
                }
            }
            RUB_OUT => {
                self.chars.pop();
            }
            OK => return BoardOut::Done(self.text().trim().to_string()),
            CANCEL => return BoardOut::Cancelled,
            _ => {}
        }
        BoardOut::Typing
    }

    pub fn click(&mut self, i: usize) -> BoardOut {
        if i >= N_KEYS {
            return BoardOut::Typing;
        }
        self.sel = i;
        self.activate(i)
    }

    pub fn press(&mut self, name: &str) -> BoardOut {
        match name {
            "up" => self.step(0, -1),
            "down" => self.step(0, 1),
            "left" => self.step(-1, 0),
            "right" => self.step(1, 0),
            "a" => return self.activate(self.sel),
            "b" => {
                if self.chars.is_empty() {
                    return BoardOut::Cancelled;
                }
                self.chars.pop();
            }
            "x" => self.shift = !self.shift,
            "start" | "y" => return self.activate(OK),
            _ => {}
        }
        BoardOut::Typing
    }

    pub const HINT: &'static str = "D-pad or stick: move   A: pick   B: rub out (empty: cancel)   X: Shift   Start or Y: done";
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_of(c: char) -> usize {
        CHARS.iter().position(|k| *k == c.to_ascii_uppercase()).unwrap()
    }

    fn walk(b: &mut LetterBoard, to: usize) {
        let (tr, tc, _) = key_place(to);
        for _ in 0..10 {
            let (r, _, _) = key_place(b.sel);
            if r == tr { break; }
            b.press(if r < tr { "down" } else { "up" });
        }
        for _ in 0..12 {
            if b.sel == to { break; }
            let (_, c, _) = key_place(b.sel);
            b.press(if c < tc { "right" } else { "left" });
        }
        assert_eq!(b.sel, to, "walked to key {to}");
    }

    #[test]
    fn a_name_is_picked_letter_by_letter_with_the_d_pad() {
        let mut b = LetterBoard::new("");
        assert!(b.capitals());
        for c in "Ann".chars() {
            walk(&mut b, key_of(c));
            assert_eq!(b.press("a"), BoardOut::Typing);
        }
        assert_eq!(b.text(), "Ann", "the first letter a capital, the rest small");
        assert_eq!(b.label(0), "a", "the keys show small letters now");
        walk(&mut b, SPACE);
        b.press("a");
        assert!(b.capitals(), "a new word starts with a capital");
        walk(&mut b, key_of('l'));
        b.press("a");
        assert_eq!(b.shown(), "Ann L_");
        assert_eq!(b.press("b"), BoardOut::Typing);
        assert_eq!(b.text(), "Ann ", "B rubs out");
        b.press("x");
        assert!(!b.capitals());
        walk(&mut b, key_of('q'));
        b.press("a");
        assert_eq!(b.text(), "Ann q");
        walk(&mut b, key_of('7'));
        b.press("a");
        assert_eq!(b.press("start"), BoardOut::Done("Ann q7".into()));
        assert_eq!(b.press("y"), BoardOut::Done("Ann q7".into()), "Y is done too");
    }

    #[test]
    fn the_highlight_wraps_and_keeps_its_column() {
        let mut b = LetterBoard::new("");
        b.press("left");
        assert_eq!(b.sel, 9, "left of A is J");
        b.press("up");
        assert_eq!(b.sel, CANCEL, "up from J (column 9) is Cancel (columns 8-9)");
        b.press("up");
        assert_eq!(b.sel, 38, "up from Cancel is the digit above its first column");
        b.press("right");
        b.press("down");
        assert_eq!(b.sel, CANCEL);
        b.press("right");
        assert_eq!(b.sel, SHIFT, "the last row wraps");
        b.press("down");
        assert_eq!(b.sel, 0, "down from Shift is A");
        for i in 0..N_KEYS {
            let (r, c, w) = key_place(i);
            assert!(r < 5 && c + w <= COLS);
            assert_eq!(key_at(r, c), i);
        }
    }

    #[test]
    fn ok_cancel_mouse_and_limits() {
        let mut b = LetterBoard::new("Bea");
        assert_eq!(b.click(RUB_OUT), BoardOut::Typing);
        assert_eq!(b.text(), "Be");
        assert_eq!(b.sel, RUB_OUT, "a click highlights the key too");
        assert_eq!(b.click(key_of('n')), BoardOut::Typing);
        assert_eq!(b.click(OK), BoardOut::Done("Ben".into()));
        assert_eq!(b.click(CANCEL), BoardOut::Cancelled);
        let mut e = LetterBoard::new("");
        assert_eq!(e.press("b"), BoardOut::Cancelled, "B with nothing typed goes back");
        assert_eq!(e.click(SPACE), BoardOut::Typing);
        assert_eq!(e.text(), "", "no space at the start");
        for _ in 0..30 {
            e.click(0);
        }
        assert_eq!(e.text().chars().count(), MAX);
        assert_eq!(e.labels().len(), N_KEYS);
        assert_eq!(e.label(SHIFT), "Shift: A");
    }
}
