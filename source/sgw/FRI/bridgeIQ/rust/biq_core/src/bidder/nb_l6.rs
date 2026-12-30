// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::auction_context::derive_context;
use super::nb_l0::*;
use super::nb_l1a::_our_side_opened_strong_2c;
use super::nb_l2::_partner_min_hcp;
use super::nb_l34b::{_is_rkc_context, _michaels_by, _ovc_six9, _partner_floor_hcp, _rkc_trump};
use super::nb_l5a::{_answer_queen_ask, _respond_to_king_ask, _respond_to_rkc};
use super::nb_l1c::_adv_after_cue;
use super::nb_l5a::_cue_continuation;
use super::nb_l5b::{_advancer_rebid, _asker_after_king_response, _asker_after_rkc, _overcall_core};
use super::partner_model as pm;
use super::side_systems::SysArg;
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, is_legal_bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, suit_to_char, Bid, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;
use std::path::Path;

type R = Result<Option<Bid>, String>;

const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn is_call(b: &Bid) -> bool {
    !(b.is_pass || b.is_double || b.is_redouble)
}
fn flag(a: &[bool; 4], s: Suit) -> bool {
    (s as usize) < 4 && a[s as usize]
}
fn sl(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_lengths[s as usize] } else { 0 }
}
fn sh(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_hcp[s as usize] } else { 0 }
}
fn lget(lens: &[(Suit, i64)], s: Suit) -> i64 {
    lens.iter().find(|(k, _)| *k == s).map_or(0, |(_, v)| *v)
}
fn is_nt_or_none(s: Option<Suit>) -> bool {
    s.is_none() || s == Some(NOTRUMP)
}
fn is_major(s: Option<Suit>) -> bool {
    s == Some(HEARTS) || s == Some(SPADES)
}

pub fn _overcall(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let b = _overcall_core(state, e, system)?;
    if SW.OVC_SIX9 != 0 && b.is_pass {
        if let Some(alt) = _ovc_six9(state, e, system)? {
            return Ok(alt);
        }
    }
    Ok(b)
}

pub fn _nt_slam_net(state: &AuctionState, e: &HandEval, system: &BiddingSystem, out: &Bid, data_dir: &Path) -> R {
    if out.is_pass || out.is_double || out.is_redouble || out.level != 3 || out.suit != Some(NOTRUMP) || out.alert {
        return Ok(None);
    }
    if state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b| !b.is_pass) {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    if !(state.opener_seat == Some(state.seat) || state.opener_seat == Some(pd)) || _slam_already_explored(state) {
        return Ok(None);
    }
    if !state.partner_bids.iter().any(|b| !b.is_pass) {
        return Ok(None);
    }
    let op_ = state.opening_bid.as_ref();
    if state.opener_seat == Some(pd) {
        if let Some(op) = op_ {
            if (op.alert
                || _strong_two(Some(op), Some(system))
                || (_strong_club(system) && op.level == 1 && op.suit == Some(CLUBS))
                || (op.level == 2 && op.suit == Some(CLUBS) && system.strong_open_call == "2C")
                || (op.level == 2 && (op.suit == Some(CLUBS) || op.suit == Some(DIAMONDS)) && _benjamin(Some(system))))
                && !state.my_bids.iter().any(|b| !b.is_pass)
            {
                return Ok(None);
            }
        }
    }
    let combined = e.hcp + _partner_floor_hcp(data_dir, state, Some(system))?;
    if combined < SW.NT_SLAM_MIN {
        return Ok(None);
    }
    let cand = bid(
        6,
        NOTRUMP,
        false,
        &format!("6NT: {} HCP opposite partner's shown {}+ (combined {}+), no fit", e.hcp, combined - e.hcp, combined),
    );
    Ok(if legal(state, &cand)? { Some(cand) } else { None })
}

pub fn _suit_slam_net(state: &AuctionState, e: &HandEval, system: &BiddingSystem, out: &Bid, data_dir: &Path) -> R {
    if out.is_pass || out.is_double || out.is_redouble || is_nt_or_none(out.suit) || out.alert {
        return Ok(None);
    }
    let os = out.suit.unwrap();
    if !(((os == HEARTS || os == SPADES) && out.level == 4) || ((os == CLUBS || os == DIAMONDS) && out.level == 5)) {
        return Ok(None);
    }
    if state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b| !b.is_pass) {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    if !(state.opener_seat == Some(state.seat) || state.opener_seat == Some(pd)) || _slam_already_explored(state) {
        return Ok(None);
    }
    let t = os;
    let p_has = state.partner_bids.iter().any(|b| b.suit == Some(t) && !b.is_pass && !b.is_double);
    let m_has = state.my_bids.iter().any(|b| b.suit == Some(t) && !b.is_pass && !b.is_double);
    if !((p_has && sl(e, t) >= 3) || (m_has && p_has)) {
        return Ok(None);
    }
    if state.partner_bids.iter().any(|b| b.suit == Some(t) && b.alert) {
        return Ok(None);
    }
    if _rkc_trump(state, Some(system))? != Some(t) {
        return Ok(None);
    }
    let combined = e.hcp + _partner_floor_hcp(data_dir, state, Some(system))?;
    if combined < SW.SUIT_SLAM_MIN {
        return Ok(None);
    }
    let cand = bid(
        4,
        NOTRUMP,
        true,
        &format!("RKC for {}: {} HCP opposite partner's shown {}+ (combined {}+)", sc(t), e.hcp, combined - e.hcp, combined),
    );
    Ok(if legal(state, &cand)? { Some(cand) } else { None })
}

pub fn _maybe_slam_try(state: &AuctionState, eval_: &HandEval, system: &BiddingSystem, data_dir: &Path) -> R {
    if !SW.SLAM_CONTESTED && state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b| !b.is_pass) {
        return Ok(None);
    }
    if eval_.hcp < SW.SLAM_TRY_HCP || _slam_already_explored(state) {
        return Ok(None);
    }
    let last_level = if state.last_level == 0 { 1 } else { state.last_level };
    if !((if !SW.SLAM_IMPLIED_L2 { 3 } else { 2 }) <= last_level && last_level <= 4) {
        return Ok(None);
    }
    let combined = eval_.hcp + _partner_floor_hcp(data_dir, state, Some(system))?;
    let ctx = derive_context(state, None)?;
    let tr = ctx.trump.as_ref().map(|t| t.suit);
    let lv3 = if SW.SLAM_FIT_L2 { 2 } else { 3 };
    if let Some(trs) = tr {
        if trs < 4 && sl(eval_, trs) >= 3 && combined >= SW.SLAM_FIT_MIN && last_level >= lv3 {
            let cand = bid(4, NOTRUMP, true, &format!("RKC: agreed {} fit, ~{}+ combined HCP", sc(trs), combined));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    let pd = seat_partner(state.seat);
    let side_suits: Vec<Suit> = state
        .bids
        .iter()
        .filter(|(s_, b)| (*s_ == state.seat || *s_ == pd) && b.suit.is_some_and(|x| x < 4) && is_call(b))
        .map(|(_, b)| b.suit.unwrap())
        .collect();
    let last_side_suit = side_suits.last().copied();
    if SW.SLAM_IMPLIED && tr.is_none() && combined >= SW.SLAM_IMPLIED_MIN {
        if let Some(lss) = last_side_suit {
            if state.suit_bid_by_partner.contains(&lss) && !state.suit_bid_by_me.contains(&lss) {
                let pv = pm::partner_view(data_dir, state, &SysArg::Obj(system.clone()))?;
                let i = lss as usize;
                let plen = match &pv {
                    Some(pv) => pv
                        .get("len")
                        .and_then(|v| v.as_array())
                        .and_then(|a| a.get(i))
                        .and_then(|v| v.as_array())
                        .and_then(|a| a.get(1))
                        .and_then(|v| v.as_i64())
                        .ok_or("KeyError: 'len'")?,
                    None => 5,
                };
                let mine = sl(eval_, lss);
                if mine >= 2 && mine + plen >= 8 && (mine >= 3 || plen >= 6) && (last_level >= 3 || (mine >= 4 && plen >= 4)) {
                    let cand = bid(
                        4,
                        NOTRUMP,
                        true,
                        &format!("RKC: partner's {} ({}+ opposite {}), ~{}+ HCP", sc(lss), plen, mine, combined),
                    );
                    if legal(state, &cand)? {
                        return Ok(Some(cand));
                    }
                }
            }
        }
    }
    if tr.is_none() && combined >= SW.SLAM_SELF_MIN && last_level >= lv3 {
        for s in SHDC {
            if sl(eval_, s) >= 6
                && sh(eval_, s) >= 5
                && Some(s) == last_side_suit
                && state.my_bids.iter().any(|b| b.suit == Some(s) && !b.is_pass)
            {
                let cand = bid(4, NOTRUMP, true, &format!("RKC: self-sufficient {}, ~{}+ HCP", sc(s), combined));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
    }
    if tr.is_none() && (eval_.is_balanced || eval_.is_semi_balanced) && combined >= SW.SLAM_NT_MIN && last_level >= lv3 {
        if combined >= SW.SLAM_NT6_MIN && last_level == 3 {
            let cand = bid(6, NOTRUMP, false, &format!("6NT: balanced, {}+ combined HCP", combined));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
        let cand = bid(4, NOTRUMP, true, &format!("Quantitative 4NT: balanced, ~{}+ combined HCP", combined));
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    Ok(None)
}

pub fn _try_rkc_pipeline(state: &AuctionState, e: &HandEval, system: &BiddingSystem, data_dir: &Path) -> R {
    let last_partner = state.partner_bids.last();
    let last_mine = state.my_bids.last();
    if let Some((_, lb)) = state.bids.last() {
        if !(lb.is_pass || lb.is_double) {
            return Ok(None);
        }
    }
    let pd = seat_partner(state.seat);
    if let Some(lp) = last_partner {
        if _is_rkc_context(state, lp)? {
            if last_mine.map_or(true, |m| m.level < 4 || (m.level == 4 && m.suit != Some(NOTRUMP))) {
                return Ok(Some(_respond_to_rkc(state, e, system)?));
            }
        }
    }
    if SW.RKC_ASKER_PLACES {
        if let Some(lp) = last_partner {
            if lp.level >= 6 && lp.suit.is_some() && last_mine.is_some() {
                let i4 = state.bids.iter().position(|(s_, b)| *s_ == pd && b.level == 4 && b.suit == Some(NOTRUMP) && !b.is_pass);
                if let Some(i4) = i4 {
                    if _is_rkc_context(state, &state.bids[i4].1)?
                        && state.bids[i4 + 1..].iter().any(|(s_, b)| *s_ == state.seat && !b.is_pass)
                        && !state.bids[i4 + 1..].iter().any(|(s_, b)| *s_ != state.seat && *s_ != pd && !b.is_pass)
                    {
                        return Ok(Some(passb("Partner placed the slam after my keycard answer")));
                    }
                }
            }
        }
    }
    if SW.QUEEN_ASK_ANSWER {
        if let Some(sub) = _answer_queen_ask(state, e, system)? {
            return Ok(Some(sub));
        }
    }
    let (mb, pb_) = (&state.my_bids, &state.partner_bids);
    if SW.RKC_QUEEN_ASK && mb.len() >= 2 && pb_.len() >= 2 {
        let (m2, m1) = (&mb[mb.len() - 2], &mb[mb.len() - 1]);
        let p2 = &pb_[pb_.len() - 2];
        if m2.level == 4
            && m2.suit == Some(NOTRUMP)
            && p2.level == 5
            && (p2.suit == Some(CLUBS) || p2.suit == Some(DIAMONDS))
            && m1.level == 5
            && m1.suit == Some(if p2.suit == Some(CLUBS) { DIAMONDS } else { HEARTS })
            && _is_rkc_context(state, m2)?
        {
            let t = _rkc_trump(state, Some(system))?;
            if is_major(t) && t != m1.suit {
                let t = t.unwrap();
                let lp = last_partner.unwrap();
                if lp.level == 5 && lp.suit == Some(t) {
                    return Ok(Some(passb(&format!("No trump queen: stop in 5{}", sc(t)))));
                }
                if lp.level == 5 && (lp.suit == Some(SPADES) || lp.suit == Some(NOTRUMP)) {
                    let cand = bid(6, t, false, &format!("Trump queen shown: 6{}", sc(t)));
                    if legal(state, &cand)? {
                        return Ok(Some(cand));
                    }
                }
                if lp.level >= 6 {
                    return Ok(Some(passb("Partner placed the slam after my queen ask")));
                }
            }
        }
    }
    if let Some(lm) = last_mine {
        if _is_rkc_context(state, lm)? {
            if let Some(lp) = last_partner {
                if lp.level == 5 && lp.suit.is_some_and(|x| x < 4) {
                    return Ok(Some(_asker_after_rkc(state, e, system, data_dir)?));
                }
            }
        }
    }
    if SW.RKC_VOID_ANSWER {
        if let (Some(lm), Some(lp)) = (last_mine, last_partner) {
            if _is_rkc_context(state, lm)?
                && ((lp.level == 5 && lp.suit == Some(NOTRUMP)) || (lp.level == 6 && !is_nt_or_none(lp.suit)))
            {
                let t = _rkc_trump(state, Some(system))?;
                if let Some(t) = t {
                    if t != NOTRUMP && lp.suit != Some(t) {
                        let cand = bid(6, t, false, &format!("6{}: partner's void-showing answer to 4NT", sc(t)));
                        if legal(state, &cand)? {
                            return Ok(Some(cand));
                        }
                    }
                }
            }
        }
    }
    if let Some(lp) = last_partner {
        if lp.level == 5 && lp.suit == Some(NOTRUMP) {
            if _rkc_trump(state, Some(system))?.is_some() && last_mine.is_some_and(|m| m.level == 5) {
                return Ok(Some(_respond_to_king_ask(state, e, system)?));
            }
        }
    }
    if let Some(lm) = last_mine {
        if lm.level == 5 && lm.suit == Some(NOTRUMP) {
            if last_partner.is_some_and(|p| p.level == 6 || p.level == 7) {
                return Ok(Some(_asker_after_king_response(state, e, system)?));
            }
        }
    }
    Ok(None)
}

pub fn _game_values_net(state: &AuctionState, e: &HandEval, system: &BiddingSystem, data_dir: &Path, benj_gf: bool) -> R {
    let pd = seat_partner(state.seat);
    let Some((lns, lb)) = &state.last_non_pass else { return Ok(None) };
    if *lns != pd {
        return Ok(None);
    }
    if lb.is_double || lb.is_redouble || lb.suit.is_none() {
        return Ok(None);
    }
    if _partnership_has_reached_game(state) {
        return Ok(None);
    }
    let mut partner_min = _partner_min_hcp(state, Some(system))?;
    if partner_min < 10 && state.opener_seat == Some(pd) {
        return Ok(None);
    }
    if SW.PM_GAME {
        partner_min = _partner_floor_hcp(data_dir, state, Some(system))?;
    }
    let lens = _partner_suit_lengths(state, Some(system));
    let raised: Vec<Suit> = state
        .suit_bid_by_me
        .iter()
        .copied()
        .filter(|s| state.suit_bid_by_partner.contains(s) && *s != NOTRUMP)
        .collect();
    let shape = if !raised.is_empty() { 3 * e.voids + 2 * e.singletons } else { 0 };
    if e.hcp + shape + partner_min < 25 {
        return Ok(None);
    }
    for m in [HEARTS, SPADES] {
        let other = if m == HEARTS { SPADES } else { HEARTS };
        if sl(e, m) >= 6 && sh(e, m) >= 7 && sl(e, other) <= 1 {
            let cand = bid(4, m, false, &format!("4{}: game values, my own {}-card {}", sc(m), sl(e, m), sc(m)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    for m in [SPADES, HEARTS] {
        if sl(e, m) + lget(&lens, m) >= 8 {
            let fit_shape = 3 * e.voids + 2 * e.singletons;
            if e.hcp + fit_shape + partner_min >= 32 && !_slam_already_explored(state) {
                let cand = bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!("RKC: {} fit, ~{} combined", sc(m), e.hcp + fit_shape + partner_min),
                );
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
            let cand = bid(
                4,
                m,
                false,
                &format!("4{}: game values ({}+{}) and a {}+{} fit", sc(m), e.hcp, partner_min, sl(e, m), lget(&lens, m)),
            );
            return Ok(if legal(state, &cand)? { Some(cand) } else { None });
        }
    }
    for m in [SPADES, HEARTS] {
        if sl(e, m) >= 6 && sh(e, m) >= 4 && state.suit_bid_by_me.contains(&m) {
            let cand = bid(4, m, false, &format!("4{}: game values, {}-card suit", sc(m), sl(e, m)));
            return Ok(if legal(state, &cand)? { Some(cand) } else { None });
        }
    }
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    if SW.GF_MAJOR && state.opener_seat == Some(pd) && state.suit_bid_by_opps.is_empty() && !mine.is_empty() && mine[0].level >= 2 {
        for m in [HEARTS, SPADES] {
            if sl(e, m) >= 4
                && !state.suit_bid_by_me.contains(&m)
                && !state.suit_bid_by_partner.contains(&m)
                && _cheapest_level_over_auction(state, m)? == 2
            {
                return Ok(Some(bid(2, m, false, &format!("2{}: four {}, game forcing ({}+{})", sc(m), sc(m), e.hcp, partner_min))));
            }
        }
        if _our_side_opened_strong_2c(state, Some(system), benj_gf) {
            for m in [HEARTS, SPADES] {
                if sl(e, m) >= 4
                    && !state.suit_bid_by_me.contains(&m)
                    && !state.suit_bid_by_partner.contains(&m)
                    && _cheapest_level_over_auction(state, m)? == 3
                {
                    let cand = bid(3, m, false, &format!("3{}: four {} before 3NT (partner's 2C, game forced)", sc(m), sc(m)));
                    if legal(state, &cand)? {
                        return Ok(Some(cand));
                    }
                }
            }
        }
    }
    let major_fit = [SPADES, HEARTS].iter().any(|&m| sl(e, m) + lget(&lens, m) >= 7 && lget(&lens, m) >= 3);
    let nt_unsafe = crate::fixes::on("STOPPER_3NT") && major_fit && !_unbid_suits_unstopped(state, e).is_empty();
    if state.suit_bid_by_opps.iter().all(|&s| _has_stopper(e, s)) && !nt_unsafe {
        let cand = bid(3, NOTRUMP, false, &format!("3NT: game values ({}+{})", e.hcp, partner_min));
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    for &m in &raised {
        if m == CLUBS || m == DIAMONDS {
            let cand = bid(5, m, false, &format!("5{}: game values with a fit ({}+{} shape+{})", sc(m), e.hcp, shape, partner_min));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    for m in [SPADES, HEARTS] {
        if sl(e, m) + lget(&lens, m) >= 7 && lget(&lens, m) >= 3 {
            let cand = bid(
                4,
                m,
                false,
                &format!("4{}: game values, {}+{} fit, no stopper for 3NT", sc(m), sl(e, m), lget(&lens, m)),
            );
            return Ok(if legal(state, &cand)? { Some(cand) } else { None });
        }
    }
    Ok(None)
}

pub fn _convention_followups(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    let Some((lns, _)) = &state.last_non_pass else { return Ok(None) };
    let partner = seat_partner(state.seat);
    if *lns != partner {
        return Ok(None);
    }
    let Some(pl) = state.partner_bids.last() else { return Ok(None) };
    let hcp = e.hcp;
    let raw = &system.raw_rules;
    let nm = state.my_bids.len();
    let np = state.partner_bids.len();
    let strong_open_1c = system.strong_open_call == "1C";

    if state.opener_seat == Some(state.seat)
        && op.level == 1
        && is_major(op.suit)
        && nm == 1
        && np == 1
        && pl.level == 3
        && (pl.suit == Some(CLUBS) || pl.suit == Some(DIAMONDS))
        && !state.opp_overcalled
        && raw.keys().any(|k| k.starts_with("resp.major.bergen"))
    {
        let m = op.suit.unwrap();
        if pl.suit == Some(DIAMONDS) && hcp >= 17 {
            return Ok(Some(bid(4, NOTRUMP, true, &format!("RKC: {hcp} HCP opposite a Bergen limit raise"))));
        }
        if pl.suit == Some(DIAMONDS) || hcp >= 14 {
            return Ok(Some(bid(4, m, false, &format!("4{}: game opposite Bergen 3{}", sc(m), sc(pl.suit.unwrap())))));
        }
        return Ok(Some(bid(3, m, false, &format!("3{}: minimum opposite Bergen 3C", sc(m)))));
    }

    if state.opener_seat == Some(partner)
        && op.level == 2
        && is_major(op.suit)
        && !_strong_two(Some(op), Some(system))
        && nm == 1
        && state.my_bids[0].level == 2
        && state.my_bids[0].suit == Some(NOTRUMP)
        && np == 2
        && pl.level == 3
    {
        let m = op.suit.unwrap();
        let fit = sl(e, m);
        let ogust = system.has("resp.weak2.ogust");
        let good_hand = ogust && is_major(pl.suit);
        let good_suit = ogust && (pl.suit == Some(DIAMONDS) || pl.suit == Some(SPADES));
        if pl.suit == Some(NOTRUMP) {
            if fit >= 1 {
                return Ok(Some(bid(4, m, false, &format!("4{}: partner's suit is solid", sc(m)))));
            }
            return Ok(Some(passb("3NT on partner's solid suit")));
        }
        if fit >= 2 {
            let opener_pts = if good_hand || (!ogust && pl.suit != Some(m)) { 10 } else { 7 };
            let short_pts = if fit >= 3 { 3 * e.voids + 2 * e.singletons } else { 0 };
            if hcp + short_pts + opener_pts >= 31 && hcp >= 16 {
                return Ok(Some(bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!("RKCB for {} after the 2NT ask ({} HCP + {} shape + ~{})", sc(m), hcp, short_pts, opener_pts),
                )));
            }
            let game = good_hand
                || hcp >= 17
                || (good_suit && hcp >= 15)
                || (!ogust && hcp >= 15)
                || (SW.W2_ASK_GAME14 && !ogust && fit >= 4 && hcp >= 14);
            if game {
                return Ok(Some(bid(4, m, false, &format!("4{} after the 2NT ask", sc(m)))));
            }
            let cand = bid(3, m, false, &format!("3{}: sign off after the 2NT ask", sc(m)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
            if SW.W2_RESP && pl.suit == Some(m) {
                return Ok(Some(passb(&format!("Pass 3{}: minimum after the 2NT ask", sc(m)))));
            }
            return Ok(Some(bid(4, m, false, &format!("4{} after the 2NT ask", sc(m)))));
        }
        if hcp >= 15 {
            return Ok(Some(bid(3, NOTRUMP, false, "3NT after the 2NT ask, no fit")));
        }
        let cand = bid(3, m, false, &format!("3{}: back to partner's suit", sc(m)));
        return Ok(Some(if legal(state, &cand)? { cand } else { bid(3, NOTRUMP, false, "3NT after the 2NT ask") }));
    }

    if SW.WEAK_2D_ASK_CONT
        && state.opener_seat == Some(partner)
        && op.level == 2
        && op.suit == Some(DIAMONDS)
        && !_strong_two(Some(op), Some(system))
        && !_strong_club(system)
        && nm == 1
        && state.my_bids[0].level == 2
        && state.my_bids[0].suit == Some(NOTRUMP)
        && np == 2
        && pl.level == 3
        && !state.opp_overcalled
    {
        if pl.suit == Some(NOTRUMP) {
            return Ok(Some(passb("3NT after the 2NT ask over 2D")));
        }
        if sl(e, DIAMONDS) >= 3 && !e.is_balanced && hcp >= 16 {
            return Ok(Some(bid(5, DIAMONDS, false, "5D after the 2NT ask: diamond fit, unbalanced")));
        }
        if pl.suit == Some(DIAMONDS) && hcp < 17 {
            return Ok(Some(passb("Pass 3D (minimum) after the 2NT ask")));
        }
        let cand = bid(3, NOTRUMP, false, "3NT after the 2NT ask over 2D");
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }

    if state.opener_seat == Some(state.seat)
        && strong_open_1c
        && op.level == 1
        && op.suit == Some(DIAMONDS)
        && nm == 1
        && np == 1
        && pl.level == 2
        && pl.suit == Some(NOTRUMP)
        && !state.opp_overcalled
    {
        for m in [CLUBS, DIAMONDS] {
            if sl(e, m) >= 5 && !e.is_balanced {
                return Ok(Some(bid(3, m, false, &format!("Precision 1D-2NT: 5+ {}, unbalanced", sc(m)))));
            }
        }
        return Ok(Some(bid(3, NOTRUMP, false, "Precision 1D-2NT: balanced, 3NT")));
    }

    if state.opener_seat == Some(state.seat)
        && op.level == 1
        && (op.suit == Some(CLUBS) || op.suit == Some(DIAMONDS))
        && nm == 1
        && np == 1
        && pl.level == 2
        && pl.suit == op.suit
        && !state.opp_overcalled
        && !(op.suit == Some(CLUBS) && strong_open_1c)
        && raw.keys().any(|k| k.starts_with("resp.minor.inverted"))
    {
        let bal = e.is_balanced || e.is_semi_balanced;
        if bal {
            if hcp <= 14 {
                return Ok(Some(bid(2, NOTRUMP, false, "Inverted raise: 2NT, 12-14 balanced")));
            }
            return Ok(Some(bid(3, NOTRUMP, false, "Inverted raise: 3NT, 15+ balanced")));
        }
        for x in [HEARTS, SPADES, DIAMONDS, CLUBS] {
            if Some(x) == op.suit || sl(e, x) < 4 {
                continue;
            }
            let cand = bid(_cheapest_level_over_auction(state, x)?, x, false, &format!("Inverted raise: show {} (unbalanced)", sc(x)));
            if cand.level <= 3 && legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
        let os = op.suit.unwrap();
        return Ok(Some(bid(3, os, false, &format!("Inverted raise: 3{}, unbalanced, no side suit", sc(os)))));
    }

    if strong_open_1c && op.level == 1 && op.suit == Some(CLUBS) && !state.opp_overcalled {
        let first = state.partner_bids.first();
        if state.opener_seat == Some(state.seat) {
            if let Some(first) = first {
                if first.level == 2
                    && (first.suit == Some(CLUBS) || first.suit == Some(DIAMONDS))
                    && sl(e, first.suit.unwrap()) >= 4
                    && hcp >= 19
                {
                    let fs = first.suit.unwrap();
                    if nm == 1 {
                        return Ok(Some(bid(4, NOTRUMP, true, &format!("RKC for {}: {} HCP and a fit", sc(fs), hcp))));
                    }
                    if pl.suit == first.suit && pl.level == 4 && !state.my_bids.iter().any(|b| b.level == 4 && b.suit == Some(NOTRUMP)) {
                        return Ok(Some(bid(4, NOTRUMP, true, &format!("RKC for {}: {} HCP and a fit", sc(fs), hcp))));
                    }
                }
            }
        }
        if state.opener_seat == Some(partner)
            && nm == 1
            && state.my_bids[0].level == 1
            && state.my_bids[0].suit == Some(DIAMONDS)
            && np == 2
            && pl.level == 2
            && pl.suit == Some(NOTRUMP)
            && hcp >= 4
        {
            return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP opposite 1C-1D-2NT"))));
        }
    }

    if state.opener_seat == Some(partner)
        && op.level == 1
        && is_major(op.suit)
        && nm == 1
        && state.my_bids[0].level == 3
        && state.my_bids[0].suit == Some(NOTRUMP)
        && np == 2
        && pl.level == 4
        && pl.suit == Some(NOTRUMP)
        && system.has("resp.major.truscott_3nt")
    {
        return Ok(Some(_respond_to_rkc(state, e, system)?));
    }
    Ok(None)
}

fn slo(e: &HandEval, s: Option<Suit>) -> i64 {
    s.map_or(0, |s| sl(e, s))
}

pub fn _overcaller_rebid(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let pd = seat_partner(state.seat);
    if _partner_acted_first(state) {
        if let Some(adv) = _advancer_rebid(state, e, system)? {
            return Ok(adv);
        }
        if let Some(adv) = _adv_after_cue(state, e)? {
            return Ok(adv);
        }
    }
    let Some(my_first) = state.my_bids.first() else { return Err("IndexError: list index out of range".to_string()) };
    let my_suit = my_first.suit;
    let my_length = slo(e, my_suit);
    let op = state.opening_bid.as_ref();
    let mut p_last = state.partner_bids.last();
    let ms_real = my_suit.filter(|&s| s != NOTRUMP);
    if let (true, Some(pl), Some(op_)) = (_ijo(system), p_last, op) {
        if op_.level == 1 && !is_nt_or_none(op_.suit) && state.my_bids.len() == 1 && ms_real.is_some() {
            let my_s = ms_real.unwrap();
            let want = if bid_rank(my_s)? > bid_rank(op_.suit.unwrap())? { 2 } else { 3 };
            if my_first.level == want
                && state.partner_bids.len() == 1
                && state.bids.iter().filter(|(_, b_)| !b_.is_pass).count() == 3
            {
                let major = is_major(Some(my_s));
                let good = e.hcp >= 15 || (major && e.losers <= 6);
                if _is_call(pl, 2, NOTRUMP) {
                    if good && !major {
                        return Ok(bid(3, NOTRUMP, false, "3NT: accept partner's 2NT (intermediate jump, extras)"));
                    }
                    if good {
                        return Ok(bid(4, my_s, false, &format!("4{}: accept partner's 2NT", sc(my_s))));
                    }
                    return Ok(bid(3, my_s, false, &format!("3{}: minimum intermediate jump", sc(my_s))));
                }
                if _is_call(pl, 3, my_s) && my_first.level == 2 {
                    if good && major {
                        return Ok(bid(4, my_s, false, &format!("4{}: accept partner's invite", sc(my_s))));
                    }
                    if good && _has_stopper(e, op_.suit.unwrap()) {
                        return Ok(bid(3, NOTRUMP, false, "3NT: accept partner's raise, their suit held"));
                    }
                    return Ok(passb(&format!("Pass 3{}: minimum intermediate jump", sc(my_s))));
                }
            }
        }
    }
    p_last = state.partner_bids.last();
    let hcp = e.hcp;

    if SW.OVC_4M_ON
        && p_last.map_or(true, |p| p.is_pass)
        && my_first.level == 4
        && is_major(my_suit)
        && state.my_bids.iter().filter(|b_| !b_.is_pass).count() == 1
    {
        if let Some((lns, theirs)) = &state.last_non_pass {
            if *lns != state.seat && *lns != pd {
                if !theirs.is_double && !is_nt_or_none(theirs.suit) && theirs.suit != my_suit && theirs.level == 4 && my_length >= 7 {
                    let ts = theirs.suit.unwrap();
                    let ms = my_suit.unwrap();
                    let short = sl(e, ts);
                    let side5 = [CLUBS, DIAMONDS, HEARTS, SPADES].iter().any(|&x| x != ms && x != ts && sl(e, x) >= 5);
                    if (short <= 1 && hcp >= 15) || (short == 0 && side5 && hcp >= 13) {
                        let cand = bid(
                            5,
                            ms,
                            false,
                            &format!("5{}: {}-card suit, short in their {}, {} HCP", sc(ms), my_length, sc(ts), hcp),
                        );
                        if legal(state, &cand)? {
                            return Ok(cand);
                        }
                    }
                }
            }
        }
    }
    let p_last = match p_last {
        Some(p) if !p.is_pass => p,
        _ => return Ok(passb("Overcaller rebid \u{2014} no partner action, pass")),
    };

    if my_first.level == 1
        && my_first.suit == Some(NOTRUMP)
        && p_last.is_double
        && !_partner_acted_first(state)
        && state.my_bids.iter().filter(|b| !b.is_pass).count() == 1
    {
        let last = &state.last_non_pass;
        let Some(idx) = state.bids.iter().enumerate().filter(|(_, (s, b))| *s == pd && b.is_double).map(|(i, _)| i).max() else {
            return Err("ValueError: max() arg is an empty sequence".to_string());
        };
        let before = state.bids[..idx].iter().rev().find(|(_, b)| !b.is_pass);
        if let (Some((lns, _)), Some((bs_, bb_))) = (last, before) {
            if *lns == pd && *bs_ != state.seat && *bs_ != pd && bb_.level == 2 && !is_nt_or_none(bb_.suit) {
                let theirs = bb_.suit.unwrap();
                if sl(e, theirs) < 4 {
                    let opps = &state.suit_bid_by_opps;
                    for (group, need) in [([HEARTS, SPADES], 4i64), ([DIAMONDS, CLUBS], 5i64)] {
                        let cands: Vec<Suit> = group.iter().copied().filter(|s| !opps.contains(s) && sl(e, *s) >= need).collect();
                        if !cands.is_empty() {
                            let mut s = cands[0];
                            for &c in &cands[1..] {
                                if (sl(e, c), sh(e, c)) > (sl(e, s), sh(e, s)) {
                                    s = c;
                                }
                            }
                            let lvl = _cheapest_level_over_auction(state, s)?;
                            if lvl <= 3 {
                                let cand = bid(lvl, s, false, &format!("Partner's takeout double after my 1NT: {} {}", sl(e, s), sc(s)));
                                if legal(state, &cand)? {
                                    return Ok(cand);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let p_first = state.bids.iter().find(|(s_, b)| *s_ == pd && !b.is_pass).map(|(_, b)| b);
    if let Some(pf) = p_first {
        if pf.is_double && p_last.suit == my_suit && !p_last.is_double && hcp >= 8 && !_partnership_has_reached_game(state) {
            let opps = &state.suit_bid_by_opps;
            if (my_suit == Some(CLUBS) || my_suit == Some(DIAMONDS)) && opps.iter().all(|&x| _has_stopper(e, x)) {
                let cand = bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP after partner raised my answer"));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            let game = if is_major(my_suit) { 4 } else { 5 };
            let ms = my_suit.ok_or("AttributeError: 'NoneType' object has no attribute 'to_char'")?;
            let cand = bid(game, ms, false, &format!("{game}{}: {hcp} HCP after partner raised my answer", sc(ms)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }

    let ml = _multi_landy_mine(state, system);
    if let Some(ml) = &ml {
        if state.my_bids.len() == 1 && !p_last.is_pass && !p_last.is_double {
            let big_m = if sl(e, SPADES) > sl(e, HEARTS) { SPADES } else { HEARTS };
            if ml.suit == Some(DIAMONDS) {
                if p_last.level == 2 && p_last.suit == Some(HEARTS) {
                    if big_m == HEARTS {
                        return Ok(passb("Multi-Landy: partner's 2H, my major is hearts"));
                    }
                    return Ok(bid(2, SPADES, false, "Multi-Landy: correct 2H to my spades"));
                }
                if p_last.level == 2 && p_last.suit == Some(SPADES) {
                    if big_m == SPADES {
                        return Ok(passb("Multi-Landy: partner's 2S, my major is spades"));
                    }
                    return Ok(bid(3, HEARTS, false, "Multi-Landy: correct 2S to my hearts"));
                }
                if (p_last.level == 2 && p_last.suit == Some(NOTRUMP)) || (p_last.level == 3 && p_last.suit == Some(DIAMONDS)) {
                    let lvl = if e.hcp >= 12 { 4 } else { 3 };
                    let cand = bid(lvl, big_m, false, &format!("Multi-Landy: answer the ask, {lvl}{}", sc(big_m)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
            if is_major(ml.suit) && p_last.level == 2 && p_last.suit == Some(NOTRUMP) {
                let m = if sl(e, CLUBS) >= sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
                return Ok(bid(3, m, false, &format!("Multi-Landy: my minor is {}", sc(m))));
            }
            let pml = state.partner_bids.iter().find(|b_| !b_.is_pass);
            if let Some(pml) = pml {
                if SW.ML_BACK_MAJOR
                    && ml.level == 2
                    && ml.suit == Some(NOTRUMP)
                    && pml.level == 2
                    && is_major(pml.suit)
                    && p_last.level == 3
                    && (p_last.suit == Some(CLUBS) || p_last.suit == Some(DIAMONDS))
                {
                    let m2 = pml.suit.unwrap();
                    if sl(e, m2) >= 4 && e.hcp >= 9 {
                        return Ok(bid(4, m2, false, &format!("Multi-Landy: back to partner's {} (4 cards)", sc(m2))));
                    }
                    if sl(e, m2) >= 3 {
                        let cand = bid(3, m2, false, &format!("Multi-Landy: back to partner's {} (3 cards)", sc(m2)));
                        if legal(state, &cand)? {
                            return Ok(cand);
                        }
                    }
                    return Ok(passb(&format!("Multi-Landy: partner's {}, short in the major", sc(p_last.suit.unwrap()))));
                }
            }
            if let Some(ps) = p_last.suit {
                if p_last.level <= 3 && ps != NOTRUMP && sl(e, ps) >= 3 && !(ml.suit == Some(CLUBS) && ps == DIAMONDS) {
                    return Ok(passb(&format!("Multi-Landy: partner chose {}", sc(ps))));
                }
            }
        }
    }

    let op = state.opening_bid.as_ref();
    if my_first.level == 2
        && my_first.suit == Some(CLUBS)
        && my_first.alert
        && op.is_some_and(|o| o.level == 1 && o.suit == Some(NOTRUMP))
        && p_last.level == 2
        && p_last.suit == Some(DIAMONDS)
    {
        let sp = sl(e, SPADES);
        let hr = sl(e, HEARTS);
        if hr >= sp {
            return Ok(bid(2, HEARTS, false, &format!("Landy pass-or-correct \u{2192} {hr}\u{2665}")));
        }
        return Ok(bid(2, SPADES, false, &format!("Landy pass-or-correct \u{2192} {sp}\u{2660}")));
    }

    let mine = _michaels_by(state, state.seat, Some(system));
    if let Some((_, true)) = mine {
        let minor = if sl(e, CLUBS) >= sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
        if p_last.level == 2 && p_last.suit == Some(NOTRUMP) {
            let lvl = _cheapest_level_over_auction(state, minor)?;
            if lvl <= 4 {
                return Ok(bid(lvl, minor, false, &format!("Michaels: my minor is {}", sc(minor))));
            }
        }
        if p_last.suit == Some(CLUBS) && p_last.level == 3 {
            if minor == CLUBS {
                return Ok(passb("Michaels: clubs is my minor"));
            }
            let cand = bid(3, DIAMONDS, false, "Michaels: correct to diamonds");
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }

    if SW.OVC_X_ANSWER && p_last.is_double && !is_nt_or_none(my_suit) {
        let ms = my_suit.unwrap();
        if let Some((lns, lnb)) = &state.last_non_pass {
            if *lns == pd || lnb.is_redouble {
                let theirs: Vec<&Bid> =
                    state.bids.iter().filter(|(s_, b_)| *s_ != state.seat && *s_ != pd && is_call(b_)).map(|(_, b_)| b_).collect();
                let pbids = state.partner_bids.iter().filter(|b_| !b_.is_pass).count();
                if let Some(tl) = theirs.last() {
                    if !is_nt_or_none(tl.suit) && 2 <= tl.level && tl.level <= 3 && pbids == 1 {
                        let mut used: Vec<Option<Suit>> = theirs.iter().map(|b_| b_.suit).collect();
                        used.push(my_suit);
                        used.extend(state.my_bids.iter().filter(|b_| !b_.is_pass).map(|b_| b_.suit));
                        let mut keyed: Vec<(i64, i64, Suit)> = Vec::new();
                        for x in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                            if !used.contains(&Some(x)) && sl(e, x) >= 4 {
                                keyed.push((_cheapest_level_over_auction(state, x)?, -sl(e, x), x));
                            }
                        }
                        keyed.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
                        for (_, _, x) in keyed {
                            let lv = _cheapest_level_over_auction(state, x)?;
                            if lv <= 3 {
                                return Ok(bid(lv, x, false, &format!("Partner's competitive X: four-card {}", sc(x))));
                            }
                        }
                        let lv = _cheapest_level_over_auction(state, ms)?;
                        if my_length >= 5 && lv <= 3 {
                            return Ok(bid(lv, ms, false, &format!("Partner's competitive X: rebid my {}-card {}", my_length, sc(ms))));
                        }
                    }
                }
            }
        }
    }

    if p_last.is_double || p_last.is_redouble {
        return Ok(passb("Overcaller rebid \u{2014} partner's X/XX, pass"));
    }

    if p_last.suit == my_suit {
        let ms = my_suit.unwrap_or(NOTRUMP);
        if SW.LIMIT_ACCEPT_LTC && is_major(my_suit) && p_last.level == 3 && p_last.suit == my_suit {
            if e.losers <= 5 {
                return Ok(bid(4, ms, false, &format!("Accept the raise of my overcall: {} losers", e.losers)));
            }
            return Ok(passb(&format!("Decline the raise: {} losers", e.losers)));
        }
        if is_major(my_suit) && p_last.level == 3 && p_last.level < 5 {
            let has_void = e.voids >= 1;
            let has_shortness = e.singletons >= 1 || has_void;
            let has_extra_trump = my_length >= 6;
            let has_long_side = [CLUBS, DIAMONDS, HEARTS, SPADES].iter().any(|&s| s != ms && sl(e, s) >= 5);
            if hcp >= 14 {
                return Ok(bid(4, ms, false, &format!("Accept limit raise to 4{} (14+ HCP)", sc(ms))));
            }
            if hcp >= 13 && (has_extra_trump || has_long_side || has_shortness) {
                return Ok(bid(4, ms, false, &format!("Accept limit raise to 4{} (13+ HCP + distributional extras)", sc(ms))));
            }
            if hcp >= 10 && my_length >= 5 && has_long_side && has_void {
                return Ok(bid(4, ms, false, &format!("Accept limit raise to 4{} (5-5 with void = playing strength)", sc(ms))));
            }
        }
        if SW.OVC_EXTRAS_GAME && hcp >= 15 && my_length >= 6 && p_last.suit == my_suit {
            let game = if is_major(my_suit) { 4 } else { 5 };
            if p_last.level >= game && SW.OVC_EXTRAS_PASS {
                return Ok(passb("Overcaller rebid \u{2014} partner bid game, pass"));
            }
            if is_major(my_suit) && p_last.level == 2 {
                let cand = bid(4, ms, false, "Overcaller rebid \u{2014} extras + long suit: game opposite the raise");
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        if hcp >= 15 && my_length >= 6 && p_last.level < 5 {
            return Ok(bid(
                p_last.level + 1,
                ms,
                false,
                &format!("Overcaller rebid \u{2014} extras + long suit,jump to {}{}", p_last.level + 1, sc(ms)),
            ));
        }
        return Ok(passb("Overcaller rebid \u{2014} partner raised, minimum, pass"));
    }

    let opener_suit = state.opening_bid.as_ref().and_then(|o| o.suit).filter(|&s| s != NOTRUMP);
    if let (Some(os), Some(ms)) = (opener_suit, my_suit.filter(|&s| s < 4)) {
        if p_last.suit == Some(os) {
            if hcp >= 16 && is_major(Some(ms)) {
                for ctrl in [CLUBS, DIAMONDS, HEARTS, SPADES] {
                    if ctrl == os || ctrl == ms {
                        continue;
                    }
                    if bid_rank(ctrl)? < bid_rank(ms)? {
                        return Ok(bid(p_last.level + 1, ctrl, true, "Control bid after UCB (16+ HCP)"));
                    }
                }
                return Ok(bid(4, ms, false, "Accept UCB to game (16+, no cheap control)"));
            }
            if hcp >= 13 && is_major(Some(ms)) {
                return Ok(bid(4, ms, false, "Accept UCB to 4M (13-15 HCP, sound overcall)"));
            }
            if hcp >= 14 && (ms == CLUBS || ms == DIAMONDS) {
                if _has_stopper(e, os) {
                    let cand = bid(3, NOTRUMP, false, "Accept UCB: 3NT, stopper");
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
                let cand = bid(5, ms, false, &format!("Accept UCB: 5{} ({} HCP)", sc(ms), hcp));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            let mut new_level = 3.max(p_last.level + 1);
            if SW.UCB_DECLINE_CHEAP && new_level <= 4 {
                new_level = _cheapest_level_over_auction(state, ms)?;
            }
            if new_level <= 4 {
                return Ok(bid(new_level, ms, false, &format!("Decline UCB: {}{} (minimum overcall)", new_level, sc(ms))));
            }
        }
    }

    if let Some(ps) = p_last.suit.filter(|&s| s != NOTRUMP) {
        let mine_nb: Vec<&Bid> = state.my_bids.iter().filter(|b_| !b_.is_pass).collect();
        let mut raise_ok = true;
        if SW.OVC_RAISE_GATE {
            let p_last_idx = state.bids.iter().rposition(|(s, b)| *s == pd && !b.is_pass);
            if !legal(state, &bid(p_last.level + 1, ps, false, ""))? {
                raise_ok = false;
            } else if mine_nb.len() >= 2 && mine_nb[mine_nb.len() - 1].is_double {
                if hcp <= 16 && p_last.level == _cheapest_level_over_auction_before(state, p_last_idx)? {
                    return Ok(passb("Overcaller rebid \u{2014} partner's forced answer to my double: pass"));
                }
                raise_ok = false;
            } else if !mine_nb.is_empty()
                && mine_nb[0].suit == Some(NOTRUMP)
                && (mine_nb[0].level == 1 || state.opening_bid.as_ref().is_some_and(|o| o.level == 1))
                && p_last.level == _cheapest_level_over_auction_before(state, p_last_idx)?
            {
                raise_ok = false;
            }
        }
        if raise_ok && sl(e, ps) >= 3 && hcp >= 13 && p_last.level < 4 {
            return Ok(bid(p_last.level + 1, ps, false, &format!("Overcaller rebid \u{2014} raising partner's {} with support", sc(ps))));
        }
        if is_major(Some(ps)) && sl(e, ps) == 2 && sh(e, ps) >= 3 && hcp >= 15 && p_last.level < 4 {
            return Ok(bid(
                p_last.level + 1,
                ps,
                false,
                &format!("Overcaller rebid \u{2014} honour-doubleton raise of partner's {} ({} HCP)", sc(ps), hcp),
            ));
        }
        let already_rebid = state.my_bids.iter().filter(|b| b.suit == my_suit).count() >= 2;
        if my_length >= 6 && hcp >= 11 && !already_rebid {
            let ms = my_suit.unwrap();
            let mut new_level = (my_first.level + 1).max(p_last.level + 1);
            if SW.OVC_REBID_SILENT && my_length <= 6 && (!(ps < 4) || Some(ps) != my_suit) {
                new_level = _cheapest_level_over_auction(state, ms)?;
                if new_level > 3 || (new_level == 3 && hcp < 13) {
                    return Ok(passb(&format!(
                        "Overcaller rebid \u{2014} 6+ {}, no rebid at the {} level with {} HCP",
                        sc(ms),
                        new_level,
                        hcp
                    )));
                }
            }
            if new_level <= 4 {
                return Ok(bid(new_level, ms, false, &format!("Overcaller rebid \u{2014} 6+ {}", sc(ms))));
            }
        }
    }

    if SW.CUE_CONT && !is_nt_or_none(my_suit) && my_length >= (if _partner_acted_first(state) { 4 } else { 5 }) {
        let ms = my_suit.unwrap();
        if let Some(ps) = p_last.suit {
            if ps != NOTRUMP
                && ps != ms
                && !p_last.is_double
                && !p_last.is_redouble
                && ((state.suit_bid_by_opps.contains(&ps) && p_last.level >= 3)
                    || (SW.OVC_CUE2
                        && p_last.level >= 4
                        && state.partner_bids[..state.partner_bids.len() - 1]
                            .iter()
                            .any(|b| !b.is_pass && (b.suit == Some(ms) || b.suit.is_some_and(|x| state.suit_bid_by_opps.contains(&x))))))
            {
                if let Some(cue) = _cue_continuation(state, e, Some(ms), None)? {
                    return Ok(cue);
                }
            }
        }
    }
    Ok(passb("Overcaller rebid \u{2014} no clear extras, pass"))
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._overcall", |c: &Ctx| Ok(Val::Bid(_overcall(&c.state, &c.e, &c.system)?))),
    ("native_bidder._convention_followups", |c: &Ctx| Ok(Val::from(_convention_followups(&c.state, &c.e, &c.system)?))),
    ("native_bidder._overcaller_rebid", |c: &Ctx| Ok(Val::Bid(_overcaller_rebid(&c.state, &c.e, &c.system)?))),
];
