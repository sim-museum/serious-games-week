// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const CYCLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 -";

pub const MAX: usize = 20;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadText {
    chars: Vec<char>,
    caret: usize,
}

impl PadText {
    pub fn new(text: &str) -> PadText {
        let chars: Vec<char> = text.chars().collect();
        let caret = chars.len();
        PadText { chars, caret }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect::<String>().trim_end().to_string()
    }

    pub fn shown(&self) -> String {
        let mut s = String::new();
        for (i, c) in self.chars.iter().enumerate() {
            if i == self.caret {
                s.push('[');
                s.push(*c);
                s.push(']');
            } else {
                s.push(*c);
            }
        }
        if self.caret >= self.chars.len() {
            s.push('_');
        }
        s
    }

    pub fn press(&mut self, name: &str) -> bool {
        let cyc: Vec<char> = CYCLE.chars().collect();
        match name {
            "up" | "down" => {
                let d: i64 = if name == "up" { 1 } else { -1 };
                if self.caret >= self.chars.len() {
                    if self.chars.len() >= MAX {
                        return true;
                    }
                    self.chars.push(if d > 0 { cyc[0] } else { cyc[cyc.len() - 1] });
                    return true;
                }
                let at = cyc.iter().position(|c| *c == self.chars[self.caret]).map_or(0, |p| (p as i64 + d).rem_euclid(cyc.len() as i64) as usize);
                self.chars[self.caret] = cyc[at];
                true
            }
            "left" => {
                self.caret = self.caret.saturating_sub(1);
                true
            }
            "right" => {
                self.caret = (self.caret + 1).min(self.chars.len());
                true
            }
            "x" => {
                if self.caret < self.chars.len() {
                    self.chars.remove(self.caret);
                } else if self.caret > 0 {
                    self.chars.pop();
                    self.caret -= 1;
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_a_name_with_the_d_pad() {
        let mut t = PadText::new("");
        assert_eq!(t.shown(), "_");
        t.press("up");
        assert_eq!(t.text(), "A");
        for _ in 0..9 {
            t.press("up");
        }
        t.press("right");
        t.press("up");
        assert_eq!(t.text(), "JA");
        t.press("down");
        assert_eq!(t.text(), "J-", "down from A wraps to the end of the list");
        t.press("x");
        assert_eq!(t.text(), "J", "X rubs out the letter being changed");
        t.press("x");
        t.press("x");
        assert_eq!(t.text(), "");
        let mut t = PadText::new("Ann");
        t.press("left");
        assert_eq!(t.shown(), "An[n]");
        t.press("up");
        assert_eq!(t.text(), "Ano");
    }
}
