// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{BoardState, Card, Hand, Rank, Seat, Suit};

pub const RANK_ORDER: [Rank; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

pub const LENGTH_SUIT_MIN: i32 = 5;

#[inline]
pub fn partner_of(seat: Seat) -> Seat {
    (seat + 2) % 4
}

#[inline]
pub fn is_declarer_side(seat: Seat, declarer: Seat) -> bool {
    seat == declarer || seat == partner_of(declarer)
}

pub fn hand_of(board: &BoardState, seat: Seat) -> &Hand {
    board.hands[seat as usize].as_ref().unwrap_or_else(|| panic!("KeyError: hand {}", seat))
}

pub fn ranks_in_hand(hand: &Hand, suit: Suit) -> u16 {
    let mut m = 0u16;
    for c in &hand.cards {
        if c.suit == suit {
            m |= 1 << c.rank;
        }
    }
    m
}

pub fn played_ranks_in_suit(board: &BoardState, current_trick_cards: &[Card], suit: Suit) -> u16 {
    let mut m = 0u16;
    for c in current_trick_cards {
        if c.suit == suit {
            m |= 1 << c.rank;
        }
    }
    for t in &board.tricks {
        for c in &t.cards {
            if c.suit == suit {
                m |= 1 << c.rank;
            }
        }
    }
    m
}

pub fn opponent_could_hold(rank: Rank, suit: Suit, board: &BoardState, seat: Seat, current_trick_cards: &[Card], declarer: Seat) -> bool {
    if ranks_in_hand(hand_of(board, seat), suit) & (1 << rank) != 0 {
        return false;
    }
    if is_declarer_side(seat, declarer) {
        let partner = partner_of(seat);
        if ranks_in_hand(hand_of(board, partner), suit) & (1 << rank) != 0 {
            return false;
        }
    }
    if played_ranks_in_suit(board, current_trick_cards, suit) & (1 << rank) != 0 {
        return false;
    }
    true
}

pub fn is_boss_card(card: Card, board: &BoardState, seat: Seat, current_trick_cards: &[Card], declarer: Seat) -> bool {
    for &r in RANK_ORDER.iter() {
        if r >= card.rank {
            break;
        }
        if opponent_could_hold(r, card.suit, board, seat, current_trick_cards, declarer) {
            return false;
        }
    }
    true
}

pub fn own_side_ranks_in_suit(board: &BoardState, seat: Seat, declarer: Seat, suit: Suit) -> Vec<Rank> {
    let mut own: Vec<Rank> = hand_of(board, seat).cards.iter().filter(|c| c.suit == suit).map(|c| c.rank).collect();
    if is_declarer_side(seat, declarer) {
        let partner = partner_of(seat);
        own.extend(hand_of(board, partner).cards.iter().filter(|c| c.suit == suit).map(|c| c.rank));
    }
    own.sort();
    own
}

pub fn is_top_of_holding(card: Card, board: &BoardState, seat: Seat, declarer: Seat) -> bool {
    let ranks = own_side_ranks_in_suit(board, seat, declarer, card.suit);
    if ranks.is_empty() {
        return false;
    }
    let midpoint = (ranks.len() + 1) / 2;
    ranks[..midpoint].contains(&card.rank)
}

pub fn should_protect_from_discard(card: Card, board: &BoardState, seat: Seat, current_trick_cards: &[Card], declarer: Seat) -> bool {
    if !is_declarer_side(seat, declarer) {
        return false;
    }
    if is_boss_card(card, board, seat, current_trick_cards, declarer) {
        return true;
    }
    if is_top_of_holding(card, board, seat, declarer) {
        return true;
    }
    false
}

pub fn filter_safe_discards(candidates: &[Card], board: &BoardState, seat: Seat, current_trick_cards: &[Card], declarer: Seat) -> Vec<Card> {
    let safe: Vec<Card> = candidates.iter().copied().filter(|&c| !should_protect_from_discard(c, board, seat, current_trick_cards, declarer)).collect();
    if safe.is_empty() { candidates.to_vec() } else { safe }
}
