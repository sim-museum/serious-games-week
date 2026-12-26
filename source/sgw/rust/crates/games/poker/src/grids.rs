// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pystats::float_repr;
use crate::tom::{PlayerHist, Range, RANKS13};

pub fn hand_at(row: usize, col: usize) -> String {
    let (r1, r2) = (RANKS13[row], RANKS13[col]);
    if row < col {
        format!("{r1}{r2}s")
    } else if row > col {
        format!("{r2}{r1}o")
    } else {
        format!("{r1}{r2}")
    }
}

#[derive(Clone, Debug)]
pub struct RangeGrid {
    pub weights: Range,
    pub board_hits: Range,
}

impl Default for RangeGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl RangeGrid {
    pub fn new() -> RangeGrid {
        let mut g = RangeGrid { weights: Range::new(), board_hits: Range::new() };
        g.init_empty_range();
        g
    }
    fn init_empty_range(&mut self) {
        self.weights = Range::new();
        for i in 0..13 {
            for j in 0..13 {
                let hand = if i < j {
                    format!("{}{}s", RANKS13[i], RANKS13[j])
                } else if i > j {
                    format!("{}{}o", RANKS13[j], RANKS13[i])
                } else {
                    format!("{}{}", RANKS13[i], RANKS13[j])
                };
                self.weights.insert(&hand, 0.0);
            }
        }
        self.board_hits = Range::new();
    }
    pub fn set_range(&mut self, range: &Range, board_hits: Option<&Range>) {
        self.init_empty_range();
        for (hand, w) in range.iter() {
            if self.weights.contains(hand) {
                self.weights.insert(hand, w);
            }
        }
        self.board_hits = board_hits.cloned().unwrap_or_default();
    }

    pub fn paint_ops(&self, width: i64, height: i64) -> Vec<String> {
        let mut ops = vec![];
        let side = width.min(height);
        let cw = (side / 13).max(1);
        let ch = cw;
        let ox = (width - cw * 13).div_euclid(2);
        let oy = (height - ch * 13).div_euclid(2);
        for row in 0..13usize {
            for col in 0..13usize {
                let x = ox + col as i64 * cw;
                let y = oy + row as i64 * ch;
                let hand = hand_at(row, col);
                let weight = self.weights.get(&hand).unwrap_or(0.0);
                let (base, full) = if row == col {
                    ((80, 70, 30), (200, 180, 50))
                } else if row < col {
                    ((30, 60, 30), (50, 180, 50))
                } else {
                    ((30, 40, 60), (70, 120, 180))
                };
                let mix = |b: i64, f: i64| ((b as f64 + (f - b) as f64 * weight).trunc()) as i64;
                let (r, g, b) = (mix(base.0, full.0), mix(base.1, full.1), mix(base.2, full.2));
                ops.push(format!("F {x} {y} {} {} {r} {g} {b}", cw - 1, ch - 1));
                let hit = self.board_hits.get(&hand).unwrap_or(0.0);
                if hit >= 0.6 && weight > 0.0 {
                    let bw = if hit >= 0.85 { 3 } else { 2 };
                    ops.push(format!("P 255 220 60 {bw}"));
                    ops.push(format!("R {} {} {} {}", x + 1, y + 1, cw - 2 - 1, ch - 2 - 1));
                } else {
                    ops.push("P 60 60 60 1".to_string());
                    ops.push(format!("R {x} {y} {} {}", cw - 1, ch - 1));
                }
                if weight > 0.5 {
                    ops.push("p 255 255 255".to_string());
                } else {
                    ops.push("p 150 150 150".to_string());
                }
                ops.push(format!("T {} {} {} {} {hand}", float_repr(x as f64), float_repr(y as f64), float_repr((cw - 1) as f64), float_repr((ch - 1) as f64)));
            }
        }
        ops
    }
}

pub fn history_paint_ops(history: &PlayerHist, width: i64, height: i64) -> Vec<String> {
    let mut ops = vec![];
    let (cw, ch) = (width / 13, height / 13);
    for row in 0..13usize {
        for col in 0..13usize {
            let (x, y) = (col as i64 * cw, row as i64 * ch);
            let hand = hand_at(row, col);
            let cell = history.iter().find(|(k, _)| *k == hand).map(|(_, c)| c.clone()).unwrap_or_default();
            let (seen, won, lost, folded, raised, played) = (cell.seen, cell.won, cell.lost, cell.folded, cell.raised, cell.played);
            let base: (i64, i64, i64) = if row == col {
                (45, 38, 16)
            } else if row < col {
                (20, 36, 20)
            } else {
                (20, 26, 38)
            };
            let color = if seen > 0 {
                let win_rate = won as f64 / seen as f64;
                let loss_rate = lost as f64 / seen as f64;
                if win_rate >= loss_rate {
                    (
                        (base.0 as f64 + (60 - base.0) as f64 * win_rate).trunc() as i64,
                        (base.1 as f64 + (200 - base.1) as f64 * win_rate).trunc() as i64,
                        (base.2 as f64 + (60 - base.2) as f64 * win_rate).trunc() as i64,
                    )
                } else {
                    (
                        (base.0 as f64 + (210 - base.0) as f64 * loss_rate).trunc() as i64,
                        (base.1 as f64 + (50 - base.1) as f64 * loss_rate).trunc() as i64,
                        (base.2 as f64 + (50 - base.2) as f64 * loss_rate).trunc() as i64,
                    )
                }
            } else {
                base
            };
            ops.push(format!("F {x} {y} {} {} {} {} {}", cw - 1, ch - 1, color.0, color.1, color.2));
            let ring: Option<(i64, i64, i64)> = if played > 0 && raised as f64 / played.max(1) as f64 >= 0.6 {
                Some((255, 215, 70))
            } else if seen > 0 && folded as f64 / seen.max(1) as f64 >= 0.6 {
                Some((110, 110, 110))
            } else {
                None
            };
            match ring {
                Some(c) => {
                    ops.push(format!("P {} {} {} 2", c.0, c.1, c.2));
                    ops.push(format!("R {} {} {} {}", x + 1, y + 1, cw - 3, ch - 3));
                }
                None => {
                    ops.push("P 60 60 60 1".to_string());
                    ops.push(format!("R {x} {y} {} {}", cw - 1, cw - 1));
                }
            }
            if seen > 0 {
                ops.push("p 240 240 240".to_string());
            } else {
                ops.push("p 140 140 140".to_string());
            }
            ops.push(format!(
                "T {} {} {} {} {hand}",
                float_repr(x as f64),
                float_repr(y as f64),
                float_repr((cw - 1) as f64),
                float_repr((ch - 1) as f64 * 0.55)
            ));
            if seen > 0 {
                ops.push("p 220 220 180".to_string());
                let badge = if won + lost > 0 { format!("{won}w {lost}L") } else { format!("n={seen}") };
                ops.push(format!(
                    "T {} {} {} {} {badge}",
                    float_repr(x as f64),
                    float_repr(y as f64 + (ch - 1) as f64 * 0.5),
                    float_repr((cw - 1) as f64),
                    float_repr((ch - 1) as f64 * 0.5)
                ));
            }
        }
    }
    ops
}
