// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_common::zoom::{cell_of_digit, digit_of_cell};

use crate::dev::Button;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickOut {
    Pass,
    Framed(u8),
    Zoom(u8),
    Unzoom,
    Leave,
    Held,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickBoard {
    pub framed: u8,
    pub zoomed: Option<u8>,
}

impl Default for PickBoard {
    fn default() -> Self {
        PickBoard { framed: 5, zoomed: None }
    }
}

impl PickBoard {
    pub fn press(&mut self, b: Button, use_: Button, back: Button, panes: &[u8]) -> PickOut {
        if !panes.contains(&self.framed) {
            if let Some(&d) = panes.iter().min_by_key(|d| (**d as i32 - 5).abs()) {
                self.framed = d;
            }
        }
        if let Some(z) = self.zoomed {
            if b == use_ || b == back {
                self.zoomed = None;
                self.framed = z;
                return PickOut::Unzoom;
            }
            return PickOut::Pass;
        }
        if b == use_ {
            if panes.contains(&self.framed) {
                self.zoomed = Some(self.framed);
                return PickOut::Zoom(self.framed);
            }
            return PickOut::Held;
        }
        if b == back {
            return PickOut::Leave;
        }
        if let Some((dx, dy)) = b.dir() {
            return match step(self.framed, dx, dy, panes) {
                Some(d) => {
                    self.framed = d;
                    PickOut::Framed(d)
                }
                None => PickOut::Held,
            };
        }
        PickOut::Pass
    }
}

pub fn step(from: u8, dx: i32, dy: i32, panes: &[u8]) -> Option<u8> {
    let (c, r) = cell_of_digit(from)?;
    let (mut c, mut r) = (c as i32, r as i32);
    loop {
        c += dx;
        r += dy;
        if !(0..3).contains(&c) || !(0..3).contains(&r) {
            return None;
        }
        let d = digit_of_cell(c as usize, r as usize);
        if panes.contains(&d) {
            return Some(d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

    #[test]
    fn frame_zoom_and_back() {
        let mut p = PickBoard::default();
        let b = |p: &mut PickBoard, x| p.press(x, Button::A, Button::B, &ALL);
        assert_eq!(b(&mut p, Button::Up), PickOut::Framed(8));
        assert_eq!(b(&mut p, Button::Left), PickOut::Framed(7));
        assert_eq!(b(&mut p, Button::Up), PickOut::Held);
        assert_eq!(b(&mut p, Button::A), PickOut::Zoom(7));
        assert_eq!(b(&mut p, Button::Down), PickOut::Pass);
        assert_eq!(b(&mut p, Button::A), PickOut::Unzoom);
        assert_eq!(b(&mut p, Button::A), PickOut::Zoom(7));
        assert_eq!(b(&mut p, Button::B), PickOut::Unzoom);
        assert_eq!(b(&mut p, Button::B), PickOut::Leave);
    }

    #[test]
    fn the_frame_skips_empty_cells() {
        let panes = [7, 8, 9, 5];
        let mut p = PickBoard { framed: 7, zoomed: None };
        assert_eq!(p.press(Button::Down, Button::A, Button::B, &panes), PickOut::Held);
        p.framed = 8;
        assert_eq!(p.press(Button::Down, Button::A, Button::B, &panes), PickOut::Framed(5));
        let mut p = PickBoard { framed: 1, zoomed: None };
        assert_eq!(p.press(Button::A, Button::A, Button::B, &panes), PickOut::Zoom(5));
    }
}
