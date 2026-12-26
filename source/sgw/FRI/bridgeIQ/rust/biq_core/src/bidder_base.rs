// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{
    seat_is_ns, seat_next, seat_partner, Bid, Card, Hand, Seat, Suit, Vulnerability, CLUBS, DIAMONDS, HEARTS, NOTRUMP,
    SPADES,
};

#[derive(Clone, Debug, PartialEq)]
pub struct HandEval {
    pub hcp: i64,
    pub suit_lengths: [i64; 4],
    pub suit_hcp: [i64; 4],
    pub distribution: [i64; 4],
    pub longest_suit: Suit,
    pub second_suit: Option<Suit>,
    pub is_balanced: bool,
    pub is_semi_balanced: bool,
    pub voids: i64,
    pub singletons: i64,
    pub doubletons: i64,
    pub losers: i64,
    pub controls: i64,
    pub quick_tricks: f64,
    pub playing_tricks: f64,
    pub five_card_majors: Vec<Suit>,
    pub six_card_suits: Vec<Suit>,
    pub has_ace: [bool; 4],
    pub has_king: [bool; 4],
    pub has_queen: [bool; 4],
    pub top5: [i64; 4],
}

fn card_hcp(c: &Card) -> i64 {
    (4 - c.rank as i64).max(0)
}

fn has_rank(cards: &[Card], rank: u8) -> bool {
    cards.iter().any(|c| c.rank == rank)
}

fn losing_trick_count(by_suit: &[Vec<Card>; 4]) -> i64 {
    let mut total = 0;
    for cards in by_suit {
        let n = cards.len() as i64;
        if n == 0 {
            continue;
        }
        let max_losers = n.min(3);
        let mut loser = max_losers;
        if has_rank(cards, 0) {
            loser -= 1;
        }
        if has_rank(cards, 1) && max_losers >= 2 {
            loser -= 1;
        }
        if has_rank(cards, 2) && max_losers >= 3 {
            loser -= 1;
        }
        total += loser;
    }
    total
}

fn controls(by_suit: &[Vec<Card>; 4]) -> i64 {
    let mut total = 0;
    for cards in by_suit {
        for c in cards {
            if c.rank == 0 {
                total += 2;
            } else if c.rank == 1 {
                total += 1;
            }
        }
    }
    total
}

fn quick_tricks(by_suit: &[Vec<Card>; 4]) -> f64 {
    let mut total = 0.0;
    for cards in by_suit {
        let n = cards.len();
        let (a, k, q) = (has_rank(cards, 0), has_rank(cards, 1), has_rank(cards, 2));
        if a && k {
            total += 2.0;
        } else if a && q {
            total += 1.5;
        } else if a {
            total += 1.0;
        } else if k && q {
            total += 1.0;
        } else if k && n >= 2 {
            total += 0.5;
        }
    }
    total
}

fn playing_tricks(by_suit: &[Vec<Card>; 4]) -> f64 {
    let mut total = 0.0;
    for cards in by_suit {
        let n = cards.len() as i64;
        if n == 0 {
            continue;
        }
        let (a, k, q) = (has_rank(cards, 0), has_rank(cards, 1), has_rank(cards, 2));
        if a {
            total += 1.0;
        }
        if k && n >= 2 {
            total += 1.0;
        }
        if q && n >= 3 && (a || k) {
            total += 1.0;
        }
        if n > 3 {
            total += (n - 3) as f64;
        }
    }
    total
}

pub fn evaluate_hand(hand: &Hand) -> HandEval {
    let mut by_suit: [Vec<Card>; 4] = [vec![], vec![], vec![], vec![]];
    for c in &hand.cards {
        by_suit[c.suit as usize].push(*c);
    }
    let mut suit_lengths = [0i64; 4];
    let mut suit_hcp = [0i64; 4];
    for s in 0..4 {
        suit_lengths[s] = by_suit[s].len() as i64;
        suit_hcp[s] = by_suit[s].iter().map(card_hcp).sum();
    }
    let hcp: i64 = suit_hcp.iter().sum();

    let mut dist = suit_lengths;
    dist.sort_by(|a, b| b.cmp(a));
    let is_balanced = matches!(dist, [4, 3, 3, 3] | [4, 4, 3, 2] | [5, 3, 3, 2]);
    let is_semi_balanced = dist == [5, 3, 3, 2];

    let voids = suit_lengths.iter().filter(|&&v| v == 0).count() as i64;
    let singletons = suit_lengths.iter().filter(|&&v| v == 1).count() as i64;
    let doubletons = suit_lengths.iter().filter(|&&v| v == 2).count() as i64;

    let mut sorted_suits: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];
    sorted_suits.sort_by(|&a, &b| {
        let ka = (suit_lengths[a as usize], -(a as i64));
        let kb = (suit_lengths[b as usize], -(b as i64));
        kb.cmp(&ka)
    });
    let longest_suit = sorted_suits[0];
    let second_suit = if suit_lengths[sorted_suits[1] as usize] >= 4 { Some(sorted_suits[1]) } else { None };

    let five_card_majors = [SPADES, HEARTS].into_iter().filter(|&s| suit_lengths[s as usize] >= 5).collect();
    let six_card_suits = (0..4u8).filter(|&s| suit_lengths[s as usize] >= 6).collect();

    let mut has_ace = [false; 4];
    let mut has_king = [false; 4];
    let mut has_queen = [false; 4];
    let mut top5 = [0i64; 4];
    for s in 0..4 {
        has_ace[s] = has_rank(&by_suit[s], 0);
        has_king[s] = has_rank(&by_suit[s], 1);
        has_queen[s] = has_rank(&by_suit[s], 2);
        top5[s] = by_suit[s].iter().filter(|c| c.rank <= 4).count() as i64;
    }

    HandEval {
        hcp,
        suit_lengths,
        suit_hcp,
        distribution: dist,
        longest_suit,
        second_suit,
        is_balanced,
        is_semi_balanced,
        voids,
        singletons,
        doubletons,
        losers: losing_trick_count(&by_suit),
        controls: controls(&by_suit),
        quick_tricks: quick_tricks(&by_suit),
        playing_tricks: playing_tricks(&by_suit),
        five_card_majors,
        six_card_suits,
        has_ace,
        has_king,
        has_queen,
        top5,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AuctionState {
    pub seat: Seat,
    pub dealer: Seat,
    pub bids: Vec<(Seat, Bid)>,
    pub last_non_pass: Option<(Seat, Bid)>,
    pub consecutive_passes: i64,
    pub opener_seat: Option<Seat>,
    pub opening_bid: Option<Bid>,
    pub partner_bids: Vec<Bid>,
    pub my_bids: Vec<Bid>,
    pub rho_bids: Vec<Bid>,
    pub lho_bids: Vec<Bid>,
    pub suit_bid_by_partner: Vec<Suit>,
    pub suit_bid_by_me: Vec<Suit>,
    pub suit_bid_by_opps: Vec<Suit>,
    pub opp_overcalled: bool,
    pub is_competitive: bool,
    pub last_suit_bid: Option<Suit>,
    pub last_level: i64,
    pub vulnerability: Vulnerability,
}

pub fn parse_auction(seat: Seat, dealer: Seat, auction: &[Bid], vulnerability: Vulnerability) -> AuctionState {
    let mut bids: Vec<(Seat, Bid)> = Vec::with_capacity(auction.len());
    let mut bidder = dealer;
    for b in auction {
        bids.push((bidder, b.clone()));
        bidder = seat_next(bidder);
    }

    let mut last_non_pass = None;
    let mut consecutive_passes = 0;
    for (s, b) in bids.iter().rev() {
        if !b.is_pass {
            last_non_pass = Some((*s, b.clone()));
            break;
        }
        consecutive_passes += 1;
    }

    let mut opener_seat = None;
    let mut opening_bid = None;
    for (s, b) in &bids {
        if !b.is_pass {
            opener_seat = Some(*s);
            opening_bid = Some(b.clone());
            break;
        }
    }

    let partner = seat_partner(seat);
    let lho = seat_next(seat);
    let rho = seat_next(seat_next(lho));

    let by = |who: Seat| -> Vec<Bid> { bids.iter().filter(|(s, b)| *s == who && !b.is_pass).map(|(_, b)| b.clone()).collect() };
    let partner_bids = by(partner);
    let my_bids = by(seat);
    let rho_bids = by(rho);
    let lho_bids = by(lho);

    let suits = |bs: &[Bid]| -> Vec<Suit> { bs.iter().filter_map(|b| b.suit).filter(|&s| s != NOTRUMP).collect() };
    let suit_bid_by_partner = suits(&partner_bids);
    let suit_bid_by_me = suits(&my_bids);
    let mut opps = rho_bids.clone();
    opps.extend(lho_bids.iter().cloned());
    let suit_bid_by_opps = suits(&opps);

    let opp_overcalled = !opps.is_empty();
    let last_suit_bid = last_non_pass.as_ref().and_then(|(_, b)| b.suit);
    let last_level = last_non_pass.as_ref().map(|(_, b)| b.level).unwrap_or(0);

    AuctionState {
        seat,
        dealer,
        bids,
        last_non_pass,
        consecutive_passes,
        opener_seat,
        opening_bid,
        partner_bids,
        my_bids,
        rho_bids,
        lho_bids,
        suit_bid_by_partner,
        suit_bid_by_me,
        suit_bid_by_opps,
        opp_overcalled,
        is_competitive: opp_overcalled,
        last_suit_bid,
        last_level,
        vulnerability,
    }
}

pub fn bid(level: i64, suit: Suit, alert: bool, why: &str) -> Bid {
    Bid { level, suit: Some(suit), alert, explanation: why.to_string(), ..Default::default() }
}

pub fn passb(why: &str) -> Bid {
    Bid { is_pass: true, explanation: why.to_string(), ..Default::default() }
}

pub fn double(why: &str) -> Bid {
    Bid { is_double: true, explanation: why.to_string(), ..Default::default() }
}

pub fn bid_rank(suit: Suit) -> Result<i64, String> {
    match suit {
        CLUBS => Ok(0),
        DIAMONDS => Ok(1),
        HEARTS => Ok(2),
        SPADES => Ok(3),
        NOTRUMP => Ok(4),
        _ => Err(format!("KeyError: {suit}")),
    }
}

pub fn is_legal_after(prev_level: i64, prev_suit: Option<Suit>, level: i64, suit: Option<Suit>) -> Result<bool, String> {
    if level > prev_level {
        return Ok(true);
    }
    if level < prev_level {
        return Ok(false);
    }
    let Some(ps) = prev_suit else { return Ok(false) };
    let Some(s) = suit else { return Err("KeyError: None".into()) };
    Ok(bid_rank(s)? > bid_rank(ps)?)
}

pub fn is_legal_bid(b: Option<&Bid>, seat: Seat, bids: &[(Seat, Bid)]) -> Result<bool, String> {
    let Some(b) = b else { return Ok(true) };
    if b.is_pass {
        return Ok(true);
    }
    let last = bids.iter().rev().find(|(_, x)| !x.is_pass);
    let theirs = matches!(last, Some((ls, _)) if seat_is_ns(*ls) != seat_is_ns(seat));
    if b.is_double {
        return Ok(matches!(last, Some((_, l)) if theirs && !l.is_double && !l.is_redouble));
    }
    if b.is_redouble {
        return Ok(matches!(last, Some((_, l)) if theirs && l.is_double));
    }
    let Some(suit) = b.suit else { return Ok(false) };
    if b.level < 1 || b.level > 7 {
        return Ok(false);
    }
    let last_suit = bids.iter().rev().map(|(_, x)| x).find(|x| !x.is_pass && !x.is_double && !x.is_redouble);
    let Some(ls) = last_suit else { return Ok(true) };
    if b.level > ls.level {
        return Ok(true);
    }
    if b.level == ls.level {
        let lsu = ls.suit.ok_or("KeyError: None")?;
        return Ok(bid_rank(suit)? > bid_rank(lsu)?);
    }
    Ok(false)
}

pub fn highest_strain_bid(auction: &[Bid]) -> Result<Option<Bid>, String> {
    let mut out: Option<&Bid> = None;
    for b in auction {
        if b.is_pass || b.is_double || b.is_redouble {
            continue;
        }
        let Some(bs) = b.suit else { continue };
        let Some(o) = out else {
            out = Some(b);
            continue;
        };
        if b.level > o.level || (b.level == o.level && bid_rank(bs)? > bid_rank(o.suit.ok_or("KeyError: None")?)?) {
            out = Some(b);
        }
    }
    Ok(out.cloned())
}

pub fn legalize_bid(chosen: Option<&Bid>, seat: Seat, bids: &[(Seat, Bid)]) -> Result<Bid, String> {
    let Some(chosen) = chosen else { return Ok(passb("")) };
    if chosen.is_pass {
        return Ok(chosen.clone());
    }
    let partner = seat_partner(seat);
    let last_call = bids.iter().rev().find(|(_, b)| !b.is_pass);
    if chosen.is_double {
        match last_call {
            Some((s, b)) if !(b.is_double || b.is_redouble || *s == seat || *s == partner) => return Ok(chosen.clone()),
            _ => return Ok(passb("")),
        }
    }
    if chosen.is_redouble {
        match last_call {
            Some((s, b)) if b.is_double && !(*s == seat || *s == partner) => return Ok(chosen.clone()),
            _ => return Ok(passb("")),
        }
    }
    let all: Vec<Bid> = bids.iter().map(|(_, b)| b.clone()).collect();
    let Some(high) = highest_strain_bid(&all)? else { return Ok(chosen.clone()) };
    let hsuit = high.suit.ok_or("KeyError: None")?;
    if chosen.level > high.level {
        return Ok(chosen.clone());
    }
    let csuit = chosen.suit.ok_or("KeyError: None")?;
    if chosen.level == high.level && bid_rank(csuit)? > bid_rank(hsuit)? {
        return Ok(chosen.clone());
    }
    let mut target = high.level;
    if bid_rank(csuit)? <= bid_rank(hsuit)? {
        target += 1;
    }
    if target > 7 {
        return Ok(passb(""));
    }
    Ok(Bid {
        level: target,
        suit: Some(csuit),
        alert: chosen.alert,
        explanation: format!("{} [legalized from {}{}]", chosen.explanation, chosen.level, crate::models::suit_to_char(csuit)),
        ..Default::default()
    })
}
