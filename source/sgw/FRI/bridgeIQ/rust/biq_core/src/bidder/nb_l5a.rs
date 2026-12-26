// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::auction_context::derive_context;
use super::nb_l0::*;
use super::nb_l1a::_partner_reopened_1nt;
use super::nb_l2::_partner_min_hcp;
use super::nb_l1b::{
    _after_precision_1c_rebid_over_pass, _respond_to_precision_1c, _respond_to_precision_1d, _respond_to_precision_2c,
    _respond_to_precision_2d,
};
use super::nb_l1c::{
    _nmf_responder_rebid, _nt_top_inv_game, _respond_to_1nt, _respond_to_2nt, _respond_to_major, _respond_to_minor,
    _respond_to_preempt, _respond_to_strong_2c, _respond_to_strong_2c_neg2d, _respond_to_weak_two,
};
use super::nb_l2::{_respond_to_major_competitive, _respond_to_minor_competitive, _respond_to_precision_1c_competitive};
use super::nb_l34a::{_maybe_initiate_cuebid, _respond_to_1nt_competitive};
use super::nb_l34b::{_adv_compete_spot, _is_rkc_context, _partner_floor_hcp, _rkc_trump, _their_system};
use super::partner_model as pm;
use super::side_systems::SysArg;
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, is_legal_bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_next, seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;
use std::path::Path;

type R = Result<Option<Bid>, String>;

const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];
const CDHS: [Suit; 4] = [CLUBS, DIAMONDS, HEARTS, SPADES];
const KEYERR: &str = "KeyError: None";

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn rk(s: Suit) -> Result<i64, String> {
    bid_rank(s)
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn if_legal(state: &AuctionState, b: Bid) -> R {
    Ok(if legal(state, &b)? { Some(b) } else { None })
}
fn is_real(b: &Bid) -> bool {
    !(b.is_pass || b.is_double || b.is_redouble)
}
fn flag(a: &[bool; 4], s: Suit) -> bool {
    (s as usize) < 4 && a[s as usize]
}
fn sl(e: &HandEval, s: Suit) -> Result<i64, String> {
    if (s as usize) < 4 { Ok(e.suit_lengths[s as usize]) } else { Err(KEYERR.to_string()) }
}
fn slg(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_lengths[s as usize] } else { 0 }
}
fn shg(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_hcp[s as usize] } else { 0 }
}
fn sys_strong_club(system: Option<&BiddingSystem>) -> bool {
    system.is_some_and(_strong_club)
}
fn opt_in(s: Option<Suit>, set: &[Suit]) -> bool {
    s.is_some_and(|x| set.contains(&x))
}

pub fn _respond_to_rkc(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let trump = _rkc_trump(state, Some(system))?;
    let keys = _keycard_count(e, trump, Some(system));
    let has_q = _has_trump_queen(e, trump);
    let variant: &str = if system.rkc_variant.is_empty() { "1430" } else { system.rkc_variant.as_str() };
    let levels = _rkc_response_levels(variant);
    let found = levels.iter().find(|(k, _)| *k == (keys, has_q)).map(|(_, v)| *v);

    if variant == "classic" {
        if let Some((lvl, suit)) = found {
            return Ok(bid(lvl, suit, true, &format!("Blackwood: {keys} aces")));
        }
        return Ok(bid(5, CLUBS, true, &format!("Blackwood: {keys} aces (fallback)")));
    }
    if keys == 2 || keys == 5 {
        if has_q {
            return Ok(bid(5, SPADES, true, &format!("RKC {variant}: {keys} keys + trump queen")));
        }
        return Ok(bid(5, HEARTS, true, &format!("RKC {variant}: {keys} keys, no trump queen")));
    }
    if let Some((lvl, suit)) = found {
        return Ok(bid(lvl, suit, true, &format!("RKC {variant}: {keys} keycards")));
    }
    Ok(bid(5, CLUBS, true, &format!("RKC {variant}: {keys} keys (fallback)")))
}

pub fn _respond_to_king_ask(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let Some(trump) = _rkc_trump(state, Some(system))? else {
        return Ok(passb("No trump — can't answer king-ask"));
    };
    let side_kings: Vec<Suit> = SHDC.iter().copied().filter(|&s| s != trump && flag(&e.has_king, s)).collect();
    let n_kings = side_kings.len() as i64;
    let plural = |n: i64| if n != 1 { "s" } else { "" };
    if system.rkc_variant == "classic" {
        let k = n_kings + flag(&e.has_king, trump) as i64;
        if k == 4 {
            return Ok(bid(6, NOTRUMP, true, "Blackwood 5NT: four kings"));
        }
        let st = CDHS[k as usize];
        return Ok(bid(6, st, st != trump, &format!("Blackwood 5NT: {k} king{}", plural(k))));
    }
    if SW.KING_ASK_STEPS {
        if n_kings == 4 && crate::fixes::on("KING_ASK_NT") {
            return Ok(bid(6, NOTRUMP, true, "King-ask: four kings (step 6NT)"));
        }
        let st = *CDHS.get(n_kings as usize).ok_or("IndexError: tuple index out of range")?;
        return Ok(bid(6, st, st != trump, &format!("King-ask: {n_kings} side king{} (step 6{})", plural(n_kings), sc(st))));
    }
    if n_kings == 0 {
        return Ok(bid(6, trump, false, "King-ask: 0 side kings"));
    }
    if n_kings == 3 {
        return Ok(bid(7, trump, false, "King-ask: all 3 side kings → grand"));
    }
    for s in CDHS {
        if side_kings.contains(&s) {
            return Ok(bid(6, s, true, &format!("King-ask: showing {} king ({n_kings} total)", sc(s))));
        }
    }
    Ok(bid(6, trump, false, "King-ask: no side kings to show"))
}

pub fn _answer_queen_ask(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let calls = &state.bids;
    let n = calls.len();
    if n < 6 || !(calls[n - 5].1.is_pass && calls[n - 3].1.is_pass && calls[n - 1].1.is_pass) {
        return Ok(None);
    }
    let (ask, ans, rkc) = (&calls[n - 2].1, &calls[n - 4].1, &calls[n - 6].1);
    if !(calls[n - 6].0 == seat_partner(state.seat) && rkc.level == 4 && rkc.suit == Some(NOTRUMP) && _is_rkc_context(state, rkc)?) {
        return Ok(None);
    }
    let step = |s: Option<Suit>| match s {
        Some(CLUBS) => Some(DIAMONDS),
        Some(DIAMONDS) => Some(HEARTS),
        _ => None,
    };
    if !(ans.level == 5 && step(ans.suit).is_some() && ask.level == 5 && ask.suit == step(ans.suit)) {
        return Ok(None);
    }
    let t = _rkc_trump(state, Some(system))?;
    let Some(t) = t else { return Ok(None) };
    if !(t == HEARTS || t == SPADES) || Some(t) == ask.suit {
        return Ok(None);
    }
    let cand = if !flag(&e.has_queen, t) {
        bid(5, t, false, &format!("5{}: no trump queen (answer to the queen ask)", sc(t)))
    } else if t == HEARTS {
        bid(5, SPADES, true, "5S: trump queen (answer to the queen ask)")
    } else if _keycard_count(e, Some(t), Some(system)) == 0 {
        bid(5, t, false, &format!("5{}: trump queen but no keycard", sc(t)))
    } else {
        bid(5, NOTRUMP, true, "5NT: trump queen (answer to the queen ask)")
    };
    if_legal(state, cand)
}

pub fn _adv_2nt_ovc(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !(SW.ADV_2NT_W2 || SW.ADV_2NT_2C) {
        return Ok(None);
    }
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if state.opener_seat != Some(seat_next(state.seat))
        || op.level != 2
        || state.my_bids.iter().any(|b| !b.is_pass)
        || state.partner_bids.len() != 1
        || !_is_call(&state.partner_bids[0], 2, NOTRUMP)
        || state.bids.iter().filter(|(_, b)| !b.is_pass).count() != 2
        || state.bids.is_empty()
        || !state.bids.last().unwrap().1.is_pass
    {
        return Ok(None);
    }
    if SW.ADV_2NT_W2 && opt_in(op.suit, &[HEARTS, SPADES]) {
        if state.partner_bids[0].alert {
            return Ok(None);
        }
        let their = _their_system(state.seat, Some(system));
        if _strong_two(Some(op), their.as_ref()) {
            return Ok(None);
        }
        if e.hcp >= 8 {
            return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {} HCP opposite partner's natural 2NT over their weak two", e.hcp))));
        }
        return Ok(None);
    }
    if SW.ADV_2NT_2C && op.suit == Some(CLUBS) && sys_strong_club(_their_system(state.seat, Some(system)).as_ref()) {
        if e.suit_lengths[HEARTS as usize] >= 4 && e.hcp >= 9 {
            return Ok(Some(bid(
                4,
                HEARTS,
                false,
                &format!("4H: partner's 2NT over their natural 2C shows the red suits; four hearts, {} HCP", e.hcp),
            )));
        }
        let s_ = if e.suit_lengths[HEARTS as usize] >= e.suit_lengths[DIAMONDS as usize] { HEARTS } else { DIAMONDS };
        return Ok(Some(bid(3, s_, false, &format!("3{}: preference, partner's 2NT over their natural 2C shows the red suits", sc(s_)))));
    }
    Ok(None)
}

pub fn _adv_compete(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let Some((p, lvl, n)) = _adv_compete_spot(state, e, system)? else { return Ok(None) };
    let ok = if SW.ADV_COMPETE == 9 {
        lvl <= 5
    } else if SW.ADV_COMPETE == 1 {
        lvl <= 3 && lvl <= n + _adv_partner_len(state)? - 7 && !state.vulnerability.is_vulnerable(state.seat)
    } else {
        return Ok(None);
    };
    if !ok {
        return Ok(None);
    }
    let cand = bid(lvl, p, false, &format!("{lvl}{}: compete in partner's suit, {n} trumps, {} HCP", sc(p), e.hcp));
    if_legal(state, cand)
}

pub fn _learned_game_net(data_dir: &Path, state: &AuctionState, e: &HandEval, system: &BiddingSystem, out: &Bid) -> R {
    if !SW.GNET || !out.is_pass || state.opener_seat.is_none() {
        return Ok(None);
    }
    if SW.REOPEN_1NT && _partner_reopened_1nt(state) {
        return Ok(None);
    }
    let me = state.seat;
    let pd = seat_partner(me);
    if SW.S2_NO_NET && _strong_two(state.opening_bid.as_ref(), Some(system)) && (state.opener_seat == Some(me) || state.opener_seat == Some(pd)) {
        return Ok(None);
    }
    let bump = if _strong_club(system) { 0.0 } else { SW.GNET_21_PLUS };
    let ex = out.explanation.as_str();
    if ["Pass the single raise", "Decline the raise", "Opener's 3", "Pass opener's 3", "Pass the weak two: misfit"]
        .iter()
        .any(|p| ex.starts_with(p))
        || ex.contains("minimum after the 2NT ask")
        || (SW.P1C1D_NT_READ && ex.contains("(partner 0-7)"))
        || (SW.NT_OVC_16 && SW.NT_OVC_16_READ && ex.starts_with("Decline the invitation ("))
    {
        return Ok(None);
    }
    if _partnership_has_reached_game(state) {
        return Ok(None);
    }
    if !state.partner_bids.iter().any(|b| is_real(b) && b.suit.is_some()) {
        return Ok(None);
    }
    for b in state.my_bids.iter().chain(state.partner_bids.iter()) {
        if b.suit == Some(NOTRUMP) && b.level >= 4 {
            return Ok(None);
        }
    }
    let p_last = state.partner_bids.last().unwrap();
    if p_last.alert || p_last.is_double || p_last.is_redouble {
        return Ok(None);
    }
    if !state.bids.is_empty() && state.bids.last().unwrap().1.is_double {
        return Ok(None);
    }
    let pv = pm::partner_view(data_dir, state, &SysArg::Obj(system.clone()))?;
    let Some(pv) = pv else { return Ok(None) };
    let pmean = pv.get("hcp_mean").and_then(|v| v.as_f64()).ok_or("KeyError: 'hcp_mean'")?;
    let lens = pv.get("len_mean").and_then(|v| v.as_array()).ok_or("KeyError: 'len_mean'")?;
    let plen = |s: Suit| -> Result<f64, String> {
        lens.get(s as usize).and_then(|v| v.as_f64()).ok_or_else(|| "IndexError".to_string())
    };
    let plen_all = [plen(SPADES)?, plen(HEARTS)?, plen(DIAMONDS)?, plen(CLUBS)?];
    let ours = |s: Suit| state.suit_bid_by_me.contains(&s) || state.suit_bid_by_partner.contains(&s);
    let shape = e.doubletons + 2 * e.singletons + 3 * e.voids;
    let opp_suits = &state.suit_bid_by_opps;
    let tp = |m: Suit| e.hcp + if slg(e, m) >= 3 { shape } else { 0 };
    let why = format!("partner's calls show ~{:.0} HCP", pmean);
    for m in [SPADES, HEARTS] {
        let fit = slg(e, m) as f64 + plen_all[m as usize];
        if ours(m) && !opp_suits.contains(&m) && fit >= 7.8 && tp(m) as f64 + pmean >= SW.GNET_MAJOR + bump {
            let cand = bid(4, m, false, &format!("4{}: game values ({} TP, {}) and a {:.0}-card fit", sc(m), tp(m), why, fit));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    let unstopped = if crate::fixes::on("STOPPER_3NT") { _unbid_suits_unstopped(state, e) } else { vec![] };
    if !unstopped.is_empty() {
        for m in [SPADES, HEARTS] {
            let fit = slg(e, m) as f64 + plen_all[m as usize];
            if ours(m) && !opp_suits.contains(&m) && fit >= 7.0 && tp(m) as f64 + pmean >= SW.GNET_MAJOR + bump {
                let cand = bid(
                    4,
                    m,
                    false,
                    &format!("4{}: game values ({} TP, {}) and a {:.0}-card fit; no stopper in {} for 3NT", sc(m), tp(m), why, fit, sc(unstopped[0])),
                );
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
    }
    if e.hcp as f64 + pmean >= SW.GNET_NT + bump
        && opp_suits.iter().all(|&s| _has_stopper(e, s))
        && !([SPADES, HEARTS].iter().any(|&m| slg(e, m) as f64 + plen_all[m as usize] >= 7.8 && ours(m)))
    {
        let cand = bid(3, NOTRUMP, false, &format!("3NT: game values ({} HCP, {})", e.hcp, why));
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    for m in [DIAMONDS, CLUBS] {
        let fit = slg(e, m) as f64 + plen_all[m as usize];
        if ours(m) && !opp_suits.contains(&m) && fit >= 8.8 && tp(m) as f64 + pmean >= SW.GNET_MINOR + bump {
            let cand = bid(5, m, false, &format!("5{}: game values ({} TP, {}) and a {:.0}-card fit", sc(m), tp(m), why, fit));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    Ok(None)
}

pub fn _nt_slam_after_partner_nt(data_dir: &Path, state: &AuctionState, e: &HandEval, system: Option<&BiddingSystem>) -> R {
    let Some(system) = system else { return Ok(None) };
    if !SW.SLAM_NT_REBID {
        return Ok(None);
    }
    if !(e.is_balanced || e.is_semi_balanced) || _slam_already_explored(state) {
        return Ok(None);
    }
    if state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b| !b.is_pass) {
        return Ok(None);
    }
    let pv = pm::partner_view(data_dir, state, &SysArg::Obj(system.clone()))?;
    let p_last = state.partner_bids.last();
    let (lo, mean): (i64, f64);
    if let Some(pv) = pv {
        lo = pv.get("hcp").and_then(|v| v.as_array()).and_then(|a| a.get(1)).and_then(|v| v.as_i64()).ok_or("KeyError: 'hcp'")?;
        mean = pv.get("hcp_mean").and_then(|v| v.as_f64()).ok_or("KeyError: 'hcp_mean'")?;
    } else if _strong_club(system)
        && state.opening_bid.as_ref().is_some_and(|op| op.level == 1 && op.suit == Some(CLUBS))
        && state.opener_seat == Some(seat_partner(state.seat))
        && p_last.is_some_and(|p| p.level == 3 && p.suit == Some(NOTRUMP))
    {
        lo = 19;
        mean = 20.0;
    } else {
        return Ok(None);
    }
    let cand = if e.hcp + lo >= 33 {
        bid(6, NOTRUMP, false, &format!("Slam: {} opposite partner's NT rebid ({}+, combined {}+)", e.hcp, lo, e.hcp + lo))
    } else if e.hcp as f64 + mean >= 32.0 {
        bid(
            4,
            NOTRUMP,
            true,
            &format!("Quantitative 4NT: {} opposite partner's NT rebid (~{:.0}), bid 6NT with a maximum", e.hcp, mean),
        )
    } else {
        return Ok(None);
    };
    if_legal(state, cand)
}

pub fn _cue_continuation(state: &AuctionState, e: &HandEval, trump: Option<Suit>, system: Option<&BiddingSystem>) -> R {
    if !SW.CUE_CONT || state.partner_bids.is_empty() {
        return Ok(None);
    }
    let pl = state.partner_bids.last().unwrap();
    if pl.is_pass || pl.is_double || pl.is_redouble || pl.suit.is_none() {
        return Ok(None);
    }
    let me = state.seat;
    let pd = seat_partner(me);
    let ours = [me, pd];
    match &state.last_non_pass {
        Some((s, _)) if *s == pd => {}
        _ => return Ok(None),
    }
    let pls = pl.suit.unwrap();
    if state.suit_bid_by_me.contains(&pls) {
        return Ok(None);
    }
    if trump.is_none() && !(SW.CUE_CONT_ANY && system.is_some() && pl.level >= 4) {
        let first = state.bids.iter().position(|(s_, b_)| ours.contains(s_) && !b_.is_pass);
        match first {
            None => return Ok(None),
            Some(f) => {
                if state.bids[f..].iter().any(|(s_, b_)| !ours.contains(s_) && !b_.is_pass) {
                    return Ok(None);
                }
            }
        }
    }
    if state.my_bids.iter().chain(state.partner_bids.iter()).any(|b| b.level >= 6 && !b.is_pass && b.suit.is_some()) {
        return Ok(None);
    }
    let mut t_: Option<Suit> = trump;
    let ctx = derive_context(state, None)?;
    if t_.is_none() {
        if let Some(tr) = &ctx.trump {
            t_ = Some(tr.suit);
        }
    }
    let op = state.opening_bid.as_ref();
    let pb0 = state.partner_bids.first();
    let preempt = op.is_some_and(|op| {
        state.opener_seat == Some(me)
            && opt_in(op.suit, &[DIAMONDS, HEARTS, SPADES, CLUBS])
            && (op.level == 2 || op.level == 3)
            && !op.alert
            && !(op.level == 2 && op.suit == Some(CLUBS))
            && state.partner_bids.len() >= 2
            && pb0.unwrap().suit != op.suit
            && !(pb0.unwrap().suit == Some(NOTRUMP) && pb0.unwrap().level >= 3)
    });
    if t_.is_none() && preempt {
        t_ = op.unwrap().suit;
    }
    if t_.is_none() && SW.CUE_CONT_FIT {
        let mine: Vec<Option<Suit>> =
            state.my_bids.iter().filter(|b| !matches!(b.suit, None | Some(NOTRUMP)) && !b.alert).map(|b| b.suit).collect();
        let n = state.partner_bids.len();
        let both: Vec<Option<Suit>> = state.partner_bids[..n - 1]
            .iter()
            .filter(|b| b.suit.is_some() && mine.contains(&b.suit) && !b.alert)
            .map(|b| b.suit)
            .collect();
        if let Some(l) = both.last() {
            t_ = *l;
        }
    }
    if t_.is_none() && SW.CUE_CONT_RKCT && system.is_some() {
        let t = _rkc_trump(state, system)?;
        if t.is_some()
            && op.is_some_and(|op| {
                state.opener_seat == Some(pd)
                    && op.suit == t
                    && (op.level == 2 || op.level == 3)
                    && !op.alert
                    && !(op.level == 2 && op.suit == Some(CLUBS))
            })
        {
            t_ = t;
        }
    }
    if t_.is_none() && SW.CUE_CONT_ANY && system.is_some() && pl.level >= 4 {
        let mut t = _rkc_trump(state, system)?;
        let opb = state.opening_bid.as_ref();
        let pnb: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass).collect();
        if opb.is_some_and(|opb| {
            state.opener_seat == Some(me)
                && opb.level == 1
                && opt_in(opb.suit, &[HEARTS, SPADES])
                && !pnb.is_empty()
                && pnb[0].alert
                && pnb[0].level == 3
                && opt_in(pnb[0].suit, &[CLUBS, DIAMONDS])
        }) {
            t = opb.unwrap().suit;
        }
        let bergen = opb.is_some_and(|opb| t == opb.suit && !pnb.is_empty() && pnb[0].alert && pnb[0].level == 3);
        let np = state.partner_bids.len();
        let by_p = &state.suit_bid_by_partner;
        let by_p_but_last: &[Suit] = if by_p.is_empty() { &[] } else { &by_p[..by_p.len() - 1] };
        let natural_game = pl.level == 4
            && opt_in(pl.suit, &[HEARTS, SPADES])
            && !t.is_some_and(|t| by_p.contains(&t))
            && !bergen
            && !by_p_but_last.contains(&pls)
            && !state
                .my_bids
                .iter()
                .chain(state.partner_bids[..np - 1].iter())
                .any(|b_| b_.level >= 4 && b_.suit.is_some());
        if let Some(t) = t {
            if t != NOTRUMP
                && t != pls
                && (state.suit_bid_by_me.contains(&t) || by_p.contains(&t))
                && !state.suit_bid_by_opps.contains(&t)
                && pls != NOTRUMP
                && !natural_game
                && pnb.len() >= 2
            {
                t_ = Some(t);
            }
        }
    }
    let Some(tt) = t_ else { return Ok(None) };
    if tt == NOTRUMP || pls == tt {
        return Ok(None);
    }
    if pls == NOTRUMP {
        if pl.level != 5 {
            return Ok(None);
        }
        let tops = flag(&e.has_ace, tt) as i64 + flag(&e.has_king, tt) as i64 + flag(&e.has_queen, tt) as i64;
        let cand = bid(
            if tops >= 2 { 7 } else { 6 },
            tt,
            false,
            &format!("Grand slam force: {tops} of the top three {} honours", sc(tt)),
        );
        return if_legal(state, cand);
    }
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass && !b.is_double).collect();
    let i_cued = trump.is_none()
        && (ctx.trump.is_some() || SW.CUE_CONT_RKCT)
        && !mine.is_empty()
        && mine.last().unwrap().level >= 4
        && mine.last().unwrap().suit != Some(tt)
        && mine.last().unwrap().suit != Some(NOTRUMP);
    let np = state.partner_bids.len();
    if state.partner_bids[..np - 1].iter().filter(|b| !b.is_pass).any(|b| b.suit == Some(pls))
        && !i_cued
        && !(SW.OVC_CUE2 && state.suit_bid_by_opps.contains(&pls))
    {
        return Ok(None);
    }
    if pl.level < 4 && !preempt && trump.is_none() {
        return Ok(None);
    }
    let mut signoff = _cheapest_level_over_auction(state, tt)?;
    let game: i64 = if tt == HEARTS || tt == SPADES { 4 } else { 5 };
    if pl.level >= 4 {
        let mut xs: Vec<(i64, i64, Suit)> = Vec::new();
        for x in CDHS {
            if x != tt && x != pls && flag(&e.has_ace, x) {
                xs.push((_cheapest_level_over_auction(state, x)?, rk(x)?, x));
            }
        }
        xs.sort_by_key(|&(a, b, _)| (a, b));
        for (lvl, rx, x) in xs {
            let rt = rk(tt)?;
            let below_game = lvl < game || (lvl == game && rx < rt);
            if below_game && (lvl < signoff || (lvl == signoff && rx < rt)) {
                let cand = bid(lvl, x, false, &format!("Cue-bid: ace of {} (partner's {}{} is a cue)", sc(x), pl.level, sc(pls)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
        signoff = signoff.max(game);
    }
    if signoff > 6 {
        return Ok(None);
    }
    if SW.CUE_4NT_1C && signoff == 5 && pl.level == 4 && SHDC.iter().any(|&x| flag(&e.has_ace, x)) {
        let opb = state.opening_bid.as_ref();
        if let Some(opb) = opb {
            if state.opener_seat == Some(pd) && _is_call(opb, 1, CLUBS) && system.is_some_and(_strong_club) && trump.is_none() {
                let ask = bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!("4NT: keycard ask over partner's {}{} cue (trump {})", pl.level, sc(pls), sc(tt)),
                );
                if legal(state, &ask)? {
                    return Ok(Some(ask));
                }
            }
        }
    }
    let cand = bid(
        signoff,
        tt,
        false,
        &format!("{signoff}{}: back to trumps over partner's forcing {}{}", sc(tt), pl.level, sc(pls)),
    );
    if_legal(state, cand)
}

pub fn _stayman_responder_rebid(state: &AuctionState, e: &HandEval, opener_rebid: &Bid, system: Option<&BiddingSystem>) -> Result<Bid, String> {
    let hcp = e.hcp;
    if opener_rebid.level == 2 && opener_rebid.suit == Some(NOTRUMP) && system.is_some_and(|s| s.has("nt.stayman_2nt_with_both_majors")) {
        let t = _nt_response_thresholds(NtSys::Plain(system.unwrap()));
        let m = if e.suit_lengths[SPADES as usize] >= e.suit_lengths[HEARTS as usize] { SPADES } else { HEARTS };
        if e.suit_lengths[m as usize] >= 4 {
            if hcp >= t.game_lo {
                return Ok(bid(4, m, false, &format!("4{}: fit with partner's both majors ({hcp} HCP)", sc(m))));
            }
            if hcp >= t.invite_lo {
                return Ok(bid(3, m, false, &format!("3{}: fit, invitational ({hcp} HCP)", sc(m))));
            }
            return Ok(passb("Pass 2NT: weak (garbage Stayman)"));
        }
        if hcp >= t.game_lo {
            return Ok(bid(3, NOTRUMP, false, "3NT: no major fit"));
        }
        return Ok(passb("Pass 2NT: no major fit, invitational"));
    }
    let ntsys = system.map(NtSys::Plain);
    let l = &e.suit_lengths;
    if opener_rebid.suit == Some(DIAMONDS) {
        if hcp <= 7 {
            return Ok(passb("Stayman, no fit, weak — pass 2D? actually 2D is artificial"));
        }
        if hcp >= 10 && l[SPADES as usize] >= 5 && l[HEARTS as usize] == 4 {
            return Ok(bid(3, HEARTS, true, "Smolen: shows 5 spades, 4 hearts"));
        }
        if hcp >= 10 && l[HEARTS as usize] >= 5 && l[SPADES as usize] == 4 {
            return Ok(bid(3, SPADES, true, "Smolen: shows 5 hearts, 4 spades"));
        }
        if _nt_top_inv_game(state, hcp, ntsys) {
            return Ok(bid(3, NOTRUMP, false, &format!("To-play game: {hcp} HCP, top of the invitational range")));
        }
        if (8..=9).contains(&hcp) {
            return Ok(bid(2, NOTRUMP, false, "Invitational"));
        }
        if hcp >= 10 {
            return Ok(bid(3, NOTRUMP, false, "To-play game"));
        }
        return Ok(passb(""));
    }
    if opt_in(opener_rebid.suit, &[HEARTS, SPADES]) {
        let major = opener_rebid.suit.unwrap();
        let mut fit = slg(e, major);
        let is_smolen_continuation = state.my_bids.len() >= 2
            && state.my_bids[1].level == 3
            && opt_in(state.my_bids[1].suit, &[HEARTS, SPADES])
            && opener_rebid.level == 3;
        if fit >= 4 || is_smolen_continuation {
            if is_smolen_continuation && fit < 4 {
                fit = slg(e, major);
            }
            let _ = fit;
            let is_2nt_opening = state.opening_bid.as_ref().is_some_and(|o| o.level == 2 && o.suit == Some(NOTRUMP));
            let nt_min = if is_2nt_opening {
                system.map_or(20, |s| s.two_nt_min_hcp)
            } else {
                system.map_or(15, |s| s.one_nt_min_hcp)
            };
            let mut slam_threshold = (32 - nt_min).max(0);
            if is_smolen_continuation {
                slam_threshold = (32 - nt_min - 5).max(0);
            }
            if hcp >= slam_threshold {
                if let Some(cb) = _maybe_initiate_cuebid(state, e, major)? {
                    return Ok(cb);
                }
                return Ok(bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!(
                        "Blackwood: slam try, 4-4 {} fit found via Stayman, {hcp} HCP (threshold {slam_threshold} for {nt_min}+ NT)",
                        sc(major)
                    ),
                ));
            }
            if hcp >= 10 {
                return Ok(bid(4, major, false, "Game in major fit"));
            }
            if (8..=9).contains(&hcp) {
                return Ok(bid(3, major, false, "Invitational major raise"));
            }
            return Ok(bid(2, major, false, "Sign off"));
        }
        if _nt_top_inv_game(state, hcp, ntsys) {
            return Ok(bid(3, NOTRUMP, false, &format!("No fit, game: {hcp} HCP, top of the invitational range")));
        }
        if hcp >= 10 {
            return Ok(bid(3, NOTRUMP, false, "No fit, game values"));
        }
        if (8..=9).contains(&hcp) {
            return Ok(bid(2, NOTRUMP, false, "No fit, invitational"));
        }
        return Ok(passb(""));
    }
    if opener_rebid.level == 3 && opener_rebid.suit == Some(NOTRUMP) && !_slam_already_explored(state) {
        let nt_min = system.map_or(15, |s| s.one_nt_min_hcp);
        let pts = hcp + SHDC.iter().filter(|&&s| slg(e, s) >= 5 && shg(e, s) >= 7).count() as i64;
        if nt_min + pts >= 33 {
            return Ok(bid(6, NOTRUMP, false, &format!("6NT: {pts} points opposite {nt_min}+ NT, no fit")));
        }
        if nt_min + pts >= 31 {
            return Ok(bid(4, NOTRUMP, true, &format!("Quantitative 4NT: {pts} points opposite {nt_min}+ NT, no fit")));
        }
        return Ok(passb("Opener's 3NT, no slam values"));
    }
    Ok(passb(""))
}

pub fn _respond_to_partner_opening(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or("AttributeError: 'NoneType' object has no attribute 'level'")?;
    let rho_intervened = !state.rho_bids.is_empty();
    let l = &e.suit_lengths;
    let three_suiter = system.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter"));

    if system.strong_open_call == "1C" {
        if op.level == 1 && op.suit == Some(CLUBS) && state.partner_bids.len() == 1 {
            if rho_intervened {
                return _respond_to_precision_1c_competitive(state, e, system);
            }
            if _has_switch_1c(system) && e.is_balanced && e.hcp >= 14 {
                if l[HEARTS as usize] >= 5 {
                    return Ok(bid(1, HEARTS, true, "Precision: 8+ HCP, 5+ hearts"));
                }
                if l[SPADES as usize] >= 5 {
                    return Ok(bid(1, SPADES, true, "Precision: 8+ HCP, 5+ spades"));
                }
                return Ok(bid(1, NOTRUMP, true, "Precision: 8+ balanced"));
            }
            return _respond_to_precision_1c(state, e);
        }
        if op.level == 1 && op.suit == Some(CLUBS) && state.partner_bids.len() >= 2 {
            if let Some(r) = _after_precision_1c_rebid_over_pass(state, e)? {
                return Ok(r);
            }
        }
        if op.level == 2 && op.suit == Some(CLUBS) {
            return _respond_to_precision_2c(state, e);
        }
        if op.level == 2 && op.suit == Some(DIAMONDS) && !rho_intervened && three_suiter {
            return _respond_to_precision_2d(state, e, system);
        }
        if op.level == 2 && op.suit == Some(DIAMONDS) && rho_intervened && state.partner_bids.len() == 1 && three_suiter {
            let rb: Vec<&Bid> = state.rho_bids.iter().filter(|b| !b.is_pass).collect();
            if !rb.is_empty() && rb.last().unwrap().is_double {
                if l[DIAMONDS as usize] >= 4 && e.hcp >= 8 {
                    return Ok(Bid {
                        is_redouble: true,
                        explanation: "2D three-suiter doubled: XX, diamonds and values to defend".to_string(),
                        ..Default::default()
                    });
                }
                let m = if l[SPADES as usize] >= l[HEARTS as usize] { SPADES } else { HEARTS };
                let lvl = if e.hcp >= 9 && l[m as usize] >= 4 { 3 } else { 2 };
                return Ok(bid(lvl, m, false, &format!("2D three-suiter doubled: {}-card {}", l[m as usize], sc(m))));
            }
            return Ok(passb("2D three-suiter, they bid: nothing to add"));
        }
        if op.level == 4 && opt_in(op.suit, &[CLUBS, DIAMONDS]) && state.partner_bids.len() == 1 && system.has("open.4minor.south_african_texas") {
            let m = if op.suit == Some(CLUBS) { HEARTS } else { SPADES };
            let cand = bid(4, m, false, &format!("Complete NAMYATS: 4{}", sc(m)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if op.level == 1 && op.suit == Some(DIAMONDS) {
            if rho_intervened {
                return _respond_to_minor_competitive(state, e, system);
            }
            return _respond_to_precision_1d(state, e);
        }
    }

    if op.level == 1 && op.suit == Some(NOTRUMP) {
        if rho_intervened {
            return _respond_to_1nt_competitive(state, e, system);
        }
        return Ok(_respond_to_1nt(e, NtSys::Plain(system)));
    }
    if op.level == 2 && op.suit == Some(NOTRUMP) {
        return Ok(_respond_to_2nt(e, NtSys::Plain(system)));
    }
    if op.level == 2 && op.suit == Some(CLUBS) {
        if rho_intervened && e.hcp <= 7 {
            return Ok(passb("2C-(overcall): pass = waiting, weak"));
        }
        if !rho_intervened && system.has("resp.strong_2c.2d_negative") {
            return Ok(_respond_to_strong_2c_neg2d(e));
        }
        return Ok(_respond_to_strong_2c(e));
    }
    if op.level == 2 && opt_in(op.suit, &[HEARTS, SPADES, DIAMONDS]) {
        return _respond_to_weak_two(state, e, system);
    }
    if op.level >= 3 && op.suit.is_some() && op.suit != Some(NOTRUMP) {
        return _respond_to_preempt(state, e);
    }
    if op.level == 1 && opt_in(op.suit, &[CLUBS, DIAMONDS]) {
        if rho_intervened {
            return _respond_to_minor_competitive(state, e, system);
        }
        return _respond_to_minor(state, e, system);
    }
    if op.level == 1 && opt_in(op.suit, &[HEARTS, SPADES]) {
        if rho_intervened {
            return _respond_to_major_competitive(state, e, system);
        }
        return _respond_to_major(state, e, system);
    }
    Ok(passb(""))
}

const ATTR: &str = "AttributeError: 'NoneType' object has no attribute 'suit'";

pub fn _generic_responder_rebid(
    data_dir: &Path,
    state: &AuctionState,
    e: &HandEval,
    opener_rebid: &Bid,
    system: Option<&BiddingSystem>,
) -> Result<Bid, String> {
    let hcp = e.hcp;
    let op = state.opening_bid.as_ref();
    let me = state.seat;
    let pd = seat_partner(me);
    let opx = || -> Result<&Bid, String> { op.ok_or_else(|| ATTR.to_string()) };
    let l = &e.suit_lengths;
    let lg = |s: Option<Suit>| s.map_or(0, |s| slg(e, s));
    let my0 = state.my_bids.first();
    let my_last = state.my_bids.last();

    if let Some(op) = op {
        if op.level == 1
            && opener_rebid.level == 3
            && opener_rebid.suit == op.suit
            && my0.is_some_and(|m| m.level == 1 && !matches!(m.suit, None | Some(NOTRUMP)))
            && !_slam_already_explored(state)
        {
            let fit = lg(op.suit);
            if hcp >= 8 {
                let combined = hcp + 16;
                if combined >= 33 && fit >= 3 {
                    return Ok(bid(
                        4,
                        NOTRUMP,
                        true,
                        &format!("RKC: opener jump-rebid + {fit}-card support, {hcp} HCP ({combined}+ combined)"),
                    ));
                }
                if e.is_balanced {
                    return Ok(bid(3, NOTRUMP, false, &format!("3NT: game over opener's jump-rebid ({hcp} HCP)")));
                }
                if fit >= 3 && opt_in(op.suit, &[CLUBS, DIAMONDS]) {
                    let s = op.suit.unwrap();
                    return Ok(bid(5, s, false, &format!("5{}: game raise of opener's jump-rebid ({hcp} HCP)", sc(s))));
                }
                return Ok(bid(3, NOTRUMP, false, &format!("3NT: forced game over opener's jump-rebid ({hcp} HCP)")));
            }
        }
    }

    if let Some(op) = op {
        if op.level == 1
            && opt_in(op.suit, &[HEARTS, SPADES])
            && state.my_bids.len() >= 2
            && my0.unwrap().level == 2
            && !(my0.unwrap().suit.is_none() || my0.unwrap().suit == Some(NOTRUMP) || my0.unwrap().suit == op.suit)
            && my_last.unwrap().level == 2
            && my_last.unwrap().suit == Some(NOTRUMP)
            && opener_rebid.level == 3
            && opener_rebid.suit == op.suit
        {
            let fit = lg(op.suit);
            if fit >= 2 {
                let s = op.suit.unwrap();
                return Ok(bid(
                    4,
                    s,
                    false,
                    &format!("4{}: preference to opener's 3-times-bid major (2+ support, GF context after 2/1 + 2NT relay)", sc(s)),
                ));
            }
        }
    }

    if let Some(op) = op {
        if op.level == 2
            && op.suit == Some(NOTRUMP)
            && my0.is_some_and(|m| m.level == 3 && opt_in(m.suit, &[DIAMONDS, HEARTS]))
            && opener_rebid.level == 3
            && opt_in(opener_rebid.suit, &[HEARTS, SPADES])
        {
            let transfer_major = opener_rebid.suit.unwrap();
            let nt_min = system.map_or(20, |s| s.two_nt_min_hcp);
            let combined_min = hcp + nt_min;
            if combined_min >= 37 {
                return Ok(bid(
                    7,
                    transfer_major,
                    false,
                    &format!("7{} count after 2NT-transfer: {hcp}+{nt_min}+ ≥ 37 combined", sc(transfer_major)),
                ));
            }
            if combined_min >= 33 {
                if slg(e, transfer_major) >= 6 {
                    if let Some(cb) = _maybe_initiate_cuebid(state, e, transfer_major)? {
                        return Ok(cb);
                    }
                    return Ok(bid(
                        4,
                        NOTRUMP,
                        true,
                        &format!("RKC: 2NT-transfer + 6+{} + {hcp} HCP ({combined_min}+ combined)", sc(transfer_major)),
                    ));
                }
                return Ok(bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!("Quant 4NT: 2NT-transfer + 5+{} + {hcp} HCP ({combined_min}+ combined)", sc(transfer_major)),
                ));
            }
            if SW.NT2_XFER_CONT && combined_min >= 24 && slg(e, transfer_major) == 5 && l.iter().copied().min().unwrap() >= 2 {
                let cand = bid(3, NOTRUMP, false, &format!("3NT: choice of games, five {} ({hcp} HCP)", sc(transfer_major)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if combined_min >= (if SW.NT2_XFER_CONT { 24 } else { 26 }) {
                return Ok(bid(
                    4,
                    transfer_major,
                    false,
                    &format!("4{}: game after 2NT-transfer accept ({hcp} HCP)", sc(transfer_major)),
                ));
            }
        }
    }

    if let Some(sys) = system {
        if sys.has("resp.major.forcing_1nt") {
            let ops = opx()?.suit;
            if opt_in(ops, &[HEARTS, SPADES])
                && my0.is_some_and(|m| m.level == 1 && m.suit == Some(NOTRUMP))
                && opener_rebid.level == 2
                && opener_rebid.suit == ops
            {
                let fit = lg(ops);
                let s = ops.unwrap();
                if fit >= 3 {
                    if hcp >= 10 {
                        return Ok(bid(
                            4,
                            s,
                            false,
                            &format!("2/1 forcing-1NT follow-up: 4{} game with {hcp} HCP + {fit}-card fit", sc(s)),
                        ));
                    }
                    if hcp >= 8 {
                        return Ok(bid(3, s, false, &format!("2/1 forcing-1NT follow-up: 3{} invitational", sc(s))));
                    }
                }
            }
        }
    }

    if let Some(sys) = system {
        if sys.one_major_card_min <= 4 && !sys.has("resp.major.forcing_1nt") {
            let ops = opx()?.suit;
            if opt_in(ops, &[HEARTS, SPADES])
                && my0.is_some_and(|m| m.level == 2 && opt_in(m.suit, &[CLUBS, DIAMONDS]))
                && opener_rebid.level == 2
                && opener_rebid.suit == ops
            {
                let fit = lg(ops);
                let s = ops.unwrap();
                if fit >= 3 {
                    return Ok(bid(
                        3,
                        s,
                        false,
                        &format!(
                            "Acol preference: 3{} after natural 2-of-minor + opener's major rebid ({hcp} HCP, {fit}-card fit)",
                            sc(s)
                        ),
                    ));
                }
            }
        }
    }

    if let Some(sys) = system {
        if sys.has("gen.new_minor_forcing") {
            let ops = opx()?.suit;
            if opt_in(ops, &[CLUBS, DIAMONDS])
                && state.my_bids.len() >= 2
                && opt_in(my0.unwrap().suit, &[HEARTS, SPADES])
                && my0.unwrap().level == 1
            {
                let my_major = my0.unwrap().suit;
                let my_nmf = &state.my_bids[1];
                let nmf_minor = if ops == Some(DIAMONDS) { CLUBS } else { DIAMONDS };
                if my_nmf.level == 2 && my_nmf.suit == Some(nmf_minor) {
                    return Ok(_nmf_responder_rebid(e, opener_rebid, my_major));
                }
            }
        }
    }

    if opener_rebid.level == 1 && opener_rebid.suit == Some(NOTRUMP) {
        let (rb_lo, rb_hi) = match (system, op) {
            (Some(s), Some(o)) if o.suit != Some(NOTRUMP) => s.rebid_one_nt_range,
            _ => (12, 14),
        };
        let sh = 14 - rb_hi;
        if hcp <= 7 + sh {
            return Ok(passb(""));
        }
        let nmf_available = match system {
            Some(sys) if sys.has("gen.new_minor_forcing") => {
                opt_in(opx()?.suit, &[CLUBS, DIAMONDS]) && my_last.is_some_and(|m| m.level == 1 && opt_in(m.suit, &[HEARTS, SPADES]))
            }
            _ => false,
        };
        let my_m0: Option<Suit> = my_last.and_then(|m| m.suit);
        if SW.RESP_LONG_M
            && opt_in(my_m0, &[HEARTS, SPADES])
            && state.my_bids.len() == 1
            && !state.opp_overcalled
            && lg(my_m0) >= 7
            && (9..=15).contains(&hcp)
        {
            let m = my_m0.unwrap();
            let cand = bid(4, m, false, &format!("4{}: {}-card suit opposite the 1NT rebid", sc(m), l[m as usize]));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if SW.RESP_6M_GAME
            && opt_in(my_m0, &[HEARTS, SPADES])
            && state.my_bids.len() == 1
            && opt_in(opx()?.suit, &[CLUBS, DIAMONDS])
            && !state.opp_overcalled
            && lg(my_m0) == 6
            && 11 + sh <= hcp
            && hcp <= 15 + sh
            && slg(e, if my_m0 == Some(HEARTS) { SPADES } else { HEARTS }) <= 3
        {
            let m = my_m0.unwrap();
            let cand = bid(4, m, false, &format!("4{}: six-card suit and game values opposite the 1NT rebid", sc(m)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if nmf_available
            && (lg(my_last.unwrap().suit) >= 5 && hcp >= 11 + sh
                || (l[SPADES as usize] >= 4 && l[HEARTS as usize] >= 4 && 11 + sh <= hcp && hcp <= 12 + sh))
        {
            let nmf_minor = if opx()?.suit == Some(DIAMONDS) { CLUBS } else { DIAMONDS };
            return Ok(bid(2, nmf_minor, true, &format!("New Minor Forcing 2{}: asks about major fit", sc(nmf_minor))));
        }
        if 8 + sh <= hcp && hcp <= 10 + sh && lg(opx()?.suit) >= 5 {
            return Ok(bid(2, opx()?.suit.unwrap(), false, "6-9 rebid in opener's suit (NMF substitute)"));
        }
        if hcp == 10 + sh {
            if SW.INV10_PASS {
                return Ok(passb(&format!("Pass 1NT: {hcp} HCP opposite {rb_lo}-{rb_hi}, no game")));
            }
            return Ok(bid(2, NOTRUMP, false, &format!("Invitational raise ({hcp} HCP opposite {rb_lo}-{rb_hi})")));
        }
        let my_m: Option<Suit> = my_last.and_then(|m| m.suit);
        if SW.RESP_LONG_M && opt_in(my_m, &[HEARTS, SPADES]) && state.my_bids.len() == 1 && !state.opp_overcalled {
            let lm = lg(my_m);
            if lm >= 6 && hcp <= 9 + sh {
                let m = my_m.unwrap();
                let cand = bid(2, m, false, &format!("2{}: {lm}-card suit, sign-off over 1NT", sc(m)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        if hcp <= 9 + sh {
            return Ok(passb(&format!("Pass 1NT: {hcp} HCP opposite {rb_lo}-{rb_hi}")));
        }
        if hcp + rb_lo >= 32 {
            return Ok(bid(6, NOTRUMP, false, &format!("Slam values opposite {rb_lo}-{rb_hi} NT ({hcp}+{rb_lo} ≥ 32)")));
        }
        if hcp >= 18 + sh {
            return Ok(bid(4, NOTRUMP, true, &format!("Quantitative slam invite ({hcp} opposite {rb_lo}-{rb_hi})")));
        }
        if hcp >= 11 + sh {
            return Ok(bid(3, NOTRUMP, false, "Game values (3NT)"));
        }
        return Ok(passb(""));
    }

    if opener_rebid.level >= 2 && opener_rebid.suit == Some(NOTRUMP) {
        let op2 = state.opening_bid.as_ref();
        if SW.S2C_3NT_26
            && SW.KOKISH_21
            && SW.KOKISH_21C
            && system.is_some_and(|s| s.name == "TwoOverOne")
            && op2.is_some_and(|o| _is_call(o, 2, CLUBS))
            && _is_call(opener_rebid, 3, NOTRUMP)
            && state.partner_bids.len() == 2
        {
            let m0 = my0.ok_or("IndexError: list index out of range")?;
            let np: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
            if np.len() == 1 && *np[0] == *m0 && _is_call(m0, 2, DIAMONDS) && !state.opp_overcalled {
                if hcp >= 7 {
                    return Ok(bid(6, NOTRUMP, false, &format!("6NT: {hcp} opposite 2C-2D-3NT (26+)")));
                }
                if hcp >= 5 {
                    return Ok(bid(4, NOTRUMP, true, &format!("4NT: {hcp} opposite 2C-2D-3NT (26+), quantitative")));
                }
            }
        }
        if let Some(r) = _nt_slam_after_partner_nt(data_dir, state, e, system)? {
            return Ok(r);
        }
        let op_ = state.opening_bid.as_ref();
        if SW.NT_1C1D2N
            && opener_rebid.level == 2
            && sys_strong_club(system)
            && op_.is_some_and(|o| o.level == 1 && o.suit == Some(CLUBS))
            && my0.is_some_and(|m| m.level == 1 && m.suit == Some(DIAMONDS))
            && (hcp >= 4 || (hcp >= 2 && l.iter().copied().max().unwrap() >= 6))
        {
            return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} opposite 1C-1D-2NT (20-24)")));
        }
        if SW.NT_REBID_4M
            && sys_strong_club(system)
            && _is_call(opener_rebid, 2, NOTRUMP)
            && op.is_some_and(|o| o.level == 1 && opt_in(o.suit, &[HEARTS, SPADES]))
            && state.opener_seat == Some(pd)
            && _uncontested(state)
            && state.my_bids.iter().filter(|b| !b.is_pass).count() == 1
            && state.partner_bids.iter().filter(|b| !b.is_pass).count() == 2
        {
            let o = op.unwrap();
            let r1 = state.my_bids.iter().find(|b| !b.is_pass).unwrap();
            if r1.level == 2 && !(r1.suit.is_none() || r1.suit == Some(NOTRUMP) || r1.suit == o.suit) && lg(o.suit) >= 4 {
                let s = o.suit.unwrap();
                return Ok(bid(4, s, false, &format!("4{}: four-card support for partner's major over the 2NT rebid", sc(s))));
            }
        }
        if hcp >= 8 && opener_rebid.level == 2 {
            return Ok(bid(3, NOTRUMP, false, "To-play"));
        }
        return Ok(passb("Partner's NT rebid: no game or slam move"));
    }

    if let Some(op) = op {
        if opt_in(op.suit, &[HEARTS, SPADES, DIAMONDS, CLUBS])
            && opener_rebid.suit == op.suit
            && opener_rebid.level == 3
            && my0.is_some_and(|m| m.suit == op.suit && m.level == 2)
            && op.level == 1
        {
            let s = op.suit.unwrap();
            let idx_mine = state.bids.iter().position(|(s_, b)| *s_ == me && !b.is_pass).ok_or("StopIteration")?;
            let contested = state.bids[idx_mine..].iter().any(|(s_, b)| *s_ != me && *s_ != pd && !b.is_pass);
            if contested {
                if state.last_non_pass.as_ref().is_some_and(|(ls, _)| *ls != pd) {
                    if opt_in(op.suit, &[HEARTS, SPADES]) && slg(e, s) >= 4 && hcp >= 8 {
                        let cand = bid(4, s, false, &format!("4{}: 4 trumps, top of the raise, compete", sc(s)));
                        if legal(state, &cand)? {
                            return Ok(cand);
                        }
                    }
                    return Ok(passb("Let partner's competitive decision stand"));
                }
                return Ok(passb(&format!("Pass partner's competitive 3{}", sc(s))));
            }
            let shape = slg(e, s) >= 4 || e.singletons >= 1 || e.voids >= 1;
            if opt_in(op.suit, &[HEARTS, SPADES]) && (hcp >= 7 || (hcp >= 6 && shape)) {
                return Ok(bid(4, s, false, &format!("Accept game try: upper range ({hcp} HCP)")));
            }
            return Ok(passb(&format!("Decline game try: minimum raise ({hcp} HCP)")));
        }
    }

    if opener_rebid.suit.is_some()
        && !state.suit_bid_by_me.is_empty()
        && opener_rebid.suit == state.suit_bid_by_me.last().copied()
        && !(op.is_some_and(|o| opener_rebid.suit == o.suit))
    {
        let major = opener_rebid.suit.unwrap();
        if opener_rebid.level == 2 && slg(e, major) >= 4 {
            if hcp >= 17 {
                if let Some(cb) = _maybe_initiate_cuebid(state, e, major)? {
                    return Ok(cb);
                }
                return Ok(bid(4, NOTRUMP, true, "RKC: 17+ HCP + 4+ trumps after partner's raise (slam zone)"));
            }
            if SW.RAISE_TRY_2NT
                && (major == HEARTS || major == SPADES)
                && slg(e, major) == 4
                && (10..=16).contains(&hcp)
                && op.is_some_and(|o| o.level == 1)
            {
                let o = op.unwrap();
                let sys = system.ok_or("AttributeError: 'NoneType' object has no attribute 'strong_open_call'")?;
                if !(sys.strong_open_call == "1C" && o.suit == Some(CLUBS))
                    && !state.bids.iter().any(|(s_, b_)| *s_ != me && *s_ != pd && !b_.is_pass)
                {
                    if sys.strong_open_call == "1C" && hcp <= 11 {
                        return Ok(passb(&format!("Pass the raise: 4 trumps, {hcp} HCP opposite a limited opener")));
                    }
                    let game_min = if sys.strong_open_call == "1C" { 14 } else { 13 };
                    if crate::fixes::bid_24r2() && hcp >= game_min {
                        return Ok(bid(
                            4,
                            major,
                            false,
                            &format!("4{}: game opposite partner's raise (4 trumps, {hcp} HCP: game even opposite a minimum)", sc(major)),
                        ));
                    }
                    return Ok(bid(2, NOTRUMP, false, &format!("2NT: game try after the raise (4 trumps, {hcp} HCP)")));
                }
            }
            if hcp >= 10 {
                return Ok(bid(4, major, false, "Game raise after partner's support"));
            }
            if hcp >= 7 && slg(e, major) >= 5 && (e.singletons >= 1 || e.voids >= 1) && (major == HEARTS || major == SPADES) {
                return Ok(bid(3, major, false, &format!("3{}: invite, {hcp} HCP + 5 trumps + shortness", sc(major))));
            }
        }
        if opener_rebid.level == 2 && (major == HEARTS || major == SPADES) && slg(e, major) >= 6 && (e.voids >= 1 || e.singletons >= 1) && hcp >= 8 {
            return Ok(bid(
                4,
                major,
                false,
                &format!("4{}: 6+ trumps + shape ({hcp} HCP, void/singleton compensates)", sc(major)),
            ));
        }
        if opener_rebid.level == 3
            && (major == HEARTS || major == SPADES)
            && !(SW.JR_ONE_LEVEL && !state.my_bids.iter().any(|b_| b_.level == 1 && b_.suit == Some(major)))
        {
            let after_strong_2c = op.is_some_and(|o| o.level == 2 && o.suit == Some(CLUBS) && o.alert);
            let slam_threshold = if after_strong_2c { 6 } else { 15 };
            if hcp >= slam_threshold && slg(e, major) >= 5 {
                if let Some(cb) = _maybe_initiate_cuebid(state, e, major)? {
                    return Ok(cb);
                }
                return Ok(bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!(
                        "RKC after opener's jump-raise: {hcp} HCP + {}-card {}, slam zone (combined ≥ 31)",
                        slg(e, major),
                        sc(major)
                    ),
                ));
            }
            if SW.JUMPRAISE_GATE {
                let mine_n = state.my_bids.iter().filter(|b_| !b_.is_pass).count();
                let pn: Vec<&Bid> = state.partner_bids.iter().filter(|b_| !b_.is_pass).collect();
                let raised = pn.len() >= 2 && pn[pn.len() - 2].suit == Some(major);
                if mine_n >= 2 && raised {
                    return Ok(passb(&format!("Opener's 3{} declined my try", sc(major))));
                }
            }
            if SW.JR_CUE
                && hcp >= 12
                && !state.opp_overcalled
                && opener_rebid.level == 3
                && state.my_bids.iter().any(|b_| b_.level == 1 && b_.suit == Some(major))
            {
                let ctl: Vec<Suit> = CDHS.iter().copied().filter(|&s| s != major && (flag(&e.has_ace, s) || flag(&e.has_king, s))).collect();
                let mut order: Vec<(i64, Suit)> = Vec::new();
                if rk(SPADES)? > rk(major)? {
                    order.push((3, SPADES));
                }
                for s in [CLUBS, DIAMONDS, HEARTS] {
                    if rk(s)? < rk(major)? {
                        order.push((4, s));
                    }
                }
                if let Some(&(lv, s)) = order.iter().find(|(_, s)| ctl.contains(s)) {
                    let x = bid(lv, s, true, &format!("Cuebid: {} control, slam try after opener's jump raise ({hcp} HCP)", sc(s)));
                    if legal(state, &x)? {
                        return Ok(x);
                    }
                }
            }
            if hcp >= 6 {
                return Ok(bid(4, major, false, &format!("4{}: game after opener's jump-raise (16-19 + fit)", sc(major))));
            }
        }
        return Ok(passb(""));
    }

    if opener_rebid.level == 2 {
        opx()?;
    }
    if opener_rebid.level == 2 && opener_rebid.suit == op.unwrap().suit && opt_in(op.unwrap().suit, &[HEARTS, SPADES]) && !state.my_bids.is_empty() && my0.unwrap().level == 2
        && my0.unwrap().suit != op.unwrap().suit
    {
        let o = op.unwrap();
        let os = o.suit.unwrap();
        let my_first_suit = my0.unwrap().suit;
        let fit = slg(e, os);
        if fit >= 4 {
            if hcp >= 17 {
                if let Some(cb) = _maybe_initiate_cuebid(state, e, os)? {
                    return Ok(cb);
                }
                return Ok(bid(4, NOTRUMP, true, &format!("Blackwood: slam try, 4+{} support, opener showed 5+", sc(os))));
            }
            if hcp >= 13 {
                return Ok(bid(4, os, false, &format!("4{}: game in known fit", sc(os))));
            }
            return Ok(bid(4, os, false, &format!("4{}: 2/1 GF forces game with 4+ trump fit (min responder)", sc(os))));
        }
        if crate::fixes::bid_24r2() && fit == 3 && (13..=16).contains(&hcp) {
            return Ok(bid(
                4,
                os,
                false,
                &format!("4{}: three-card support for partner's rebid {} and game values ({hcp} HCP); with the fit found, the major game, not notrump", sc(os), sc(os)),
            ));
        }
        let other_major = if os == HEARTS { SPADES } else { HEARTS };
        if Some(other_major) != my_first_suit && slg(e, other_major) >= 4 && rk(other_major)? > rk(os)? {
            return Ok(bid(2, other_major, false, &format!("2{}: 4-card side suit (GF)", sc(other_major))));
        }
        let unbid: Vec<Suit> = SHDC.iter().copied().filter(|&x| x != os && Some(x) != my_first_suit).collect();
        if fit <= 2 && unbid.iter().all(|&x| _has_stopper(e, x)) {
            if e.hcp >= 21 && e.voids == 0 && e.singletons == 0 {
                return Ok(bid(6, NOTRUMP, false, &format!("6NT: {} HCP opposite an opener (33+)", e.hcp)));
            }
            return Ok(bid(3, NOTRUMP, false, "3NT: unbid suits stopped, no major fit (2/1 GF)"));
        }
        let mf = my_first_suit.ok_or("KeyError: None")?;
        if slg(e, mf) >= 6 {
            return Ok(bid(3, mf, false, &format!("3{}: rebid 6+ own suit", sc(mf))));
        }
        if e.is_balanced && hcp >= 12 {
            return Ok(bid(2, NOTRUMP, false, "2NT (balanced, 2/1 GF context)"));
        }
        if slg(e, mf) >= 5 {
            return Ok(bid(3, mf, false, &format!("3{}: rebid 5+ own suit", sc(mf))));
        }
        return Ok(bid(3, NOTRUMP, false, "3NT (last-resort 2/1 GF game)"));
    }

    if opener_rebid.level == 2
        && opener_rebid.suit == op.unwrap().suit
        && opt_in(op.unwrap().suit, &[HEARTS, SPADES])
        && my0.is_some_and(|m| m.level == 1 && !matches!(m.suit, None | Some(NOTRUMP)))
    {
        let os = op.unwrap().suit.unwrap();
        let fit = slg(e, os);
        if fit >= 3 {
            if hcp >= 13 {
                return Ok(bid(4, os, false, &format!("4{}: 3+ trump support, 13+ HCP, game with opener's known 6+", sc(os))));
            }
            if hcp >= 10 {
                return Ok(bid(3, os, false, &format!("3{}: 3+ support, 10-12 invitational", sc(os))));
            }
            return Ok(passb(&format!("Pass 2{}: 6-9 with support, accept signoff", sc(os))));
        }
        if hcp >= 13 && e.is_balanced {
            return Ok(bid(3, NOTRUMP, false, &format!("3NT: 13+ balanced, no {} fit", sc(os))));
        }
        if (11..=12).contains(&hcp) && e.is_balanced {
            return Ok(bid(2, NOTRUMP, false, &format!("2NT: 11-12 balanced, no {} fit", sc(os))));
        }
        let own = my0.unwrap().suit.unwrap();
        if hcp >= 13 && slg(e, own) >= 5 {
            return Ok(bid(3, own, false, &format!("3{}: 13+ HCP, rebid 5+ own suit (no {} fit)", sc(own), sc(os))));
        }
        return Ok(passb(&format!("Pass 2{}: insufficient values to act further", sc(os))));
    }

    if opener_rebid.level == 2
        && opener_rebid.suit == op.unwrap().suit
        && opt_in(op.unwrap().suit, &[CLUBS, DIAMONDS])
        && my0.is_some_and(|m| m.level == 1 && opt_in(m.suit, &[HEARTS, SPADES]))
    {
        let os = op.unwrap().suit.unwrap();
        let my_major = my0.unwrap().suit.unwrap();
        let own_len = slg(e, my_major);
        if own_len >= 6 && hcp >= 10 {
            let target = if hcp >= 13 { 4 } else { 3 };
            return Ok(bid(
                target,
                my_major,
                false,
                &format!("{target}{}: rebid 6+ own major after opener's 2{}", sc(my_major), sc(os)),
            ));
        }
        let unbid_m3: Vec<Suit> = CDHS.iter().copied().filter(|&x| x != os && x != my_major).collect();
        if SW.MINOR_3M_CALL && (9..=11).contains(&hcp) && slg(e, os) >= 3 && own_len <= 5 && !unbid_m3.iter().all(|&x| _has_stopper(e, x)) {
            return Ok(bid(3, os, false, &format!("3{}: invitation, {hcp} HCP with {} {}", sc(os), slg(e, os), sc(os))));
        }
        if SW.MINOR_3M_CALL && hcp >= 18 && slg(e, os) >= 3 {
            for x in CDHS {
                if x == os || x == my_major || slg(e, x) < 3 {
                    continue;
                }
                let cand = bid(
                    3,
                    x,
                    false,
                    &format!(
                        "3{}: new suit, forcing ({hcp} HCP, {} {}; 3{} would be only an invitation)",
                        sc(x),
                        slg(e, os),
                        sc(os),
                        sc(os)
                    ),
                );
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        if hcp >= 18 && slg(e, os) >= 3 && !SW.MINOR_3M_CALL {
            return Ok(bid(3, os, true, &format!("3{}: 18+ HCP, slam try with 3+ minor support", sc(os))));
        }
        if hcp >= 13 && e.is_balanced {
            return Ok(bid(3, NOTRUMP, false, &format!("3NT: 13+ balanced after opener's 2{} rebid", sc(os))));
        }
        if (11..=12).contains(&hcp) && e.is_balanced {
            return Ok(bid(2, NOTRUMP, false, &format!("2NT: 11-12 balanced invitational after opener's 2{}", sc(os))));
        }
        if (11..=12).contains(&hcp) && own_len >= 5 {
            return Ok(bid(3, my_major, false, &format!("3{}: 11-12 + 5+ own suit (invitational jump rebid)", sc(my_major))));
        }
        if own_len >= 6 {
            return Ok(bid(2, my_major, false, &format!("2{}: rebid {own_len}-card suit", sc(my_major))));
        }
        return Ok(passb(&format!("Pass 2{}: 6-9 HCP, no game prospects", sc(os))));
    }

    let o = opx()?;
    let os_o = o.suit;

    if opt_in(os_o, &[HEARTS, SPADES])
        && opener_rebid.level == 2
        && !matches!(opener_rebid.suit, None | Some(NOTRUMP))
        && opener_rebid.suit != os_o
        && my0.is_some_and(|m| m.level == 1 && !matches!(m.suit, None | Some(NOTRUMP)))
    {
        let os = os_o.unwrap();
        let rs = opener_rebid.suit.unwrap();
        let fit_major = slg(e, os);
        let fit_minor = slg(e, rs);
        if fit_major >= 3 && (10..=12).contains(&hcp) {
            return Ok(bid(3, os, false, &format!("Preference to opener's {} ({fit_major}-card support, {hcp} HCP invitational)", sc(os))));
        }
        if fit_major >= 3 && hcp >= 13 {
            return Ok(bid(4, os, false, &format!("Game in opener's {} ({fit_major}-card support, {hcp} HCP)", sc(os))));
        }
        if fit_minor >= 4 && hcp >= 12 {
            return Ok(bid(3, rs, false, &format!("Raise opener's second suit ({fit_minor}-card fit, {hcp} HCP)")));
        }
        if (6..=9).contains(&hcp) && rk(os)? > rk(rs)? && (fit_major >= 3 || (fit_major >= 2 && fit_major > fit_minor)) {
            return Ok(bid(2, os, false, &format!("Preference to opener's {} ({fit_major} vs {fit_minor})", sc(os))));
        }
    }

    if opt_in(os_o, &[CLUBS, DIAMONDS])
        && opener_rebid.level == 2
        && !matches!(opener_rebid.suit, None | Some(NOTRUMP))
        && opener_rebid.suit != os_o
        && my0.is_some_and(|m| m.level == 1 && opt_in(m.suit, &[HEARTS, SPADES]))
        && hcp >= 9
    {
        let os = os_o.unwrap();
        let my_major = my0.unwrap().suit.unwrap();
        let other_major = if my_major == HEARTS { SPADES } else { HEARTS };
        let rebid_suit = opener_rebid.suit.unwrap();
        if (rebid_suit == HEARTS || rebid_suit == SPADES) && rebid_suit != my_major && slg(e, rebid_suit) >= 3 {
            if hcp >= 12 {
                return Ok(bid(
                    4,
                    rebid_suit,
                    false,
                    &format!("4{}: 3+ support for partner's REAL major, {hcp} HCP (strong-1C / reverse → game)", sc(rebid_suit)),
                ));
            }
            if hcp >= 8 {
                return Ok(bid(
                    3,
                    rebid_suit,
                    false,
                    &format!("3{}: 3+ support for partner's REAL major, {hcp} HCP (invitational raise)", sc(rebid_suit)),
                ));
            }
        }
        if slg(e, other_major) >= 4 && rk(other_major)? != rk(rebid_suit)? {
            let other_lvl = if rk(other_major)? > rk(rebid_suit)? { 2 } else { 3 };
            if hcp >= 11 || other_lvl == 2 {
                return Ok(bid(other_lvl, other_major, false, &format!("{other_lvl}{}: new suit by responder (F1)", sc(other_major))));
            }
        }
        let own_len = slg(e, my_major);
        if own_len >= 6 && hcp >= 10 {
            let jump_lvl = if hcp >= 11 { 3 } else { 2 };
            let target_lvl = jump_lvl.max(3);
            if hcp >= 13 {
                return Ok(bid(4, my_major, false, &format!("4{}: 6+{}, 13+ HCP, jump to game", sc(my_major), sc(my_major))));
            }
            return Ok(bid(target_lvl, my_major, false, &format!("{target_lvl}{}: 6+ own suit, {hcp} HCP invitational", sc(my_major))));
        }
        if hcp >= 19 && e.is_balanced && !_slam_already_explored(state) {
            return Ok(bid(4, NOTRUMP, true, &format!("4NT quant: {hcp} HCP balanced — invite slam")));
        }
        if hcp >= 13 && e.is_balanced {
            return Ok(bid(3, NOTRUMP, false, &format!("3NT: balanced game values ({hcp} HCP)")));
        }
        if (11..=12).contains(&hcp) && e.is_balanced {
            return Ok(bid(2, NOTRUMP, false, "2NT: 11-12 balanced, invitational"));
        }
        if hcp >= 13 {
            let unbid = CDHS.iter().copied().find(|&s| s != os && s != my_major && s != rebid_suit);
            if let Some(unbid) = unbid {
                let lvl = if rk(unbid)? > rk(rebid_suit)? { 2 } else { 3 };
                return Ok(bid(lvl, unbid, true, &format!("4th-suit-forcing {lvl}{}: GF inquiry ({hcp} HCP)", sc(unbid))));
            }
        }
    }

    if os_o != Some(NOTRUMP)
        && opener_rebid.level == 2
        && !matches!(opener_rebid.suit, None | Some(NOTRUMP))
        && opener_rebid.suit != os_o
        && my0.is_some_and(|m| m.level == 2 && !matches!(m.suit, None | Some(NOTRUMP)) && m.suit != os_o)
    {
        let my_suit = my0.unwrap().suit.unwrap();
        let new_suit = opener_rebid.suit.unwrap();
        if (new_suit == HEARTS || new_suit == SPADES) && slg(e, new_suit) >= 4 && hcp >= 13 {
            return Ok(bid(4, new_suit, false, &format!("4{}: 4-card fit in opener's new major", sc(new_suit))));
        }
        if (new_suit == HEARTS || new_suit == SPADES) && slg(e, new_suit) >= 3 && hcp >= 11 {
            return Ok(bid(3, new_suit, false, &format!("3{}: 3-card support for opener's new major (GF context)", sc(new_suit))));
        }
        if opt_in(os_o, &[HEARTS, SPADES]) && lg(os_o) >= 3 && hcp >= 11 {
            let os = os_o.unwrap();
            return Ok(bid(3, os, false, &format!("3{}: 3+ support for opener's major after reverse (sets trump, slam zone)", sc(os))));
        }
        if e.is_balanced && hcp >= 12 {
            return Ok(bid(3, NOTRUMP, false, "3NT in 2/1 GF: balanced, no major fit"));
        }
        if slg(e, my_suit) >= 6 {
            return Ok(bid(3, my_suit, false, &format!("3{}: rebid 6+ own suit", sc(my_suit))));
        }
        let precision_1c = o.level == 1 && o.suit == Some(CLUBS) && sys_strong_club(system);
        if !precision_1c && lg(os_o) >= 2 {
            let os = os_o.unwrap();
            return Ok(bid(3, os, false, &format!("3{}: preference to opener", sc(os))));
        }
        return Ok(bid(3, NOTRUMP, false, "3NT in 2/1 GF (last-resort game)"));
    }

    if opener_rebid.level == 2
        && !matches!(opener_rebid.suit, None | Some(NOTRUMP))
        && opener_rebid.suit != os_o
        && my0.is_some_and(|m| m.level == 1 && m.suit == Some(NOTRUMP))
    {
        let new_suit = opener_rebid.suit.unwrap();
        if SW.F1NT_MAJOR && opt_in(os_o, &[HEARTS, SPADES]) && lg(os_o) >= 3 && hcp >= 10 {
            let os = os_o.unwrap();
            if hcp >= 12 {
                return Ok(bid(4, os, false, &format!("4{}: three-card support for opener's major and game values", sc(os))));
            }
            if SW.JUMP_PREF_CTRL && os == SPADES && hcp == 11 && !state.opp_overcalled && e.controls >= 4 {
                return Ok(bid(4, os, false, &format!("4{}: three-card support, 11 HCP with {} controls", sc(os), e.controls)));
            }
            return Ok(bid(3, os, false, &format!("3{}: jump preference, 10-12 with 3-card support", sc(os))));
        }
        if slg(e, new_suit) >= 4 {
            if hcp >= 11 && SW.F1NT_MINOR4 != 0 && (new_suit == CLUBS || new_suit == DIAMONDS) {
                let unbid: Vec<Suit> = SHDC.iter().copied().filter(|&x| Some(x) != os_o && x != new_suit).collect();
                if SW.F1NT_MINOR4 == 2 && unbid.iter().all(|&x| _has_stopper(e, x)) {
                    return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, fit in opener's minor, unbid suits stopped")));
                }
                return Ok(bid(3, new_suit, false, &format!("3{}: invitational raise, {hcp} HCP", sc(new_suit))));
            }
            if hcp >= 11 {
                return Ok(bid(4, new_suit, false, &format!("4{}: 4+ fit + game values", sc(new_suit))));
            }
            if hcp >= 8 {
                return Ok(bid(3, new_suit, false, &format!("3{}: invitational raise", sc(new_suit))));
            }
            return Ok(passb(&format!("Pass 2{}: 4-card fit, weak", sc(new_suit))));
        }
        if SW.F1NT_OWN6 && hcp <= 9 && slg(e, new_suit) <= 3 {
            for x in [HEARTS, DIAMONDS] {
                if Some(x) != os_o && x != new_suit && slg(e, x) >= 6 && rk(x)? > rk(new_suit)? {
                    return Ok(bid(2, x, false, &format!("2{}: six-card suit, to play over the forcing 1NT", sc(x))));
                }
            }
        }
        if lg(os_o) >= 2 && hcp <= 7 {
            let os = os_o.unwrap();
            return Ok(bid(2, os, false, &format!("2{}: preference, weak", sc(os))));
        }
        if hcp >= 10 {
            if opt_in(os_o, &[HEARTS, SPADES]) && lg(os_o) >= 3 {
                let os = os_o.unwrap();
                return Ok(bid(3, os, false, &format!("3{}: jump preference, 10-12 with 3-card support", sc(os))));
            }
            if hcp >= 13 {
                return Ok(bid(3, NOTRUMP, false, "3NT: 13 HCP opposite an opener"));
            }
            if hcp >= 11 {
                return Ok(bid(2, NOTRUMP, false, "2NT: 11-12, invitational"));
            }
        }
    }

    if opener_rebid.level == 1
        && !matches!(opener_rebid.suit, None | Some(NOTRUMP))
        && opener_rebid.suit != os_o
        && my0.is_some_and(|m| m.level == 1 && !matches!(m.suit, None | Some(NOTRUMP)))
    {
        let new_major = opener_rebid.suit.unwrap();
        let my_first_suit = my0.unwrap().suit.unwrap();
        if slg(e, new_major) >= 4 {
            if hcp >= 13 {
                return Ok(bid(4, new_major, false, &format!("4{}: 13+ HCP, 4-card {} fit", sc(new_major), sc(new_major))));
            }
            if hcp >= 10 {
                return Ok(bid(3, new_major, false, &format!("3{}: 10-12 inv, 4-card {} fit", sc(new_major), sc(new_major))));
            }
            if hcp >= 6 {
                return Ok(bid(2, new_major, false, &format!("2{}: 6-9, simple raise of partner's new suit", sc(new_major))));
            }
        }
        if SW.RESP_1NT_5H && system.is_some_and(|s| s.name == "TwoOverOne") && slg(e, my_first_suit) == 5 && hcp <= 9 && !state.opp_overcalled {
            if hcp <= 4 {
                return Ok(passb(&format!("Pass: {hcp} HCP, five {} only", sc(my_first_suit))));
            }
            let cand = bid(1, NOTRUMP, false, &format!("1NT: 6-9 with five {}", sc(my_first_suit)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if slg(e, my_first_suit) >= 5 && hcp <= 9 {
            return Ok(bid(2, my_first_suit, false, &format!("2{}: 6-9, rebid own 5-card suit", sc(my_first_suit))));
        }
        let is_5cm = system.is_some_and(|s| s.one_major_card_min >= 5);
        if is_5cm && hcp >= 12 && slg(e, new_major) < 4 {
            let fourth = CDHS.iter().copied().find(|&s| Some(s) != os_o && s != new_major && s != my_first_suit);
            if let Some(fourth) = fourth {
                if slg(e, fourth) >= 3 {
                    return Ok(bid(2, fourth, true, &format!("Fourth-suit forcing 2{} (GF artificial inquiry)", sc(fourth))));
                }
            }
        }
        if !e.is_balanced && !e.is_semi_balanced {
            for s6 in [DIAMONDS, CLUBS, HEARTS, SPADES] {
                if Some(s6) != os_o && s6 != new_major && s6 != my_first_suit && slg(e, s6) >= 6 {
                    let lvl = if hcp >= 10 { 3 } else { 2 };
                    let cand = bid(lvl, s6, false, &format!("{lvl}{}: {}-card suit, {hcp} HCP", sc(s6), slg(e, s6)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
        }
        if hcp >= 13 {
            return Ok(bid(3, NOTRUMP, false, "3NT: game values, no fit"));
        }
        if hcp >= 11 {
            return Ok(bid(2, NOTRUMP, false, "2NT: 11-12 inv, no fit"));
        }
        if hcp >= 6 {
            return Ok(bid(1, NOTRUMP, false, "1NT: 6-9, no fit"));
        }
        return Ok(passb(""));
    }

    if my0.is_some_and(|m| !matches!(m.suit, None | Some(NOTRUMP)) && lg(m.suit) >= 6)
        && opener_rebid.suit.is_some()
        && opener_rebid.suit != my0.unwrap().suit
    {
        let my_suit = my0.unwrap().suit.unwrap();
        let pl_ = state.partner_bids.last().ok_or("IndexError: list index out of range")?;
        let mine_suits: Vec<Suit> = state.my_bids.iter().filter(|b_| !b_.is_pass).filter_map(|b_| b_.suit).filter(|&s| s != NOTRUMP).collect();
        if SW.ABANDON_GATES
            && ((pl_.suit.is_some() && pl_.suit != Some(my_suit) && opt_in(pl_.suit, &mine_suits))
                || (e.hcp <= 4 && !mine_suits.is_empty() && state.my_bids.len() >= 2))
        {
            return Ok(passb("Pass: partner's preference / my suit already shown"));
        }
        let pl = pl_;
        let np = state.partner_bids.len();
        if SW.RESPECT_GAME
            && pl.suit.is_some()
            && !pl.is_double
            && !state.my_bids.is_empty()
            && ((pl.suit == Some(NOTRUMP) && pl.level >= 3)
                || (opt_in(pl.suit, &[HEARTS, SPADES]) && pl.level >= 4)
                || (opt_in(pl.suit, &[CLUBS, DIAMONDS]) && pl.level >= 5)
                || pl.level >= 6)
            && (pl.suit == Some(NOTRUMP) || state.partner_bids[..np - 1].iter().any(|b_| b_.suit == pl.suit))
            && !state.my_bids.iter().chain(state.partner_bids[..np - 1].iter()).any(|b_| b_.level >= 4 && b_.suit.is_some())
            && slg(e, my_suit) <= 6
        {
            let ps = pl.suit.unwrap();
            return Ok(passb(&format!(
                "Partner placed the contract in {}{}",
                pl.level,
                if ps != NOTRUMP { sc(ps).to_string() } else { "NT".to_string() }
            )));
        }
        let two_level = my0.unwrap().level == 2 && o.level == 1 && state.opener_seat == Some(pd) && state.suit_bid_by_opps.is_empty();
        if SW.ABANDON_NOJUMP
            && opt_in(os_o, &[HEARTS, SPADES])
            && state.opener_seat == Some(pd)
            && lg(os_o) == 3
            && Some(my_suit) != os_o
            && pl.suit != os_o
            && !state.suit_bid_by_opps.contains(&os_o.unwrap())
        {
            let os = os_o.unwrap();
            for lv in [2, 3] {
                let cand = bid(lv, os, false, &format!("Preference: three-card {} before my {}", sc(os), sc(my_suit)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        let rs = opener_rebid.suit.unwrap();
        let mut lvl = if rk(my_suit)? > rk(rs)? { opener_rebid.level } else { opener_rebid.level + 1 };
        let combined = hcp + if SW.PM_GAME { _partner_floor_hcp(data_dir, state, system)? } else { _partner_min_hcp(state, system)? };
        if combined >= 31 && shg(e, my_suit) >= 7 && !_slam_already_explored(state) {
            let cand = bid(4, NOTRUMP, true, &format!("RKC: self-sufficient {} ({hcp} HCP, ~{combined} combined)", sc(my_suit)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        let ours = |s: Suit| state.suit_bid_by_me.contains(&s) || state.suit_bid_by_partner.contains(&s);
        let p_prev: Vec<Option<Suit>> = state.partner_bids[..np - 1].iter().filter(|b_| !b_.is_pass).map(|b_| b_.suit).collect();
        if SW.MINOR_3NT_STOP
            && (my_suit == CLUBS || my_suit == DIAMONDS)
            && state.my_bids.iter().filter(|b_| b_.suit == Some(my_suit)).count() >= 2
            && !state.opp_overcalled
            && opener_rebid.level == 3
            && !(rs == NOTRUMP || rs == my_suit)
            && !p_prev.contains(&Some(rs))
            && !state.suit_bid_by_me.contains(&rs)
            && SHDC.iter().filter(|&&x| !ours(x)).all(|&x| _has_stopper(e, x))
        {
            let cand = bid(3, NOTRUMP, false, "3NT: partner's stopper bid, my minor already rebid");
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if combined >= (if SW.ABANDON_NOJUMP && two_level { 23 } else { 25 })
            && (my_suit == CLUBS || my_suit == DIAMONDS)
            && SHDC.iter().filter(|&&x| !ours(x)).all(|&x| _has_stopper(e, x))
        {
            let cand = bid(3, NOTRUMP, false, &format!("3NT: game values, unbid suits stopped ({hcp} HCP)"));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if combined >= 25 && (my_suit == HEARTS || my_suit == SPADES) {
            let cand = bid(4, my_suit, false, &format!("4{}: game with {}-card suit ({hcp} HCP)", sc(my_suit), slg(e, my_suit)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if hcp >= 10 && lvl < 4 && !(SW.ABANDON_NOJUMP && two_level) {
            lvl += 1;
        }
        if lvl <= 7 {
            return Ok(bid(lvl, my_suit, false, &format!("Rebid {}-card {} ({hcp} HCP) — don't abandon it", slg(e, my_suit), sc(my_suit))));
        }
    }

    let pb = &state.partner_bids;
    if SW.FALSE_PREF
        && pb.len() == 2
        && state.my_bids.len() == 1
        && (6..=10).contains(&hcp)
        && pb[0].level == 1
        && opt_in(pb[0].suit, &[DIAMONDS, HEARTS, SPADES])
        && my0.is_some_and(|m| m.level == 1 && !matches!(m.suit, None | Some(NOTRUMP)))
        && pb[1].level == 2
        && !(pb[1].suit.is_none() || pb[1].suit == Some(NOTRUMP) || pb[1].suit == pb[0].suit || pb[1].suit == my0.unwrap().suit)
        && rk(pb[1].suit.unwrap())? < rk(pb[0].suit.unwrap())?
        && state.bids.iter().filter(|(s_, _)| *s_ != me && *s_ != pd).all(|(_, b_)| b_.is_pass)
    {
        let (x, z) = (pb[0].suit.unwrap(), pb[1].suit.unwrap());
        let (lx, lz) = (slg(e, x), slg(e, z));
        if lx >= 2 && lz <= 4 && (lx >= lz - 1 || hcp >= 7) {
            return Ok(bid(2, x, false, &format!("Preference to partner's first suit: {lx} {}, {lz} {}", sc(x), sc(z))));
        }
    }

    Ok(passb(""))
}

fn major_of(s: Option<Suit>) -> Option<Suit> {
    match s {
        Some(DIAMONDS) => Some(HEARTS),
        Some(HEARTS) => Some(SPADES),
        _ => None,
    }
}

pub fn _nt_overcall_systems_on(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let bids = &state.bids;
    let nonpass: Vec<(usize, Seat, &Bid)> = bids.iter().enumerate().filter(|(_, (_, b))| !b.is_pass).map(|(i, (s, b))| (i, *s, b)).collect();
    if nonpass.len() < 2 {
        return Ok(None);
    }
    let (i_op, op_seat, op) = nonpass[0];
    let (i_nt, ovc, nt) = nonpass[1];
    let me = state.seat;
    let us = [me, seat_partner(me)];
    if us.contains(&op_seat)
        || !us.contains(&ovc)
        || i_nt != i_op + 1
        || op.is_double
        || op.level != 1
        || matches!(op.suit, None | Some(NOTRUMP))
        || nt.is_double
        || nt.is_redouble
        || nt.level != 1
        || nt.suit != Some(NOTRUMP)
    {
        return Ok(None);
    }
    let ops = op.suit.unwrap();
    let mut ours: Vec<&Bid> = Vec::new();
    let mut contested = false;
    let mut last_ours_seat: Option<Seat> = None;
    for (s, b) in &bids[i_nt + 1..] {
        if !us.contains(s) {
            if !b.is_pass {
                if ours.is_empty() {
                    return Ok(None);
                }
                contested = true;
            }
            continue;
        }
        if b.is_double || b.is_redouble {
            return Ok(None);
        }
        if !b.is_pass {
            ours.push(b);
            last_ours_seat = Some(*s);
        }
    }
    let hcp = e.hcp;
    let k = ours.len();
    let is_ = |b: &Bid, lvl: i64, su: Suit| b.level == lvl && b.suit == Some(su);
    let legal_o = |b: Bid| -> R { if_legal(state, b) };
    let transfer_target = |b: &Bid| -> Option<Suit> {
        if b.level == 2 && major_of(b.suit).is_some() && major_of(b.suit) != Some(ops) { major_of(b.suit) } else { None }
    };
    let l = &e.suit_lengths;

    if contested {
        let a1 = ours[0];
        let tgt = transfer_target(a1);
        if me == ovc && k == 1 {
            if let Some(tgt) = tgt {
                if l[tgt as usize] >= 3 {
                    let lvl = _cheapest_level_over_auction(state, tgt)?;
                    if lvl <= 3 {
                        return Ok(Some(bid(lvl, tgt, false, &format!("Complete the transfer over interference: {} {}", l[tgt as usize], sc(tgt)))));
                    }
                }
                return Ok(Some(passb("Transfer interrupted, no fit: pass")));
            }
            if is_(a1, 2, CLUBS) {
                for m in [HEARTS, SPADES] {
                    if l[m as usize] >= 4 && !state.suit_bid_by_opps.contains(&m) && _cheapest_level_over_auction(state, m)? <= 3 {
                        return Ok(Some(bid(_cheapest_level_over_auction(state, m)?, m, false, &format!("Stayman interrupted: four {}", sc(m)))));
                    }
                }
                return Ok(Some(passb("Stayman interrupted, no major: pass")));
            }
            return Ok(None);
        }
        if me != ovc && k == 1 && tgt.is_some() {
            let tgt = tgt.unwrap();
            let n = l[tgt as usize];
            let lvl = _cheapest_level_over_auction(state, tgt)?;
            if n >= 6 && hcp >= 10 && lvl <= 4 {
                return Ok(Some(bid(4, tgt, false, &format!("Six {}, game values", sc(tgt)))));
            }
            if n >= 6 && lvl <= 3 {
                return Ok(Some(bid(lvl, tgt, false, &format!("Six {}: compete", sc(tgt)))));
            }
            return Ok(Some(passb("Transfer interrupted, partner passed")));
        }
        if me != ovc && k == 2 && tgt.is_some() && ours[1].suit == tgt {
            let tgt = tgt.unwrap();
            if hcp >= 10 || (hcp >= 8 && l[tgt as usize] >= 6) {
                return legal_o(bid(4, tgt, false, "Game after the completed transfer over interference"));
            }
            return Ok(Some(passb("Transfer completed over interference")));
        }
        if last_ours_seat == Some(me) {
            return Ok(Some(passb("Partner passed after our systems-on sequence")));
        }
        return Ok(None);
    }

    let r16: i64 = if SW.NT_OVC_16 && SW.NT_OVC_16_READ { 1 } else { 0 };
    if me != ovc {
        if k == 0 {
            let r = _respond_to_1nt(e, _nt_overcall_range(system));
            if r.is_pass || r.suit.is_none() {
                return Ok(Some(r));
            }
            let rsuit = r.suit;
            let mut target: Option<Suit> = None;
            if r.level == 2 && major_of(rsuit).is_some() {
                target = major_of(rsuit);
            } else if r.level == 4 && r.alert && major_of(rsuit).is_some() {
                target = major_of(rsuit);
            } else if r.level == 2 && rsuit == Some(SPADES) && r.alert {
                return Ok(None);
            }
            if target == Some(ops) {
                return Ok(None);
            }
            if is_(&r, 2, CLUBS) && opt_in(Some(ops), &[HEARTS, SPADES]) && !([HEARTS, SPADES].iter().any(|&m| m != ops && l[m as usize] >= 4)) {
                if hcp >= 10 - r16 {
                    return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT over partner's 1NT overcall ({hcp} HCP)"))));
                }
                if hcp >= 8 - r16 {
                    return Ok(Some(bid(2, NOTRUMP, false, &format!("Invite over partner's 1NT overcall ({hcp} HCP)"))));
                }
                return Ok(Some(passb("Pass partner's 1NT overcall")));
            }
            return legal_o(r);
        }
        let a1 = ours[0];
        let o1: Option<&Bid> = if k >= 2 { Some(ours[1]) } else { None };
        if k == 2 {
            let o1 = o1.unwrap();
            if is_(a1, 2, CLUBS) && o1.level == 2 && opt_in(o1.suit, &[DIAMONDS, HEARTS, SPADES]) {
                if hcp <= 7 - r16 {
                    return Ok(Some(passb("Stayman after partner's 1NT overcall: weak, pass")));
                }
                return legal_o(_stayman_responder_rebid(state, e, o1, Some(system))?);
            }
            if a1.level == 2 && major_of(a1.suit).is_some() && major_of(a1.suit) != Some(ops) && o1.suit == major_of(a1.suit) {
                let m = o1.suit.unwrap();
                let n = l[m as usize];
                if o1.level >= 3 {
                    return if hcp >= 6 {
                        legal_o(bid(4, m, false, "Game after partner's super-accept"))
                    } else {
                        Ok(Some(passb("Super-accept, nothing extra")))
                    };
                }
                if hcp <= 7 - r16 {
                    return Ok(Some(passb(&format!("Transfer completed: sign off in 2{}", sc(m)))));
                }
                if hcp <= 9 - r16 {
                    if n >= 6 {
                        return Ok(Some(bid(3, m, false, &format!("Invite: six {} ({hcp} HCP)", sc(m)))));
                    }
                    return Ok(Some(bid(2, NOTRUMP, false, &format!("Invite: five {} ({hcp} HCP)", sc(m)))));
                }
                if n >= 6 {
                    return Ok(Some(bid(4, m, false, &format!("Game: six {} ({hcp} HCP)", sc(m)))));
                }
                return Ok(Some(bid(3, NOTRUMP, false, &format!("Choice of games: five {} ({hcp} HCP)", sc(m)))));
            }
            if a1.level == 4 && o1.level == 4 {
                return Ok(Some(passb("Texas completed")));
            }
            return Ok(None);
        }
        if k == 4 {
            let o2 = ours[3];
            if is_(a1, 2, CLUBS) && is_(o2, 3, NOTRUMP) {
                return legal_o(_stayman_responder_rebid(state, e, o2, Some(system))?);
            }
            return Ok(Some(passb("Partner placed the contract after our systems-on sequence")));
        }
        return Ok(None);
    }

    let (my_sp, my_hr) = (l[SPADES as usize], l[HEARTS as usize]);
    if k == 1 {
        let a1 = ours[0];
        if is_(a1, 2, CLUBS) {
            if my_hr >= 4 && ops != HEARTS {
                return Ok(Some(bid(2, HEARTS, false, "Stayman answer: four hearts")));
            }
            if my_sp >= 4 && ops != SPADES {
                return Ok(Some(bid(2, SPADES, false, "Stayman answer: four spades")));
            }
            return Ok(Some(bid(2, DIAMONDS, true, "Stayman answer: no four-card major")));
        }
        if a1.level == 2 && major_of(a1.suit).is_some() && major_of(a1.suit) != Some(ops) {
            let m = major_of(a1.suit).unwrap();
            if l[m as usize] >= 4 && hcp >= 17 {
                return Ok(Some(bid(3, m, false, &format!("Super-accept: four {}, {hcp} HCP", sc(m)))));
            }
            return Ok(Some(bid(2, m, false, &format!("Complete the transfer to {}", sc(m)))));
        }
        if a1.level == 4 && major_of(a1.suit).is_some() && a1.alert && major_of(a1.suit) != Some(ops) {
            return legal_o(bid(4, major_of(a1.suit).unwrap(), false, "Complete the Texas transfer"));
        }
        if is_(a1, 2, NOTRUMP) {
            if hcp >= 17 {
                return Ok(Some(bid(3, NOTRUMP, false, &format!("Accept the invitation ({hcp} HCP)"))));
            }
            return Ok(Some(passb(&format!("Decline the invitation ({hcp} HCP)"))));
        }
        if a1.level >= 3 && ((a1.suit == Some(NOTRUMP) && a1.level == 3) || (a1.level >= 4 && !a1.alert && a1.suit != Some(NOTRUMP))) {
            return Ok(Some(passb("Partner placed the contract")));
        }
        return Ok(None);
    }
    if k == 3 {
        let (a1, o1, a2) = (ours[0], ours[1], ours[2]);
        if is_(a1, 2, CLUBS) {
            if is_(a2, 2, NOTRUMP) {
                if is_(o1, 2, HEARTS) && my_sp >= 4 {
                    return legal_o(bid(if hcp >= 17 { 4 } else { 3 }, SPADES, false, "Stayman: partner's four spades fit mine"));
                }
                if hcp >= 17 {
                    return Ok(Some(bid(3, NOTRUMP, false, &format!("Accept the invitation ({hcp} HCP)"))));
                }
                return Ok(Some(passb(&format!("Decline the invitation ({hcp} HCP)"))));
            }
            if is_(a2, 3, NOTRUMP) {
                if is_(o1, 2, HEARTS) && my_sp >= 4 {
                    return Ok(Some(bid(4, SPADES, false, "Stayman: partner's four spades fit mine")));
                }
                return Ok(Some(passb("Partner chose 3NT")));
            }
            if a2.level == 3 && opt_in(o1.suit, &[HEARTS, SPADES]) && a2.suit == o1.suit {
                if hcp >= 17 {
                    return Ok(Some(bid(4, o1.suit.unwrap(), false, &format!("Accept the raise ({hcp} HCP)"))));
                }
                return Ok(Some(passb(&format!("Decline the raise ({hcp} HCP)"))));
            }
            if is_(o1, 2, DIAMONDS) && a2.level == 3 && opt_in(a2.suit, &[HEARTS, SPADES]) {
                let five = if a2.suit == Some(HEARTS) { SPADES } else { HEARTS };
                if l[five as usize] >= 3 {
                    return Ok(Some(bid(4, five, false, &format!("Smolen: three {}", sc(five)))));
                }
                return Ok(Some(bid(3, NOTRUMP, false, "Smolen: no fit")));
            }
            if a2.level >= 4 && !(a2.suit == Some(NOTRUMP) && a2.level == 4) {
                return Ok(Some(passb("Partner placed the contract")));
            }
            return Ok(None);
        }
        if a1.level == 2 && major_of(a1.suit).is_some() && major_of(a1.suit) != Some(ops) && o1.suit == major_of(a1.suit) {
            let m = o1.suit.unwrap();
            let fit = l[m as usize] >= 3;
            if is_(a2, 2, NOTRUMP) {
                if fit {
                    return Ok(Some(bid(if hcp >= 17 { 4 } else { 3 }, m, false, &format!("Transfer then 2NT: {} {}", l[m as usize], sc(m)))));
                }
                if hcp >= 17 {
                    return Ok(Some(bid(3, NOTRUMP, false, &format!("Accept the invitation ({hcp} HCP)"))));
                }
                return Ok(Some(passb(&format!("Decline the invitation ({hcp} HCP)"))));
            }
            if is_(a2, 3, m) {
                if hcp >= 17 {
                    return Ok(Some(bid(4, m, false, &format!("Accept the invitation ({hcp} HCP)"))));
                }
                return Ok(Some(passb(&format!("Decline the invitation ({hcp} HCP)"))));
            }
            if is_(a2, 3, NOTRUMP) {
                if fit {
                    if crate::fixes::bid_24r2() && super::nb_l0::_flat_prefers_3nt(e, m) {
                        return Ok(Some(passb(&format!(
                            "Pass 3NT: three {} make an eight-card fit, but my hand is 4-3-3-3 with every other suit stopped, so it has no ruffing value",
                            sc(m)
                        ))));
                    }
                    return Ok(Some(bid(4, m, false, &format!("Choice of games: {} {}", l[m as usize], sc(m)))));
                }
                return Ok(Some(passb("Choice of games: 3NT")));
            }
            if a2.level == 3 && opt_in(a2.suit, &[CLUBS, DIAMONDS]) {
                return legal_o(bid(3, NOTRUMP, false, "Transfer then a new suit: 3NT"));
            }
            if a2.level >= 4 && !(a2.suit == Some(NOTRUMP) && a2.level == 4) {
                return Ok(Some(passb("Partner placed the contract")));
            }
        }
        return Ok(None);
    }
    Ok(None)
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._respond_to_rkc", |c: &Ctx| Ok(Val::Bid(_respond_to_rkc(&c.state, &c.e, &c.system)?))),
    ("native_bidder._respond_to_king_ask", |c: &Ctx| Ok(Val::Bid(_respond_to_king_ask(&c.state, &c.e, &c.system)?))),
    ("native_bidder._answer_queen_ask", |c: &Ctx| Ok(Val::from(_answer_queen_ask(&c.state, &c.e, &c.system)?))),
    ("native_bidder._adv_2nt_ovc", |c: &Ctx| Ok(Val::from(_adv_2nt_ovc(&c.state, &c.e, &c.system)?))),
    ("native_bidder._adv_compete", |c: &Ctx| Ok(Val::from(_adv_compete(&c.state, &c.e, &c.system)?))),
    ("native_bidder._respond_to_partner_opening", |c: &Ctx| Ok(Val::Bid(_respond_to_partner_opening(&c.state, &c.e, &c.system)?))),
    ("native_bidder._nt_overcall_systems_on", |c: &Ctx| Ok(Val::from(_nt_overcall_systems_on(&c.state, &c.e, &c.system)?))),
];
