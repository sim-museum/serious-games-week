// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::cardplay_planner::{hand_of, is_boss_card, partner_of};
use crate::models::{BoardState, Card, Seat, Suit};

fn suit_len(cards: &[Card], suit: Suit) -> usize {
    cards.iter().filter(|c| c.suit == suit).count()
}

pub fn plan_lead(board: &BoardState, seat: Seat, declarer: Seat, trump: Option<Suit>) -> Option<Card> {
    if (seat & 1 == 0) != (declarer & 1 == 0) {
        return None;
    }
    let dummy = partner_of(declarer);
    let other = if seat == dummy { declarer } else { dummy };
    if board.hands[other as usize].is_none() {
        return None;
    }
    let mine = &hand_of(board, seat).cards;
    let pard = &hand_of(board, other).cards;
    if mine.iter().any(|&c| is_boss_card(c, board, seat, &[], declarer)) {
        return None;
    }
    let mut pard_bosses: Vec<Card> = pard.iter().copied().filter(|&c| is_boss_card(c, board, other, &[], declarer)).collect();
    if pard_bosses.is_empty() {
        return None;
    }
    pard_bosses.sort_by_key(|c| -(suit_len(pard, c.suit) as i64));
    for c in pard_bosses {
        if Some(c.suit) == trump {
            continue;
        }
        let mine_in: Vec<Card> = mine.iter().copied().filter(|x| x.suit == c.suit).collect();
        if !mine_in.is_empty() {
            let mut best = mine_in[0];
            for &x in &mine_in[1..] {
                if x.rank > best.rank {
                    best = x;
                }
            }
            return Some(best);
        }
    }
    None
}
