// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::{Game, Rules};
use crate::sgf::{Colour, Move};

#[derive(Debug, Clone, Default)]
pub struct NodeAnalysis {
    pub ownership: Option<Vec<f64>>,
    pub score_lead: Option<f64>,
}

pub fn format_score(score: Option<f64>, self_score: Option<f64>) -> Option<String> {
    let score = match score {
        Some(s) if s != 0.0 => Some(s),
        _ => self_score,
    }?;
    let lead = if score >= 0.0 { "B" } else { "W" };
    Some(format!("{lead}+{:.1}", score.abs()))
}

impl Game {
    pub fn manual_score(&self, cur: &NodeAnalysis, parent: Option<&NodeAnalysis>) -> Option<String> {
        let japanese = matches!(self.rules(), Rules::Name(ref n) if n == "japanese");
        let cur_own = cur.ownership.as_ref().filter(|o| !o.is_empty());
        let par_own = parent.and_then(|p| p.ownership.as_ref()).filter(|o| !o.is_empty());
        let (Some(cur_own), Some(par_own), true) = (cur_own, par_own, japanese) else {
            let score = cur.score_lead.filter(|s| *s != 0.0)?;
            return format_score(Some((2.0 * score).round_ties_even() / 2.0), cur.score_lead).map(|s| s + "?");
        };
        let (sx, sy) = self.board_size().ok()?;
        let (sx, sy) = (sx as usize, sy as usize);
        let mean: Vec<f64> = cur_own.iter().zip(par_own.iter()).map(|(c, p)| (c + p) / 2.0).collect();
        let ownership_at = |x: usize, y: usize| mean[(sy - 1 - y) * sx + x];
        let stones: Vec<Move> = self.stones();
        let (lo, hi) = (0.15, 0.85);
        let max_dame = 4 * (sx + sy);
        let mut num_sq = [0i64; 5];
        let mut num_unknown = 0;
        for y in 0..sy {
            for x in 0..sx {
                let owner = ownership_at(x, y);
                let player = stones.iter().rev().find(|m| m.coords == Some((x as i32, y as i32))).and_then(|m| m.player);
                let r = owner.round_ties_even() as i64;
                let v: Option<i64> = if (player == Some(Colour::B) && owner > hi)
                    || (player == Some(Colour::W) && owner < -hi)
                    || owner.abs() < lo
                {
                    Some(0)
                } else if player.is_none() && owner.abs() >= hi {
                    Some(r)
                } else if (player == Some(Colour::B) && owner < -hi) || (player == Some(Colour::W) && owner > hi) {
                    Some(2 * r)
                } else {
                    None
                };
                match v {
                    Some(t) => num_sq[(t + 2) as usize] += 1,
                    None => num_unknown += 1,
                }
            }
        }
        let (pb, pw) = self.prisoner_count();
        let mut total: i64 = 0;
        for (i, n) in num_sq.iter().enumerate() {
            total += (i as i64 - 2) * n;
        }
        let score = (total + pw as i64 - pb as i64) as f64 - self.komi();
        if num_unknown > 10 || (num_sq[2] - stones.len() as i64) > max_dame as i64 {
            return None;
        }
        format_score(Some(score), cur.score_lead)
    }
}
