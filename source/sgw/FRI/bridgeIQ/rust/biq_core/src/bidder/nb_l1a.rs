// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::nb_l0::{
    _benj_solid, _benjamin, _cheapest_level_over_auction, _cheapest_level_over_auction_before, _has_stopper,
    _has_switch_1c, _is_call, _nt_transfers, _partnership_has_reached_game, _s2_opp_acted, _strong_club,
    _strong_two, _uncontested, NtSys, BJ_SUITS, S2_MAJORS,
};
use super::{partner_model as pm, Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, double, is_legal_bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{
    seat_next, seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES,
};
use crate::nb_switches::SW;
use std::path::Path;

type R<T> = Result<T, String>;
const KEYERR: &str = "KeyError: None";

fn ch(s: Suit) -> char {
    suit_to_char(s)
}
fn get0(a: &[i64; 4], s: Option<Suit>) -> i64 {
    match s {
        Some(x) if (x as usize) < 4 => a[x as usize],
        _ => 0,
    }
}
fn idx(a: &[i64; 4], s: Option<Suit>) -> R<i64> {
    match s {
        Some(x) if (x as usize) < 4 => Ok(a[x as usize]),
        _ => Err(KEYERR.into()),
    }
}
fn flag(a: &[bool; 4], s: Suit) -> bool {
    (s as usize) < 4 && a[s as usize]
}
fn lens(e: &HandEval, s: Suit) -> i64 {
    e.suit_lengths[s as usize]
}
fn rk(s: Option<Suit>) -> R<i64> {
    bid_rank(s.ok_or(KEYERR)?)
}
fn legal(b: &Bid, st: &AuctionState) -> R<bool> {
    is_legal_bid(Some(b), st.seat, &st.bids)
}
fn if_legal(c: Bid, st: &AuctionState) -> R<Option<Bid>> {
    Ok(if legal(&c, st)? { Some(c) } else { None })
}
fn is_maj(s: Option<Suit>) -> bool {
    matches!(s, Some(HEARTS) | Some(SPADES))
}
fn none_nt(s: Option<Suit>) -> bool {
    s.is_none() || s == Some(NOTRUMP)
}
fn in_ours(st: &AuctionState, s: Seat) -> bool {
    s == st.seat || s == seat_partner(st.seat)
}
fn opener_ours(st: &AuctionState) -> bool {
    st.opener_seat.is_some_and(|s| in_ours(st, s))
}
fn is_x(b: &Bid) -> bool {
    b.is_pass || b.is_double || b.is_redouble
}
fn max_len(e: &HandEval) -> i64 {
    *e.suit_lengths.iter().max().unwrap()
}
fn min_len(e: &HandEval) -> i64 {
    *e.suit_lengths.iter().min().unwrap()
}
type Call<'a> = (Seat, &'a Bid);
fn after_leading_passes(st: &AuctionState) -> Vec<Call<'_>> {
    let k = st.bids.iter().position(|(_, b)| !b.is_pass).unwrap_or(st.bids.len());
    st.bids[k..].iter().map(|(s, b)| (*s, b)).collect()
}
fn nonpass(st: &AuctionState) -> Vec<(usize, Seat, &Bid)> {
    st.bids.iter().enumerate().filter(|(_, (_, b))| !b.is_pass).map(|(i, (s, b))| (i, *s, b)).collect()
}
fn fmt_g(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    if !x.is_finite() {
        return if x.is_nan() { "nan".into() } else if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let sci = format!("{:.5e}", x);
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let trim = |s: &str| -> String {
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() }
    };
    if exp < -4 || exp >= 6 {
        let m = trim(mant);
        format!("{}e{}{:02}", m, if exp < 0 { '-' } else { '+' }, exp.abs())
    } else {
        trim(&format!("{:.*}", (5 - exp).max(0) as usize, x))
    }
}

pub fn _gambling_3nt_open(e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !(system.has("nt3.transfers") || system.has("open.3nt.gambling") || system.has("open.3nt.minor_preempt")) {
        return None;
    }
    if e.hcp > 11 {
        return None;
    }
    for minor in [CLUBS, DIAMONDS] {
        if lens(e, minor) >= 7 && e.suit_hcp[minor as usize] >= 4 + 3 + 2 {
            return Some(bid(3, NOTRUMP, true, &format!("Gambling 3NT: solid 7+ {}", ch(minor))));
        }
    }
    None
}

pub fn _preempt_bid(e: &HandEval, state: Option<&AuctionState>, system: Option<&BiddingSystem>) -> Option<Bid> {
    let longest = e.longest_suit;
    let n = lens(e, longest);
    let suit_hcp = e.suit_hcp[longest as usize];
    let am_vul = state.is_some_and(|s| s.vulnerability.is_vulnerable(s.seat));
    let c = ch(longest);

    if n == 6 && (longest == HEARTS || longest == SPADES || longest == DIAMONDS) {
        if longest == DIAMONDS && system.is_some_and(|s| !s.weak_two_diamonds) {
            return None;
        }
        if (longest == HEARTS || longest == SPADES) && system.is_some_and(|s| !s.weak_two_majors) {
            return None;
        }
        let other_major = if longest == SPADES {
            Some(HEARTS)
        } else if longest == HEARTS {
            Some(SPADES)
        } else {
            None
        };
        if other_major.is_some_and(|m| lens(e, m) >= 4) {
            return None;
        }
        let mut min_total = if am_vul { 6 } else { 5 };
        let mut min_suit = if am_vul { 5 } else { 4 };
        if e.hcp - suit_hcp >= 4 || (!am_vul && e.hcp >= 7) {
            min_suit = min_suit.min(if e.hcp >= 7 { 3 } else { 4 });
        } else if am_vul && suit_hcp >= 4 && e.hcp >= 7 {
            min_suit = 4;
        }
        if SW.WEAK_TWO_SUIT {
            if longest == DIAMONDS {
                min_total = 7;
            } else if !am_vul && 5 <= e.hcp && e.hcp <= 9 {
                min_suit = 0;
            } else if am_vul && 7 <= e.hcp && e.hcp <= 9 {
                min_suit = min_suit.min(2);
            }
        }
        if min_total <= e.hcp && e.hcp <= 10 && suit_hcp >= min_suit {
            return Some(bid(
                2,
                longest,
                false,
                &format!("Weak two: 6 {}, {} HCP, suit-HCP {}, {}", c, e.hcp, suit_hcp, if am_vul { "vul" } else { "nvul" }),
            ));
        }
        return None;
    }
    let is_second_seat = state.is_some_and(|s| s.consecutive_passes == 1 && s.opener_seat.is_none());
    let fourth_seat = state.is_some_and(|s| s.bids.len() == 3 && s.bids.iter().all(|(_, b)| b.is_pass));
    let wtm = system.is_none_or(|s| s.weak_two_majors);
    if SW.PRE3M_HONOURS && n == 7 && (longest == HEARTS || longest == SPADES) && !is_second_seat && !fourth_seat {
        let hon = e.top5[longest as usize];
        if 7 <= e.hcp && e.hcp <= 9 && hon >= 3 {
            return Some(bid(3, longest, false, &format!("Preempt: 7 {}, {} honours, {} HCP", c, hon, e.hcp)));
        }
        if 7 <= e.hcp && e.hcp <= 9 && hon == 2 && suit_hcp <= 2 && wtm {
            return Some(bid(2, longest, false, &format!("Weak two: 7 {} (two honours, suit-HCP {})", c, suit_hcp)));
        }
    }
    if SW.WEAK_TWO_SUIT
        && n == 7
        && (longest == HEARTS || longest == SPADES)
        && suit_hcp <= 3
        && 5 <= e.hcp
        && e.hcp <= 6
        && !is_second_seat
        && wtm
    {
        return Some(bid(2, longest, false, &format!("Weak two: 7 {} (suit-HCP {}, too weak for three)", c, suit_hcp)));
    }
    if n == 7 {
        if is_second_seat {
            if e.hcp <= 5 && suit_hcp >= 5 {
                return Some(bid(3, longest, false, &format!("2nd-seat preempt: 7 {}, \u{2264}5 HCP, suit-HCP {}", c, suit_hcp)));
            }
            return None;
        }
        if 5 <= e.hcp && e.hcp <= 9 && suit_hcp >= 4 {
            return Some(bid(3, longest, false, &format!("Preempt: 7 {}, suit-HCP {}", c, suit_hcp)));
        }
    }
    if n >= 8 && 4 <= e.hcp && e.hcp <= 8 && suit_hcp >= 3 {
        if SW.TEXAS_MINOR8 != 0
            && (longest == CLUBS || longest == DIAMONDS)
            && system.is_some_and(|s| s.has("open.4minor.south_african_texas"))
        {
            let lv = if SW.TEXAS_MINOR8 == 1 { 5 } else { 3 };
            return Some(bid(lv, longest, false, &format!("Preempt: 8+ {} (four of a minor is a transfer)", c)));
        }
        return Some(bid(4, longest, false, &format!("Preempt: 8+ {}", c)));
    }
    None
}

fn pm_lookup(data_dir: &Path, ctx: &[String], system: &str) -> Option<serde_json::Value> {
    let t = pm::_table(data_dir, system);
    let profiles = t.get("profiles")?;
    for (lvl, k) in pm::keys(ctx) {
        if let Some(p) = profiles.get(format!("{lvl} {k}")) {
            let need = pm::MIN_N.iter().find(|(l, _)| *l == lvl).map(|(_, n)| *n).unwrap();
            if p.get("n").and_then(|n| n.as_i64()).is_some_and(|n| n >= need) {
                return Some(p.clone());
            }
        }
    }
    None
}

pub fn _resolve_rkc_keys(
    _e: &HandEval,
    state: &AuctionState,
    resp: &Bid,
    variant: &str,
    system: Option<&BiddingSystem>,
    data_dir: &Path,
) -> R<(i64, Option<bool>)> {
    let (keys_lo, has_q) = super::nb_l0::_parse_rkc_response(resp, variant);
    let Some(keys_lo) = keys_lo else { return Ok((0, has_q)) };
    if keys_lo == 2 {
        return Ok((2, has_q));
    }
    let partner = seat_partner(state.seat);
    let mut partner_pre_bids: Vec<&Bid> = Vec::new();
    for (s, b) in &state.bids {
        if b.level == 4 && b.suit == Some(NOTRUMP) && !b.is_pass {
            break;
        }
        if *s != partner {
            continue;
        }
        if !b.is_pass {
            partner_pre_bids.push(b);
        }
    }
    let partner_opened = state.opener_seat == Some(partner);
    let mut high_signal = partner_opened;
    for b in &partner_pre_bids {
        if (b.suit == Some(NOTRUMP) && b.level >= 2) || b.level >= 3 {
            high_signal = true;
            break;
        }
    }
    if high_signal && system.is_some() && SW.SLAM_RKC_LEARNED {
        let ask = state.bids.iter().position(|(s, b)| *s == state.seat && b.level == 4 && b.suit == Some(NOTRUMP));
        if let Some(ask) = ask {
            let pv = (|| -> Option<serde_json::Value> {
                let calls: Result<Vec<String>, String> = state.bids[..ask].iter().map(|(_, b)| pm::call_key(b)).collect();
                let ctx = pm::context(&calls.ok()?, state.dealer as i64, state.seat as i64);
                pm_lookup(data_dir, &ctx, &system.unwrap().name)
            })();
            if let Some(pv) = pv {
                let p90 = pv
                    .get("hcp")
                    .and_then(|h| h.get(4))
                    .and_then(|v| v.as_i64())
                    .ok_or("KeyError/IndexError: pv['hcp'][4]")?;
                let floor = match keys_lo {
                    0 => 11,
                    1 => 15,
                    _ => 99,
                };
                if p90 < floor {
                    return Ok((keys_lo, has_q));
                }
            }
        }
    }
    if high_signal {
        return Ok((keys_lo + 3, has_q));
    }
    Ok((keys_lo, has_q))
}

fn aces(e: &HandEval) -> i64 {
    [SPADES, HEARTS, DIAMONDS, CLUBS].iter().filter(|&&s| flag(&e.has_ace, s)).count() as i64
}

pub fn _respond_to_gerber(_state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> Bid {
    let n = aces(e);
    if n == 0 || n == 4 {
        return bid(4, DIAMONDS, true, &format!("Gerber: {} aces", n));
    }
    if n == 1 {
        return bid(4, HEARTS, true, "Gerber: 1 ace");
    }
    if n == 2 {
        return bid(4, SPADES, true, "Gerber: 2 aces");
    }
    bid(4, NOTRUMP, true, "Gerber: 3 aces")
}

pub fn _asker_after_gerber(state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> Bid {
    let Some(resp) = state.partner_bids.last() else { return passb("") };
    if resp.level != 4 || resp.suit.is_none() {
        return passb("Unexpected Gerber response");
    }
    let step = match resp.suit {
        Some(DIAMONDS) => 0,
        Some(HEARTS) => 1,
        Some(SPADES) => 2,
        Some(NOTRUMP) => 3,
        _ => return passb("Non-step Gerber response"),
    };
    let partner_aces = if step == 0 && e.hcp >= 16 {
        4
    } else if step == 0 {
        0
    } else {
        step
    };
    let total = aces(e) + partner_aces;
    if total <= 2 {
        return bid(4, NOTRUMP, false, &format!("Gerber: only {} aces \u{2014} sign off in 4NT", total));
    }
    if total == 3 {
        if e.hcp >= 19 {
            return bid(6, NOTRUMP, false, "Gerber: 3/4 aces, slam values");
        }
        return bid(4, NOTRUMP, false, "Gerber: missing 1 ace + thin HCP");
    }
    bid(6, NOTRUMP, false, "Gerber: all 4 aces \u{2014} 6NT")
}

pub fn _my_nt_range(state: &AuctionState, system: Option<&BiddingSystem>) -> (i64, i64) {
    let one_min = system.map_or(15, |s| s.one_nt_min_hcp);
    let one_max = system.map_or(17, |s| s.one_nt_max_hcp);
    let two_min = system.map_or(20, |s| s.two_nt_min_hcp);
    let two_max = system.map_or(21, |s| s.two_nt_max_hcp);
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !is_x(b) && b.level != 0).collect();
    let last_nt_i = mine.iter().rposition(|b| b.suit == Some(NOTRUMP));
    let Some(last_nt_i) = last_nt_i else { return (one_min, one_max) };
    let last_nt = mine[last_nt_i];
    let opened = state.opening_bid.is_some() && state.opener_seat == Some(state.seat);
    let op = state.opening_bid.as_ref();
    if SW.SLAM_PREC_1C
        && system.is_some_and(_strong_club)
        && op.is_some_and(|o| o.level == 1 && o.suit == Some(CLUBS))
        && opener_ours(state)
    {
        if !opened && last_nt_i == 0 {
            return match last_nt.level {
                1 => (8, 13),
                2 => (14, 16),
                _ => (17, 19),
            };
        }
        if opened {
            let neg = state.partner_bids.first().is_some_and(|b| b.level == 1 && b.suit == Some(DIAMONDS));
            if last_nt.level == 1 {
                return (16, 19);
            }
            if last_nt.level == 2 {
                return if neg { (20, 24) } else { (16, 19) };
            }
            return (19, 21);
        }
    }
    if mine[0].suit == Some(NOTRUMP) || !opened {
        if last_nt.level >= 2 && mine[0].suit == Some(NOTRUMP) {
            return (two_min, two_max);
        }
        return (one_min, one_max);
    }
    if last_nt.level == 1 {
        if one_max <= 14 {
            if let Some(s) = system {
                return s.rebid_one_nt_range;
            }
        }
        return if one_min >= 14 { (12, 14) } else { (15, 17) };
    }
    if one_max <= 14 {
        if let Some(s) = system {
            return s.jump_rebid_two_nt_range;
        }
    }
    (18, 19)
}

pub fn _game_try_spot(state: &AuctionState, system: &BiddingSystem) -> R<Option<(Suit, Suit, bool)>> {
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !is_x(b)).collect();
    let his: Vec<&Bid> = state.partner_bids.iter().filter(|b| !is_x(b)).collect();
    if his.len() != 2 || his[0].level != 1 || !is_maj(his[0].suit) {
        return Ok(None);
    }
    let (m, t) = (his[0].suit.unwrap(), his[1].suit);
    if his[1].level != 3 || none_nt(t) || rk(t)? >= bid_rank(m)? {
        return Ok(None);
    }
    let t = t.unwrap();
    if mine.is_empty() || !_is_call(mine[mine.len() - 1], 2, m) {
        return Ok(None);
    }
    if mine.len() == 1 && state.opener_seat == Some(seat_partner(state.seat)) {
        return Ok(Some((m, t, true)));
    }
    if mine.len() == 2
        && state.opener_seat == Some(state.seat)
        && !(_strong_club(system) && _is_call(mine[0], 1, CLUBS))
    {
        return Ok(Some((m, t, false)));
    }
    Ok(None)
}

pub fn _our_side_opened_strong_2c(state: &AuctionState, system: Option<&BiddingSystem>, benj_gf: bool) -> bool {
    let Some(op) = state.opening_bid.as_ref() else { return false };
    if op.is_pass {
        return false;
    }
    if !(op.level == 2 && op.suit == Some(CLUBS)) {
        return false;
    }
    let Some(os) = state.opener_seat else { return false };
    if !in_ours(state, os) {
        return false;
    }
    let name = system.map_or("", |s| s.name.as_str());
    if name.contains("Precision") || name.contains("P90") {
        return false;
    }
    if _benjamin(system) && !benj_gf {
        return false;
    }
    true
}

pub fn _strong_two_open(e: &HandEval, system: Option<&BiddingSystem>) -> Option<Bid> {
    if !SW.STRONG_TWOS {
        return None;
    }
    let system = system?;
    if !(18 <= e.hcp && e.hcp < system.strong_open_min_hcp) {
        return None;
    }
    let longest = max_len(e);
    let s = [SPADES, HEARTS, DIAMONDS]
        .into_iter()
        .find(|&s| lens(e, s) >= 6 && lens(e, s) == longest && _strong_two(Some(&bid(2, s, false, "")), Some(system)))?;
    let to_2c = if SW.ACOL_S2_LIMITS {
        let aces = e.has_ace.iter().filter(|&&x| x).count();
        (e.hcp >= 21 && e.playing_tricks >= 8.0)
            || e.hcp >= 22
            || (e.hcp == 20 && (e.playing_tricks >= 10.0 || (e.playing_tricks >= 8.0 && aces >= 3)))
            || e.playing_tricks >= 11.0
    } else {
        e.hcp >= 22 || (e.hcp >= 20 && e.playing_tricks >= 8.0)
    };
    if to_2c {
        return Some(bid(
            2,
            CLUBS,
            true,
            &format!("Strong 2C: {} HCP, {} playing tricks (too strong for a strong two)", e.hcp, fmt_g(e.playing_tricks)),
        ));
    }
    Some(bid(2, s, false, &format!("Strong two: {} {}, {} HCP (18-21, forcing one round)", lens(e, s), ch(s), e.hcp)))
}

pub fn _s2_try(cand: &Bid, state: &AuctionState) -> R<Option<Bid>> {
    Ok(if legal(cand, state)? { Some(cand.clone()) } else { None })
}

pub fn _natural_nt_followup(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    let op = state.opening_bid.as_ref();
    if op.is_none_or(|o| o.level != 1 || o.suit != Some(NOTRUMP))
        || state.opener_seat != Some(seat_partner(state.seat))
        || _nt_transfers(NtSys::Plain(system), "1NT")
        || _s2_opp_acted(state)
        || state.my_bids.len() != 1
        || state.partner_bids.len() != 2
    {
        return None;
    }
    let (m, pl) = (&state.my_bids[0], &state.partner_bids[state.partner_bids.len() - 1]);
    if !(m.level == 3 && is_maj(m.suit) && pl.level == 3 && pl.suit == Some(NOTRUMP)) {
        return None;
    }
    let mm = m.suit.unwrap();
    let n = lens(e, mm);
    if n < 6 {
        return None;
    }
    let tops = [&e.has_ace, &e.has_king, &e.has_queen].iter().filter(|d| flag(d, mm)).count();
    if tops >= 2 && e.hcp + system.one_nt_min_hcp >= 28 {
        return Some(bid(
            6,
            mm,
            false,
            &format!(
                "6{}: self-sufficient {}-card suit, {} HCP opposite {}-{}",
                ch(mm),
                n,
                e.hcp,
                system.one_nt_min_hcp,
                system.one_nt_max_hcp
            ),
        ));
    }
    Some(bid(4, mm, false, &format!("4{}: six-card suit", ch(mm))))
}

pub fn _benj_open(e: &HandEval) -> Bid {
    if e.hcp >= 24 || (e.hcp >= 22 && e.controls >= 7 && !(e.is_balanced || e.is_semi_balanced)) {
        return bid(2, DIAMONDS, true, &format!("Benjamin 2D: game force ({} HCP, 24+ or equivalent)", e.hcp));
    }
    bid(2, CLUBS, true, &format!("Benjamin 2C: {} HCP (22-23 balanced or a strong suit)", e.hcp))
}

pub fn _nt_after_1c_fix(b: &Bid, view: &AuctionState, nt_after_1c: Option<i64>, e: &HandEval) -> R<Bid> {
    let lvl = match nt_after_1c {
        Some(l) if l != 0 => l,
        _ => return Ok(b.clone()),
    };
    if view.opener_seat == Some(view.seat) {
        return Ok(b.clone());
    }
    if lvl == 2 || lvl == 3 {
        if view.my_bids.is_empty() && _is_call(b, 3, CLUBS) && e.hcp < 3 {
            return Ok(passb(&format!("{} HCP: pass 1C-1D-2NT", e.hcp)));
        }
        if view.my_bids.len() == 1
            && b.is_pass
            && e.hcp >= 4
            && view.my_bids[0].level == 3
            && !view.partner_bids.is_empty()
            && !_partnership_has_reached_game(view)
        {
            let pl = &view.partner_bids[view.partner_bids.len() - 1];
            let cand = if is_maj(pl.suit)
                && (get0(&e.suit_lengths, pl.suit) >= 4
                    || (view.my_bids[0].suit != Some(CLUBS) && get0(&e.suit_lengths, pl.suit) >= 5))
            {
                let p = pl.suit.unwrap();
                bid(4, p, false, &format!("4{}: game opposite 1C-1D-2NT", ch(p)))
            } else {
                bid(3, NOTRUMP, false, &format!("3NT: {} HCP opposite 1C-1D-2NT (20-24)", e.hcp))
            };
            if legal(&cand, view)? {
                return Ok(cand);
            }
        }
        if !view.my_bids.is_empty()
            || !b.is_pass
            || !(e.hcp >= 4 || (e.hcp >= 2 && max_len(e) >= 6))
        {
            return Ok(b.clone());
        }
        return Ok(bid(3, NOTRUMP, false, &format!("3NT: {} HCP opposite 1C-1D-2NT (20-24)", e.hcp)));
    }
    if !view.my_bids.is_empty() || !b.is_pass || e.hcp < 7 {
        return Ok(b.clone());
    }
    Ok(bid(3, NOTRUMP, false, &format!("3NT: {} HCP opposite 1C-1D-1NT (16-19)", e.hcp)))
}

pub fn _nt_after_2c_fix(b: &Bid, view: &AuctionState, view_is_real: bool, real_state: &AuctionState, e: &HandEval) -> R<Bid> {
    if view_is_real || !b.is_pass || (e.hcp < 3 && !SW.STAYMAN_2C_FIT_LOW) {
        return Ok(b.clone());
    }
    if view.opener_seat != Some(seat_partner(view.seat)) || view.partner_bids.is_empty() {
        return Ok(b.clone());
    }
    let pl = &view.partner_bids[view.partner_bids.len() - 1];
    if pl.suit.is_none() || pl.is_double || pl.level >= 4 || (pl.suit == Some(NOTRUMP) && pl.level >= 3) {
        return Ok(b.clone());
    }
    let ps = pl.suit.unwrap();
    let stay = SW.STAYMAN_2NT_FIT4 && view.my_bids.len() == 1 && _is_call(&view.my_bids[0], 3, CLUBS) && pl.level == 3;
    let maj = S2_MAJORS.contains(&ps);
    if e.hcp < 3 && !(stay && maj && lens(e, ps) >= 4) {
        return Ok(b.clone());
    }
    let c = if maj && lens(e, ps) >= (if stay { 4 } else { 3 }) {
        bid(4, ps, false, &format!("4{}: fit opposite 22+ ({} HCP)", ch(ps), e.hcp))
    } else {
        bid(3, NOTRUMP, false, &format!("3NT: {} HCP opposite 22+", e.hcp))
    };
    Ok(if legal(&c, real_state)? { c } else { b.clone() })
}

pub fn _benj_out(b: &Bid, mode: &str, real_state: &AuctionState) -> R<Bid> {
    if mode == "rebid" && b.suit.is_some() && !b.is_pass && !legal(b, real_state)? && b.level < 7 {
        let mut o = b.clone();
        o.level += 1;
        return Ok(o);
    }
    Ok(b.clone())
}

pub fn _benj_2c_answer(e: &HandEval) -> Bid {
    let l = &e.suit_lengths;
    if let Some(s) = _benj_solid(e, 7) {
        return bid(4, s, false, &format!("4{}: solid seven-card suit (over Benjamin 2C)", ch(s)));
    }
    if let Some(s) = _benj_solid(e, 6) {
        return bid(3, s, false, &format!("3{}: solid six-card suit (over Benjamin 2C)", ch(s)));
    }
    let (lc, ld) = (l[CLUBS as usize], l[DIAMONDS as usize]);
    if e.hcp >= 8 && lc >= 5 && ld >= 5 {
        return bid(2, NOTRUMP, true, "2NT: 5-5 in the minors, 8+ HCP");
    }
    if e.hcp >= 8 && lc.max(ld) >= 5 {
        for m in [HEARTS, SPADES] {
            if l[m as usize] >= 5 {
                return bid(2, m, false, &format!("2{}: five {} and a five-card minor, 8+ HCP", ch(m), ch(m)));
            }
        }
    }
    bid(2, DIAMONDS, true, "2D: semi-automatic answer to Benjamin 2C")
}

pub fn _benj_2c_rebid(e: &HandEval) -> Bid {
    let (l, h) = (&e.suit_lengths, &e.suit_hcp);
    let mut majors: Vec<Suit> = [SPADES, HEARTS].into_iter().filter(|&m| l[m as usize] >= 5).collect();
    majors.sort_by_key(|&m| -l[m as usize]);
    let minor = if l[DIAMONDS as usize] >= l[CLUBS as usize] { DIAMONDS } else { CLUBS };
    let lm = l[minor as usize];
    if (e.is_balanced || e.is_semi_balanced) && !(!majors.is_empty() && l[majors[0] as usize] >= 6) {
        return bid(2, NOTRUMP, false, &format!("2NT: {} HCP balanced (22-23, passable)", e.hcp));
    }
    if !majors.is_empty() {
        let m = majors[0];
        let (lmm, hm) = (l[m as usize], h[m as usize]);
        if lm > lmm {
            return bid(3, minor, false, &format!("3{}: strong {}-card suit", ch(minor), lm));
        }
        if (lmm >= 6 && hm >= 9) || (lmm >= 7 && hm >= 7) {
            return bid(3, m, false, &format!("3{}: strong {}-card suit, sets trumps", ch(m), lmm));
        }
        return bid(2, m, false, &format!("2{}: good {}-card suit (passable)", ch(m), lmm));
    }
    if lm >= 7 && h[minor as usize] >= 9 && BJ_SUITS.iter().filter(|&&s| s != minor).all(|&s| _has_stopper(e, s)) {
        return bid(3, NOTRUMP, false, &format!("3NT: solid {} with stops", ch(minor)));
    }
    bid(3, minor, false, &format!("3{}: strong {}-card suit (passable)", ch(minor), lm))
}

pub fn _splinter_after_1m_response(state: &AuctionState, _e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if op.level != 1 || none_nt(op.suit) || _strong_club(system) {
        return Ok(None);
    }
    if state.opener_seat != Some(seat_partner(state.seat)) || state.my_bids.len() != 1 {
        return Ok(None);
    }
    let k = state.bids.iter().position(|(_, b)| !b.is_pass).ok_or("StopIteration")?;
    let rest: Vec<&Bid> = state.bids[k + 1..].iter().map(|(_, b)| b).collect();
    if rest.len() != 5 || ![0, 2, 4].iter().all(|&i| rest[i].is_pass) {
        return Ok(None);
    }
    let (m, y) = (rest[1], rest[3]);
    if m.level != 1 || !is_maj(m.suit) || y.level != 4 || none_nt(y.suit) || y.suit == op.suit || y.suit == m.suit {
        return Ok(None);
    }
    let (ms, ys) = (m.suit.unwrap(), y.suit.unwrap());
    if S2_MAJORS.contains(&ys) && bid_rank(ys)? > bid_rank(ms)? {
        return Ok(None);
    }
    Ok(Some(bid(4, ms, false, &format!("4{}: partner's 4{} is a splinter raise of {}", ch(ms), ch(ys), ch(ms)))))
}

pub fn _strong_2c_after_nt_positive(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if !_is_call(op, 2, CLUBS)
        || _strong_club(system)
        || state.opener_seat != Some(state.seat)
        || state.my_bids.len() != 1
        || !system.has("resp.strong_2c.2d_negative")
    {
        return Ok(None);
    }
    let k = state.bids.iter().position(|(_, b)| !b.is_pass).ok_or("StopIteration")?;
    let rest: Vec<&Bid> = state.bids[k + 1..].iter().map(|(_, b)| b).collect();
    if rest.len() != 3 || !(rest[0].is_pass && rest[2].is_pass) {
        return Ok(None);
    }
    let r = rest[1];
    if r.suit != Some(NOTRUMP) || !(r.level == 2 || r.level == 3) {
        return Ok(None);
    }
    let (lo, hi) = if r.level == 2 { (8, 10) } else { (11, 13) };
    let l = &e.suit_lengths;
    let long_: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&x| l[x as usize] >= 5).collect();
    if e.is_balanced || e.is_semi_balanced || long_.is_empty() {
        if e.hcp + lo >= 37 {
            return Ok(Some(bid(7, NOTRUMP, false, &format!("7NT: {} + {}-{}", e.hcp, lo, hi))));
        }
        if e.hcp + lo >= 33 {
            return Ok(Some(bid(6, NOTRUMP, false, &format!("6NT: {} + {}-{} >= 33", e.hcp, lo, hi))));
        }
        if e.hcp + hi >= 33 {
            return Ok(Some(bid(4, NOTRUMP, false, &format!("4NT: quantitative ({} + {}-{})", e.hcp, lo, hi))));
        }
        if r.level == 2 {
            return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {} + {}-{}", e.hcp, lo, hi))));
        }
        return Ok(Some(passb(&format!("Pass 3NT: {} + {}-{}", e.hcp, lo, hi))));
    }
    let key = |s: Suit| (l[s as usize], S2_MAJORS.contains(&s));
    let mut x = long_[0];
    for &s in &long_[1..] {
        if key(s) > key(x) {
            x = s;
        }
    }
    let mid = (lo + hi) / 2;
    let lx = l[x as usize];
    if lx >= 6 && (e.hcp + mid >= 32 || e.playing_tricks >= (if r.level == 3 { 10.0 } else { 11.0 })) {
        return Ok(Some(bid(6, x, false, &format!("6{}: {} {}, {} + {}-{}", ch(x), lx, ch(x), e.hcp, lo, hi))));
    }
    if S2_MAJORS.contains(&x) && lx >= 5 {
        return Ok(Some(bid(
            4,
            x,
            false,
            &format!("4{}: {} {} opposite the positive {}NT", ch(x), lx, ch(x), r.level),
        )));
    }
    if r.level == 2 {
        return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {} + {}-{}", e.hcp, lo, hi))));
    }
    Ok(Some(passb(&format!("Pass 3NT: {} + {}-{}", e.hcp, lo, hi))))
}

pub fn _strong_2c_second_calls(_state: &AuctionState, e: &HandEval, system: &BiddingSystem, x: &Bid) -> R<Option<Bid>> {
    let (l, hcp) = (&e.suit_lengths, e.hcp);
    let second_neg = system.has("resp.strong_2c.second_negative");
    if is_maj(x.suit) {
        let m = x.suit.unwrap();
        let lm = l[m as usize];
        if lm >= 3 {
            if SW.S2_SECOND_NEG3 && second_neg && lm == 3 && hcp <= 3 && x.level == 2 {
                return Ok(Some(bid(3, CLUBS, true, &format!("3C: second negative ({} HCP, three trumps)", hcp))));
            }
            if hcp <= 7 {
                return Ok(Some(bid(4, m, false, &format!("4{}: {} trumps, weak (partner's 2C, game forced)", ch(m), lm))));
            }
            if x.level == 2 {
                return Ok(Some(bid(3, m, false, &format!("3{}: {} trumps, {} HCP (slam interest)", ch(m), lm, hcp))));
            }
            return Ok(None);
        }
        if second_neg && hcp <= 3 && x.level == 2 {
            return Ok(Some(bid(3, CLUBS, true, &format!("3C: second negative ({} HCP)", hcp))));
        }
        let other = if m == HEARTS { SPADES } else { HEARTS };
        if l[other as usize] >= 5 {
            let lvl = if other == SPADES && x.level == 2 { 2 } else { 3 };
            return Ok(Some(bid(lvl, other, false, &format!("{}{}: five {}, no fit", lvl, ch(other), ch(other)))));
        }
        for mi in [DIAMONDS, CLUBS] {
            if l[mi as usize] >= 6 && e.suit_hcp[mi as usize] >= 4 && !(second_neg && mi == CLUBS) {
                return Ok(Some(bid(3, mi, false, &format!("3{}: six {}, no fit", ch(mi), ch(mi)))));
            }
        }
        if x.level == 2 {
            return Ok(Some(bid(2, NOTRUMP, false, &format!("2NT: no fit for {}, {} HCP (waiting)", ch(m), hcp))));
        }
        return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: no fit for {}", ch(m)))));
    }
    let m = x.suit;
    for mm in [SPADES, HEARTS] {
        if l[mm as usize] >= 5 {
            return Ok(Some(bid(3, mm, false, &format!("3{}: five {} (partner's 2C, game forced)", ch(mm), ch(mm)))));
        }
    }
    let lm = idx(l, m)?;
    if lm >= 4 && !(e.is_balanced || e.is_semi_balanced) {
        let lvl = if hcp >= 8 { 4 } else { 5 };
        let m = m.unwrap();
        return Ok(Some(bid(lvl, m, false, &format!("{}{}: {}-card support", lvl, ch(m), lm))));
    }
    Ok(Some(bid(3, NOTRUMP, false, &format!("3NT: {} HCP, no major (partner's 2C, game forced)", hcp))))
}

pub fn _gambling_nt_and_minor_transfers(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    let op = state.opening_bid.as_ref()?;
    state.opener_seat?;
    let (me, pa) = (&state.my_bids, &state.partner_bids);
    let unc = !state.bids.iter().any(|(s, b)| !in_ours(state, *s) && (b.suit.is_some() || b.is_double));
    if !unc {
        return None;
    }
    let pd = seat_partner(state.seat);
    if _is_call(op, 3, NOTRUMP) && system.has("open.3nt.gambling") {
        if state.opener_seat == Some(pd) && me.is_empty() && pa.len() == 1 {
            let hon = |s: Suit| flag(&e.has_ace, s) || flag(&e.has_king, s) || flag(&e.has_queen, s);
            let m = if hon(CLUBS) {
                Some(DIAMONDS)
            } else if hon(DIAMONDS) {
                Some(CLUBS)
            } else {
                None
            };
            for mm in [SPADES, HEARTS] {
                if lens(e, mm) >= 7 && e.suit_hcp[mm as usize] >= 6 {
                    return Some(bid(4, mm, false, &format!("4{}: seven-card major over gambling 3NT", ch(mm))));
                }
            }
            if m.is_some_and(|m| BJ_SUITS.iter().filter(|&&s| s != m).all(|&s| _has_stopper(e, s))) {
                return Some(passb("Pass gambling 3NT: the other three suits stopped"));
            }
            return Some(bid(4, CLUBS, false, "4C: pass or correct (gambling 3NT, suits not stopped)"));
        }
        if state.opener_seat == Some(state.seat) && me.len() == 1 && pa.len() == 1 && _is_call(&pa[0], 4, CLUBS) {
            if lens(e, CLUBS) >= 7 {
                return Some(passb("Pass 4C: my suit is clubs"));
            }
            return Some(bid(4, DIAMONDS, false, "4D: my suit is diamonds"));
        }
    }
    if _is_call(op, 1, NOTRUMP) && state.opener_seat == Some(pd) && me.len() == 1 && pa.len() == 2 && e.hcp <= 7 {
        if _is_call(&me[0], 2, SPADES) && _is_call(&pa[1], 3, CLUBS) && system.has("nt.minor_transfer_2s_for_clubs") {
            return Some(passb("Pass 3C: weak transfer to clubs completed"));
        }
        if _is_call(&me[0], 3, CLUBS) && _is_call(&pa[1], 3, DIAMONDS) && system.has("nt.minor_transfer_3c_for_diamonds") {
            return Some(passb("Pass 3D: weak transfer to diamonds completed"));
        }
    }
    None
}

pub fn _opening_min_hcp(b: &Bid, system: Option<&BiddingSystem>) -> i64 {
    let Some(bs) = b.suit else { return 0 };
    if let Some(sys) = system {
        if SW.SLAM_SYS_FLOOR && _strong_club(sys) {
            if b.level == 1 && bs == CLUBS {
                return sys.strong_open_min_hcp;
            }
            if b.level == 1 && bs == NOTRUMP {
                return sys.one_nt_min_hcp;
            }
            if SW.PREC_2NT_FLOOR && b.level == 2 && bs == NOTRUMP {
                return sys.two_nt_min_hcp;
            }
            if b.level == 1 || (b.level == 2 && (bs == CLUBS || bs == DIAMONDS)) {
                return 11;
            }
            return 5;
        }
    }
    if b.level == 1 {
        return if bs == NOTRUMP { 15 } else { 12 };
    }
    if _strong_two(Some(b), system) {
        return 18;
    }
    if _benjamin(system) && b.level == 2 && bs == DIAMONDS {
        return 22;
    }
    if b.level == 2 && (bs == NOTRUMP || bs == CLUBS) {
        return 20;
    }
    5
}

pub fn _response_min_hcp(b: &Bid, opening: Option<&Bid>, system: Option<&BiddingSystem>) -> R<i64> {
    let (Some(bs), Some(opening)) = (b.suit, opening) else { return Ok(6) };
    let sc = system.is_some_and(_strong_club);
    if system.is_some() && SW.SLAM_SYS_FLOOR && sc && opening.level == 1 && opening.suit == Some(CLUBS) {
        return Ok(if b.level == 1 && bs == DIAMONDS { 0 } else { 8 });
    }
    if opening.level == 2 && opening.suit == Some(CLUBS) && b.level == 2 && bs == DIAMONDS && !sc {
        return Ok(0);
    }
    if opening.level == 2 && opening.suit == Some(DIAMONDS) && b.level == 2 && bs == HEARTS && _benjamin(system) {
        return Ok(0);
    }
    if opening.level == 1
        && opening.suit != Some(NOTRUMP)
        && b.level == 2
        && bs != NOTRUMP
        && Some(bs) != opening.suit
        && bid_rank(bs)? < rk(opening.suit)?
    {
        return Ok(12);
    }
    if is_maj(opening.suit) && opening.level == 1 && b.level == 2 && bs == NOTRUMP {
        return Ok(13);
    }
    if b.level >= 3 && Some(bs) == opening.suit {
        return Ok(10);
    }
    Ok(6)
}

pub fn _nt1_relay_cont(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.NT1_JUMPS || state.opener_seat != Some(seat_partner(state.seat)) {
        return Ok(None);
    }
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if op.level != 1 || op.suit != Some(NOTRUMP) || state.my_bids.len() != 1 || state.partner_bids.len() != 2 {
        return Ok(None);
    }
    let (mb, pl) = (&state.my_bids[0], &state.partner_bids[1]);
    if !(mb.level == 2 && mb.suit == Some(SPADES) && pl.level == 3 && pl.suit == Some(CLUBS)) {
        return Ok(None);
    }
    if lens(e, DIAMONDS) > lens(e, CLUBS) {
        return if_legal(bid(3, DIAMONDS, false, "3D: my long minor after the 2S relay"), state);
    }
    Ok(None)
}

fn calls_by(state: &AuctionState, who: Seat) -> Vec<&Bid> {
    state.bids.iter().filter(|(s, _)| *s == who).map(|(_, b)| b).collect()
}

pub fn _negx_second_double(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.NEGX_SECOND_X {
        return Ok(None);
    }
    let op = state.opening_bid.as_ref();
    if state.opener_seat != Some(state.seat)
        || op.is_none_or(|o| o.level != 1 || !(o.suit == Some(CLUBS) || o.suit == Some(DIAMONDS)))
    {
        return Ok(None);
    }
    let op = op.unwrap();
    let mine = calls_by(state, state.seat);
    let part = calls_by(state, seat_partner(state.seat));
    if !(mine.len() == 2 && mine[1].is_pass && part.len() == 2 && part[0].is_double && part[1].is_double) {
        return Ok(None);
    }
    let ops = op.suit.unwrap();
    let other = if ops == CLUBS { DIAMONDS } else { CLUBS };
    let mut order: Vec<(Suit, &str)> = Vec::new();
    if lens(e, other) >= 4 {
        order.push((other, "the unbid minor"));
    }
    if lens(e, ops) >= 5 {
        order.push((ops, "my own suit"));
    }
    for (suit, what) in order {
        for lvl in 2..5 {
            let cand = bid(lvl, suit, false, &format!("{}{}: partner's second X is takeout, {}", lvl, ch(suit), what));
            if legal(&cand, state)? {
                return Ok(Some(cand));
            }
        }
    }
    Ok(None)
}

pub fn _reopen_qp(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.REOPEN_1NT {
        return Ok(None);
    }
    let calls = after_leading_passes(state);
    if calls.len() != 3 {
        return Ok(None);
    }
    let ((s0, op), (_s1, b1), (_s2, b2)) = (calls[0], calls[1], calls[2]);
    if in_ours(state, s0) || op.level != 1 || none_nt(op.suit) || op.is_double || !b1.is_pass || !b2.is_pass {
        return Ok(None);
    }
    let ops = op.suit.unwrap();
    let hcp = e.hcp;
    if lens(e, ops) >= 4 {
        return Ok(None);
    }
    let ls = e.suit_lengths;
    let mut sorted = ls;
    sorted.sort();
    let balanced = min_len(e) >= 2 && sorted[1] >= 3 && max_len(e) <= 5;
    if 11 <= hcp && hcp <= 16 {
        let mut best: Option<Suit> = None;
        for x in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if x == ops || lens(e, x) < 5 {
                continue;
            }
            if e.suit_hcp[x as usize] < 2 {
                continue;
            }
            if balanced && (x == CLUBS || x == DIAMONDS) && e.suit_hcp[x as usize] < 5 {
                continue;
            }
            if best.is_none_or(|b| lens(e, x) > lens(e, b)) {
                best = Some(x);
            }
        }
        if let Some(best) = best {
            let lvl = if bid_rank(best)? > bid_rank(ops)? { 1 } else { 2 };
            return Ok(Some(bid(lvl, best, false, &format!("{}{}: reopening, five-card suit", lvl, ch(best)))));
        }
    }
    if balanced && 11 <= hcp && hcp <= 14 {
        return Ok(Some(bid(1, NOTRUMP, false, "1NT: reopening, balanced 11-14")));
    }
    Ok(None)
}

pub fn _negx_opener_x_answer(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.NEGX_X_OUT {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    let op = state.opening_bid.as_ref();
    if state.opener_seat != Some(pd) || op.is_none_or(|o| o.level != 1 || !(o.suit == Some(CLUBS) || o.suit == Some(DIAMONDS))) {
        return Ok(None);
    }
    let mine = calls_by(state, state.seat);
    let part = calls_by(state, pd);
    if !(mine.len() == 1 && mine[0].is_double && part.len() == 2 && part[1].is_double) {
        return Ok(None);
    }
    if state.bids.last().is_some_and(|(_, b)| b.is_redouble) {
        return Ok(None);
    }
    let theirs: Vec<&Bid> = state.bids.iter().filter(|(s, b)| !in_ours(state, *s) && !is_x(b)).map(|(_, b)| b).collect();
    if theirs.is_empty() || !is_maj(theirs[0].suit) {
        return Ok(None);
    }
    let m = if theirs[0].suit == Some(HEARTS) { SPADES } else { HEARTS };
    if lens(e, m) >= 4 {
        let mut lvl = _cheapest_level_over_auction(state, m)?;
        if e.hcp >= 10 {
            lvl = lvl.max(4);
        }
        let cand = bid(lvl, m, false, &format!("{}{}: take out partner's double (my negative X showed {})", lvl, ch(m), ch(m)));
        if legal(&cand, state)? {
            return Ok(Some(cand));
        }
    }
    let mut minors = [CLUBS, DIAMONDS];
    minors.sort_by_key(|&x| -lens(e, x));
    for mi in minors {
        let cand = bid(
            _cheapest_level_over_auction(state, mi)?,
            mi,
            false,
            &format!("{}: take out partner's double, no four-card major", ch(mi)),
        );
        if legal(&cand, state)? && cand.level <= 4 {
            return Ok(Some(cand));
        }
    }
    Ok(None)
}

pub fn _partner_reopened_1nt(state: &AuctionState) -> bool {
    let calls = after_leading_passes(state);
    if calls.len() < 4 {
        return false;
    }
    let ((s0, op), (_s1, b1), (_s2, b2), (s3, nt)) = (calls[0], calls[1], calls[2], calls[3]);
    !in_ours(state, s0)
        && op.level == 1
        && !none_nt(op.suit)
        && b1.is_pass
        && b2.is_pass
        && s3 == seat_partner(state.seat)
        && _is_call(nt, 1, NOTRUMP)
}

pub fn _s1c_x_rebid(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !(SW.S1C_X_REBID && _strong_club(system)) {
        return Ok(None);
    }
    let op = state.opening_bid.as_ref();
    if state.opener_seat != Some(state.seat) || op.is_none_or(|o| !_is_call(o, 1, CLUBS)) {
        return Ok(None);
    }
    let calls = after_leading_passes(state);
    if calls.len() != 4 {
        return Ok(None);
    }
    let ((_s0, _op), (s1, ovc), (s2, x), (_s3, b3)) = (calls[0], calls[1], calls[2], calls[3]);
    if in_ours(state, s1) || is_x(ovc) || none_nt(ovc.suit) || s2 != seat_partner(state.seat) || !x.is_double || !b3.is_pass {
        return Ok(None);
    }
    let t = ovc.suit.unwrap();
    let env_set = std::env::var("BIQ_S1C_X_REBID").is_ok_and(|v| !v.is_empty());
    if SW.P1C_X_RESP && !env_set && ovc.level != 1 && !(SW.P1C_X_RESP2 && ovc.level == 2) {
        return Ok(None);
    }
    if lens(e, t) >= 5 {
        return Ok(Some(passb(&format!("Strong 1C, partner's X of {}{}: pass, five of their suit", ovc.level, ch(t)))));
    }
    let order = [SPADES, HEARTS, DIAMONDS, CLUBS];
    let cands: Vec<(usize, Suit)> = order.iter().copied().enumerate().filter(|&(_, x)| x != t && lens(e, x) >= 4).collect();
    if cands.is_empty() {
        return Ok(None);
    }
    let best = cands.iter().max_by_key(|&&(i, x)| (lens(e, x), -(i as i64))).unwrap().1;
    let cand = bid(
        _cheapest_level_over_auction(state, best)?,
        best,
        false,
        &format!("Strong 1C, partner's X of {}{}: my {}-card {}", ovc.level, ch(t), lens(e, best), ch(best)),
    );
    Ok(if legal(&cand, state)? && cand.level <= 5 { Some(cand) } else { None })
}

pub fn _stayman_5m_cont(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !(SW.STAYMAN_5M && _strong_club(system)) {
        return None;
    }
    let calls = nonpass(state);
    if calls.len() != 3 {
        return None;
    }
    let ((_, s0, op), (_, s1, st), (_, s2, ans)) = (calls[0], calls[1], calls[2]);
    let pd = seat_partner(state.seat);
    if !(s0 == pd
        && _is_call(op, 1, NOTRUMP)
        && s1 == state.seat
        && _is_call(st, 2, CLUBS)
        && s2 == pd
        && ans.level == 3
        && is_maj(ans.suit))
    {
        return None;
    }
    let m = ans.suit.unwrap();
    if lens(e, m) >= 3 && e.hcp >= 8 {
        return Some(bid(4, m, false, &format!("4{}: fit with opener's five-card {} (Stayman)", ch(m), ch(m))));
    }
    if lens(e, m) < 3 && e.hcp >= 9 {
        return Some(bid(3, NOTRUMP, false, &format!("3NT: no fit for opener's five-card {} (Stayman)", ch(m))));
    }
    Some(passb(&format!("Pass opener's five-card {} (Stayman, weak)", ch(m))))
}

pub fn _adv_resave_5m(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.ADV_5M_3LVL {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    let mine: Vec<&Bid> = state.bids.iter().filter(|(s, b)| *s == state.seat && !b.is_pass).map(|(_, b)| b).collect();
    let part: Vec<&Bid> = state.bids.iter().filter(|(s, b)| *s == pd && !b.is_pass).map(|(_, b)| b).collect();
    if !(mine.len() == 1 && part.len() == 1 && mine[0].level == 4 && mine[0].suit == part[0].suit && is_maj(part[0].suit)) {
        return Ok(None);
    }
    if opener_ours(state) {
        return Ok(None);
    }
    let m = part[0].suit.unwrap();
    let Some((ls, lb)) = state.last_non_pass.as_ref() else { return Ok(None) };
    if in_ours(state, *ls) || lb.is_double || lb.is_redouble || none_nt(lb.suit) || lb.suit == Some(m) || lb.level != 4 {
        return Ok(None);
    }
    let t = lb.suit.unwrap();
    if lens(e, m) >= 3 && lens(e, t) <= 1 {
        let cand = bid(
            5,
            m,
            false,
            &format!("5{} over their 4{} after my game raise (partner's 3-level overcall): {} {}", ch(m), ch(t), lens(e, t), ch(t)),
        );
        if legal(&cand, state)? {
            return Ok(Some(cand));
        }
    }
    Ok(None)
}

pub fn _balance_1m2m(state: &AuctionState, e: &HandEval, out: &Bid) -> Option<Bid> {
    if !SW.BAL_1M2M || !(out.is_pass || out.is_double) {
        return None;
    }
    let calls: Vec<&Bid> = after_leading_passes(state).into_iter().map(|(_, b)| b).collect();
    if calls.len() != 5 || !(calls[1].is_pass && calls[3].is_pass && calls[4].is_pass) {
        return None;
    }
    let (o, r) = (calls[0], calls[2]);
    if !(o.level == 1 && is_maj(o.suit) && r.level == 2 && r.suit == o.suit) {
        return None;
    }
    if opener_ours(state) {
        return None;
    }
    let m = o.suit.unwrap();
    let other = if m == HEARTS { SPADES } else { HEARTS };
    let short = lens(e, m);
    if (short <= 1 && e.hcp >= 9) || (lens(e, other) >= 4 && e.hcp >= 12 && short <= 3) {
        return Some(double(&format!("Balancing X of their 1{}-2{} ({} {}, {} HCP)", ch(m), ch(m), short, ch(m), e.hcp)));
    }
    if crate::fixes::bid_24r2() && short == 2 && e.hcp >= 10 && lens(e, other) >= 4 && lens(e, DIAMONDS) >= 3 && lens(e, CLUBS) >= 3 {
        return Some(double(&format!(
            "Balancing X of their 1{}-2{}: {} HCP, two {}, four {}. They have a fit and stopped at the two level, so partner holds about as much as I do: do not sell out",
            ch(m),
            ch(m),
            e.hcp,
            ch(m),
            ch(other)
        )));
    }
    if out.is_double {
        return Some(passb(&format!("Balancing: no X of their 2{} with {} of it", ch(m), short)));
    }
    None
}

pub fn _over_preempt_raise(state: &AuctionState, e: &HandEval) -> Option<Bid> {
    if !SW.OVER_PRE_RAISE {
        return None;
    }
    let calls: Vec<&Bid> = after_leading_passes(state).into_iter().map(|(_, b)| b).collect();
    if calls.len() != 3 || !calls[1].is_pass {
        return None;
    }
    let (o, r) = (calls[0], calls[2]);
    if !(o.level == 3 && is_maj(o.suit) && r.level == 4 && r.suit == o.suit) {
        return None;
    }
    if opener_ours(state) {
        return None;
    }
    let m = o.suit.unwrap();
    let (cl, di) = (lens(e, CLUBS), lens(e, DIAMONDS));
    let longm = if cl >= di { CLUBS } else { DIAMONDS };
    if lens(e, m) == 0 && e.hcp >= 10 {
        if cl >= 5 && di >= 5 {
            return Some(bid(4, NOTRUMP, false, &format!("4NT over their 4{}: both minors, a void", ch(m))));
        }
        if cl.max(di) >= 6 {
            return Some(bid(5, longm, false, &format!("5{} over their 4{}: a void, {}-card suit", ch(longm), ch(m), cl.max(di))));
        }
    }
    if lens(e, m) <= 1 && cl.max(di) >= 8 && e.hcp >= 8 {
        return Some(bid(5, longm, false, &format!("5{} over their 4{}: {}-card suit", ch(longm), ch(m), cl.max(di))));
    }
    None
}

pub fn _p1s2c_hearts(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !SW.P1S2C_HEARTS || !_strong_club(system) {
        return None;
    }
    let calls = after_leading_passes(state);
    if calls.len() != 4 || calls[0].0 != state.seat {
        return None;
    }
    let (o, r) = (calls[0].1, calls[2].1);
    if !(calls[1].1.is_pass && calls[3].1.is_pass && _is_call(o, 1, SPADES) && _is_call(r, 2, CLUBS)) {
        return None;
    }
    let (sp, hr) = (lens(e, SPADES), lens(e, HEARTS));
    if sp >= 6 && hr >= 5 {
        return Some(bid(3, HEARTS, false, "1S-2C: six spades and five hearts (3H)"));
    }
    if sp >= 6 && hr >= 4 {
        return Some(bid(2, HEARTS, false, "1S-2C: four hearts beside the spades (2H)"));
    }
    None
}

fn opps_silent(state: &AuctionState) -> bool {
    !state.bids.iter().any(|(s, b)| !in_ours(state, *s) && !b.is_pass)
}

pub fn _p1c_2nt_second_resp(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !(SW.P1C_POS_REBIDS && _strong_club(system)) {
        return Ok(None);
    }
    if !opps_silent(state) {
        return Ok(None);
    }
    let seq = nonpass(state);
    if seq.len() != 5 || seq[0].1 != seat_partner(state.seat) || !_is_call(seq[0].2, 1, CLUBS) {
        return Ok(None);
    }
    let (pos, reb, nt, sec) = (seq[1].2, seq[2].2, seq[3].2, seq[4].2);
    if !(pos.level == 2
        && (pos.suit == Some(CLUBS) || pos.suit == Some(DIAMONDS))
        && reb.level == 2
        && is_maj(reb.suit)
        && _is_call(nt, 2, NOTRUMP)
        && sec.level == 3
        && !none_nt(sec.suit)
        && sec.suit != reb.suit
        && !sec.is_double)
    {
        return Ok(None);
    }
    let m = reb.suit.unwrap();
    if lens(e, m) >= 3 {
        let c = bid(3, m, false, &format!("3{}: three-card support, opener's second suit shows five (strong 1C)", ch(m)));
        if legal(&c, state)? {
            return Ok(Some(c));
        }
        let c = bid(4, m, false, &format!("4{}: three-card support, opener's second suit shows five (strong 1C)", ch(m)));
        if legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

pub fn _p1c_jump_cue(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !SW.P1C_JUMP_CUE || !_strong_club(system) {
        return Ok(None);
    }
    if !opps_silent(state) {
        return Ok(None);
    }
    let seq = nonpass(state);
    if seq.len() != 4 || seq[0].1 != state.seat || !_is_call(seq[0].2, 1, CLUBS) {
        return Ok(None);
    }
    let (pos, reb, p4) = (seq[1].2, seq[2].2, seq[3].2);
    let p4_idx = seq[3].0;
    let ls = &e.suit_lengths;
    if SW.P1C_REBID6
        && _is_call(pos, 1, HEARTS)
        && reb.level == 2
        && is_maj(reb.suit)
        && !p4.is_double
        && !none_nt(p4.suit)
        && p4.suit != reb.suit
        && p4.level <= 3
        && get0(ls, reb.suit) >= 6
    {
        let rs = reb.suit.unwrap();
        let c = bid(_cheapest_level_over_auction(state, rs)?, rs, false, &format!("Rebid six {} before raising partner (strong 1C)", ch(rs)));
        if c.level <= 3 && legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    if SW.P1C_POS_REBIDS
        && pos.level == 2
        && (pos.suit == Some(CLUBS) || pos.suit == Some(DIAMONDS))
        && reb.level == 2
        && _is_call(p4, 2, NOTRUMP)
        && get0(ls, reb.suit) == 5
    {
        let sec: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS]
            .into_iter()
            .filter(|&x| Some(x) != reb.suit && Some(x) != pos.suit && lens(e, x) >= 4)
            .collect();
        let c = if let Some(&s0) = sec.first() {
            bid(3, s0, false, &format!("3{}: second suit after partner's 2NT (strong 1C)", ch(s0)))
        } else {
            bid(3, NOTRUMP, false, "3NT: five-card suit only, partner's 2NT (strong 1C)")
        };
        if legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    let mut sorted = e.suit_lengths;
    sorted.sort();
    if SW.P1C_POS_REBIDS
        && _is_call(pos, 1, HEARTS)
        && reb.level == 1
        && is_maj(reb.suit)
        && p4.level == 2
        && !none_nt(p4.suit)
        && p4.suit != reb.suit
        && !p4.is_double
        && get0(ls, reb.suit) == 5
        && sorted == [2, 3, 3, 5]
    {
        let c = bid(2, NOTRUMP, false, "2NT: 5-3-3-2 after partner's new suit (strong 1C)");
        if legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    if pos.is_double || pos.is_redouble || _is_call(pos, 1, DIAMONDS) {
        return Ok(None);
    }
    if reb.is_double || none_nt(reb.suit) || reb.level > 3 {
        return Ok(None);
    }
    if p4.is_double || none_nt(p4.suit) || p4.level != 4 {
        return Ok(None);
    }
    let t = reb.suit.unwrap();
    let p4s = p4.suit.unwrap();
    let psuit: Option<Suit> = if _is_call(pos, 1, NOTRUMP) {
        Some(HEARTS)
    } else if _is_call(pos, 1, HEARTS) || pos.suit == Some(NOTRUMP) {
        None
    } else {
        pos.suit
    };
    if SW.P1C_POS_REBIDS
        && Some(p4s) == psuit
        && (psuit == Some(CLUBS) || psuit == Some(DIAMONDS))
        && _cheapest_level_over_auction_before(state, Some(p4_idx))? < 4
    {
        let ps = psuit.unwrap();
        let sup = lens(e, ps);
        let hon = flag(&e.has_ace, ps) || flag(&e.has_king, ps) || flag(&e.has_queen, ps);
        let lvl = if (e.hcp >= 17 && sup >= 3 && hon) || (e.hcp >= 18 && sup >= 2 && hon) { 6 } else { 5 };
        let c = bid(lvl, ps, false, &format!("{}{}: partner's jump to 4{} (strong 1C), {} trumps", lvl, ch(ps), ch(ps), sup));
        return if_legal(c, state);
    }
    if Some(p4s) == Some(t) || Some(p4s) == psuit {
        return Ok(None);
    }
    let major = is_maj(Some(t));
    if major && bid_rank(p4s)? > bid_rank(t)? {
        return Ok(None);
    }
    let control = |x: Suit| flag(&e.has_ace, x) || flag(&e.has_king, x) || lens(e, x) <= 1;
    for lvl in [4, 5] {
        for x in [CLUBS, DIAMONDS, HEARTS, SPADES] {
            if x == t || x == p4s {
                continue;
            }
            if lvl == 4 && bid_rank(x)? <= bid_rank(p4s)? {
                continue;
            }
            if bid_rank(x)? >= bid_rank(t)? && lvl == 5 {
                continue;
            }
            if lvl == 4 && major && bid_rank(x)? >= bid_rank(t)? {
                continue;
            }
            if control(x) {
                let c = bid(lvl, x, false, &format!("Cue {}{}: partner's 4{} agrees my {} (strong 1C)", lvl, ch(x), ch(p4s), ch(t)));
                if legal(&c, state)? {
                    return Ok(Some(c));
                }
            }
        }
    }
    let g = bid(if major { 4 } else { 5 }, t, false, &format!("Partner's 4{} agrees my {}: game (strong 1C)", ch(p4s), ch(t)));
    if_legal(g, state)
}

pub fn _pre3m_new_major(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.PRE3M_MAJOR || e.hcp < 11 {
        return Ok(None);
    }
    let seq = nonpass(state);
    if seq.len() != 1
        || seq[0].1 != seat_partner(state.seat)
        || seq[0].2.level != 3
        || !(seq[0].2.suit == Some(CLUBS) || seq[0].2.suit == Some(DIAMONDS))
    {
        return Ok(None);
    }
    for m in [SPADES, HEARTS] {
        if lens(e, m) >= 7 {
            let c = bid(4, m, false, &format!("4{}: seven-card suit over partner's preempt, {} HCP", ch(m), e.hcp));
            if legal(&c, state)? {
                return Ok(Some(c));
            }
        }
    }
    Ok(None)
}

pub fn _nt_rebid_jump_forcing(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.NT_REBID_JUMP_F {
        return Ok(None);
    }
    if !opps_silent(state) {
        return Ok(None);
    }
    let seq = nonpass(state);
    if seq.len() != 4 || seq[0].1 != state.seat {
        return Ok(None);
    }
    let (o, r, n, j) = (seq[0].2, seq[1].2, seq[2].2, seq[3].2);
    if !(o.level == 1
        && (o.suit == Some(CLUBS) || o.suit == Some(DIAMONDS))
        && r.level == 1
        && is_maj(r.suit)
        && _is_call(n, 1, NOTRUMP)
        && j.level == 3
        && !none_nt(j.suit)
        && j.suit != r.suit
        && j.suit != o.suit
        && rk(j.suit)? < rk(r.suit)?)
    {
        return Ok(None);
    }
    let rs = r.suit.unwrap();
    if lens(e, rs) >= 3 {
        let c = bid(3, rs, false, &format!("3{}: three-card support after partner's forcing jump", ch(rs)));
        if legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    Ok(Some(bid(3, NOTRUMP, false, "3NT over partner's forcing jump after my 1NT rebid")))
}

pub fn _s1c_x_majors_advance(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !(SW.S1C_XADV && _strong_club(system) && system.has("def.strong_1c.double_majors")) {
        return None;
    }
    let calls: Vec<&Bid> = after_leading_passes(state).into_iter().map(|(_, b)| b).collect();
    if calls.len() != 3 || !_is_call(calls[0], 1, CLUBS) || !calls[1].is_double || !calls[2].is_pass {
        return None;
    }
    if opener_ours(state) {
        return None;
    }
    let (h, s) = (lens(e, HEARTS), lens(e, SPADES));
    let m = if s > h { SPADES } else { HEARTS };
    let n = h.max(s);
    if n < 3 {
        return None;
    }
    let lvl = if n == 3 || e.hcp <= 5 {
        1
    } else if e.hcp <= 7 {
        2
    } else {
        3
    };
    Some(bid(lvl, m, false, &format!("{}{}: advance partner's X of their strong 1C ({} {}, {} HCP)", lvl, ch(m), n, ch(m), e.hcp)))
}

pub fn _resp_1d_2d_inv(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !SW.RESP_1D_2D_INV || _strong_club(system) || !(10 <= e.hcp && e.hcp <= 11) {
        return None;
    }
    if !opps_silent(state) {
        return None;
    }
    let seq = nonpass(state);
    if seq.len() != 3 || seq[0].1 != seat_partner(state.seat) {
        return None;
    }
    let (o, r, rb) = (seq[0].2, seq[1].2, seq[2].2);
    if !(_is_call(o, 1, DIAMONDS) && r.level == 1 && is_maj(r.suit) && _is_call(rb, 2, DIAMONDS)) {
        return None;
    }
    let m = r.suit.unwrap();
    if lens(e, m) == 4 && lens(e, DIAMONDS) >= 3 {
        return Some(bid(3, DIAMONDS, false, &format!("3D: invitational raise after 1D-1{}-2D ({} HCP)", ch(m), e.hcp)));
    }
    if lens(e, m) == 5 && (e.is_balanced || e.is_semi_balanced) {
        return Some(bid(2, NOTRUMP, false, &format!("2NT: invitation after 1D-1{}-2D ({} HCP)", ch(m), e.hcp)));
    }
    None
}

pub fn _negx_jump_accept(state: &AuctionState, e: &HandEval) -> Option<Bid> {
    if !SW.NEGX_JUMP_GAME || e.hcp < 8 {
        return None;
    }
    let calls = after_leading_passes(state);
    if calls.len() != 6 {
        return None;
    }
    let ((s0, o), (s1, ov), (s2, x), (_s3, p3), (s4, j), (_s5, p5)) =
        (calls[0], calls[1], calls[2], calls[3], calls[4], calls[5]);
    let pd = seat_partner(state.seat);
    if !(s0 == pd
        && o.level == 1
        && o.suit.is_some()
        && !in_ours(state, s1)
        && ov.level == 1
        && !none_nt(ov.suit)
        && s2 == state.seat
        && x.is_double
        && p3.is_pass
        && p5.is_pass
        && s4 == pd
        && j.level == 3
        && is_maj(j.suit))
    {
        return None;
    }
    let js = j.suit.unwrap();
    if lens(e, js) >= 4 {
        return Some(bid(4, js, false, &format!("4{}: accept partner's jump after my negative X ({} HCP)", ch(js), e.hcp)));
    }
    None
}

pub fn _x_1nt_overcall(state: &AuctionState, e: &HandEval) -> Option<Bid> {
    if !SW.X_1NT_OVC || e.hcp < 8 {
        return None;
    }
    let calls = after_leading_passes(state);
    if calls.len() != 2 {
        return None;
    }
    let ((s0, o), (s1, n)) = (calls[0], calls[1]);
    if !(s0 == seat_partner(state.seat)
        && o.level == 1
        && !none_nt(o.suit)
        && s1 == seat_partner(seat_next(state.seat))
        && _is_call(n, 1, NOTRUMP))
    {
        return None;
    }
    if lens(e, HEARTS).max(lens(e, SPADES)) >= 6 {
        return None;
    }
    if is_maj(o.suit) && get0(&e.suit_lengths, o.suit) >= 4 {
        return None;
    }
    Some(double(&format!("X of their 1NT overcall: {} HCP", e.hcp)))
}

pub fn _xraise_4m(state: &AuctionState, e: &HandEval) -> Option<Bid> {
    if !SW.XRAISE_4M || !(4 <= e.hcp && e.hcp <= 8) {
        return None;
    }
    if state.vulnerability.is_vulnerable(state.seat) {
        return None;
    }
    let calls = after_leading_passes(state);
    if calls.len() != 2 {
        return None;
    }
    let ((s0, o), (s1, x)) = (calls[0], calls[1]);
    if !(s0 == seat_partner(state.seat)
        && o.level == 1
        && is_maj(o.suit)
        && s1 == seat_partner(seat_next(state.seat))
        && x.is_double)
    {
        return None;
    }
    let os = o.suit.unwrap();
    let n = lens(e, os);
    if (n >= 4 && e.voids >= 1) || (n >= 5 && (e.voids + e.singletons) >= 1) || n >= 6 {
        return Some(bid(4, os, false, &format!("4{} over their X: {} trumps, shape, {} HCP", ch(os), n, e.hcp)));
    }
    None
}

pub fn _m_ovr1nt_raise(state: &AuctionState, e: &HandEval) -> Option<Bid> {
    if !SW.M_OVR1NT_RAISE {
        return None;
    }
    let calls = after_leading_passes(state);
    if calls.len() != 2 {
        return None;
    }
    let ((s0, o), (s1, n)) = (calls[0], calls[1]);
    if !(s0 == seat_partner(state.seat)
        && o.level == 1
        && is_maj(o.suit)
        && s1 == seat_partner(seat_next(state.seat))
        && _is_call(n, 1, NOTRUMP))
    {
        return None;
    }
    let m = o.suit.unwrap();
    let (t, h) = (lens(e, m), e.hcp);
    if t < 4 {
        return None;
    }
    if h <= 4 {
        return Some(if t >= 5 {
            bid(2, m, false, &format!("2{} over their 1NT: {} trumps, weak", ch(m), t))
        } else {
            passb(&format!("Pass their 1NT: {} trumps, {} HCP", t, h))
        });
    }
    if h <= 10 {
        let lvl = if e.voids >= 1 { 4 } else { 3 };
        return Some(bid(lvl, m, false, &format!("{}{} over their 1NT: {} trumps, {} HCP", lvl, ch(m), t, h)));
    }
    None
}

pub fn _negx_3m_cont(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.NEGX_3M_CONT {
        return Ok(None);
    }
    let mine: Vec<&Bid> = state.bids.iter().filter(|(s, b)| *s == state.seat && !b.is_pass).map(|(_, b)| b).collect();
    if mine.len() != 1 || !mine[0].is_double {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    let seq = nonpass(state);
    if seq.len() < 5 || seq[0].1 != pd || in_ours(state, seq[1].1) {
        return Ok(None);
    }
    if seq[2].1 != state.seat {
        return Ok(None);
    }
    let after = &seq[3..];
    let p3: Vec<(usize, &Bid)> = after.iter().enumerate().filter(|(_, (_, s, _))| *s == pd).map(|(i, (_, _, b))| (i, *b)).collect();
    if p3.len() != 1 {
        return Ok(None);
    }
    let (i3, b3) = p3[0];
    if !(b3.level == 3 && is_maj(b3.suit)) {
        return Ok(None);
    }
    if after[..i3].iter().any(|(_, s, _)| in_ours(state, *s)) {
        return Ok(None);
    }
    let m = b3.suit.unwrap();
    let t = lens(e, m);
    let rest = &after[i3 + 1..];
    if rest.is_empty() {
        if t >= 4 && e.hcp >= 10 {
            return Ok(Some(bid(4, m, false, &format!("4{}: {} trumps and {} after partner's 3{}", ch(m), t, e.hcp, ch(m)))));
        }
        return Ok(None);
    }
    let r0 = rest[0];
    if rest.len() == 1 && !in_ours(state, r0.1) && r0.2.level == 4 && !r0.2.is_double && !none_nt(r0.2.suit) && r0.2.suit != Some(m) {
        let rs = r0.2.suit.unwrap();
        if t >= 4 && (e.singletons + e.voids) >= 1 {
            let c = bid(4, m, false, &format!("4{}: {} trumps and shortness over their 4{}", ch(m), t, ch(rs)));
            if legal(&c, state)? {
                return Ok(Some(c));
            }
        }
        return Ok(Some(passb(&format!("Pass their 4{}: partner's 3{} was competitive", ch(rs), ch(m)))));
    }
    Ok(None)
}

pub fn _nt_comp_3M_force(state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> R<Option<Bid>> {
    if !SW.NT_COMP_3M_FORCE {
        return Ok(None);
    }
    let seq = nonpass(state);
    if seq.len() != 3 || !state.bids.last().is_some_and(|(_, b)| b.is_pass) {
        return Ok(None);
    }
    let ((_, s0, op), (_, s1, ov), (_, s2, pm_)) = (seq[0], seq[1], seq[2]);
    let (me, p) = (state.seat, seat_partner(state.seat));
    if !(s0 == me
        && _is_call(op, 1, NOTRUMP)
        && s1 == seat_next(state.seat)
        && ov.level == 2
        && ov.suit.is_some_and(|s| s != NOTRUMP)
        && !ov.is_double
        && s2 == p
        && pm_.level == 3
        && is_maj(pm_.suit)
        && pm_.suit != ov.suit
        && !pm_.alert)
    {
        return Ok(None);
    }
    let m = pm_.suit.unwrap();
    let ovs = ov.suit.unwrap();
    let c = if lens(e, m) >= 3 {
        bid(4, m, false, &format!("4{}: partner's 3{} over their overcall is forcing; {} trumps", ch(m), ch(m), lens(e, m)))
    } else if _has_stopper(e, ovs) {
        bid(3, NOTRUMP, false, &format!("3NT: partner's 3{} is forcing; their {} stopped", ch(m), ch(ovs)))
    } else {
        return Ok(None);
    };
    if_legal(c, state)
}

pub fn _nt_comp_3m_3nt(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !(SW.NT_COMP_3M_3NT && _strong_club(system)) {
        return Ok(None);
    }
    let seq = nonpass(state);
    if seq.len() != 3 {
        return Ok(None);
    }
    let ((_, s0, op), (_, s1, ov), (_, s2, pm_)) = (seq[0], seq[1], seq[2]);
    let (me, p) = (state.seat, seat_partner(state.seat));
    if !(s0 == me
        && _is_call(op, 1, NOTRUMP)
        && !in_ours(state, s1)
        && ov.level == 2
        && ov.suit.is_some_and(|s| s != NOTRUMP)
        && !ov.is_double
        && s2 == p
        && pm_.level == 3
        && (pm_.suit == Some(CLUBS) || pm_.suit == Some(DIAMONDS))
        && pm_.suit != ov.suit)
    {
        return Ok(None);
    }
    let ovs = ov.suit.unwrap();
    if !_has_stopper(e, ovs) {
        return Ok(None);
    }
    let c = bid(3, NOTRUMP, false, &format!("3NT: their {} stopped, partner's 3{} over their overcall", ch(ovs), ch(pm_.suit.unwrap())));
    if_legal(c, state)
}

pub fn _p1c_nt_stayman(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !(SW.P1C_NT_STAYMAN && _strong_club(system)) {
        return None;
    }
    let seq = nonpass(state);
    let (me, p) = (state.seat, seat_partner(state.seat));
    if !_uncontested(state) || seq.len() != 4 {
        return None;
    }
    if !(seq[0].1 == me
        && _is_call(seq[0].2, 1, CLUBS)
        && seq[1].1 == p
        && _is_call(seq[1].2, 1, HEARTS)
        && seq[2].1 == me
        && _is_call(seq[2].2, 1, NOTRUMP)
        && seq[3].1 == p
        && _is_call(seq[3].2, 2, CLUBS))
    {
        return None;
    }
    if lens(e, HEARTS) >= 4 {
        return Some(bid(2, HEARTS, false, "Stayman after 1C-1H-1NT: 4 hearts"));
    }
    if lens(e, SPADES) >= 4 {
        return Some(bid(2, SPADES, false, "Stayman after 1C-1H-1NT: 4 spades"));
    }
    Some(bid(2, DIAMONDS, true, "Stayman after 1C-1H-1NT: no four-card major"))
}

pub fn _adv_4m_over_4m(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.ADV_4M_OVER_4M {
        return Ok(None);
    }
    let (me, p) = (state.seat, seat_partner(state.seat));
    let seq = nonpass(state);
    if seq.len() != 3 || in_ours(state, seq[0].1) || seq[1].1 != p || in_ours(state, seq[2].1) {
        return Ok(None);
    }
    let _ = me;
    let (ov, jb) = (seq[1].2, seq[2].2);
    if ov.is_double
        || !is_maj(ov.suit)
        || ov.level > 2
        || jb.is_double
        || jb.level != 4
        || !is_maj(jb.suit)
        || jb.suit == ov.suit
        || seq[2].0 != state.bids.len() - 1
    {
        return Ok(None);
    }
    let m = ov.suit.unwrap();
    if lens(e, m) < 4 {
        return Ok(None);
    }
    for lvl in [4, 5] {
        let c = bid(
            lvl,
            m,
            false,
            &format!("{}{}: {} trumps for partner's overcall over their 4{}", lvl, ch(m), lens(e, m), ch(jb.suit.unwrap())),
        );
        if legal(&c, state)? && (lvl == 4 || lens(e, m) >= 5) {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

pub fn _p_2nt_3c_answer(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !(SW.P_2NT_3C_ANS && _strong_club(system)) {
        return Ok(None);
    }
    let p = seat_partner(state.seat);
    let op = state.opening_bid.as_ref();
    if op.is_none_or(|o| state.opener_seat != Some(p) || o.level != 1 || !is_maj(o.suit)) {
        return Ok(None);
    }
    if state.my_bids.len() != 1 || !_is_call(&state.my_bids[0], 2, NOTRUMP) {
        return Ok(None);
    }
    if state.partner_bids.len() != 2 || !_is_call(&state.partner_bids[1], 3, CLUBS) {
        return Ok(None);
    }
    let lnp = state.last_non_pass.as_ref().ok_or("TypeError: 'NoneType' object is not subscriptable")?;
    if !state.bids.last().is_some_and(|(_, b)| b.is_pass) || lnp.0 != p {
        return Ok(None);
    }
    let c = if e.hcp >= 12 && e.singletons == 0 && e.voids == 0 {
        bid(3, NOTRUMP, false, "3NT: answering partner's 3C ask after my 2NT limit raise (12+, no shortness)")
    } else {
        bid(3, DIAMONDS, false, "3D: answering partner's 3C ask after my 2NT limit raise")
    };
    if_legal(c, state)
}

pub fn _p1c_x_pull(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !(SW.P1C_X_PULL && _strong_club(system)) {
        return Ok(None);
    }
    let (me, p) = (state.seat, seat_partner(state.seat));
    let seq = nonpass(state);
    if seq.len() != 3 || seq[0].1 != me || !_is_call(seq[0].2, 1, CLUBS) {
        return Ok(None);
    }
    let ((_, s1, ov), (_, s2, x)) = (seq[1], seq[2]);
    if in_ours(state, s1)
        || ov.is_double
        || ov.level != 2
        || none_nt(ov.suit)
        || s2 != p
        || !x.is_double
        || !state.bids.last().is_some_and(|(_, b)| b.is_pass)
    {
        return Ok(None);
    }
    let ovs = ov.suit.unwrap();
    if lens(e, ovs) >= 5 {
        return Ok(None);
    }
    let cands: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&x| x != ovs).collect();
    let mut best = cands[0];
    let key = |x: Suit| -> R<(i64, i64)> { Ok((lens(e, x), -bid_rank(x)?)) };
    for &x in &cands[1..] {
        if key(x)? > key(best)? {
            best = x;
        }
    }
    let lvl = _cheapest_level_over_auction(state, best)?;
    if lvl > 3 {
        return Ok(None);
    }
    let c = bid(
        lvl,
        best,
        false,
        &format!("{}{}: strong 1C, partner's X of their 2{}, {} of theirs: no penalty pass", lvl, ch(best), ch(ovs), lens(e, ovs)),
    );
    if_legal(c, state)
}

pub fn _negx_cue_answer(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.NEGX_CUE_ANS {
        return Ok(None);
    }
    let (me, p) = (state.seat, seat_partner(state.seat));
    let seq = nonpass(state);
    if seq.len() < 4 || seq[0].1 != p || in_ours(state, seq[1].1) || seq[2].1 != me {
        return Ok(None);
    }
    let (ov, mx) = (seq[1].2, seq[2].2);
    if ov.is_double || none_nt(ov.suit) || !mx.is_double {
        return Ok(None);
    }
    if state.my_bids.len() != 1 {
        return Ok(None);
    }
    let (_, last_s, cue) = seq[seq.len() - 1];
    if last_s != p || cue.is_double || cue.suit != ov.suit {
        return Ok(None);
    }
    if (cue.level >= 4 && is_maj(cue.suit)) || cue.level >= 5 {
        return Ok(None);
    }
    if state.partner_bids.len() != 2 {
        return Ok(None);
    }
    let op = seq[0].2;
    let ovs = ov.suit.unwrap();
    let mut majors = [SPADES, HEARTS];
    majors.sort_by_key(|&x| -lens(e, x));
    for m in majors {
        if m == ovs || Some(m) == op.suit || lens(e, m) < 4 {
            continue;
        }
        for lvl in [cue.level, cue.level + 1] {
            let c = bid(lvl, m, false, &format!("{}{}: my major, answering partner's cue-bid after my negative X", lvl, ch(m)));
            if legal(&c, state)? {
                return Ok(Some(c));
            }
        }
    }
    if _has_stopper(e, ovs) {
        let c = bid(3, NOTRUMP, false, "3NT: their suit stopped, answering partner's cue-bid after my negative X");
        if legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    if !none_nt(op.suit) {
        let os = op.suit.unwrap();
        for lvl in [cue.level, cue.level + 1] {
            let c = bid(lvl, os, false, &format!("{}{}: back to partner's suit, answering partner's cue-bid after my negative X", lvl, ch(os)));
            if legal(&c, state)? {
                return Ok(Some(c));
            }
        }
    }
    Ok(None)
}

pub fn _gf_no_pass3(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !SW.GF_NO_PASS3 || !_uncontested(state) {
        return Ok(None);
    }
    let (me, p) = (state.seat, seat_partner(state.seat));
    let op = state.opening_bid.as_ref();
    if op.is_none_or(|o| state.opener_seat != Some(me) || o.level != 1 || none_nt(o.suit)) {
        return Ok(None);
    }
    let op = op.unwrap();
    let calls = &state.bids;
    let pb: Vec<&Bid> = calls.iter().filter(|(s, b)| *s == p && !b.is_pass).map(|(_, b)| b).collect();
    if pb.len() < 3 || state.my_bids.len() < 2 {
        return Ok(None);
    }
    let first_p = calls.iter().position(|(s, b)| *s == p && !b.is_pass).ok_or("StopIteration")?;
    if calls[..first_p].iter().any(|(s, b)| *s == p && b.is_pass) {
        return Ok(None);
    }
    if _strong_club(system) && _is_call(op, 1, CLUBS) && _is_call(pb[0], 1, DIAMONDS) {
        return Ok(None);
    }
    if SW.NP3_RAISE && _is_call(pb[0], 2, op.suit.unwrap()) {
        return Ok(None);
    }
    let np = nonpass(state);
    let last = pb[pb.len() - 1];
    if np[np.len() - 1].1 != p || last.level != 3 || none_nt(last.suit) {
        return Ok(None);
    }
    let x = last.suit.unwrap();
    if x == HEARTS || x == SPADES {
        let twice = pb.iter().filter(|b| b.suit == Some(x)).count() >= 2;
        if lens(e, x) >= 3 || (twice && lens(e, x) >= 2) {
            let c = bid(4, x, false, &format!("4{}: game in partner's major (forcing auction, no pass at the three level)", ch(x)));
            if legal(&c, state)? {
                return Ok(Some(c));
            }
        }
    }
    if np.iter().any(|(_, _, b)| b.suit == Some(NOTRUMP) && b.level >= 3) {
        return Ok(None);
    }
    let c = bid(3, NOTRUMP, false, "3NT: forcing auction, no pass at the three level");
    if_legal(c, state)
}

pub fn _w2_comp_raise3(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !(SW.W2_COMP_RAISE3 && _strong_club(system)) {
        return Ok(None);
    }
    let op = state.opening_bid.as_ref();
    if op.is_none_or(|o| state.opener_seat != Some(seat_partner(state.seat)) || o.level != 2 || !is_maj(o.suit)) {
        return Ok(None);
    }
    let op = op.unwrap();
    if !state.my_bids.is_empty() || state.partner_bids.len() != 1 {
        return Ok(None);
    }
    match state.rho_bids.last() {
        None => return Ok(None),
        Some(b) if b.is_pass || b.is_double || b.is_redouble => return Ok(None),
        _ => {}
    }
    if !state.lho_bids.is_empty() {
        return Ok(None);
    }
    let m = op.suit.unwrap();
    if lens(e, m) != 3 || !(10 <= e.hcp && e.hcp <= 15) {
        return Ok(None);
    }
    let short = e.voids + e.singletons >= 1;
    let c = if short || e.hcp >= 13 {
        bid(
            4,
            m,
            false,
            &format!(
                "4{}: three trumps over their bid, {} (partner's weak two)",
                ch(m),
                if short { "shortness".to_string() } else { format!("{} HCP", e.hcp) }
            ),
        )
    } else {
        bid(3, m, false, &format!("3{}: three trumps over their bid, {} HCP (partner's weak two)", ch(m), e.hcp))
    };
    if_legal(c, state)
}

pub fn _resp_pre_shape(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.RESP_PRE_SHAPE || e.hcp < 9 {
        return Ok(None);
    }
    let calls = after_leading_passes(state);
    if calls.len() != 2 {
        return Ok(None);
    }
    let ((s0, o), (s1, j)) = (calls[0], calls[1]);
    if !(s0 == seat_partner(state.seat)
        && o.level == 1
        && !none_nt(o.suit)
        && s1 == seat_partner(seat_next(state.seat))
        && (j.level == 3 || j.level == 4)
        && is_maj(j.suit)
        && j.suit != o.suit)
    {
        return Ok(None);
    }
    if get0(&e.suit_lengths, j.suit) > 1 {
        return Ok(None);
    }
    if is_maj(o.suit) && get0(&e.suit_lengths, o.suit) >= 4 {
        let os = o.suit.unwrap();
        let c = bid(_cheapest_level_over_auction(state, os)?, os, false, &format!("Raise over their jump: four {}, short in theirs", ch(os)));
        if c.level <= 5 && legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    let mut order = [SPADES, HEARTS, DIAMONDS, CLUBS];
    order.sort_by_key(|&x| -lens(e, x));
    for x in order {
        if Some(x) == j.suit || lens(e, x) < 6 {
            continue;
        }
        let c = bid(
            _cheapest_level_over_auction(state, x)?,
            x,
            false,
            &format!("{} over their jump: six+ cards, short in theirs ({} HCP)", ch(x), e.hcp),
        );
        if c.level <= 5 && legal(&c, state)? {
            return Ok(Some(c));
        }
        break;
    }
    Ok(None)
}

pub fn _negx_raise_x(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.NEGX_RAISE_X {
        return Ok(None);
    }
    let seq = nonpass(state);
    if seq.len() != 7 || seq[0].1 != state.seat {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    let (o, _ov, x1, _r1, mm, r2, x2) = (seq[0].2, seq[1].2, seq[2].2, seq[3].2, seq[4].2, seq[5].2, seq[6].2);
    let who: Vec<Seat> = seq.iter().map(|t| t.1).collect();
    if !(o.level == 1
        && (o.suit == Some(CLUBS) || o.suit == Some(DIAMONDS))
        && !in_ours(state, who[1])
        && who[2] == pd
        && x1.is_double
        && !in_ours(state, who[3])
        && who[4] == state.seat
        && is_maj(mm.suit)
        && !in_ours(state, who[5])
        && r2.level == 3
        && who[6] == pd
        && x2.is_double
        && state.bids.last().is_some_and(|(_, b)| b.is_pass))
    {
        return Ok(None);
    }
    let ms = mm.suit.unwrap();
    if lens(e, ms) >= 4 {
        let c = bid(3, ms, false, &format!("3{}: back to my four-card major over partner's second X", ch(ms)));
        if legal(&c, state)? {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

pub fn _p1d_jump_raise(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !(SW.P1D_JUMP_RAISE && _strong_club(system)) || !(13 <= e.hcp && e.hcp <= 15) {
        return None;
    }
    let calls = after_leading_passes(state);
    if calls.len() != 4 || calls[0].0 != state.seat {
        return None;
    }
    let (o, p1, r, p2) = (calls[0].1, calls[1].1, calls[2].1, calls[3].1);
    if !(_is_call(o, 1, DIAMONDS) && p1.is_pass && p2.is_pass && r.level == 1 && is_maj(r.suit)) {
        return None;
    }
    let rs = r.suit.unwrap();
    if lens(e, rs) >= 4 && lens(e, DIAMONDS) >= 5 {
        return Some(bid(3, rs, false, &format!("3{}: four-card raise, {} HCP (1D-1{})", ch(rs), e.hcp, ch(rs))));
    }
    None
}

pub fn _negx_2l_min8(state: &AuctionState, e: &HandEval, out: &Bid) -> Option<Bid> {
    if !SW.NEGX_2L_MIN8 || !out.is_double || e.hcp > 7 {
        return None;
    }
    if !out.explanation.to_lowercase().contains("negative") {
        return None;
    }
    let calls = after_leading_passes(state);
    if calls.len() != 2 {
        return None;
    }
    let ((s0, o), (s1, ov)) = (calls[0], calls[1]);
    if !(s0 == seat_partner(state.seat)
        && o.level == 1
        && !none_nt(o.suit)
        && !in_ours(state, s1)
        && ov.level == 2
        && !none_nt(ov.suit))
    {
        return None;
    }
    if is_maj(o.suit) && get0(&e.suit_lengths, o.suit) >= 4 {
        return None;
    }
    if max_len(e) >= 7 {
        return None;
    }
    Some(passb(&format!("Pass: {} HCP, too weak for a negative X at the two level", e.hcp)))
}

pub fn _s1c_forcing_pass(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R<Option<Bid>> {
    if !(SW.S1C_FORCING_PASS && _strong_club(system)) {
        return Ok(None);
    }
    let op = state.opening_bid.as_ref();
    if state.opener_seat != Some(seat_partner(state.seat)) || op.is_none_or(|o| !_is_call(o, 1, CLUBS)) {
        return Ok(None);
    }
    let mine: Vec<(usize, &Bid)> =
        state.bids.iter().enumerate().filter(|(_, (s, b))| *s == state.seat && !b.is_pass).map(|(k, (_, b))| (k, b)).collect();
    if mine.len() != 1 {
        return Ok(None);
    }
    let (k, ans) = mine[0];
    if ans.is_double || ans.is_redouble || _is_call(ans, 1, DIAMONDS) {
        return Ok(None);
    }
    let rest = &state.bids[k + 1..];
    if rest.len() != 3 {
        return Ok(None);
    }
    let ((s1, theirs), (s2, pb), (_s3, b3)) = (&rest[0], &rest[1], &rest[2]);
    let pd = seat_partner(state.seat);
    if *s1 == pd || is_x(theirs) || *s2 != pd || !pb.is_pass || !b3.is_pass || theirs.level >= 4 {
        return Ok(None);
    }
    let switch = _has_switch_1c(system);
    let balanced = (switch && _is_call(ans, 1, HEARTS)) || (!switch && ans.suit == Some(NOTRUMP));
    let dbl = double("Strong 1C, after partner's forcing pass: double");
    if balanced {
        if theirs.suit != Some(NOTRUMP) {
            let cand = bid(3, NOTRUMP, false, "Strong 1C, after partner's forcing pass: 3NT, balanced");
            if legal(&cand, state)? {
                return Ok(Some(cand));
            }
        }
        return if_legal(dbl, state);
    }
    let mysuit = if switch && _is_call(ans, 1, NOTRUMP) { Some(HEARTS) } else { ans.suit };
    if mysuit != Some(NOTRUMP) && get0(&e.suit_lengths, mysuit) >= 8 {
        let ms = mysuit.unwrap();
        for lvl in theirs.level..5 {
            let cand = bid(lvl, ms, false, &format!("Strong 1C, after partner's forcing pass: rebid my eight-card {}", ch(ms)));
            if legal(&cand, state)? {
                return Ok(Some(cand));
            }
        }
    }
    if_legal(dbl, state)
}

pub fn _weak2_compete_4(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.WEAK2_COMPETE4 {
        return Ok(None);
    }
    let nb = nonpass(state);
    if nb.len() != 2 {
        return Ok(None);
    }
    let ((_, s0, op), (_, s1, ov)) = (nb[0], nb[1]);
    if !(s0 == seat_partner(state.seat)
        && op.level == 2
        && is_maj(op.suit)
        && s1 == seat_partner(seat_next(state.seat))
        && ov.level == 4
        && !none_nt(ov.suit)
        && ov.suit != op.suit
        && !op.alert)
    {
        return Ok(None);
    }
    let m = op.suit.unwrap();
    let ovs = ov.suit.unwrap();
    if lens(e, m) < 3 || !(e.hcp >= 10 || lens(e, ovs) <= 1) {
        return Ok(None);
    }
    let cand = bid(4, m, false, &format!("4{}: {} trumps opposite the weak two, compete over their 4{}", ch(m), lens(e, m), ch(ovs)));
    if_legal(cand, state)
}

pub fn _weak2_seven_compete(state: &AuctionState, e: &HandEval, system: Option<&BiddingSystem>) -> R<Option<Bid>> {
    if !SW.W2_SEVEN_4M {
        return Ok(None);
    }
    let system = system.ok_or("AttributeError: 'NoneType' object has no attribute 'strong_open_call'")?;
    if !_strong_club(system) {
        return Ok(None);
    }
    let nb = nonpass(state);
    let mine = nb.iter().filter(|t| t.1 == state.seat).count();
    if nb.len() < 3 || mine != 1 || nb[0].1 != state.seat {
        return Ok(None);
    }
    let op = nb[0].2;
    if !(op.level == 2 && is_maj(op.suit) && !op.alert) {
        return Ok(None);
    }
    let m = op.suit.unwrap();
    let (_, last_s, last) = nb[nb.len() - 1];
    if in_ours(state, last_s) || last.is_double || last.is_redouble {
        return Ok(None);
    }
    if !(last.level == 4 && !none_nt(last.suit) && rk(last.suit)? < bid_rank(m)?) {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    if !nb.iter().any(|(_, s, b)| *s == pd && _is_call(b, 3, m)) {
        return Ok(None);
    }
    let i3 = state.bids.iter().enumerate().filter(|(_, (s, b))| *s == pd && _is_call(b, 3, m)).map(|(i, _)| i).max().unwrap();
    if state.bids[i3..].iter().any(|(s, _)| *s == state.seat) {
        return Ok(None);
    }
    let last_i = nb[nb.len() - 1].0;
    if !nb.iter().any(|(i, s, b)| !in_ours(state, *s) && *i != last_i && b.suit == last.suit) {
        return Ok(None);
    }
    if lens(e, m) < 7 {
        return Ok(None);
    }
    let ls = last.suit.unwrap();
    let cand = bid(4, m, false, &format!("4{}: seven-card weak two, partner raised, over their 4{}", ch(m), ch(ls)));
    if_legal(cand, state)
}

pub fn _accept_1nt_3m_invite(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.ACCEPT_3M_INV {
        return Ok(None);
    }
    let nb = nonpass(state);
    if nb.len() != 3 || nb.iter().any(|(_, s, _)| !in_ours(state, *s)) {
        return Ok(None);
    }
    let ((_, s0, o), (_, s1, r), (_, _s2, j)) = (nb[0], nb[1], nb[2]);
    if !(s0 == seat_partner(state.seat)
        && o.level == 1
        && is_maj(o.suit)
        && s1 == state.seat
        && r.level == 1
        && r.suit == Some(NOTRUMP)
        && j.level == 3
        && j.suit == o.suit)
    {
        return Ok(None);
    }
    let os = o.suit.unwrap();
    let fit = lens(e, os);
    if (fit >= 3 && e.hcp >= 6) || (fit >= 2 && e.hcp >= 9) {
        let cand = bid(4, os, false, &format!("4{}: accept the invitation ({} trumps, {} HCP)", ch(os), fit, e.hcp));
        return if_legal(cand, state);
    }
    Ok(None)
}

pub fn _weak_escape_1nt(state: &AuctionState, e: &HandEval) -> R<Option<Bid>> {
    if !SW.WEAK_ESCAPE_1NT || e.hcp > 9 || min_len(e) > 1 {
        return Ok(None);
    }
    let nb = nonpass(state);
    if nb.len() != 3 || nb.iter().any(|(_, s, _)| !in_ours(state, *s)) {
        return Ok(None);
    }
    let ((_, s0, o), (_, s1, r), (_, _s2, n)) = (nb[0], nb[1], nb[2]);
    if !(s0 == seat_partner(state.seat)
        && o.level == 1
        && !none_nt(o.suit)
        && s1 == state.seat
        && r.level == 1
        && !none_nt(r.suit)
        && n.level == 1
        && n.suit == Some(NOTRUMP))
    {
        return Ok(None);
    }
    let y = r.suit.unwrap();
    let fives: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&s| s != y && lens(e, s) >= 5).collect();
    let cand: Option<Bid> = if lens(e, y) >= 5 && !fives.is_empty() {
        let other = fives[0];
        Some(if other == HEARTS && y == SPADES {
            bid(2, HEARTS, false, "2H: weak 5-5, second suit hearts")
        } else {
            bid(2, y, false, &format!("2{}: weak two-suiter, rebid my suit", ch(y)))
        })
    } else if lens(e, y) >= 6 {
        Some(bid(2, y, false, &format!("2{}: weak, six-card suit over 1NT", ch(y))))
    } else if (o.suit == Some(CLUBS) || o.suit == Some(DIAMONDS)) && lens(e, o.suit.unwrap()) >= 5 {
        let os = o.suit.unwrap();
        Some(bid(2, os, false, &format!("2{}: weak, five of partner's minor", ch(os))))
    } else {
        None
    };
    match cand {
        Some(c) => if_legal(c, state),
        None => Ok(None),
    }
}

fn vo(b: Option<Bid>) -> Val {
    b.map_or(Val::None, Val::Bid)
}
fn vor(b: R<Option<Bid>>) -> Result<Val, String> {
    b.map(vo)
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._gambling_3nt_open", |c: &Ctx| Ok(vo(_gambling_3nt_open(&c.e, &c.system)))),
    ("native_bidder._preempt_bid", |c: &Ctx| Ok(vo(_preempt_bid(&c.e, Some(&c.state), Some(&c.system))))),
    ("native_bidder._respond_to_gerber", |c: &Ctx| Ok(Val::Bid(_respond_to_gerber(&c.state, &c.e, &c.system)))),
    ("native_bidder._asker_after_gerber", |c: &Ctx| Ok(Val::Bid(_asker_after_gerber(&c.state, &c.e, &c.system)))),
    ("native_bidder._my_nt_range", |c: &Ctx| {
        let (a, b) = _my_nt_range(&c.state, Some(&c.system));
        Ok(Val::Tuple(vec![Val::Int(a), Val::Int(b)]))
    }),
    ("native_bidder._game_try_spot", |c: &Ctx| {
        Ok(_game_try_spot(&c.state, &c.system)?.map_or(Val::None, |(m, t, r)| Val::Tuple(vec![Val::Int(m as i64), Val::Int(t as i64), Val::Bool(r)])))
    }),
    ("native_bidder._our_side_opened_strong_2c", |c: &Ctx| Ok(Val::Bool(_our_side_opened_strong_2c(&c.state, Some(&c.system), false)))),
    ("native_bidder._strong_two_open", |c: &Ctx| Ok(vo(_strong_two_open(&c.e, Some(&c.system))))),
    ("native_bidder._natural_nt_followup", |c: &Ctx| Ok(vo(_natural_nt_followup(&c.state, &c.e, &c.system)))),
    ("native_bidder._benj_open", |c: &Ctx| Ok(Val::Bid(_benj_open(&c.e)))),
    ("native_bidder._benj_2c_answer", |c: &Ctx| Ok(Val::Bid(_benj_2c_answer(&c.e)))),
    ("native_bidder._benj_2c_rebid", |c: &Ctx| Ok(Val::Bid(_benj_2c_rebid(&c.e)))),
    ("native_bidder._splinter_after_1m_response", |c: &Ctx| vor(_splinter_after_1m_response(&c.state, &c.e, &c.system))),
    ("native_bidder._strong_2c_after_nt_positive", |c: &Ctx| vor(_strong_2c_after_nt_positive(&c.state, &c.e, &c.system))),
    ("native_bidder._gambling_nt_and_minor_transfers", |c: &Ctx| Ok(vo(_gambling_nt_and_minor_transfers(&c.state, &c.e, &c.system)))),
    ("native_bidder._nt1_relay_cont", |c: &Ctx| vor(_nt1_relay_cont(&c.state, &c.e))),
    ("native_bidder._negx_second_double", |c: &Ctx| vor(_negx_second_double(&c.state, &c.e))),
    ("native_bidder._reopen_qp", |c: &Ctx| vor(_reopen_qp(&c.state, &c.e))),
    ("native_bidder._negx_opener_x_answer", |c: &Ctx| vor(_negx_opener_x_answer(&c.state, &c.e))),
    ("native_bidder._partner_reopened_1nt", |c: &Ctx| Ok(Val::Bool(_partner_reopened_1nt(&c.state)))),
    ("native_bidder._s1c_x_rebid", |c: &Ctx| vor(_s1c_x_rebid(&c.state, &c.e, &c.system))),
    ("native_bidder._stayman_5m_cont", |c: &Ctx| Ok(vo(_stayman_5m_cont(&c.state, &c.e, &c.system)))),
    ("native_bidder._adv_resave_5m", |c: &Ctx| vor(_adv_resave_5m(&c.state, &c.e))),
    ("native_bidder._over_preempt_raise", |c: &Ctx| Ok(vo(_over_preempt_raise(&c.state, &c.e)))),
    ("native_bidder._p1s2c_hearts", |c: &Ctx| Ok(vo(_p1s2c_hearts(&c.state, &c.e, &c.system)))),
    ("native_bidder._p1c_2nt_second_resp", |c: &Ctx| vor(_p1c_2nt_second_resp(&c.state, &c.e, &c.system))),
    ("native_bidder._p1c_jump_cue", |c: &Ctx| vor(_p1c_jump_cue(&c.state, &c.e, &c.system))),
    ("native_bidder._pre3m_new_major", |c: &Ctx| vor(_pre3m_new_major(&c.state, &c.e))),
    ("native_bidder._nt_rebid_jump_forcing", |c: &Ctx| vor(_nt_rebid_jump_forcing(&c.state, &c.e))),
    ("native_bidder._s1c_x_majors_advance", |c: &Ctx| Ok(vo(_s1c_x_majors_advance(&c.state, &c.e, &c.system)))),
    ("native_bidder._resp_1d_2d_inv", |c: &Ctx| Ok(vo(_resp_1d_2d_inv(&c.state, &c.e, &c.system)))),
    ("native_bidder._negx_jump_accept", |c: &Ctx| Ok(vo(_negx_jump_accept(&c.state, &c.e)))),
    ("native_bidder._x_1nt_overcall", |c: &Ctx| Ok(vo(_x_1nt_overcall(&c.state, &c.e)))),
    ("native_bidder._xraise_4m", |c: &Ctx| Ok(vo(_xraise_4m(&c.state, &c.e)))),
    ("native_bidder._m_ovr1nt_raise", |c: &Ctx| Ok(vo(_m_ovr1nt_raise(&c.state, &c.e)))),
    ("native_bidder._negx_3m_cont", |c: &Ctx| vor(_negx_3m_cont(&c.state, &c.e))),
    ("native_bidder._nt_comp_3M_force", |c: &Ctx| vor(_nt_comp_3M_force(&c.state, &c.e, &c.system))),
    ("native_bidder._nt_comp_3m_3nt", |c: &Ctx| vor(_nt_comp_3m_3nt(&c.state, &c.e, &c.system))),
    ("native_bidder._p1c_nt_stayman", |c: &Ctx| Ok(vo(_p1c_nt_stayman(&c.state, &c.e, &c.system)))),
    ("native_bidder._adv_4m_over_4m", |c: &Ctx| vor(_adv_4m_over_4m(&c.state, &c.e))),
    ("native_bidder._p_2nt_3c_answer", |c: &Ctx| vor(_p_2nt_3c_answer(&c.state, &c.e, &c.system))),
    ("native_bidder._p1c_x_pull", |c: &Ctx| vor(_p1c_x_pull(&c.state, &c.e, &c.system))),
    ("native_bidder._negx_cue_answer", |c: &Ctx| vor(_negx_cue_answer(&c.state, &c.e))),
    ("native_bidder._gf_no_pass3", |c: &Ctx| vor(_gf_no_pass3(&c.state, &c.e, &c.system))),
    ("native_bidder._w2_comp_raise3", |c: &Ctx| vor(_w2_comp_raise3(&c.state, &c.e, &c.system))),
    ("native_bidder._resp_pre_shape", |c: &Ctx| vor(_resp_pre_shape(&c.state, &c.e))),
    ("native_bidder._negx_raise_x", |c: &Ctx| vor(_negx_raise_x(&c.state, &c.e))),
    ("native_bidder._p1d_jump_raise", |c: &Ctx| Ok(vo(_p1d_jump_raise(&c.state, &c.e, &c.system)))),
    ("native_bidder._s1c_forcing_pass", |c: &Ctx| vor(_s1c_forcing_pass(&c.state, &c.e, &c.system))),
    ("native_bidder._weak2_compete_4", |c: &Ctx| vor(_weak2_compete_4(&c.state, &c.e))),
    ("native_bidder._weak2_seven_compete", |c: &Ctx| vor(_weak2_seven_compete(&c.state, &c.e, Some(&c.system)))),
    ("native_bidder._accept_1nt_3m_invite", |c: &Ctx| vor(_accept_1nt_3m_invite(&c.state, &c.e))),
    ("native_bidder._weak_escape_1nt", |c: &Ctx| vor(_weak_escape_1nt(&c.state, &c.e))),
];
