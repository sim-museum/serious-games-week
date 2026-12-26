// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid_rank, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;
use std::collections::BTreeSet;

pub fn _partner_is_passed_hand(state: &AuctionState) -> bool {
    let partner = seat_partner(state.seat);
    state.bids.iter().find(|(s, _)| *s == partner).is_some_and(|(_, b)| b.is_pass)
}

pub fn _uncontested(state: &AuctionState) -> bool {
    let (me, pd) = (state.seat, seat_partner(state.seat));
    state.bids.iter().filter(|(s, _)| *s != me && *s != pd).all(|(_, b)| b.is_pass)
}

pub fn _has_preempt(e: &HandEval) -> bool {
    if 6 <= e.hcp && e.hcp <= 10 {
        return e.suit_lengths.iter().any(|&n| n >= 6);
    }
    if 5 <= e.hcp && e.hcp <= 9 {
        return e.suit_lengths.iter().any(|&n| n >= 7);
    }
    false
}

pub fn _i_passed_since_opening(state: &AuctionState) -> bool {
    let Some(i_open) = state.bids.iter().position(|(_, b)| !b.is_pass) else {
        return false;
    };
    let mine: Vec<_> = state.bids[i_open + 1..].iter().filter(|(s, _)| *s == state.seat).collect();
    !mine.is_empty() && mine.iter().all(|(_, b)| b.is_pass)
}

pub fn cuebid_suit_rank(s: Suit) -> Option<i64> {
    bid_rank(s).ok()
}
pub const BJ_SUITS: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];
pub const S2_MAJORS: [Suit; 2] = [HEARTS, SPADES];

const KEYERR: &str = "KeyError: None";

fn at<T: Copy>(a: &[T; 4], s: Suit, d: T) -> T {
    if (s as usize) < 4 { a[s as usize] } else { d }
}
fn rank_of(s: Option<Suit>) -> Result<i64, String> {
    bid_rank(s.ok_or(KEYERR)?)
}
fn is_call(b: &Bid) -> bool {
    !(b.is_pass || b.is_double || b.is_redouble)
}
fn top_suit_call(bids: &[(Seat, Bid)], end: usize) -> Option<&Bid> {
    bids[..end].iter().rev().map(|(_, b)| b).find(|b| is_call(b) && b.suit.is_some())
}
fn vlist(xs: impl IntoIterator<Item = i64>) -> Val {
    Val::List(xs.into_iter().map(Val::Int).collect())
}
fn vopt_int(o: Option<i64>) -> Val {
    o.map_or(Val::None, Val::Int)
}
fn suits_val(s: BTreeSet<Suit>) -> Val {
    vlist(s.into_iter().map(|x| x as i64))
}

pub fn bid_index_of(state: &AuctionState, who: Seat, n: usize) -> Option<usize> {
    state.bids.iter().enumerate().filter(|(_, (s, b))| *s == who && !b.is_pass).nth(n).map(|(i, _)| i)
}

#[derive(Clone, Copy, Debug)]
pub enum NtSys<'a> {
    Plain(&'a BiddingSystem),
    Overcall(&'a BiddingSystem),
    Overcall16(&'a BiddingSystem),
}

impl<'a> NtSys<'a> {
    pub fn inner(&self) -> &'a BiddingSystem {
        match *self {
            NtSys::Plain(s) | NtSys::Overcall(s) | NtSys::Overcall16(s) => s,
        }
    }
    pub fn is_overcall(&self) -> bool {
        !matches!(self, NtSys::Plain(_))
    }
    pub fn is_overcall16(&self) -> bool {
        matches!(self, NtSys::Overcall16(_))
    }
    pub fn one_nt_min_hcp(&self) -> i64 {
        match self {
            NtSys::Plain(s) => s.one_nt_min_hcp,
            NtSys::Overcall(_) => 15,
            NtSys::Overcall16(_) => 16,
        }
    }
    pub fn one_nt_max_hcp(&self) -> i64 {
        match self {
            NtSys::Plain(s) => s.one_nt_max_hcp,
            _ => 18,
        }
    }
}

pub fn _nt_overcall_range(system: &BiddingSystem) -> NtSys<'_> {
    if SW.NT_OVC_16 && SW.NT_OVC_16_READ { NtSys::Overcall16(system) } else { NtSys::Overcall(system) }
}

pub fn _keycard_count(e: &HandEval, trump: Option<Suit>, system: Option<&BiddingSystem>) -> i64 {
    let mut n = e.has_ace.iter().filter(|&&a| a).count() as i64;
    let classic = system.is_some_and(|s| s.has("slam.blackwood_classic"));
    if !classic && trump.is_some_and(|t| at(&e.has_king, t, false)) {
        n += 1;
    }
    n
}

pub fn _has_trump_queen(e: &HandEval, trump: Option<Suit>) -> bool {
    let Some(t) = trump else { return false };
    at(&e.has_queen, t, false) || at(&e.suit_lengths, t, 0) >= 5
}

pub fn _first_round_controls(e: &HandEval) -> BTreeSet<Suit> {
    let mut out = BTreeSet::new();
    for s in [CLUBS, DIAMONDS, HEARTS, SPADES] {
        if e.has_ace[s as usize] || e.suit_lengths[s as usize] == 0 {
            out.insert(s);
        }
    }
    out
}

pub fn _second_round_controls(e: &HandEval) -> BTreeSet<Suit> {
    let mut out = BTreeSet::new();
    for s in [CLUBS, DIAMONDS, HEARTS, SPADES] {
        let i = s as usize;
        if (e.has_king[i] && !e.has_ace[i]) || e.suit_lengths[i] == 1 {
            out.insert(s);
        }
    }
    out
}

pub fn _flat_prefers_3nt(e: &HandEval, major: Suit) -> bool {
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort();
    lens == vec![3, 3, 3, 4]
        && at(&e.suit_lengths, major, 0) == 3
        && [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&s| s != major).all(|s| _has_stopper(e, s))
}

pub fn _has_stopper(e: &HandEval, suit: Suit) -> bool {
    let n = at(&e.suit_lengths, suit, 0);
    let h = at(&e.suit_hcp, suit, 0);
    (n >= 1 && h >= 4) || (n >= 2 && h >= 3) || (n >= 3 && h >= 2) || (n >= 4 && h >= 1)
}

pub fn _unbid_suits_unstopped(state: &AuctionState, e: &HandEval) -> Vec<Suit> {
    [SPADES, HEARTS, DIAMONDS, CLUBS]
        .into_iter()
        .filter(|s| {
            !state.suit_bid_by_me.contains(s)
                && !state.suit_bid_by_partner.contains(s)
                && !state.suit_bid_by_opps.contains(s)
                && !_has_stopper(e, *s)
        })
        .collect()
}

pub fn _s2_side_suit(e: &HandEval, m: Suit) -> Option<Suit> {
    let mut best: Option<Suit> = None;
    for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if s == m {
            continue;
        }
        let n = e.suit_lengths[s as usize];
        if (n >= 5 || (n == 4 && S2_MAJORS.contains(&s))) && best.is_none_or(|b| n > e.suit_lengths[b as usize]) {
            best = Some(s);
        }
    }
    best
}

pub fn _nt_five_major_quality_ok(system: Option<&BiddingSystem>, e: &HandEval, m: Suit) -> bool {
    let name = if m == SPADES { "spade" } else { "heart" };
    let Some(system) = system else { return true };
    if system.has(&format!("open.1nt.five_{name}")) {
        return true;
    }
    if system.has(&format!("open.1nt.weak_five_{name}")) {
        return at(&e.suit_hcp, m, 0) <= 3;
    }
    if system.has("open.1nt.no_five_major") {
        return false;
    }
    true
}

pub fn _nt_after_1c_eval(nt_after_1c: Option<i64>, opener_seat: Option<Seat>, seat: Seat, e: &HandEval) -> HandEval {
    let lvl = nt_after_1c.unwrap_or(0);
    if lvl == 0 {
        return e.clone();
    }
    let mut out = e.clone();
    if opener_seat == Some(seat) {
        if lvl == 2 || lvl == 3 {
            out.hcp = e.hcp.min(21);
        }
        return out;
    }
    out.hcp = e.hcp + if lvl == 2 { 1 } else { 2 };
    out
}

pub fn _is_call(b: &Bid, level: i64, suit: Suit) -> bool {
    is_call(b) && b.level == level && b.suit == Some(suit)
}

pub fn _call_key(b: &Bid) -> Result<String, String> {
    if b.is_pass {
        return Ok("P".into());
    }
    if b.is_double {
        return Ok("X".into());
    }
    if b.is_redouble {
        return Ok("XX".into());
    }
    let s = b.suit.ok_or("AttributeError: 'NoneType' object has no attribute 'to_char'")?;
    Ok(format!("{}{}", b.level, if s == NOTRUMP { 'N' } else { suit_to_char(s) }))
}

pub fn _swap_1c_answer(b: &Bid) -> Bid {
    let mut out = b.clone();
    if b.level == 1 && b.suit == Some(HEARTS) && !(b.is_double || b.is_redouble) {
        out.suit = Some(NOTRUMP);
        out.alert = true;
        out.explanation = format!("{} [1C-1NT: 5+ hearts]", b.explanation);
        return out;
    }
    if b.level == 1 && b.suit == Some(NOTRUMP) {
        out.suit = Some(HEARTS);
        out.alert = true;
        out.explanation = format!("{} [1C-1H: balanced]", b.explanation);
        return out;
    }
    out
}

pub fn _game_level(suit: Suit) -> i64 {
    if suit == NOTRUMP {
        3
    } else if suit == HEARTS || suit == SPADES {
        4
    } else {
        5
    }
}

pub fn _parse_rkc_response(r: &Bid, variant: &str) -> (Option<i64>, Option<bool>) {
    let at5 = |s: Suit| r.suit == Some(s) && r.level == 5;
    if variant == "classic" {
        if at5(CLUBS) {
            return (Some(0), None);
        }
        if at5(DIAMONDS) {
            return (Some(1), None);
        }
        if at5(HEARTS) {
            return (Some(2), None);
        }
        if at5(SPADES) {
            return (Some(3), None);
        }
        return (None, None);
    }
    if at5(CLUBS) {
        return if variant == "1430" { (Some(1), None) } else { (Some(0), None) };
    }
    if at5(DIAMONDS) {
        return if variant == "1430" { (Some(0), None) } else { (Some(1), None) };
    }
    if at5(HEARTS) {
        return (Some(2), Some(false));
    }
    if at5(SPADES) {
        return (Some(2), Some(true));
    }
    (None, None)
}

pub fn _rkc_response_levels(variant: &str) -> Vec<((i64, bool), (i64, Suit))> {
    let mut v = Vec::new();
    let mut put = |k: i64, q: bool, s: Suit| v.push(((k, q), (5, s)));
    if variant == "classic" {
        put(0, false, CLUBS);
        put(4, false, CLUBS);
        put(0, true, CLUBS);
        put(4, true, CLUBS);
        put(1, false, DIAMONDS);
        put(1, true, DIAMONDS);
        put(2, false, HEARTS);
        put(2, true, HEARTS);
        put(3, false, SPADES);
        put(3, true, SPADES);
    } else if variant == "0314" {
        put(0, false, CLUBS);
        put(3, false, CLUBS);
        put(0, true, CLUBS);
        put(3, true, CLUBS);
        put(1, false, DIAMONDS);
        put(4, false, DIAMONDS);
        put(1, true, DIAMONDS);
        put(4, true, DIAMONDS);
    } else {
        put(1, false, CLUBS);
        put(4, false, CLUBS);
        put(1, true, CLUBS);
        put(4, true, CLUBS);
        put(0, false, DIAMONDS);
        put(3, false, DIAMONDS);
        put(0, true, DIAMONDS);
        put(3, true, DIAMONDS);
    }
    v
}

pub fn _cheapest_cuebid(
    trump: Suit,
    last_level: i64,
    last_suit: Option<Suit>,
    candidates: &BTreeSet<Suit>,
    excluded: &BTreeSet<Suit>,
) -> Option<(i64, Suit)> {
    let pool: BTreeSet<Suit> =
        candidates.iter().copied().filter(|&s| s != trump && s != NOTRUMP && !excluded.contains(&s)).collect();
    if pool.is_empty() {
        return None;
    }
    let last_rank = match last_suit {
        Some(ls) if SW.CUE_RANK_FIX || ls != 0 => cuebid_suit_rank(ls).unwrap_or(-1),
        _ => -1,
    };
    for level in [last_level, last_level + 1] {
        if !(1..=7).contains(&level) {
            continue;
        }
        for s in [CLUBS, DIAMONDS, HEARTS, SPADES] {
            if !pool.contains(&s) {
                continue;
            }
            if level == last_level && cuebid_suit_rank(s).unwrap() <= last_rank {
                continue;
            }
            if level > 4 {
                continue;
            }
            return Some((level, s));
        }
    }
    None
}

pub fn _ijo(system: &BiddingSystem) -> bool {
    SW.ACOL_IJO && !system.conventions.iter().any(|c| c.starts_with("def.weak_jump_overcalls"))
}

pub fn _benjamin(system: Option<&BiddingSystem>) -> bool {
    SW.BENJAMIN && system.is_some_and(|s| s.benjamin)
}

pub fn _strong_club(system: &BiddingSystem) -> bool {
    system.strong_open_call == "1C"
}

pub fn _has_switch_1c(system: &BiddingSystem) -> bool {
    SW.SWITCH_1C && system.strong_open_call == "1C" && system.has("resp.strong_1c.switch_1h_1nt")
}

pub fn _strong_two(op: Option<&Bid>, system: Option<&BiddingSystem>) -> bool {
    let (Some(op), Some(system)) = (op, system) else { return false };
    if !SW.STRONG_TWOS || op.level != 2 || op.is_pass {
        return false;
    }
    if op.suit == Some(DIAMONDS) {
        return system.strong_two_diamonds;
    }
    if op.suit.is_some_and(|s| S2_MAJORS.contains(&s)) {
        return system.strong_two_majors;
    }
    false
}

pub fn _negative_double_max_level(system: &BiddingSystem) -> i64 {
    for k in system.raw_rules.keys() {
        if let Some(tail) = k.strip_prefix("comp.negative_double.through-") {
            if let Some(c) = tail.chars().next() {
                if c.is_ascii_digit() {
                    return c as i64 - '0' as i64;
                }
            }
        }
    }
    2
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NtThresholds {
    pub pass_max: i64,
    pub invite_lo: i64,
    pub invite_hi: i64,
    pub game_lo: i64,
    pub quant_lo: i64,
    pub quant_hi: i64,
    pub slam_lo: i64,
    pub texas_min: i64,
}

pub fn _nt_response_thresholds(system: NtSys) -> NtThresholds {
    let mut offset = (17 - system.one_nt_max_hcp()).max(0);
    if system.is_overcall16() {
        offset -= 1;
    }
    NtThresholds {
        pass_max: 7 + offset,
        invite_lo: 8 + offset,
        invite_hi: 9 + offset,
        game_lo: 10 + offset,
        quant_lo: 15 + offset,
        quant_hi: 16 + offset,
        slam_lo: 17 + offset,
        texas_min: (if SW.TEXAS_LOW { 8 } else { 10 }) + offset,
    }
}

pub fn _nt_transfers(system: NtSys, after: &str) -> bool {
    if !SW.NAT_NT_ANSWERS || system.is_overcall() {
        return true;
    }
    let rr = &system.inner().raw_rules;
    if rr.items.is_empty() {
        return true;
    }
    let pre = if after == "1NT" { "nt.transfers" } else { "nt2.transfers" };
    rr.keys().any(|k| k.starts_with(pre))
}

pub fn _partner_acted_first(state: &AuctionState) -> bool {
    let partner = seat_partner(state.seat);
    for (s, b) in &state.bids {
        if (*s == state.seat || *s == partner) && !b.is_pass {
            return *s == partner;
        }
    }
    false
}

pub fn _s2_opp_acted(state: &AuctionState) -> bool {
    let pd = seat_partner(state.seat);
    state.bids.iter().any(|(s, b)| *s != state.seat && *s != pd && !b.is_pass)
}

pub fn _jacoby_uncontested(state: &AuctionState) -> bool {
    !state.opp_overcalled && !state.lho_bids.iter().chain(state.rho_bids.iter()).any(|b| !b.is_pass)
}

pub fn _slam_already_explored(state: &AuctionState) -> bool {
    for (_, b) in &state.bids {
        if !is_call(b) {
            continue;
        }
        if b.level >= 5 || (b.level == 4 && b.suit == Some(NOTRUMP)) {
            return true;
        }
    }
    false
}

fn is_game_call(b: &Bid) -> bool {
    let Some(s) = b.suit else { return false };
    (s == NOTRUMP && b.level >= 3) || ((s == HEARTS || s == SPADES) && b.level >= 4) || ((s == CLUBS || s == DIAMONDS) && b.level >= 5)
}

pub fn _is_partner_signoff_in_game(state: &AuctionState) -> bool {
    let Some(pl) = state.partner_bids.last() else { return false };
    is_call(pl) && is_game_call(pl)
}

pub fn _partnership_has_reached_game(state: &AuctionState) -> bool {
    for b in state.my_bids.iter().chain(state.partner_bids.iter()) {
        if !is_call(b) || b.suit.is_none() {
            continue;
        }
        if b.level >= 6 || is_game_call(b) {
            return true;
        }
    }
    false
}

pub fn _opps_bid_after_partner_x(state: &AuctionState) -> bool {
    let pd = seat_partner(state.seat);
    let Some(k) = state.bids.iter().rposition(|(s, b)| *s == pd && b.is_double) else { return false };
    state.bids[k + 1..].iter().any(|(s, b)| *s != state.seat && *s != pd && is_call(b))
}

pub fn _opps_bid_since(state: &AuctionState, mine_idx: Option<usize>) -> bool {
    let Some(k) = mine_idx.filter(|&k| state.bids.get(k).is_some_and(|(s, _)| *s == state.seat)) else { return false };
    let pd = seat_partner(state.seat);
    state.bids[k + 1..].iter().any(|(s, b)| *s != state.seat && *s != pd && !b.is_pass)
}

pub fn _benj_index(state: &AuctionState) -> Option<usize> {
    for (i, (seat, b)) in state.bids.iter().enumerate() {
        if b.is_pass {
            continue;
        }
        if (*seat == state.seat || *seat == seat_partner(state.seat))
            && b.level == 2
            && (b.suit == Some(CLUBS) || b.suit == Some(DIAMONDS))
        {
            return Some(i);
        }
        return None;
    }
    None
}

pub fn _benj_solid(e: &HandEval, n: i64) -> Option<Suit> {
    BJ_SUITS.into_iter().find(|&s| {
        let i = s as usize;
        e.suit_lengths[i] >= n && e.has_ace[i] && e.has_king[i] && e.has_queen[i]
    })
}

pub fn _cue_after_their_suit(state: &AuctionState) -> Result<bool, String> {
    let pa = seat_partner(state.seat);
    let idx = state
        .bids
        .iter()
        .rposition(|(s, b)| *s == pa && !b.is_pass)
        .ok_or("ValueError: max() arg is an empty sequence")?;
    let su = state.bids[idx].1.suit;
    Ok(state.bids[..idx].iter().any(|(s, b)| *s != state.seat && *s != pa && !b.is_pass && !b.is_double && b.suit == su))
}

pub fn _cheapest_level_over_auction(state: &AuctionState, suit: Suit) -> Result<i64, String> {
    let Some(top) = top_suit_call(&state.bids, state.bids.len()) else { return Ok(1) };
    Ok(if bid_rank(suit)? > rank_of(top.suit)? { top.level } else { top.level + 1 })
}

pub fn _cheapest_level_over_auction_before(state: &AuctionState, b_idx: Option<usize>) -> Result<i64, String> {
    let pa = seat_partner(state.seat);
    let Some(idx) = b_idx.filter(|&i| state.bids.get(i).is_some_and(|(s, _)| *s == pa)) else { return Ok(0) };
    let b = &state.bids[idx].1;
    let Some(bs) = b.suit else { return Ok(0) };
    let Some(top) = top_suit_call(&state.bids, idx) else { return Ok(1) };
    Ok(if bid_rank(bs)? > rank_of(top.suit)? { top.level } else { top.level + 1 })
}

pub fn _adv_partner_len(state: &AuctionState) -> Result<i64, String> {
    let pa = seat_partner(state.seat);
    let pi = state.bids.iter().position(|(s, b)| *s == pa && !b.is_pass).ok_or("StopIteration")?;
    let pb = &state.bids[pi].1;
    let cheap = match top_suit_call(&state.bids, pi) {
        None => 1,
        Some(top) => {
            if bid_rank(pb.suit.ok_or(KEYERR)?)? > rank_of(top.suit)? { top.level } else { top.level + 1 }
        }
    };
    Ok(if pb.level > cheap { 6 } else { 5 })
}

pub fn _partner_answer_strength(state: &AuctionState) -> Result<Option<i64>, String> {
    let partner = seat_partner(state.seat);
    let idx = state
        .bids
        .iter()
        .rposition(|(s, b)| *s == partner && !b.is_pass)
        .ok_or("ValueError: max() arg is an empty sequence")?;
    let ans = &state.bids[idx].1;
    let myx = state.bids[..idx].iter().rposition(|(s, b)| *s == state.seat && b.is_double);
    let (Some(myx), Some(asuit)) = (myx, ans.suit) else { return Ok(None) };
    let free = state.bids[myx + 1..idx].iter().any(|(s, b)| !b.is_pass && *s != state.seat && *s != partner);
    let cheapest = match top_suit_call(&state.bids, idx) {
        None => 1,
        Some(top) => {
            if bid_rank(asuit)? > rank_of(top.suit)? { top.level } else { top.level + 1 }
        }
    };
    let before = &state.bids[..myx];
    let n = before.len();
    let balancing = before.iter().filter(|(_, b)| !b.is_pass).count() == 1
        && n >= 3
        && before[n - 1].1.is_pass
        && before[n - 2].1.is_pass;
    let est = if ans.level > cheapest {
        10
    } else if free {
        7
    } else {
        4
    };
    Ok(Some(est + if balancing { 3 } else { 0 }))
}

pub fn _partner_suit_lengths(state: &AuctionState, system: Option<&BiddingSystem>) -> Vec<(Suit, i64)> {
    let mut out: Vec<(Suit, i64)> = Vec::new();
    let five_cm = system.is_none_or(|s| s.one_major_card_min >= 5);
    let partner = seat_partner(state.seat);
    let mut first = true;
    for (s, b) in &state.bids {
        if *s != partner || !is_call(b) {
            continue;
        }
        let Some(su) = b.suit.filter(|&x| x != NOTRUMP) else {
            first = false;
            continue;
        };
        if let Some(slot) = out.iter_mut().find(|(k, _)| *k == su) {
            slot.1 = (slot.1 + 1).min(7);
        } else if first && state.opener_seat == Some(partner) && b.level == 1 {
            let v = if (su == HEARTS || su == SPADES) && five_cm {
                5
            } else if su == CLUBS || su == DIAMONDS {
                3
            } else {
                4
            };
            out.push((su, v));
        } else if first && b.level >= 2 && state.opener_seat == Some(partner) {
            out.push((su, if b.level <= 3 { 6 } else { 7 }));
        } else {
            out.push((su, 4));
        }
        first = false;
    }
    let my_first = state.bids.iter().find(|(s, b)| *s == state.seat && !b.is_pass).map(|(_, b)| b);
    if my_first.is_some_and(|b| b.is_double) && state.opener_seat == Some(partner) {
        for m in [SPADES, HEARTS] {
            if let Some(slot) = out.iter_mut().find(|(k, _)| *k == m) {
                if slot.1 == 4 {
                    slot.1 = 3;
                }
            }
        }
    }
    out
}

pub fn _switch_1c_index(state: &AuctionState) -> Option<usize> {
    let bids = &state.bids;
    let i = bids.iter().position(|(_, b)| !b.is_pass)?;
    let (s, op) = &bids[i];
    if *s != state.seat && *s != seat_partner(state.seat) {
        return None;
    }
    if op.level != 1 || op.suit != Some(CLUBS) {
        return None;
    }
    if bids.len() < i + 2 || !(bids[i + 1].1.is_pass || (SW.SWITCH_1C_X && bids[i + 1].1.is_double)) {
        return None;
    }
    Some(i + 2)
}

pub fn _multi_landy_mine(state: &AuctionState, system: &BiddingSystem) -> Option<Bid> {
    let op = state.opening_bid.as_ref()?;
    let pd = seat_partner(state.seat);
    if !system.has("def.1nt.multi_landy")
        || op.level != 1
        || op.suit != Some(NOTRUMP)
        || state.opener_seat == Some(state.seat)
        || state.opener_seat == Some(pd)
    {
        return None;
    }
    let first = state.my_bids.iter().find(|b| !b.is_pass)?;
    if first.level != 2 || first.suit.is_none() || !first.alert {
        return None;
    }
    if SW.ML_ADVANCER_FIX && first.suit != Some(NOTRUMP) {
        let i_me = state.bids.iter().position(|(s, b)| *s == state.seat && !b.is_pass).unwrap();
        if state.bids[..i_me].iter().any(|(s, b)| *s == pd && !b.is_pass) {
            return None;
        }
    }
    Some(first.clone())
}

pub fn _law_competitive_bid(state: &AuctionState, e: &HandEval) -> Option<(i64, Suit)> {
    let op = state.opening_bid.as_ref()?;
    let me = state.seat;
    let pd = seat_partner(me);
    let is_major = |s: Option<Suit>| s == Some(HEARTS) || s == Some(SPADES);
    let mut our_trump: Option<Suit> = None;
    let mut partner_min_trumps = 0;
    if state.opener_seat == Some(me) && is_major(op.suit) && !state.partner_bids.is_empty() {
        let first_pb = &state.partner_bids[0];
        if first_pb.suit == op.suit && !first_pb.is_pass {
            our_trump = op.suit;
            partner_min_trumps = match first_pb.level {
                2 => 3,
                3 => 4,
                4 => 5,
                _ => return None,
            };
        }
    } else if state.opener_seat == Some(pd) && is_major(op.suit) && !state.my_bids.is_empty() {
        let my_first = &state.my_bids[0];
        if my_first.suit == op.suit && !my_first.is_pass {
            our_trump = op.suit;
            partner_min_trumps = 4;
        }
    }
    let mut case_c = false;
    if our_trump.is_none() && e.hcp <= 11 && state.opener_seat.is_some_and(|o| o != me && o != pd) {
        for (i_pb, (s, pb)) in state.bids.iter().enumerate() {
            if *s != pd || pb.is_pass || !is_major(pb.suit) {
                continue;
            }
            if SW.LAW_TIGHT {
                let mine_before = state.bids[..i_pb].iter().rfind(|(s2, b2)| *s2 == me && !b2.is_pass);
                if mine_before.is_some_and(|(_, b2)| b2.is_double) {
                    break;
                }
            }
            if at(&e.suit_lengths, pb.suit.unwrap(), 0) >= 4 {
                our_trump = pb.suit;
                partner_min_trumps = 5;
                case_c = true;
                if SW.LAW_OVC_RAISE
                    && state.bids[..i_pb].iter().any(|(s2, b2)| *s2 == me && b2.suit == pb.suit && is_call(b2))
                {
                    partner_min_trumps = if pb.level <= 2 { 3 } else { 4 };
                }
            }
            break;
        }
    }
    let our_trump = our_trump?;
    let my_trumps = at(&e.suit_lengths, our_trump, 0);
    let combined = my_trumps + partner_min_trumps;
    let mut opp_level = 0;
    for (s, b) in &state.bids {
        if *s == me || *s == pd || !is_call(b) || b.suit.is_none() {
            continue;
        }
        if b.level > opp_level {
            opp_level = b.level;
        }
    }
    if opp_level == 0 {
        return None;
    }
    let mut opp_bid_recent = false;
    for (s, b) in state.bids.iter().rev() {
        if b.is_pass {
            continue;
        }
        if *s == me || *s == pd {
            return None;
        }
        opp_bid_recent = true;
        if SW.LAW_TIGHT && b.suit == Some(NOTRUMP) && b.level != 2 && (b.level == 1 || SW.LAW_NO_SAVE_OVER_3NT) {
            return None;
        }
        break;
    }
    if !opp_bid_recent {
        return None;
    }
    let margin = if case_c { 7 } else { 6 };
    if combined < opp_level + margin {
        return None;
    }
    if my_trumps < if case_c { 4 } else { 3 } {
        return None;
    }
    let next_level = opp_level + 1;
    if (our_trump == HEARTS || our_trump == SPADES) && next_level > 4 {
        return None;
    }
    if (our_trump == CLUBS || our_trump == DIAMONDS) && next_level > 5 {
        return None;
    }
    if SW.LAW_NO_4 && (next_level >= 4 || e.hcp <= 2) {
        return None;
    }
    let mut our_highest = 0;
    for (s, b) in &state.bids {
        if *s != me && *s != pd {
            continue;
        }
        if b.is_pass || b.suit != Some(our_trump) {
            continue;
        }
        if b.level > our_highest {
            our_highest = b.level;
        }
    }
    if next_level <= our_highest {
        return None;
    }
    if SW.LAW_ONCE {
        let pi = state.bids.iter().position(|(s, b)| *s == pd && b.suit == Some(our_trump));
        let mine_after: Vec<&Bid> = match pi {
            Some(pi) => state.bids[pi + 1..].iter().filter(|(s, _)| *s == me).map(|(_, b)| b).collect(),
            None => vec![],
        };
        if mine_after.iter().any(|b| b.is_pass || b.suit == Some(our_trump)) {
            return None;
        }
        if state.opener_seat == Some(me) && e.singletons + e.voids == 0 {
            return None;
        }
    }
    Some((next_level, our_trump))
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._partner_is_passed_hand", |c: &Ctx| Ok(Val::from(_partner_is_passed_hand(&c.state)))),
    ("native_bidder._uncontested", |c: &Ctx| Ok(Val::from(_uncontested(&c.state)))),
    ("native_bidder._has_preempt", |c: &Ctx| Ok(Val::from(_has_preempt(&c.e)))),
    ("native_bidder._i_passed_since_opening", |c: &Ctx| Ok(Val::from(_i_passed_since_opening(&c.state)))),
    ("native_bidder._first_round_controls", |c: &Ctx| Ok(suits_val(_first_round_controls(&c.e)))),
    ("native_bidder._second_round_controls", |c: &Ctx| Ok(suits_val(_second_round_controls(&c.e)))),
    ("native_bidder._ijo", |c: &Ctx| Ok(Val::from(_ijo(&c.system)))),
    ("native_bidder._benjamin", |c: &Ctx| Ok(Val::from(_benjamin(Some(&c.system))))),
    ("native_bidder._strong_club", |c: &Ctx| Ok(Val::from(_strong_club(&c.system)))),
    ("native_bidder._has_switch_1c", |c: &Ctx| Ok(Val::from(_has_switch_1c(&c.system)))),
    ("native_bidder._negative_double_max_level", |c: &Ctx| Ok(Val::from(_negative_double_max_level(&c.system)))),
    ("native_bidder._partner_acted_first", |c: &Ctx| Ok(Val::from(_partner_acted_first(&c.state)))),
    ("native_bidder._s2_opp_acted", |c: &Ctx| Ok(Val::from(_s2_opp_acted(&c.state)))),
    ("native_bidder._jacoby_uncontested", |c: &Ctx| Ok(Val::from(_jacoby_uncontested(&c.state)))),
    ("native_bidder._slam_already_explored", |c: &Ctx| Ok(Val::from(_slam_already_explored(&c.state)))),
    ("native_bidder._is_partner_signoff_in_game", |c: &Ctx| Ok(Val::from(_is_partner_signoff_in_game(&c.state)))),
    ("native_bidder._partnership_has_reached_game", |c: &Ctx| Ok(Val::from(_partnership_has_reached_game(&c.state)))),
    ("native_bidder._opps_bid_after_partner_x", |c: &Ctx| Ok(Val::from(_opps_bid_after_partner_x(&c.state)))),
    ("native_bidder._benj_index", |c: &Ctx| Ok(vopt_int(_benj_index(&c.state).map(|i| i as i64)))),
    ("native_bidder._cue_after_their_suit", |c: &Ctx| _cue_after_their_suit(&c.state).map(Val::from)),
    ("native_bidder._adv_partner_len", |c: &Ctx| _adv_partner_len(&c.state).map(Val::from)),
    ("native_bidder._partner_answer_strength", |c: &Ctx| _partner_answer_strength(&c.state).map(vopt_int)),
    ("native_bidder._switch_1c_index", |c: &Ctx| Ok(vopt_int(_switch_1c_index(&c.state).map(|i| i as i64)))),
    ("native_bidder._multi_landy_mine", |c: &Ctx| Ok(Val::from(_multi_landy_mine(&c.state, &c.system)))),
    ("native_bidder._law_competitive_bid", |c: &Ctx| {
        Ok(_law_competitive_bid(&c.state, &c.e).map_or(Val::None, |(l, s)| Val::Tuple(vec![Val::Int(l), Val::Int(s as i64)])))
    }),
];
