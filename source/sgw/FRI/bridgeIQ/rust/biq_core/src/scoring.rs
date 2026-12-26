// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{Contract, HEARTS, NOTRUMP, SPADES};

const IMP_TABLE: [(i64, i32); 24] = [
    (20, 0), (50, 1), (90, 2), (130, 3), (170, 4),
    (220, 5), (270, 6), (320, 7), (370, 8), (430, 9),
    (500, 10), (600, 11), (750, 12), (900, 13), (1100, 14),
    (1300, 15), (1500, 16), (1750, 17), (2000, 18), (2250, 19),
    (2500, 20), (3000, 21), (3500, 22), (4000, 23),
];

pub fn diff_to_imps(diff: i64) -> i32 {
    let abs_diff = diff.abs();
    let imps = IMP_TABLE.iter().find(|(t, _)| abs_diff < *t).map(|&(_, i)| i).unwrap_or(24);
    if diff >= 0 { imps } else { -imps }
}

pub fn calculate_contract_score(contract: &Contract, tricks_made: i32, vulnerable: bool) -> i32 {
    let level = contract.level as i32;
    let suit = contract.suit;
    let result = tricks_made - (6 + level);

    if result < 0 {
        let under = -result;
        if contract.redoubled {
            if vulnerable {
                return -(400 + 600 * (under - 1));
            }
            return -(0..under).map(|i| if i == 0 { 200 } else if i < 3 { 400 } else { 600 }).sum::<i32>();
        } else if contract.doubled {
            if vulnerable {
                return -(200 + 300 * (under - 1));
            }
            return -(0..under).map(|i| if i == 0 { 100 } else if i < 3 { 200 } else { 300 }).sum::<i32>();
        }
        return if vulnerable { -100 * under } else { -50 * under };
    }

    let major_or_nt = suit == NOTRUMP || suit == SPADES || suit == HEARTS;
    let mut trick_score = if suit == NOTRUMP {
        40 + 30 * (level - 1)
    } else if suit == SPADES || suit == HEARTS {
        30 * level
    } else {
        20 * level
    };
    if contract.doubled {
        trick_score *= 2;
    }
    if contract.redoubled {
        trick_score *= 4;
    }
    let mut score = trick_score;
    score += if trick_score >= 100 { if vulnerable { 500 } else { 300 } } else { 50 };
    if level == 6 {
        score += if vulnerable { 750 } else { 500 };
    } else if level == 7 {
        score += if vulnerable { 1500 } else { 1000 };
    }
    if contract.doubled {
        score += 50;
    }
    if contract.redoubled {
        score += 100;
    }
    if result > 0 {
        score += result
            * if contract.redoubled {
                if vulnerable { 400 } else { 200 }
            } else if contract.doubled {
                if vulnerable { 200 } else { 100 }
            } else if major_or_nt {
                30
            } else {
                20
            };
    }
    score
}
