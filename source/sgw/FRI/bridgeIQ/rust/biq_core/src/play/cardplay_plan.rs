// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::cardplay_planner::{hand_of, is_declarer_side, partner_of};
use crate::models::{BoardState, Card, Rank, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use std::sync::Mutex;

pub const SUITS4: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];
const ACE: Rank = 0;
const KING: Rank = 1;
const QUEEN: Rank = 2;
const JACK: Rank = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlannerConfig {
    pub phase_1_trump_lead: bool,
    pub phase_2_defender_follow: bool,
    pub phase_3_opening_lead: bool,
    pub phase_4d_defender_cover: bool,
    pub phase_5_cash_short: bool,
    pub phase_7_8_plan_unblock: bool,
    pub phase_9_length_dev: bool,
    pub phase_11_return_partner: bool,
    pub phase_13_4th_best: bool,
    pub phase_15_extended_cover: bool,
    pub phase_23_entries: bool,
    pub phase_25_k_loc_finesse: bool,
}

pub const DEFAULT_CONFIG: PlannerConfig = PlannerConfig {
    phase_1_trump_lead: true,
    phase_2_defender_follow: true,
    phase_3_opening_lead: true,
    phase_4d_defender_cover: true,
    phase_5_cash_short: true,
    phase_7_8_plan_unblock: true,
    phase_9_length_dev: true,
    phase_11_return_partner: true,
    phase_13_4th_best: true,
    phase_15_extended_cover: true,
    phase_23_entries: true,
    phase_25_k_loc_finesse: false,
};

impl Default for PlannerConfig {
    fn default() -> Self {
        DEFAULT_CONFIG
    }
}

static ACTIVE_CONFIG: Mutex<PlannerConfig> = Mutex::new(DEFAULT_CONFIG);

pub fn set_planner_config(config: PlannerConfig) {
    *ACTIVE_CONFIG.lock().unwrap() = config;
}

pub fn get_planner_config() -> PlannerConfig {
    *ACTIVE_CONFIG.lock().unwrap()
}

fn rank_bit(r: Rank) -> u16 {
    1 << r
}

pub fn played_trump_ranks(board: &BoardState, trump: Suit, current_trick_cards: &[Card]) -> u16 {
    let mut m = 0u16;
    for t in &board.tricks {
        for c in &t.cards {
            if c.suit == trump {
                m |= rank_bit(c.rank);
            }
        }
    }
    for c in current_trick_cards {
        if c.suit == trump {
            m |= rank_bit(c.rank);
        }
    }
    m
}

pub fn trump_cards_sorted_high(board: &BoardState, seat: Seat, trump: Suit) -> Vec<Card> {
    let mut v: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == trump).collect();
    v.sort_by_key(|c| c.rank);
    v
}

pub fn highest_outstanding_opp_trump(board: &BoardState, _seat: Seat, declarer: Seat, trump: Suit, current_trick_cards: &[Card]) -> Option<Rank> {
    let mut visible = played_trump_ranks(board, trump, current_trick_cards);
    for s in [declarer, partner_of(declarer)] {
        for c in &hand_of(board, s).cards {
            if c.suit == trump {
                visible |= rank_bit(c.rank);
            }
        }
    }
    (0..13).find(|&r| visible & rank_bit(r) == 0)
}

pub fn opponent_trump_count(board: &BoardState, declarer: Seat, trump: Suit, current_trick_cards: &[Card]) -> i32 {
    let mut own_count = 0i32;
    for s in [declarer, partner_of(declarer)] {
        own_count += hand_of(board, s).cards.iter().filter(|c| c.suit == trump).count() as i32;
    }
    let played_count = played_trump_ranks(board, trump, current_trick_cards).count_ones() as i32;
    (13 - own_count - played_count).max(0)
}

pub fn planned_lead(board: &BoardState, seat: Seat, current_trick_cards: &[Card]) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    if !current_trick_cards.is_empty() {
        return None;
    }
    let trump = contract.suit;
    if trump == NOTRUMP {
        return None;
    }
    let declarer = contract.declarer;
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    let opp_trumps = opponent_trump_count(board, declarer, trump, current_trick_cards);
    if opp_trumps <= 0 {
        return None;
    }
    let my_trumps = trump_cards_sorted_high(board, seat, trump);
    if my_trumps.is_empty() {
        return None;
    }
    let my_highest = my_trumps[0];
    let opp_highest = highest_outstanding_opp_trump(board, seat, declarer, trump, current_trick_cards)?;
    if my_highest.rank < opp_highest {
        return Some(my_highest);
    }
    None
}

pub fn card_beats(candidate: Card, current_winner: Card, lead_suit: Suit, trump: Option<Suit>) -> bool {
    let cand_is_trump = trump.is_some() && Some(candidate.suit) == trump;
    let win_is_trump = trump.is_some() && Some(current_winner.suit) == trump;
    if cand_is_trump && !win_is_trump {
        return true;
    }
    if win_is_trump && !cand_is_trump {
        return false;
    }
    if cand_is_trump && win_is_trump {
        return candidate.rank < current_winner.rank;
    }
    if candidate.suit != lead_suit {
        return false;
    }
    if current_winner.suit != lead_suit {
        return true;
    }
    candidate.rank < current_winner.rank
}

pub fn winning_index(trick_cards: &[Card], trump: Option<Suit>) -> usize {
    if trick_cards.is_empty() {
        return 0;
    }
    let lead = trick_cards[0].suit;
    let mut best_idx = 0;
    let mut best = trick_cards[0];
    for i in 1..trick_cards.len() {
        if card_beats(trick_cards[i], best, lead, trump) {
            best_idx = i;
            best = trick_cards[i];
        }
    }
    best_idx
}

pub fn lowest_in_suit(cards: &[Card]) -> Card {
    let mut best = cards[0];
    for &c in &cards[1..] {
        if c.rank > best.rank {
            best = c;
        }
    }
    best
}

pub fn highest_in_suit(cards: &[Card]) -> Card {
    let mut best = cards[0];
    for &c in &cards[1..] {
        if c.rank < best.rank {
            best = c;
        }
    }
    best
}

pub fn max_opp_rank_in_suit(suit: Suit, board: &BoardState, seat: Seat, current_trick_cards: &[Card], declarer: Seat) -> Option<Rank> {
    let mut visible = 0u16;
    let add_hand = |s: Seat, visible: &mut u16| {
        for c in &hand_of(board, s).cards {
            if c.suit == suit {
                *visible |= rank_bit(c.rank);
            }
        }
    };
    add_hand(seat, &mut visible);
    let dummy = (declarer + 2) % 4;
    if is_declarer_side(seat, declarer) {
        add_hand(partner_of(seat), &mut visible);
    } else {
        add_hand(dummy, &mut visible);
    }
    for t in &board.tricks {
        for c in &t.cards {
            if c.suit == suit {
                visible |= rank_bit(c.rank);
            }
        }
    }
    for c in current_trick_cards {
        if c.suit == suit {
            visible |= rank_bit(c.rank);
        }
    }
    (0..13).find(|&r| visible & rank_bit(r) == 0)
}

pub fn partner_safe(partner_card: Card, board: &BoardState, seat: Seat, declarer: Seat, current_trick_cards: &[Card], trump: Option<Suit>) -> bool {
    let lead_suit = if !current_trick_cards.is_empty() { current_trick_cards[0].suit } else { partner_card.suit };
    let opp_max_lead = max_opp_rank_in_suit(lead_suit, board, seat, current_trick_cards, declarer);
    if let Some(opp_max_lead) = opp_max_lead {
        if partner_card.suit == lead_suit {
            if partner_card.rank > opp_max_lead {
                return false;
            }
        } else if Some(partner_card.suit) == trump {
            let t = trump.unwrap();
            let opp_max_tr = max_opp_rank_in_suit(t, board, seat, current_trick_cards, declarer);
            if let Some(m) = opp_max_tr {
                if m < partner_card.rank {
                    return false;
                }
            }
        }
    }
    if let Some(t) = trump {
        if partner_card.suit != t {
            let opp_max_trump = max_opp_rank_in_suit(t, board, seat, current_trick_cards, declarer);
            if opp_max_trump.is_some() {
                return false;
            }
        }
    }
    true
}

pub fn cover_honor_with_next(my_in_suit: &[Card], lead_card: Card) -> Option<Card> {
    if !SUITS4.contains(&lead_card.suit) {
        return None;
    }
    let cover_options: &[Rank] = match lead_card.rank {
        JACK => &[QUEEN, KING],
        QUEEN => &[KING, ACE],
        KING => &[ACE],
        _ => return None,
    };
    for &target in cover_options {
        for &c in my_in_suit {
            if c.rank == target {
                return Some(c);
            }
        }
    }
    None
}

pub fn unblock_card(my_in_suit: &[Card], winning_card: Card, board: &BoardState, seat: Seat, declarer: Seat) -> Option<Card> {
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    if my_in_suit.len() > 2 {
        return None;
    }
    let partner = partner_of(seat);
    let suit = winning_card.suit;
    let partner_count = hand_of(board, partner).cards.iter().filter(|c| c.suit == suit).count();
    if partner_count < 3 {
        return None;
    }
    if winning_card.rank > 4 {
        return None;
    }
    let higher: Vec<Card> = my_in_suit.iter().copied().filter(|c| c.rank < winning_card.rank).collect();
    if higher.is_empty() {
        return None;
    }
    Some(lowest_in_suit(&higher))
}

pub fn planned_follow(board: &BoardState, seat: Seat, current_trick_cards: &[Card]) -> Option<Card> {
    if current_trick_cards.is_empty() {
        return None;
    }
    let contract = board.contract.as_ref()?;
    let lead_suit = current_trick_cards[0].suit;
    let my_in_suit: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == lead_suit).collect();
    if my_in_suit.is_empty() {
        return None;
    }
    if my_in_suit.len() == 1 {
        return Some(my_in_suit[0]);
    }
    let declarer = contract.declarer;
    let trump = if contract.suit != NOTRUMP { Some(contract.suit) } else { None };
    let position = current_trick_cards.len() as i64 + 1;
    let leader = (seat as i64 - (position - 1)).rem_euclid(4) as Seat;
    let win_idx = winning_index(current_trick_cards, trump);
    let winning_seat = ((leader as usize + win_idx) % 4) as Seat;
    let winning_card = current_trick_cards[win_idx];
    let partner_seat = (seat + 2) % 4;
    let is_defender = !is_declarer_side(seat, declarer);

    if winning_seat == partner_seat {
        if let Some(u) = plan_aware_unblock(board, seat, declarer, winning_card, &my_in_suit) {
            return Some(u);
        }
    }
    if winning_seat == partner_seat {
        if partner_safe(winning_card, board, seat, declarer, current_trick_cards, trump) {
            return Some(lowest_in_suit(&my_in_suit));
        }
    }
    if !is_defender {
        return None;
    }
    if position == 2 {
        let lead_card = current_trick_cards[0];
        if let Some(c) = cover_honor_with_next(&my_in_suit, lead_card) {
            return Some(c);
        }
    }
    if position == 2 {
        return Some(lowest_in_suit(&my_in_suit));
    }
    if position == 3 {
        if card_beats(highest_in_suit(&my_in_suit), winning_card, lead_suit, trump) {
            return Some(highest_in_suit(&my_in_suit));
        }
        return Some(lowest_in_suit(&my_in_suit));
    }
    if position == 4 {
        let beat: Vec<Card> = my_in_suit.iter().copied().filter(|&c| card_beats(c, winning_card, lead_suit, trump)).collect();
        if !beat.is_empty() {
            return Some(lowest_in_suit(&beat));
        }
        return Some(lowest_in_suit(&my_in_suit));
    }
    None
}

pub fn cards_by_suit(board: &BoardState, seat: Seat) -> [Vec<Card>; 4] {
    let mut out: [Vec<Card>; 4] = Default::default();
    for &c in &hand_of(board, seat).cards {
        out[c.suit as usize].push(c);
    }
    out
}

pub fn three_card_sequence_top(cards: &[Card]) -> Option<Card> {
    if cards.len() < 3 {
        return None;
    }
    let mut sorted = cards.to_vec();
    sorted.sort_by_key(|c| c.rank);
    for i in 0..sorted.len() - 2 {
        let (a, b, c) = (sorted[i], sorted[i + 1], sorted[i + 2]);
        if a.rank + 1 == b.rank && b.rank + 1 == c.rank {
            return Some(a);
        }
    }
    None
}

pub fn partner_bid_suit(board: &BoardState, seat: Seat) -> Option<Suit> {
    if board.auction.is_empty() {
        return None;
    }
    let dealer = board.dealer;
    let partner = partner_of(seat);
    for (i, bid) in board.auction.iter().enumerate() {
        let bidder = ((dealer as usize + i) % 4) as Seat;
        if bidder != partner {
            continue;
        }
        if bid.is_pass || bid.is_double || bid.is_redouble {
            continue;
        }
        match bid.suit {
            None => continue,
            Some(NOTRUMP) => continue,
            Some(s) => return Some(s),
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuitAnalysis {
    pub suit: Suit,
    pub declarer_count: i32,
    pub dummy_count: i32,
    pub own_count: i32,
    pub opp_count: i32,
    pub top_winners: i32,
    pub length_winners: i32,
    pub expected_winners: i32,
    pub entries_declarer: i32,
    pub entries_dummy: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclarerPlan {
    pub target_tricks: i32,
    pub per_suit: [SuitAnalysis; 4],
    pub total_winners: i32,
    pub deficit: i32,
}

pub fn count_top_winners(combined_ranks: u16, played_ranks: Option<u16>) -> i32 {
    let played = played_ranks.unwrap_or(0);
    let mut count = 0;
    for r in 0..13 {
        if combined_ranks & rank_bit(r) != 0 {
            count += 1;
        } else if played & rank_bit(r) != 0 {
            continue;
        } else {
            break;
        }
    }
    count
}

pub fn build_declarer_plan(board: &BoardState, declarer: Seat) -> Option<DeclarerPlan> {
    let contract = board.contract.as_ref()?;
    let target = contract.level as i32 + 6;
    let dummy = partner_of(declarer);
    let mut per: Vec<SuitAnalysis> = Vec::new();
    for &suit in SUITS4.iter() {
        let d_count = hand_of(board, declarer).cards.iter().filter(|c| c.suit == suit).count() as i32;
        let dum_count = hand_of(board, dummy).cards.iter().filter(|c| c.suit == suit).count() as i32;
        let own = d_count + dum_count;
        let opp = 13 - own;
        let mut combined = 0u16;
        for s in [declarer, dummy] {
            for c in &hand_of(board, s).cards {
                if c.suit == suit {
                    combined |= rank_bit(c.rank);
                }
            }
        }
        let top = count_top_winners(combined, None);
        let played_ranks = 0u16;
        let max_opp_holding = (opp + 1).div_euclid(2);
        let length = if top >= max_opp_holding { 0.max(own - top - max_opp_holding) } else { 0 };
        let mut top_rank_set = 0u16;
        if top > 0 {
            let mut collected = 0;
            for r in 0..13u8 {
                if collected >= top {
                    break;
                }
                if combined & rank_bit(r) != 0 {
                    top_rank_set |= rank_bit(r);
                    collected += 1;
                } else if played_ranks & rank_bit(r) != 0 {
                    continue;
                } else {
                    break;
                }
            }
        }
        let entries_d = hand_of(board, declarer).cards.iter().filter(|c| c.suit == suit && top_rank_set & rank_bit(c.rank) != 0).count() as i32;
        let entries_dum = hand_of(board, dummy).cards.iter().filter(|c| c.suit == suit && top_rank_set & rank_bit(c.rank) != 0).count() as i32;
        per.push(SuitAnalysis {
            suit,
            declarer_count: d_count,
            dummy_count: dum_count,
            own_count: own,
            opp_count: opp,
            top_winners: top,
            length_winners: length,
            expected_winners: top + length,
            entries_declarer: entries_d,
            entries_dummy: entries_dum,
        });
    }
    let total: i32 = per.iter().map(|s| s.expected_winners).sum();
    let per_suit: [SuitAnalysis; 4] = per.try_into().unwrap();
    Some(DeclarerPlan { target_tricks: target, per_suit, total_winners: total, deficit: target - total })
}

pub fn plan_aware_unblock(board: &BoardState, seat: Seat, declarer: Seat, winning_card: Card, my_in_suit: &[Card]) -> Option<Card> {
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    let plan = build_declarer_plan(board, declarer)?;
    let suit = winning_card.suit;
    let sa = plan.per_suit.get(suit as usize)?;
    if sa.length_winners == 0 {
        return None;
    }
    let partner = partner_of(seat);
    let partner_count = hand_of(board, partner).cards.iter().filter(|c| c.suit == suit).count();
    if my_in_suit.len() >= partner_count {
        return None;
    }
    let higher: Vec<Card> = my_in_suit.iter().copied().filter(|c| c.rank < winning_card.rank).collect();
    if higher.is_empty() {
        return None;
    }
    let mut partner_other_entries = 0;
    for &other_suit in SUITS4.iter() {
        if other_suit == suit {
            continue;
        }
        let other_sa = &plan.per_suit[other_suit as usize];
        partner_other_entries += if partner == declarer { other_sa.entries_declarer } else { other_sa.entries_dummy };
    }
    if partner_other_entries > 0 {
        return None;
    }
    Some(lowest_in_suit(&higher))
}

pub fn planned_lead_cash_short_side(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    let contract_suit = contract.suit;
    let partner = partner_of(seat);
    let mut best: Option<Card> = None;
    let mut best_asymmetry = 0usize;
    for &suit in SUITS4.iter() {
        if suit == contract_suit {
            continue;
        }
        let my_cards: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == suit).collect();
        let partner_cards: Vec<Card> = hand_of(board, partner).cards.iter().copied().filter(|c| c.suit == suit).collect();
        if my_cards.is_empty() || my_cards.len() >= partner_cards.len() {
            continue;
        }
        let mut combined = 0u16;
        for c in my_cards.iter().chain(partner_cards.iter()) {
            combined |= rank_bit(c.rank);
        }
        let top_count = count_top_winners(combined, None);
        if top_count == 0 {
            continue;
        }
        let my_top: Vec<Card> = my_cards.iter().copied().filter(|c| (c.rank as i32) < top_count).collect();
        if my_top.is_empty() {
            continue;
        }
        let asymmetry = partner_cards.len() - my_cards.len();
        if asymmetry > best_asymmetry {
            best_asymmetry = asymmetry;
            best = Some(lowest_in_suit(&my_top));
        }
    }
    best
}

pub fn opp_who_bid_suit(board: &BoardState, suit: Suit, declarer: Seat) -> Option<Seat> {
    if board.auction.is_empty() {
        return None;
    }
    let dealer = board.dealer;
    for (i, bid) in board.auction.iter().enumerate() {
        let bidder = ((dealer as usize + i) % 4) as Seat;
        if is_declarer_side(bidder, declarer) {
            continue;
        }
        if bid.is_pass || bid.is_double || bid.is_redouble {
            continue;
        }
        if bid.suit == Some(suit) {
            return Some(bidder);
        }
    }
    None
}

pub fn infer_k_with_rho(board: &BoardState, suit: Suit, declarer: Seat) -> bool {
    match opp_who_bid_suit(board, suit, declarer) {
        None => false,
        Some(bidder) => bidder == (declarer + 3) % 4,
    }
}

pub fn planned_lead_finesse(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    let contract_suit = contract.suit;
    if contract_suit != NOTRUMP {
        if opponent_trump_count(board, declarer, contract_suit, &[]) > 0 {
            return None;
        }
    }
    let partner = partner_of(seat);
    for &suit in SUITS4.iter() {
        if suit == contract_suit {
            continue;
        }
        let my_cards: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == suit).collect();
        let partner_cards: Vec<Card> = hand_of(board, partner).cards.iter().copied().filter(|c| c.suit == suit).collect();
        if my_cards.is_empty() || partner_cards.is_empty() {
            continue;
        }
        let my_ranks: u16 = my_cards.iter().fold(0, |m, c| m | rank_bit(c.rank));
        let partner_ranks: u16 = partner_cards.iter().fold(0, |m, c| m | rank_bit(c.rank));
        let combined = my_ranks | partner_ranks;
        if partner_ranks & rank_bit(ACE) != 0
            && partner_ranks & rank_bit(QUEEN) != 0
            && combined & rank_bit(KING) == 0
            && my_ranks & rank_bit(ACE) == 0
            && my_ranks & rank_bit(QUEEN) == 0
        {
            if infer_k_with_rho(board, suit, declarer) {
                return Some(lowest_in_suit(&my_cards));
            }
        }
    }
    None
}

pub fn planned_lead_develop_length(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    let contract_suit = contract.suit;
    if contract_suit != NOTRUMP {
        if opponent_trump_count(board, declarer, contract_suit, &[]) > 0 {
            return None;
        }
    }
    let plan = build_declarer_plan(board, declarer)?;
    if plan.deficit <= 0 {
        return None;
    }
    let mut best_suit: Option<Suit> = None;
    let mut best_length = 0;
    for &suit in SUITS4.iter() {
        let sa = &plan.per_suit[suit as usize];
        if suit == contract_suit {
            continue;
        }
        if sa.length_winners > best_length {
            best_length = sa.length_winners;
            best_suit = Some(suit);
        }
    }
    let best_suit = best_suit?;
    let sa = &plan.per_suit[best_suit as usize];
    let is_long_side = (seat == declarer && sa.declarer_count > sa.dummy_count) || (seat == partner_of(declarer) && sa.dummy_count > sa.declarer_count);
    if !is_long_side {
        return None;
    }
    let my_cards: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == best_suit).collect();
    if my_cards.is_empty() {
        return None;
    }
    Some(lowest_in_suit(&my_cards))
}

pub fn planned_lead_toward_partner_trump(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    if contract.suit == NOTRUMP {
        return None;
    }
    let declarer = contract.declarer;
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    let trump = contract.suit;
    let opp_trumps = opponent_trump_count(board, declarer, trump, &[]);
    if opp_trumps <= 0 {
        return None;
    }
    let opp_top = highest_outstanding_opp_trump(board, seat, declarer, trump, &[])?;
    let my_trumps: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == trump).collect();
    if my_trumps.is_empty() {
        return None;
    }
    let my_top = highest_in_suit(&my_trumps);
    if my_top.rank < opp_top {
        return None;
    }
    let partner = partner_of(seat);
    let partner_trumps: Vec<Card> = hand_of(board, partner).cards.iter().copied().filter(|c| c.suit == trump).collect();
    if partner_trumps.is_empty() {
        return None;
    }
    let partner_top = highest_in_suit(&partner_trumps);
    if partner_top.rank >= opp_top {
        return None;
    }
    Some(lowest_in_suit(&my_trumps))
}

pub fn planned_lead_trump_disrupt(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    if contract.suit == NOTRUMP {
        return None;
    }
    let declarer = contract.declarer;
    if is_declarer_side(seat, declarer) {
        return None;
    }
    if board.tricks.is_empty() {
        return None;
    }
    let trump = contract.suit;
    let dummy = (declarer + 2) % 4;
    let dummy_max_side = SUITS4
        .iter()
        .filter(|&&s| s != trump)
        .map(|&s| hand_of(board, dummy).cards.iter().filter(|c| c.suit == s).count())
        .max()
        .unwrap_or(0);
    if dummy_max_side < 5 {
        return None;
    }
    let my_trumps: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == trump).collect();
    if my_trumps.len() < 3 {
        return None;
    }
    Some(lowest_in_suit(&my_trumps))
}

pub fn fourth_best(cards: &[Card]) -> Card {
    let mut v = cards.to_vec();
    v.sort_by_key(|c| c.rank);
    v[3]
}

pub fn planned_lead_partner_bid_suit(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if is_declarer_side(seat, declarer) {
        return None;
    }
    if board.tricks.is_empty() {
        return None;
    }
    let partner_suit = partner_bid_suit(board, seat)?;
    let trump = if contract.suit != NOTRUMP { Some(contract.suit) } else { None };
    if trump.is_some() && Some(partner_suit) == trump {
        return None;
    }
    let my_cards: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == partner_suit).collect();
    if my_cards.is_empty() {
        return None;
    }
    if my_cards.len() >= 4 {
        return Some(fourth_best(&my_cards));
    }
    if my_cards.len() == 3 {
        return Some(lowest_in_suit(&my_cards));
    }
    if my_cards.len() == 2 {
        return Some(highest_in_suit(&my_cards));
    }
    Some(my_cards[0])
}

fn longest_non_trump(by_suit: &[Vec<Card>; 4], trump: Option<Suit>) -> Option<(Suit, usize)> {
    let mut best: Option<(Suit, usize)> = None;
    for &s in SUITS4.iter() {
        if Some(s) == trump {
            continue;
        }
        let n = by_suit[s as usize].len();
        match best {
            None => best = Some((s, n)),
            Some((_, bn)) if n > bn => best = Some((s, n)),
            _ => {}
        }
    }
    best
}

pub fn planned_lead_defender_continuation(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if is_declarer_side(seat, declarer) {
        return None;
    }
    if board.tricks.is_empty() {
        return None;
    }
    let trump = if contract.suit != NOTRUMP { Some(contract.suit) } else { None };
    let by_suit = cards_by_suit(board, seat);
    let (longest, n) = longest_non_trump(&by_suit, trump)?;
    if n < 4 {
        return None;
    }
    Some(fourth_best(&by_suit[longest as usize]))
}

pub fn planned_lead_toward_strength(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if !is_declarer_side(seat, declarer) {
        return None;
    }
    let contract_suit = contract.suit;
    if contract_suit != NOTRUMP {
        if opponent_trump_count(board, declarer, contract_suit, &[]) > 0 {
            return None;
        }
    }
    let partner = partner_of(seat);
    let honor_blockers: [(Rank, u16); 3] = [
        (KING, rank_bit(ACE)),
        (QUEEN, rank_bit(ACE) | rank_bit(KING)),
        (JACK, rank_bit(ACE) | rank_bit(KING) | rank_bit(QUEEN)),
    ];
    for &suit in SUITS4.iter() {
        if suit == contract_suit {
            continue;
        }
        let my_cards: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == suit).collect();
        let partner_cards: Vec<Card> = hand_of(board, partner).cards.iter().copied().filter(|c| c.suit == suit).collect();
        if my_cards.is_empty() || partner_cards.is_empty() {
            continue;
        }
        let my_ranks: u16 = my_cards.iter().fold(0, |m, c| m | rank_bit(c.rank));
        let partner_ranks: u16 = partner_cards.iter().fold(0, |m, c| m | rank_bit(c.rank));
        for (honor, blockers) in honor_blockers {
            if partner_ranks & rank_bit(honor) != 0 && my_ranks & blockers == 0 {
                return Some(lowest_in_suit(&my_cards));
            }
        }
    }
    None
}

pub fn planned_lead_return_partner_suit(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if is_declarer_side(seat, declarer) {
        return None;
    }
    let t1 = board.tricks.first()?;
    if t1.cards.is_empty() {
        return None;
    }
    let partner = partner_of(seat);
    if t1.leader != partner {
        return None;
    }
    let t1_lead_suit = t1.cards[0].suit;
    let my_cards: Vec<Card> = hand_of(board, seat).cards.iter().copied().filter(|c| c.suit == t1_lead_suit).collect();
    if my_cards.is_empty() {
        return None;
    }
    Some(lowest_in_suit(&my_cards))
}

pub fn planned_opening_lead(board: &BoardState, seat: Seat) -> Option<Card> {
    let contract = board.contract.as_ref()?;
    let declarer = contract.declarer;
    if is_declarer_side(seat, declarer) {
        return None;
    }
    if seat != (declarer + 1) % 4 {
        return None;
    }
    if !board.tricks.is_empty() {
        return None;
    }
    let trump = if contract.suit != NOTRUMP { Some(contract.suit) } else { None };
    let by_suit = cards_by_suit(board, seat);

    if let Some(partner_suit) = partner_bid_suit(board, seat) {
        let cards = &by_suit[partner_suit as usize];
        if !cards.is_empty() && (trump.is_none() || Some(partner_suit) != trump) {
            if let Some(seq) = three_card_sequence_top(cards) {
                return Some(seq);
            }
            if cards.len() >= 4 {
                return Some(fourth_best(cards));
            }
            if cards.len() == 2 {
                return Some(highest_in_suit(cards));
            }
            if cards.len() == 3 {
                return Some(lowest_in_suit(cards));
            }
            if cards.len() == 1 {
                return Some(cards[0]);
            }
        }
    }

    for &suit in SUITS4.iter() {
        if Some(suit) == trump {
            continue;
        }
        if let Some(seq) = three_card_sequence_top(&by_suit[suit as usize]) {
            return Some(seq);
        }
    }

    if let Some((longest, n)) = longest_non_trump(&by_suit, trump) {
        if n >= 4 {
            return Some(fourth_best(&by_suit[longest as usize]));
        }
    }
    None
}

pub fn planned_card(board: &BoardState, seat: Seat, current_trick_cards: &[Card]) -> Option<Card> {
    let cfg = get_planner_config();
    if !current_trick_cards.is_empty() {
        return planned_follow(board, seat, current_trick_cards);
    }
    if cfg.phase_3_opening_lead {
        if let Some(c) = planned_opening_lead(board, seat) {
            return Some(c);
        }
    }
    if cfg.phase_11_return_partner {
        if let Some(c) = planned_lead_return_partner_suit(board, seat) {
            return Some(c);
        }
    }
    if cfg.phase_13_4th_best {
        if let Some(c) = planned_lead_defender_continuation(board, seat) {
            return Some(c);
        }
    }
    if cfg.phase_1_trump_lead {
        if let Some(c) = planned_lead(board, seat, current_trick_cards) {
            return Some(c);
        }
    }
    if cfg.phase_5_cash_short {
        if let Some(c) = planned_lead_cash_short_side(board, seat) {
            return Some(c);
        }
    }
    if cfg.phase_9_length_dev {
        if let Some(c) = planned_lead_develop_length(board, seat) {
            return Some(c);
        }
    }
    if cfg.phase_25_k_loc_finesse {
        if let Some(c) = planned_lead_finesse(board, seat) {
            return Some(c);
        }
    }
    None
}
