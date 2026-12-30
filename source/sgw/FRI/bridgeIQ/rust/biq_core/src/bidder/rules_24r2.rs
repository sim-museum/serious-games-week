// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder_base::{bid, double, is_legal_bid, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_next, seat_partner, suit_to_char, Bid, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};

const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

fn sc(s: Suit) -> char {
    suit_to_char(s)
}

fn sl(e: &HandEval, s: Suit) -> i64 {
    e.suit_lengths[s as usize]
}

fn legal(state: &AuctionState, b: &Bid) -> bool {
    is_legal_bid(Some(b), state.seat, &state.bids).unwrap_or(false)
}

fn real(b: &Bid) -> bool {
    !b.is_pass
}

fn is_major(s: Option<Suit>) -> bool {
    s == Some(SPADES) || s == Some(HEARTS)
}

fn major_open_min(system: &BiddingSystem) -> i64 {
    if system.has("open.major.five_cards") || system.has("open.major.five_cards_seats_1_2") || system.strong_open_call == "1C" {
        5
    } else {
        4
    }
}

fn single_raise_min(system: &BiddingSystem) -> i64 {
    if major_open_min(system) == 4 { 4 } else { 3 }
}

pub fn compete_24r2(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !crate::fixes::bid_24r2() {
        return None;
    }
    total_tricks_passout(state, e, system)
        .or_else(|| preemptive_overcall_raise(state, e))
        .or_else(|| balance_one_level(state, e))
}

fn total_tricks_passout(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    let me = state.seat;
    let pd = seat_partner(me);
    let opener = state.opener_seat?;
    if opener != me && opener != pd {
        return None;
    }
    let op = state.opening_bid.as_ref()?;
    if op.level != 1 || !is_major(op.suit) {
        return None;
    }
    let m = op.suit.unwrap();
    let ours: Vec<&Bid> = state.bids.iter().filter(|(s, b)| (*s == me || *s == pd) && real(b)).map(|(_, b)| b).collect();
    if ours.len() != 2 || !(ours[1].level == 2 && ours[1].suit == Some(m) && !ours[1].is_double) {
        return None;
    }
    let theirs: Vec<&Bid> = state.bids.iter().filter(|(s, b)| *s != me && *s != pd && real(b)).map(|(_, b)| b).collect();
    if theirs.len() != 1 {
        return None;
    }
    let t = theirs[0];
    let ts = t.suit?;
    if t.is_double || t.is_redouble || t.level != 2 || ts == NOTRUMP || ts == m {
        return None;
    }
    let (ls, _) = state.last_non_pass.as_ref()?;
    if *ls != seat_next(me) || state.consecutive_passes != 2 {
        return None;
    }
    let i_opened = opener == me;
    let partner_min = if i_opened { single_raise_min(system) } else { major_open_min(system) };
    let trumps = sl(e, m) + partner_min;
    let three = bid(
        3,
        m,
        false,
        &format!(
            "3{}: we hold at least {trumps} trumps ({} in my hand, {partner_min}+ shown by partner); with nine trumps the law of total tricks says compete to the three level rather than let them play 2{}",
            sc(m),
            sl(e, m),
            sc(ts)
        ),
    );
    if trumps >= 9 && legal(state, &three) {
        return Some(three);
    }
    if i_opened && trumps == 8 && sl(e, ts) <= 1 && e.hcp >= 12 && SHDC.iter().all(|&s| s == m || s == ts || sl(e, s) >= 3) {
        let x = double(&format!(
            "X: competitive takeout double of 2{} ({} in {}, {} HCP). We have an eight-card {} fit and they have stopped at the two level: do not sell out. Partner bids 3{}, a new suit, or passes for penalties",
            sc(ts),
            sl(e, ts),
            sc(ts),
            e.hcp,
            sc(m),
            sc(m)
        ));
        if legal(state, &x) {
            return Some(x);
        }
    }
    None
}

fn preemptive_overcall_raise(state: &AuctionState, e: &HandEval) -> Option<Bid> {
    let me = state.seat;
    let pd = seat_partner(me);
    let opener = state.opener_seat?;
    if opener == me || opener == pd || !state.my_bids.iter().all(|b| b.is_pass) || state.my_bids.len() > 1 {
        return None;
    }
    let op = state.opening_bid.as_ref()?;
    let os = op.suit?;
    if op.level != 1 || os == NOTRUMP {
        return None;
    }
    let pb: Vec<&Bid> = state.partner_bids.iter().filter(|b| real(b)).collect();
    if pb.len() != 1 || pb[0].level != 1 || !is_major(pb[0].suit) || pb[0].is_double {
        return None;
    }
    let m = pb[0].suit.unwrap();
    let after: Vec<&Bid> = state
        .bids
        .iter()
        .skip_while(|(s, b)| !(*s == pd && real(b)))
        .skip(1)
        .map(|(_, b)| b)
        .collect();
    if after.len() != 1 {
        return None;
    }
    let rho = after[0];
    if !(rho.is_pass || (rho.level == 2 && rho.suit == Some(os) && !rho.is_double)) {
        return None;
    }
    if sl(e, m) < 4 || !(4..=9).contains(&e.hcp) {
        return None;
    }
    let cand = bid(
        3,
        m,
        false,
        &format!(
            "3{}: preemptive jump raise of partner's overcall: four trumps and {} HCP. Partner's five and my four make nine trumps, so the law of total tricks says the three level, and it takes bidding room from the opening side",
            sc(m),
            e.hcp
        ),
    );
    legal(state, &cand).then_some(cand)
}

fn balance_one_level(state: &AuctionState, e: &HandEval) -> Option<Bid> {
    let me = state.seat;
    let calls: Vec<&(crate::models::Seat, Bid)> = state.bids.iter().skip_while(|(_, b)| b.is_pass).collect();
    if calls.len() != 3 || !(calls[1].1.is_pass && calls[2].1.is_pass) {
        return None;
    }
    let (os_seat, op) = (calls[0].0, &calls[0].1);
    if os_seat != seat_next(me) || op.level != 1 || op.is_double {
        return None;
    }
    let os = op.suit?;
    if os == NOTRUMP || !state.my_bids.iter().all(|b| b.is_pass) {
        return None;
    }
    if !(8..=11).contains(&e.hcp) || sl(e, os) > 1 || !SHDC.iter().all(|&s| s == os || sl(e, s) >= 3) || SHDC.iter().any(|&s| sl(e, s) >= 6) {
        return None;
    }
    let x = double(&format!(
        "Balancing takeout X of their 1{}: {} HCP, {} in {}, support for the other suits. Their opening was passed round to me, so partner may hold the values I lack: in the pass-out seat a double needs about a king less",
        sc(os),
        e.hcp,
        sl(e, os),
        sc(os)
    ));
    legal(state, &x).then_some(x)
}
