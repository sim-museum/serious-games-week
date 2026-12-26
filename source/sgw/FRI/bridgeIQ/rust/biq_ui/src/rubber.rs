// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub ns: bool,
    pub below: bool,
    pub points: i64,
    pub label: String,
}

impl Entry {
    pub fn side(&self) -> &'static str {
        if self.ns { "NS" } else { "EW" }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RubberScore {
    pub entries: Vec<Entry>,
    pub games_ns: i64,
    pub games_ew: i64,
    pub dividers: Vec<usize>,
    pub below_ns: i64,
    pub below_ew: i64,
    pub complete: bool,
}

impl RubberScore {
    pub fn vulnerable(&self, ns: bool) -> bool {
        if ns { self.games_ns >= 1 } else { self.games_ew >= 1 }
    }

    pub fn total(&self, ns: bool) -> i64 {
        self.entries.iter().filter(|e| e.ns == ns).map(|e| e.points).sum()
    }

    pub fn above_total(&self, ns: bool) -> i64 {
        self.entries.iter().filter(|e| e.ns == ns && !e.below).map(|e| e.points).sum()
    }

    pub fn below_total(&self, ns: bool) -> i64 {
        self.entries.iter().filter(|e| e.ns == ns && e.below).map(|e| e.points).sum()
    }

    pub fn add(&mut self, ns: bool, below: bool, points: i64, label: &str) {
        self.entries.push(Entry { ns, below, points, label: label.to_string() });
        if below {
            if ns {
                self.below_ns += points;
            } else {
                self.below_ew += points;
            }
            self.maybe_complete_game();
        }
    }

    pub fn add_hand(&mut self, c: &Contract, tricks_made: i64, declarer_is_ns: bool, honours: i64) {
        let side = declarer_is_ns;
        let defender = !declarer_is_ns;
        let vul = self.vulnerable(side);
        let result = tricks_made - (6 + c.level as i64);
        let cs = c.to_str();
        if result < 0 {
            let under = -result;
            let penalty = penalty_points(under, c, vul);
            let label = format!("set {under} in {cs}{}", if vul { " (vul)" } else { "" });
            self.add(defender, false, penalty, &label);
            return;
        }
        let trick = trick_score(c);
        let (over_pts, bonuses) = made_bonuses(c, result, vul);
        let made = if result == 0 { "made".to_string() } else { format!("made +{result}") };
        self.add(side, true, trick, &format!("{cs} {made}"));
        if over_pts != 0 {
            self.add(side, false, over_pts, &format!("overtricks +{result}"));
        }
        if bonuses != 0 {
            self.add(side, false, bonuses, "slam / doubled bonuses");
        }
        if honours > 0 {
            self.add(side, false, honours, &format!("{honours} honours"));
        }
    }

    pub fn add_rubber_bonus(&mut self) {
        if self.complete {
            return;
        }
        let (winner, bonus) = if self.games_ns >= 2 {
            (Some(true), if self.games_ew == 0 { 700 } else { 500 })
        } else if self.games_ew >= 2 {
            (Some(false), if self.games_ns == 0 { 700 } else { 500 })
        } else {
            (None, 0)
        };
        if let (Some(w), true) = (winner, bonus != 0) {
            self.add(w, false, bonus, &format!("rubber bonus ({bonus})"));
            self.complete = true;
        }
    }

    fn maybe_complete_game(&mut self) {
        if self.below_ns >= 100 {
            self.games_ns += 1;
            self.dividers.push(self.entries.len() - 1);
            self.below_ns = 0;
            self.below_ew = 0;
            if self.games_ns >= 2 {
                self.add_rubber_bonus();
            }
        } else if self.below_ew >= 100 {
            self.games_ew += 1;
            self.dividers.push(self.entries.len() - 1);
            self.below_ns = 0;
            self.below_ew = 0;
            if self.games_ew >= 2 {
                self.add_rubber_bonus();
            }
        }
    }

    pub fn winner_ns(&self) -> Option<bool> {
        if !self.complete {
            return None;
        }
        Some(self.games_ns >= 2)
    }
}

pub fn trick_score(c: &Contract) -> i64 {
    let level = c.level as i64;
    let mut base = if c.suit == NOTRUMP {
        40 + 30 * (level - 1)
    } else if c.suit == SPADES || c.suit == HEARTS {
        30 * level
    } else {
        20 * level
    };
    if c.redoubled {
        base *= 4;
    } else if c.doubled {
        base *= 2;
    }
    base
}

pub fn made_bonuses(c: &Contract, over: i64, vul: bool) -> (i64, i64) {
    let over_pts = if c.redoubled {
        over * if vul { 400 } else { 200 }
    } else if c.doubled {
        over * if vul { 200 } else { 100 }
    } else if c.suit == NOTRUMP || c.suit == SPADES || c.suit == HEARTS {
        over * 30
    } else {
        over * 20
    };
    let mut b = 0;
    if c.level == 6 {
        b += if vul { 750 } else { 500 };
    } else if c.level == 7 {
        b += if vul { 1500 } else { 1000 };
    }
    if c.doubled {
        b += 50;
    }
    if c.redoubled {
        b += 100;
    }
    (over_pts, b)
}

pub fn penalty_points(under: i64, c: &Contract, vul: bool) -> i64 {
    if c.redoubled {
        if vul {
            return 400 + 600 * (under - 1);
        }
        return (0..under).map(|i| if i == 0 { 200 } else if i < 3 { 400 } else { 600 }).sum();
    }
    if c.doubled {
        if vul {
            return 200 + 300 * (under - 1);
        }
        return (0..under).map(|i| if i == 0 { 100 } else if i < 3 { 200 } else { 300 }).sum();
    }
    under * if vul { 100 } else { 50 }
}

#[derive(Clone, Debug, Default)]
pub struct Rubbers {
    pub cur: RubberScore,
    pub done: Vec<(i64, i64)>,
}

impl Rubbers {
    pub fn add_hand(&mut self, c: &Contract, tricks_made: i64) {
        if self.cur.complete {
            self.done.push((self.cur.total(true), self.cur.total(false)));
            self.cur = RubberScore::default();
        }
        self.cur.add_hand(c, tricks_made, seat_is_ns(c.declarer), 0);
    }

    pub fn clear(&mut self) {
        *self = Rubbers::default();
    }

    pub fn card_text(&self) -> String {
        let r = &self.cur;
        let vul = |ns: bool| if r.vulnerable(ns) { "VUL" } else { "-" };
        let mut t = format!("Games   NS: {} ({})    EW: {} ({})\n", r.games_ns, vul(true), r.games_ew, vul(false));
        if let Some(w) = r.winner_ns() {
            t += &format!("Rubber complete - winner: {}\n", if w { "NS" } else { "EW" });
        }
        t += "\n";
        let w = 22usize;
        let cut = |s: String| -> String { s.chars().take(w - 1).collect() };
        t += &format!("{:<w$}{:<w$}{:<w$}{:<w$}\n", "NS above", "NS below", "EW below", "EW above");
        t += &format!("{}\n", "-".repeat(w * 4));
        for (i, e) in r.entries.iter().enumerate() {
            let cell = cut(format!("{}  {}", e.points, e.label));
            let col = match (e.ns, e.below) {
                (true, false) => 0,
                (true, true) => 1,
                (false, true) => 2,
                (false, false) => 3,
            };
            let mut line = String::new();
            for c in 0..4 {
                line += &format!("{:<w$}", if c == col { cell.clone() } else { String::new() });
            }
            t += line.trim_end();
            t += "\n";
            if r.dividers.contains(&i) {
                t += &format!("{}\n", "=".repeat(w * 4));
            }
        }
        t += &format!(
            "\nTotals   NS: {} (above {}, below {})   |   EW: {} (above {}, below {})\n",
            r.total(true),
            r.above_total(true),
            r.below_total(true),
            r.total(false),
            r.above_total(false),
            r.below_total(false)
        );
        if !self.done.is_empty() {
            t += &format!("\nEarlier rubbers (NS - EW): {}\n", self.done.iter().map(|(a, b)| format!("{a} - {b}")).collect::<Vec<_>>().join(",  "));
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(level: u8, suit: Suit, decl: Seat) -> Contract {
        Contract { level, suit, doubled: false, redoubled: false, declarer: decl }
    }

    #[test]
    fn two_games_make_a_rubber() {
        let mut r = Rubbers::default();
        r.add_hand(&c(4, SPADES, NORTH), 10);
        assert_eq!(r.cur.games_ns, 1);
        assert!(r.cur.vulnerable(true));
        r.add_hand(&c(3, NOTRUMP, SOUTH), 9);
        assert!(r.cur.complete);
        assert_eq!(r.cur.above_total(true), 700);
        r.add_hand(&c(1, NOTRUMP, 1), 7);
        assert_eq!(r.done.len(), 1);
        assert_eq!(r.cur.entries.len(), 1);
    }
}
