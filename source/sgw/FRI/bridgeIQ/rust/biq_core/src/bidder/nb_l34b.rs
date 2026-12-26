// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::auction_context::{current_system, derive_context, TrumpMechanism};
use super::nb_l0::*;
use super::nb_l1a::{_asker_after_gerber, _game_try_spot, _my_nt_range, _our_side_opened_strong_2c, _respond_to_gerber};
use super::nb_l1c::_p1c1d_nt_rebid;
use super::nb_l2::{_partner_min_hcp, _safe_forced_bid};
use super::partner_model as pm;
use super::side_systems::{opponents_of, SysArg};
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, double, is_legal_bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_next, seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;
use std::collections::BTreeSet;
use std::path::Path;

type R = Result<Option<Bid>, String>;

const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];
const KEYERR: &str = "KeyError: None";

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn osc(s: Option<Suit>) -> Result<char, String> {
    s.map(suit_to_char).ok_or_else(|| "AttributeError: NoneType".to_string())
}
fn rk(s: Suit) -> Result<i64, String> {
    bid_rank(s)
}
fn rko(s: Option<Suit>) -> Result<i64, String> {
    bid_rank(s.ok_or(KEYERR)?)
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn is_call(b: &Bid) -> bool {
    !(b.is_pass || b.is_double || b.is_redouble)
}
fn is_nt_or_none(s: Option<Suit>) -> bool {
    s.is_none() || s == Some(NOTRUMP)
}
fn flag(a: &[bool; 4], s: Suit) -> bool {
    (s as usize) < 4 && a[s as usize]
}
fn sl(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_lengths[s as usize] } else { 0 }
}
fn top_honours(e: &HandEval, s: Suit) -> i64 {
    flag(&e.has_ace, s) as i64 + flag(&e.has_king, s) as i64 + flag(&e.has_queen, s) as i64
}
fn opp_lists_acted(state: &AuctionState) -> bool {
    state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b| !b.is_pass)
}
fn last_partner_idx(state: &AuctionState) -> Option<usize> {
    let pd = seat_partner(state.seat);
    state.bids.iter().rposition(|(s, b)| *s == pd && !b.is_pass)
}
fn sys_strong_club(system: Option<&BiddingSystem>) -> bool {
    system.is_some_and(_strong_club)
}

pub fn _their_system(seat: Seat, system: Option<&BiddingSystem>) -> Option<BiddingSystem> {
    opponents_of(seat, system)
}

pub fn _agreed_trump(state: &AuctionState) -> Result<Option<Suit>, String> {
    let ctx = derive_context(state, None)?;
    Ok(match &ctx.trump {
        Some(t) => Some(t.suit),
        None => ctx.fallback_last_suit,
    })
}

pub fn _is_rkc_context(state: &AuctionState, for_bid: &Bid) -> Result<bool, String> {
    if !(for_bid.level == 4 && for_bid.suit == Some(NOTRUMP)) {
        return Ok(false);
    }
    let ctx = derive_context(state, None)?;
    if !ctx.last_4nt_is_rkc {
        return Ok(false);
    }
    Ok(state.my_bids.iter().chain(state.partner_bids.iter()).any(|b| !is_nt_or_none(b.suit) && is_call(b)))
}

pub fn _rkc_trump(state: &AuctionState, system: Option<&BiddingSystem>) -> Result<Option<Suit>, String> {
    if !SW.RKC_TRUMP {
        return _agreed_trump(state);
    }
    let me = state.seat;
    let pd = seat_partner(me);
    let side = [me, pd];
    let i4 = state
        .bids
        .iter()
        .position(|(s_, b)| side.contains(s_) && b.level == 4 && b.suit == Some(NOTRUMP) && !b.is_pass)
        .unwrap_or(state.bids.len());
    let prior = &state.bids[..i4];
    let mut nat: Vec<(usize, Seat, &Bid, i64)> = Vec::new();
    let mut last: Option<(i64, Suit)> = None;
    for (i, (s_, b)) in prior.iter().enumerate() {
        if b.is_pass || b.is_double || b.is_redouble || b.suit.is_none() {
            continue;
        }
        let bs = b.suit.unwrap();
        let cheapest = match last {
            None => 1,
            Some((ll, ls)) => {
                if rk(bs)? > rk(ls)? {
                    ll
                } else {
                    ll + 1
                }
            }
        };
        if side.contains(s_) && bs != NOTRUMP && !b.alert {
            nat.push((i, *s_, b, b.level - cheapest));
        }
        last = Some((b.level, bs));
    }
    if nat.is_empty() {
        return _agreed_trump(state);
    }
    let opp_bid = prior.iter().any(|(s_, b)| !side.contains(s_) && !b.is_pass);
    let first = prior.iter().find(|(_, b)| !b.is_pass);
    if let Some((fs, fb)) = first {
        if *fs == pd
            && !opp_bid
            && !is_nt_or_none(fb.suit)
            && (fb.level == 3
                || (fb.level == 2 && (fb.suit == Some(HEARTS) || fb.suit == Some(SPADES)))
                || (fb.level == 2 && fb.suit == Some(DIAMONDS) && !sys_strong_club(system)))
        {
            let mine: Vec<Option<Suit>> = nat.iter().filter(|x| x.1 == me).map(|x| x.2.suit).collect();
            let raised: Vec<Option<Suit>> = nat.iter().filter(|x| x.1 == pd && mine.contains(&x.2.suit)).map(|x| x.2.suit).collect();
            return Ok(match raised.last() {
                Some(r) => *r,
                None => fb.suit,
            });
        }
    }
    let ctx = derive_context(state, None)?;
    for k in (0..nat.len()).rev() {
        let (_i, s_, b, jump) = nat[k];
        let seen_before: BTreeSet<Option<Suit>> = nat[..k].iter().map(|x| x.2.suit).collect();
        let partner_bids_: Vec<&Bid> = nat[..k].iter().filter(|x| x.1 != s_).map(|x| x.2).collect();
        if !seen_before.contains(&b.suit)
            && !partner_bids_.is_empty()
            && b.level >= 3
            && jump >= 1
            && (jump >= 2 || b.level == 4 || ctx.gf_established || partner_bids_[partner_bids_.len() - 1].level >= 2)
        {
            return Ok(partner_bids_[partner_bids_.len() - 1].suit);
        }
    }
    if let Some(t) = &ctx.trump {
        if t.mechanism != TrumpMechanism::Splinter {
            return Ok(Some(t.suit));
        }
    }
    let mut cands: Vec<(Suit, Vec<Seat>, i64, usize)> = Vec::new();
    let mut fit = false;
    for (i, s_, b, _jump) in nat.iter() {
        let bs = b.suit.unwrap();
        let pos = match cands.iter().position(|c| c.0 == bs) {
            Some(p) => p,
            None => {
                if b.level >= 4 && fit {
                    continue;
                }
                cands.push((bs, Vec::new(), 0, *i));
                cands.len() - 1
            }
        };
        let c = &mut cands[pos];
        if !c.1.contains(s_) {
            c.1.push(*s_);
        }
        c.2 += 1;
        c.3 = *i;
        fit = fit || c.1.len() == 2;
    }
    if cands.is_empty() {
        return _agreed_trump(state);
    }
    let best = cands.iter().max_by_key(|c| (c.1.len(), c.2, c.3)).unwrap();
    Ok(Some(best.0))
}

pub fn _partner_was_forcing(state: &AuctionState) -> Result<bool, String> {
    let Some(pl) = state.partner_bids.last() else { return Ok(false) };
    if pl.is_pass || pl.is_double || pl.is_redouble {
        return Ok(false);
    }
    let Some(op) = state.opening_bid.as_ref() else { return Ok(false) };
    let cur = current_system();
    let me = state.seat;
    let pd = seat_partner(me);
    if SW.NFB_NOT_FORCING
        && cur.as_ref().is_some_and(|s| s.has("comp.negative_free_bids"))
        && state.opener_seat == Some(me)
        && !state.partner_bids.is_empty()
        && state.partner_bids.iter().filter(|b| !b.is_pass).count() == 1
        && pl.level == 2
        && !is_nt_or_none(pl.suit)
        && state.opp_overcalled
        && op.level == 1
        && (op.suit == Some(DIAMONDS) || op.suit == Some(HEARTS) || op.suit == Some(SPADES))
    {
        return Ok(false);
    }
    if SW.NT1_JUMPS
        && state.opener_seat == Some(me)
        && op.level == 1
        && op.suit == Some(NOTRUMP)
        && state.partner_bids.len() == 1
        && pl.level == 3
        && (pl.suit == Some(CLUBS) || pl.suit == Some(DIAMONDS))
    {
        return Ok(false);
    }
    let ds = |s: Option<Suit>| s == Some(DIAMONDS) || s == Some(HEARTS) || s == Some(SPADES);
    if SW.WEAK2_NEW_FORCING
        && state.opener_seat == Some(me)
        && op.level == 2
        && ds(op.suit)
        && !op.alert
        && state.my_bids.len() == 1
        && state.partner_bids.len() == 1
        && !is_nt_or_none(pl.suit)
        && pl.suit != op.suit
        && pl.level <= 3
        && !opp_lists_acted(state)
    {
        return Ok(true);
    }
    if state.opener_seat == Some(me)
        && op.level == 2
        && ds(op.suit)
        && state.my_bids.len() == 1
        && pl.level == 2
        && pl.suit == Some(NOTRUMP)
        && state.partner_bids.iter().filter(|b| !b.is_pass).count() == 1
        && !opp_lists_acted(state)
    {
        return Ok(true);
    }
    let no_interference = state.rho_bids.is_empty() && state.lho_bids.is_empty();
    let ctx = derive_context(state, None)?;
    if ctx.gf_established && no_interference && !_partnership_has_reached_game(state) && !_is_partner_signoff_in_game(state) {
        return Ok(true);
    }
    if ctx.gf_established
        && state.opener_seat == Some(me)
        && !_partnership_has_reached_game(state)
        && !_is_partner_signoff_in_game(state)
    {
        return Ok(true);
    }
    if state.partner_bids.len() >= 2 && pl.level == 2 && !is_nt_or_none(pl.suit) && !is_nt_or_none(state.partner_bids[0].suit) {
        let pls = pl.suit.unwrap();
        if pl.level > state.partner_bids[0].level
            && rk(pls)? > rko(state.partner_bids[0].suit)?
            && !state.suit_bid_by_me.contains(&pls)
            && !(SW.REVERSE_STRICT
                && (state.partner_bids.len() != 2 || state.my_bids.first().is_some_and(|b| b.is_double)))
            && !(SW.REV_MY_PASS && cur.as_ref().is_some_and(_strong_club) && state.my_bids.iter().all(|b| b.is_pass))
            && !(SW.FORCING_FIXES
                && state.opener_seat != Some(pd)
                && !(state.opener_seat == Some(me)
                    && state.opening_bid.as_ref().is_some_and(|ob| ob.level == 1 && ob.suit == Some(CLUBS) && ob.alert)))
        {
            return Ok(true);
        }
    }
    if pl.alert
        && pl.level >= 3
        && !is_nt_or_none(pl.suit)
        && (op.suit.is_none() || pl.suit != op.suit)
        && !state.partner_bids[..state.partner_bids.len() - 1].iter().any(|b| b.suit.is_some() && b.suit == pl.suit)
    {
        let cheapest = cheapest_before_partner_last(state, pl.suit.unwrap())?;
        if pl.level >= cheapest + 1 {
            return Ok(true);
        }
    }
    if state.opener_seat == Some(pd)
        && state.partner_bids.len() == 2
        && !is_nt_or_none(pl.suit)
        && !is_nt_or_none(op.suit)
        && pl.suit != op.suit
        && state.my_bids.len() == 1
        && state.my_bids[0].suit.is_some()
        && pl.suit != state.my_bids[0].suit
    {
        let cheapest = cheapest_before_partner_last(state, pl.suit.unwrap())?;
        if pl.level >= cheapest + 1 && !_partnership_has_reached_game(state) && !_is_partner_signoff_in_game(state) {
            return Ok(true);
        }
    }
    if SW.FORCED_NT_FIRST
        && state.opener_seat == Some(me)
        && state.partner_bids.len() >= 2
        && state.my_bids.len() >= 2
        && pl.level == 3
        && !is_nt_or_none(pl.suit)
        && !state.suit_bid_by_me.contains(&pl.suit.unwrap())
        && !state.partner_bids[..state.partner_bids.len() - 1].iter().any(|b| b.suit == pl.suit)
        && state.rho_bids.is_empty()
        && state.lho_bids.is_empty()
        && op.suit != Some(NOTRUMP)
        && !_partner_is_passed_hand(state)
        && !_partnership_has_reached_game(state)
    {
        return Ok(true);
    }
    if state.opener_seat == Some(me)
        && op.level == 1
        && (op.suit == Some(CLUBS) || op.suit == Some(DIAMONDS))
        && state.partner_bids.len() == 1
        && pl.alert
        && pl.level == 2
        && pl.suit == op.suit
        && !_partnership_has_reached_game(state)
    {
        return Ok(true);
    }
    Ok(false)
}

fn cheapest_before_partner_last(state: &AuctionState, suit: Suit) -> Result<i64, String> {
    let partner = seat_partner(state.seat);
    let pl_idx = state.bids.iter().rposition(|(s, b)| *s == partner && !b.is_pass);
    let mut highest_lvl = 0i64;
    let mut highest_suit: Option<Suit> = None;
    if let Some(pi) = pl_idx {
        for (_s, b) in &state.bids[..pi] {
            if b.is_pass || b.is_double || b.is_redouble {
                continue;
            }
            let Some(bs) = b.suit else { continue };
            if b.level > highest_lvl || (b.level == highest_lvl && highest_suit.is_some() && rk(bs)? > rk(highest_suit.unwrap())?) {
                highest_lvl = b.level;
                highest_suit = Some(bs);
            }
        }
    }
    Ok(match highest_suit {
        None => 1,
        Some(hs) => {
            if rk(suit)? > rk(hs)? {
                highest_lvl
            } else {
                highest_lvl + 1
            }
        }
    })
}

pub fn _partner_new3_nt(state: &AuctionState, e: &HandEval) -> R {
    if !SW.NEW3_NT || e.hcp < 10 || state.partner_bids.is_empty() || state.my_bids.is_empty() {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    if state.opener_seat != Some(pd) {
        return Ok(None);
    }
    if state.bids.iter().any(|(s_, b)| *s_ != state.seat && *s_ != pd && !b.is_pass) {
        return Ok(None);
    }
    let pl = state.partner_bids.last().unwrap();
    if !(pl.level == 3 && !is_nt_or_none(pl.suit)) {
        return Ok(None);
    }
    let n = state.partner_bids.len();
    if state.my_bids.iter().chain(state.partner_bids[..n - 1].iter()).any(|b| b.suit == pl.suit) {
        return Ok(None);
    }
    if _partner_was_forcing(state)? {
        return Ok(None);
    }
    let cand = bid(3, NOTRUMP, false, &format!("3NT: partner's new 3{} is forcing ({} HCP)", osc(pl.suit)?, e.hcp));
    Ok(if legal(state, &cand)? { Some(cand) } else { None })
}

pub fn _michaels_by(state: &AuctionState, who: Seat, system: Option<&BiddingSystem>) -> Option<(Vec<Suit>, bool)> {
    let nonpass: Vec<&(Seat, Bid)> = state.bids.iter().filter(|(_, b)| !b.is_pass).collect();
    if nonpass.len() < 2 {
        return None;
    }
    let (os_, ob) = (nonpass[0].0, &nonpass[0].1);
    let (cs, cb) = (nonpass[1].0, &nonpass[1].1);
    let wp = seat_partner(who);
    if os_ != who
        && os_ != wp
        && cs == who
        && (ob.level == 2 || ob.level == 3)
        && (ob.suit == Some(CLUBS) || ob.suit == Some(DIAMONDS))
        && !cb.is_double
        && cb.level == 4
        && cb.suit == ob.suit
        && !(ob.level == 2 && ob.suit == Some(CLUBS))
    {
        return Some((vec![HEARTS, SPADES], false));
    }
    if os_ == who || os_ == wp || cs != who || ob.level != 1 || is_nt_or_none(ob.suit) || cb.is_double || cb.level != 2 || cb.suit != ob.suit {
        return None;
    }
    if SW.STRONG1C_DEF
        && system.is_some()
        && sys_strong_club(_their_system(who, system).as_ref())
        && ob.suit == Some(CLUBS)
    {
        return None;
    }
    if ob.suit == Some(CLUBS) || ob.suit == Some(DIAMONDS) {
        return Some((vec![HEARTS, SPADES], false));
    }
    let om = if ob.suit == Some(HEARTS) { SPADES } else { HEARTS };
    if SW.GHESTEM_NO_3C && system.is_some_and(|s| s.has("def.ghestem_no_3c")) {
        return Some((vec![om, CLUBS], false));
    }
    Some((vec![om], true))
}

pub fn _ovc_six9(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if op.level != 1 || is_nt_or_none(op.suit) {
        return Ok(None);
    }
    let ops = op.suit.unwrap();
    if ops == CLUBS && sys_strong_club(_their_system(state.seat, Some(system)).as_ref()) {
        return Ok(None);
    }
    let three_after = seat_next(seat_next(seat_next(state.seat)));
    if !state.my_bids.is_empty()
        || !state.partner_bids.is_empty()
        || state.opener_seat != Some(three_after)
        || state.bids.iter().filter(|(_, b_)| !b_.is_pass).count() != 1
    {
        return Ok(None);
    }
    let lo = if SW.OVC_SIX9 == 2 { 10 } else { 9 };
    if !(lo <= e.hcp && e.hcp <= 16) {
        return Ok(None);
    }
    let mut keyed: Vec<(i64, i64, Suit)> = Vec::new();
    for x in SHDC.iter().copied().filter(|&x| x != ops) {
        keyed.push((-sl(e, x), -rk(x)?, x));
    }
    keyed.sort_by_key(|k| (k.0, k.1));
    for (_, _, s) in keyed {
        if sl(e, s) < 6 {
            break;
        }
        if !(flag(&e.has_ace, s) || flag(&e.has_king, s) || flag(&e.has_queen, s)) {
            continue;
        }
        let lvl = if rk(s)? > rk(ops)? { 1 } else { 2 };
        if SW.OVC_SIX9 == 2 && lvl != 2 {
            continue;
        }
        let n = sl(e, s);
        let n_ = match n {
            6 => "six".to_string(),
            7 => "seven".to_string(),
            8 => "eight".to_string(),
            _ => n.to_string(),
        };
        let cand = bid(lvl, s, false, &format!("{}{} natural overcall: {}-card suit, {} HCP", lvl, sc(s), n_, e.hcp));
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    Ok(None)
}

pub fn _adv_compete_spot(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Option<(Suit, i64, i64)>, String> {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if is_nt_or_none(op.suit) {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    if state.opener_seat == Some(state.seat) || state.opener_seat == Some(pd) || !state.my_bids.is_empty() {
        return Ok(None);
    }
    let their = _their_system(state.seat, Some(system));
    if op.level == 1 && op.suit == Some(CLUBS) && sys_strong_club(their.as_ref()) {
        return Ok(None);
    }
    if op.level == 2 && op.suit == Some(CLUBS) && their.as_ref().map_or(true, |t| t.strong_open_call == "2C") {
        return Ok(None);
    }
    if state.partner_bids.len() != 1 {
        return Ok(None);
    }
    let pb = &state.partner_bids[0];
    if pb.is_double || pb.is_redouble || is_nt_or_none(pb.suit) || pb.alert {
        return Ok(None);
    }
    let p = pb.suit.unwrap();
    let Some(pi) = state.bids.iter().position(|(s_, b_)| *s_ == pd && !b_.is_pass) else { return Ok(None) };
    let opp_seats = [seat_next(state.seat), seat_next(pd)];
    if state.bids[..pi].iter().any(|(s_, b_)| opp_seats.contains(s_) && !b_.is_pass && b_.suit == Some(p)) {
        return Ok(None);
    }
    if !state.bids[pi + 1..].iter().any(|(s_, b_)| opp_seats.contains(s_) && is_call(b_)) {
        return Ok(None);
    }
    let n = sl(e, p);
    if n < 3 {
        return Ok(None);
    }
    Ok(Some((p, _cheapest_level_over_auction(state, p)?, n)))
}

pub fn _respond_to_trump_quality_ask(state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> Result<Bid, String> {
    let Some(trump) = _agreed_trump(state)? else { return Ok(passb("")) };
    let th = top_honours(e, trump);
    let tl = sl(e, trump);
    let solid = th >= 2 || (th >= 1 && tl >= 6);
    if solid {
        return Ok(bid(4, NOTRUMP, true, &format!("Trump-quality: solid ({th} top honours, {tl} cards)")));
    }
    Ok(bid(4, trump, true, &format!("Trump-quality: poor ({th} top honours, {tl} cards)")))
}

pub fn _try_gerber_pipeline(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let last_partner = state.partner_bids.last();
    if state.opp_overcalled && !state.rho_bids.is_empty() && !state.rho_bids.last().unwrap().is_pass {
        return Ok(None);
    }
    let ctx = derive_context(state, None)?;
    let me = state.seat;
    let pd = seat_partner(me);
    if ctx.last_4c_is_gerber && ctx.last_4c_bidder == Some(pd) {
        if let Some(lp) = last_partner {
            if lp.level == 4 && lp.suit == Some(CLUBS) {
                let p = last_partner_idx(state).unwrap();
                let mut already = false;
                for (i, (s, b)) in state.bids.iter().enumerate() {
                    if i == p || *s != me || !is_call(b) {
                        continue;
                    }
                    if b.level == 4 && matches!(b.suit, Some(DIAMONDS) | Some(HEARTS) | Some(SPADES) | Some(NOTRUMP)) {
                        already = i > p;
                    }
                }
                if !already {
                    return Ok(Some(_respond_to_gerber(state, e, system)));
                }
            }
        }
    }
    if ctx.last_4c_is_gerber && ctx.last_4c_bidder == Some(me) {
        if let Some(lp) = last_partner {
            if lp.level == 4 && lp.suit.is_some() && lp.suit != Some(CLUBS) {
                return Ok(Some(_asker_after_gerber(state, e, system)));
            }
        }
    }
    Ok(None)
}

pub fn _try_quantitative_4nt_pipeline(state: &AuctionState, e: &HandEval, system: Option<&BiddingSystem>) -> R {
    let Some(lp) = state.partner_bids.last() else { return Ok(None) };
    if !(lp.level == 4 && lp.suit == Some(NOTRUMP)) {
        return Ok(None);
    }
    let ctx = derive_context(state, None)?;
    let pd = seat_partner(state.seat);
    if ctx.last_4nt_bidder != Some(pd) {
        return Ok(None);
    }
    if !ctx.last_4nt_is_quantitative {
        return Ok(None);
    }
    if !state.my_bids.iter().any(|b| b.suit == Some(NOTRUMP) && !b.is_pass) {
        return Ok(None);
    }
    let my_real: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    let five = e.suit_lengths.iter().any(|&n| n >= 5);
    if SW.QUANT_POS_RANGE && system.is_some() && sys_strong_club(system) && state.opener_seat == Some(pd) {
        let ob = state.opening_bid.as_ref().ok_or("AttributeError: 'NoneType' object has no attribute 'is_pass'")?;
        if _is_call(ob, 1, CLUBS) && my_real.len() >= 2 && !_is_call(my_real[0], 1, DIAMONDS) {
            if e.hcp >= 10 || (e.hcp == 9 && five) {
                return Ok(Some(bid(6, NOTRUMP, false, &format!("Accepting quantitative 4NT: {} HCP positive opposite the strong 1C", e.hcp))));
            }
            return Ok(Some(passb(&format!("Declining quantitative 4NT: {} HCP positive, minimum", e.hcp))));
        }
    }
    let (nt_min, nt_max) = _my_nt_range(state, system);
    let midpoint = (nt_min + nt_max) as f64 / 2.0;
    if e.hcp as f64 > midpoint || (e.hcp as f64 >= midpoint - 0.5 && five) {
        return Ok(Some(bid(6, NOTRUMP, false, &format!("Accepting quantitative 4NT: max of NT range ({} HCP, {}-{})", e.hcp, nt_min, nt_max))));
    }
    Ok(Some(passb(&format!("Declining quantitative 4NT: min of NT range ({} HCP, {}-{})", e.hcp, nt_min, nt_max))))
}

pub fn _partner_floor_hcp(data_dir: &Path, state: &AuctionState, system: Option<&BiddingSystem>) -> Result<i64, String> {
    let mut floor = _partner_min_hcp(state, system)?;
    let mode: String = if !SW.SLAM_LEARNED.is_empty() {
        SW.SLAM_LEARNED.clone()
    } else if system.is_some() && (sys_strong_club(system) || SW.PM_FLOOR) {
        "1".to_string()
    } else {
        "0".to_string()
    };
    if mode != "0" {
        let sa = match system {
            Some(s) => SysArg::Obj(s.clone()),
            None => SysArg::Name("SAYC".to_string()),
        };
        let pv = if SW.PM_FLOOR { pm::partner_range(data_dir, state, &sa)? } else { pm::partner_view(data_dir, state, &sa)? };
        if let Some(pv) = pv {
            let est: f64 = if mode == "mean" {
                pv.get("hcp_mean").and_then(|v| v.as_f64()).ok_or("KeyError: 'hcp_mean'")? - 1.0
            } else {
                pv.get("hcp").and_then(|v| v.as_array()).and_then(|a| a.get(1)).and_then(|v| v.as_f64()).ok_or("KeyError: 'hcp'")?
            };
            floor = floor.max(est.trunc() as i64);
        }
    }
    Ok(floor)
}

pub fn _try_cuebid_pipeline(data_dir: &Path, state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let ctx = derive_context(state, None)?;
    let Some(t) = &ctx.trump else { return Ok(None) };
    if t.suit != HEARTS && t.suit != SPADES {
        return Ok(None);
    }
    let trump = t.suit;
    if ctx.last_4nt_bidder.is_some() {
        return Ok(None);
    }
    let spot = if SW.CUE_TRY_FIX { _game_try_spot(state, system)? } else { None };
    if let Some((m, tt, raiser)) = spot {
        if !raiser {
            return Ok(None);
        }
        if e.hcp >= 9 || (e.hcp >= 7 && sl(e, tt) <= 1) {
            return Ok(Some(bid(4, m, false, &format!("4{}: accept partner's game try in {}", sc(m), sc(tt)))));
        }
        let c = bid(3, m, false, &format!("3{}: decline partner's game try in {}", sc(m), sc(tt)));
        return Ok(if legal(state, &c)? { Some(c) } else { None });
    }
    if state.bids.iter().any(|(_, b)| b.level >= 5 && !b.is_pass) {
        return Ok(None);
    }
    let partner = seat_partner(state.seat);
    let ctrl = |s: Seat| -> Vec<Suit> { ctx.controls_shown.iter().find(|(k, _)| *k == s).map(|(_, v)| v.clone()).unwrap_or_default() };
    let my_cuebids = ctrl(state.seat);
    let partner_cuebids = ctrl(partner);
    if partner_cuebids.is_empty() {
        return Ok(None);
    }
    let Some(lp) = state.partner_bids.last() else { return Ok(None) };
    if lp.suit.is_none() || lp.suit == Some(NOTRUMP) || lp.suit == Some(trump) {
        return Ok(None);
    }
    let Some((_, last_natural)) = state.bids.iter().rev().find(|(_, b)| is_call(b)) else { return Ok(None) };
    let excluded: BTreeSet<Suit> = my_cuebids.iter().chain(partner_cuebids.iter()).copied().collect();
    let fr = _first_round_controls(e);
    let new_fr: BTreeSet<Suit> = fr.difference(&excluded).copied().collect();
    if let Some((lvl, suit)) = _cheapest_cuebid(trump, last_natural.level, last_natural.suit, &new_fr, &excluded) {
        return Ok(Some(bid(lvl, suit, true, &format!("Cuebid: first-round control in {} (Italian style, trump {})", sc(suit), sc(trump)))));
    }
    let total_cuebids = my_cuebids.len() + partner_cuebids.len();
    let op_bid = state.opening_bid.as_ref();
    let after_strong_2c = op_bid.is_some_and(|ob| ob.level == 2 && ob.suit == Some(CLUBS) && ob.alert);
    let mut hcp_threshold_4nt = if after_strong_2c { 6 } else { 11 };
    if SW.RKC_CUE_GATE && !after_strong_2c {
        let sysm = if crate::fixes::on("CUEBID_GATE_SYSTEM") { Some(system.clone()) } else { current_system() };
        let pf = if SW.PM_GAME { _partner_floor_hcp(data_dir, state, sysm.as_ref())? } else { _partner_min_hcp(state, sysm.as_ref())? };
        if e.hcp < 15 || e.hcp + pf < 27 {
            hcp_threshold_4nt = 99;
        }
    }
    let ln_rank = cuebid_suit_rank(last_natural.suit.ok_or(KEYERR)?).unwrap_or(-1);
    if total_cuebids >= 2 && e.hcp >= hcp_threshold_4nt && last_natural.level <= 4 {
        if last_natural.level < 4 || (last_natural.level == 4 && ln_rank < cuebid_suit_rank(NOTRUMP).ok_or(KEYERR)?) {
            return Ok(Some(bid(4, NOTRUMP, true, &format!("RKC after cuebid exchange (trump {})", sc(trump)))));
        }
    }
    if last_natural.level < 4 || (last_natural.level == 4 && ln_rank < cuebid_suit_rank(trump).ok_or(KEYERR)?) {
        return Ok(Some(bid(4, trump, false, &format!("4{}: no more first-round controls to show after partner's cuebid", sc(trump)))));
    }
    Ok(None)
}

pub fn _strong_1c_cue_net(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.S1C_CUE_NET || !_strong_club(system) || state.opener_seat != Some(state.seat) {
        return Ok(None);
    }
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if op.level != 1 || op.suit != Some(CLUBS) {
        return Ok(None);
    }
    let pl = state.partner_bids.last();
    if let Some(pl) = pl {
        if !is_nt_or_none(pl.suit)
            && !pl.is_double
            && !state.suit_bid_by_opps.contains(&pl.suit.unwrap())
            && state.my_bids.len() >= 2
            && state.partner_bids.len() >= 2
            && (!state.suit_bid_by_me.contains(&pl.suit.unwrap()) || pl.level >= 3)
            && !_partnership_has_reached_game(state)
        {
            return _safe_forced_bid(state, e, system);
        }
    }
    let Some(pl) = pl else { return Ok(None) };
    if is_nt_or_none(pl.suit) || pl.is_double || !state.suit_bid_by_opps.contains(&pl.suit.unwrap()) || pl.level > 4 {
        return Ok(None);
    }
    let ps = pl.suit.unwrap();
    let longest = if SW.S1C_CUE_NET_LONG {
        (0..4u8).filter(|&x| x != ps).map(|x| e.suit_lengths[x as usize]).max().unwrap_or(0)
    } else {
        *e.suit_lengths.iter().max().unwrap()
    };
    if longest <= 5 && _has_stopper(e, ps) {
        let cand = bid(3, NOTRUMP, false, &format!("3NT: {} stopped over partner's cue (strong 1C)", sc(ps)));
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    let mut keyed: Vec<(i64, i64, Suit)> = Vec::new();
    for x in SHDC {
        keyed.push((-sl(e, x), -rk(x)?, x));
    }
    keyed.sort_by_key(|k| (k.0, k.1));
    for (_, _, x) in keyed {
        if x == ps || state.suit_bid_by_opps.contains(&x) || sl(e, x) < 5 {
            continue;
        }
        let lvl = _cheapest_level_over_auction(state, x)?;
        if lvl <= 5 {
            let cand = bid(lvl, x, false, &format!("{}{}: my suit over partner's cue of theirs (strong 1C)", lvl, sc(x)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
        break;
    }
    Ok(None)
}

pub fn _forced_continuation(state: &AuctionState, eval_: &HandEval, system: &BiddingSystem, benj_gf: bool) -> R {
    let pl = state.partner_bids.last().ok_or("IndexError: list index out of range")?;
    if pl.is_pass || pl.is_double || pl.is_redouble || pl.suit.is_none() {
        return Ok(None);
    }
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| is_call(b) && b.suit.is_some()).collect();
    let pnat: Vec<&Bid> = state.partner_bids.iter().filter(|b| is_call(b) && b.suit.is_some()).collect();
    if mine.is_empty() {
        return Ok(None);
    }
    let e = eval_;
    let me = state.seat;
    let pls = pl.suit.unwrap();
    let try_ = |level: i64, suit: Suit, why: String| -> R {
        let cand = bid(level, suit, false, &format!("Forcing: {why}"));
        Ok(if legal(state, &cand)? { Some(cand) } else { None })
    };
    if state.opener_seat == Some(me)
        && mine.len() == 2
        && pnat.len() == 2
        && mine[0].level == 1
        && mine[0].suit == Some(NOTRUMP)
        && pnat[0].level == 2
        && (pnat[0].suit == Some(DIAMONDS) || pnat[0].suit == Some(HEARTS))
    {
        let m = if pnat[0].suit == Some(DIAMONDS) { HEARTS } else { SPADES };
        if mine[1].level == 3 && mine[1].suit == Some(m) && pls != m && pls != NOTRUMP && pl.level <= 4 {
            return try_(4, m, format!("partner's {}{} is a cue-bid after my super-accept; 4{}", pl.level, sc(pls), sc(m)));
        }
    }
    if state.opener_seat == Some(me)
        && mine.len() == 2
        && pnat.len() == 2
        && mine[0].level == 1
        && mine[0].suit == Some(NOTRUMP)
        && pnat[0].level == 2
        && pnat[0].suit == Some(CLUBS)
        && mine[1].level == 2
        && pl.level == 3
        && (pls == CLUBS || pls == DIAMONDS)
    {
        if sl(e, pls) >= 4 {
            return try_(4, pls, format!("1NT-2C-x-3{} is forcing; raise with {}", sc(pls), sl(e, pls)));
        }
        return try_(3, NOTRUMP, format!("1NT-2C-x-3{} is forcing; 3NT", sc(pls)));
    }
    if state.opener_seat == Some(me)
        && mine.len() == 2
        && pnat.len() == 2
        && mine[0].level == 1
        && pnat[0].level == 1
        && (pnat[0].suit == Some(HEARTS) || pnat[0].suit == Some(SPADES))
        && mine[1].level == 2
        && mine[1].suit == pnat[0].suit
        && pl.level == 2
        && pls == NOTRUMP
    {
        let m = pnat[0].suit.unwrap();
        let short = e.singletons + e.voids > 0;
        if sl(e, m) >= 4 && (e.hcp >= 15 || (e.hcp >= 13 && short)) {
            return try_(4, m, format!("accept the 2NT game try ({} HCP)", e.hcp));
        }
        if sl(e, m) == 3 && e.hcp >= 14 && e.is_balanced {
            return try_(3, NOTRUMP, "accept the 2NT game try, 3-card raise".to_string());
        }
        return try_(3, m, format!("decline the 2NT game try in 3{}", sc(m)));
    }
    if pl.level == 4
        && (pls == CLUBS || pls == DIAMONDS)
        && mine.iter().any(|b| b.suit == Some(NOTRUMP) && b.level <= 3)
        && !derive_context(state, Some(system))?.last_4c_is_gerber
    {
        let m = pls;
        if m == CLUBS
            && pnat.len() == 2
            && pnat[0].level == 2
            && pnat[0].suit == Some(DIAMONDS)
            && mine[0].level == 2
            && mine[0].suit == Some(CLUBS)
            && _our_side_opened_strong_2c(state, Some(system), benj_gf)
        {
            for mm in [HEARTS, SPADES] {
                if sl(e, mm) >= 4 {
                    return try_(4, mm, format!("answer 4C ask: four {}", sc(mm)));
                }
            }
            return try_(4, DIAMONDS, "answer 4C ask: no four-card major".to_string());
        }
        let mut shown: BTreeSet<Suit> = pnat[..pnat.len().saturating_sub(1)].iter().filter_map(|b| b.suit).filter(|s| *s == HEARTS || *s == SPADES).collect();
        if !pnat.is_empty()
            && mine[0].suit == Some(NOTRUMP)
            && (mine[0].level == 1 || mine[0].level == 2)
            && state.opener_seat == Some(me)
            && (pnat[0].suit == Some(DIAMONDS) || pnat[0].suit == Some(HEARTS))
            && pnat[0].level == mine[0].level + 1
        {
            let n = pnat.len();
            let mid: &[&Bid] = if n >= 2 { &pnat[1..n - 1] } else { &[] };
            if !mid.iter().any(|b| b.suit == pnat[0].suit) {
                shown.remove(&pnat[0].suit.unwrap());
            }
            shown.insert(if pnat[0].suit == Some(DIAMONDS) { HEARTS } else { SPADES });
        }
        let mut majors: Vec<Suit> = shown.iter().copied().filter(|&mm| sl(e, mm) >= 2).collect();
        if majors.is_empty() {
            majors = [HEARTS, SPADES].iter().copied().filter(|&mm| sl(e, mm) >= 5 && state.suit_bid_by_me.contains(&mm)).collect();
        }
        if !majors.is_empty() {
            let mm = *majors.iter().max_by_key(|&&x| (sl(e, x), x == SPADES)).unwrap();
            let c = try_(4, mm, format!("partner's 4{} after my NT; back to 4{}", sc(m), sc(mm)))?;
            if c.is_some() {
                return Ok(c);
            }
        }
        return try_(5, m, format!("partner's 4{} after my NT is a slam try; sign off in 5{}", sc(m), sc(m)));
    }
    Ok(None)
}

pub fn _overcall_over_weak_two(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or("AttributeError: 'NoneType' object has no attribute 'suit'")?;
    let hcp = e.hcp;
    let op_suit = op.suit;
    let stopper = |s: Option<Suit>| s.is_some_and(|x| _has_stopper(e, x));
    let hcp_of = |s: Suit| -> i64 { if (s as usize) < 4 { e.suit_hcp[s as usize] } else { 0 } };

    let is_precision_2d = op.level == 2 && op.suit == Some(DIAMONDS) && system.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter"));
    if is_precision_2d && sl(e, DIAMONDS) >= 6 && hcp >= 10 && hcp_of(DIAMONDS) >= 6 {
        return Ok(bid(3, DIAMONDS, false, &format!("Natural 3\u{2666} vs Precision 2\u{2666} three-suiter: {} HCP, {}\u{2666}", hcp, sl(e, DIAMONDS))));
    }
    if 17 <= hcp && hcp <= 19 && e.is_balanced && stopper(op_suit) {
        if SW.WEAK2_X_NT {
            return Ok(double(&format!("Takeout double of weak 2 ({hcp} balanced, NT later)")));
        }
        return Ok(bid(3, NOTRUMP, false, "3NT direct: 17-19 balanced + stopper"));
    }
    if system.has("def.leaping_michaels") {
        for minor in [CLUBS, DIAMONDS] {
            for major in [HEARTS, SPADES] {
                if Some(major) == op_suit {
                    continue;
                }
                if sl(e, minor) >= 5 && sl(e, major) >= 5 && hcp >= 17 {
                    return Ok(bid(4, minor, true, &format!("Leaping Michaels: 5-5 in {}+{}, 17+", sc(minor), sc(major))));
                }
            }
        }
    }
    if SW.W2_OVC_GAME7 && 14 <= hcp && hcp <= 17 {
        for m in [SPADES, HEARTS] {
            if Some(m) != op_suit && sl(e, m) >= 7 && hcp_of(m) >= 6 {
                let cand = bid(4, m, false, &format!("4{}: seven-card major, {} HCP over their weak two", sc(m), hcp));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    let unbid: Vec<Suit> = [CLUBS, DIAMONDS, HEARTS, SPADES].iter().copied().filter(|&s| Some(s) != op_suit).collect();
    let om = if op_suit == Some(SPADES) { HEARTS } else { SPADES };
    let ol = op_suit.map_or(0, |s| sl(e, s));
    let x_shape_ok = !(SW.WEAK2_X_SHAPE
        && (op_suit == Some(HEARTS) || op_suit == Some(SPADES))
        && ol == 2
        && hcp <= 14
        && (sl(e, om) < 4 || hcp <= 12));
    if hcp >= 12 && ol <= 2 && x_shape_ok {
        if unbid.iter().filter(|&&s| sl(e, s) >= 3).count() >= 3 {
            return Ok(double("Takeout double of weak 2"));
        }
    }
    if hcp >= 18 && ol <= 2 {
        return Ok(double(&format!("Strong takeout X of weak 2 ({hcp} HCP, too strong to overcall)")));
    }
    for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if Some(s) == op_suit {
            continue;
        }
        if sl(e, s) >= 6 && 11 <= hcp && hcp <= 17 && hcp_of(s) >= 6 {
            let level = if rk(s)? > rko(op_suit)? { 2 } else { 3 };
            return Ok(bid(level, s, false, &format!("{}{} natural overcall (weak-2 context, invitational+)", level, sc(s))));
        }
    }
    let mut best: Option<Suit> = None;
    for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if Some(s) == op_suit {
            continue;
        }
        let ln = sl(e, s);
        if (ln >= 7 && hcp >= 5) || (ln == 6 && 8 <= hcp && hcp <= 10 && hcp_of(s) >= 4) {
            if best.is_none() || ln > sl(e, best.unwrap()) {
                best = Some(s);
            }
        }
    }
    if let Some(best) = best {
        let ln = sl(e, best);
        let level = if rk(best)? > rko(op_suit)? { 2 } else { 3 };
        if SW.W2_NO_RELAY && ln == 6 && system.has("comp.lebensohl.after_weak_two") && hcp < 11 && level == 3 {
            return Ok(passb(&format!("Pass: six-card {} with {} HCP is not worth a three-level overcall of their weak two", sc(best), hcp)));
        }
        if !SW.W2_NO_RELAY && ln == 6 && system.has("comp.lebensohl.after_weak_two") && hcp < 11 {
            return Ok(bid(2, NOTRUMP, true, "Lebensohl 2NT relay (weak 6-card suit)"));
        }
        let cand = bid(level, best, false, &format!("{}{} competitive overcall ({}-card suit, {} HCP) over weak 2", level, sc(best), ln, hcp));
        if legal(state, &cand)? {
            return Ok(cand);
        }
    }
    let nt_shape = e.is_balanced
        || e.is_semi_balanced
        || (e.voids == 0
            && e.singletons == 1
            && *e.suit_lengths.iter().max().unwrap() <= 5
            && (0..4usize).any(|x| e.suit_lengths[x] == 1 && e.suit_hcp[x] >= 3));
    if hcp >= 15 && nt_shape && stopper(op_suit) {
        let lvl = if hcp <= 18 { 2 } else { 3 };
        if SW.ADV_2NT_2C && lvl == 2 && op_suit == Some(CLUBS) && sys_strong_club(_their_system(state.seat, Some(system)).as_ref()) {
            if sl(e, CLUBS) >= 4 {
                return Ok(passb(&format!("Pass over their natural 2C: {hcp} balanced with four+ clubs (2NT would show the red suits)")));
            }
            return Ok(double(&format!("Takeout X of their natural 2C ({hcp} balanced; 2NT would show the red suits)")));
        }
        let cand = bid(lvl, NOTRUMP, false, &format!("{lvl}NT over weak 2: {hcp} balanced, stopper"));
        if legal(state, &cand)? {
            return Ok(cand);
        }
    }
    if hcp >= 16 {
        for x in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if Some(x) != op_suit && sl(e, x) >= 5 && hcp_of(x) >= 5 {
                let lvl = _cheapest_level_over_auction(state, x)?;
                if lvl <= 3 {
                    return Ok(bid(lvl, x, false, &format!("{}{}: {} HCP, 5-card suit over weak 2", lvl, sc(x), hcp)));
                }
            }
        }
        if ol <= 3 {
            return Ok(double(&format!("Takeout X of weak 2 ({hcp} HCP)")));
        }
    }
    if SW.SHAPE_ACT {
        let fives: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].iter().copied().filter(|&x| Some(x) != op_suit && sl(e, x) >= 5).collect();
        let two_suiter = e.suit_lengths.iter().filter(|&&n| n >= 5).count() >= 2;
        for x in fives {
            let lvl = if rk(x)? > rko(op_suit)? { 2 } else { 3 };
            if lvl > 3 {
                continue;
            }
            if (two_suiter && hcp >= 11) || (hcp_of(x) >= 6 && hcp >= (if lvl == 2 { 14 } else { 15 })) {
                let cand = bid(
                    lvl,
                    x,
                    false,
                    &format!("{}{} overcall over weak 2: {}, {} HCP", lvl, sc(x), if two_suiter { "two-suiter" } else { "good 5-card suit" }, hcp),
                );
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    if SW.W2D_OVC_LIGHT && op_suit == Some(DIAMONDS) && 8 <= hcp && hcp <= 11 {
        let (ls, lh) = (sl(e, SPADES), sl(e, HEARTS));
        let m = if ls >= 6 && ls >= lh {
            Some(SPADES)
        } else if lh >= 6 {
            Some(HEARTS)
        } else if ls >= 5 && lh >= 5 {
            Some(SPADES)
        } else {
            None
        };
        if let Some(m) = m {
            let cand = bid(2, m, false, &format!("2{} overcall over weak 2D: {}-card suit, {} HCP", sc(m), sl(e, m), hcp));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if SW.W2_OVC_2S
        && (op_suit == Some(CLUBS) || op_suit == Some(DIAMONDS) || op_suit == Some(HEARTS))
        && !is_precision_2d
        && sl(e, SPADES) >= 5
        && ((12 <= hcp && hcp <= 15) || (10 <= hcp && hcp <= 11 && hcp_of(SPADES) >= 5))
    {
        let cand = bid(2, SPADES, false, &format!("2S overcall over their 2{}: {} spades, {} HCP", sc(op_suit.unwrap()), sl(e, SPADES), hcp));
        if legal(state, &cand)? {
            return Ok(cand);
        }
    }
    if crate::fixes::on("W2_BALANCE") && _passout_seat_over_weak_two(state) {
        let others_3 = [CLUBS, DIAMONDS, HEARTS, SPADES].iter().all(|&s| Some(s) == op_suit || sl(e, s) >= 3);
        if hcp >= 9 && ol <= 1 && others_3 {
            return Ok(double(&format!("Balancing takeout X of their weak two ({hcp} HCP, short in their {})", osc(op_suit)?)));
        }
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if Some(s) == op_suit || sl(e, s) < 5 {
                continue;
            }
            let lvl = _cheapest_level_over_auction(state, s)?;
            let ok = (lvl == 2 && hcp >= 8 && hcp_of(s) >= 3) || (lvl == 3 && hcp >= 10 && (sl(e, s) >= 6 || hcp_of(s) >= 5));
            if ok {
                let cand = bid(lvl, s, false, &format!("{lvl}{}: balancing over their weak two ({}-card suit, {hcp} HCP)", sc(s), sl(e, s)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        if hcp >= 11 && ol <= 2 && others_3 {
            return Ok(double(&format!("Balancing takeout X of their weak two ({hcp} HCP)")));
        }
    }
    Ok(passb("No suitable overcall over weak 2"))
}

fn _passout_seat_over_weak_two(state: &AuctionState) -> bool {
    let Some((ls, lb)) = &state.last_non_pass else { return false };
    state.opener_seat == Some(*ls)
        && *ls == seat_next(state.seat)
        && lb.level == 2
        && state.consecutive_passes == 2
        && state.my_bids.is_empty()
        && state.partner_bids.is_empty()
        && state.rho_bids.is_empty()
}

pub fn _precision_1c_rebid(state: &AuctionState, e: &HandEval, p_last: &Bid, system: &BiddingSystem) -> Result<Bid, String> {
    let hcp = e.hcp;
    let kokish = system.has("open.kokish");
    let me = state.seat;
    let pd = seat_partner(me);
    if let Some(nr) = _p1c1d_nt_rebid(state, e, p_last)? {
        return Ok(nr);
    }
    let pls = p_last.suit;
    let pc = |s: Option<Suit>| osc(s);
    if p_last.level == 1 && pls == Some(DIAMONDS) {
        if kokish {
            let mut real_hearts = sl(e, HEARTS) >= 5 && 16 <= hcp && hcp <= 19 && !e.is_balanced;
            let mut strong_bal = e.is_balanced && 22 <= hcp && hcp <= 23;
            if SW.KOKISH_2425 {
                real_hearts = false;
                strong_bal = e.is_balanced && 24 <= hcp && hcp <= 25;
            }
            if real_hearts || strong_bal {
                return Ok(bid(
                    2,
                    HEARTS,
                    true,
                    if SW.KOKISH_2425 { "Kokish 2\u{2665}: 24-25 balanced; partner relays 2\u{2660}" } else { "Kokish 2\u{2665}: 5+ hearts (16-19) OR 22-23 balanced; partner relays 2\u{2660}" },
                ));
            }
        }
        if SW.MAJOR_1C1D && hcp <= 21 {
            if sl(e, SPADES) >= 5 {
                return Ok(bid(1, SPADES, false, "Precision 1C-1D: 5+ spades, 16+"));
            }
            if sl(e, HEARTS) >= 5 {
                return Ok(bid(1, HEARTS, false, "Precision 1C-1D: 5+ hearts, 16+"));
            }
        }
        if !e.is_balanced {
            if sl(e, SPADES) >= 5 {
                return Ok(bid(1, SPADES, false, "Precision 1C-1D: 5+ spades, 16+"));
            }
            if sl(e, HEARTS) >= 5 {
                return Ok(bid(1, HEARTS, false, "Precision 1C-1D: 5+ hearts, 16+"));
            }
            if sl(e, DIAMONDS) >= 5 {
                return Ok(bid(2, DIAMONDS, false, "Precision 1C-1D: 5+ diamonds, 16+"));
            }
            if sl(e, CLUBS) >= 5 {
                return Ok(bid(2, CLUBS, false, "Precision 1C-1D: 5+ clubs, 16+"));
            }
        }
        if 16 <= hcp && hcp <= 19 {
            return Ok(bid(1, NOTRUMP, false, "Precision 1C-1D: 16-19 balanced"));
        }
        if 20 <= hcp && hcp <= 21 {
            return Ok(bid(2, NOTRUMP, false, "Precision 1C-1D: 20-21 balanced"));
        }
        if 22 <= hcp && hcp <= 24 {
            return Ok(bid(2, NOTRUMP, false, "Precision 1C-1D: 22-24 balanced"));
        }
        if hcp >= 25 {
            return Ok(bid(3, NOTRUMP, false, "Precision 1C-1D: 25+ balanced"));
        }
        return Ok(bid(1, NOTRUMP, false, "Precision 1C-1D: rebid 1NT (no clear shape)"));
    }
    if p_last.level == 1 && (pls == Some(HEARTS) || pls == Some(SPADES)) {
        let major = pls.unwrap();
        if sl(e, major) >= 3 {
            let their_x = state.bids.iter().any(|(s_, b_)| *s_ != me && *s_ != pd && b_.is_double);
            if SW.P1C_1M_JUMP4 && sl(e, major) >= 4 && state.my_bids.len() == 1 && !their_x {
                return Ok(bid(3, major, false, &format!("Precision 1C-1{}: four+ trumps (3{})", sc(major), sc(major))));
            }
            if SW.RAISE_1C1M {
                return Ok(bid(2, major, false, &format!("Precision 1C-1{}: raise, trumps agreed (GF)", sc(major))));
            }
            if e.hcp >= 20 || e.controls >= 5 {
                return Ok(bid(4, NOTRUMP, true, "Precision 1C-1M: RKC after fit, slam interest"));
            }
            return Ok(bid(3, major, false, "Precision 1C-1M: simple raise (GF)"));
        }
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if s == major {
                continue;
            }
            if sl(e, s) >= 5 {
                return Ok(bid(2, s, false, &format!("Precision 1C-1M: own {} suit", sc(s))));
            }
        }
        if hcp <= 19 {
            return Ok(bid(2, NOTRUMP, false, "Precision 1C-1M: balanced no fit"));
        }
        return Ok(bid(3, NOTRUMP, false, "Precision 1C-1M: extras balanced"));
    }
    if p_last.level == 1 && pls == Some(NOTRUMP) {
        if SW.REBID_1C1H && hcp <= 22 {
            if sl(e, SPADES) >= 5 {
                return Ok(bid(2, SPADES, false, "Precision 1C-1NT: 5+ spades"));
            }
            if sl(e, HEARTS) >= 5 {
                return Ok(bid(2, HEARTS, false, "Precision 1C-1NT: 5+ hearts"));
            }
        }
        if SW.SLAM_PREC_1C && e.is_balanced && hcp >= 23 {
            return Ok(bid(6, NOTRUMP, false, &format!("Precision 1C-1NT: {hcp} opposite 8-13, slam")));
        }
        if e.is_balanced && hcp >= (if SW.SLAM_PREC_1C { 20 } else { 22 }) {
            return Ok(bid(4, NOTRUMP, true, "Precision 1C-1NT: quantitative slam invite"));
        }
        if sl(e, SPADES) >= 5 {
            return Ok(bid(2, SPADES, false, "Precision 1C-1NT: 5+ spades"));
        }
        if sl(e, HEARTS) >= 5 {
            return Ok(bid(2, HEARTS, false, "Precision 1C-1NT: 5+ hearts"));
        }
        if SW.SLAM_PREC_1C && !e.is_balanced && hcp >= 19 {
            for m in [DIAMONDS, CLUBS] {
                let other = if m == DIAMONDS { CLUBS } else { DIAMONDS };
                if sl(e, m) >= 6 || (sl(e, m) >= 5 && sl(e, other) >= 5) {
                    return Ok(bid(3, m, false, &format!("Precision 1C-1NT: natural {}, 19+ unbalanced", sc(m))));
                }
            }
        }
        if hcp >= 19 {
            return Ok(bid(3, NOTRUMP, false, "Precision 1C-1NT: 19+ balanced"));
        }
        return Ok(bid(2, NOTRUMP, false, "Precision 1C-1NT: invitational"));
    }
    if p_last.level == 2 && (pls == Some(CLUBS) || pls == Some(DIAMONDS)) {
        let minor = pls.unwrap();
        let mc = sc(minor);
        if sl(e, SPADES) >= 5 {
            return Ok(bid(2, SPADES, false, &format!("Precision 1C-2{mc}: 5+ spades")));
        }
        if sl(e, HEARTS) >= 5 {
            return Ok(bid(2, HEARTS, false, &format!("Precision 1C-2{mc}: 5+ hearts")));
        }
        if !e.is_balanced {
            for m in [HEARTS, SPADES] {
                if sl(e, m) == 4 {
                    return Ok(bid(2, m, false, &format!("Precision 1C-2{}: 4 {}, unbalanced", mc, sc(m))));
                }
            }
        }
        if e.is_balanced && hcp >= 22 {
            return Ok(bid(3, NOTRUMP, false, &format!("Precision 1C-2{mc}: 22+ balanced (game in NT)")));
        }
        if e.is_balanced {
            return Ok(bid(2, NOTRUMP, false, &format!("Precision 1C-2{mc}: balanced rebid (16-21, partner inquires)")));
        }
        if sl(e, minor) >= 4 {
            return Ok(bid(3, minor, false, &format!("Precision 1C-2{mc}: 4+ trump fit (unbalanced)")));
        }
        return Ok(bid(2, NOTRUMP, false, &format!("Precision 1C-2{mc}: no major, no 4-card fit (NT description)")));
    }
    if SW.SLAM_PREC_1C
        && p_last.level == 4
        && (pls == Some(CLUBS) || pls == Some(DIAMONDS))
        && state.my_bids.len() == 2
        && state.my_bids[1].level == 3
        && state.my_bids[1].suit == pls
    {
        let pb0 = state.partner_bids.first().ok_or("IndexError: list index out of range")?;
        if pb0.level == 1 && pb0.suit == Some(NOTRUMP) && !_slam_already_explored(state) {
            if hcp >= 19 {
                return Ok(bid(4, NOTRUMP, true, &format!("RKC for {}: partner raised, {} HCP", pc(pls)?, hcp)));
            }
            return Ok(bid(5, pls.unwrap(), false, "Precision: minor-suit game"));
        }
    }
    let mut intervention_before_response = false;
    if !state.partner_bids.is_empty() && state.opener_seat.is_some() {
        if let Some(pfi) = state.bids.iter().position(|(s, b)| *s == pd && !b.is_pass) {
            intervention_before_response = state.bids[..pfi].iter().any(|(s, b)| !b.is_pass && Some(*s) != state.opener_seat && *s != pd);
        }
    }
    if p_last.level == 2 && pls == Some(NOTRUMP) && state.partner_bids.len() == 1 {
        if intervention_before_response {
            if hcp >= 17 {
                return Ok(bid(3, NOTRUMP, false, "Precision 1C-(intervention)-2NT: raise competitive 8-11 to 3NT game (opener has extras)"));
            }
            return Ok(passb("Precision 1C-(intervention)-2NT: respect partner's 8-11 with min opener"));
        }
        if hcp >= 18 {
            return Ok(bid(6, NOTRUMP, false, "Precision 1C-2NT: 22+14 = slam in NT"));
        }
        return Ok(bid(3, NOTRUMP, false, "Precision 1C-2NT: 22+14 = 3NT game"));
    }
    if p_last.level == 3 && pls == Some(NOTRUMP) && state.partner_bids.len() == 1 {
        if intervention_before_response {
            return Ok(passb("Precision 1C-(intervention)-3NT: partner's competitive 12+ balanced \u{2014} game reached, no slam push without extras"));
        }
        if SW.SLAM_PREC_1C {
            if hcp + 17 >= 37 {
                return Ok(bid(7, NOTRUMP, false, &format!("Precision 1C-3NT: {hcp}+17 = grand slam")));
            }
            return Ok(bid(6, NOTRUMP, false, &format!("Precision 1C-3NT: {hcp}+17 = slam values")));
        }
        if hcp >= 22 {
            return Ok(bid(6, NOTRUMP, false, "Precision 1C-3NT: 22+17 = slam values"));
        }
        return Ok(passb("Precision 1C-3NT: respect signoff"));
    }
    if p_last.level == 3 && pls == Some(NOTRUMP) && state.partner_bids.len() >= 2 {
        return Ok(passb("Partner signed off at 3NT \u{2014} respect it"));
    }
    if kokish
        && p_last.level == 2
        && pls == Some(SPADES)
        && state.my_bids.iter().any(|b| b.level == 2 && b.suit == Some(HEARTS))
        && state.partner_bids.iter().any(|b| b.level == 1 && b.suit == Some(DIAMONDS))
    {
        if e.is_balanced && 22 <= hcp && hcp <= 23 {
            return Ok(bid(2, NOTRUMP, true, "Kokish clarification: 22-23 balanced (2NT shows it wasn't real hearts)"));
        }
        if sl(e, HEARTS) >= 5 && 16 <= hcp && hcp <= 19 {
            if hcp >= 18 {
                for side in [SPADES, DIAMONDS, CLUBS] {
                    if e.suit_hcp[side as usize] >= 3 && sl(e, side) >= 2 {
                        return Ok(bid(3, side, true, &format!("Kokish: real hearts (18-19) with {} feature", sc(side))));
                    }
                }
            }
            return Ok(bid(3, HEARTS, false, "Kokish: real hearts, minimum (16-17)"));
        }
    }
    if SW.SLAM_PREC_1C && !state.partner_bids.is_empty() {
        let pb0 = &state.partner_bids[0];
        if !(pb0.level == 1 && pb0.suit == Some(DIAMONDS)) && !pb0.is_pass && !pb0.is_double {
            if let Some((lnp_seat, lnp_bid)) = state.last_non_pass.as_ref() {
                if (*lnp_seat == pd || (SW.S1C_FORCE_COMP && *lnp_seat != me && *lnp_seat != pd && !lnp_bid.is_redouble))
                    && !_partnership_has_reached_game(state)
                {
                    if SW.PREC_4M_RAISE
                        && p_last.level == 4
                        && state.suit_bid_by_opps.is_empty()
                        && !state.bids.iter().any(|(s_, b)| *s_ != me && *s_ != pd && b.is_double)
                        && (pls == Some(CLUBS) || pls == Some(DIAMONDS))
                        && sl(e, pls.unwrap()) >= 3
                    {
                        if hcp >= 18 && e.controls >= 7 && !_slam_already_explored(state) {
                            return Ok(bid(4, NOTRUMP, true, &format!("RKC for {}: {} HCP, {} controls opposite a positive", sc(pls.unwrap()), hcp, e.controls)));
                        }
                        return Ok(bid(5, pls.unwrap(), false, &format!("5{}: game in partner's minor", sc(pls.unwrap()))));
                    }
                    if let Some(fb) = _safe_forced_bid(state, e, system)? {
                        return Ok(fb);
                    }
                }
            }
        }
    }
    Ok(passb("Precision 1C: no clear rebid"))
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._agreed_trump", |c: &Ctx| Ok(Val::from(_agreed_trump(&c.state)?.map(|s| s as i64)))),
    ("native_bidder._partner_was_forcing", |c: &Ctx| Ok(Val::Bool(_partner_was_forcing(&c.state)?))),
    ("native_bidder._rkc_trump", |c: &Ctx| Ok(Val::from(_rkc_trump(&c.state, Some(&c.system))?.map(|s| s as i64)))),
    ("native_bidder._partner_new3_nt", |c: &Ctx| Ok(Val::from(_partner_new3_nt(&c.state, &c.e)?))),
    ("native_bidder._ovc_six9", |c: &Ctx| Ok(Val::from(_ovc_six9(&c.state, &c.e, &c.system)?))),
    ("native_bidder._adv_compete_spot", |c: &Ctx| {
        Ok(match _adv_compete_spot(&c.state, &c.e, &c.system)? {
            None => Val::None,
            Some((s, l, n)) => Val::Tuple(vec![Val::Int(s as i64), Val::Int(l), Val::Int(n)]),
        })
    }),
    ("native_bidder._respond_to_trump_quality_ask", |c: &Ctx| Ok(Val::Bid(_respond_to_trump_quality_ask(&c.state, &c.e, &c.system)?))),
    ("native_bidder._try_gerber_pipeline", |c: &Ctx| Ok(Val::from(_try_gerber_pipeline(&c.state, &c.e, &c.system)?))),
    ("native_bidder._try_quantitative_4nt_pipeline", |c: &Ctx| Ok(Val::from(_try_quantitative_4nt_pipeline(&c.state, &c.e, Some(&c.system))?))),
    ("native_bidder._strong_1c_cue_net", |c: &Ctx| Ok(Val::from(_strong_1c_cue_net(&c.state, &c.e, &c.system)?))),
    ("native_bidder._forced_continuation", |c: &Ctx| Ok(Val::from(_forced_continuation(&c.state, &c.e, &c.system, false)?))),
    ("native_bidder._overcall_over_weak_two", |c: &Ctx| Ok(Val::Bid(_overcall_over_weak_two(&c.state, &c.e, &c.system)?))),
];
