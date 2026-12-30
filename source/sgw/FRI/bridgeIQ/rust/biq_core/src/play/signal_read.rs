// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::signals;
use crate::models::{BoardState, Card, Seat, Suit};
use crate::models::{seat_is_ns, seat_partner};
use std::collections::BTreeSet;

const HONOUR: i32 = 3;

type R<T> = Result<T, String>;

pub fn c52(c: Card) -> i32 {
    c.suit as i32 * 13 + c.rank as i32
}
fn suit_i(c: i32) -> i32 {
    c.div_euclid(13)
}
fn rank_i(c: i32) -> i32 {
    c.rem_euclid(13)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigRec {
    pub trick: i64,
    pub suit: i32,
    pub attitude: bool,
    pub card52: i32,
    pub played: Vec<(i64, i32)>,
    pub before: Vec<i32>,
    pub trump: Option<i32>,
    pub lead: i32,
    pub seen: BTreeSet<i32>,
    pub dummy_known: bool,
}

pub fn winner_pos(cards: &[Card], trump: Option<Suit>) -> R<usize> {
    let first = *cards.first().ok_or("list index out of range")?;
    let (mut wi, mut wc, lead) = (0usize, first, first.suit);
    for (i, c) in cards.iter().enumerate().skip(1) {
        let c_t = trump.is_some() && Some(c.suit) == trump;
        let w_t = trump.is_some() && Some(wc.suit) == trump;
        if c_t && !w_t {
            wi = i;
            wc = *c;
        } else if c_t && w_t && c.rank < wc.rank {
            wi = i;
            wc = *c;
        } else if !c_t && !w_t && c.suit == lead && c.rank < wc.rank {
            wi = i;
            wc = *c;
        }
    }
    Ok(wi)
}

fn rel(a: Seat, b: Seat) -> usize {
    ((a as i64 - b as i64).rem_euclid(4)) as usize
}

pub fn read(board: &BoardState, seat: Seat, declarer: Seat, trump: Option<Suit>) -> R<Vec<SigRec>> {
    let partner = seat_partner(seat);
    let mut pplayed: Vec<(i64, i32)> = Vec::new();
    let mut rows = Vec::new();
    for (i, t) in board.tricks.iter().enumerate() {
        if t.cards.is_empty() || t.cards.len() < 4 {
            continue;
        }
        let ppos = rel(partner, t.leader);
        let pcard = t.cards[ppos];
        pplayed.push((i as i64, c52(pcard)));
        rows.push((i, t, pcard));
    }
    let mut out = Vec::new();
    for (i, t, pcard) in rows {
        let led = t.cards[0].suit;
        if pcard.suit != led {
            continue;
        }
        if (pcard.rank as i32) <= HONOUR {
            continue;
        }
        if winner_pos(&t.cards, trump)? == rel(partner, t.leader) {
            continue;
        }
        let attitude = seat_is_ns(t.leader) == seat_is_ns(seat);
        if *signals::SELECTIVE && board.tricks[..i].iter().any(|tt| !tt.cards.is_empty() && tt.cards[0].suit == led) {
            continue;
        }
        let later: Vec<(i64, i32)> = pplayed.iter().filter(|(j, _)| *j >= i as i64).cloned().collect();
        let ppos = rel(partner, t.leader);
        let before: Vec<i32> = t.cards[..ppos].iter().map(|&c| c52(c)).collect();
        let mut seen: BTreeSet<i32> = board.tricks[..i].iter().flat_map(|tt| tt.cards.iter().map(|&c| c52(c))).collect();
        seen.extend(before.iter().cloned());
        let dummy = seat_partner(declarer);
        let dummy_known;
        if dummy != partner && board.hand(dummy).is_some() {
            seen.extend(board.hand(dummy).unwrap().cards.iter().map(|&c| c52(c)));
            for tt in &board.tricks[i..] {
                if !tt.cards.is_empty() && tt.cards.len() == 4 {
                    seen.insert(c52(tt.cards[rel(dummy, tt.leader)]));
                }
            }
            dummy_known = true;
        } else {
            dummy_known = false;
        }
        out.push(SigRec {
            trick: i as i64,
            suit: led as i32,
            attitude,
            card52: c52(pcard),
            played: later,
            before,
            trump: trump.map(|t| t as i32),
            lead: c52(t.cards[0]),
            seen,
            dummy_known,
        });
    }
    Ok(out)
}

pub fn could_win(suit: i32, trump: Option<i32>, before: &[i32], in_suit: &[i32]) -> bool {
    if let Some(tr) = trump {
        if suit != tr && before.iter().any(|&c| suit_i(c) == tr) {
            return false;
        }
    }
    let best = before.iter().filter(|&&c| suit_i(c) == suit).map(|&c| rank_i(c)).min().unwrap_or(99);
    in_suit.iter().any(|&c| rank_i(c) < best)
}

pub fn convention_card(rec: &SigRec, hand_at_trick: &BTreeSet<i32>) -> Option<i32> {
    let suit = rec.suit;
    let in_suit: Vec<i32> = hand_at_trick.iter().cloned().filter(|&c| suit_i(c) == suit).collect();
    if could_win(rec.suit, rec.trump, &rec.before, &in_suit) {
        return None;
    }
    let mut spots: Vec<i32> = in_suit.iter().cloned().filter(|&c| rank_i(c) > HONOUR + 1).collect();
    if spots.is_empty() {
        spots = in_suit.clone();
    }
    if spots.len() < 2 {
        return None;
    }
    let (att_up, cnt_up) = (signals::reader_att_upside(), signals::reader_count_upside());
    let high;
    if rec.attitude {
        let ranks: Vec<i32> = in_suit.iter().map(|&c| rank_i(c)).collect();
        let like = signals::attitude_like(Some(rank_i(rec.lead)), &ranks, rec.trump.is_some());
        high = like != att_up;
    } else {
        if *signals::SELECTIVE && rec.dummy_known {
            let hidden = [0i32, 1]
                .iter()
                .filter(|&&r| {
                    let code = suit * 13 + r;
                    if *signals::COMMON_VIEW {
                        !rec.seen.contains(&code)
                    } else {
                        !(rec.seen.contains(&code) || hand_at_trick.contains(&code))
                    }
                })
                .count() as i64;
            if !signals::count_wanted(hidden) {
                return spots.iter().cloned().max_by_key(|&c| rank_i(c));
            }
        }
        high = (in_suit.len() % 2 == 0) != cnt_up;
        if *signals::COMMON_VIEW && high && rec.before.len() < 3 && spots.iter().any(|&c| rank_i(c) != 5) {
            spots.retain(|&c| rank_i(c) != 5);
        }
    }
    spots.sort_by_key(|&c| rank_i(c));
    Some(if high { spots[0] } else { spots[spots.len() - 1] })
}

pub fn is_clear_spot(rec: &SigRec, hand_at_trick: &BTreeSet<i32>) -> bool {
    let suit = rec.suit;
    let in_suit: Vec<i32> = hand_at_trick.iter().cloned().filter(|&c| suit_i(c) == suit).collect();
    let mut spots: Vec<i32> = in_suit.iter().cloned().filter(|&c| rank_i(c) > HONOUR + 1).collect();
    if spots.is_empty() {
        spots = in_suit;
    }
    if !spots.contains(&rec.card52) || spots.len() < 3 {
        return true;
    }
    let mut ranks: Vec<i32> = spots.iter().map(|&c| rank_i(c)).collect();
    ranks.sort();
    let r = rank_i(rec.card52);
    r == ranks[0] || r == ranks[ranks.len() - 1]
}

pub fn hand_at(rec: &SigRec, remaining: &BTreeSet<i32>) -> BTreeSet<i32> {
    let mut s = remaining.clone();
    s.extend(rec.played.iter().map(|(_, c)| *c));
    s
}

pub fn consistent(records: &[SigRec], remaining: &BTreeSet<i32>) -> bool {
    for rec in records {
        if let Some(conv) = convention_card(rec, &hand_at(rec, remaining)) {
            if conv != rec.card52 {
                return false;
            }
        }
    }
    true
}

pub fn mis_signals(records: &[SigRec], actual_remaining: &BTreeSet<i32>) -> Vec<(i64, i32, i32, i32)> {
    let mut out = Vec::new();
    for rec in records {
        let hand = hand_at(rec, actual_remaining);
        let conv = match convention_card(rec, &hand) {
            None => continue,
            Some(c) if c == rec.card52 => continue,
            Some(c) => c,
        };
        let in_suit: Vec<i32> = hand.iter().cloned().filter(|&c| suit_i(c) == rec.suit).collect();
        let mut spots: Vec<i32> = in_suit.iter().cloned().filter(|&c| rank_i(c) > HONOUR + 1).collect();
        if spots.is_empty() {
            spots = in_suit;
        }
        let lowest = spots.iter().cloned().max_by_key(|&c| rank_i(c)).unwrap_or(-1);
        if (conv == lowest) == (rec.card52 == lowest) {
            continue;
        }
        out.push((rec.trick, rec.suit, rec.card52, conv));
    }
    out
}

pub fn readable_now(board: &BoardState, seat: Seat, trick: &[Card], trump: Option<Suit>) -> R<bool> {
    if trick.is_empty() {
        return Ok(false);
    }
    let led = trick[0].suit;
    let mine: Vec<i32> = board.hand(seat).ok_or("KeyError: seat")?.cards.iter().filter(|c| c.suit == led).map(|&c| c52(c)).collect();
    if mine.is_empty() {
        return Ok(false);
    }
    if board.tricks.iter().any(|t| !t.cards.is_empty() && t.cards[0].suit == led) {
        return Ok(false);
    }
    let before: Vec<i32> = trick.iter().map(|&c| c52(c)).collect();
    if could_win(led as i32, trump.map(|t| t as i32), &before, &mine) {
        return Ok(false);
    }
    let mut spots: Vec<i32> = mine.iter().cloned().filter(|&c| rank_i(c) > HONOUR + 1).collect();
    if spots.is_empty() {
        spots = mine;
    }
    Ok(spots.len() >= 2)
}
