// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::nb_l0::*;
use super::nb_l1a::{
    _benj_open, _gambling_3nt_open, _opening_min_hcp, _our_side_opened_strong_2c, _partner_reopened_1nt, _preempt_bid,
    _response_min_hcp, _s2_try, _strong_2c_second_calls, _strong_two_open,
};
use super::nb_l1b::{_bid_minor_naturally, _p2c_ask_cont, _respond_to_precision_1c};
use super::nb_l1c::{
    _minor_3m_seq, _multi_landy_overcall, _respond_to_1nt, _respond_to_2nt, _respond_to_major, _respond_to_minor,
};
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, double, is_legal_bid, parse_auction, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;

type R = Result<Option<Bid>, String>;

const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn osc(s: Option<Suit>) -> Result<char, String> {
    s.map(suit_to_char).ok_or_else(|| "AttributeError: NoneType".to_string())
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn if_legal(state: &AuctionState, cand: Bid) -> R {
    Ok(if legal(state, &cand)? { Some(cand) } else { None })
}
fn sl(e: &HandEval, s: Suit) -> i64 {
    e.suit_lengths[s as usize]
}
fn sh(e: &HandEval, s: Suit) -> i64 {
    e.suit_hcp[s as usize]
}
fn is_hs(s: Option<Suit>) -> bool {
    s == Some(HEARTS) || s == Some(SPADES)
}
fn is_cd(s: Option<Suit>) -> bool {
    s == Some(CLUBS) || s == Some(DIAMONDS)
}
fn nonpass_list(v: &[Bid]) -> Vec<&Bid> {
    v.iter().filter(|b| !b.is_pass).collect()
}
fn seq_of(state: &AuctionState) -> Vec<(Seat, &Bid)> {
    state.bids.iter().filter(|(_, b)| !b.is_pass).map(|(s, b)| (*s, b)).collect()
}
fn calls_of(state: &AuctionState) -> Vec<Bid> {
    state.bids.iter().map(|(_, b)| b.clone()).collect()
}
fn mk(state: &AuctionState, calls: &[Bid]) -> AuctionState {
    parse_auction(state.seat, state.dealer, calls, state.vulnerability)
}
fn first_nonpass(state: &AuctionState) -> Option<usize> {
    state.bids.iter().position(|(_, b)| !b.is_pass)
}
fn opps_acted(state: &AuctionState) -> bool {
    let (me, pd) = (state.seat, seat_partner(state.seat));
    state.bids.iter().any(|(s, b)| *s != me && *s != pd && !b.is_pass)
}
fn nt(level: i64) -> Bid {
    bid(level, NOTRUMP, false, "")
}

pub fn _benj_view(state: &AuctionState, system: &BiddingSystem) -> (Option<AuctionState>, Option<&'static str>) {
    if !_benjamin(Some(system)) {
        return (None, None);
    }
    let Some(k) = _benj_index(state) else { return (None, None) };
    if state.bids[k].1.suit != Some(DIAMONDS) || state.bids.len() <= k + 2 {
        return (None, None);
    }
    let mut calls = calls_of(state);
    calls[k] = bid(2, CLUBS, true, "");
    let mut mode = None;
    let r = calls[k + 2].clone();
    if calls[k + 1].is_pass && r.level == 2 && is_hs(r.suit) {
        calls[k + 2] = bid(2, DIAMONDS, true, "");
        if calls.len() == k + 4 {
            mode = Some("rebid");
        }
    }
    (Some(mk(state, &calls)), mode)
}

pub fn _nt_after_2c_view(state: &AuctionState, system: &BiddingSystem) -> Option<AuctionState> {
    if !SW.NT_AFTER_2C || _strong_club(system) {
        return None;
    }
    let k = first_nonpass(state)?;
    if state.bids[k].0 != state.seat && state.bids[k].0 != seat_partner(state.seat) {
        return None;
    }
    let calls = calls_of(state);
    if calls.len() < k + 6 || !_is_call(&calls[k], 2, CLUBS) {
        return None;
    }
    if !(calls[k + 1].is_pass
        && _is_call(&calls[k + 2], 2, DIAMONDS)
        && calls[k + 3].is_pass
        && _is_call(&calls[k + 4], 2, NOTRUMP)
        && calls[k + 5].is_pass)
    {
        return None;
    }
    let mut nc: Vec<Bid> = calls[..k].to_vec();
    nc.push(nt(2));
    nc.extend_from_slice(&calls[k + 5..]);
    Some(mk(state, &nc))
}

pub fn _nt_after_1c_view(state: &AuctionState, system: &BiddingSystem) -> Option<(AuctionState, i64)> {
    if !SW.NT_AFTER_1C || !_strong_club(system) {
        return None;
    }
    let k = first_nonpass(state)?;
    if state.bids[k].0 != state.seat && state.bids[k].0 != seat_partner(state.seat) {
        return None;
    }
    let calls = calls_of(state);
    if calls.len() < k + 6 || !_is_call(&calls[k], 1, CLUBS) {
        return None;
    }
    let lvl = if _is_call(&calls[k + 4], 1, NOTRUMP) {
        Some(1)
    } else if SW.NT2_AFTER_1C && _is_call(&calls[k + 4], 2, NOTRUMP) {
        Some(2)
    } else {
        None
    };
    let cut = 5;
    if SW.KOKISH_2NT_VIEW
        && lvl.is_none()
        && calls.len() >= k + 10
        && _is_call(&calls[k + 4], 2, HEARTS)
        && calls[k + 5].is_pass
        && _is_call(&calls[k + 6], 2, SPADES)
        && calls[k + 7].is_pass
        && _is_call(&calls[k + 8], 2, NOTRUMP)
        && calls[k + 9].is_pass
        && calls[k + 1].is_pass
        && _is_call(&calls[k + 2], 1, DIAMONDS)
        && calls[k + 3].is_pass
    {
        let mut nc: Vec<Bid> = calls[..k].to_vec();
        nc.push(nt(2));
        nc.extend_from_slice(&calls[k + 9..]);
        return Some((mk(state, &nc), 3));
    }
    if !(calls[k + 1].is_pass && _is_call(&calls[k + 2], 1, DIAMONDS) && calls[k + 3].is_pass && lvl.is_some() && calls[k + 5].is_pass) {
        return None;
    }
    let lvl = lvl.unwrap();
    let mut nc: Vec<Bid> = calls[..k].to_vec();
    nc.push(nt(lvl));
    nc.extend_from_slice(&calls[k + cut..]);
    Some((mk(state, &nc), lvl))
}

pub fn _switch_1c_view(state: &AuctionState, system: &BiddingSystem) -> (Option<AuctionState>, Option<&'static str>) {
    if !_has_switch_1c(system) {
        return (None, None);
    }
    let Some(k) = _switch_1c_index(state) else { return (None, None) };
    if k == state.bids.len() {
        let m = if state.bids[k - 2].0 == seat_partner(state.seat) { Some("answer") } else { None };
        return (None, m);
    }
    let mut calls = calls_of(state);
    let new = _swap_1c_answer(&calls[k]);
    if new.suit == calls[k].suit {
        return (None, None);
    }
    let mut mode = None;
    if _is_call(&calls[k], 1, HEARTS) && calls.len() > k + 1 && calls[k + 1].is_pass {
        if calls.len() == k + 2 {
            mode = Some("rebid");
        } else if _is_call(&calls[k + 2], 1, NOTRUMP) {
            calls[k + 2].level = 2;
        } else if _is_call(&calls[k + 2], 1, SPADES) && SW.REBID_1C1H {
            calls[k + 2].level = 2;
            calls[k + 2].explanation = "1C-1H-1S: five+ spades".to_string();
        }
    }
    calls[k] = new;
    (Some(mk(state, &calls)), mode)
}

pub fn _benj_2c_second(_state: &AuctionState, e: &HandEval, system: &BiddingSystem, x: &Bid) -> R {
    let hcp = e.hcp;
    if x.suit == Some(NOTRUMP) && x.level == 2 {
        if hcp <= 2 {
            return Ok(Some(passb(&format!("Pass 2NT (22-23): {hcp} HCP"))));
        }
        let r = _respond_to_2nt(e, NtSys::Plain(system));
        if r.is_pass {
            return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP opposite 22-23"))));
        }
        return Ok(Some(r));
    }
    if x.level == 2 && is_hs(x.suit) {
        let m = x.suit.unwrap();
        let c = sc(m);
        if sl(e, m) >= 3 {
            if hcp <= 2 && sl(e, m) == 3 {
                return Ok(Some(passb(&format!("Pass 2{c}: {hcp} HCP"))));
            }
            if hcp <= 4 {
                return Ok(Some(bid(3, m, false, &format!("3{c}: support, {hcp} HCP"))));
            }
            return Ok(Some(bid(4, m, false, &format!("4{c}: support, {hcp} HCP"))));
        }
        if hcp <= 3 {
            return Ok(Some(passb(&format!("Pass 2{c}: {hcp} HCP, no support"))));
        }
        if m == HEARTS && sl(e, SPADES) >= 5 {
            return Ok(Some(bid(2, SPADES, false, &format!("2S: five spades, {hcp} HCP"))));
        }
        for s in SHDC {
            if s != m && sl(e, s) >= 6 && sh(e, s) >= 3 {
                return Ok(Some(bid(3, s, false, &format!("3{}: six {}, {hcp} HCP", sc(s), sc(s)))));
            }
        }
        if hcp >= 6 {
            return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, no fit"))));
        }
        return Ok(Some(bid(2, NOTRUMP, false, &format!("2NT: {hcp} HCP, no fit"))));
    }
    if x.level == 3 && is_cd(x.suit) {
        let xs = x.suit.unwrap();
        if hcp <= 3 {
            return Ok(Some(passb(&format!("Pass 3{}: {hcp} HCP", sc(xs)))));
        }
        for m in [SPADES, HEARTS] {
            if sl(e, m) >= 5 && hcp >= 5 {
                return Ok(Some(bid(3, m, false, &format!("3{}: five {}, {hcp} HCP", sc(m), sc(m)))));
            }
        }
        return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP opposite a strong {}", sc(xs)))));
    }
    Ok(None)
}

pub fn _benj_2d_answer(state: &AuctionState, e: &HandEval) -> Result<Bid, String> {
    let hcp = e.hcp;
    let bal = e.is_balanced || e.is_semi_balanced;
    if _s2_opp_acted(state) {
        if hcp <= 7 {
            return Ok(passb(&format!("Partner's Benjamin 2D was overcalled: {hcp} HCP, pass")));
        }
        for s in SHDC {
            if sl(e, s) >= 5 && sh(e, s) >= 4 && !state.suit_bid_by_opps.contains(&s) {
                let cand = bid(
                    _cheapest_level_over_auction(state, s)?,
                    s,
                    false,
                    &format!("Natural over the interference ({hcp} HCP)"),
                );
                if let Some(c) = _s2_try(&cand, state)? {
                    if c.level <= 3 {
                        return Ok(c);
                    }
                }
            }
        }
        return Ok(double(&format!("Values over the interference ({hcp} HCP)")));
    }
    if let Some(s) = _benj_solid(e, 7) {
        if s != DIAMONDS {
            return Ok(bid(4, s, false, &format!("4{}: solid seven-card suit (over Benjamin 2D)", sc(s))));
        }
    }
    if bal && (11..=13).contains(&hcp) {
        return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP balanced (over Benjamin 2D)")));
    }
    if hcp <= 8 {
        for s in SHDC {
            if sl(e, s) == 6 && sh(e, s) >= 5 {
                return Ok(bid(3, s, false, &format!("3{}: good six-card suit, {hcp} HCP", sc(s))));
            }
        }
    }
    if bal && (8..=10).contains(&hcp) {
        return Ok(bid(2, NOTRUMP, false, &format!("2NT: {hcp} HCP balanced (over Benjamin 2D)")));
    }
    if hcp >= 8 {
        return Ok(bid(2, SPADES, true, &format!("2S: {hcp} HCP (8+, over Benjamin 2D)")));
    }
    Ok(bid(2, HEARTS, true, &format!("2H: {hcp} HCP (0-7, over Benjamin 2D)")))
}

pub fn _strong_2c_second(state: &AuctionState, e: &HandEval, system: &BiddingSystem, benj_gf: bool) -> R {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if !_is_call(op, 2, CLUBS)
        || _strong_club(system)
        || !_our_side_opened_strong_2c(state, Some(system), benj_gf)
        || state.opener_seat != Some(seat_partner(state.seat))
    {
        return Ok(None);
    }
    let calls = calls_of(state);
    let k = first_nonpass(state).ok_or("StopIteration")?;
    let rest = &calls[k + 1..];
    let contested = SW.C2_CONT_SECOND && rest.len() == 5 && !rest[0].is_pass && rest[1].is_pass && rest[4].is_pass;
    if rest.len() != 5
        || !(contested || _is_call(&rest[1], 2, DIAMONDS) && rest[0].is_pass && rest[2].is_pass && rest[4].is_pass)
    {
        return Ok(None);
    }
    let x = &rest[3];
    if x.suit.is_none() || x.suit == Some(NOTRUMP) || x.level > 3 {
        return Ok(None);
    }
    if contested {
        let sub = _strong_2c_second_calls(state, e, system, x)?;
        return match sub {
            Some(b) if legal(state, &b)? => Ok(Some(b)),
            _ => Ok(None),
        };
    }
    _strong_2c_second_calls(state, e, system, x)
}

pub fn _partner_min_hcp(state: &AuctionState, system: Option<&BiddingSystem>) -> Result<i64, String> {
    let partner = seat_partner(state.seat);
    if state.partner_bids.is_empty() {
        return Ok(0);
    }
    let partner_opened = state.opener_seat == Some(partner);
    for b in &state.partner_bids {
        if b.is_pass || b.is_double || b.is_redouble || b.suit.is_none() {
            continue;
        }
        return if partner_opened { Ok(_opening_min_hcp(b, system)) } else { _response_min_hcp(b, state.opening_bid.as_ref(), system) };
    }
    Ok(0)
}

pub fn _reopen_1nt_advance(state: &AuctionState, e: &HandEval) -> R {
    if !SW.REOPEN_1NT || !_partner_reopened_1nt(state) {
        return Ok(None);
    }
    let mine = state.bids.iter().filter(|(s, _)| *s == state.seat).count();
    if mine != 1 || state.bids.is_empty() || !state.bids.last().unwrap().1.is_pass {
        return Ok(None);
    }
    let theirs = state.opening_bid.as_ref().and_then(|b| b.suit);
    for m in [SPADES, HEARTS] {
        if Some(m) != theirs && sl(e, m) >= 6 {
            let cand = bid(
                if e.hcp >= 12 { 4 } else { 2 },
                m,
                false,
                &format!("{}: six-card major opposite partner's reopening 1NT", sc(m)),
            );
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    if e.hcp <= 12 {
        for m in [DIAMONDS, CLUBS] {
            if Some(m) != theirs && sl(e, m) >= 6 {
                let cand = bid(2, m, false, &format!("2{}: six-card minor opposite partner's reopening 1NT", sc(m)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
    }
    let cand;
    if e.hcp >= 13 {
        cand = bid(3, NOTRUMP, false, "3NT: opposite partner's reopening 1NT (11-14)");
    } else if e.hcp == 12 {
        cand = bid(2, NOTRUMP, false, "2NT: invite opposite partner's reopening 1NT (11-14)");
    } else {
        return Ok(Some(passb("Pass partner's reopening 1NT (11-14)")));
    }
    if_legal(state, cand)
}

pub fn _minor_probe_answer(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !(SW.MINOR_PROBE && SW.MINOR_PROBE_ANS && _strong_club(system)) {
        return Ok(None);
    }
    if SW.P2C_2S_2NT_3D && _p2c_ask_cont(state, e, system)?.is_some() {
        return Ok(None);
    }
    let me = state.seat;
    let pd = seat_partner(me);
    if opps_acted(state) {
        return Ok(None);
    }
    let seq = seq_of(state);
    if seq.len() < 3 {
        return Ok(None);
    }
    let (s1, mine) = seq[seq.len() - 2];
    let (s2, probe) = seq[seq.len() - 1];
    if !(s1 == me && s2 == pd && mine.level == 3 && is_cd(mine.suit) && probe.level == 3 && is_hs(probe.suit)) {
        return Ok(None);
    }
    let m = mine.suit.unwrap();
    let ps = probe.suit.unwrap();
    if !seq[..seq.len() - 2].iter().any(|(s_, b_)| *s_ == pd && b_.suit == Some(m)) {
        return Ok(None);
    }
    if SW.PROBE_OWN_SUIT
        && seq.len() == 5
        && seq[0].0 == pd
        && _is_call(seq[0].1, 1, CLUBS)
        && _is_call(seq[1].1, 2, CLUBS)
        && _is_call(seq[2].1, 2, ps)
        && _is_call(mine, 3, CLUBS)
    {
        if sl(e, ps) >= 2 {
            return Ok(Some(bid(4, ps, false, &format!("4{}: partner rebid the {} suit, my support", sc(ps), sc(ps)))));
        }
        return Ok(None);
    }
    let bid_suits: Vec<Suit> = seq.iter().filter_map(|(_, b_)| b_.suit).filter(|s| *s != NOTRUMP).collect();
    let others: Vec<Suit> = SHDC.iter().copied().filter(|x| !bid_suits.contains(x)).collect();
    if others.iter().all(|&x| _has_stopper(e, x)) {
        return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: unbid suits stopped (partner's 3{} probe)", sc(ps)))));
    }
    if ps == HEARTS && others.contains(&SPADES) && _has_stopper(e, SPADES) {
        return Ok(Some(bid(3, SPADES, false, "3S: spade stopper (answering the 3H probe)")));
    }
    let c = bid(4, m, false, &format!("4{}: no stopper for 3NT (partner's probe)", sc(m)));
    if_legal(state, c)
}

pub fn _minor_probe_follow(state: &AuctionState, _e: &HandEval, system: &BiddingSystem) -> R {
    if !(SW.MINOR_PROBE && SW.MINOR_PROBE_RAISE && _strong_club(system) && _uncontested(state)) {
        return Ok(None);
    }
    let seq = seq_of(state);
    if seq.len() < 4 {
        return Ok(None);
    }
    let n = seq.len();
    let (s1, raise) = seq[n - 3];
    let (s2, probe) = seq[n - 2];
    let (s3, back) = seq[n - 1];
    let (me, p) = (state.seat, seat_partner(state.seat));
    if !(s1 == p
        && s2 == me
        && s3 == p
        && raise.level == 3
        && is_cd(raise.suit)
        && probe.level == 3
        && is_hs(probe.suit)
        && back.level == 4
        && back.suit == raise.suit
        && _bid_minor_naturally(state, raise.suit.unwrap()))
    {
        return Ok(None);
    }
    let rs = raise.suit.unwrap();
    let c = bid(5, rs, false, &format!("5{}: partner has no stopper for 3NT (after my probe)", sc(rs)));
    if_legal(state, c)
}

pub fn _minor_3m_invite_read(state: &AuctionState, e: &HandEval, op_suit: Option<Suit>, system: Option<&BiddingSystem>) -> R {
    if !SW.MINOR_3M_READ
        || (system.map_or("2C", |s| s.strong_open_call.as_str()) == "1C" && op_suit == Some(CLUBS))
    {
        return Ok(None);
    }
    let mine = nonpass_list(&state.my_bids);
    let his = nonpass_list(&state.partner_bids);
    if mine.len() != 2 || his.len() != 2 {
        return Ok(None);
    }
    let Some((m, mm)) = _minor_3m_seq(state, true, system) else { return Ok(None) };
    if e.hcp <= 13 {
        return Ok(Some(passb(&format!("Pass: partner's 3{} is an invitation ({} HCP, minimum)", sc(m), e.hcp))));
    }
    let unbid: Vec<Suit> = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|x| *x != m && *x != mm).collect();
    let stopped: Vec<Suit> = unbid.iter().copied().filter(|&x| _has_stopper(e, x)).collect();
    if stopped.len() == unbid.len() {
        return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: accept partner's 3{} invitation, unbid suits stopped", sc(m)))));
    }
    if stopped.len() == 1 {
        let cand = bid(
            3,
            stopped[0],
            false,
            &format!("3{}: accept partner's 3{} invitation, stopper here (asking for the other suit)", sc(stopped[0]), sc(m)),
        );
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    Ok(None)
}

pub fn _minor_3m_opener_signoff(state: &AuctionState, _e: &HandEval, system: Option<&BiddingSystem>) -> R {
    if !SW.MINOR_3M_READ {
        return Ok(None);
    }
    let mine = nonpass_list(&state.my_bids);
    let his = nonpass_list(&state.partner_bids);
    if mine.len() != 3 || his.len() != 3 {
        return Ok(None);
    }
    let Some((m, mm)) = _minor_3m_seq(state, true, system) else { return Ok(None) };
    let x = mine[2];
    let pl = state.partner_bids.last().unwrap();
    if x.level != 3
        || x.suit.is_none()
        || x.suit == Some(m)
        || x.suit == Some(mm)
        || x.suit == Some(NOTRUMP)
        || x.is_double
        || !_is_call(pl, 4, m)
        || !_is_call(his[his.len() - 1], 4, m)
    {
        return Ok(None);
    }
    Ok(Some(passb(&format!("Pass: partner's 4{} denies the stopper for 3NT", sc(m)))))
}

pub fn _minor_3m_resp_cont(state: &AuctionState, e: &HandEval, system: Option<&BiddingSystem>) -> R {
    if !SW.MINOR_3M_CALL {
        return Ok(None);
    }
    let mine = nonpass_list(&state.my_bids);
    let his = nonpass_list(&state.partner_bids);
    if mine.len() != 2 || his.len() != 3 {
        return Ok(None);
    }
    let Some((m, mm)) = _minor_3m_seq(state, false, system) else { return Ok(None) };
    let x = his[2];
    if x.level != 3 || x.suit.is_none() || x.suit == Some(m) || x.suit == Some(mm) || x.suit == Some(NOTRUMP) || x.is_double {
        return Ok(None);
    }
    let xs = x.suit.unwrap();
    let last: Vec<Suit> = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|s| *s != m && *s != mm && *s != xs).collect();
    if !last.is_empty() && _has_stopper(e, last[0]) {
        return Ok(Some(bid(
            3,
            NOTRUMP,
            false,
            &format!("3NT: partner's 3{} asks for a {} stopper; I have it", sc(xs), sc(last[0])),
        )));
    }
    let lc = if last.is_empty() { String::new() } else { sc(last[0]).to_string() };
    Ok(Some(bid(4, m, false, &format!("4{}: no {} stopper for 3NT", sc(m), lc))))
}

fn lk(e: &HandEval, s: Option<Suit>) -> Result<i64, String> {
    match s {
        Some(x) if x < 4 => Ok(e.suit_lengths[x as usize]),
        _ => Err("KeyError".to_string()),
    }
}
fn rk(s: Option<Suit>) -> Result<i64, String> {
    bid_rank(s.ok_or_else(|| "KeyError: None".to_string())?)
}

const S2_MAJORS: [Suit; 2] = [HEARTS, SPADES];

fn in_majors(s: Option<Suit>) -> bool {
    is_hs(s)
}

pub fn _strong_two_auction(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let op = state.opening_bid.as_ref();
    let me = state.seat;
    let pd = seat_partner(me);
    if !_strong_two(op, Some(system)) || !(state.opener_seat == Some(me) || state.opener_seat == Some(pd)) {
        return Ok(None);
    }
    let op = op.unwrap();
    let m = op.suit.unwrap();
    let mc = sc(m);
    let major = in_majors(Some(m));
    let hcp = e.hcp;
    let fit = lk(e, Some(m))?;
    let mine = &state.my_bids;
    let his = &state.partner_bids;
    let contested = _s2_opp_acted(state);

    if state.opener_seat == Some(pd) {
        if mine.is_empty() && his.len() == 1 {
            if contested {
                if fit >= 3 && hcp >= 4 {
                    let lvl = _cheapest_level_over_auction(state, m)?;
                    if lvl <= if major { 4 } else { 5 } {
                        let c = _s2_try(
                            &bid(lvl, m, false, &format!("Support for partner's strong two ({fit} trumps, {hcp} HCP)")),
                            state,
                        )?;
                        if c.is_some() {
                            return Ok(c);
                        }
                    }
                }
                if hcp >= 8 {
                    for s in SHDC {
                        if s != m && sl(e, s) >= 5 && sh(e, s) >= 3 && !state.suit_bid_by_opps.contains(&s) {
                            let lvl = _cheapest_level_over_auction(state, s)?;
                            if lvl <= 3 {
                                let c = _s2_try(
                                    &bid(lvl, s, false, &format!("Natural positive over the interference ({hcp} HCP)")),
                                    state,
                                )?;
                                if c.is_some() {
                                    return Ok(c);
                                }
                            }
                        }
                    }
                    if e.is_balanced && state.suit_bid_by_opps.iter().all(|&s| _has_stopper(e, s)) {
                        let lvl = _cheapest_level_over_auction(state, NOTRUMP)?;
                        let c = _s2_try(&bid(lvl.max(3), NOTRUMP, false, &format!("3NT: {hcp} HCP, their suit stopped")), state)?;
                        if c.is_some() {
                            return Ok(c);
                        }
                    }
                }
                let last = &state.bids[state.bids.len() - 1].1;
                if hcp >= 7
                    && last.suit.is_some()
                    && last.level <= 3
                    && S2_MAJORS.iter().any(|&x| sl(e, x) >= 4 && x != m && !state.suit_bid_by_opps.contains(&x))
                {
                    return Ok(Some(double(&format!("Double: values ({hcp} HCP) over the interference"))));
                }
                if fit >= 2 && hcp >= 6 {
                    let lvl = _cheapest_level_over_auction(state, m)?;
                    if lvl <= 3 {
                        let c = _s2_try(&bid(lvl, m, false, "Preference to partner's strong two"), state)?;
                        if c.is_some() {
                            return Ok(c);
                        }
                    }
                }
                return Ok(Some(passb("Partner's strong two was overcalled: nothing to add")));
            }
            let positive = hcp >= 8 || (hcp >= 7 && e.controls >= 3);
            let no_ace = !SHDC.iter().any(|&x| e.has_ace[x as usize]);
            if SW.S2_RESPONSES && major && fit >= 3 && (4..=9).contains(&hcp) && no_ace {
                for x in SHDC {
                    if x != m && sl(e, x) == 1 {
                        let lvl = _cheapest_level_over_auction(state, x)? + 1;
                        if lvl < 4 || (lvl == 4 && rk(Some(x))? < rk(Some(m))?) {
                            let c = _s2_try(
                                &bid(
                                    lvl,
                                    x,
                                    true,
                                    &format!("{lvl}{}: splinter ({fit} trumps, singleton {}, no ace)", sc(x), sc(x)),
                                ),
                                state,
                            )?;
                            if c.is_some() {
                                return Ok(c);
                            }
                        }
                    }
                }
            }
            if SW.S2_RESPONSES && major && fit == 3 && hcp <= 5 && no_ace {
                return Ok(Some(bid(2, NOTRUMP, true, &format!("2NT: three trumps but only {hcp} HCP (raise later)"))));
            }
            if major && fit >= 3 && hcp >= 4 && !SHDC.iter().any(|&x| e.has_ace[x as usize]) {
                return Ok(Some(bid(4, m, false, &format!("4{mc}: {fit} trumps, {hcp} HCP, no ace"))));
            }
            if fit >= if major { 3 } else { 4 } && hcp >= 4 && !positive {
                return Ok(Some(bid(3, m, false, &format!("3{mc}: raise of the strong two, {fit} trumps, {hcp} HCP"))));
            }
            if SW.S2_RESPONSES && !positive && hcp >= 5 {
                for x in [SPADES, HEARTS] {
                    if x != m && sl(e, x) >= 5 && _cheapest_level_over_auction(state, x)? == 2 {
                        let c = _s2_try(
                            &bid(2, x, false, &format!("2{}: natural, {} cards, {hcp} HCP", sc(x), sl(e, x))),
                            state,
                        )?;
                        if c.is_some() {
                            return Ok(c);
                        }
                    }
                }
            }
            if !positive {
                return Ok(Some(bid(2, NOTRUMP, true, &format!("2NT: negative answer to partner's strong two ({hcp} HCP)"))));
            }
            if fit >= if major { 3 } else { 4 } {
                return Ok(Some(bid(
                    3,
                    m,
                    false,
                    &format!("3{mc}: positive raise of the strong two, {fit} trumps, {hcp} HCP (game forcing)"),
                )));
            }
            let mut own: Vec<Suit> = SHDC.iter().copied().filter(|&s| s != m && sl(e, s) >= 5 && sh(e, s) >= 3).collect();
            own.sort_by_key(|&s| -sl(e, s));
            for s in own {
                let lvl = _cheapest_level_over_auction(state, s)?;
                if SW.S2_RESPONSES && lvl == 3 && sh(e, s) < 6 {
                    continue;
                }
                if lvl <= 3 {
                    return Ok(Some(bid(
                        lvl,
                        s,
                        false,
                        &format!("{lvl}{}: positive, natural ({} cards, {hcp} HCP; game forcing)", sc(s), sl(e, s)),
                    )));
                }
            }
            if SW.S2_3NT_FLAT && major && hcp <= 13 && !(e.is_balanced && fit == 2 && hcp >= 10) {
                return Ok(Some(bid(2, NOTRUMP, true, &format!("2NT: no suit to show over partner's strong two ({hcp} HCP)"))));
            }
            return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: positive answer without a fit or a good suit ({hcp} HCP)"))));
        }
        if contested || mine.len() != 1 || his.len() != 2 {
            return Ok(None);
        }
        let first = &mine[0];
        let pl = &his[his.len() - 1];
        if pl.is_double || pl.is_redouble || pl.suit.is_none() {
            return Ok(None);
        }
        let pls = pl.suit.unwrap();
        let negative = first.level == 2 && first.suit == Some(NOTRUMP);
        let game = (in_majors(pl.suit) && pl.level >= 4) || pl.level >= 5 || (pls == NOTRUMP && pl.level >= 3);
        if negative {
            if game {
                return Ok(Some(passb("Partner bid game after my negative")));
            }
            if pls == m {
                let ruff = e.singletons + e.voids > 0;
                if major && ((fit >= 3 && (hcp >= 3 || ruff)) || (fit >= 2 && hcp >= 5)) {
                    return Ok(Some(bid(4, m, false, &format!("4{mc}: raise the minimum strong two ({fit} trumps, {hcp} HCP)"))));
                }
                if !major && hcp >= 5 && (e.is_balanced || e.is_semi_balanced) {
                    return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP opposite 2D-2NT-3D"))));
                }
                if SW.S2_3NT_FLAT && major && hcp >= 8 {
                    return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, no fit for partner's strong two"))));
                }
                return Ok(Some(passb(&format!("Pass 3{mc}: partner's minimum strong two, {hcp} HCP"))));
            }
            if pls != m && pls != NOTRUMP {
                let s2 = pls;
                if sl(e, s2) >= 4 && (in_majors(Some(s2)) || (fit <= 2 && hcp >= 3)) {
                    let lvl = if in_majors(Some(s2)) && hcp >= 4 { 4 } else { _cheapest_level_over_auction(state, s2)? };
                    let c = _s2_try(
                        &bid(lvl, s2, false, &format!("Raise partner's second suit ({} cards, {hcp} HCP)", sl(e, s2))),
                        state,
                    )?;
                    if c.is_some() {
                        return Ok(c);
                    }
                }
                if fit >= 2 || sl(e, s2) < 3 {
                    let mut lvl = _cheapest_level_over_auction(state, m)?;
                    if major && fit >= 3 && hcp >= 4 {
                        lvl = lvl.max(4);
                    }
                    let c = _s2_try(&bid(lvl, m, false, &format!("Preference to partner's first suit ({fit} cards, {hcp} HCP)")), state)?;
                    if c.is_some() {
                        return Ok(c);
                    }
                }
                if hcp >= 4 && (e.is_balanced || e.is_semi_balanced) {
                    let c = _s2_try(&bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, no fit")), state)?;
                    if c.is_some() {
                        return Ok(c);
                    }
                }
                let lvl = _cheapest_level_over_auction(state, s2)?;
                let c = _s2_try(&bid(lvl, s2, false, "Partner's second suit forces: simple raise"), state)?;
                if c.is_some() {
                    return Ok(c);
                }
                return _s2_try(
                    &bid(_cheapest_level_over_auction(state, m)?, m, false, "Partner's second suit forces: preference"),
                    state,
                );
            }
            return Ok(None);
        }
        let mut trump: Option<Suit> = None;
        if pl.suit == first.suit && first.suit != Some(NOTRUMP) {
            trump = first.suit;
        } else if first.suit == Some(m) || (pls == m && fit >= 2) {
            trump = Some(m);
        }
        if trump.is_some() && hcp >= 12 && pl.level <= 4 && !(pls == NOTRUMP) {
            let c = _s2_try(
                &bid(4, NOTRUMP, true, &format!("Blackwood: {hcp} HCP opposite a strong two, trumps agreed")),
                state,
            )?;
            if c.is_some() {
                return Ok(c);
            }
        }
        if game {
            return Ok(if hcp >= 14 { None } else { Some(passb("Game reached after the strong two")) });
        }
        if let Some(t) = trump {
            if in_majors(Some(t)) {
                return _s2_try(&bid(4, t, false, &format!("4{}: game, trumps agreed", sc(t))), state);
            }
        }
        if pls == NOTRUMP {
            return Ok(None);
        }
        if SHDC.iter().copied().filter(|&s| s != m && Some(s) != pl.suit && Some(s) != first.suit).all(|s| _has_stopper(e, s)) {
            let c = _s2_try(&bid(3, NOTRUMP, false, "3NT: game, side suits stopped"), state)?;
            if c.is_some() {
                return Ok(c);
            }
        }
        if let Some(t) = trump {
            return _s2_try(&bid(5, t, false, &format!("5{}: game", sc(t))), state);
        }
        return Ok(None);
    }

    if contested {
        return Ok(None);
    }
    if mine.len() == 1 && his.len() == 1 {
        let pr = &his[0];
        if pr.is_double || pr.is_redouble || pr.suit.is_none() {
            return Ok(None);
        }
        let prs = pr.suit.unwrap();
        let side = _s2_side_suit(e, m);
        if pr.level == 2 && prs == NOTRUMP {
            if let Some(sd) = side {
                let lvl = _cheapest_level_over_auction(state, sd)?;
                if lvl <= 3 {
                    return Ok(Some(bid(
                        lvl,
                        sd,
                        false,
                        &format!("{lvl}{}: second suit after the negative (forcing one round)", sc(sd)),
                    )));
                }
            }
            if major {
                if hcp >= 21 || (fit >= 7 && hcp >= 19) || e.playing_tricks >= 9.5 {
                    return Ok(Some(bid(4, m, false, &format!("4{mc}: game opposite the negative ({hcp} HCP, {fit} trumps)"))));
                }
                return Ok(Some(bid(3, m, false, &format!("3{mc}: minimum strong two, not forcing"))));
            }
            if hcp >= 20 && (e.is_balanced || e.is_semi_balanced || [SPADES, HEARTS, CLUBS].iter().all(|&s| _has_stopper(e, s))) {
                return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, stoppers"))));
            }
            return Ok(Some(bid(3, m, false, &format!("3{mc}: minimum strong two, not forcing"))));
        }
        if prs == m && pr.level == 4 {
            return Ok(Some(passb(&format!("Pass 4{mc}: partner's raise denies an ace"))));
        }
        if prs == m {
            if hcp >= 22 || (hcp >= 21 && e.controls >= 7) {
                return Ok(Some(bid(4, NOTRUMP, true, &format!("Blackwood: raise opposite {hcp} HCP"))));
            }
            if major {
                return Ok(Some(bid(4, m, false, &format!("4{mc}: game after the raise"))));
            }
            if hcp <= 19 {
                return Ok(Some(passb(&format!("Pass 2D-3D: {hcp} HCP, raise shows 4+"))));
            }
            return Ok(Some(bid(3, NOTRUMP, false, "3NT: game after 2D-3D")));
        }
        if prs == NOTRUMP {
            if SW.S2_3NT_FLAT && major && hcp >= 20 && e.controls >= 6 {
                return Ok(Some(bid(
                    6,
                    m,
                    false,
                    &format!("6{mc}: slam opposite the strong-two 3NT (10-13, two trumps; {hcp} HCP)"),
                )));
            }
            if major && fit >= 7 {
                return Ok(Some(bid(4, m, false, &format!("4{mc}: seven-card suit"))));
            }
            return Ok(Some(passb("Pass partner's 3NT positive")));
        }
        if SW.S2_SPLINTER && major && prs != m {
            let cheap = if rk(Some(prs))? > rk(Some(m))? { 2 } else { 3 };
            if pr.level > cheap {
                let x = prs;
                let wasted = e.has_king[x as usize] || e.has_queen[x as usize];
                if hcp >= 19 && !wasted && e.controls >= 5 {
                    return Ok(Some(bid(
                        4,
                        NOTRUMP,
                        true,
                        &format!("Blackwood: partner's splinter in {}, {hcp} HCP, no wasted honour there", sc(x)),
                    )));
                }
                return Ok(Some(bid(4, m, false, &format!("4{mc}: game over partner's splinter in {}", sc(x)))));
            }
        }
        let s2 = prs;
        let need = if in_majors(Some(s2)) { 3 } else { 4 };
        if sl(e, s2) >= need {
            let lvl = _cheapest_level_over_auction(state, s2)?;
            return Ok(Some(bid(lvl, s2, false, &format!("{lvl}{}: raise partner's positive ({} cards)", sc(s2), sl(e, s2)))));
        }
        if let Some(sd) = side {
            if sd != s2 && sl(e, sd) >= 5 {
                let lvl = _cheapest_level_over_auction(state, sd)?;
                if lvl <= 3 {
                    return Ok(Some(bid(lvl, sd, false, &format!("{lvl}{}: second suit (game forcing)", sc(sd)))));
                }
            }
        }
        if fit >= 7 || !(e.is_balanced || e.is_semi_balanced) || major {
            let lvl = _cheapest_level_over_auction(state, m)?;
            return Ok(Some(bid(lvl, m, false, &format!("{lvl}{mc}: rebid the {fit}-card suit (game forcing)"))));
        }
        return Ok(Some(bid(3, NOTRUMP, false, "3NT: game after partner's positive")));
    }
    if mine.len() == 2 && his.len() == 2 {
        let first_resp = &his[0];
        let pl = &his[his.len() - 1];
        if !(first_resp.level == 2 && first_resp.suit == Some(NOTRUMP)) {
            return Ok(None);
        }
        if pl.is_double || pl.is_redouble || pl.suit.is_none() {
            return Ok(None);
        }
        let pls = pl.suit.unwrap();
        if (in_majors(pl.suit) && pl.level >= 4) || pl.level >= 5 || (pls == NOTRUMP && pl.level >= 3) {
            return Ok(Some(passb("Partner placed the contract after the negative")));
        }
        if pls == m {
            if hcp >= 20 || fit >= 7 {
                let lvl = if major { 4 } else { 5 };
                let c = _s2_try(&bid(lvl, m, false, &format!("{lvl}{mc}: game with extras")), state)?;
                return Ok(Some(c.unwrap_or_else(|| passb("Preference: no game"))));
            }
            return Ok(Some(passb("Preference after the negative: minimum, pass")));
        }
        if pl.suit == mine[1].suit {
            let s2 = pls;
            if in_majors(Some(s2)) && pl.level == 3 {
                return Ok(Some(bid(4, s2, false, &format!("4{}: game in the second suit", sc(s2)))));
            }
            if pl.level == 3 {
                return _s2_try(&bid(3, NOTRUMP, false, "3NT after the minor raise"), state);
            }
        }
        return Ok(None);
    }
    Ok(None)
}

pub fn _overcall_over_strong_two(state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or("AttributeError: NoneType")?;
    let their = op.suit;
    let hcp = e.hcp;
    let mut order: Vec<Suit> = SHDC.iter().copied().filter(|&x| Some(x) != their).collect();
    order.sort_by_key(|&x| -sl(e, x));
    for s in order {
        let n = sl(e, s);
        let lvl = _cheapest_level_over_auction(state, s)?;
        if SW.S2_OVERCALLS && n >= 8 && in_majors(Some(s)) && lvl <= 4 {
            let c = _s2_try(&bid(4, s, false, &format!("4{}: {n}-card suit over their strong two", sc(s))), state)?;
            if let Some(c) = c {
                return Ok(c);
            }
        }
        if SW.S2_OVERCALLS && n == 6 && hcp < 10 && !(lvl == 2 && sh(e, s) >= 6) {
            continue;
        }
        if n >= 6 && sh(e, s) >= 5 && hcp >= 8 {
            if lvl <= 3 {
                let c = _s2_try(
                    &bid(lvl, s, false, &format!("{lvl}{}: {n}-card suit over their strong two ({hcp} HCP)", sc(s))),
                    state,
                )?;
                if let Some(c) = c {
                    return Ok(c);
                }
            }
        }
    }
    let two: Vec<Suit> = SHDC.iter().copied().filter(|&x| Some(x) != their && sl(e, x) >= 5).collect();
    if two.len() >= 2 && hcp >= if SW.S2_OVERCALLS { 11 } else { 9 } {
        let s = two[0];
        let lvl = _cheapest_level_over_auction(state, s)?;
        if lvl <= 3 {
            let c = _s2_try(&bid(lvl, s, false, &format!("{lvl}{}: 5-5 over their strong two", sc(s))), state)?;
            if let Some(c) = c {
                return Ok(c);
            }
        }
    }
    if hcp >= 15 && lk(e, their)? <= 1 && SHDC.iter().copied().filter(|&x| Some(x) != their).all(|x| sl(e, x) >= 3) {
        return Ok(double(&format!("Takeout double of their strong two ({hcp} HCP, short in their suit)")));
    }
    Ok(passb(&format!("Pass their strong 2{}: {hcp} HCP, no long suit", osc(their)?)))
}

fn second_longest(e: &HandEval) -> i64 {
    let mut v = e.suit_lengths.to_vec();
    v.sort();
    v[2]
}

pub fn _respond_to_1nt_competitive_rules(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let overcall = state.rho_bids.last().ok_or("IndexError: list index out of range")?;
    if overcall.is_double {
        let hcp = e.hcp;
        if system.has("comp.1nt_doubled.escapes") || system.has("comp.1nt_doubled.system_on") {
            if hcp <= 7 {
                for suit in [SPADES, HEARTS] {
                    if sl(e, suit) >= 5 {
                        return Ok(bid(2, suit, true, &format!("1NT-X escape: 5+ {}, weak hand", sc(suit))));
                    }
                }
                if sl(e, CLUBS) >= 5 {
                    return Ok(bid(2, CLUBS, true, "1NT-X escape: 5+ clubs, weak hand"));
                }
                if SW.NTX_RUN && hcp <= 2 && system.has("comp.1nt_doubled.system_on") && sl(e, SPADES).max(sl(e, HEARTS)) >= 4 {
                    return Ok(bid(2, CLUBS, true, "1NT-X escape: Stayman with a weak hand and a four-card major"));
                }
                if hcp <= 4 {
                    return Ok(passb("1NT-X: weak, no escape — pass"));
                }
            }
        }
        return Ok(_respond_to_1nt(e, NtSys::Plain(system)));
    }
    if overcall.suit.is_none() || overcall.suit == Some(NOTRUMP) {
        return Ok(_respond_to_1nt(e, NtSys::Plain(system)));
    }
    let hcp = e.hcp;
    let overcall_suit = overcall.suit.unwrap();
    let passed_before = state.bids.iter().any(|(s_, b_)| *s_ == state.seat && b_.is_pass);
    if SW.NAT_1NT_COMP && overcall.level == 2 && !system.has("comp.lebensohl.after_1nt") && !passed_before {
        let o = overcall_suit;
        let landy = o == CLUBS && system.has("def.1nt.landy");
        let two = |s: Suit| -> Result<bool, String> { Ok(bid_rank(s)? > bid_rank(o)?) };
        for m in [SPADES, HEARTS] {
            if m != o && sl(e, m) >= 6 && hcp >= 12 {
                return Ok(bid(3, m, false, &format!("3{}: six-card major, game values (natural, no Lebensohl)", sc(m))));
            }
        }
        if hcp >= 10 {
            for m in [SPADES, HEARTS] {
                if m != o && sl(e, m) >= 4 && two(m)? {
                    return Ok(bid(2, m, false, &format!("2{}: four-card major, {hcp} HCP (natural, no Lebensohl)", sc(m))));
                }
            }
        }
        if hcp >= 10
            && _has_stopper(e, o)
            && (landy || ![CLUBS, DIAMONDS].iter().any(|&s| s != o && sl(e, s) >= 5))
        {
            if !(landy && sl(e, CLUBS).max(sl(e, DIAMONDS)) < 6 && hcp >= 10 && sl(e, o) <= 3) {
                return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, their suit stopped (natural)")));
            }
        }
        if landy && hcp >= 10 {
            return Ok(double(&format!("Double their Landy 2C: values ({hcp} HCP)")));
        }
        if !landy && sl(e, o) >= 4 && hcp >= 8 {
            return Ok(double(&format!("Penalty double of their 2{} ({} cards, {hcp} HCP)", sc(o), sl(e, o))));
        }
        let mut order: Vec<Suit> = SHDC.iter().copied().filter(|&x| x != o).collect();
        order.sort_by_key(|&x| -sl(e, x));
        for s in order {
            if sl(e, s) >= 5 && hcp >= 9 {
                return Ok(bid(
                    if !two(s)? || sl(e, s) >= 6 { 3 } else { 2 },
                    s,
                    false,
                    &format!("{}: natural, {} cards, {hcp} HCP (no Lebensohl)", sc(s), sl(e, s)),
                ));
            }
            if sl(e, s) >= 5 && (5..=8).contains(&hcp) && two(s)? && !(landy && (s == SPADES || s == HEARTS)) {
                return Ok(bid(2, s, false, &format!("2{}: five-card suit at the 2 level (to play)", sc(s))));
            }
        }
        if hcp >= 10 && _has_stopper(e, o) {
            return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, their suit stopped (natural)")));
        }
        return Ok(passb(&format!("Pass their 2{}: nothing natural to show ({hcp} HCP)", sc(o))));
    }
    if hcp >= 10 && _has_stopper(e, overcall_suit) {
        return Ok(bid(3, NOTRUMP, false, "Lebensohl: direct 3NT promises stopper"));
    }
    if hcp >= 10 {
        for m in [SPADES, HEARTS] {
            if sl(e, m) >= 4 && m != overcall_suit {
                return Ok(bid(overcall.level + 1, overcall_suit, true, "Lebensohl Stayman cuebid"));
            }
        }
    }
    for m in [SPADES, HEARTS] {
        if sl(e, m) >= 5 && hcp >= 10 && m != overcall_suit {
            return Ok(bid(3, m, false, "Long major, game values"));
        }
    }
    if SW.LEB_DIRECT && overcall.level == 2 && hcp <= 8 && !passed_before {
        let mut two: Vec<Suit> = Vec::new();
        for s in SHDC {
            if s != overcall_suit && sl(e, s) >= 5 && bid_rank(s)? > bid_rank(overcall_suit)? {
                two.push(s);
            }
        }
        if !two.is_empty() && hcp >= 5 {
            let mut s2 = two[0];
            for &x in &two[1..] {
                if sl(e, x) > sl(e, s2) {
                    s2 = x;
                }
            }
            return Ok(bid(
                2,
                s2,
                false,
                &format!("2{}: five-card suit at the 2 level over their 2{} (to play)", sc(s2), sc(overcall_suit)),
            ));
        }
        if hcp <= 5 && !SHDC.iter().any(|&x| x != overcall_suit && sl(e, x) >= 6) {
            return Ok(passb("Pass their overcall: weak, no six-card suit"));
        }
    }
    if overcall.level == 2
        && hcp <= 8
        && !passed_before
        && [CLUBS, DIAMONDS, HEARTS, SPADES].iter().any(|&s| s != overcall_suit && sl(e, s) >= 5)
    {
        return Ok(bid(2, NOTRUMP, true, "Lebensohl relay (slow → weak)"));
    }
    if hcp <= 7 {
        return Ok(passb("Insufficient to compete"));
    }
    Ok(double("Negative double for takeout (Lebensohl context)"))
}

pub fn _overcall_over_1nt(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let hcp = e.hcp;
    let partner_acted = state.partner_bids.iter().any(|b| !b.is_pass);
    let rho_acted = state.rho_bids.iter().any(|b| !b.is_pass);
    let is_balancing = !partner_acted && !rho_acted;
    let hcp_adjustment = if is_balancing { 3 } else { 0 };

    let has_overcallable_6 = sl(e, SPADES) >= 6 || sl(e, HEARTS) >= 6 || sl(e, DIAMONDS) >= 6;
    let ntx_ok = !SW.NTX_ONCE
        || (!state.my_bids.iter().any(|b_| !b_.is_pass)
            && state.rho_bids.iter().chain(state.lho_bids.iter()).filter(|b_| !b_.is_pass).count() == 1);
    if ntx_ok && hcp >= 15 && e.voids == 0 && e.singletons == 0 && !has_overcallable_6 {
        return Ok(double(&format!("Penalty double of 1NT ({hcp} HCP, no short suit)")));
    }
    if SW.WEAK_NT_DOUBLE
        && ntx_ok
        && system.one_nt_max_hcp <= 14
        && (hcp >= 15 || (hcp == 14 && (e.is_balanced || is_balancing)))
    {
        return Ok(double(&format!("Penalty double of their weak 1NT ({hcp} HCP)")));
    }

    let ntr = state.opener_seat.map(seat_partner);
    if system.has("def.1nt.multi_landy")
        && !system.has("def.1nt.landy")
        && !state.bids.iter().any(|(s_, b_)| Some(*s_) == ntr && !b_.is_pass)
    {
        if let Some(ml) = _multi_landy_overcall(e, hcp_adjustment) {
            return Ok(ml);
        }
        return Ok(passb("Multi-Landy: no two-suiter or six-card major"));
    }

    let nt_responder = ntr;
    let nt_responder_acted = state.bids.iter().any(|(s_, b_)| Some(*s_) == nt_responder && !b_.is_pass);
    let landy_4_4 = sl(e, HEARTS) == 4 && sl(e, SPADES) == 4;
    let landy_hcp_max = if landy_4_4 { 12 } else { 14 };
    let mut landy_hcp_min = (9 - hcp_adjustment).max(0);
    if landy_4_4 && is_balancing {
        landy_hcp_min = landy_hcp_min.max(8);
    }
    let weak_nt = system.one_nt_max_hcp <= 14;
    let mut six_four = weak_nt && [HEARTS, SPADES].iter().any(|&m| sl(e, m) >= 6);
    if weak_nt && !landy_4_4 {
        landy_hcp_min = landy_hcp_min.min(8);
    }
    if SW.P_LANDY_6GOOD && _strong_club(system) {
        for m in [SPADES, HEARTS] {
            if sl(e, m) >= 6 && e.has_ace[m as usize] && sh(e, m) >= 5 {
                six_four = true;
            }
        }
    }
    let no_44 = SW.P_NT_DEF && landy_4_4 && _strong_club(system);
    if system.has("def.1nt.landy")
        && !six_four
        && !no_44
        && !(SW.LEGALIZE_STRICT && nt_responder_acted)
        && sl(e, HEARTS) >= 4
        && sl(e, SPADES) >= 4
        && landy_hcp_min <= hcp
        && hcp <= landy_hcp_max
    {
        return Ok(bid(
            2,
            CLUBS,
            true,
            &format!("Landy: both majors (4+/4+, {hcp} HCP, {})", if is_balancing { "balancing" } else { "direct" }),
        ));
    }

    let mut nat_min = if weak_nt { 8 } else { 9 };
    let mut their_target: Option<Suit> = None;
    if SW.OVC_OVER_XFER && nt_responder_acted {
        let rb = state.bids.iter().find(|(s_, b_)| Some(*s_) == nt_responder && !b_.is_pass).map(|(_, b_)| b_);
        match rb {
            Some(rb) if rb.level == 2 && rb.suit == Some(DIAMONDS) => their_target = Some(HEARTS),
            Some(rb) if rb.level == 2 && rb.suit == Some(HEARTS) => their_target = Some(SPADES),
            Some(rb) if rb.level == 2 && rb.suit == Some(CLUBS) && second_longest(e) < 5 => {
                nat_min = nat_min.max(10);
            }
            _ => {}
        }
    }
    for s in [SPADES, HEARTS, DIAMONDS] {
        if Some(s) == their_target {
            continue;
        }
        let mut lo = if SW.OVC1NT_8
            && (s == HEARTS || s == SPADES)
            && (e.has_ace.iter().any(|&a| a) || e.has_king.iter().any(|&k| k))
        {
            8
        } else {
            nat_min
        };
        if SW.OVC_OVER_XFER && nt_responder_acted && second_longest(e) < 5 {
            lo = lo.max(nat_min);
        }
        if sl(e, s) >= 6 && lo <= hcp && hcp <= 17 {
            return Ok(bid(2, s, false, &format!("Natural 2{} overcall (6+ cards)", sc(s))));
        }
    }
    if SW.P_NT_DEF5 && _strong_club(system) && system.has("def.1nt.landy") && (9..=14).contains(&hcp) {
        for s in [SPADES, HEARTS, DIAMONDS] {
            if Some(s) != their_target && sl(e, s) == 5 && sh(e, s) >= 6 && e.suit_lengths.iter().copied().max().unwrap() == 5 {
                return Ok(bid(2, s, false, &format!("Natural 2{} overcall: good five-card suit", sc(s))));
            }
        }
    }
    if SW.SHAPE_ACT && (9 - hcp_adjustment).max(0) <= hcp && hcp <= 16 {
        for s in [SPADES, HEARTS] {
            if Some(s) == their_target {
                continue;
            }
            if sl(e, s) == 5 && SHDC.iter().any(|&x| x != s && sl(e, x) >= 5) {
                return Ok(bid(2, s, false, &format!("Natural 2{} overcall: 5-card major in a two-suiter", sc(s))));
            }
        }
    }
    for s in [CLUBS, DIAMONDS, HEARTS, SPADES] {
        if sl(e, s) >= 7 && sh(e, s) >= 4 && (6..=14).contains(&hcp) {
            return Ok(bid(3, s, false, &format!("Preemptive 3{} overcall (7+ cards) over 1NT", sc(s))));
        }
    }
    Ok(passb("No suitable overcall over 1NT"))
}

fn lget(e: &HandEval, s: Option<Suit>) -> i64 {
    match s {
        Some(x) if x < 4 => e.suit_lengths[x as usize],
        _ => 0,
    }
}
fn redouble(why: &str) -> Bid {
    Bid { is_redouble: true, explanation: why.to_string(), ..Default::default() }
}
fn oattr<'a>(x: &'a Option<Bid>) -> Result<&'a Bid, String> {
    x.as_ref().ok_or_else(|| "AttributeError: NoneType".to_string())
}

pub fn _respond_to_major_competitive(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let overcall = state.rho_bids.last().ok_or("IndexError: list index out of range")?;
    let hcp = e.hcp;
    let op_suit = oattr(&state.opening_bid)?.suit;
    let other_major = if op_suit == Some(HEARTS) { SPADES } else { HEARTS };

    if overcall.is_double {
        if hcp >= 10 {
            return Ok(redouble("Redouble (10+)"));
        }
        let fit = lget(e, op_suit);
        if fit >= 4 && ((7..=9).contains(&hcp) || ((3..=6).contains(&hcp) && (e.singletons != 0 || e.voids != 0))) {
            return Ok(bid(
                3,
                op_suit.unwrap(),
                false,
                &format!("Preemptive raise over the double ({fit} trumps, {hcp} HCP)"),
            ));
        }
        if fit >= 3 && (5..=9).contains(&hcp) {
            return Ok(bid(2, op_suit.unwrap(), false, &format!("Raise over the double ({hcp} HCP)")));
        }
        return _respond_to_major(state, e, system);
    }

    if SW.M_OVR1NT_PASS && overcall.suit == Some(NOTRUMP) && overcall.level == 1 && hcp <= 7 && lget(e, op_suit) <= 2 {
        return Ok(passb("Pass their 1NT: weak, no fit"));
    }
    if overcall.suit.is_none() || overcall.suit == Some(NOTRUMP) {
        return _respond_to_major(state, e, system);
    }
    let os = overcall.suit.unwrap();

    let neg_max = _negative_double_max_level(system);
    let strong_club = _strong_club(system);
    let support_first = (SW.NEGX_SUPPORT_FIRST
        || (SW.NEGX_SUPPORT_21 && !strong_club)
        || (SW.NEGX_SUPPORT_P && strong_club && (lget(e, op_suit) >= 4 || hcp <= 9)))
        && lget(e, op_suit) >= 3
        && hcp <= 12
        && overcall.level <= 2
        && !(SW.NEGX_SUPPORT_21 && !SW.NEGX_SUPPORT_FIRST && lget(e, op_suit) == 3 && hcp >= 11);
    if hcp >= 6 && overcall.level <= neg_max && !support_first && os != NOTRUMP && Some(os) != op_suit {
        if os == CLUBS || os == DIAMONDS {
            if sl(e, other_major) >= 4 {
                return Ok(double(&format!("Negative double: 4+ {}", sc(other_major))));
            }
        } else if os == HEARTS || os == SPADES {
            if SW.NEGX_THEIR_MAJOR && other_major == os {
                if sl(e, os) >= 4 && !(SW.CUE_RAISE3 && lget(e, op_suit) >= 4 && hcp >= 10) {
                    let t = os;
                    let th = e.has_ace[t as usize] || e.has_king[t as usize] || e.has_queen[t as usize];
                    if SW.NEGX_THEIR_NT && strong_club && hcp >= 10 && sl(e, t) == 4 && th {
                        for m in [DIAMONDS, CLUBS] {
                            if sl(e, m) >= 6 && hcp <= 12 {
                                let lv = _cheapest_level_over_auction(state, m)?;
                                if lv <= 2 {
                                    return Ok(bid(lv, m, false, &format!("Free {lv}{}: six-card suit, four of their {}", sc(m), sc(t))));
                                }
                            }
                        }
                        let fives = e.suit_lengths.iter().copied().max().unwrap() >= 5;
                        if hcp >= 13 || (hcp == 12 && fives) {
                            return Ok(bid(3, NOTRUMP, false, &format!("3NT: four of their {}, {hcp} HCP", sc(t))));
                        }
                        if hcp >= 11 {
                            return Ok(bid(2, NOTRUMP, false, &format!("2NT: four of their {}, {hcp} HCP", sc(t))));
                        }
                        return Ok(bid(1, NOTRUMP, false, &format!("1NT: four of their {}, {hcp} HCP", sc(t))));
                    }
                    return Ok(passb(&format!("Pass: four+ of their {}, no negative double", sc(os))));
                }
            } else if sl(e, other_major) >= 4 {
                return Ok(double(&format!("Negative double: 4+ {}", sc(other_major))));
            }
        }
    }

    let fit = lget(e, op_suit);
    let ops = op_suit.unwrap_or(NOTRUMP);
    if fit >= 4 && overcall.level <= 2 && ((7..=9).contains(&hcp) || ((4..=6).contains(&hcp) && (e.singletons != 0 || e.voids != 0))) {
        let cand = bid(3, ops, false, &format!("Competitive jump raise (4 trumps, {hcp} HCP)"));
        if legal(state, &cand)? {
            return Ok(cand);
        }
    }
    if fit >= 3 && ((6..=9).contains(&hcp) || (support_first && fit == 3 && hcp == 10)) && overcall.level <= 2 {
        return Ok(bid(2, ops, false, "Competitive raise"));
    }
    let cue3 = SW.CUE_RAISE3 && fit == 3 && hcp >= 14 && overcall.level == 1 && sl(e, os) <= 3;
    if (fit >= 4 && hcp >= 10) || cue3 {
        if SW.CUE_RAISE && os != NOTRUMP && os != ops {
            if overcall.level <= 2 {
                let lv = _cheapest_level_over_auction(state, os)?;
                let cand = bid(lv, os, true, &format!("Cue raise: {fit} trumps, {hcp} HCP (limit raise+)"));
                if lv <= 3 && legal(state, &cand)? {
                    return Ok(cand);
                }
            } else if overcall.level == 3 {
                let cand = bid(4, ops, false, &format!("4{}: {fit} trumps over their 3-level overcall", sc(ops)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        return Ok(bid(3, ops, false, "Limit raise (competitive)"));
    }
    if sl(e, other_major) >= 5 && hcp >= 10 {
        return Ok(bid(2, other_major, true, "New suit forcing (competitive)"));
    }
    let mut mins = [DIAMONDS, CLUBS];
    if sl(e, CLUBS) > sl(e, DIAMONDS) {
        mins = [CLUBS, DIAMONDS];
    }
    for m in mins {
        if hcp >= 10 && Some(m) != overcall.suit && sl(e, m) >= 5 && (fit <= 1 || !e.is_balanced) {
            let lvl = _cheapest_level_over_auction(state, m)?;
            if lvl <= 3 {
                return Ok(bid(lvl, m, false, &format!("New suit {lvl}{} (forcing, {} cards)", sc(m), sl(e, m))));
            }
        }
    }
    if hcp >= 10 && _has_stopper(e, os) {
        return Ok(bid(2, NOTRUMP, false, "2NT, stopper, 10-12 HCP"));
    }
    Ok(passb(""))
}

pub fn _respond_to_minor_competitive(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let overcall = state.rho_bids.last().ok_or("IndexError: list index out of range")?;
    let hcp = e.hcp;
    let overcall_suit = overcall.suit;
    if overcall.is_double {
        let minor = oattr(&state.opening_bid)?.suit;
        if system.has("resp.minor.truscott_2nt") && is_cd(minor) && lget(e, minor) >= 4 && (8..=12).contains(&hcp) {
            return Ok(bid(2, NOTRUMP, true, &format!("Truscott 2NT: 4+ {} raise (8-12)", osc(minor)?)));
        }
        if hcp >= 10 {
            return Ok(redouble("Redouble: 10+ HCP"));
        }
        if SW.XDBL_MAJOR && (4..=9).contains(&hcp) {
            let short = SHDC.iter().copied().filter(|&x| Some(x) != minor || hcp >= 8).any(|x| sl(e, x) <= 1);
            let ms = if sl(e, SPADES) > sl(e, HEARTS) { [SPADES, HEARTS] } else { [HEARTS, SPADES] };
            for m in ms {
                let l_ = sl(e, m);
                if l_ >= 5 || (l_ == 4 && short && hcp >= 6 && sl(e, CLUBS).max(sl(e, DIAMONDS)) < 6) {
                    return Ok(bid(1, m, false, &format!("1{} over the double: {l_}-card major, {hcp} HCP", sc(m))));
                }
            }
        }
        if hcp >= 7 {
            for m in [HEARTS, SPADES] {
                if sl(e, m) >= 4 && sh(e, m) >= 3 && sl(e, m) >= sl(e, if m == HEARTS { SPADES } else { HEARTS }) {
                    return Ok(bid(1, m, false, &format!("1{} over the double: natural, {hcp} HCP", sc(m))));
                }
            }
            if minor == Some(CLUBS) && sl(e, DIAMONDS) >= 5 {
                return Ok(bid(1, DIAMONDS, false, "1D over the double: natural"));
            }
            if lget(e, minor) >= 5 {
                return Ok(bid(2, minor.unwrap(), false, &format!("2{}: raise over the double ({hcp} HCP)", osc(minor)?)));
            }
        }
        return Ok(passb("Weak, nothing to show over the double"));
    }
    let Some(os) = overcall_suit else { return _respond_to_minor(state, e, system) };

    let neg_max = _negative_double_max_level(system);
    let mut can_neg_dbl = false;
    if overcall.level <= neg_max && hcp >= 6 {
        if os == HEARTS {
            can_neg_dbl = sl(e, SPADES) >= 4;
        } else if os == SPADES {
            can_neg_dbl = sl(e, HEARTS) >= 4;
        } else if os == CLUBS || os == DIAMONDS {
            can_neg_dbl = sl(e, HEARTS) >= 4 && sl(e, SPADES) >= 4;
        }
    }
    if overcall.level <= neg_max && hcp >= 6 {
        let mut long_major: Option<Suit> = None;
        if os == HEARTS && sl(e, SPADES) >= 5 {
            long_major = Some(SPADES);
        } else if os == SPADES && sl(e, HEARTS) >= 5 {
            long_major = Some(HEARTS);
        } else if os == CLUBS || os == DIAMONDS {
            for m in [SPADES, HEARTS] {
                if sl(e, m) >= 5 {
                    long_major = Some(m);
                    break;
                }
            }
        }
        if let Some(lm) = long_major {
            let last_lvl = if state.last_level != 0 { state.last_level } else { 1 };
            let lvl = if bid_rank(lm)? > bid_rank(os)? { last_lvl } else { last_lvl + 1 };
            let (hl, hh) = (sl(e, HEARTS), sh(e, HEARTS));
            let free_2h = SW.FREE_2H_21
                && !_strong_club(system)
                && ((hl == 5 && hcp >= 10 && hh >= 4) || (hl == 6 && hcp >= 9) || (hl >= 7 && hcp >= 8));
            if SW.NEGX_1S_HEARTS && os == SPADES && overcall.level == 1 && lm == HEARTS && lvl == 2 && !free_2h {
                return Ok(double("Negative double: 5+ hearts over their 1S"));
            }
            let cand = bid(lvl, lm, false, &format!("{lvl}{} natural ({}+), not a neg double", sc(lm), sl(e, lm)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if can_neg_dbl {
        return Ok(double(&format!("Negative double (Sputnik ≤{neg_max})")));
    }

    let minor_op = oattr(&state.opening_bid)?.suit;
    if is_cd(minor_op) && lget(e, minor_op) >= 4 {
        let mo = minor_op.unwrap();
        let target_level = 2.max(if bid_rank(mo)? <= bid_rank(os)? { overcall.level + 1 } else { overcall.level });
        if (6..=9).contains(&hcp) && target_level <= 3 {
            return Ok(bid(
                target_level,
                mo,
                false,
                &format!("Competitive raise of partner's {} ({hcp} HCP, 4+ support)", sc(mo)),
            ));
        }
        if (10..=12).contains(&hcp) && target_level + 1 <= 4 {
            return Ok(bid(
                target_level + 1,
                mo,
                false,
                &format!("Limit-raise jump in partner's {} ({hcp} HCP, 4+ support)", sc(mo)),
            ));
        }
    }

    let nfb = system.has("comp.negative_free_bids");
    for m in [HEARTS, SPADES] {
        if m != os && sl(e, m) >= 5 {
            let level = match state.last_suit_bid {
                None => state.last_level,
                Some(ls) if bid_rank(m)? > bid_rank(ls)? => state.last_level,
                _ => state.last_level + 1,
            };
            if level <= 1 && (hcp >= 6 || !SW.LEGALIZE_STRICT) {
                return Ok(bid(level, m, false, "1-level new-suit overcall response (forcing)"));
            }
            if sl(e, m) >= 6 && hcp >= 13 {
                return Ok(bid(4, m, false, &format!("4{}: 6+ {}, game values, no need to cuebid", sc(m), sc(m))));
            }
            if sl(e, m) >= 5 && hcp >= 13 && level <= overcall.level {
                return Ok(bid(
                    level,
                    m,
                    false,
                    &format!("Forcing {level}{}: 5+ with game values (preferred over cuebid)", sc(m)),
                ));
            }
            if nfb {
                if (8..=10).contains(&hcp) {
                    return Ok(bid(level, m, true, "Negative free bid (8-10, 5+ in suit, NON-forcing)"));
                }
                if hcp >= 13 {
                    return Ok(bid(overcall.level + 1, os, true, "Cuebid: game-forcing values (NFB system)"));
                }
            } else if hcp >= 10 && level <= 3 {
                return Ok(bid(level, m, false, &format!("Forcing {level}{} in unbid major", sc(m))));
            }
        }
    }
    if hcp >= 11 {
        for m in [CLUBS, DIAMONDS] {
            if Some(m) == minor_op || m == os || sl(e, m) < 5 {
                continue;
            }
            let lvl = _cheapest_level_over_auction(state, m)?;
            if lvl <= 2 {
                let cand = bid(lvl, m, false, &format!("Forcing {lvl}{}: 5+ {}, {hcp} HCP", sc(m), sc(m)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    if hcp >= 13 && _has_stopper(e, os) {
        let cand = bid(3, NOTRUMP, false, "3NT: 13+, stopper in their suit");
        if legal(state, &cand)? {
            return Ok(cand);
        }
    }
    if hcp >= 10 && _has_stopper(e, os) {
        return Ok(bid(2, NOTRUMP, false, "2NT, 10-12, stopper in opp's suit"));
    }
    if SW.OVR1NT_RUN6
        && overcall.level == 1
        && os == NOTRUMP
        && (3..=9).contains(&hcp)
        && e.suit_lengths.iter().copied().min().unwrap() <= 1
        && !state.my_bids.iter().any(|b_| !b_.is_pass)
    {
        for m in SHDC {
            if sl(e, m) >= 6 {
                let cand = bid(2, m, false, &format!("2{}: six-card suit over their 1NT, to play", sc(m)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    Ok(passb("Nothing to add over the overcall"))
}

pub fn _respond_to_precision_1c_competitive(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let hcp = e.hcp;
    let ovc0 = state.rho_bids.last();
    if SW.P1C_X_RESP && (5..=7).contains(&hcp) {
        if let Some(o) = ovc0 {
            if !o.is_double
                && o.suit.is_some()
                && o.suit != Some(NOTRUMP)
                && o.level == 1
                && lget(e, o.suit) <= 3
                && e.suit_lengths.iter().copied().max().unwrap() <= 5
                && [HEARTS, SPADES].iter().all(|&m| sl(e, m) <= 4)
            {
                return Ok(double(&format!("Precision 1C-(1{}): X, 5-7 HCP", sc(o.suit.unwrap()))));
            }
        }
    }
    if SW.P1C_X_RESP2 && (5..=7).contains(&hcp) {
        if let Some(o) = ovc0 {
            if !o.is_double
                && o.suit.is_some()
                && o.suit != Some(NOTRUMP)
                && o.level == 2
                && lget(e, o.suit) <= 1
                && [HEARTS, SPADES].iter().all(|&m| sl(e, m) <= 5)
            {
                return Ok(double(&format!("Precision 1C-(2{}): X, 5-7 HCP, short in theirs", sc(o.suit.unwrap()))));
            }
        }
    }
    if hcp <= 7 {
        return Ok(passb("Precision 1C-(intervention): 0-7 HCP, pass"));
    }
    let overcall = state.rho_bids.last().ok_or("IndexError: list index out of range")?;
    if overcall.is_double || overcall.suit.is_none() {
        return _respond_to_precision_1c(state, e);
    }
    let os = overcall.suit.unwrap();
    let ol = overcall.level;
    if e.is_balanced && _has_stopper(e, os) {
        if hcp >= 12 {
            return Ok(bid(
                3,
                NOTRUMP,
                true,
                &format!("Precision 1C-({ol}{}): 12+ HCP balanced with {} stopper, positive to game", sc(os), sc(os)),
            ));
        }
        if SW.P1C_INT_1NT && ol == 1 {
            return Ok(bid(
                1,
                NOTRUMP,
                true,
                &format!("Precision 1C-(1{}): 8-11 HCP balanced with {} stopper, positive", sc(os), sc(os)),
            ));
        }
        return Ok(bid(
            2,
            NOTRUMP,
            true,
            &format!("Precision 1C-({ol}{}): 8-11 HCP balanced with {} stopper, positive (invite)", sc(os), sc(os)),
        ));
    }
    for ns in [HEARTS, SPADES, DIAMONDS, CLUBS] {
        if ns == os {
            continue;
        }
        if sl(e, ns) < 5 {
            continue;
        }
        if SW.P1C_X_RESP && (ns == CLUBS || ns == DIAMONDS) && ol == 1 && hcp <= 10 && sl(e, ns) == 5 && sh(e, ns) < 5 {
            continue;
        }
        if SW.P1C_X_RESP2 && ol == 2 && hcp <= 10 && sl(e, ns) == 5 && sh(e, ns) <= 2 {
            continue;
        }
        let level = match state.last_suit_bid {
            None => state.last_level,
            Some(ls) if bid_rank(ns)? > bid_rank(ls)? => state.last_level,
            _ => state.last_level + 1,
        };
        if (1..=4).contains(&level) {
            return Ok(bid(
                level,
                ns,
                true,
                &format!("Precision 1C-({ol}{}): 8+ HCP, 5+ {}, positive (game-forcing)", sc(os), sc(ns)),
            ));
        }
    }
    let neg_max = _negative_double_max_level(system);
    if ol <= neg_max {
        return Ok(double(&format!(
            "Precision 1C-({ol}{}): negative X, 8+ HCP, no clear positive bid (Sputnik ≤{neg_max})",
            sc(os)
        )));
    }
    Ok(passb(&format!("Precision 1C-({ol}{}): 8+ HCP but no legal positive call below Sputnik cap", sc(os))))
}

pub fn _safe_forced_bid(state: &AuctionState, eval_: &HandEval, system: &BiddingSystem) -> R {
    let e = eval_;
    let pl = state.partner_bids.last().ok_or("IndexError: list index out of range")?;
    let last_level = if state.last_level != 0 { state.last_level } else { 1 };
    let last_suit = state.last_suit_bid;
    let me = state.seat;

    let cheapest = |target: Suit| -> Result<i64, String> {
        match last_suit {
            None => Ok(1),
            Some(ls) => Ok(if bid_rank(target)? > bid_rank(ls)? { last_level } else { last_level + 1 }),
        }
    };

    let strict = SW.CUE_AGREED_STRICT;
    let mut my_suits: Vec<Suit> = Vec::new();
    for b in &state.my_bids {
        if !b.is_pass && b.suit.is_some() && b.suit != Some(NOTRUMP) && !(strict && b.alert) {
            let s = b.suit.unwrap();
            if !my_suits.contains(&s) {
                my_suits.push(s);
            }
        }
    }
    let pb_head = &state.partner_bids[..state.partner_bids.len() - 1];
    let mut agreed: Vec<Suit> = Vec::new();
    for b in pb_head {
        if !b.is_pass && b.suit.is_some_and(|s| my_suits.contains(&s)) && !(strict && b.alert) {
            agreed.push(b.suit.unwrap());
        }
    }
    if strict && !agreed.is_empty() {
        let t0 = *agreed.last().unwrap();
        let top = state
            .my_bids
            .iter()
            .chain(pb_head.iter())
            .filter(|b| !b.is_pass && b.suit == Some(t0))
            .map(|b| b.level)
            .max()
            .unwrap_or(0);
        if !(t0 == HEARTS || t0 == SPADES) || top < 3 || pl.level < 3 {
            agreed.clear();
        }
    }
    let pl_real = pl.suit.is_some() && pl.suit != Some(NOTRUMP);
    if !agreed.is_empty()
        && pl_real
        && !my_suits.contains(&pl.suit.unwrap())
        && pl.suit != agreed.last().copied()
        && !state.opp_overcalled
    {
        let t = *agreed.last().unwrap();
        let ps = pl.suit.unwrap();
        let game = if t == HEARTS || t == SPADES { 4 } else { 5 };
        let mut xs: Vec<Suit> = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|&x| x != t && e.has_ace[x as usize]).collect();
        let mut keyed: Vec<(i64, i64, Suit)> = Vec::new();
        for &x in &xs {
            keyed.push((cheapest(x)?, bid_rank(x)?, x));
        }
        keyed.sort();
        xs = keyed.iter().map(|k| k.2).collect();
        for x in xs {
            let lvl = cheapest(x)?;
            if lvl < game || (lvl == game && bid_rank(x)? < bid_rank(t)?) {
                let cand = bid(
                    lvl,
                    x,
                    false,
                    &format!("Sanity: partner's {} is a cue-bid; cue my ace of {} back", sc(ps), sc(x)),
                );
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
        for lvl in [game, cheapest(t)?] {
            let cand = bid(lvl, t, false, &format!("Sanity: partner's {} is a cue-bid; back to the agreed {}", sc(ps), sc(t)));
            if lvl <= 5 && legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }

    let by_me = &state.suit_bid_by_me;
    let by_partner = &state.suit_bid_by_partner;
    let opening = state.opening_bid.as_ref();
    let i_opened = opening.is_some() && state.opener_seat == Some(me);
    if SW.FORCED_NT_FIRST && pl_real {
        let ps = pl.suit.unwrap();
        let n = lget(e, pl.suit);
        if (n == 3 || (n == 4 && (ps == CLUBS || ps == DIAMONDS) && cheapest(ps)? >= 4))
            && !pb_head.iter().any(|b| b.suit == pl.suit)
            && !by_me.contains(&ps)
            && e.voids == 0
            && !(i_opened && opening.unwrap().suit == Some(NOTRUMP))
            && !by_me.iter().any(|&x| (x == HEARTS || x == SPADES) && sl(e, x) >= 6)
            && SHDC.iter().all(|&x| sl(e, x) >= 2 || by_partner.contains(&x))
            && !(i_opened && opening.unwrap().level >= 2 && !(opening.unwrap().level == 2 && opening.unwrap().suit == Some(CLUBS)))
        {
            for lvl in [1, 2, 3] {
                let cand = bid(lvl, NOTRUMP, false, &format!("{lvl}NT: notrump hand, partner's new {} not raised", sc(ps)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
    }
    if SW.FORCED_NT_FIRST
        && pl_real
        && lget(e, pl.suit) == 2
        && pb_head.iter().filter(|b| !b.is_pass && b.suit == pl.suit).count() >= 1
        && !pl.alert
    {
        let ps = pl.suit.unwrap();
        let lvl = cheapest(ps)?;
        if lvl <= if ps == HEARTS || ps == SPADES { 4 } else { 3 } {
            let cand = bid(lvl, ps, false, &format!("Sanity: two-card support for partner's rebid {}", sc(ps)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    if SW.FORCING_FIXES && pl.level == 3 && pl.suit == Some(CLUBS) && !pl.alert {
        let mut ours: Vec<Suit> = by_me.clone();
        ours.extend(by_partner.iter().copied());
        if SHDC.iter().copied().filter(|x| !ours.contains(x)).all(|x| _has_stopper(e, x)) {
            let cand = bid(3, NOTRUMP, false, &format!("3NT over partner's forcing 3{}: unbid suits stopped", osc(pl.suit)?));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }

    if pl_real && lget(e, pl.suit) >= 3 {
        let ps = pl.suit.unwrap();
        let lvl = cheapest(ps)?;
        if SW.FORCED_CUE && lvl == 4 && (ps == HEARTS || ps == SPADES) && !_partnership_has_reached_game(state) {
            for x in [CLUBS, DIAMONDS, HEARTS] {
                if bid_rank(x)? < bid_rank(ps)? && !by_partner.contains(&x) && (e.has_ace[x as usize] || e.has_king[x as usize]) {
                    let cand = bid(4, x, true, &format!("Cuebid 4{}: control, fit for partner's {}", sc(x), sc(ps)));
                    if legal(state, &cand)? {
                        return Ok(Some(cand));
                    }
                    break;
                }
            }
        }
        let nt3 = || state.bids.iter().any(|(_, b_)| b_.suit == Some(NOTRUMP) && b_.level >= 3);
        if SW.M3_REBID_MAJ
            && _strong_club(system)
            && lvl == 4
            && pl.level == 3
            && (ps == CLUBS || ps == DIAMONDS)
            && !_bid_minor_naturally(state, ps)
            && !_partnership_has_reached_game(state)
            && !nt3()
        {
            let op_ = opening;
            let mj: Vec<Suit> = [SPADES, HEARTS]
                .into_iter()
                .filter(|&m| {
                    by_me.contains(&m)
                        && sl(e, m) >= 5
                        && state.opener_seat == Some(me)
                        && op_.is_some_and(|o| _is_call(o, 1, m))
                })
                .collect();
            if !mj.is_empty() {
                let m = mj[0];
                let cand = bid(3, m, false, &format!("3{}: rebid my {}-card major over partner's new 3{}", sc(m), sl(e, m), sc(ps)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
        if SW.MINOR_PROBE
            && _strong_club(system)
            && lvl == 4
            && pl.level == 3
            && (ps == CLUBS || ps == DIAMONDS)
            && (!SW.MINOR_PROBE_RAISE || (_bid_minor_naturally(state, ps) && _uncontested(state)))
            && !nt3()
        {
            for m in [HEARTS, SPADES] {
                let cand = bid(3, m, false, &format!("3{}: probe for 3NT over partner's 3{}", sc(m), sc(ps)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
        if lvl <= 4 {
            let cand = bid(lvl, ps, false, "Sanity: raise partner's suit");
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }

    let own_major5 = [HEARTS, SPADES].iter().any(|&m| sl(e, m) >= 5 && by_me.contains(&m));
    let mut nt_ok = e.singletons == 0 && e.voids == 0;
    if SW.GF_3NT && !nt_ok && e.voids == 0 && e.singletons == 1 && !by_partner.is_empty() {
        let single = SHDC.iter().copied().find(|&x| sl(e, x) == 1).ok_or("StopIteration")?;
        nt_ok = by_partner.contains(&single)
            && SHDC.iter().copied().filter(|x| !by_partner.contains(x)).all(|x| _has_stopper(e, x) || sl(e, x) >= 5);
    }
    if nt_ok && e.hcp >= 9 && last_level >= 2 && !own_major5 {
        let cand = bid(3, NOTRUMP, false, "Sanity: 3NT with values");
        if legal(state, &cand)? && last_level <= 3 {
            return Ok(Some(cand));
        }
    }

    for s in SHDC {
        if sl(e, s) >= 5 {
            let lvl = cheapest(s)?;
            if lvl <= 4 {
                let cand = bid(lvl, s, false, &format!("Sanity: rebid {}", sc(s)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
    }

    if e.is_balanced || e.is_semi_balanced {
        let mut target_level = 2.max(last_level);
        if last_suit == Some(NOTRUMP) && target_level == last_level {
            target_level += 1;
        }
        if target_level <= 3 {
            let cand = bid(target_level, NOTRUMP, false, "Sanity: balanced NT");
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }

    let cand = bid(3, NOTRUMP, false, "Sanity: last-resort 3NT");
    if legal(state, &cand)? {
        return Ok(Some(cand));
    }
    Ok(None)
}

fn dist_is(e: &HandEval, d: [i64; 4]) -> bool {
    e.distribution == d
}

pub fn _open_sayc(e: &HandEval, system: &BiddingSystem, state: Option<&AuctionState>) -> Result<Bid, String> {
    let mut hcp = e.hcp;
    let (nt_min, nt_max) = (system.one_nt_min_hcp, system.one_nt_max_hcp);
    let (two_nt_min, two_nt_max) = (system.two_nt_min_hcp, system.two_nt_max_hcp);
    let strong_min = system.strong_open_min_hcp;
    let bal = e.is_balanced || e.is_semi_balanced;

    let mut is_strong_unbal = hcp >= strong_min - 2 && e.controls >= 5 && e.quick_tricks >= 5.0 && !bal;
    if let Some(s2) = _strong_two_open(e, Some(system)) {
        return Ok(s2);
    }
    if SW.ACOL_S2_LIMITS && hcp == strong_min - 1 && strong_min >= 23 && system.strong_two_majors && !bal {
        is_strong_unbal = true;
    }
    if hcp >= strong_min || is_strong_unbal {
        if _benjamin(Some(system)) {
            return Ok(_benj_open(e));
        }
        return Ok(bid(2, CLUBS, true, &format!("Strong, artificial, GF unless 2C-2D-2NT ({strong_min}+ HCP)")));
    }

    let five_card_nt_ok = (system.one_nt_allow_five_card_heart
        && sl(e, HEARTS) == 5
        && dist_is(e, [5, 3, 3, 2])
        && _nt_five_major_quality_ok(Some(system), e, HEARTS))
        || (system.one_nt_allow_five_card_spade
            && sl(e, SPADES) == 5
            && dist_is(e, [5, 3, 3, 2])
            && _nt_five_major_quality_ok(Some(system), e, SPADES));
    let six_card_minor_nt_ok = system.one_nt_allow_six_card_minor
        && (sl(e, CLUBS) == 6 || sl(e, DIAMONDS) == 6)
        && (dist_is(e, [6, 3, 2, 2]) || dist_is(e, [6, 2, 2, 3]))
        && sl(e, HEARTS) < 4
        && sl(e, SPADES) < 4;
    let mut nt_hcp = hcp;
    if dist_is(e, [5, 3, 3, 2]) && hcp == nt_min - 1 && nt_min >= 14 && sl(e, CLUBS).max(sl(e, DIAMONDS)) == 5 {
        nt_hcp = hcp + 1;
    }
    if bal || five_card_nt_ok || six_card_minor_nt_ok {
        let hcp_real = hcp;
        hcp = nt_hcp;
        let weak5_block = [HEARTS, SPADES].iter().any(|&m| sl(e, m) == 5 && !_nt_five_major_quality_ok(Some(system), e, m));
        if nt_min <= hcp && hcp <= nt_max && !weak5_block {
            let mut tag = "balanced";
            if five_card_nt_ok {
                tag = "5-3-3-2 with 5-card major";
            } else if six_card_minor_nt_ok {
                tag = "with 6-card minor";
            }
            return Ok(bid(1, NOTRUMP, false, &format!("{nt_min}-{nt_max} {tag}")));
        }
        if two_nt_min <= hcp && hcp <= two_nt_max {
            return Ok(bid(2, NOTRUMP, false, &format!("{two_nt_min}-{two_nt_max} balanced")));
        }
        if (25..=27).contains(&hcp) {
            return Ok(bid(3, NOTRUMP, false, "25-27 balanced"));
        }
        hcp = hcp_real;
    }

    let is_fourth_seat = state.is_some_and(|s| s.bids.len() == 3 && s.bids.iter().all(|(_, b)| b.is_pass));
    let pearson_ok = is_fourth_seat && hcp >= 10 && hcp + sl(e, SPADES) >= 15;

    let mut oh = hcp;
    if SW.SHORT_HONOUR_OPEN && hcp <= 12 && SHDC.iter().any(|&s| sl(e, s) == 1 && (1..=3).contains(&sh(e, s))) {
        oh = hcp - 1;
    }
    let mut lens_sorted = e.suit_lengths.to_vec();
    lens_sorted.sort_by(|a, b| b.cmp(a));
    if oh < 12 && !_has_preempt(e) {
        let rule_of_20 = oh + lens_sorted[0] + lens_sorted[1];
        if rule_of_20 < 20 && !pearson_ok {
            if let Some(g) = _gambling_3nt_open(e, system) {
                return Ok(g);
            }
            return Ok(passb("Insufficient values"));
        }
    }
    if let Some(g) = _gambling_3nt_open(e, system) {
        return Ok(g);
    }
    if let Some(p) = _preempt_bid(e, state, Some(system)) {
        return Ok(p);
    }
    if hcp < 10 {
        return Ok(passb(""));
    }
    if oh < 12 {
        let rule_of_20 = oh + lens_sorted[0] + lens_sorted[1];
        if rule_of_20 < 20 && !pearson_ok {
            return Ok(passb(""));
        }
    }

    let maj_min = system.one_major_card_min;
    let mut longest_minor = sl(e, CLUBS).max(sl(e, DIAMONDS));
    let acol_long_minor = SW.ACOL_LONG_MINOR && maj_min <= 4 && longest_minor == 5 && sl(e, SPADES).max(sl(e, HEARTS)) == 4;
    if longest_minor < 6 && !acol_long_minor {
        longest_minor = 0;
    }
    if SW.ACOL_4441 && maj_min <= 4 && dist_is(e, [4, 4, 4, 1]) {
        let short = SHDC.iter().copied().find(|&s| sl(e, s) == 1).ok_or("StopIteration")?;
        let first = match short {
            SPADES => CLUBS,
            HEARTS => DIAMONDS,
            CLUBS => HEARTS,
            _ => CLUBS,
        };
        return Ok(bid(1, first, false, &format!("Acol 4-4-4-1, singleton {}: 1{}", sc(short), sc(first))));
    }
    if sl(e, SPADES) >= maj_min && sl(e, SPADES) >= sl(e, HEARTS) && sl(e, SPADES) >= longest_minor {
        return Ok(bid(1, SPADES, false, &format!("{maj_min}+ spades")));
    }
    if sl(e, HEARTS) >= maj_min && sl(e, HEARTS) >= longest_minor {
        return Ok(bid(1, HEARTS, false, &format!("{maj_min}+ hearts")));
    }

    if system.has("open.major.five_cards_seats_1_2")
        && state.is_some_and(|s| s.bids.len() >= 2 && s.bids.iter().all(|(_, b)| b.is_pass))
        && e.suit_lengths.iter().copied().max().unwrap() <= 4
    {
        for m in [HEARTS, SPADES] {
            if sl(e, m) == 4 && e.has_king[m as usize] && (e.has_ace[m as usize] || e.has_queen[m as usize]) {
                return Ok(bid(1, m, false, &format!("Third/fourth seat: strong four-card {}", sc(m))));
            }
        }
    }

    let cl = sl(e, CLUBS);
    let di = sl(e, DIAMONDS);
    if di > cl {
        return Ok(bid(1, DIAMONDS, false, "Better minor"));
    }
    if cl > di {
        return Ok(bid(1, CLUBS, false, "Better minor"));
    }
    if cl >= 4 {
        return Ok(bid(1, DIAMONDS, false, "4-4 minors → 1D"));
    }
    Ok(bid(1, CLUBS, false, "3-3 minors → 1C"))
}

pub fn _open_precision(e: &HandEval, system: &BiddingSystem, state: Option<&AuctionState>) -> Result<Bid, String> {
    let hcp = e.hcp;
    let strong_min = system.strong_open_min_hcp;
    let (nt_min, nt_max) = (system.one_nt_min_hcp, system.one_nt_max_hcp);
    let (two_nt_min, two_nt_max) = (system.two_nt_min_hcp, system.two_nt_max_hcp);
    let two_c_min = system.precision_two_clubs_min_hcp;
    let two_c_max = system.precision_two_clubs_max_hcp;
    let one_d_max = system.one_diamond_max_hcp;
    let max_len = e.suit_lengths.iter().copied().max().unwrap();
    let bal = e.is_balanced || e.is_semi_balanced;
    let nt_pts = hcp + if SW.PREC_NT_LEN && max_len == 5 { 1 } else { 0 };

    if system.has("open.4nt.solid_minor") {
        for minor in [CLUBS, DIAMONDS] {
            if sl(e, minor) >= 8 && sh(e, minor) >= 9 && (15..=22).contains(&hcp) && sl(e, SPADES) <= 3 && sl(e, HEARTS) <= 3 {
                return Ok(bid(4, NOTRUMP, true, &format!("Solid-minor 4NT: 8+ solid {}, {hcp} HCP", sc(minor))));
            }
        }
    }

    let lp: i64 = e.suit_lengths.iter().map(|&x| (x - 4).max(0)).sum();
    if SW.PREC_OPEN_SHAPE && 14 <= hcp && hcp < strong_min && hcp + lp >= 18 && !e.is_balanced {
        return Ok(bid(1, CLUBS, true, &format!("Precision 1C: {hcp} HCP + {lp} length points")));
    }
    if hcp >= strong_min {
        let l = &e.suit_lengths;
        if SW.PREC_2NT_OPEN
            && two_nt_min <= hcp
            && hcp <= two_nt_max
            && l.iter().copied().min().unwrap() >= 2
            && max_len <= 6
            && sl(e, HEARTS) <= 4
            && sl(e, SPADES) <= 4
            && l.iter().filter(|&&x| x == 2).count() <= 2
            && !SHDC.iter().any(|&x| sl(e, x) == 2 && e.has_queen[x as usize] && !e.has_ace[x as usize] && !e.has_king[x as usize])
        {
            return Ok(bid(2, NOTRUMP, false, &format!("2NT: {hcp} HCP balanced ({two_nt_min}-{two_nt_max})")));
        }
        if e.is_balanced && nt_min <= nt_pts && nt_pts <= nt_max {
        } else {
            return Ok(bid(1, CLUBS, true, &format!("Precision: {strong_min}+ HCP, any shape")));
        }
    }

    if hcp < two_c_min {
        if let Some(g) = _gambling_3nt_open(e, system) {
            return Ok(g);
        }
        if let Some(p) = _preempt_bid(e, state, Some(system)) {
            return Ok(p);
        }
        if hcp < 10 {
            return Ok(passb(""));
        }
    }

    if let Some(g) = _gambling_3nt_open(e, system) {
        return Ok(g);
    }

    let mut sorted_desc = e.suit_lengths.to_vec();
    sorted_desc.sort_by(|a, b| b.cmp(a));
    let weak_six_minor_ok = system.one_nt_allow_six_card_minor
        && sorted_desc == [6, 3, 2, 2]
        && [CLUBS, DIAMONDS].iter().any(|&m| sl(e, m) == 6 && sh(e, m) < 7);
    let five_card_major_nt_ok = (system.one_nt_allow_five_card_heart
        && sl(e, HEARTS) == 5
        && dist_is(e, [5, 3, 3, 2])
        && _nt_five_major_quality_ok(Some(system), e, HEARTS))
        || (system.one_nt_allow_five_card_spade
            && sl(e, SPADES) == 5
            && dist_is(e, [5, 3, 3, 2])
            && _nt_five_major_quality_ok(Some(system), e, SPADES));
    let strong_5m = (SW.PREC_NT_5M_Q && [HEARTS, SPADES].iter().any(|&m| sl(e, m) == 5 && sh(e, m) >= 5))
        || (SW.PREC_NT_5M_7 && [HEARTS, SPADES].iter().any(|&m| sl(e, m) == 5 && sh(e, m) >= 7));
    if nt_min <= nt_pts
        && nt_pts <= nt_max
        && !strong_5m
        && ![HEARTS, SPADES].iter().any(|&m| sl(e, m) == 5 && !_nt_five_major_quality_ok(Some(system), e, m))
        && (bal || weak_six_minor_ok || five_card_major_nt_ok)
    {
        let shape_tag = if five_card_major_nt_ok {
            "with 5-card major (5-3-3-2)"
        } else if weak_six_minor_ok {
            "(incl. weak 6-minor)"
        } else {
            "balanced"
        };
        return Ok(bid(1, NOTRUMP, true, &format!("Precision: {nt_min}-{nt_max} {shape_tag}")));
    }

    if two_nt_min <= hcp && hcp <= two_nt_max && bal {
        return Ok(bid(2, NOTRUMP, false, &format!("{two_nt_min}-{two_nt_max} balanced")));
    }

    if system.has("open.4minor.south_african_texas") && (6..=12).contains(&hcp) {
        for major in [SPADES, HEARTS] {
            if sl(e, major) >= 8 && sh(e, major) >= 5 {
                let transfer = if major == HEARTS { CLUBS } else { DIAMONDS };
                return Ok(bid(4, transfer, true, &format!("NAMYATS 4{}: 8+ {}, {hcp} HCP", sc(transfer), sc(major))));
            }
        }
    }

    let rule_of_20 = hcp + sorted_desc[0] + sorted_desc[1];
    let mut open_one_major_ok = (hcp >= 12) || (hcp >= 10 && rule_of_20 >= 20);
    let light5332 = SW.PREC_OPEN_11_5332
        && hcp == 11
        && dist_is(e, [5, 3, 3, 2])
        && (sl(e, SPADES).max(sl(e, HEARTS)) == 5 || e.controls >= 4);
    open_one_major_ok = open_one_major_ok || light5332;
    let passes = state.is_some_and(|s| !s.bids.is_empty() && s.bids.iter().all(|(_, b)| b.is_pass));
    if SW.LIGHT_OPEN && passes && state.unwrap().bids.len() == 2 && hcp >= 10 {
        open_one_major_ok = open_one_major_ok || [SPADES, HEARTS].iter().any(|&m| sl(e, m) >= 5 && sh(e, m) >= 3);
    }
    if SW.LIGHT_OPEN && passes && state.unwrap().bids.len() == 3 && hcp >= 10 {
        open_one_major_ok = open_one_major_ok || (hcp + sl(e, SPADES) >= 15);
    }
    if SW.PREC_OPEN_SHAPE && sl(e, CLUBS) >= 6 && sl(e, CLUBS) > sl(e, HEARTS).max(sl(e, SPADES)) && 10 <= hcp && hcp <= two_c_max {
        return Ok(bid(2, CLUBS, true, &format!("Precision 2C: 6+ clubs, {hcp} HCP")));
    }
    if open_one_major_ok && sl(e, SPADES) >= 5 && sl(e, SPADES) >= sl(e, HEARTS) {
        return Ok(bid(1, SPADES, true, &format!("Precision 1S: {hcp} HCP, Rule of 20 = {rule_of_20}")));
    }
    if open_one_major_ok && sl(e, HEARTS) >= 5 {
        return Ok(bid(1, HEARTS, true, &format!("Precision: {two_c_min}-{nt_max} HCP, 5+ hearts")));
    }

    if system.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter"))
        && two_c_min <= hcp
        && hcp <= two_c_max
        && sl(e, DIAMONDS) <= 1
        && sl(e, HEARTS) + sl(e, SPADES) >= 7
        && sl(e, HEARTS) >= 3
        && sl(e, SPADES) >= 3
    {
        return Ok(bid(
            2,
            DIAMONDS,
            true,
            &format!("Precision 2♦ three-suiter: {hcp} HCP, majors {}-{}, short diamond", sl(e, SPADES), sl(e, HEARTS)),
        ));
    }

    if sl(e, CLUBS) >= 6 && two_c_min <= hcp && hcp <= two_c_max {
        return Ok(bid(2, CLUBS, true, &format!("Precision: {two_c_min}-{two_c_max}, 6+ clubs")));
    }

    if hcp <= one_d_max && (sl(e, DIAMONDS) >= 2 || !bal) {
        let rule_of_20 = hcp + sorted_desc[0] + sorted_desc[1];
        if hcp >= 12 || (hcp >= 10 && rule_of_20 >= 20) {
            return Ok(bid(1, DIAMONDS, true, &format!("Precision 1D: {hcp} HCP, Rule of 20 = {rule_of_20}")));
        }
        if light5332 {
            return Ok(bid(1, DIAMONDS, true, &format!("Precision 1D: 11 HCP 5-3-3-2, {} controls", e.controls)));
        }
    }
    Ok(passb(""))
}

fn vo(b: Option<Bid>) -> Val {
    b.map_or(Val::None, Val::Bid)
}
fn vor(b: R) -> Result<Val, String> {
    b.map(vo)
}
fn vbb(b: Result<Bid, String>) -> Result<Val, String> {
    b.map(Val::Bid)
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._benj_2d_answer", |c: &Ctx| vbb(_benj_2d_answer(&c.state, &c.e))),
    ("native_bidder._strong_2c_second", |c: &Ctx| vor(_strong_2c_second(&c.state, &c.e, &c.system, false))),
    ("native_bidder._partner_min_hcp", |c: &Ctx| _partner_min_hcp(&c.state, Some(&c.system)).map(Val::Int)),
    ("native_bidder._reopen_1nt_advance", |c: &Ctx| vor(_reopen_1nt_advance(&c.state, &c.e))),
    ("native_bidder._minor_probe_answer", |c: &Ctx| vor(_minor_probe_answer(&c.state, &c.e, &c.system))),
    ("native_bidder._minor_probe_follow", |c: &Ctx| vor(_minor_probe_follow(&c.state, &c.e, &c.system))),
    ("native_bidder._minor_3m_opener_signoff", |c: &Ctx| vor(_minor_3m_opener_signoff(&c.state, &c.e, Some(&c.system)))),
    ("native_bidder._minor_3m_resp_cont", |c: &Ctx| vor(_minor_3m_resp_cont(&c.state, &c.e, Some(&c.system)))),
    ("native_bidder._strong_two_auction", |c: &Ctx| vor(_strong_two_auction(&c.state, &c.e, &c.system))),
    ("native_bidder._overcall_over_strong_two", |c: &Ctx| vbb(_overcall_over_strong_two(&c.state, &c.e, &c.system))),
    ("native_bidder._overcall_over_1nt", |c: &Ctx| vbb(_overcall_over_1nt(&c.state, &c.e, &c.system))),
    ("native_bidder._respond_to_1nt_competitive_rules", |c: &Ctx| {
        vbb(_respond_to_1nt_competitive_rules(&c.state, &c.e, &c.system))
    }),
    ("native_bidder._respond_to_major_competitive", |c: &Ctx| vbb(_respond_to_major_competitive(&c.state, &c.e, &c.system))),
    ("native_bidder._respond_to_minor_competitive", |c: &Ctx| vbb(_respond_to_minor_competitive(&c.state, &c.e, &c.system))),
    ("native_bidder._respond_to_precision_1c_competitive", |c: &Ctx| {
        vbb(_respond_to_precision_1c_competitive(&c.state, &c.e, &c.system))
    }),
    ("native_bidder._safe_forced_bid", |c: &Ctx| vor(_safe_forced_bid(&c.state, &c.e, &c.system))),
    ("native_bidder._open_sayc", |c: &Ctx| vbb(_open_sayc(&c.e, &c.system, Some(&c.state)))),
    ("native_bidder._open_precision", |c: &Ctx| vbb(_open_precision(&c.e, &c.system, Some(&c.state)))),
];
