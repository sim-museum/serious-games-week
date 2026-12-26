// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::auction_context::_plays_transfers;
use super::callspec;
use super::nb_l0::{self, NtSys};
use super::side_systems::{self, SysArg};
use crate::bidder_base::parse_auction;
use crate::bidding_systems::{BiddingSystem, Rules};
use crate::models::{
    seat_is_ns, seat_next, seat_partner, Bid, Card, Seat, Suit, Vulnerability, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES,
};
use std::sync::LazyLock;

pub static CALLSPEC_INFER: LazyLock<bool> = LazyLock::new(|| std::env::var("BIQ_INFER_CALLSPEC").map(|v| v == "1").unwrap_or(true));

const S: Suit = SPADES;
const H: Suit = HEARTS;
const D: Suit = DIAMONDS;
const C: Suit = CLUBS;
const NT: Suit = NOTRUMP;
const ALL4: [Suit; 4] = [S, H, D, C];

#[derive(Clone, Debug)]
pub struct Trick {
    pub cards: Vec<Card>,
    pub leader: Seat,
}

#[derive(Clone, Debug)]
pub struct Board {
    pub dealer: Seat,
    pub vulnerability: Vulnerability,
    pub auction: Vec<Bid>,
    pub tricks: Vec<Trick>,
    pub current_trick: Option<Trick>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SeatConstraints {
    pub hcp_min: i64,
    pub hcp_max: i64,
    pub suit_len: Vec<(i64, (i64, i64))>,
    pub reasons: Vec<String>,
}

impl Default for SeatConstraints {
    fn default() -> Self {
        SeatConstraints { hcp_min: 0, hcp_max: 37, suit_len: vec![], reasons: vec![] }
    }
}

impl SeatConstraints {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_len(&self, k: i64) -> Option<(i64, i64)> {
        self.suit_len.iter().find(|(s, _)| *s == k).map(|(_, v)| *v)
    }

    fn put_len(&mut self, k: i64, v: (i64, i64)) {
        if let Some(e) = self.suit_len.iter_mut().find(|(s, _)| *s == k) {
            e.1 = v;
        } else {
            self.suit_len.push((k, v));
        }
    }

    pub fn tighten_hcp(&mut self, lo: i64, hi: i64, reason: impl Into<String>) {
        let new_lo = self.hcp_min.max(lo);
        let new_hi = self.hcp_max.min(hi);
        if new_lo <= new_hi {
            self.hcp_min = new_lo;
            self.hcp_max = new_hi;
            self.reasons.push(reason.into());
        }
    }

    pub fn set_suit_len(&mut self, suit: Suit, lo: i64, hi: i64, reason: impl Into<String>) {
        let (cur_lo, cur_hi) = self.get_len(suit as i64).unwrap_or((0, 13));
        let new_lo = cur_lo.max(lo);
        let new_hi = cur_hi.min(hi);
        if new_lo <= new_hi {
            self.put_len(suit as i64, (new_lo, new_hi));
            self.reasons.push(reason.into());
        }
    }
}

pub type Constraints = [SeatConstraints; 4];

fn fresh() -> Constraints {
    [SeatConstraints::new(), SeatConstraints::new(), SeatConstraints::new(), SeatConstraints::new()]
}

pub fn _is_natural_suit_bid(b: &Bid) -> bool {
    !b.is_pass && !b.is_double && !b.is_redouble && b.suit.is_some() && b.suit != Some(NT)
}

pub fn _is_nt(b: &Bid) -> bool {
    !b.is_pass && !b.is_double && !b.is_redouble && b.suit == Some(NT)
}

pub fn _suit_char(s: Option<Suit>) -> &'static str {
    match s {
        Some(S) => "♠",
        Some(H) => "♥",
        Some(D) => "♦",
        Some(C) => "♣",
        _ => "NT",
    }
}

fn sc(s: Option<Suit>) -> &'static str {
    _suit_char(s)
}

fn is_call(b: &Bid) -> bool {
    !b.is_pass && !b.is_double && !b.is_redouble
}

fn is_major(s: Option<Suit>) -> bool {
    s == Some(H) || s == Some(S)
}

fn is_nat(s: Option<Suit>) -> bool {
    matches!(s, Some(x) if x != NT)
}

fn su(s: Option<Suit>) -> Suit {
    s.unwrap_or(NT)
}

pub struct Rr<'a>(Option<&'a Rules>);

impl Rr<'_> {
    fn has(&self, k: &str) -> bool {
        self.0.map_or(false, |r| r.contains(k))
    }
    fn any_prefix(&self, p: &str) -> bool {
        self.0.map_or(false, |r| r.keys().any(|k| k.starts_with(p)))
    }
}

pub fn infer_constraints(board: &Board, system: Option<&BiddingSystem>) -> Constraints {
    if !side_systems::active() {
        return _infer_constraints_one(board, system);
    }
    let ns = side_systems::for_seat(0, system);
    let ew = side_systems::for_seat(1, system);
    let identical = side_systems::names().iter().all(|(_, n)| n.is_none());
    let arg = |x: &Option<BiddingSystem>| match x {
        None => SysArg::None,
        Some(s) => SysArg::Obj(s.clone()),
    };
    if side_systems::same(&arg(&ns), &arg(&ew), identical) {
        return _infer_constraints_one(board, ns.as_ref());
    }
    let a = _infer_constraints_one(board, ns.as_ref());
    let b = _infer_constraints_one(board, ew.as_ref());
    let mut out = fresh();
    for s in 0..4u8 {
        out[s as usize] = if seat_is_ns(s) { a[s as usize].clone() } else { b[s as usize].clone() };
    }
    out
}

pub fn _infer_constraints_one(board: &Board, system: Option<&BiddingSystem>) -> Constraints {
    let mut out = fresh();
    let auction: &Vec<Bid> = &board.auction;
    if auction.is_empty() {
        return out;
    }
    let nt_min = system.map_or(15, |s| s.one_nt_min_hcp);
    let nt_max = system.map_or(17, |s| s.one_nt_max_hcp);
    let strong_call: String = system.map_or("2C".to_string(), |s| s.strong_open_call.clone());
    let raw_rules = Rr(system.map(|s| &s.raw_rules));
    let is_precision = strong_call == "1C";

    let mut seats: Vec<Seat> = Vec::with_capacity(auction.len());
    let mut seat = board.dealer;
    for _ in auction {
        seats.push(seat);
        seat = seat_next(seat);
    }

    let Some(opener_idx) = auction.iter().position(is_call) else {
        for s in 0..4usize {
            out[s].tighten_hcp(0, 11, "passed throughout (no opener)");
        }
        return out;
    };

    let opener_seat = seats[opener_idx];
    let opener_partner = seat_partner(opener_seat);

    for s in 0..4u8 {
        let bids_by_seat: Vec<&Bid> = auction.iter().enumerate().filter(|(i, _)| seats[*i] == s).map(|(_, b)| b).collect();
        if bids_by_seat.iter().all(|b| b.is_pass) && !bids_by_seat.is_empty() {
            out[s as usize].tighten_hcp(0, 9, "passed throughout");
        }
    }

    let op_bid = &auction[opener_idx];
    if !_chart_tighten(&mut out[opener_seat as usize], board, system, auction, opener_idx as i64) {
        _annotate_opening(&mut out[opener_seat as usize], op_bid, system, nt_min, nt_max, &strong_call, &raw_rules, is_precision);
    }
    let strong_1c = is_precision && op_bid.level == 1 && op_bid.suit == Some(C);

    let mut opener_acts = 0;
    let mut responder_acts = 0;
    let mut responder_first_bid: Option<Bid> = None;
    let mut last_opener_bid_idx = opener_idx;
    let mut agreed_trump: Option<Suit> = None;
    for i in opener_idx + 1..auction.len() {
        let b = &auction[i];
        let s = seats[i];
        if b.is_pass {
            continue;
        }
        if b.is_double || b.is_redouble {
            let is_neg_double_by_responder = s == opener_partner && responder_acts == 0;
            let is_opp_double = s != opener_seat && s != opener_partner;
            if !(is_neg_double_by_responder || is_opp_double) {
                continue;
            }
        }
        if s == opener_seat {
            opener_acts += 1;
            if !strong_1c {
                _annotate_opener_rebid(
                    &mut out[opener_seat as usize],
                    op_bid,
                    b,
                    last_opener_bid_idx,
                    i,
                    auction,
                    &seats,
                    system,
                    opener_acts,
                    responder_first_bid.as_ref(),
                );
            }
            last_opener_bid_idx = i;
        } else if s == opener_partner {
            responder_acts += 1;
            if responder_acts == 1 {
                responder_first_bid = Some(b.clone());
                let mut intervening: Option<&Bid> = None;
                for j in opener_idx + 1..i {
                    let bj = &auction[j];
                    let sj = seats[j];
                    if sj != opener_partner && is_call(bj) {
                        intervening = Some(bj);
                        break;
                    }
                }
                let responder_passed_first = (0..i).any(|j| seats[j] == opener_partner && auction[j].is_pass);
                if _chart_tighten(&mut out[opener_partner as usize], board, system, auction, i as i64) {
                    continue;
                }
                _annotate_response(&mut out[opener_partner as usize], op_bid, b, system, intervening, responder_passed_first);
            } else {
                _annotate_responder_rebid(
                    &mut out[opener_partner as usize],
                    op_bid,
                    responder_first_bid.as_ref(),
                    b,
                    auction,
                    i,
                    &seats,
                    system,
                    Some(opener_seat),
                );
            }
        } else {
            let own_before = (0..i).any(|j| seats[j] == s && !auction[j].is_pass);
            let partner_before = (0..i).any(|j| seats[j] == seat_partner(s) && !auction[j].is_pass);
            if !own_before && !partner_before {
                _annotate_overcall(&mut out[s as usize], b, system, Some(op_bid));
            }
        }
        if (s == opener_seat || s == opener_partner) && is_nat(b.suit) && is_call(b) {
            if let Some(t) = _maybe_agreed_trump(&auction[..=i], &seats[..=i], opener_seat, opener_partner) {
                agreed_trump = Some(t);
            }
        }
        if is_call(b) && b.suit == Some(NT) && (b.level == 4 || b.level == 5) && (s == opener_seat || s == opener_partner) {
            _annotate_blackwood_ask(&mut out[s as usize], b, agreed_trump);
        }
        if b.level == 5 && is_nat(b.suit) && i >= 1 && (s == opener_seat || s == opener_partner) {
            for j in (0..i).rev() {
                let jb = &auction[j];
                if jb.suit == Some(NT) && jb.level == 4 && !jb.is_pass {
                    let js = seats[j];
                    if js == seat_partner(s) {
                        _annotate_keycard_response(&mut out[s as usize], b, agreed_trump);
                    }
                    break;
                }
                if !jb.is_pass {
                    break;
                }
            }
        }
    }
    _apply_charts(board, system, out)
}

fn chart_for(system: &BiddingSystem, seats: &[Seat], auction: &[Bid], first: usize, i: usize, seat: Seat) -> Option<Vec<callspec::CallSpec>> {
    let sc1 = system.strong_open_call == "1C";
    if i == first {
        return Some(if sc1 { callspec::precision_openings() } else { callspec::standard_openings(Some(system)) });
    }
    if first as i64 == i as i64 - 2 && seats[first] == seat_partner(seat) && auction[i - 1].is_pass {
        let op = &auction[first];
        if op.level == 1 && op.suit == Some(C) && sc1 {
            return Some(callspec::precision_1c_responses(Some(system)));
        } else if op.level == 1 && op.suit == Some(D) && sc1 {
            return Some(callspec::precision_1d_responses());
        } else if op.level == 1 && op.suit == Some(NT) && nb_l0::_nt_transfers(NtSys::Plain(system), "1NT") {
            return Some(callspec::nt_responses());
        }
    }
    None
}

pub fn _chart_tighten(c: &mut SeatConstraints, board: &Board, system: Option<&BiddingSystem>, auction: &[Bid], i: i64) -> bool {
    if !*CALLSPEC_INFER {
        return false;
    }
    let Some(system) = system else { return false };
    let r = (|| -> Result<bool, String> {
        let seats: Vec<Seat> = (0..auction.len()).map(|k| ((board.dealer as usize + k) % 4) as Seat).collect();
        let Some(first) = auction.iter().position(|b| !b.is_pass) else { return Ok(false) };
        let i = i as usize;
        let (seat, b) = (seats[i], &auction[i]);
        let Some(chart) = chart_for(system, &seats, auction, first, i, seat) else { return Ok(false) };
        let st = parse_auction(seat, board.dealer, &auction[..i], board.vulnerability);
        let key = callspec::call_key(b)?;
        let Some(sh) = callspec::shown_by_call(&chart, &key, system, Some(&st))? else { return Ok(false) };
        c.tighten_hcp(sh.hcp.0, sh.hcp.1, format!("chart: {key} shows {}-{} HCP", sh.hcp.0, sh.hcp.1));
        for (s, (lo, hi)) in &sh.lengths {
            c.set_suit_len(*s, *lo, *hi, format!("chart: {key} shows {lo}-{hi} {}", sc(Some(*s))));
        }
        Ok(true)
    })();
    r.unwrap_or(false)
}

pub fn _apply_charts(board: &Board, system: Option<&BiddingSystem>, mut out: Constraints) -> Constraints {
    if !*CALLSPEC_INFER {
        return out;
    }
    let Some(system) = system else { return out };
    let auction: &[Bid] = &board.auction;
    let seats: Vec<Seat> = (0..auction.len()).map(|i| ((board.dealer as usize + i) % 4) as Seat).collect();
    let nonpass: Vec<usize> = auction.iter().enumerate().filter(|(_, b)| !b.is_pass).map(|(i, _)| i).collect();
    if nonpass.is_empty() {
        return out;
    }
    let first = nonpass[0];
    let _ = (|| -> Result<(), String> {
        for &i in &nonpass {
            let seat = seats[i];
            if nonpass.iter().filter(|&&k| seats[k] == seat).count() != 1 {
                continue;
            }
            let b = &auction[i];
            let Some(chart) = chart_for(system, &seats, auction, first, i, seat) else { continue };
            let st = parse_auction(seat, board.dealer, &auction[..i], board.vulnerability);
            let key = callspec::call_key(b)?;
            let Some(sh) = callspec::shown_by_call(&chart, &key, system, Some(&st))? else { continue };
            let mut c = SeatConstraints::new();
            c.hcp_min = sh.hcp.0;
            c.hcp_max = sh.hcp.1;
            for (s, (lo, hi)) in &sh.lengths {
                c.put_len(*s as i64, (*lo, *hi));
            }
            c.reasons.push(format!("chart: {key} shows {}-{} HCP", sh.hcp.0, sh.hcp.1));
            out[seat as usize] = c;
        }
        Ok(())
    })();
    out
}

pub fn _maybe_agreed_trump(auction_so_far: &[Bid], seats_so_far: &[Seat], opener_seat: Seat, opener_partner: Seat) -> Option<Suit> {
    let mut last_o: Option<Suit> = None;
    let mut last_p: Option<Suit> = None;
    for (i, b) in auction_so_far.iter().enumerate() {
        let s = seats_so_far[i];
        if s != opener_seat && s != opener_partner {
            continue;
        }
        if b.is_pass || b.is_double || b.is_redouble || b.suit.is_none() || b.suit == Some(NT) {
            continue;
        }
        if s == opener_seat {
            last_o = b.suit;
        } else {
            last_p = b.suit;
        }
    }
    if last_o.is_some() && last_o == last_p {
        return last_o;
    }
    None
}

pub fn opener_partner_seat_for_rebid(seats_in_order: &[Seat], rebid_idx: i64) -> Option<Seat> {
    if rebid_idx < 0 || rebid_idx >= seats_in_order.len() as i64 {
        return None;
    }
    Some((seats_in_order[rebid_idx as usize] + 2) % 4)
}

#[allow(clippy::too_many_arguments)]
pub fn _annotate_opening(c: &mut SeatConstraints, b: &Bid, system: Option<&BiddingSystem>, nt_min: i64, nt_max: i64, strong_call: &str, raw_rules: &Rr, is_precision: bool) {
    if b.is_pass || b.is_double || b.is_redouble || b.suit.is_none() {
        return;
    }
    let bs = su(b.suit);
    let suit_c = if b.suit != Some(NT) { sc(b.suit) } else { "NT" };

    if b.level == 1 {
        if b.suit == Some(NT) {
            c.tighten_hcp(nt_min, nt_max, format!("1NT opening = {nt_min}-{nt_max} HCP balanced"));
            for x in ALL4 {
                c.set_suit_len(x, 2, 5, "1NT promises balanced (2-5 cards each suit)");
            }
            return;
        }
        if is_precision && b.suit == Some(C) {
            c.tighten_hcp(16, 37, "Precision 1♣ = 16+ HCP (artificial)");
            return;
        }
        if is_precision {
            c.tighten_hcp(10, 15, format!("Precision 1{suit_c} = 10-15 HCP (limited opening)"));
        } else {
            c.tighten_hcp(10, 21, format!("1{suit_c} opening = 10-21 HCP"));
        }
        if is_major(b.suit) {
            c.set_suit_len(bs, 5, 13, format!("1{suit_c} promises 5+ {suit_c} (5-card majors)"));
        } else if (b.suit == Some(C) || b.suit == Some(D)) && !is_precision {
            let min_len = 3;
            c.set_suit_len(bs, min_len, 13, format!("1{suit_c} promises {min_len}+ {suit_c}"));
            c.set_suit_len(H, 0, 4, format!("1{suit_c} (not 1M) denies 5-card heart"));
            c.set_suit_len(S, 0, 4, format!("1{suit_c} (not 1M) denies 5-card spade"));
        }
        return;
    }

    if b.level == 2 {
        if (b.suit == Some(D) && raw_rules.has("open.2d.strong")) || (is_major(b.suit) && raw_rules.has("open.2major.strong")) {
            c.tighten_hcp(17, 23, format!("Strong 2{suit_c} = 18-22 HCP, 6+ {suit_c} (forcing)"));
            c.set_suit_len(bs, 6, 8, format!("Strong 2{suit_c} promises 6+ {suit_c}"));
            return;
        }
        if raw_rules.has("open.strong_2c.benjamin") && (b.suit == Some(C) || b.suit == Some(D)) {
            if b.suit == Some(C) {
                c.tighten_hcp(19, 24, "Benjamin 2♣ = 22-23 balanced or a strong suit");
            } else {
                c.tighten_hcp(21, 37, "Benjamin 2♦ = 24+ or equivalent (game force)");
            }
            return;
        }
        if b.suit == Some(C) {
            if strong_call == "2C" {
                c.tighten_hcp(22, 37, "Strong 2♣ = 22+ HCP (artificial)");
            } else {
                c.tighten_hcp(11, 15, "Precision 2♣ = 11-15 HCP, 6+ ♣");
                c.set_suit_len(C, 6, 13, "Precision 2♣ promises 6+ ♣");
            }
            return;
        }
        if b.suit == Some(D) {
            if raw_rules.any_prefix("open.2d.three_suiter") {
                c.tighten_hcp(11, 15, "Precision 2♦ = 11-15 HCP three-suiter");
                c.set_suit_len(D, 0, 1, "Precision 2♦ promises 0-1 ♦");
                c.set_suit_len(H, 3, 6, "Precision 2♦ promises 3+ ♥");
                c.set_suit_len(S, 3, 6, "Precision 2♦ promises 3+ ♠");
            } else {
                c.tighten_hcp(5, 11, "Weak 2♦ = 5-10 HCP, 6+ ♦");
                c.set_suit_len(D, 5, 6, "Weak 2♦ promises 6+ ♦");
            }
            return;
        }
        if b.suit == Some(NT) {
            let lo2 = system.map_or(20, |s| s.two_nt_min_hcp);
            let hi2 = system.map_or(21, |s| s.two_nt_max_hcp);
            c.tighten_hcp(lo2, hi2 + 1, format!("2NT opening = {lo2}-{hi2} HCP balanced"));
            for x in ALL4 {
                c.set_suit_len(x, 2, 5, "2NT balanced (2-5 each suit)");
            }
            return;
        }
        c.tighten_hcp(5, 11, format!("Weak 2{suit_c} = 5-10 HCP, 6+ {suit_c}"));
        c.set_suit_len(bs, 5, 6, format!("Weak 2{suit_c} promises 6+ {suit_c}"));
        return;
    }

    if b.level == 3 && b.suit != Some(NT) {
        c.tighten_hcp(4, 10, format!("3{suit_c} preempt = 5-10 HCP"));
        c.set_suit_len(bs, 6, 7, format!("3{suit_c} preempt = 7-card suit"));
        return;
    }
    if b.level == 4 && b.suit != Some(NT) {
        c.tighten_hcp(4, 10, format!("4{suit_c} preempt = 5-10 HCP"));
        c.set_suit_len(bs, 7, 8, format!("4{suit_c} preempt = 7-8 card suit"));
    }
}

fn rank_idx(s: Suit) -> i64 {
    match s {
        C => 0,
        D => 1,
        H => 2,
        _ => 3,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn _annotate_opener_rebid(
    c: &mut SeatConstraints,
    opening: &Bid,
    rebid: &Bid,
    _opening_idx: usize,
    rebid_idx: usize,
    auction: &[Bid],
    seats: &[Seat],
    system: Option<&BiddingSystem>,
    rebid_count: i64,
    responder_bid: Option<&Bid>,
) {
    if rebid.is_pass || rebid.is_double || rebid.is_redouble {
        return;
    }
    let Some(osuit) = opening.suit else { return };
    let rsuit = rebid.suit;

    if opening.level == 1 && osuit == NT {
        if let Some(rb) = responder_bid {
            if rb.level == 2 && rb.suit == Some(C) && rebid.level == 2 && rsuit == Some(D) {
                let top = if system.map_or(false, |s| s.one_nt_allow_five_card_heart || s.one_nt_allow_five_card_spade) { 5 } else { 3 };
                c.set_suit_len(H, 0, top, "1NT-2♣-2♦ denies a 4-card major");
                c.set_suit_len(S, 0, top, "1NT-2♣-2♦ denies a 4-card major");
                return;
            }
            if rb.level == 2 && rb.suit == Some(C) && rebid.level == 2 && rsuit == Some(H) {
                c.set_suit_len(H, 4, 5, "1NT-2♣-2♥ promises 4+ ♥");
                return;
            }
            if rb.level == 2 && rb.suit == Some(C) && rebid.level == 2 && rsuit == Some(S) {
                c.set_suit_len(S, 4, 5, "1NT-2♣-2♠ promises 4+ ♠");
                c.set_suit_len(H, 0, 3, "1NT-2♣-2♠ denies 4 ♥ (else would have bid 2♥ first)");
                return;
            }
            if rb.level == 2 && rb.suit == Some(D) && rebid.level == 2 && rsuit == Some(H) {
                return;
            }
            if rb.level == 2 && rb.suit == Some(H) && rebid.level == 2 && rsuit == Some(S) {
                return;
            }
        }
    }

    if opening.level == 1 && is_major(Some(osuit)) {
        if let Some(rb) = responder_bid {
            if rb.level == 2 && rb.suit == Some(NT) {
                if rebid.level == 3 && is_nat(rsuit) {
                    if rsuit == Some(osuit) {
                        c.tighten_hcp(16, 17, format!("After J2NT, 3{} = 16-17 HCP no shortness (extras)", sc(rsuit)));
                    } else {
                        c.set_suit_len(su(rsuit), 0, 1, format!("After J2NT, 3{} shows 0-1 {} (shortness)", sc(rsuit), sc(rsuit)));
                    }
                    return;
                }
                if rebid.level == 3 && rsuit == Some(NT) {
                    c.tighten_hcp(18, 19, "After J2NT, 3NT = 18-19 HCP balanced extras");
                    return;
                }
                if rebid.level == 4 && rsuit == Some(osuit) {
                    c.tighten_hcp(11, 15, format!("After J2NT, 4{} = minimum signoff, no shortness", sc(Some(osuit))));
                    return;
                }
            }
        }
    }

    if opening.level == 1 && is_major(Some(osuit)) {
        if let Some(rb) = responder_bid {
            if rb.level == 4 && is_nat(rb.suit) && rb.suit != Some(osuit) {
                if rebid.level == 4 && rsuit == Some(osuit) {
                    c.tighten_hcp(12, 14, format!("4{} signoff after partner's splinter = minimum (12-14 HCP, no slam interest)", sc(Some(osuit))));
                    return;
                }
                if rebid.level == 4 && rsuit == Some(NT) {
                    c.tighten_hcp(15, 21, "4NT after partner's splinter = RKC slam try, 15+ HCP");
                    return;
                }
            }
        }
    }

    if opening.level == 1 && is_major(Some(osuit)) {
        if let Some(rb) = responder_bid {
            if ((rb.level == 3 && rb.suit == Some(osuit)) || (rb.level == 2 && rb.suit == Some(NT)))
                && rebid.level == 4
                && is_nat(rsuit)
                && rsuit != Some(osuit)
            {
                c.tighten_hcp(15, 21, format!("Cuebid 4{} after {} fit = first-round control + extras", sc(rsuit), sc(Some(osuit))));
                return;
            }
        }
    }

    if rebid_idx > 0 {
        let mut responder_last_bid: Option<&Bid> = None;
        let mut responder_first_major: Option<Suit> = None;
        let responder_seat = opener_partner_seat_for_rebid(seats, rebid_idx as i64);
        if let Some(rs) = responder_seat {
            for j in (0..rebid_idx).rev() {
                if seats[j] == rs {
                    let bj = &auction[j];
                    if is_call(bj) {
                        if responder_last_bid.is_none() {
                            responder_last_bid = Some(bj);
                        }
                        if bj.level == 1 && is_major(bj.suit) {
                            responder_first_major = bj.suit;
                        }
                    }
                }
            }
        }
        if opening.level == 1 && (osuit == C || osuit == D) {
            if let (Some(rl), Some(rfm)) = (responder_last_bid, responder_first_major) {
                if rl.level == 2 && (rl.suit == Some(C) || rl.suit == Some(D)) && rl.suit != Some(osuit) {
                    let other_major = if rfm == H { S } else { H };
                    if rebid.level == 2 && rsuit == Some(rfm) {
                        c.set_suit_len(su(rsuit), 3, 3, format!("NMF reply 2{} = exactly 3-card support for responder's major", sc(rsuit)));
                        c.tighten_hcp(12, 14, "NMF 2M reply = minimum (12-14 HCP)");
                        return;
                    }
                    if rebid.level == 2 && rsuit == Some(other_major) {
                        c.set_suit_len(other_major, 4, 4, format!("NMF reply 2{} shows 4 cards in this major (no 3-card support)", sc(Some(other_major))));
                        return;
                    }
                    if rebid.level == 2 && rsuit == Some(NT) {
                        c.tighten_hcp(12, 13, "NMF 2NT reply = no major fit, minimum 12-13");
                        return;
                    }
                    if rebid.level == 3 && rsuit == Some(rfm) {
                        c.set_suit_len(su(rsuit), 3, 3, format!("NMF jump 3{} = 3-card support + maximum (14 HCP)", sc(rsuit)));
                        c.tighten_hcp(14, 14, "NMF jump-reply = 14 HCP maximum");
                        return;
                    }
                }
            }
        }
    }

    if rebid_count != 1 {
        return;
    }

    if opening.level == 1 && (osuit == C || osuit == D) && rebid.level == 1 && rsuit == Some(NT) {
        c.tighten_hcp(12, 14, "1NT rebid = 12-14 HCP balanced");
        for x in ALL4 {
            c.set_suit_len(x, 0, 5, "1NT rebid promises balanced");
        }
        return;
    }

    if rebid.level == 2 && rsuit == Some(NT) {
        c.tighten_hcp(18, 19, "2NT jump rebid = 18-19 HCP balanced");
        for x in ALL4 {
            c.set_suit_len(x, 0, 5, "2NT jump rebid promises balanced");
        }
        return;
    }

    if rebid.level == 3 && rsuit == Some(NT) {
        c.tighten_hcp(19, 21, "3NT jump rebid = 19-21 HCP balanced");
        return;
    }

    if rebid.level == 2 && rsuit == Some(osuit) && is_nat(rsuit) {
        let gf = responder_bid.map_or(false, |rb| rb.level == 2 && is_nat(rb.suit) && rb.suit != Some(osuit));
        c.tighten_hcp(
            12,
            if gf { 21 } else { 15 },
            format!("Simple rebid of own {} {}", sc(Some(osuit)), if gf { "(game forced)" } else { "= 12-15 HCP" }),
        );
        c.set_suit_len(osuit, 5, 13, format!("Rebid of own {} promises 5+ cards (usually 6)", sc(Some(osuit))));
        return;
    }

    if opening.level == 1 && is_major(Some(osuit)) {
        if let Some(rb) = responder_bid {
            if rb.level == 2 && rb.suit == Some(osuit) && rebid.level == 3 && is_nat(rsuit) && rsuit != Some(osuit) {
                c.tighten_hcp(
                    14,
                    16,
                    format!("Long-suit game try 3{} = 14-16 HCP, asks responder for help in {}", sc(rsuit), sc(rsuit)),
                );
                return;
            }
        }
    }

    if opening.level == 1 && (osuit == C || osuit == D) {
        if let Some(rb) = responder_bid {
            if rb.level == 1 && is_major(rb.suit) && rebid.level == 1 && is_major(rsuit) && rsuit != rb.suit {
                c.tighten_hcp(12, 17, format!("1{} rebid shows 4+ {}, 12-17 HCP (non-reverse)", sc(rsuit), sc(rsuit)));
                c.set_suit_len(su(rsuit), 4, 13, format!("1{} rebid promises 4+ {}", sc(rsuit), sc(rsuit)));
                return;
            }
        }
    }

    if rebid.level == 3 && rsuit == Some(osuit) && is_nat(rsuit) && responder_bid.map_or(true, |rb| rb.level == 1) {
        c.tighten_hcp(16, 18, format!("Jump rebid of own {} = 16-18 HCP, 6+ cards", sc(Some(osuit))));
        c.set_suit_len(osuit, 6, 13, format!("Jump rebid promises 6+ {}", sc(Some(osuit))));
        return;
    }

    if rebid.level == 4 && is_major(rsuit) && rsuit == Some(osuit) {
        if let Some(rb) = responder_bid {
            if rb.suit == Some(osuit) {
                if rb.level == 3 {
                    c.tighten_hcp(14, 21, format!("After limit raise, 4{} = 14+ HCP accepting game", sc(Some(osuit))));
                } else if rb.level == 2 {
                    c.tighten_hcp(18, 21, format!("After simple raise, 4{} = 18+ HCP driving to game", sc(Some(osuit))));
                }
                return;
            }
        }
        if let Some(rb) = responder_bid {
            if rb.level >= 2 {
                return;
            }
        }
        c.tighten_hcp(19, 37, format!("4{} jump rebid = 19+ HCP, 6+ cards", sc(Some(osuit))));
        c.set_suit_len(osuit, 6, 13, "4M jump rebid promises 6+");
        return;
    }

    if rebid.level == 2 && is_nat(rsuit) && osuit != NT && rsuit != Some(osuit) {
        let op_rank = rank_idx(osuit);
        let new_rank = rank_idx(su(rsuit));
        let is_reverse = responder_bid.map_or(false, |rb| rb.level == 1 && new_rank > op_rank && rsuit != rb.suit);
        if is_reverse {
            c.tighten_hcp(17, 21, format!("Reverse 2{} = 17+ HCP, longer first suit", sc(rsuit)));
            c.set_suit_len(osuit, 5, 13, "Reverse promises 5+ in first suit");
            c.set_suit_len(su(rsuit), 4, 13, "Reverse promises 4+ in second suit");
        }
    }
}

pub fn _annotate_response(
    c: &mut SeatConstraints,
    opening: &Bid,
    response: &Bid,
    system: Option<&BiddingSystem>,
    intervening: Option<&Bid>,
    responder_passed_first: bool,
) {
    let osuit = opening.suit;
    let rsuit = response.suit;
    let has_bergen = system.map_or(false, |s| s.raw_rules.keys().any(|k| k.starts_with("resp.major.bergen")));

    if response.is_double {
        if let Some(iv) = intervening {
            if is_call(iv) && iv.suit.is_some() && iv.suit != Some(NT) && is_nat(osuit) {
                let mut bid_majors: Vec<Suit> = vec![];
                if is_major(osuit) {
                    bid_majors.push(su(osuit));
                }
                if is_major(iv.suit) {
                    bid_majors.push(su(iv.suit));
                }
                let unbid: Vec<Suit> = [S, H].iter().copied().filter(|m| !bid_majors.contains(m)).collect();
                if !unbid.is_empty() {
                    let tags: Vec<&str> = unbid.iter().map(|m| sc(Some(*m))).collect();
                    c.tighten_hcp(
                        6,
                        18,
                        format!("Negative double over {}{} = 6+ HCP, 4+ {}", iv.level, sc(iv.suit), tags.join("/")),
                    );
                    for m in &unbid {
                        c.set_suit_len(*m, 4, 13, format!("Negative double promises 4+ {}", sc(Some(*m))));
                    }
                } else {
                    c.tighten_hcp(6, 18, "Negative double = 6+ HCP, takeout values");
                }
                return;
            }
        }
    }
    if response.is_pass || response.is_double || response.is_redouble {
        return;
    }
    if osuit.is_none() || rsuit.is_none() {
        return;
    }
    let (osuit_v, rsuit_v) = (su(osuit), su(rsuit));

    if opening.level == 2 && (osuit == Some(H) || osuit == Some(S) || osuit == Some(D)) {
        if let Some(iv) = intervening {
            if iv.is_double && response.level == 2 && rsuit == Some(NT) {
                c.tighten_hcp(
                    0,
                    7,
                    format!("Lebensohl 2NT after takeout dbl of weak 2{} = 0-7 HCP, relays to 3♣ pass-or-correct", sc(osuit)),
                );
                return;
            }
        }
    }

    if responder_passed_first && opening.level == 1 && is_major(osuit) && response.level == 2 && rsuit == Some(C) {
        c.tighten_hcp(
            10,
            12,
            format!("Drury 2♣ as a passed hand = 10-12 HCP with 3+ card support for partner's {} (artificial)", sc(osuit)),
        );
        c.set_suit_len(osuit_v, 3, 13, "Drury promises 3+ card support for partner's major");
        return;
    }

    if let Some(iv) = intervening {
        if is_call(iv) && iv.suit.is_some() && iv.suit != Some(NT) && is_nat(osuit) && rsuit == iv.suit {
            c.tighten_hcp(
                10,
                21,
                format!("Cuebid {}{} of overcaller's suit = limit raise+ with support for partner's {}", response.level, sc(rsuit), sc(osuit)),
            );
            if is_major(osuit) {
                c.set_suit_len(osuit_v, 3, 13, "Cuebid limit raise = 3+ trumps");
            }
            return;
        }
    }

    if opening.level == 1 && response.level == 1 && rsuit != Some(NT) {
        c.tighten_hcp(6, 37, format!("1{} response = 6+ HCP, 4+ in suit", sc(rsuit)));
        if is_major(rsuit) {
            c.set_suit_len(rsuit_v, 4, 13, format!("1{} response = 4+ in major", sc(rsuit)));
        } else {
            c.set_suit_len(rsuit_v, 4, 13, format!("1{} response = 4+ in minor", sc(rsuit)));
        }
        return;
    }

    if opening.level == 1 && response.level == 1 && rsuit == Some(NT) {
        c.tighten_hcp(6, 12, "1NT response = 6-9 (or 6-12 forcing NT) HCP");
        return;
    }

    if opening.level == 1
        && is_major(osuit)
        && response.level == 2
        && rsuit == Some(NT)
        && system.map_or(false, |s| s.has("resp.major.2nt_three_card_raise"))
    {
        c.tighten_hcp(10, 13, "2NT = three-card limit raise (10-13)");
        c.set_suit_len(osuit_v, 3, 3, "2NT limit raise = exactly three trumps");
        return;
    }

    if opening.level == 1 && response.level == 2 && rsuit == Some(NT) {
        c.tighten_hcp(11, 21, "2NT response = invitational+ (11+)");
        return;
    }

    if opening.level == 1 && response.level == 3 && rsuit == Some(NT) {
        c.tighten_hcp(13, 15, "3NT response = 13-15 HCP game");
        return;
    }

    if opening.level == 1 && is_major(osuit) && response.level == 2 && rsuit == osuit {
        c.tighten_hcp(
            if has_bergen { 0 } else { 6 },
            10,
            format!("2{} simple raise {}", sc(osuit), if has_bergen { "= up to 9 HCP" } else { "= 6-9 HCP" }),
        );
        c.set_suit_len(osuit_v, 3, 13, format!("Raise promises 3+ {}", sc(osuit)));
        return;
    }

    if opening.level == 1
        && is_major(osuit)
        && response.level == 3
        && rsuit == osuit
        && intervening.map_or(true, |iv| iv.is_pass)
        && has_bergen
    {
        c.tighten_hcp(0, 7, format!("3{} Bergen weak raise = 0-7 HCP", sc(osuit)));
        c.set_suit_len(osuit_v, 4, 5, "Bergen weak raise = four or five trumps");
        return;
    }

    if opening.level == 1 && is_major(osuit) && response.level == 3 && rsuit == osuit && intervening.map_or(false, |iv| !iv.is_pass) {
        c.tighten_hcp(0, 12, format!("3{} in competition = raise, up to a limit raise", sc(osuit)));
        c.set_suit_len(osuit_v, 3, 13, "Raise in competition = 3+ trumps");
        return;
    }

    if opening.level == 1 && is_major(osuit) && response.level == 3 && rsuit == osuit {
        c.tighten_hcp(10, 12, format!("3{} limit raise = 10-12 HCP", sc(osuit)));
        c.set_suit_len(osuit_v, 3, 13, "Limit raise promises 3+ trumps");
        return;
    }

    if opening.level == 1 && is_major(osuit) && response.level == 4 && rsuit == osuit {
        let strong_club = system.map_or(false, |s| s.strong_open_call == "1C");
        c.tighten_hcp(
            0,
            if strong_club { 21 } else { 9 },
            format!("4{} raise = {}", sc(osuit), if strong_club { "weak or a game-going hand" } else { "0-9 HCP, preemptive" }),
        );
        c.set_suit_len(osuit_v, 4, 13, "Game raise = 4+ trumps");
        return;
    }

    if opening.level == 1 && osuit != Some(NT) && response.level == 2 && is_nat(rsuit) && rsuit != osuit {
        c.tighten_hcp(10, 37, format!("2{} response = invitational+ (10+ in Std., GF in 2/1)", sc(rsuit)));
        c.set_suit_len(rsuit_v, if rsuit == Some(C) { 3 } else { 4 }, 13, format!("2{} response = 4+ cards (often 5+)", sc(rsuit)));
        return;
    }

    if opening.level == 1 && osuit == Some(NT) {
        if response.level == 2 && rsuit == Some(C) {
            c.tighten_hcp(8, 21, "Stayman 2♣ over 1NT = 8+ HCP, ≥1 4-card major");
            return;
        }
        if response.level == 2 && (rsuit == Some(D) || rsuit == Some(H) || rsuit == Some(S)) && !_plays_transfers(system, 1) {
            c.tighten_hcp(0, 11, format!("1NT-2{} = weak takeout", sc(rsuit)));
            c.set_suit_len(rsuit_v, 5, 13, format!("1NT-2{} weak takeout = 5+ cards", sc(rsuit)));
            return;
        }
        if response.level == 2 && rsuit == Some(D) {
            c.set_suit_len(H, 5, 13, "Jacoby transfer 2♦ over 1NT = 5+ ♥");
            return;
        }
        if response.level == 2 && rsuit == Some(H) {
            c.set_suit_len(S, 5, 13, "Jacoby transfer 2♥ over 1NT = 5+ ♠");
            return;
        }
        if response.level == 4 && rsuit == Some(D) {
            c.tighten_hcp(10, 18, "Texas 4♦ over 1NT = 6+ ♥, game values");
            c.set_suit_len(H, 6, 13, "Texas 4♦ promises 6+ ♥");
            return;
        }
        if response.level == 4 && rsuit == Some(H) {
            c.tighten_hcp(10, 18, "Texas 4♥ over 1NT = 6+ ♠, game values");
            c.set_suit_len(S, 6, 13, "Texas 4♥ promises 6+ ♠");
            return;
        }
        if response.level == 4 && rsuit == Some(NT) {
            c.tighten_hcp(16, 17, "4NT over 1NT = quantitative, 16-17 HCP");
            for x in ALL4 {
                c.set_suit_len(x, 2, 5, "4NT quant promises balanced");
            }
            return;
        }
    }

    if opening.level == 2 && osuit == Some(D) && system.map_or(false, |s| s.benjamin) {
        if response.level == 2 && rsuit == Some(H) {
            c.tighten_hcp(0, 7, "2♥ over Benjamin 2♦ = 0-7 HCP");
        } else if response.level == 2 && rsuit == Some(S) {
            c.tighten_hcp(8, 21, "2♠ over Benjamin 2♦ = 8+ HCP");
        } else if response.level == 2 && rsuit == Some(NT) {
            c.tighten_hcp(8, 10, "2NT over Benjamin 2♦ = 8-10 balanced");
        } else if response.level == 3 && rsuit == Some(NT) {
            c.tighten_hcp(11, 13, "3NT over Benjamin 2♦ = 11-13 balanced");
        } else if response.level == 3 && rsuit.is_some() {
            c.tighten_hcp(3, 8, "3-level answer to Benjamin 2♦ = good six-card suit, 0-8");
            c.set_suit_len(rsuit_v, 6, 6, "good six-card suit");
        }
        return;
    }
    let strong2c = system.map_or(true, |s| s.strong_open_call == "2C");
    if opening.level == 2 && osuit == Some(C) && strong2c && response.level == 2 && rsuit == Some(D) {
        c.tighten_hcp(0, 21, "2♦ waiting response to 2♣ — either 0-7 HCP OR 8+ without a 5-card suit");
        return;
    }
    if opening.level == 2 && osuit == Some(C) && strong2c && response.level == 2 && is_major(rsuit) {
        c.tighten_hcp(8, 21, format!("2{} positive over strong 2♣ = 5+ cards, 8+ HCP, 1½+ controls", sc(rsuit)));
        c.set_suit_len(rsuit_v, 5, 13, "Positive response promises 5+ in the suit");
        return;
    }
    if opening.level == 2 && osuit == Some(C) && strong2c && response.level == 3 && (rsuit == Some(C) || rsuit == Some(D)) {
        c.tighten_hcp(8, 21, format!("3{} positive over strong 2♣ = 5+ cards, 8+ HCP", sc(rsuit)));
        c.set_suit_len(rsuit_v, 5, 13, "Positive in minor promises 5+ in the suit");
        return;
    }

    if opening.level == 2 && (osuit == Some(H) || osuit == Some(S) || osuit == Some(D)) && response.level == 2 && rsuit == Some(NT) {
        c.tighten_hcp(14, 21, format!("2NT over weak 2{} = 14+ HCP forcing inquiry (Ogust / feature)", sc(osuit)));
        return;
    }
    if opening.level == 2 && (osuit == Some(H) || osuit == Some(S) || osuit == Some(D)) && response.level == 3 && rsuit == osuit {
        c.tighten_hcp(0, 12, format!("3{} raise of weak two = preemptive / lead-directing, 3+ trumps", sc(osuit)));
        c.set_suit_len(osuit_v, 3, 13, "Raise of weak two = 3+ trumps");
        return;
    }
    if opening.level == 3 && is_nat(osuit) && response.level == 5 && rsuit == osuit {
        c.tighten_hcp(10, 21, format!("5{} game raise of 3-level preempt = 10+ HCP, expects to make", sc(osuit)));
        return;
    }

    if opening.level == 1 && is_major(osuit) && response.level == 4 && is_nat(rsuit) && rsuit != osuit {
        c.tighten_hcp(
            13,
            19,
            format!("Splinter 4{} over 1{} = 13+ HCP, 4+{}, 0-1 {}", sc(rsuit), sc(osuit), sc(osuit), sc(rsuit)),
        );
        c.set_suit_len(osuit_v, 4, 13, "Splinter promises 4+ trumps");
        c.set_suit_len(rsuit_v, 0, 1, format!("Splinter promises 0-1 {}", sc(rsuit)));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn _annotate_responder_rebid(
    c: &mut SeatConstraints,
    opening: &Bid,
    first_response: Option<&Bid>,
    rebid: &Bid,
    auction: &[Bid],
    rebid_idx: usize,
    seats: &[Seat],
    system: Option<&BiddingSystem>,
    opener_seat: Option<Seat>,
) {
    let mut opener_rebid: Option<&Bid> = None;
    if let Some(os) = opener_seat {
        if rebid_idx > 0 {
            for j in (0..rebid_idx).rev() {
                if seats[j] == os {
                    let bj = &auction[j];
                    if is_call(bj) {
                        opener_rebid = Some(bj);
                        break;
                    }
                }
            }
        }
    }
    if rebid.is_pass || rebid.is_double || rebid.is_redouble {
        return;
    }
    if rebid.suit.is_none() {
        return;
    }
    let osuit = opening.suit;
    let rsuit = rebid.suit;

    if opening.level == 1 && (osuit == Some(C) || osuit == Some(D)) {
        if let (Some(or_), Some(fr)) = (opener_rebid, first_response) {
            if or_.level == 2 && is_nat(or_.suit) && or_.suit != osuit && fr.level == 1 && is_major(fr.suit) {
                let is_reverse = rank_idx(su(or_.suit)) > rank_idx(su(osuit)) && or_.suit != fr.suit;
                if is_reverse {
                    if rebid.level == 2 && rsuit == fr.suit {
                        c.set_suit_len(su(fr.suit), 6, 13, "Rebidding own major after a reverse = 6+ card suit");
                        return;
                    }
                    if rebid.level == 2 && rsuit == Some(NT) {
                        c.tighten_hcp(5, 8, "2NT after a reverse = minimum (5-7 HCP), wanting to stop low");
                        return;
                    }
                    if rebid.level == 3 && rsuit == osuit {
                        c.set_suit_len(su(osuit), 3, 13, "Preference back to opener's first suit (3+ cards there)");
                        return;
                    }
                }
            }
        }
    }

    if rebid.level == 3 && rsuit == Some(C) {
        if let Some(or_) = opener_rebid {
            if or_.level == 2 && or_.suit == Some(NT) {
                c.tighten_hcp(4, 21, "Stayman 3♣ over 2NT-rebid = ≥1 4-card major, looking for major fit");
                return;
            }
        }
    }

    if opening.level == 1 && (osuit == Some(C) || osuit == Some(D)) {
        if let (Some(fr), Some(or_)) = (first_response, opener_rebid) {
            if fr.level == 1
                && is_major(fr.suit)
                && or_.level == 1
                && or_.suit == Some(NT)
                && rebid.level == 2
                && (rsuit == Some(C) || rsuit == Some(D))
                && rsuit != osuit
            {
                c.tighten_hcp(
                    11,
                    21,
                    format!("NMF 2{} = 11+ HCP, asks opener for 3-card support or a 4-card other major (artificial)", sc(rsuit)),
                );
                return;
            }
        }
    }

    if opening.level == 1 && is_nat(osuit) {
        if let (Some(fr), Some(or_)) = (first_response, opener_rebid) {
            if fr.level == 1 && is_nat(fr.suit) && or_.level == 1 && is_nat(or_.suit) && rebid.level == 2 && is_nat(rsuit) {
                let mut bid_suits: Vec<Option<Suit>> = vec![osuit, fr.suit, or_.suit];
                bid_suits.sort();
                bid_suits.dedup();
                if bid_suits.len() == 3 && !bid_suits.contains(&rsuit) {
                    c.tighten_hcp(12, 21, format!("4SF 2{} = 12+ HCP, GF artificial inquiry (fourth suit forcing)", sc(rsuit)));
                    return;
                }
            }
        }
    }

    if opening.level == 1 && osuit == Some(NT) {
        if let (Some(fr), Some(or_)) = (first_response, opener_rebid) {
            if fr.level == 2 && fr.suit == Some(C) && or_.level == 2 && or_.suit == Some(D) && rebid.level == 3 && is_major(rsuit) {
                let other_major = if rsuit == Some(H) { S } else { H };
                c.tighten_hcp(
                    10,
                    21,
                    format!("Smolen 3{} = 4 {}, 5+ {}, GF values", sc(rsuit), sc(rsuit), sc(Some(other_major))),
                );
                c.set_suit_len(su(rsuit), 4, 4, "Smolen promises exactly 4 in the BID major");
                c.set_suit_len(other_major, 5, 13, "Smolen promises 5+ in the OTHER major");
                return;
            }
        }
    }

    if opening.level == 1 && osuit == Some(NT) {
        if let Some(fr) = first_response {
            if fr.level == 2 && fr.suit == Some(C) {
                if rebid.level == 3 && rsuit == Some(NT) {
                    c.tighten_hcp(10, 15, "1NT-Stayman-3NT = 10-15 HCP, no major fit");
                    return;
                }
                if rebid.level == 2 && rsuit == Some(NT) {
                    c.tighten_hcp(8, 9, "1NT-Stayman-2NT = 8-9 HCP invitational");
                    return;
                }
                if rebid.level == 3 && is_major(rsuit) {
                    c.tighten_hcp(8, 9, format!("After Stayman, jump to 3{} = 8-9 HCP invitational raise, 4 {}", sc(rsuit), sc(rsuit)));
                    c.set_suit_len(su(rsuit), 4, 5, "Stayman + raise of opener's major = exactly 4 trumps");
                    return;
                }
                if rebid.level == 4 && is_major(rsuit) {
                    c.tighten_hcp(10, 15, format!("After Stayman, 4{} = 10-15 HCP game, 4-card support", sc(rsuit)));
                    c.set_suit_len(su(rsuit), 4, 5, "Stayman + 4-of-major = exactly 4 trumps");
                    return;
                }
            }
        }
    }

    if opening.level == 1 && osuit == Some(NT) && _plays_transfers(system, 1) {
        if let Some(fr) = first_response {
            if fr.level == 2 && (fr.suit == Some(D) || fr.suit == Some(H)) {
                let transfer_target = if fr.suit == Some(D) { H } else { S };
                if rebid.level == 3 && rsuit == Some(transfer_target) {
                    c.tighten_hcp(8, 9, format!("1NT-transfer-3{} = 6+ cards, 8-9 HCP invitational", sc(Some(transfer_target))));
                    c.set_suit_len(transfer_target, 6, 13, "Transfer + jump shows 6+ cards");
                    return;
                }
                if rebid.level == 4 && rsuit == Some(transfer_target) {
                    c.tighten_hcp(10, 15, format!("1NT-transfer-4{} = 6+ cards, game values", sc(Some(transfer_target))));
                    c.set_suit_len(transfer_target, 6, 13, "Transfer + game shows 6+ cards");
                    return;
                }
                if rsuit == Some(NT) && (rebid.level == 2 || rebid.level == 3) {
                    c.tighten_hcp(
                        if rebid.level == 2 { 8 } else { 10 },
                        17,
                        format!("1NT-transfer-{}NT = 5 cards in major, choice of game", rebid.level),
                    );
                    return;
                }
            }
        }
    }

    if rebid.level == 4 && is_major(rsuit) {
        if let Some(fr) = first_response {
            if fr.suit == rsuit {
                c.tighten_hcp(10, 19, "4M signoff/raise = 10-19 HCP");
            }
        }
    }
}

pub fn _annotate_blackwood_ask(c: &mut SeatConstraints, b: &Bid, agreed_trump: Option<Suit>) {
    let Some(at) = agreed_trump else { return };
    if b.level == 4 {
        c.tighten_hcp(15, 25, format!("4NT after {} fit = RKC Blackwood, slam interest (~15+ HCP)", sc(Some(at))));
    } else if b.level == 5 {
        c.tighten_hcp(15, 25, "5NT king-ask = all 5 keycards present, slam+ values");
    }
}

pub fn _annotate_keycard_response(c: &mut SeatConstraints, b: &Bid, agreed_trump: Option<Suit>) {
    if agreed_trump.is_none() || b.suit.is_none() {
        return;
    }
    if b.suit == Some(C) && b.level == 5 {
        c.reasons.push("5♣ keycard reply = 1 or 4 keycards (out of 5)".into());
    } else if b.suit == Some(D) && b.level == 5 {
        c.reasons.push("5♦ keycard reply = 0 or 3 keycards".into());
    } else if b.suit == Some(H) && b.level == 5 {
        c.reasons.push("5♥ keycard reply = 2 or 5 keycards, no trump Q".into());
    } else if b.suit == Some(S) && b.level == 5 {
        c.reasons.push("5♠ keycard reply = 2 or 5 keycards + trump Q".into());
    }
}

pub fn _annotate_overcall(c: &mut SeatConstraints, b: &Bid, system: Option<&BiddingSystem>, opening: Option<&Bid>) {
    let bsuit = b.suit;
    if b.is_double {
        if let Some(op) = opening {
            if op.suit.is_some() {
                let opc = if op.suit != Some(NT) { sc(op.suit) } else { "NT" };
                c.tighten_hcp(
                    12,
                    21,
                    format!("Takeout double of {}{} = 12+ HCP, shortness in opener's suit, support for the other 3 suits", op.level, opc),
                );
                if op.suit != Some(NT) {
                    c.set_suit_len(su(op.suit), 0, 3, "Takeout double promises 0-3 cards in opener's suit");
                }
                return;
            }
        }
    }
    if b.is_pass || b.is_double || b.is_redouble {
        return;
    }
    if bsuit.is_none() {
        return;
    }
    let bs = su(bsuit);
    if b.level == 1 && bsuit == Some(NT) {
        c.tighten_hcp(15, 18, "1NT overcall = 15-18 HCP balanced");
        for x in ALL4 {
            c.set_suit_len(x, 2, 5, "1NT overcall = balanced");
        }
        return;
    }
    if b.level == 1 {
        c.tighten_hcp(8, 16, format!("1{} overcall = 8-16 HCP", sc(bsuit)));
        c.set_suit_len(bs, 4, 13, format!("1-level overcall = 4+ {} (usually 5)", sc(bsuit)));
        return;
    }
    if b.level == 2 && opening.map_or(false, |op| op.level == 1 && bsuit == op.suit) {
        return;
    }
    if b.level == 2
        && (bsuit == Some(C) || bsuit == Some(D))
        && opening.map_or(false, |op| op.suit == Some(NT))
        && system.map_or(false, |s| s.raw_rules.keys().any(|k| k.contains("landy")))
    {
        return;
    }
    if b.level == 2 && bsuit != Some(NT) {
        if let Some(op) = opening {
            if op.level == 1 && is_nat(op.suit) && (bs as i64) < su(op.suit) as i64 {
                c.tighten_hcp(3, 11, format!("2{} jump overcall = weak", sc(bsuit)));
                c.set_suit_len(bs, 6, 13, "Weak jump overcall = 6+ cards");
                return;
            }
        }
    }
    if b.level == 2 && bsuit != Some(NT) {
        c.tighten_hcp(10, 16, format!("2{} overcall = 10-16 HCP", sc(bsuit)));
        c.set_suit_len(bs, 5, 13, format!("2-level overcall = 5+ {} (usually 6)", sc(bsuit)));
        return;
    }
    if b.level == 2 && bsuit == Some(NT) {
        c.tighten_hcp(0, 37, "2NT overcall — natural or Unusual (style-dependent)");
        return;
    }
    if b.level == 3 && bsuit != Some(NT) {
        if let Some(op) = opening {
            if op.level == 2 && is_nat(op.suit) && (bs as i64) > su(op.suit) as i64 {
                c.tighten_hcp(8, 21, format!("3{} overcall of their weak two = natural, values", sc(bsuit)));
                c.set_suit_len(bs, 5, 13, "Overcall = 5+ cards");
                return;
            }
        }
    }
    if b.level == 3 && bsuit != Some(NT) {
        c.tighten_hcp(4, 10, format!("3{} preempt overcall = 5-10 HCP", sc(bsuit)));
        c.set_suit_len(bs, 6, 7, "3-level preempt = 7 cards");
    }
}

pub const HCP_OF_RANK_VAL: [i64; 4] = [4, 3, 2, 1];

pub fn tighten_from_play(board: &Board, constraints: &mut Constraints) {
    let mut plays: Vec<(Seat, Card)> = vec![];
    for trick in &board.tricks {
        if trick.cards.is_empty() {
            continue;
        }
        let mut seat = trick.leader;
        for c in &trick.cards {
            plays.push((seat, *c));
            seat = seat_next(seat);
        }
    }
    let cur = board.current_trick.as_ref();
    if let Some(cur) = cur {
        if !cur.cards.is_empty() {
            let mut seat = cur.leader;
            for c in &cur.cards {
                plays.push((seat, *c));
                seat = seat_next(seat);
            }
        }
    }
    if plays.is_empty() {
        return;
    }

    let mut played_by_seat: [Vec<Card>; 4] = [vec![], vec![], vec![], vec![]];
    let mut played_hcp = [0i64; 4];
    for (seat, card) in &plays {
        played_by_seat[*seat as usize].push(*card);
        if card.rank <= 3 {
            played_hcp[*seat as usize] += HCP_OF_RANK_VAL[card.rank as usize];
        }
    }

    let mut shown_out: [[bool; 4]; 4] = [[false; 4]; 4];
    let mut all_tricks: Vec<&Trick> = board.tricks.iter().collect();
    if let Some(cur) = cur {
        if !cur.cards.is_empty() {
            all_tricks.push(cur);
        }
    }
    for trick in all_tricks {
        if trick.cards.is_empty() {
            continue;
        }
        let lead_suit = trick.cards[0].suit;
        let mut seat = trick.leader;
        for c in &trick.cards {
            if c.suit != lead_suit && seat != trick.leader {
                shown_out[seat as usize][lead_suit as usize] = true;
            }
            seat = seat_next(seat);
        }
    }

    for s in 0..4usize {
        let c = &mut constraints[s];
        for su_ in 0..4u8 {
            if !shown_out[s][su_ as usize] {
                continue;
            }
            let played_count = played_by_seat[s].iter().filter(|card| card.suit == su_).count() as i64;
            c.set_suit_len(
                su_,
                played_count,
                played_count,
                format!("Showed out of {} after playing {played_count} (original length = {played_count})", sc(Some(su_))),
            );
        }
        for suit_val in 0..4u8 {
            if shown_out[s][suit_val as usize] {
                continue;
            }
            let played_count = played_by_seat[s].iter().filter(|card| card.suit == suit_val).count() as i64;
            if played_count > 0 {
                let (cur_lo, cur_hi) = c.get_len(suit_val as i64).unwrap_or((0, 13));
                if played_count > cur_lo {
                    c.set_suit_len(
                        suit_val,
                        played_count,
                        cur_hi,
                        format!("Played {played_count} {} so far — original length ≥ {played_count}", sc(Some(suit_val))),
                    );
                }
            }
        }
        if played_hcp[s] > c.hcp_min {
            let hi = c.hcp_max;
            c.tighten_hcp(played_hcp[s], hi, format!("Played {} HCP — starting HCP ≥ {}", played_hcp[s], played_hcp[s]));
        }
    }
}

pub fn hcp_ranges_from_constraints(constraints: &Constraints) -> Vec<(Seat, (i64, i64))> {
    constraints.iter().enumerate().map(|(s, c)| (s as Seat, (c.hcp_min, c.hcp_max))).collect()
}

pub fn shape_ranges_from_constraints(constraints: &Constraints) -> Vec<(Seat, Vec<(i64, (i64, i64))>)> {
    constraints.iter().enumerate().map(|(s, c)| (s as Seat, c.suit_len.clone())).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct BidExplanation {
    pub index: usize,
    pub bidder: Seat,
    pub bid: Bid,
    pub reasons: Vec<String>,
}

pub fn explain_each_bid(board: &Board, system: Option<&BiddingSystem>) -> Vec<BidExplanation> {
    let auction = &board.auction;
    if auction.is_empty() {
        return vec![];
    }
    let mut seats = vec![];
    let mut seat = board.dealer;
    for _ in auction {
        seats.push(seat);
        seat = seat_next(seat);
    }
    let mut out = vec![];
    let mut accumulated = [0usize; 4];
    for i in 1..=auction.len() {
        let partial = Board { dealer: board.dealer, vulnerability: board.vulnerability, auction: auction[..i].to_vec(), tricks: vec![], current_trick: None };
        let constraints = infer_constraints(&partial, system);
        let bidder = seats[i - 1];
        let reasons: Vec<String> =
            constraints[bidder as usize].reasons.iter().filter(|r| !r.to_lowercase().contains("passed throughout")).cloned().collect();
        let a = accumulated[bidder as usize];
        let delta: Vec<String> = if a >= reasons.len() { vec![] } else { reasons[a..].to_vec() };
        accumulated[bidder as usize] = reasons.len();
        out.push(BidExplanation { index: i - 1, bidder, bid: auction[i - 1].clone(), reasons: delta });
    }
    out
}

pub fn explain(board: &Board, system: Option<&BiddingSystem>) -> Vec<String> {
    let mut constraints = infer_constraints(board, system);
    tighten_from_play(board, &mut constraints);
    let mut lines = vec![];
    let names = ["North", "East", "South", "West"];
    for s in 0..4usize {
        let c = &constraints[s];
        if (c.hcp_min, c.hcp_max) == (0, 37) && c.suit_len.is_empty() {
            continue;
        }
        let mut parts: Vec<String> = vec![];
        if (c.hcp_min, c.hcp_max) != (0, 37) {
            parts.push(format!("{}-{} HCP", c.hcp_min, c.hcp_max));
        }
        let mut items = c.suit_len.clone();
        items.sort();
        for (suit_val, (lo, hi)) in items {
            if (lo, hi) == (0, 13) {
                continue;
            }
            parts.push(format!("{lo}-{hi} {}", sc(Some(suit_val as Suit))));
        }
        if !parts.is_empty() {
            let n = c.reasons.len();
            let why = c.reasons[n.saturating_sub(3)..].join("; ");
            lines.push(format!("{}: {}  [{}]", names[s], parts.join(", "), why));
        }
    }
    lines
}

pub const FNS: &[(&str, super::Fun)] = &[];
