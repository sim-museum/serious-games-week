// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]
#![allow(unused_imports)]

use super::auction_context as ac;
use super::nb_l0::*;
use super::nb_l1a::*;
use super::nb_l1b::*;
use super::nb_l1c::*;
use super::nb_l2::*;
use super::nb_l34a::*;
use super::nb_l34b::*;
use super::nb_l5a::*;
use super::nb_l5b::*;
use super::nb_l6::*;
use super::{Fun, Val};
use crate::bidder_base::{bid, bid_rank, double, evaluate_hand, is_legal_bid, legalize_bid, parse_auction, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, suit_to_char, Bid, Card, Hand, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;
use std::path::Path;

type R = Result<Option<Bid>, String>;

#[derive(Clone, Copy, Debug, Default)]
pub struct Flags {
    pub benj_gf: bool,
    pub nt_after_2c: bool,
    pub nt_after_1c: i64,
}

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn sl(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_lengths[s as usize] } else { 0 }
}
fn slo(e: &HandEval, s: Option<Suit>) -> i64 {
    s.map_or(0, |s| sl(e, s))
}
fn sh(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_hcp[s as usize] } else { 0 }
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn nonpass(b: &Bid) -> bool {
    !b.is_pass
}
fn is_major(s: Option<Suit>) -> bool {
    s == Some(HEARTS) || s == Some(SPADES)
}
const ATTR_NONE: &str = "AttributeError: 'NoneType' object has no attribute";

pub fn _responder_rebid(data_dir: &Path, state: &AuctionState, e: &HandEval, system: &BiddingSystem, fl: &Flags) -> Result<Bid, String> {
    if state.partner_bids.len() < 2 {
        return Ok(passb(""));
    }
    let op = state.opening_bid.as_ref().ok_or_else(|| format!("{ATTR_NONE} 'suit'"))?;
    let p_last = state.partner_bids.last().unwrap();
    let me = state.seat;
    let pd = seat_partner(me);
    let op_nt1 = op.suit == Some(NOTRUMP) && op.level == 1;

    if op_nt1
        && state.my_bids.len() == 1
        && state.my_bids[0].level == 2
        && state.my_bids[0].suit == Some(NOTRUMP)
        && p_last.level == 3
        && p_last.suit == Some(CLUBS)
        && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s == pd)
    {
        let opp = &state.suit_bid_by_opps;
        let mut best: Option<(Suit, (i64, i64))> = None;
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if opp.contains(&s) {
                continue;
            }
            let k = (sl(e, s), -bid_rank(s)?);
            if best.map_or(true, |(_, bk)| k > bk) {
                best = Some((s, k));
            }
        }
        let Some((best, _)) = best else { return Err("ValueError: max() iterable argument is empty".into()) };
        if best == CLUBS {
            return Ok(passb("Lebensohl: pass 3C, clubs is my suit"));
        }
        return Ok(bid(3, best, false, &format!("Lebensohl: sign off in 3{}", sc(best))));
    }

    if op_nt1 && !state.my_bids.is_empty() {
        let my_first = &state.my_bids[0];
        if my_first.level == 2 && my_first.suit == Some(CLUBS) {
            return _stayman_responder_rebid(state, e, p_last, Some(system));
        }
    }

    let silent = !state.rho_bids.iter().chain(state.lho_bids.iter()).any(nonpass);

    if SW.INVITE_1M1N2M
        && op.level == 1
        && is_major(op.suit)
        && state.my_bids.len() == 1
        && state.my_bids[0].level == 1
        && state.my_bids[0].suit == Some(NOTRUMP)
        && state.partner_bids.len() == 2
        && p_last.level == 2
        && p_last.suit == op.suit
        && silent
        && slo(e, op.suit) >= 2
    {
        let os = op.suit.unwrap();
        if SW.GAME_1M1N2M && sl(e, os) >= 3 {
            if e.hcp >= 11 || (e.hcp >= 8 && (e.singletons != 0 || e.voids != 0)) {
                return Ok(bid(4, os, false, &format!("4{}: three trumps opposite a six-card major ({} HCP)", sc(os), e.hcp)));
            }
            return Ok(passb(&format!("Pass 2{}: three trumps, {} HCP, no shortness", sc(os), e.hcp)));
        }
        if e.hcp >= 13 {
            return Ok(bid(4, os, false, &format!("4{}: 13+ opposite a six-card major", sc(os))));
        }
        if e.hcp >= 11 {
            return Ok(bid(3, os, false, &format!("3{}: 11-12 with support, invitational", sc(os))));
        }
    }

    if SW.SLAM_PREC_1C
        && _strong_club(system)
        && op.level == 1
        && op.suit == Some(CLUBS)
        && state.my_bids.len() == 1
        && state.my_bids[0].level == 1
        && state.my_bids[0].suit == Some(NOTRUMP)
        && state.partner_bids.len() == 2
        && p_last.level == 3
        && (p_last.suit == Some(CLUBS) || p_last.suit == Some(DIAMONDS))
        && silent
    {
        let ps = p_last.suit.unwrap();
        if sl(e, ps) >= 3 {
            return Ok(bid(4, ps, false, &format!("Precision 1C-1NT-3{}: three-card support, forcing", sc(ps))));
        }
        return Ok(bid(3, NOTRUMP, false, &format!("Precision 1C-1NT-3{}: no fit, 3NT", sc(ps))));
    }

    if SW.RESP2_1C && _strong_club(system) {
        if let Some(r) = _prec_1c_resp2(state, e)? {
            return Ok(r);
        }
    }
    if _strong_club(system) {
        if let Some(r) = _prec_1c1d_resp2(state, e)? {
            return Ok(r);
        }
    }

    if system.has("open.kokish")
        && op.level == 1
        && op.suit == Some(CLUBS)
        && !state.my_bids.is_empty()
        && state.my_bids[0].level == 1
        && state.my_bids[0].suit == Some(DIAMONDS)
        && p_last.level == 2
        && p_last.suit == Some(HEARTS)
    {
        return Ok(bid(2, SPADES, true, "Kokish forced relay (asks opener: real hearts or 22-23 balanced?)"));
    }

    if op.level == 2
        && op.suit == Some(DIAMONDS)
        && system.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter"))
        && !state.my_bids.is_empty()
        && state.my_bids[0].level == 2
        && state.my_bids[0].suit == Some(NOTRUMP)
    {
        return Ok(_precision_2d_relay_followup(state, e, p_last));
    }

    if op_nt1
        && state.my_bids.len() == 1
        && state.my_bids[0].level == 2
        && (state.my_bids[0].suit == Some(DIAMONDS) || state.my_bids[0].suit == Some(HEARTS))
    {
        let major = if state.my_bids[0].suit == Some(DIAMONDS) { HEARTS } else { SPADES };
        let mlen = sl(e, major);
        if mlen >= 5 && p_last.suit == Some(major) && p_last.level == 3 {
            if e.hcp >= 15 {
                return Ok(bid(4, NOTRUMP, true, &format!("RKC after super-accept ({} HCP)", e.hcp)));
            }
            let mine_idx = state.bids.iter().position(|(s, _)| *s == me);
            let comp = SW.XFER_COMP_3M && _opps_bid_since(state, mine_idx);
            if e.hcp >= (if SW.SUPERACC_8 && (mlen <= 5 || comp) { 8 } else { 4 }) {
                return Ok(bid(4, major, false, &format!("4{}: game after super-accept", sc(major))));
            }
            return Ok(passb("Weak: pass the super-accept"));
        }
        if mlen >= 5 && p_last.suit == Some(major) {
            let hcp = e.hcp;
            if hcp <= 7 {
                return Ok(passb(&format!("Transfer signoff in {} (weak)", sc(major))));
            }
            if mlen == 5 && _nt_top_inv_game(state, hcp, Some(NtSys::Plain(system))) {
                return Ok(bid(3, NOTRUMP, false, &format!("Transfer then game (5 major, choice of games; {} HCP)", hcp)));
            }
            if hcp <= 9 {
                return Ok(if mlen >= 6 {
                    bid(3, major, false, "Transfer then invite (6+ major)")
                } else {
                    bid(2, NOTRUMP, false, "Transfer then invite (5 major)")
                });
            }
            if hcp >= 16 {
                return Ok(bid(4, NOTRUMP, true, &format!("Transfer then quant slam-try ({} HCP)", hcp)));
            }
            return Ok(if mlen >= 6 {
                bid(4, major, false, "Transfer then game (6+ major)")
            } else {
                bid(3, NOTRUMP, false, "Transfer then game (5 major, choice of games)")
            });
        }
    }

    if op.level == 1
        && is_major(op.suit)
        && !state.my_bids.is_empty()
        && state.my_bids[0].level == 2
        && state.my_bids[0].suit == Some(NOTRUMP)
        && !state.opp_overcalled
        && !(p_last.is_pass || p_last.is_double || p_last.is_redouble)
        && p_last.suit.is_some()
    {
        let trump = op.suit.unwrap();
        let pls = p_last.suit.unwrap();
        let mut short_suit: Option<Suit> = None;
        let opener_min: i64;
        if pls == NOTRUMP && p_last.level == 3 {
            opener_min = 18;
        } else if pls == trump && p_last.level == 3 {
            opener_min = 16;
        } else if p_last.level == 3 && pls != trump {
            opener_min = 12;
            short_suit = Some(pls);
        } else {
            opener_min = 12;
        }
        let combined = e.hcp + opener_min;
        let short_fits = short_suit.is_some_and(|s| sl(e, s) >= 3 && sh(e, s) <= 3);
        if !_slam_already_explored(state)
            && (combined >= 30
                || (short_fits && combined >= 28)
                || (SW.JACOBY_RKC && opener_min == 12 && combined >= (if short_suit.is_some() { 27 } else { 28 })))
        {
            return Ok(bid(4, NOTRUMP, true, &format!("Jacoby 2NT slam-try: RKC ({}+{} combined, trump {})", e.hcp, opener_min, sc(trump))));
        }
        let n_my = state.my_bids.iter().filter(|b| nonpass(b)).count();
        let n_pd = state.partner_bids.iter().filter(|b| nonpass(b)).count();
        if SW.JACOBY_3M_RESP
            && SW.JACOBY_3M_OPENER
            && short_suit.is_some()
            && e.hcp >= 14
            && n_my == 1
            && n_pd == 2
            && system.has("resp.major.jacoby_2nt")
            && !system.has("resp.major.2nt_three_card_raise")
            && _jacoby_uncontested(state)
            && !state.my_bids.iter().any(|b| b.is_pass)
        {
            return Ok(bid(3, trump, false, &format!("3{}: slam interest over partner's shortness ({} HCP)", sc(trump), e.hcp)));
        }
        if pls == trump && p_last.level >= 4 {
            return Ok(passb(&format!("Jacoby 2NT: accept 4{} sign-off", sc(trump))));
        }
        if SW.P2NT_LIMIT && system.has("resp.major.2nt_three_card_raise") && pls == trump && p_last.level == 3 && e.hcp <= 11 {
            return Ok(passb(&format!("Limit 2NT: pass opener's 3{} sign-off ({} HCP)", sc(trump), e.hcp)));
        }
        return Ok(bid(4, trump, false, &format!("Jacoby 2NT: sign off in 4{} game", sc(trump))));
    }

    let r = _generic_responder_rebid(data_dir, state, e, p_last, Some(system))?;
    if r.is_pass {
        if let Some(net) = _game_values_net(state, e, system, data_dir, fl.benj_gf)? {
            return Ok(net);
        }
        if r.explanation.is_empty() {
            let st = match _stayman_2nt_game(state, e, Some(system), fl.nt_after_2c, fl.nt_after_1c != 0)? {
                Some(b) => Some(b),
                None => _xfer_4c_4m(state, e, NtSys::Plain(system))?,
            };
            if let Some(st) = st {
                return Ok(st);
            }
        }
    }
    Ok(r)
}

const ATTR_SUIT: &str = "AttributeError: 'NoneType' object has no attribute 'suit'";
const ATTR_LEVEL: &str = "AttributeError: 'NoneType' object has no attribute 'level'";

fn opx(state: &AuctionState) -> Result<&Bid, String> {
    state.opening_bid.as_ref().ok_or_else(|| ATTR_SUIT.to_string())
}
fn nt_or_none(s: Option<Suit>) -> bool {
    s.is_none() || s == Some(NOTRUMP)
}
fn min_hcp_for_lvl(lvl: i64) -> i64 {
    match lvl {
        1 => 0,
        2 => 6,
        3 => 9,
        4 => 12,
        _ => 14,
    }
}
fn nonp_last_is_p_last(state: &AuctionState) -> bool {
    let pd = seat_partner(state.seat);
    let Some(ip) = state.bids.iter().rposition(|(s, _)| *s == pd) else { return false };
    if state.bids[ip].1.is_pass {
        return false;
    }
    state.bids.iter().rposition(|(_, b)| !b.is_pass) == Some(ip)
}
fn bid_eq(a: &Bid, b: &Bid) -> bool {
    a.level == b.level
        && a.suit == b.suit
        && a.is_pass == b.is_pass
        && a.is_double == b.is_double
        && a.is_redouble == b.is_redouble
        && a.alert == b.alert
        && a.explanation == b.explanation
}

fn min_legal_level(state: &AuctionState, suit: Suit) -> Result<i64, String> {
    let mut highest_level = 0i64;
    let mut highest_suit: Option<Suit> = None;
    for (_seat, b) in &state.bids {
        if b.is_pass || b.is_double || b.is_redouble {
            continue;
        }
        let Some(bs) = b.suit else { continue };
        if b.level > highest_level || (b.level == highest_level && highest_suit.is_some() && bid_rank(bs)? > bid_rank(highest_suit.unwrap())?) {
            highest_level = b.level;
            highest_suit = Some(bs);
        }
    }
    let Some(hs) = highest_suit else { return Ok(1) };
    if bid_rank(suit)? > bid_rank(hs)? {
        return Ok(highest_level);
    }
    Ok(highest_level + 1)
}

fn b3(level: i64, suit: Suit, why: String) -> Bid {
    bid(level, suit, false, &why)
}
fn ba(level: i64, suit: Suit, why: String) -> Bid {
    bid(level, suit, true, &why)
}

pub fn _advance_partner_overcall(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let me = state.seat;
    let pd = seat_partner(me);
    if let Some(first_my_bid) = state.my_bids.first() {
        let is_overcall = !first_my_bid.is_pass
            && !first_my_bid.is_double
            && !first_my_bid.is_redouble
            && first_my_bid.suit.is_some()
            && first_my_bid.suit != Some(NOTRUMP);
        if is_overcall {
            return _overcaller_rebid(state, e, system);
        }
    }

    if let Some(a2) = _adv_2nt_ovc(state, e, system)? {
        return Ok(a2);
    }

    let p_last = state.partner_bids.last().ok_or_else(|| "IndexError: list index out of range".to_string())?;
    let hcp = e.hcp;

    let op = state.opening_bid.as_ref();
    'ijo: {
        if !(_ijo(system)) {
            break 'ijo;
        }
        let Some(opb) = op else { break 'ijo };
        if !(opb.level == 1 && !nt_or_none(opb.suit) && state.opener_seat == Some(crate::models::seat_next(me))) {
            break 'ijo;
        }
        if state.my_bids.iter().any(nonpass) || state.partner_bids.len() != 1 || nt_or_none(p_last.suit) {
            break 'ijo;
        }
        let plsuit = p_last.suit.unwrap();
        let want = if bid_rank(plsuit)? > bid_rank(opb.suit.unwrap())? { 2 } else { 3 };
        if p_last.level != want || state.bids.iter().filter(|(_, b)| !b.is_pass).count() != 2 {
            break 'ijo;
        }
        let pp = plsuit;
        let lp = sl(e, pp);
        if is_major(Some(pp)) && lp >= 2 {
            let sp = hcp + if lp >= 3 { 3 * e.voids + 2 * e.singletons + e.doubletons } else { 0 };
            if hcp >= 10 || (p_last.level == 3 && sp >= 7) {
                return Ok(b3(4, pp, format!("4{}: game opposite partner's intermediate jump", sc(pp))));
            }
            if hcp >= 8 && p_last.level == 2 {
                return Ok(b3(3, pp, format!("3{}: invite opposite partner's intermediate jump", sc(pp))));
            }
        }
        if (pp == CLUBS || pp == DIAMONDS) && _has_stopper(e, opb.suit.unwrap()) {
            if hcp >= 11 {
                return Ok(b3(3, NOTRUMP, "3NT: their suit held, partner's intermediate jump".into()));
            }
            if hcp >= 9 && p_last.level == 2 {
                return Ok(b3(2, NOTRUMP, "2NT: invite opposite partner's intermediate jump".into()));
            }
        }
        if (pp == CLUBS || pp == DIAMONDS) && lp >= 2 && hcp >= 13 {
            return Ok(b3(5, pp, format!("5{}: game opposite partner's intermediate jump", sc(pp))));
        }
        if (pp == CLUBS || pp == DIAMONDS) && p_last.level == 2 && ((lp >= 3 && 8 <= hcp) || (lp == 2 && 10 <= hcp)) {
            return Ok(b3(3, pp, format!("3{}: raise partner's intermediate jump", sc(pp))));
        }
    }

    let have_already_spoken = state.my_bids.iter().any(nonpass);
    let is_partner_game_signoff = !p_last.is_pass
        && !p_last.is_double
        && !p_last.is_redouble
        && p_last.suit.is_some()
        && ((p_last.suit == Some(NOTRUMP) && p_last.level >= 3)
            || (is_major(p_last.suit) && p_last.level >= 4)
            || ((p_last.suit == Some(CLUBS) || p_last.suit == Some(DIAMONDS)) && p_last.level >= 5)
            || p_last.level >= 6);
    if SW.X_4NT_MINOR
        && p_last.level == 4
        && p_last.suit == Some(NOTRUMP)
        && !state.my_bids.is_empty()
        && state.my_bids.iter().all(|b| b.is_double || b.is_pass)
        && state.my_bids.iter().any(|b| b.is_double)
    {
        let m = if sl(e, CLUBS) > sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
        let cand = b3(5, m, format!("5{}: my minor for partner's 4NT (both minors)", sc(m)));
        if legal(state, &cand)? {
            return Ok(cand);
        }
    }
    if SW.X_SLAM_VOID && have_already_spoken && p_last.level == 5 && !nt_or_none(p_last.suit) && state.my_bids.iter().all(|b| b.is_double || b.is_pass) && state.my_bids.iter().any(|b| b.is_double) {
        if let Some(ob) = state.opening_bid.as_ref() {
            if !nt_or_none(ob.suit) && ob.level >= 3 && slo(e, ob.suit) == 0 && slo(e, p_last.suit) >= 4 && e.hcp >= 13 {
                let ps = p_last.suit.unwrap();
                let cand = b3(6, ps, format!("6{}: void in their suit, {} of partner's suit", sc(ps), sl(e, ps)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    if have_already_spoken && is_partner_game_signoff {
        let ps = p_last.suit.unwrap();
        return Ok(passb(&format!("Respect partner's game signoff ({}{})", p_last.level, sc(ps))));
    }

    let op = state.opening_bid.as_ref();
    if SW.STRONG1C_DEF {
        let their = _their_system(me, Some(system));
        let their_strong = their.as_ref().is_some_and(|s| _strong_club(s));
        if their_strong
            && op.is_some()
            && op.unwrap().level == 1
            && op.unwrap().suit == Some(CLUBS)
            && state.opener_seat != Some(me)
            && state.opener_seat != Some(pd)
            && state.partner_bids.len() == 1
            && !have_already_spoken
            && !nt_or_none(p_last.suit)
            && !p_last.alert
            && 3 <= hcp
            && hcp <= 10
        {
            let ps = p_last.suit.unwrap();
            let n = sl(e, ps);
            if n >= 4 {
                let lvl = 4.min(n - 1);
                let cand = b3(lvl, ps, format!("{}{}: {}-card raise over their strong 1C", lvl, sc(ps), n));
                if lvl > p_last.level && legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if SW.S1C_RAISE3 && n == 3 && hcp >= 4 {
                let lvl = _cheapest_level_over_auction(state, ps)?;
                let cand = b3(lvl, ps, format!("{}{}: three-card raise over their strong 1C", lvl, sc(ps)));
                if lvl <= 2 && legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    let mich = _partner_michaels(state, Some(system));
    if let Some((majors, minor_unknown)) = mich {
        if !state.my_bids.iter().any(nonpass) {
            let mut best: Option<(Suit, (i64, bool))> = None;
            for &m in &majors {
                let k = (sl(e, m), m == HEARTS);
                if best.map_or(true, |(_, bk)| k > bk) {
                    best = Some((m, k));
                }
            }
            let Some((best, _)) = best else { return Err("ValueError: max() iterable argument is empty".into()) };
            let blen = sl(e, best);
            if blen >= 3 || !minor_unknown || (blen >= 2 && hcp <= 5) {
                let mut lvl = _cheapest_level_over_auction(state, best)?;
                if hcp >= 13 && blen >= 3 {
                    lvl = lvl.max(4);
                } else if 10 <= hcp && hcp <= 12 && blen >= 3 {
                    lvl = lvl.max(3);
                }
                let contested = state.last_non_pass.as_ref().is_some_and(|(s, _)| *s != pd);
                if lvl <= 4 && !(contested && lvl >= 4 && hcp < 8 && blen < 4) {
                    return Ok(b3(lvl, best, format!("Advance Michaels: {} {} ({} HCP)", blen, sc(best), hcp)));
                }
            }
            let cand = ba(2, NOTRUMP, "Advance Michaels: 2NT asks for partner's minor".into());
            if legal(state, &cand)? {
                return Ok(cand);
            }
            let lvl = _cheapest_level_over_auction(state, CLUBS)?;
            if lvl <= 3 {
                return Ok(b3(lvl, CLUBS, "Advance Michaels: clubs, pass or correct".into()));
            }
        }
    }

    let op = state.opening_bid.as_ref();
    if let Some(opb) = op {
        if opb.level == 1 && opb.suit == Some(NOTRUMP) && p_last.level == 2 && p_last.suit == Some(CLUBS) && (p_last.alert || system.has("def.1nt.landy")) && state.partner_bids.len() == 1 {
            let sp = sl(e, SPADES);
            let hr = sl(e, HEARTS);
            if sp >= 4 && sp >= hr {
                let level = if hcp >= 10 { 4 } else { 2 };
                return Ok(b3(level, SPADES, format!("Advance Landy: {}♠ ≥ {}♥, {} HCP", sp, hr, hcp)));
            }
            if hr >= 4 {
                let level = if hcp >= 10 { 4 } else { 2 };
                return Ok(b3(level, HEARTS, format!("Advance Landy: {}♥, {} HCP", hr, hcp)));
            }
            if sp >= 3 && sp > hr {
                return Ok(b3(2, SPADES, format!("Landy preference: {}♠ > {}♥ ({} HCP)", sp, hr, hcp)));
            }
            if hr >= 3 && hr > sp {
                return Ok(b3(2, HEARTS, format!("Landy preference: {}♥ > {}♠ ({} HCP)", hr, sp, hcp)));
            }
            return Ok(ba(2, DIAMONDS, format!("Landy 2♦ pass-or-correct: {}-{} majors equal, {} HCP", sp, hr, hcp)));
        }
    }

    if let Some(opb) = op {
        if opb.level == 1
            && opb.suit == Some(NOTRUMP)
            && system.has("def.1nt.multi_landy")
            && p_last.alert
            && p_last.level == 2
            && p_last.suit != Some(CLUBS)
            && state.partner_bids.len() == 1
            && state.my_bids.is_empty()
        {
            let sp = sl(e, SPADES);
            let hr = sl(e, HEARTS);
            if p_last.suit == Some(DIAMONDS) {
                if hcp >= 12 {
                    return Ok(ba(3, DIAMONDS, format!("Multi-Landy 3D: ask for the major ({} HCP)", hcp)));
                }
                if hr >= 3 && (sp <= 1 || (sp == 2 && hcp >= 9)) {
                    return Ok(ba(2, SPADES, format!("Multi-Landy 2S: pass with spades, else 3H ({}-{})", sp, hr)));
                }
                return Ok(ba(2, HEARTS, format!("Multi-Landy 2H: pass or correct ({}-{})", sp, hr)));
            }
            if is_major(p_last.suit) {
                let mm = p_last.suit.unwrap();
                let fit = sl(e, mm);
                if fit >= 4 && hcp >= 10 {
                    return Ok(b3(4, mm, format!("Multi-Landy: game in {}, {} cards", sc(mm), fit)));
                }
                if fit >= 3 && hcp >= 11 {
                    return Ok(b3(3, mm, format!("Multi-Landy: invite in {}", sc(mm))));
                }
                if fit >= 2 {
                    return Ok(passb(&format!("Multi-Landy: play 2{} ({} cards)", sc(mm), fit)));
                }
                return Ok(ba(2, NOTRUMP, "Multi-Landy 2NT: short in the major, which minor?".into()));
            }
            if p_last.suit == Some(NOTRUMP) {
                let m = if sl(e, CLUBS) >= sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
                return Ok(b3(3, m, format!("Multi-Landy 2NT: choose {}", sc(m))));
            }
        }
    }

    if p_last.is_double {
        let responder_lho = !state.lho_bids.is_empty() && state.opener_seat.is_some() && state.opener_seat != Some(crate::models::seat_next(me));
        if system.has("comp.responsive_double") && responder_lho && !state.lho_bids.is_empty() {
            let lho_last = state.lho_bids.last().unwrap();
            let opener_suit = opx(state)?.suit;
            if let Some(osu) = opener_suit {
                if osu != NOTRUMP && !lho_last.is_pass && !lho_last.is_double && lho_last.suit == Some(osu) && 6 <= hcp && hcp <= 10 {
                    let unbid_pair: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&s| s != osu).collect();
                    let mut long_pair = unbid_pair.clone();
                    long_pair.sort_by(|a, b| sl(e, *b).cmp(&sl(e, *a)));
                    if sl(e, long_pair[0]) >= 3 && sl(e, long_pair[1]) >= 3 && legal(state, &double(""))? {
                        return Ok(double("Responsive double — pick a suit"));
                    }
                }
            }
        }

        let opener_lvl = state.opening_bid.as_ref().map_or(1, |b| b.level);

        if hcp >= 11 {
            for m in [SPADES, HEARTS] {
                if sl(e, m) >= 7 && e.losers <= 4 {
                    return Ok(b3(6, m, format!("Slam after takeout X: 7+{}, LTC≤4", sc(m))));
                }
            }
        }
        if hcp >= 12 && opener_lvl >= 3 && slo(e, opx(state)?.suit) <= 1 {
            for m in [SPADES, HEARTS] {
                if sl(e, m) >= 6 {
                    let ob = opx(state)?;
                    let cue_lvl = ob.level + 1;
                    let os = ob.suit.ok_or_else(|| "AttributeError: 'NoneType' object has no attribute 'to_char'".to_string())?;
                    return Ok(ba(cue_lvl, os, format!("Cuebid slam try: 6+{}, {} HCP after takeout X", sc(m), hcp)));
                }
            }
        }
        if hcp >= 12 && opener_lvl <= 2 {
            let ob = opx(state)?;
            let os = ob.suit.ok_or_else(|| "AttributeError: 'NoneType' object has no attribute 'to_char'".to_string())?;
            return Ok(ba(opener_lvl + 1, os, format!("Cuebid {}{}: GF after partner's takeout X ({} HCP)", opener_lvl + 1, sc(os), hcp)));
        }
        let op_ = if SW.X1NT_PEN { Some(state.opening_bid.as_ref().ok_or_else(|| ATTR_LEVEL.to_string())?) } else { None };
        if op_.is_some_and(|op_| op_.level == 1 && op_.suit == Some(NOTRUMP)) && state.partner_bids.len() == 1 && state.partner_bids[0].is_double {
            let opp_nonpass = {
                let opener_list_is_lho = state.opener_seat == Some(crate::models::seat_next(me));
                let opener_list_is_rho = state.opener_seat.is_some() && state.opener_seat != Some(me) && state.opener_seat != Some(pd) && !opener_list_is_lho;
                let skip = |list: &Vec<Bid>, is_op_list: bool| -> usize {
                    let mut n = 0;
                    let mut skipped = !is_op_list;
                    for b in list {
                        if b.is_pass {
                            continue;
                        }
                        if !skipped {
                            skipped = true;
                            continue;
                        }
                        n += 1;
                    }
                    n
                };
                skip(&state.rho_bids, opener_list_is_rho) + skip(&state.lho_bids, opener_list_is_lho)
            };
            if opp_nonpass == 0 && hcp >= 5 {
                return Ok(passb("Pass partner's penalty X of their 1NT"));
            }
        }
        let mut majors = [SPADES, HEARTS];
        if SW.TOX_ADV_LONG {
            majors.sort_by(|a, b| (-sl(e, *a)).cmp(&(-sl(e, *b))));
            let opening_suit = state.opening_bid.as_ref().map(|b| b.suit).ok_or_else(|| ATTR_SUIT.to_string())?;
            let pick = if crate::fixes::on("TOX_ADV_LONG_OTHER") {
                majors.iter().copied().find(|&m| Some(m) != opening_suit)
            } else {
                majors.first().copied()
            };
            if let Some(m) = pick {
                if Some(m) != state.opening_bid.as_ref().map(|b| b.suit).ok_or_else(|| ATTR_SUIT.to_string())? && sl(e, m) >= 6 && 4 <= hcp && hcp <= 8 && opener_lvl == 1 {
                    let cand = b3(3, m, format!("Advance takeout double: jump in my {}-card {}", sl(e, m), sc(m)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
        }
        for &m in majors.iter() {
            if Some(m) == opx(state)?.suit {
                continue;
            }
            if sl(e, m) >= 4 {
                let mut lvl = min_legal_level(state, m)?;
                if 9 <= hcp && hcp <= 11 && opener_lvl <= 2 {
                    lvl = lvl.max(opener_lvl + 1);
                }
                if opener_lvl >= 3 && sl(e, m) >= 5 && hcp >= 6 {
                    lvl = lvl.max(4);
                }
                if hcp < min_hcp_for_lvl(lvl) {
                    continue;
                }
                return Ok(b3(lvl, m, "Advance takeout double: 4-card major".into()));
            }
        }
        let osuit = opx(state)?.suit;
        let non_opener: Vec<Suit> = [DIAMONDS, CLUBS, HEARTS, SPADES].into_iter().filter(|&s| Some(s) != osuit).collect();
        let mut long_first = non_opener.clone();
        long_first.sort_by(|a, b| (-sl(e, *a)).cmp(&(-sl(e, *b))));
        let forced_high = opener_lvl >= 3;
        if opener_lvl >= 4
            && state.last_non_pass.as_ref().is_some_and(|(s, b)| b.is_double && *s == pd)
            && hcp < 10
            && ![SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&x| Some(x) != osuit).any(|x| sl(e, x) >= 5)
        {
            return Ok(passb("Leave partner's double of their 4-level preempt in"));
        }
        let doubled: Option<&Bid> = state.bids.iter().rev().map(|(_, b)| b).find(|b| !(b.is_pass || b.is_double || b.is_redouble));
        let forced = forced_high
            || (state.last_non_pass.as_ref().is_some_and(|(s, b)| *s == pd && b.is_double)
                && doubled.is_some()
                && !nt_or_none(doubled.unwrap().suit));
        if forced {
            if let Some(d) = doubled {
                if d.suit != Some(NOTRUMP) {
                    let tl = slo(e, d.suit);
                    let one_lvl_ok = !(SW.X_PASS_6 && d.level == 1) || tl >= 6;
                    if one_lvl_ok && (tl >= 5 || (tl >= 4 && d.suit.map_or(0, |s| sh(e, s)) >= 4)) {
                        let ds = d.suit.ok_or_else(|| "AttributeError: 'NoneType' object has no attribute 'to_char'".to_string())?;
                        return Ok(passb(&format!("Pass partner's double for penalty: {} {}", tl, sc(ds))));
                    }
                }
            }
        }
        for &m in &long_first {
            if sl(e, m) >= 5 {
                let lvl = min_legal_level(state, m)?;
                let mut mh = min_hcp_for_lvl(lvl);
                if forced && (lvl <= 3 || forced_high) {
                    mh = 0;
                }
                if forced_high && hcp >= 13 && _has_stopper(e, osuit.ok_or_else(|| ATTR_SUIT.to_string())?) && (m == CLUBS || m == DIAMONDS) {
                    break;
                }
                if hcp < mh {
                    continue;
                }
                return Ok(b3(lvl, m, format!("Advance takeout double: longest {}-card suit ({})", sl(e, m), sc(m))));
            }
        }
        if hcp >= 8 && _has_stopper(e, osuit.ok_or_else(|| ATTR_SUIT.to_string())?) && e.is_balanced {
            let nt_level = if opener_lvl >= 3 { 3 } else if opener_lvl == 2 { 2 } else { 1 };
            return Ok(b3(nt_level, NOTRUMP, format!("Advance takeout dbl: {}NT (stopper)", nt_level)));
        }
        if hcp >= 11 && opener_lvl <= 2 {
            let os = osuit.ok_or_else(|| "AttributeError: 'NoneType' object has no attribute 'to_char'".to_string())?;
            return Ok(ba(opener_lvl + 1, os, "Cuebid: game interest after takeout double".into()));
        }
        let opp_suits = &state.suit_bid_by_opps;
        for m in [DIAMONDS, CLUBS] {
            if opp_suits.contains(&m) {
                continue;
            }
            if sl(e, m) >= 4 {
                let lvl = min_legal_level(state, m)?;
                let mut mh = min_hcp_for_lvl(lvl);
                if forced && (lvl <= 3 || forced_high) {
                    mh = 0;
                }
                if hcp < mh {
                    continue;
                }
                return Ok(b3(lvl, m, "Advance takeout double: minor".into()));
            }
        }
        if forced {
            let unbid: Vec<Suit> = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|x| !opp_suits.contains(x) && sl(e, *x) >= 3).collect();
            if !unbid.is_empty() {
                let mut best: Option<(Suit, (i64, i64))> = None;
                for &x in &unbid {
                    let k = (sl(e, x), -min_legal_level(state, x)?);
                    if best.map_or(true, |(_, bk)| k > bk) {
                        best = Some((x, k));
                    }
                }
                let m = best.unwrap().0;
                let lvl = min_legal_level(state, m)?;
                if lvl <= 3 {
                    return Ok(b3(lvl, m, format!("Advance takeout double: best unbid suit ({} {})", sl(e, m), sc(m))));
                }
            }
        }
        return Ok(passb(""));
    }

    let i_doubled = state.my_bids.iter().any(|b| b.is_double);
    let opener_suit_now = state.opening_bid.as_ref().map(|b| b.suit);
    let cue_after = if SW.CUE_REPLY_ORDER && i_doubled {
        let idx_x = state.bids.iter().rposition(|(s, b)| *s == me && b.is_double).unwrap();
        state.bids[idx_x + 1..].iter().any(|(s, b)| *s == pd && !b.is_pass && !b.is_double)
    } else {
        true
    };
    if i_doubled
        && cue_after
        && state.my_bids.last().is_some_and(|b| b.is_double)
        && opener_suit_now.is_some_and(|s| s.is_some())
        && p_last.suit == opener_suit_now.unwrap()
        && p_last.level > opx(state)?.level
        && !p_last.is_pass
        && !p_last.is_double
    {
        let osn = opener_suit_now.unwrap().unwrap();
        let mut best_major: Option<Suit> = None;
        let mut best_len = 0i64;
        for m in [SPADES, HEARTS] {
            if SW.CUE_REPLY_ORDER && state.suit_bid_by_opps.contains(&m) {
                continue;
            }
            if sl(e, m) > best_len {
                best_len = sl(e, m);
                best_major = Some(m);
            }
        }
        if let Some(bm) = best_major {
            if best_len >= 4 {
                let lvl = min_legal_level(state, bm)?;
                return Ok(ba(lvl, bm, format!("Reply to cuebid: showing {} {} ({} HCP)", best_len, sc(bm), hcp)));
            }
        }
        for m in [DIAMONDS, CLUBS] {
            if m == osn {
                continue;
            }
            if sl(e, m) >= 4 {
                let lvl = min_legal_level(state, m)?;
                return Ok(ba(lvl, m, format!("Reply to cuebid: {} suit, no major", sc(m))));
            }
        }
        let nt_lvl = min_legal_level(state, NOTRUMP)?;
        return Ok(ba(nt_lvl, NOTRUMP, "Reply to cuebid: NT, no clear strain".into()));
    }

    let mut est: Option<i64> = None;
    if !state.my_bids.is_empty() && state.my_bids.iter().all(|b| b.is_double) && !nt_or_none(p_last.suit) && !p_last.is_double {
        est = _partner_answer_strength(state)?;
    }
    if let Some(est) = est {
        let ps = p_last.suit.unwrap();
        let support = sl(e, ps);
        let game: i64 = if ps == NOTRUMP { 3 } else if is_major(Some(ps)) { 4 } else { 5 };
        if SW.WEAK2_X_NT
            && (ps == CLUBS || ps == DIAMONDS)
            && e.is_balanced
            && state.opening_bid.as_ref().is_some_and(|b| b.level == 2)
            && hcp >= 17
            && state.suit_bid_by_opps.iter().all(|&x| _has_stopper(e, x))
        {
            let cand = b3(3, NOTRUMP, format!("3NT: {} balanced after my double, their suit stopped", hcp));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if support >= 4 {
            let tight = SW.TOX_RAISE_TIGHT && hcp <= 18;
            let t = if tight { 2 } else { 0 };
            let total = hcp + est + if tight { 2 * e.voids + e.singletons } else { 3 * e.voids + 2 * e.singletons };
            let lvl: i64 = if total >= 25 + t || (game == 5 && total >= 28 + t) {
                game
            } else if total >= 23 + t {
                (p_last.level + 2).min(game - 1)
            } else if total >= 21 + t {
                p_last.level + 1
            } else {
                0
            };
            if lvl != 0 && lvl >= _cheapest_level_over_auction(state, ps)? && lvl <= game {
                return Ok(b3(lvl, ps, format!("Raise partner's answer to my X: {} cards, ~{} combined", support, total)));
            }
        }
        let opp: Vec<Suit> = state.suit_bid_by_opps.clone();
        if hcp >= 18 && opp.iter().all(|&x| _has_stopper(e, x)) {
            let nt = _cheapest_level_over_auction(state, NOTRUMP)?;
            let lvl = if hcp + est >= 25 { 3 } else { 2 };
            if nt <= lvl {
                return Ok(b3(lvl, NOTRUMP, format!("{}NT: {} HCP after partner answered my double", lvl, hcp)));
            }
        }
        if hcp >= 17 {
            for x in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                if !opp.contains(&x) && x != ps && sl(e, x) >= 5 && sh(e, x) >= 5 {
                    let lvl = _cheapest_level_over_auction(state, x)?;
                    if lvl <= 3 {
                        return Ok(b3(lvl, x, format!("Doubler shows a strong {} suit ({} HCP)", sc(x), hcp)));
                    }
                }
            }
        }
        return Ok(passb("Doubler: partner answered my double, no extras — pass"));
    }

    if !nt_or_none(p_last.suit) {
        let suit = p_last.suit.unwrap();
        let fit = sl(e, suit);
        let opener_suit = opx(state)?.suit;
        let is_my_first_call = !state.my_bids.iter().any(nonpass);
        if system.has("comp.unassuming_cue_bids")
            && is_my_first_call
            && fit >= 3
            && opener_suit.is_some()
            && opener_suit != Some(suit)
            && 10 <= hcp
            && hcp <= 12
            && p_last.level <= 2
        {
            let osu = opener_suit.unwrap();
            let mut cue_level = state.last_level;
            if let Some(lsb) = state.last_suit_bid {
                if lsb != SPADES && bid_rank(osu)? <= bid_rank(lsb)? {
                    cue_level = state.last_level + 1;
                }
            }
            if SW.UCB_LEVEL_FIX {
                cue_level = _cheapest_level_over_auction(state, osu)?;
                if cue_level > 3 {
                    cue_level = 0;
                }
            }
            if cue_level != 0 {
                return Ok(ba(cue_level, osu, format!("Unassuming cue-bid: limit raise+ of {} (10-12 HCP, 3+ support)", sc(suit))));
            }
        }
        let rho: Option<&Bid> = state.bids.last().map(|(_, b)| b);
        let over_bid = SW.ADV_JR_OVER_BID && rho.is_some_and(|r| !nt_or_none(r.suit) && r.suit != Some(suit) && r.level == 2);
        if SW.ADV_JUMP_RAISE
            && is_my_first_call
            && p_last.level == 1
            && is_major(Some(suit))
            && fit >= 4
            && 6 <= hcp
            && hcp <= 9
            && rho.is_some_and(|r| r.is_pass || over_bid)
            && !(over_bid && state.bids.iter().any(|(s, _)| *s == me))
        {
            let mut lv = if fit >= 5 && (e.singletons + e.voids) >= 1 { 4 } else { 3 };
            if over_bid && e.voids >= 1 {
                lv = 4;
            }
            let x = b3(lv, suit, format!("{}{}: preemptive raise of the overcall ({} trumps, {} HCP)", lv, sc(suit), fit, hcp));
            if legal(state, &x)? {
                return Ok(x);
            }
        }
        let rl3 = state.last_non_pass.as_ref();
        if SW.ADV_5M_3LVL
            && is_my_first_call
            && p_last.level == 3
            && is_major(Some(suit))
            && rl3.is_some_and(|(s, b)| *s == seat_partner(crate::models::seat_next(me)) && !b.is_double && !b.is_redouble && !nt_or_none(b.suit) && b.suit != Some(suit) && b.level == 4)
            && hcp >= 6
        {
            let t3 = rl3.unwrap().1.suit.unwrap();
            let short3 = sl(e, t3);
            if fit >= 5 || (fit >= 4 && short3 <= 1) || (fit >= 3 && short3 == 0) {
                let x = b3(5, suit, format!("5{} over their 4{} (partner's 3-level overcall): {} trumps, {} {}", sc(suit), sc(t3), fit, short3, sc(t3)));
                if legal(state, &x)? {
                    return Ok(x);
                }
            }
        }
        let rho_last = state.last_non_pass.as_ref();
        if SW.ADV_SAVE_5M
            && is_my_first_call
            && p_last.level == 4
            && is_major(Some(suit))
            && rho_last.is_some_and(|(s, b)| *s == seat_partner(crate::models::seat_next(me)) && !b.is_double && !b.is_redouble && !nt_or_none(b.suit) && b.suit != Some(suit) && b.level == 4)
        {
            let t = rho_last.unwrap().1.suit.unwrap();
            let short = sl(e, t);
            let fives = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|&x| x != t && x != suit && sl(e, x) >= 5).count() as i64;
            if short == 0 && fit >= 4 && hcp >= 8 {
                let x = b3(6, suit, format!("6{}: void in their {}, {} trumps ({} HCP)", sc(suit), sc(t), fit, hcp));
                if legal(state, &x)? {
                    return Ok(x);
                }
            }
            let side7 = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().any(|x| x != t && x != suit && sl(e, x) >= 7);
            let aces = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|&x| e.has_ace[x as usize]).count() as i64;
            if SW.ADV_4NT_RKC && _strong_club(system) && fit >= 3 && short <= 1 && aces >= 1 && (hcp >= 10 || (fit >= 4 && hcp >= 7) || side7) {
                let x = ba(4, NOTRUMP, format!("4NT RKC for {} over their 4{} ({} trumps, {} {}, {} HCP)", sc(suit), sc(t), fit, short, sc(t), hcp));
                if legal(state, &x)? {
                    return Ok(x);
                }
            }
            if (fit >= 3 && short <= 1) || (fit >= 4 && short <= 2) || (fit == 2 && short == 0 && fives >= 2) {
                let x = b3(5, suit, format!("5{} over their 4{}: {} trumps, {} {}", sc(suit), sc(t), fit, short, sc(t)));
                if legal(state, &x)? {
                    return Ok(x);
                }
            }
            if fit <= 3 && hcp <= 9 && !(SW.ADV_5M_2T && fit == 2 && short <= 2 && hcp >= 8) {
                return Ok(passb(&format!("Pass their 4{}: {} trumps, {} {}", sc(t), fit, short, sc(t))));
            }
            if SW.ADV_5M_VALUES {
                let side7 = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().any(|x| x != t && x != suit && sl(e, x) >= 7);
                if fit == 2 && side7 && hcp >= 11 && (short == 0 || hcp >= 15) {
                    let x = b3(6, suit, format!("6{}: seven-card side suit, {} HCP over their 4{}", sc(suit), hcp, sc(t)));
                    if legal(state, &x)? {
                        return Ok(x);
                    }
                }
                if (fit >= 3 && hcp >= 10) || (SW.ADV_5M_2T && fit == 2 && short <= 2 && hcp >= 8) {
                    let x = b3(5, suit, format!("5{} over their 4{} with values: {} trumps, {} HCP", sc(suit), sc(t), fit, hcp));
                    if legal(state, &x)? {
                        return Ok(x);
                    }
                }
            }
        }
        let rl = state.last_non_pass.as_ref();
        if SW.ADV_6M_VOID
            && p_last.level == 5
            && is_major(Some(suit))
            && rl.is_some_and(|(s, b)| *s != me && *s != pd && !b.is_double && !b.is_redouble && !nt_or_none(b.suit) && b.suit != Some(suit) && b.level == 5)
            && fit >= 2
            && hcp >= 10
            && e.voids >= 1
        {
            let rs = rl.unwrap().1.suit.unwrap();
            let x = b3(6, suit, format!("6{}: a void, {} trumps, {} HCP over their 5{}", sc(suit), fit, hcp, sc(rs)));
            if legal(state, &x)? {
                return Ok(x);
            }
        }
        if fit >= 3 {
            if p_last.level >= 3 && is_major(Some(suit)) && hcp >= 9 && _cheapest_level_over_auction(state, suit)? <= 4 {
                return Ok(b3(4, suit, format!("Raise partner's {}{} overcall to game ({} cards, {} HCP)", p_last.level, sc(suit), fit, hcp)));
            }
            if 6 <= hcp && hcp <= 10 {
                if SW.OVC_RAISE4 && p_last.level + 1 >= 4 && fit <= 3 {
                    return Ok(passb(&format!("Pass partner's {}{}: three trumps, no raise to the {} level", p_last.level, sc(suit), p_last.level + 1)));
                }
                if SW.OVC_RAISE4_4T && p_last.level + 1 >= 4 {
                    let quiet = fit == 4 && state.last_non_pass.as_ref().is_some_and(|(s, b)| *s == pd && bid_eq(b, p_last));
                    if quiet || (p_last.level + 1 >= 6 && e.voids == 0) {
                        return Ok(passb(&format!("Pass partner's {}{}: {} trumps, no raise to the {} level", p_last.level, sc(suit), fit, p_last.level + 1)));
                    }
                }
                let lxo: Option<&(crate::models::Seat, Bid)> = state.bids.last();
                let new_suit = SW.OVC_JUMP_4T_NEW
                    && lxo.is_some_and(|(_, lx)| !lx.is_pass && !lx.is_double && !lx.is_redouble && lx.level == 2 && !nt_or_none(lx.suit) && lx.suit != Some(suit) && 5 <= hcp && hcp <= 8);
                let prec_ = system.strong_open_call == "1C";
                if SW.OVC_JUMP_4T
                    && fit >= 4
                    && p_last.level == 1
                    && is_major(Some(suit))
                    && lxo.is_some_and(|(lx_s, lx)| ((lx.is_double && prec_) || (new_suit && (prec_ || SW.OVC_JUMP_4T_NEW21))) && *lx_s != me && *lx_s != pd)
                {
                    let lx = &lxo.unwrap().1;
                    let j = b3(3, suit, format!("Preemptive jump raise of the overcall: {} trumps over their {} ({} HCP)", fit, if lx.is_double { "double" } else { "bid" }, hcp));
                    if legal(state, &j)? {
                        return Ok(j);
                    }
                }
                let op_ = state.opening_bid.as_ref();
                let nonp_: Vec<&Bid> = state.bids.iter().map(|(_, b)| b).filter(|b| !b.is_pass).collect();
                if SW.ACOL_ADVANCES && op_.is_some() && state.partner_bids.iter().filter(|b| !b.is_pass).count() == 1 {
                    let op_ = op_.unwrap();
                    if suit == CLUBS || suit == DIAMONDS {
                        for mm in [SPADES, HEARTS] {
                            if sl(e, mm) >= 7 && !state.suit_bid_by_opps.contains(&mm) {
                                let c = b3(_cheapest_level_over_auction(state, mm)?, mm, format!("{}-card {} of my own before raising partner's minor", sl(e, mm), sc(mm)));
                                if c.level <= 3 && legal(state, &c)? {
                                    return Ok(c);
                                }
                            }
                        }
                    }
                    if _ijo(system) && hcp < 8 && op_.level == 1 && !nt_or_none(op_.suit) && state.opener_seat == Some(crate::models::seat_next(me)) && nonp_.len() == 2 && nonp_last_is_p_last(state) {
                        if p_last.level == (if bid_rank(suit)? > bid_rank(op_.suit.unwrap())? { 2 } else { 3 }) {
                            return Ok(passb(&format!("Pass partner's intermediate jump: {} HCP", hcp)));
                        }
                    }
                    if _is_call(op_, 1, NOTRUMP)
                        && state.opener_seat != Some(me)
                        && state.opener_seat != Some(pd)
                        && p_last.level == 2
                        && is_major(Some(suit))
                        && !state.my_bids.iter().any(nonpass)
                        && nonp_last_is_p_last(state)
                    {
                        if fit >= 4 && e.singletons + e.voids >= 1 && hcp >= 8 {
                            let c = b3(4, suit, format!("4{}: {} trumps and shortness over partner's 2{} (their 1NT)", sc(suit), fit, sc(suit)));
                            if legal(state, &c)? {
                                return Ok(c);
                            }
                        }
                        if hcp <= 9 {
                            return Ok(passb(&format!("Pass partner's 2{} over their 1NT: {} trumps, {} HCP", sc(suit), fit, hcp)));
                        }
                    }
                }
                let x = b3(p_last.level + 1, suit, "Simple raise of overcall".into());
                if SW.ADV_RAISE_STALE && !legal(state, &x)? {
                    let lv = _cheapest_level_over_auction(state, suit)?;
                    if fit >= 4 && lv <= 3 {
                        return Ok(b3(lv, suit, format!("Compete in partner's overcall suit: {} trumps", fit)));
                    }
                    return Ok(passb("Raise of the overcall no longer available: pass"));
                }
                return Ok(x);
            }
            if 11 <= hcp && hcp <= 12 && p_last.level <= 2 {
                return Ok(b3(p_last.level + 2, suit, "Limit raise of overcall".into()));
            }
            if hcp >= 13 && is_major(Some(suit)) {
                return Ok(b3(4, suit, "Game raise of major overcall".into()));
            }
            if hcp >= 10 && e.is_balanced && p_last.level >= 3 && _cheapest_level_over_auction(state, NOTRUMP)? <= 3 {
                return Ok(b3(3, NOTRUMP, format!("3NT advance after partner's {}{} overcall", p_last.level, sc(suit))));
            }
        }
        let ml = |s: Suit| min_legal_level(state, s);
        if let Some(adv) = _advance_new_suit_or_nt(state, e, &ml, &[suit])? {
            return Ok(adv);
        }
    }

    if p_last.suit == Some(NOTRUMP)
        && p_last.level == 1
        && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s != me && *s != pd)
        && state.my_bids.is_empty()
    {
        let mut order = [SPADES, HEARTS, DIAMONDS, CLUBS];
        order.sort_by(|a, b| (-sl(e, *a)).cmp(&(-sl(e, *b))));
        for s in order {
            if state.suit_bid_by_opps.contains(&s) {
                continue;
            }
            let n = sl(e, s);
            if n < 6 {
                break;
            }
            let lvl = min_legal_level(state, s)?;
            if lvl <= 3 || (lvl == 4 && n >= 7 && hcp >= 6) {
                return Ok(b3(lvl, s, format!("Compete in my {}-card {} over partner's 1NT", n, sc(s))));
            }
            break;
        }
    }

    Ok(passb(""))
}

pub trait ToR {
    fn r(self) -> R;
}
impl ToR for Option<Bid> {
    fn r(self) -> R {
        Ok(self)
    }
}
impl ToR for R {
    fn r(self) -> R {
        self
    }
}
macro_rules! or_chain {
    ($($e:expr),+ $(,)?) => {{
        let mut r: Option<Bid> = None;
        $( if r.is_none() { r = ToR::r($e)?; } )+
        r
    }};
}
macro_rules! try_ret {
    ($e:expr, $state:expr) => {
        if let Some(x) = ToR::r($e)? {
            if legal($state, &x)? {
                return Ok(x);
            }
        }
    };
}

pub fn py_repr_str(s: &str) -> String {
    let q = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut o = String::new();
    o.push(q);
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c == q => {
                o.push('\\');
                o.push(c)
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => o.push_str(&format!("\\x{:02x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push(q);
    o
}
pub fn py_repr_bid(b: &Bid) -> String {
    let suit = match b.suit {
        None => "None".to_string(),
        Some(s) => {
            let nm = ["SPADES", "HEARTS", "DIAMONDS", "CLUBS", "NOTRUMP"].get(s as usize).copied().unwrap_or("?");
            format!("<Suit.{}: {}>", nm, s)
        }
    };
    let pb = |x: bool| if x { "True" } else { "False" };
    format!(
        "Bid(level={}, suit={}, is_pass={}, is_double={}, is_redouble={}, alert={}, explanation={})",
        b.level,
        suit,
        pb(b.is_pass),
        pb(b.is_double),
        pb(b.is_redouble),
        pb(b.alert),
        py_repr_str(&b.explanation)
    )
}
fn tl(s: &str) -> String {
    s.to_lowercase()
}

pub fn _kokish_21(data_dir: &Path, state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.KOKISH_21 || system.name != "TwoOverOne" {
        return Ok(None);
    }
    let me = state.seat;
    let pd = seat_partner(me);
    if state.bids.iter().any(|(s, b)| *s != me && *s != pd && !b.is_pass && !(SW.KOKISH_21C && (b.is_double || b.is_redouble))) {
        return Ok(None);
    }
    let seq: Vec<&(u8, Bid)> = state.bids.iter().filter(|(s, b)| (*s == me || *s == pd) && !b.is_pass).collect();
    let want = [(2, Some(CLUBS)), (2, Some(DIAMONDS)), (2, Some(HEARTS))];
    if seq.len() < 3 || !(0..3).all(|i| (seq[i].1.level, seq[i].1.suit) == want[i]) || seq[0].0 != pd {
        return Ok(None);
    }
    if seq.len() == 3 {
        return Ok(Some(bid(2, SPADES, true, "Kokish: 2S relay over partner's 2H")));
    }
    if SW.KOKISH_21B
        && seq.len() == 5
        && (seq[3].1.level, seq[3].1.suit) == (2, Some(SPADES))
        && seq[4].1.level == 3
        && (seq[4].1.suit == Some(CLUBS) || seq[4].1.suit == Some(DIAMONDS))
        && sl(e, HEARTS) >= 3
    {
        return Ok(Some(bid(3, HEARTS, false, "Kokish: 3H, heart support below game (slow)")));
    }
    if seq.len() == 5 && (seq[3].1.level, seq[3].1.suit) == (2, Some(SPADES)) && (seq[4].1.level, seq[4].1.suit) == (2, Some(NOTRUMP)) {
        let calls: Vec<Bid> = state.bids.iter().map(|(_, b)| b.clone()).collect();
        let i2h = calls.iter().position(|b| b.level == 2 && b.suit == Some(HEARTS)).ok_or_else(|| "StopIteration".to_string())?;
        let mut reduced: Vec<Bid> = calls[..i2h].to_vec();
        reduced.extend_from_slice(&calls[(i2h + 4).min(calls.len())..]);
        let red = parse_auction(state.seat, state.dealer, &reduced, state.vulnerability);
        let r = decide_bid(data_dir, &red, e, system, None)?;
        if legal(state, &r)? {
            return Ok(Some(r));
        }
    }
    Ok(None)
}

pub fn _sanity_wrap(data_dir: &Path, raw_in: &Bid, state: &AuctionState, fl: &Flags, eval_: &HandEval, system: &BiddingSystem) -> Bid {
    let mut raw = raw_in.clone();
    match sanity_inner(data_dir, &mut raw, state, fl, eval_, system) {
        Ok(b) => b,
        Err(_) => raw,
    }
}

fn sanity_inner(data_dir: &Path, raw: &mut Bid, state: &AuctionState, fl: &Flags, eval_: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let _ = data_dir;
    let e = eval_;
    let me = state.seat;
    let pd = seat_partner(me);
    let hcp = e.hcp;
    if SW.X_LONG_MAJOR && raw.is_double && raw.explanation.starts_with("Takeout double") && !raw.explanation.contains("NT later") {
        let theirs = &state.suit_bid_by_opps;
        let cands: Vec<Suit> = [SPADES, HEARTS]
            .into_iter()
            .filter(|m| !theirs.contains(m) && !state.suit_bid_by_partner.contains(m) && ((sl(e, *m) >= 6 && hcp <= 16) || (sl(e, *m) == 5 && hcp <= 13)))
            .collect();
        if !cands.is_empty() {
            let mut m = cands[0];
            for &c in &cands {
                if sl(e, c) > sl(e, m) {
                    m = c;
                }
            }
            let lv = _cheapest_level_over_auction(state, m)?;
            if lv <= (if sl(e, m) >= 6 { 3 } else { 2 }) {
                let cand = b3(lv, m, format!("{}{}: {}-card major instead of a takeout double ({} HCP)", lv, sc(m), sl(e, m), hcp));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    try_ret!(_p1d_minors_3c(state, e, system), state);
    try_ret!(_resp_1s_3h(state, e, system), state);
    try_ret!(_p1d_1h_1s(state, e, system), state);
    try_ret!(_double_slam_save(state), state);
    try_ret!(_kokish_21(data_dir, state, e, system), state);
    try_ret!(_kokish_21_opener(state, e, system), state);
    try_ret!(_raise_free_major(state, e, system), state);
    try_ret!(_open_4nt_answer(state, e), state);
    try_ret!(_p1d_2d_relay(state, e, system), state);
    if SW.X_54_MAJOR
        && !raw.is_pass
        && !raw.is_double
        && raw.level == 2
        && (raw.suit == Some(CLUBS) || raw.suit == Some(DIAMONDS))
        && raw.explanation.contains("natural overcall")
        && state.my_bids.is_empty()
        && state.partner_bids.is_empty()
    {
        if let Some(op_) = state.opening_bid.as_ref() {
            if op_.level == 1 && is_major(op_.suit) && state.bids.iter().filter(|(_, b)| !b.is_pass).count() == 1 {
                let osu = op_.suit.unwrap();
                let om = if osu == SPADES { HEARTS } else { SPADES };
                let rs = raw.suit.unwrap();
                if sl(e, rs) == 5 && sl(e, om) >= 4 && sl(e, osu) <= 1 && hcp >= 11 {
                    return Ok(double(&format!("Takeout X of 1{}: four {} and five {}, short {}", sc(osu), sc(om), sc(rs), sc(osu))));
                }
            }
        }
    }
    try_ret!(_checkback_2nt(state, e, system), state);
    try_ret!(_opener_after_f1nt(state, e, system), state);
    try_ret!(_stayman_minor(state, e, system), state);
    try_ret!(_p1d_2h_majors(state, e, system), state);
    try_ret!(_cue_raise_answer(state, e, system), state);
    try_ret!(_m1h_1s(state, e, system), state);
    try_ret!(_ml_2d_doubled(state, e, system), state);
    try_ret!(_passed_2nt_raise(state, e, system), state);
    if !legal(state, raw)? {
        let mut legalized = _legalize(Some(raw), state)?;
        if let Some(l) = &legalized {
            if l.level > raw.level && {
                let x = tl(&raw.explanation);
                x.starts_with("simple raise") || x.starts_with("3-card simple raise")
            } {
                legalized = None;
            }
        }
        if SW.LEGALIZE_4_LONG {
            if let Some(l) = &legalized {
                if l.level >= 4 && l.level > raw.level && !nt_or_none(raw.suit) && !raw.explanation.contains("(GF)") && !raw.explanation.starts_with("Natural rebid 2") {
                    let rs = raw.suit.unwrap();
                    let ln_ = sl(e, rs);
                    if !(ln_ >= 6 || (state.suit_bid_by_partner.contains(&rs) && ln_ >= 4)) {
                        *raw = passb(&format!("Pass: {} was outbid and {} needs a longer suit ({} cards); not at the four level", py_repr_bid(raw), py_repr_bid(l), ln_));
                        legalized = None;
                    }
                }
            }
        }
        if raw.is_pass {
        } else if let Some(l) = legalized {
            *raw = l;
        } else {
            *raw = passb(&format!("Sanity: illegal {} → pass", py_repr_bid(raw)));
        }
    }
    let partner_spoke_last = state.last_non_pass.as_ref().is_some_and(|(s, _)| *s == pd);
    if raw.is_pass && partner_spoke_last && raw.explanation.starts_with("Sanity: illegal") {
        let sub = or_chain!(_strong_2c_slam_ask(state, e, system), _strong_2c_long_minor(state, e, system));
        if let Some(sub) = sub {
            return Ok(sub);
        }
    }
    if raw.is_pass && partner_spoke_last {
        let sub = or_chain!(
            _cue_continuation(state, e, None, Some(system)),
            _minors_4nt_advance(state, e),
            _answer_opener_double(state, e),
            _opener_3nt_to_major(state, e, system),
            _opener_xfer_3nt(state, e),
            _nt2_minors_cont(state, e),
            _nt1_relay_cont(state, e),
            _bergen_cont(state, e),
            _strong_1c_cue_net(state, e, system),
            _nt_opener_x(state, e, system),
            _negx_responder_cont(state, e),
            _rebid_2nt_answer(state, e, system),
            _opener_4m_raised(state, e, system),
            _minor_3m_resp_cont(state, e, Some(system)),
            _partner_new3_nt(state, e),
            _stayman_3nt_spades(state, e),
            _xfer_minor_3m(state, e),
            _accept_1nt_3m_invite(state, e),
            _weak_escape_1nt(state, e),
            _negx_second_double(state, e),
            _negx_opener_x_answer(state, e),
            _s1c_x_rebid(state, e, system),
        );
        if let Some(sub) = sub {
            return Ok(sub);
        }
    }
    if raw.is_pass && !partner_spoke_last {
        let sub = or_chain!(_nt_opener_x(state, e, system), _weak2_compete_4(state, e), _reopen_qp(state, e), _weak2_seven_compete(state, e, Some(system)));
        if let Some(sub) = sub {
            return Ok(sub);
        }
    }
    let op_ = state.opening_bid.as_ref();
    let prec_2c_raise = SW.FORCING_FIXES
        && _strong_club(system)
        && op_.is_some_and(|o| o.level == 2 && o.suit == Some(CLUBS))
        && state.opener_seat == Some(me)
        && state.partner_bids.last().is_some_and(|b| b.suit == Some(CLUBS));
    if raw.is_pass
        && partner_spoke_last
        && !prec_2c_raise
        && !(SW.SUPERACC_8 && raw.explanation.starts_with("Weak: pass the super-accept"))
        && !(SW.P2NT_LIMIT && raw.explanation.starts_with("Limit 2NT: pass"))
        && !(SW.OPENER_PASS_REBID && raw.explanation.ends_with("rebid: minimum, no fit"))
        && !(SW.LIMITED_PASS_21 && raw.explanation.starts_with("Pass partner's 2") && raw.explanation.contains(": not forcing ("))
        && _partner_was_forcing(state)?
    {
        if let Some(sub) = _safe_forced_bid(state, e, system)? {
            return Ok(sub);
        }
    }
    if raw.is_pass && partner_spoke_last && _our_side_opened_strong_2c(state, Some(system), fl.benj_gf) && !_partnership_has_reached_game(state) {
        if let Some(sub) = _safe_forced_bid(state, e, system)? {
            return Ok(sub);
        }
    }
    if raw.is_pass && state.opp_overcalled && !state.my_bids.is_empty() && !raw.explanation.starts_with("Overcaller rebid — 6+") {
        for mb in &state.my_bids {
            let Some(s) = mb.suit else { continue };
            if s == NOTRUMP || sl(e, s) < 6 {
                continue;
            }
            let lvl: i64 = match state.last_suit_bid {
                None => 1,
                Some(ls) => {
                    if bid_rank(s)? > bid_rank(ls)? {
                        state.last_level
                    } else {
                        state.last_level + 1
                    }
                }
            };
            let long_ = sl(e, s);
            let partner_silent = state.partner_bids.iter().all(|b| b.is_pass);
            let times = state.my_bids.iter().filter(|b| b.suit == Some(s)).count();
            if lvl == 3 && partner_silent && long_ < 7 && hcp < 15 {
                continue;
            }
            if times >= 2 && long_ < 7 {
                continue;
            }
            let first_ = state.bids.iter().find(|(_, b)| !b.is_pass);
            let rho_last = state.last_non_pass.as_ref().is_some_and(|(sx, b)| *sx == (me + 3) % 4 && !b.is_pass);
            if SW.OVC_RHO_BID_PASS && lvl == 3 && partner_silent && rho_last && first_.is_some_and(|(fs, _)| *fs != me && *fs != pd) && long_ <= 7 && hcp <= 15 {
                return Ok(passb(&format!("Overcaller: RHO bid again, partner silent: no third-level {} with {} HCP", sc(s), hcp)));
            }
            if SW.COMPETE_WEAK6 && lvl == 3 && long_ == 6 && hcp <= 8 && !state.partner_bids.iter().any(|b| b.suit == Some(s)) {
                continue;
            }
            let first = state.bids.iter().find(|(_, b)| !b.is_pass);
            if SW.PREEMPT_NO_REBID && partner_silent && first.is_some_and(|(fs, fb)| *fs == me && fb.suit == Some(s) && s != CLUBS && fb.level >= 2) && hcp <= 11 {
                continue;
            }
            let pnb: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass && !b.is_double).collect();
            let raised = pnb.iter().any(|b| b.suit == Some(s));
            let cue_raised = pnb.iter().any(|b| b.suit.is_some_and(|x| state.suit_bid_by_opps.contains(&x)));
            if SW.COMPETE_GAME && is_major(Some(s)) && lvl <= 4 && ((raised && (e.singletons + e.voids) >= 1) || cue_raised) {
                let cand = b3(4, s, format!("4{}: six-card major and partner's {}raise in competition", sc(s), if cue_raised { "cue " } else { "" }));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if SW.COMPETE_GAME7 && is_major(Some(s)) && long_ >= 7 && e.losers <= 5 && lvl <= 4 {
                let cand = b3(4, s, format!("4{}: {}-card major, {} losers, in competition", sc(s), long_, e.losers));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if 2 <= lvl && lvl <= 3 {
                let cand = b3(lvl, s, format!("Compete: rebid own 6+ {} (don't sell out below game)", sc(s)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    if raw.is_pass
        && raw.explanation.is_empty()
        && !state.opp_overcalled
        && state.my_bids.len() == 1
        && state.partner_bids.len() == 2
        && state.my_bids[0].level == 1
        && state.my_bids[0].suit == Some(NOTRUMP)
    {
        let (mb, x) = (&state.partner_bids[0], &state.partner_bids[1]);
        if mb.level == 1 && is_major(mb.suit) && x.level == 2 && !nt_or_none(x.suit) && x.suit != mb.suit && bid_rank(x.suit.unwrap())? < bid_rank(mb.suit.unwrap())? {
            let (ms, xs) = (mb.suit.unwrap(), x.suit.unwrap());
            let l_m = sl(e, ms);
            let l_x = sl(e, xs);
            let lh = sl(e, HEARTS);
            if ms == SPADES && xs != HEARTS && lh >= 5 && l_m <= 2 && l_x <= 2 {
                let cand = b3(2, HEARTS, "1S-1NT-2m: 5+ hearts, no fit for either suit".into());
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if l_m >= 2 && l_m >= l_x {
                let cand = b3(2, ms, format!("Preference to opener's major ({} {} vs {} {})", l_m, sc(ms), l_x, sc(xs)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    if raw.is_pass
        && state.opener_seat == Some(me)
        && !state.opp_overcalled
        && state.my_bids.len() == 2
        && state.partner_bids.len() == 2
        && state.partner_bids[0].level == 1
        && state.partner_bids[0].suit == Some(NOTRUMP)
        && state.my_bids[0].level == 1
        && is_major(state.my_bids[0].suit)
        && state.my_bids[1].level == 2
        && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s == pd)
    {
        let mm = state.my_bids[0].suit;
        let x = state.my_bids[1].suit;
        let pl = &state.partner_bids[1];
        let invite = (pl.level == 2 && pl.suit == Some(NOTRUMP)) || (pl.level == 3 && (pl.suit == mm || pl.suit == x));
        if invite && hcp >= 15 {
            let m = mm.unwrap();
            let cand = if pl.suit == mm || (pl.suit == x && is_major(x)) {
                let ps = pl.suit.ok_or_else(|| "AttributeError: to_char".to_string())?;
                b3(4, ps, format!("Accept the invitation: 4{} ({} HCP)", sc(ps), hcp))
            } else if pl.suit == Some(NOTRUMP) && sl(e, m) >= 6 {
                b3(4, m, format!("Accept 2NT invite: 4{} with six", sc(m)))
            } else {
                b3(3, NOTRUMP, format!("Accept the invitation: 3NT ({} HCP)", hcp))
            };
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if raw.is_pass && partner_spoke_last && !state.opp_overcalled {
        let ctx_ = ac::derive_context(state, Some(system))?;
        let pl = state.partner_bids.last();
        let tr: Option<Suit> = ctx_.trump.as_ref().map(|t| t.suit);
        let both_bid = pl.is_some_and(|p| {
            p.suit.is_some_and(|ps| state.suit_bid_by_me.contains(&ps) && state.partner_bids[..state.partner_bids.len() - 1].iter().any(|b| b.suit == Some(ps)))
        });
        if let (Some(trs), Some(pl)) = (tr, pl) {
            if let Some(pls) = pl.suit {
                if pls != trs && pls != NOTRUMP && pl.level >= 3 && is_major(Some(trs)) && !(SW.CUE_NOT_AGREED && both_bid) && (state.suit_bid_by_me.contains(&trs) || state.suit_bid_by_partner.contains(&trs)) {
                    let lvl = if bid_rank(trs)? > bid_rank(pls)? { pl.level } else { pl.level + 1 };
                    if lvl <= 5 {
                        let cand = b3(lvl, trs, format!("Partner's {}{} is a cue-bid: sign off in {}{}", pl.level, sc(pls), lvl, sc(trs)));
                        if legal(state, &cand)? {
                            return Ok(cand);
                        }
                    }
                }
            }
        }
    }
    if raw.is_pass
        && state.opener_seat == Some(me)
        && state.my_bids.len() == 1
        && state.partner_bids.is_empty()
        && state.my_bids[0].level == 1
        && !nt_or_none(state.my_bids[0].suit)
        && state.last_non_pass.as_ref().is_some_and(|(_, b)| b.is_double)
        && state.consecutive_passes == 0
    {
        let ms = state.my_bids[0].suit.unwrap();
        if sl(e, ms) >= 6 {
            let cand = b3(2, ms, format!("Rebid six {} over the reopening double", sc(ms)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if raw.is_pass
        && state.opener_seat == Some(me)
        && state.my_bids.len() == 1
        && state.partner_bids.len() == 1
        && !state.opp_overcalled
        && !(SW.FORCED_NT_FIRST && _partner_is_passed_hand(state) && state.partner_bids[0].level == 1)
        && !(SW.LIMITED_PASS_21 && raw.explanation.starts_with("Pass partner's 2") && raw.explanation.contains(": not forcing ("))
        && !_partnership_has_reached_game(state)
    {
        let pl = &state.partner_bids[0];
        let op = state.opening_bid.as_ref();
        let nat_nt = match op {
            Some(o) if o.suit == Some(NOTRUMP) => !_nt_transfers(NtSys::Plain(system), if o.level == 1 { "1NT" } else { "2NT" }),
            _ => false,
        };
        let prec_2d = SW.FORCING_FIXES && op.is_some_and(|o| o.level == 2 && o.suit == Some(DIAMONDS)) && _strong_club(system);
        let nt_inv = SW.NT1_JUMPS
            && op.is_some_and(|o| o.level == 1 && o.suit == Some(NOTRUMP))
            && (pl.level == 3 && (pl.suit == Some(CLUBS) || pl.suit == Some(DIAMONDS)) && system.has("nt.3minor_invitational"));
        if !nt_or_none(pl.suit) && op.is_some_and(|o| pl.suit != o.suit) && !nat_nt && !prec_2d && !nt_inv {
            if let Some(sub) = _safe_forced_bid(state, e, system)? {
                return Ok(sub);
            }
        }
    }
    if raw.is_pass
        && state.opener_seat == Some(me)
        && state.my_bids.len() == 1
        && state.partner_bids.len() == 1
        && state.opp_overcalled
        && !_partner_is_passed_hand(state)
        && !_partnership_has_reached_game(state)
        && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s == pd)
    {
        let pl = &state.partner_bids[0];
        let op = state.opening_bid.as_ref();
        if !nt_or_none(pl.suit)
            && op.is_some_and(|o| pl.suit != o.suit)
            && !pl.suit.is_some_and(|x| state.suit_bid_by_opps.contains(&x))
            && pl.level <= 3
            && !(SW.FORCING_FIXES && op.is_some_and(|o| o.suit == Some(NOTRUMP)))
            && !(SW.NFB_NOT_FORCING && pl.level == 2 && system.has("comp.negative_free_bids"))
        {
            if let Some(sub) = _safe_forced_bid(state, e, system)? {
                return Ok(sub);
            }
        }
    }
    if raw.is_pass {
        let nonp: Vec<(usize, &(u8, Bid))> = state.bids.iter().enumerate().filter(|(_, (_, b))| !b.is_pass).collect();
        if nonp.len() >= 2 {
            let (_, (dbl_seat, dbl)) = nonp[nonp.len() - 1];
            let (pb_idx, (pb_seat, pb)) = nonp[nonp.len() - 2];
            if dbl.is_double && *dbl_seat != me && *dbl_seat != pd && *pb_seat == pd && !nt_or_none(pb.suit) && !pb.is_double && !pb.is_redouble && slo(e, pb.suit) < 3 {
                let pbs = pb.suit.unwrap();
                let mut best: Option<Suit> = None;
                for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                    if s == pbs {
                        continue;
                    }
                    if sl(e, s) >= 6 && (best.is_none() || sl(e, s) > sl(e, best.unwrap())) {
                        best = Some(s);
                    }
                }
                let p_first_idx = state.bids.iter().position(|(s, b)| *s == pd && !b.is_pass);
                let weak2_or_ovc = pb.level <= 2 && p_first_idx == Some(pb_idx) && (state.opener_seat != Some(pd) || pb.level == 2);
                if SW.PULL_LOWX
                    && best.is_some()
                    && weak2_or_ovc
                    && *dbl_seat == seat_partner(crate::models::seat_next(me))
                    && hcp < 10
                    && !(sl(e, best.unwrap()) >= 7 && sh(e, best.unwrap()) >= 6)
                {
                    best = None;
                }
                if let Some(bs) = best {
                    for lvl in [pb.level, pb.level + 1] {
                        if lvl > 4 {
                            break;
                        }
                        let cand = b3(lvl, bs, format!("Pull partner's doubled {} to my 6+ {} ({} cards)", sc(pbs), sc(bs), sl(e, bs)));
                        if legal(state, &cand)? {
                            return Ok(cand);
                        }
                    }
                }
            }
        }
    }
    if raw.is_pass
        && state.my_bids.is_empty()
        && state.opening_bid.as_ref().is_some_and(|o| o.level == 1 && !nt_or_none(o.suit))
        && !state.partner_bids.is_empty()
        && state.partner_bids[0].level == 2
        && state.partner_bids[0].suit == Some(NOTRUMP)
    {
        let opener_is_opp = state.opener_seat != Some(me) && state.opener_seat != Some(pd);
        let nonp: Vec<&(u8, Bid)> = state.bids.iter().filter(|(_, b)| !b.is_pass).collect();
        let mut live = false;
        if !nonp.is_empty() && opener_is_opp {
            let (ls, lb) = nonp[nonp.len() - 1];
            if *ls == pd && lb.level == 2 && lb.suit == Some(NOTRUMP) {
                live = true;
            } else if lb.is_double && *ls != me && *ls != pd && nonp.len() >= 2 {
                let (ps, pbd) = nonp[nonp.len() - 2];
                if *ps == pd && pbd.level == 2 && pbd.suit == Some(NOTRUMP) {
                    live = true;
                }
            }
        }
        if live {
            let op_suit = state.opening_bid.as_ref().unwrap().suit.unwrap();
            let shown: Vec<Suit> = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|&s| s != op_suit).take(2).collect();
            let mut best = shown[0];
            for &s in &shown {
                if sl(e, s) > sl(e, best) {
                    best = s;
                }
            }
            let n_best = sl(e, best);
            let levels = if n_best >= 5 || (n_best >= 4 && hcp >= 10) { [4, 3] } else { [3, 4] };
            for lvl in levels {
                let cand = b3(lvl, best, format!("Advance partner's Unusual 2NT to {} ({} cards)", sc(best), sl(e, best)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    if raw.is_pass && state.opener_seat == Some(me) && state.opp_overcalled && !state.partner_bids.is_empty() && hcp >= 12 && !_partnership_has_reached_game(state) {
        let pb = state.partner_bids.last().unwrap();
        let op = state.opening_bid.as_ref();
        if is_major(pb.suit) && !pb.is_double {
            if let Some(op) = op {
                let pbs = pb.suit.unwrap();
                if pb.suit != op.suit
                    && !(SW.TRANSFER_ONCE && op.suit == Some(NOTRUMP))
                    && pb.level >= 2
                    && sl(e, pbs) >= 4
                    && !(SW.FREE_SUPPORT_NEW && (state.suit_bid_by_me.contains(&pbs) || op.level >= 2))
                {
                    let cand = b3(4, pbs, format!("4{}: 4-card support for partner's free {} bid, opening values", sc(pbs), sc(pbs)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
        }
    }
    if raw.is_pass
        && state.opener_seat == Some(me)
        && state.opening_bid.as_ref().is_some_and(|o| is_major(o.suit))
        && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s != me && *s != pd)
    {
        let mm = state.opening_bid.as_ref().unwrap().suit.unwrap();
        let lb = &state.last_non_pass.as_ref().unwrap().1;
        if lb.level == 4 && !nt_or_none(lb.suit) && lb.suit != Some(mm) && bid_rank(lb.suit.unwrap())? < bid_rank(mm)? && state.suit_bid_by_partner.contains(&mm) && sl(e, mm) >= 5 && slo(e, lb.suit) <= 1 && hcp >= 11 {
            let cand = b3(4, mm, format!("4{}: fit, shortness in their {}", sc(mm), sc(lb.suit.unwrap())));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if raw.is_pass
        && state.opener_seat == Some(pd)
        && state.opening_bid.as_ref().is_some_and(|o| (o.level == 3 || o.level == 4) && is_major(o.suit))
        && !state.my_bids.iter().any(nonpass)
        && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s != me && *s != pd)
    {
        let ob = state.opening_bid.as_ref().unwrap();
        let mm = ob.suit.unwrap();
        let total = sl(e, mm) + if ob.level == 3 { 7 } else { 8 };
        let lvl = _cheapest_level_over_auction(state, mm)?;
        if sl(e, mm) >= 3 && lvl <= (total - 6).min(5) && !state.last_non_pass.as_ref().unwrap().1.is_double {
            let cand = b3(lvl, mm, format!("{}{}: LAW raise of partner's preempt ({} trumps)", lvl, sc(mm), total));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if raw.is_pass && partner_spoke_last && raw.explanation.is_empty() && SW.BIQ_CUE_NO_PASS {
        let pl = state.partner_bids.last().ok_or_else(|| "IndexError: list index out of range".to_string())?;
        let mut p_before: Vec<Suit> = Vec::new();
        for b in &state.partner_bids[..state.partner_bids.len() - 1] {
            if !(b.is_pass || b.is_double || b.is_redouble) {
                if let Some(s) = b.suit {
                    if !p_before.contains(&s) {
                        p_before.push(s);
                    }
                }
            }
        }
        p_before.sort();
        let ours_has = |s: Suit| state.suit_bid_by_me.contains(&s) || p_before.contains(&s);
        if !(pl.is_pass || pl.is_double || pl.is_redouble)
            && !nt_or_none(pl.suit)
            && state.suit_bid_by_opps.contains(&pl.suit.unwrap())
            && !ours_has(pl.suit.unwrap())
            && pl.level <= 5
            && !(state.opening_bid.as_ref().is_some_and(|o| o.level == 1 && o.suit == Some(NOTRUMP))
                && (state.opener_seat == Some(me) || state.opener_seat == Some(pd))
                && (pl.suit == Some(CLUBS) || pl.suit == Some(DIAMONDS)))
        {
            let pls = pl.suit.unwrap();
            let agreed: Vec<Suit> = state.suit_bid_by_me.iter().copied().filter(|s| p_before.contains(s)).collect();
            let mut order: Vec<Suit> = agreed.clone();
            order.extend(state.suit_bid_by_me.iter().copied().filter(|s| !agreed.contains(s)));
            order.retain(|&s| s != NOTRUMP);
            let mut cands: Vec<(i64, Suit)> = Vec::new();
            if _has_stopper(e, pls) && agreed.is_empty() && (!state.suit_bid_by_me.is_empty() || hcp >= 10) {
                cands.push((3, NOTRUMP));
            }
            for &s in &order {
                cands.push((_cheapest_level_over_auction(state, s)?, s));
            }
            for &s in &p_before {
                if s != NOTRUMP && s != pls && sl(e, s) >= 3 {
                    cands.push((_cheapest_level_over_auction(state, s)?, s));
                }
            }
            for (lvl, s) in cands {
                if lvl > 5 {
                    continue;
                }
                let cand = b3(lvl, s, format!("Forcing: partner's {}{} is a cue-bid of their suit; {}{}", pl.level, sc(pls), lvl, sc(s)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }
    if raw.is_pass
        && partner_spoke_last
        && (raw.explanation.is_empty() || raw.explanation.starts_with("Sanity: illegal"))
        && !state.opp_overcalled
        && (state.opener_seat == Some(me) || state.opener_seat == Some(pd))
    {
        if let Some(sub) = _forced_continuation(state, e, system, fl.benj_gf)? {
            return Ok(sub);
        }
    }
    if raw.is_pass {
        if let Some((lvl, suit)) = _law_competitive_bid(state, e) {
            let law_bid = b3(lvl, suit, format!("LAW compete: {}{} (combined trumps justify one more competitive level over opps)", lvl, sc(suit)));
            if legal(state, &law_bid)? {
                return Ok(law_bid);
            }
        }
    }
    Ok(raw.clone())
}

use std::collections::HashMap;
use std::sync::Mutex;
static ALERT_CACHE: Mutex<Option<HashMap<String, Option<bool>>>> = Mutex::new(None);

struct Mt {
    mt: [u32; 624],
    idx: usize,
}
impl Mt {
    fn new(seed: u32) -> Mt {
        let mut m = Mt { mt: [0; 624], idx: 624 };
        m.init_genrand(19650218);
        let key = [seed];
        let (mut i, mut j) = (1usize, 0usize);
        let mut k = 624.max(key.len());
        while k > 0 {
            m.mt[i] = (m.mt[i] ^ ((m.mt[i - 1] ^ (m.mt[i - 1] >> 30)).wrapping_mul(1664525))).wrapping_add(key[j]).wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= 624 {
                m.mt[0] = m.mt[623];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
            k -= 1;
        }
        k = 623;
        while k > 0 {
            m.mt[i] = (m.mt[i] ^ ((m.mt[i - 1] ^ (m.mt[i - 1] >> 30)).wrapping_mul(1566083941))).wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                m.mt[0] = m.mt[623];
                i = 1;
            }
            k -= 1;
        }
        m.mt[0] = 0x80000000;
        m.idx = 624;
        m
    }
    fn init_genrand(&mut self, s: u32) {
        self.mt[0] = s;
        for i in 1..624 {
            self.mt[i] = 1812433253u32.wrapping_mul(self.mt[i - 1] ^ (self.mt[i - 1] >> 30)).wrapping_add(i as u32);
        }
        self.idx = 624;
    }
    fn next_u32(&mut self) -> u32 {
        if self.idx >= 624 {
            for kk in 0..624 {
                let y = (self.mt[kk] & 0x80000000) | (self.mt[(kk + 1) % 624] & 0x7fffffff);
                let mut v = self.mt[(kk + 397) % 624] ^ (y >> 1);
                if y & 1 != 0 {
                    v ^= 0x9908b0df;
                }
                self.mt[kk] = v;
            }
            self.idx = 0;
        }
        let mut y = self.mt[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c5680;
        y ^= (y << 15) & 0xefc60000;
        y ^= y >> 18;
        y
    }
    fn randbelow(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        let k = (usize::BITS - n.leading_zeros()) as u32;
        loop {
            let r = (self.next_u32() >> (32 - k)) as usize;
            if r < n {
                return r;
            }
        }
    }
    fn shuffle<T>(&mut self, x: &mut [T]) {
        for i in (1..x.len()).rev() {
            let j = self.randbelow(i + 1);
            x.swap(i, j);
        }
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffffffffu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb88320 } else { crc >> 1 };
        }
    }
    !crc
}

fn vul_name(v: crate::models::Vulnerability) -> &'static str {
    match v {
        crate::models::Vulnerability::None => "NONE",
        crate::models::Vulnerability::NS => "NS",
        crate::models::Vulnerability::EW => "EW",
        crate::models::Vulnerability::Both => "BOTH",
    }
}

pub fn _rules_call(data_dir: &Path, state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let ps = or_chain!(
        _p1c_1h_stayman(state, e, system),
        _p1c_1h_minor(state, e, system),
        _drury(state, e, system),
        _strong_2c_nt_signoff(state, e, system),
        _minor_3m_opener_signoff(state, e, Some(system)),
        _xfer_2nt_sa(state, e, system),
        _p2c_ask_cont(state, e, system),
        _p1c1d_stayman_3s(state, e, system),
    );
    if let Some(ps) = ps {
        if legal(state, &ps)? {
            return Ok(ps);
        }
    }
    let (v1, mode) = _switch_1c_view(state, system);
    let v1s: AuctionState = v1.unwrap_or_else(|| state.clone());
    let (bv, bmode) = _benj_view(&v1s, system);
    let benj_gf = bv.is_some();
    let v2s: AuctionState = bv.unwrap_or(v1s);
    let pre_nt = v2s.clone();
    let nv = _nt_after_2c_view(&v2s, system);
    let (view, fl) = match nv {
        Some(v) => (v, Flags { benj_gf: false, nt_after_2c: true, nt_after_1c: 0 }),
        None => (v2s, Flags { benj_gf, nt_after_2c: false, nt_after_1c: 0 }),
    };
    let raw = _decide_bid_impl(data_dir, &view, &fl, e, system)?;
    let fixed = _nt_after_2c_fix(&raw, &view, !fl.nt_after_2c, &pre_nt, e)?;
    let b = _sanity_wrap(data_dir, &fixed, &view, &fl, e, system);
    let o = _switch_1c_out(&b, mode, e.hcp);
    _benj_out(&o, bmode.unwrap_or(""), state)
}

pub fn _rules_alert(data_dir: &Path, seat: u8, dealer: u8, prefix: &[Bid], call: &Bid, vul: crate::models::Vulnerability, system: &BiddingSystem) -> Result<Option<bool>, String> {
    let mut keyparts: Vec<String> = Vec::new();
    for b in prefix {
        keyparts.push(format!("{}{}", _call_key(b)?, if b.alert { "!" } else { "" }));
    }
    let tup = if keyparts.len() == 1 {
        format!("('{}',)", keyparts[0])
    } else {
        format!("({})", keyparts.iter().map(|k| format!("'{}'", k)).collect::<Vec<_>>().join(", "))
    };
    let want = _call_key(call)?;
    let key = format!("({}, {}, {}, '{}', '{}')", py_repr_str(&system.name), seat as i64 - dealer as i64, tup, want, vul_name(vul));
    {
        let g = ALERT_CACHE.lock().unwrap();
        if let Some(m) = g.as_ref() {
            if let Some(v) = m.get(&key) {
                return Ok(*v);
            }
        }
    }
    let mut rng = Mt::new(crc32(key.as_bytes()));
    let mut deck: Vec<Card> = Vec::with_capacity(52);
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        for r in 0..13u8 {
            deck.push(Card { suit: su, rank: r });
        }
    }
    let st = parse_auction(seat, dealer, prefix, vul);
    let (mut yes, mut no) = (0, 0);
    for _ in 0..400 {
        rng.shuffle(&mut deck);
        let e = evaluate_hand(&Hand { cards: deck[..13].to_vec() });
        let b = match _rules_call(data_dir, &st, &e, system) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let k = match _call_key(&b) {
            Ok(k) => k,
            Err(x) => return Err(x),
        };
        if k == want {
            if b.alert {
                yes += 1;
            } else {
                no += 1;
            }
            if yes + no >= 15 {
                break;
            }
        }
    }
    let out = if yes + no == 0 { None } else { Some(yes > no) };
    let mut g = ALERT_CACHE.lock().unwrap();
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() > 20000 {
        m.clear();
    }
    m.insert(key, out);
    Ok(out)
}

pub fn _mark_system_alerts(data_dir: &Path, state: &AuctionState, system: &BiddingSystem) -> Result<Option<AuctionState>, String> {
    let me = state.seat;
    let pd = seat_partner(me);
    let mut calls: Vec<Bid> = state.bids.iter().map(|(_, b)| b.clone()).collect();
    let mut changed = false;
    let first_np = state.bids.iter().position(|(_, b)| !b.is_pass);
    for (i, (s, b)) in state.bids.iter().enumerate() {
        if (*s != me && *s != pd) || b.is_pass || b.alert {
            continue;
        }
        if b.is_double || b.is_redouble {
            continue;
        }
        let a = _rules_alert(data_dir, *s, state.dealer, &calls[..i], b, state.vulnerability, system)?;
        let a = match a {
            Some(x) => x,
            None => system.strong_open_call == "1C" && first_np == Some(i) && b.level == 1 && b.suit == Some(CLUBS),
        };
        if a {
            let mut nb = b.clone();
            nb.alert = true;
            calls[i] = nb;
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    Ok(Some(parse_auction(state.seat, state.dealer, &calls, state.vulnerability)))
}

pub fn _decide_bid_impl(data_dir: &Path, state: &AuctionState, fl: &Flags, eval_: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let me = state.seat;
    let pd = seat_partner(me);
    if state.opener_seat.is_none() {
        return open_bid(eval_, system, Some(state));
    }
    let Some((lnp_seat, _)) = state.last_non_pass.as_ref() else { return Ok(passb("")) };
    if state.consecutive_passes >= 3 && *lnp_seat != me {
        return Ok(passb(""));
    }
    if SW.NTX_RUN && eval_.hcp <= 4 && state.opener_seat == Some(pd) {
        let calls: Vec<&Bid> = state.bids.iter().map(|(_, b)| b).collect();
        let mine: Vec<&Bid> = state.bids.iter().filter(|(s, b)| *s == me && !b.is_pass).map(|(_, b)| b).collect();
        let op_i = state.bids.iter().position(|(_, b)| !b.is_pass);
        let pl = state.partner_bids.last();
        if let Some(op_i) = op_i {
            if calls[op_i].level == 1
                && calls[op_i].suit == Some(NOTRUMP)
                && op_i + 1 < calls.len()
                && calls[op_i + 1].is_double
                && mine.len() == 1
                && mine[0].level == 2
                && mine[0].suit == Some(CLUBS)
                && pl.is_some_and(|pl| !pl.is_pass && pl.level == 2 && (pl.suit == Some(DIAMONDS) || pl.suit == Some(HEARTS) || pl.suit == Some(SPADES)))
            {
                return Ok(passb("1NT-X Stayman escape: play partner's answer"));
            }
        }
    }
    if SW.DBL_RESCUE {
        if let Some(rs) = _doubled_rescue(state, eval_, system)? {
            return Ok(rs);
        }
    }
    if let Some(r) = _try_rkc_pipeline(state, eval_, system, data_dir)? {
        return Ok(r);
    }
    if let Some(r) = _try_gerber_pipeline(state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _convention_followups(state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _try_quantitative_4nt_pipeline(state, eval_, Some(system))? {
        return Ok(r);
    }
    if let Some(r) = _try_grand_slam_force_pipeline(state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _try_asking_bid_pipeline(state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _try_cuebid_pipeline(data_dir, state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _strong_two_auction(state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _benjamin_auction(state, eval_, system, fl.benj_gf)? {
        return Ok(r);
    }
    if let Some(r) = _strong_2c_second(state, eval_, system, fl.benj_gf)? {
        return Ok(r);
    }
    if let Some(r) = _strong_2c_after_nt_positive(state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _splinter_after_1m_response(state, eval_, system)? {
        return Ok(r);
    }
    if let Some(r) = _gambling_nt_and_minor_transfers(state, eval_, system) {
        return Ok(r);
    }
    if let Some(r) = _natural_nt_followup(state, eval_, system) {
        return Ok(r);
    }
    if let Some(r) = _maybe_slam_try(state, eval_, system, data_dir)? {
        return Ok(r);
    }
    if let Some(r) = super::rules_24r2::compete_24r2(state, eval_, system) {
        return Ok(r);
    }
    let is_my_partnership_opener = state.opener_seat == Some(me) || state.opener_seat == Some(pd);
    if state.opener_seat == Some(pd) {
        if let Some(tko) = _answer_partner_reopening_double(state, eval_, system)? {
            return Ok(tko);
        }
        if state.my_bids.is_empty() {
            return _respond_to_partner_opening(state, eval_, system);
        }
        return _responder_rebid(data_dir, state, eval_, system, fl);
    }
    if state.opener_seat == Some(me) {
        return _opener_rebid(state, eval_, system, fl.nt_after_1c);
    }
    if !is_my_partnership_opener {
        if let Some(so) = _nt_overcall_systems_on(state, eval_, system)? {
            return Ok(so);
        }
        if let Some(first_mine) = state.my_bids.first() {
            if !first_mine.is_pass && !first_mine.is_double && !first_mine.is_redouble && first_mine.suit.is_some() {
                return _overcaller_rebid(state, eval_, system);
            }
        }
        if !state.partner_bids.is_empty() {
            return _advance_partner_overcall(state, eval_, system);
        }
        let ov = _overcall(state, eval_, system)?;
        let why_ = &ov.explanation;
        if SW.LATE_TOX && ov.is_double && (why_ == "Takeout double" || why_.starts_with("Takeout double of weak 2")) && _i_passed_since_opening(state) {
            return Ok(passb("No delayed takeout double: I passed their opening already"));
        }
        return Ok(ov);
    }
    Ok(passb("(unhandled state)"))
}

pub fn decide_bid(data_dir: &Path, state: &AuctionState, eval_: &HandEval, system: &BiddingSystem, hand: Option<&Hand>) -> Result<Bid, String> {
    let wire_state = state;
    if SW.NAT_NT_ANSWERS {
        ac::set_current_system(Some(system));
    }
    let real_state_o = _mark_system_alerts(data_dir, state, system)?;
    let real_state: &AuctionState = real_state_o.as_ref().unwrap_or(state);
    let (sv, switch_mode) = _switch_1c_view(real_state, system);
    let st1: AuctionState = sv.unwrap_or_else(|| real_state.clone());
    let (bv, benj_mode) = _benj_view(&st1, system);
    let benj_gf = bv.is_some();
    let st2: AuctionState = bv.unwrap_or(st1);
    let pre_nt = st2.clone();
    let nv = _nt_after_2c_view(&st2, system);
    let (st, fl, raw): (AuctionState, Flags, Bid);
    match nv {
        None => {
            let v1c = _nt_after_1c_view(&st2, system);
            let (s4, lvl) = match v1c {
                Some((v, l)) => (v, Some(l)),
                None => (st2.clone(), None),
            };
            let f = match lvl {
                Some(l) => Flags { benj_gf: false, nt_after_2c: false, nt_after_1c: l },
                None => Flags { benj_gf, nt_after_2c: false, nt_after_1c: 0 },
            };
            let adj = _nt_after_1c_eval(lvl, s4.opener_seat, s4.seat, eval_);
            let r0 = _decide_bid_impl(data_dir, &s4, &f, &adj, system)?;
            raw = _nt_after_1c_fix(&r0, &s4, lvl, eval_)?;
            st = s4;
            fl = f;
        }
        Some(v) => {
            let f = Flags { benj_gf: false, nt_after_2c: true, nt_after_1c: 0 };
            let r0 = _decide_bid_impl(data_dir, &v, &f, eval_, system)?;
            raw = _nt_after_2c_fix(&r0, &v, false, &pre_nt, eval_)?;
            st = v;
            fl = f;
        }
    }
    let state_v = &st;
    let mut out = _sanity_wrap(data_dir, &raw, state_v, &fl, eval_, system);
    if let Some(cn) = or_chain!(_cue_no_pass(&out, state_v, eval_), _negx_raise_comp(&out, state_v, eval_), _resp_1nt_misfit(&out, state_v, eval_, system)) {
        out = cn;
    }
    if let Some(net) = _learned_game_net(data_dir, state_v, eval_, system, &out)? {
        out = net;
    }
    out = _switch_1c_out(&out, switch_mode, eval_.hcp);
    out = _benj_out(&out, benj_mode.unwrap_or(""), real_state)?;
    let rs = real_state;
    let ps = or_chain!(
        _p1c_1h_stayman(rs, eval_, system),
        _p1c_1h_minor(rs, eval_, system),
        _drury(rs, eval_, system),
        _strong_2c_nt_signoff(rs, eval_, system),
        _minor_3m_opener_signoff(rs, eval_, Some(system)),
        _xfer_2nt_sa(rs, eval_, system),
        _p2c_ask_cont(rs, eval_, system),
        _p1c1d_stayman_3s(rs, eval_, system),
    );
    if let Some(ps) = ps {
        if legal(rs, &ps)? {
            out = ps;
        }
    }
    if out.is_pass {
        if let Some(fp) = _s1c_forcing_pass(rs, eval_, system)? {
            out = fp;
        }
    }
    if let Some(sm) = _stayman_5m_cont(rs, eval_, system) {
        out = sm;
    }
    if SW.S1C_CUE_NET_LONG
        && _strong_club(system)
        && rs.opener_seat == Some(rs.seat)
        && !rs.partner_bids.is_empty()
        && rs.my_bids.iter().filter(|b| !b.is_pass).count() == 1
        && rs.partner_bids.last().unwrap().suit.is_some_and(|x| rs.suit_bid_by_opps.contains(&x))
        && rs.partner_bids.last().unwrap().level <= 3
        && !rs.partner_bids.last().unwrap().is_double
        && _cue_after_their_suit(rs)?
    {
        if let Some(cn) = _strong_1c_cue_net(rs, eval_, system)? {
            out = cn;
        }
    }
    if let Some(mpa) = _minor_probe_answer(rs, eval_, system)? {
        out = mpa;
    }
    if let Some(mpf) = _minor_probe_follow(rs, eval_, system)? {
        if !(out.level == 5 || (out.level == 6 && out.suit.is_some()) || (out.level == 4 && out.suit == Some(NOTRUMP))) {
            out = mpf;
        }
    }
    if let Some(jc) = _p1c_jump_cue(rs, eval_, system)? {
        out = jc;
    }
    if let Some(js) = _p1c_2nt_second_resp(rs, eval_, system)? {
        out = js;
    }
    if let Some(pjr) = _p1d_jump_raise(rs, eval_, system) {
        out = pjr;
    }
    if let Some(ph) = _p1s2c_hearts(rs, eval_, system) {
        out = ph;
    }
    if out.is_pass {
        if let Some(nja) = _negx_jump_accept(rs, eval_) {
            out = nja;
        }
    }
    if out.is_pass || out.is_double {
        if let Some(n3c) = _negx_3m_cont(rs, eval_)? {
            out = n3c;
        }
    }
    if out.is_pass {
        if let Some(nrx) = _negx_raise_x(rs, eval_)? {
            out = nrx;
        }
    }
    if out.is_pass {
        if let Some(wcr) = _w2_comp_raise3(rs, eval_, system)? {
            out = wcr;
        }
    }
    if let Some(pns) = _p1c_nt_stayman(rs, eval_, system) {
        out = pns;
    }
    if let Some(p23) = _p_2nt_3c_answer(rs, eval_, system)? {
        out = p23;
    }
    if out.is_pass {
        if let Some(a4m) = _adv_4m_over_4m(rs, eval_)? {
            out = a4m;
        }
    }
    if out.is_pass {
        if let Some(pxp) = _p1c_x_pull(rs, eval_, system)? {
            out = pxp;
        }
    }
    if out.is_pass {
        if let Some(nca) = _negx_cue_answer(rs, eval_)? {
            out = nca;
        }
    }
    if out.is_pass {
        if let Some(gnp) = _gf_no_pass3(rs, eval_, system)? {
            out = gnp;
        }
    }
    if out.is_pass {
        if let Some(ncm) = _nt_comp_3m_3nt(rs, eval_, system)? {
            out = ncm;
        }
    }
    if out.is_pass {
        if let Some(nc) = _nt_comp_3M_force(rs, eval_, system)? {
            out = nc;
        }
    }
    if out.is_pass {
        if let Some(rps) = _resp_pre_shape(rs, eval_)? {
            out = rps;
        }
    }
    if out.is_pass {
        if let Some(njf) = _nt_rebid_jump_forcing(rs, eval_)? {
            out = njf;
        }
    }
    if out.is_pass {
        if let Some(pnm) = _pre3m_new_major(rs, eval_)? {
            out = pnm;
        }
    }
    if out.is_pass {
        if let Some(opr) = _over_preempt_raise(rs, eval_) {
            out = opr;
        }
    }
    if let Some(m1r) = _m_ovr1nt_raise(rs, eval_) {
        out = m1r;
    }
    if let Some(x4m) = _xraise_4m(rs, eval_) {
        out = x4m;
    }
    if let Some(n8) = _negx_2l_min8(rs, eval_, &out) {
        out = n8;
    }
    if let Some(xno) = _x_1nt_overcall(rs, eval_) {
        out = xno;
    }
    if let Some(rdi) = _resp_1d_2d_inv(rs, eval_, system) {
        out = rdi;
    }
    if let Some(xa) = _s1c_x_majors_advance(rs, eval_, system) {
        out = xa;
    }
    if let Some(bl) = _balance_1m2m(rs, eval_, &out) {
        out = bl;
    }
    if out.is_pass {
        if let Some(r) = _adv_resave_5m(rs, eval_)? {
            out = r;
        }
    }
    if let Some(ra) = _reopen_1nt_advance(rs, eval_)? {
        if out.is_pass || out.suit.is_some() {
            out = ra;
        }
    }
    if SW.NT_SLAM_NET {
        if let Some(n) = _nt_slam_net(rs, eval_, system, &out, data_dir)? {
            out = n;
        }
    }
    if SW.SUIT_SLAM_NET {
        if let Some(n) = _suit_slam_net(rs, eval_, system, &out, data_dir)? {
            out = n;
        }
    }
    if SW.NT_FIT_4M {
        if let Some(n) = _nt_fit_4m(rs, eval_, system, &out, data_dir)? {
            out = n;
        }
    }
    if SW.ADV_COMPETE != 0 && out.is_pass {
        if let Some(a) = _adv_compete(rs, eval_, system)? {
            out = a;
        }
    }
    let state = rs;
    if let Some(hand) = hand {
        let forcing = _partner_was_forcing(state)?;
        out = if !forcing && !out.explanation.starts_with("Forcing:") {
            super::bid_sim::maybe_override(data_dir, wire_state, hand, system, &out, None)?
        } else {
            super::bid_sim::maybe_slam(data_dir, wire_state, hand, system, &out, None)?
        };
        if out.is_pass && SW.SAVE_RULE {
            if let Some(sv) = _save_over_preempt_raise(state, eval_, system)? {
                if legal(state, &sv)? {
                    out = sv;
                }
            }
        }
        if out.is_pass && SW.DOUBLE_SAVE {
            if let Some(dx) = _double_their_save(state, system)? {
                if legal(state, &dx)? {
                    out = dx;
                }
            }
        }
    }
    if !legal(state, &out)? {
        let w = if out.explanation.is_empty() { "call".to_string() } else { out.explanation.clone() };
        out = passb(&format!("Sanity: illegal {} -> pass", w));
    }
    if hand.is_some() {
        out = super::reason_text::teach(&out, wire_state, eval_, system);
    }
    Ok(out)
}

pub fn get_bid(data_dir: &Path, hand: &Hand, seat: u8, dealer: u8, vul: crate::models::Vulnerability, auction: &[Bid], system: &BiddingSystem) -> (Bid, String) {
    let run = || -> Result<Bid, String> {
        let eval_ = evaluate_hand(hand);
        let state = parse_auction(seat, dealer, auction, vul);
        let chosen = decide_bid(data_dir, &state, &eval_, system, Some(hand))?;
        legalize_bid(Some(&chosen), state.seat, &state.bids)
    };
    if hand.cards.is_empty() {
        return (Bid { is_pass: true, ..Default::default() }, "NoHand".to_string());
    }
    match run() {
        Ok(b) => (b, format!("Native ({})", system.name)),
        Err(ex) => (Bid { is_pass: true, ..Default::default() }, format!("NativeError: {}", ex)),
    }
}

pub const FNS: &[(&str, Fun)] = &[];
