// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::Fun;
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::bidder_base::AuctionState;
use crate::ovcell::{OvCell, SwVal};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrumpMechanism {
    DirectRaise,
    JumpRaise,
    Splinter,
    Jacoby2nt,
    TransferAccept,
    RebidAgreement,
}

impl TrumpMechanism {
    pub fn value(self) -> &'static str {
        match self {
            TrumpMechanism::DirectRaise => "direct_raise",
            TrumpMechanism::JumpRaise => "jump_raise",
            TrumpMechanism::Splinter => "splinter",
            TrumpMechanism::Jacoby2nt => "jacoby_2nt",
            TrumpMechanism::TransferAccept => "transfer_accept",
            TrumpMechanism::RebidAgreement => "rebid_agreement",
        }
    }
    pub const ALL: [TrumpMechanism; 6] = [
        TrumpMechanism::DirectRaise,
        TrumpMechanism::JumpRaise,
        TrumpMechanism::Splinter,
        TrumpMechanism::Jacoby2nt,
        TrumpMechanism::TransferAccept,
        TrumpMechanism::RebidAgreement,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ForcingContext {
    #[default]
    None,
    Invitational,
    ForcingOneRound,
    GameForce,
    SlamForce,
    Competitive,
}

impl ForcingContext {
    pub fn value(self) -> &'static str {
        match self {
            ForcingContext::None => "none",
            ForcingContext::Invitational => "invitational",
            ForcingContext::ForcingOneRound => "forcing_one_round",
            ForcingContext::GameForce => "game_force",
            ForcingContext::SlamForce => "slam_force",
            ForcingContext::Competitive => "competitive",
        }
    }
    pub const ALL: [ForcingContext; 6] = [
        ForcingContext::None,
        ForcingContext::Invitational,
        ForcingContext::ForcingOneRound,
        ForcingContext::GameForce,
        ForcingContext::SlamForce,
        ForcingContext::Competitive,
    ];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrumpAgreement {
    pub suit: Suit,
    pub level: i64,
    pub mechanism: TrumpMechanism,
    pub setter: Seat,
    pub bid_index: usize,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AuctionContext {
    pub trump: Option<TrumpAgreement>,
    pub gf_established: bool,
    pub slam_zone_entered: bool,
    pub controls_shown: Vec<(Seat, Vec<Suit>)>,
    pub last_4nt_bidder: Option<Seat>,
    pub last_4nt_is_rkc: bool,
    pub last_4nt_is_quantitative: bool,
    pub opener_rebid_nt: bool,
    pub opening_bid: Option<Bid>,
    pub opener_seat: Option<Seat>,
    pub opening_was_strong_artificial: bool,
    pub forcing: ForcingContext,
    pub convention: Option<String>,
    pub convention_step: i64,
    pub captain: Option<Seat>,
    pub last_4c_is_gerber: bool,
    pub last_4c_bidder: Option<Seat>,
    pub fallback_last_suit: Option<Suit>,
}

fn env_is_one(name: &str) -> bool {
    std::env::var(name).map(|v| v == "1").unwrap_or(true)
}

#[derive(Debug, Clone)]
pub struct AcSwitches {
    pub STRONG_2C_4NT_RKC: bool,
    pub BERGEN_NOT_GF: bool,
    pub A1_NOT_RAISE: bool,
    pub GF_BERGEN_FSF: bool,
    pub GF_P2NT_RAISE: bool,
    pub GF_P21_PREF: bool,
}

pub static SW: OvCell<AcSwitches> = OvCell::new(|| AcSwitches {
    STRONG_2C_4NT_RKC: env_is_one("BIQ_STRONG_2C_4NT_RKC"),
    BERGEN_NOT_GF: env_is_one("BIQ_BERGEN_OPENER"),
    A1_NOT_RAISE: env_is_one("BIQ_FORCING_FIXES"),
    GF_BERGEN_FSF: env_is_one("BIQ_GF_BERGEN_FSF"),
    GF_P2NT_RAISE: env_is_one("BIQ_GF_P2NT_RAISE"),
    GF_P21_PREF: env_is_one("BIQ_GF_P21_PREF"),
});

pub fn set_switch(name: &str, v: &SwVal) -> Result<(), String> {
    let mut s: AcSwitches = SW.get().clone();
    match name {
        "STRONG_2C_4NT_RKC" => s.STRONG_2C_4NT_RKC = v.b(name)?,
        "BERGEN_NOT_GF" => s.BERGEN_NOT_GF = v.b(name)?,
        "A1_NOT_RAISE" => s.A1_NOT_RAISE = v.b(name)?,
        "GF_BERGEN_FSF" => s.GF_BERGEN_FSF = v.b(name)?,
        "GF_P2NT_RAISE" => s.GF_P2NT_RAISE = v.b(name)?,
        "GF_P21_PREF" => s.GF_P21_PREF = v.b(name)?,
        other => return Err(format!("no such auction_context switch: {other}")),
    }
    SW.set(s);
    Ok(())
}

static CURRENT_SYSTEM: Mutex<Option<BiddingSystem>> = Mutex::new(None);

thread_local! {
    static CURRENT_TL: std::cell::RefCell<Option<BiddingSystem>> = const { std::cell::RefCell::new(None) };
}

pub fn set_current_system(system: Option<&BiddingSystem>) {
    *CURRENT_SYSTEM.lock().unwrap() = system.cloned();
    CURRENT_TL.with(|c| *c.borrow_mut() = system.cloned());
}

pub fn current_system() -> Option<BiddingSystem> {
    if crate::fixes::on("BIDDER_THREAD_SYSTEM") {
        CURRENT_TL.with(|c| c.borrow().clone())
    } else {
        CURRENT_SYSTEM.lock().unwrap().clone()
    }
}

fn pick(system: Option<&BiddingSystem>) -> Option<BiddingSystem> {
    match system {
        Some(s) => Some(s.clone()),
        None => current_system(),
    }
}

pub fn _sys_has(system: Option<&BiddingSystem>, flag: &str) -> bool {
    pick(system).is_some_and(|s| s.has(flag))
}

pub fn _strong_club_sys(system: Option<&BiddingSystem>) -> bool {
    pick(system).is_some_and(|s| s.strong_open_call == "1C")
}

pub fn _real_calls<'a>(bids: &'a [(Seat, Bid)], seat: Seat) -> Vec<&'a Bid> {
    bids.iter().filter(|(s, b)| *s == seat && !b.is_pass).map(|(_, b)| b).collect()
}

fn cuebid_rank(s: Suit) -> i64 {
    match s {
        CLUBS => 0,
        DIAMONDS => 1,
        HEARTS => 2,
        SPADES => 3,
        _ => 4,
    }
}

fn is_major(s: Option<Suit>) -> bool {
    matches!(s, Some(HEARTS) | Some(SPADES))
}

pub fn _p21_preference(state: &AuctionState, opener: Seat, system: Option<&BiddingSystem>) -> bool {
    if !(SW.GF_P21_PREF && _strong_club_sys(system)) {
        return false;
    }
    let resp = seat_partner(opener);
    if state.bids.iter().any(|(s, b)| *s != opener && *s != resp && !b.is_pass) {
        return false;
    }
    let (o, r) = (_real_calls(&state.bids, opener), _real_calls(&state.bids, resp));
    if o.len() != 2 || r.len() != 2 {
        return false;
    }
    let (op, r1, o2, r2) = (o[0], r[0], o[1], r[1]);
    if !(op.level == 1 && is_major(op.suit)) {
        return false;
    }
    let Some((_, first)) = state.bids.iter().find(|(s, _)| *s == resp) else { return false };
    if first.is_pass {
        return false;
    }
    let (op_suit, r1_suit) = (op.suit.unwrap(), r1.suit);
    let Some(r1s) = r1_suit else { return false };
    if !(r1.level == 2 && r1s != NOTRUMP && r1s != op_suit && cuebid_rank(r1s) < cuebid_rank(op_suit)) {
        return false;
    }
    let Some(o2s) = o2.suit else { return false };
    if o2.level != 2 {
        return false;
    }
    let cheapest = if o2s == NOTRUMP {
        3
    } else if o2s != op_suit && o2s != r1s && cuebid_rank(o2s) < cuebid_rank(op_suit) {
        2
    } else {
        return false;
    };
    r2.suit == Some(op_suit) && r2.level == cheapest && !r2.alert
}

pub fn _weak_minor_transfer(opening: Option<&Bid>, b: &Bid) -> bool {
    let sy = current_system();
    match opening {
        Some(o) => {
            o.level == 1 && o.suit == Some(NOTRUMP) && b.level == 3 && b.suit == Some(CLUBS)
                && sy.is_some_and(|s| s.has("nt.minor_transfer_3c_for_diamonds"))
        }
        None => false,
    }
}

pub fn _plays_transfers(system: Option<&BiddingSystem>, nt_level: i64) -> bool {
    let Some(s) = system else { return true };
    if s.raw_rules.items.is_empty() {
        return true;
    }
    let pre = if nt_level == 1 { "nt.transfers" } else { "nt2.transfers" };
    s.raw_rules.keys().any(|k| k.starts_with(pre))
}

fn tail_from<T>(v: &[T], start: i64) -> &[T] {
    let n = v.len() as i64;
    let i = if start < 0 { (n + start).max(0) } else { start.min(n) };
    &v[i as usize..]
}

pub fn _bergen_raise_first(state: &AuctionState, ctx: &AuctionContext, idx4: i64) -> Result<bool, String> {
    let Some(op) = ctx.opening_bid.as_ref().filter(|op| op.level == 1 && is_major(op.suit)) else { return Ok(false) };
    let Some(opener) = ctx.opener_seat else { return Err("AttributeError: 'NoneType' object has no attribute 'partner'".into()) };
    let r = _real_calls(&state.bids, seat_partner(opener));
    if !(!r.is_empty() && r[0].level == 3 && matches!(r[0].suit, Some(CLUBS) | Some(DIAMONDS)) && r[0].alert) {
        return Ok(false);
    }
    let after = _real_calls(tail_from(&state.bids, idx4 + 1), opener);
    Ok(after.len() == 1 && after[0].level == 3 && after[0].suit == op.suit)
}

pub fn _suit_at_4_after_strong_2c_nt(state: &AuctionState, ctx: &AuctionContext, idx_4nt: i64) -> Result<bool, String> {
    let Some(op) = ctx.opening_bid.as_ref().filter(|op| op.level == 2 && op.suit == Some(CLUBS) && op.alert) else { return Ok(false) };
    let _ = op;
    let Some(opener) = ctx.opener_seat else { return Err("AttributeError: 'NoneType' object has no attribute 'partner'".into()) };
    let side = [opener, seat_partner(opener)];
    let n = state.bids.len() as i64;
    let end = if idx_4nt < 0 { (n + idx_4nt).max(0) } else { idx_4nt.min(n) } as usize;
    let head = &state.bids[..end];
    let last_nt = head
        .iter()
        .enumerate()
        .filter(|(_, (s, b))| *s == opener && b.suit == Some(NOTRUMP) && !b.is_pass && !b.is_double && !b.is_redouble)
        .map(|(i, _)| i)
        .last();
    let Some(i) = last_nt else { return Ok(false) };
    Ok(head[i + 1..].iter().any(|(s, b)| {
        side.contains(s) && b.level == 4 && b.suit.is_some_and(|x| x != NOTRUMP) && !b.is_pass && !b.is_double && !b.is_redouble
    }))
}

pub fn derive_context(state: &AuctionState, system: Option<&BiddingSystem>) -> Result<AuctionContext, String> {
    let mut ctx = AuctionContext::default();

    for (s, b) in &state.bids {
        if b.is_pass {
            continue;
        }
        ctx.opener_seat = Some(*s);
        ctx.opening_bid = Some(b.clone());
        ctx.opening_was_strong_artificial = b.level == 1 && b.suit == Some(CLUBS) && b.alert;
        break;
    }
    let Some(opener_seat) = ctx.opener_seat else { return Ok(ctx) };

    let partner_of_opener = seat_partner(opener_seat);
    let opener_side = [opener_seat, partner_of_opener];
    let my_side = [state.seat, seat_partner(state.seat)];
    let bids = &state.bids;

    let mut seats_bid_suit: Vec<(Suit, Vec<Seat>)> = Vec::new();
    let mut cuebids_after_trump: Vec<(Seat, Vec<Suit>)> = Vec::new();

    let mut opener_post_first: Vec<(usize, &Bid)> = Vec::new();
    let mut opener_first_seen = false;

    let mut first_4nt_idx: Option<usize> = None;
    let mut p21_pref: Option<bool> = None;
    let mut fallback_natural = false;
    for (idx, (_, b)) in bids.iter().enumerate() {
        if b.level == 4 && b.suit == Some(NOTRUMP) && !b.is_pass {
            first_4nt_idx = Some(idx);
            break;
        }
    }

    let pass_x_xx = |b: &Bid| b.is_pass || b.is_double || b.is_redouble;

    for (idx, (s, b)) in bids.iter().enumerate() {
        let s = *s;
        if s == opener_seat && !pass_x_xx(b) && first_4nt_idx.is_none_or(|f| idx < f) {
            if !opener_first_seen {
                opener_first_seen = true;
            } else {
                opener_post_first.push((idx, b));
            }
        }
        if first_4nt_idx.is_some_and(|f| idx >= f) {
            continue;
        }
        if pass_x_xx(b) {
            continue;
        }

        if !ctx.gf_established
            && ctx.opening_was_strong_artificial
            && s == partner_of_opener
            && my_side.contains(&s)
            && b.suit == Some(NOTRUMP)
            && opener_post_first.is_empty()
            && !bids[..idx].iter().any(|(ps, pb)| *ps == s && !pb.is_pass)
        {
            ctx.gf_established = true;
        }

        let bsuit = match b.suit {
            None | Some(NOTRUMP) => continue,
            Some(x) => x,
        };
        if !my_side.contains(&s) {
            continue;
        }

        if !b.alert {
            ctx.fallback_last_suit = Some(bsuit);
            fallback_natural = true;
        } else if !fallback_natural {
            ctx.fallback_last_suit = Some(bsuit);
        }

        if ctx.trump.is_none() && is_major(Some(bsuit)) {
            let prior_seats: &[Seat] = seats_bid_suit.iter().find(|(k, _)| *k == bsuit).map(|(_, v)| v.as_slice()).unwrap_or(&[]);
            if !prior_seats.is_empty() && !prior_seats.contains(&s) {
                let prior_levels: Vec<i64> =
                    bids[..idx].iter().filter(|(ps, pb)| my_side.contains(ps) && pb.suit == Some(bsuit) && !pb.is_pass).map(|(_, pb)| pb.level).collect();
                let min_prior = prior_levels.iter().copied().min().unwrap_or(1);
                let mut mech = if b.level - min_prior >= 2 { TrumpMechanism::JumpRaise } else { TrumpMechanism::DirectRaise };
                if s == opener_seat && opener_post_first.len() == 1 && opener_post_first[0].0 == idx {
                    mech = TrumpMechanism::RebidAgreement;
                }
                ctx.trump = Some(TrumpAgreement { suit: bsuit, level: b.level, mechanism: mech, setter: s, bid_index: idx });
                if mech == TrumpMechanism::JumpRaise {
                    ctx.slam_zone_entered = b.level >= 4;
                }
            }
        }

        match seats_bid_suit.iter_mut().find(|(k, _)| *k == bsuit) {
            Some((_, v)) => {
                if !v.contains(&s) {
                    v.push(s);
                }
            }
            None => seats_bid_suit.push((bsuit, vec![s])),
        }

        if !ctx.gf_established {
            if p21_pref.is_none() {
                p21_pref = Some(_p21_preference(state, opener_seat, system));
            }
            let ob = ctx.opening_bid.clone();
            if let Some(op) = &ob {
                if op.level == 1
                    && is_major(op.suit)
                    && s == partner_of_opener
                    && opener_post_first.is_empty()
                    && b.level == 2
                    && b.suit != op.suit
                    && p21_pref != Some(true)
                {
                    ctx.gf_established = true;
                }
            }

            if let Some(op) = &ob {
                if op.level == 1
                    && !matches!(op.suit, None | Some(NOTRUMP))
                    && s == partner_of_opener
                    && opener_post_first.is_empty()
                    && b.level == 2
                    && cuebid_rank(bsuit) > cuebid_rank(op.suit.unwrap())
                    && !bids[..idx].iter().any(|(s2, x)| !opener_side.contains(s2) && !x.is_pass)
                    && _sys_has(system, "resp.jump_shift_strong")
                {
                    ctx.gf_established = true;
                }
            }

            if let Some(op) = &ob {
                if op.level == 1
                    && s == partner_of_opener
                    && opener_post_first.is_empty()
                    && b.suit != op.suit
                    && b.level >= 3
                    && b.alert
                    && !_weak_minor_transfer(Some(op), b)
                    && !(SW.BERGEN_NOT_GF && b.level == 3 && is_major(op.suit) && matches!(b.suit, Some(CLUBS) | Some(DIAMONDS)))
                {
                    ctx.gf_established = true;
                }
            }

            if ctx.opening_was_strong_artificial
                && s == partner_of_opener
                && opener_post_first.is_empty()
                && !(b.level == 1 && b.suit == Some(DIAMONDS))
            {
                ctx.gf_established = true;
            }

            if let Some(op) = &ob {
                if op.level == 2
                    && op.suit == Some(CLUBS)
                    && op.alert
                    && s == partner_of_opener
                    && opener_post_first.is_empty()
                    && !(b.level == 2 && b.suit == Some(DIAMONDS))
                {
                    ctx.gf_established = true;
                }
            }
        }

        if let Some(tr) = &ctx.trump {
            if bsuit != tr.suit && bsuit != NOTRUMP && (b.level >= 4 || (b.level >= 3 && bsuit != tr.suit)) {
                match cuebids_after_trump.iter_mut().find(|(k, _)| *k == s) {
                    Some((_, v)) => v.push(bsuit),
                    None => cuebids_after_trump.push((s, vec![bsuit])),
                }
                ctx.slam_zone_entered = true;
            }
        }
    }

    if ctx.trump.is_none() && ctx.opening_bid.is_some() && my_side.contains(&opener_seat) {
        let op = ctx.opening_bid.clone().unwrap();
        let opener_major = if op.level == 1 && is_major(op.suit) { op.suit } else { None };
        if let Some(om) = opener_major {
            for (idx, (s, b)) in bids.iter().enumerate() {
                let s = *s;
                if s == partner_of_opener && b.suit == Some(NOTRUMP) && b.level == 2 && b.alert {
                    ctx.trump = Some(TrumpAgreement { suit: om, level: 2, mechanism: TrumpMechanism::Jacoby2nt, setter: s, bid_index: idx });
                    let ours_after: Vec<&(Seat, Bid)> = bids[idx + 1..].iter().filter(|(s2, b2)| (*s2 == opener_seat || *s2 == s) && !b2.is_pass).collect();
                    let signed_off = SW.GF_P2NT_RAISE
                        && _sys_has(system, "resp.major.2nt_three_card_raise")
                        && ours_after.last().is_some_and(|(ls, lb)| *ls == opener_seat && lb.level == 3 && lb.suit == Some(om));
                    if !signed_off {
                        ctx.gf_established = true;
                        ctx.slam_zone_entered = true;
                    }
                    break;
                }
            }
        }
    }

    if ctx.trump.is_none() && ctx.opening_bid.is_some() {
        let op = ctx.opening_bid.clone().unwrap();
        let opener_major = if op.level == 1 && is_major(op.suit) { op.suit } else { None };
        if let Some(om) = opener_major {
            for (idx, (s, b)) in bids.iter().enumerate() {
                let s = *s;
                if s == partner_of_opener
                    && b.alert
                    && b.level >= 3
                    && b.suit.is_some_and(|x| x != NOTRUMP && x != om)
                    && !(SW.BERGEN_NOT_GF && b.level == 3 && matches!(b.suit, Some(CLUBS) | Some(DIAMONDS)))
                {
                    ctx.trump = Some(TrumpAgreement { suit: om, level: b.level, mechanism: TrumpMechanism::Splinter, setter: s, bid_index: idx });
                    ctx.gf_established = true;
                    break;
                }
            }
        }
    }

    ctx.opener_rebid_nt = opener_post_first.iter().any(|(_, b)| b.suit == Some(NOTRUMP));

    if !cuebids_after_trump.is_empty() {
        ctx.controls_shown = cuebids_after_trump;
    }

    {
        let op = ctx.opening_bid.clone().unwrap();
        if op.suit == Some(NOTRUMP) && (op.level == 1 || op.level == 2) && my_side.contains(&opener_seat) {
            let first = bids.iter().find(|(s, b)| *s == partner_of_opener && !pass_x_xx(b)).map(|(_, b)| b);
            if let Some(r) = first {
                if r.suit == Some(CLUBS) && r.level == op.level + 1 {
                    ctx.convention = Some("STAYMAN".into());
                } else if !_plays_transfers(pick(system).as_ref(), op.level) {
                } else if (r.suit == Some(DIAMONDS) && r.level == op.level + 1) || (r.suit == Some(HEARTS) && r.level == op.level + 1) {
                    ctx.convention = Some("JACOBY_TRANSFER".into());
                } else if op.level == 1 && r.level == 4 && matches!(r.suit, Some(DIAMONDS) | Some(HEARTS)) && r.alert {
                    ctx.convention = Some("JACOBY_TRANSFER".into());
                }
            }
        }
    }

    if ctx.convention.is_none() && first_4nt_idx.is_none() {
        let mut partnership_suits_bid: Vec<Suit> = Vec::new();
        let mut last_partner_bid_idx: Option<usize> = None;
        for (idx, (s, b)) in bids.iter().enumerate() {
            if !my_side.contains(s) || pass_x_xx(b) {
                continue;
            }
            let Some(bs) = b.suit.filter(|&x| x != NOTRUMP) else { continue };
            if !partnership_suits_bid.contains(&bs) {
                partnership_suits_bid.push(bs);
            }
            if *s == partner_of_opener {
                last_partner_bid_idx = Some(idx);
            }
        }
        if let Some(lp) = last_partner_bid_idx {
            let lpb = &bids[lp].1;
            let mut before: Vec<Suit> = Vec::new();
            for (s_, b_) in &bids[..lp] {
                if my_side.contains(s_) && !b_.is_pass {
                    if let Some(x) = b_.suit.filter(|&x| x != NOTRUMP) {
                        if !before.contains(&x) {
                            before.push(x);
                        }
                    }
                }
            }
            if partnership_suits_bid.len() == 4
                && lpb.suit.is_some_and(|x| partnership_suits_bid.contains(&x))
                && lpb.level >= 2
                && before.len() == 3
                && !(SW.GF_BERGEN_FSF && _bergen_raise_first(state, &ctx, lp as i64)?)
            {
                ctx.convention = Some("FOURTH_SUIT_FORCING".into());
                ctx.gf_established = true;
            }
        }
    }

    let op = ctx.opening_bid.clone().unwrap();
    if !ctx.gf_established
        && op.level == 1
        && !matches!(op.suit, None | Some(NOTRUMP))
        && !bids.iter().any(|(s, b)| !my_side.contains(s) && !b.is_pass)
    {
        let resp: Vec<(usize, &Bid)> = bids.iter().enumerate().filter(|(_, (s, b))| *s == partner_of_opener && !pass_x_xx(b)).map(|(i, (_, b))| (i, b)).collect();
        let nat = |x: Option<Suit>| !matches!(x, None | Some(NOTRUMP));
        if resp.len() == 2
            && !resp[0].1.alert
            && resp[0].1.level == 1
            && nat(resp[0].1.suit)
            && resp[1].1.level == 3
            && nat(resp[1].1.suit)
            && resp[1].1.suit != op.suit
            && resp[1].1.suit != resp[0].1.suit
            && !(SW.A1_NOT_RAISE && bids[..resp[1].0].iter().any(|(s, b)| *s == opener_seat && b.suit == resp[1].1.suit))
        {
            let (idx3, b3) = resp[1];
            let prior: Vec<&Bid> = bids[..idx3].iter().map(|(_, b)| b).filter(|b| !pass_x_xx(b) && b.suit.is_some()).collect();
            if let Some(pc) = prior.last() {
                let r3 = cuebid_rank(b3.suit.unwrap());
                let rpc = cuebid_rank(pc.suit.unwrap());
                let min_lvl = pc.level + if r3 > rpc { 0 } else { 1 };
                if b3.level == min_lvl {
                    ctx.gf_established = true;
                }
            }
        }
    }

    for (idx, (s, b)) in bids.iter().enumerate() {
        let s = *s;
        if pass_x_xx(b) {
            continue;
        }
        if !(b.level == 4 && b.suit == Some(CLUBS)) {
            continue;
        }
        if s != partner_of_opener {
            continue;
        }
        if !(op.suit == Some(NOTRUMP) && op.level <= 3) {
            break;
        }
        if op.level == 3 && _sys_has(system, "open.3nt.gambling") {
            break;
        }
        let opp_acted = bids[..idx].iter().any(|(s_, b_)| !opener_side.contains(s_) && !pass_x_xx(b_));
        if opp_acted {
            break;
        }
        if bids[..idx].iter().any(|(s_, b_)| *s_ == s && !pass_x_xx(b_)) {
            break;
        }
        ctx.last_4c_is_gerber = true;
        ctx.last_4c_bidder = Some(s);
        ctx.convention = Some("GERBER".into());
        break;
    }

    if ctx.slam_zone_entered {
        ctx.forcing = ForcingContext::SlamForce;
    } else if ctx.gf_established {
        ctx.forcing = ForcingContext::GameForce;
    } else {
        let opps_acted = bids.iter().any(|(s, b)| !my_side.contains(s) && !b.is_pass);
        if opps_acted {
            ctx.forcing = ForcingContext::Competitive;
        } else if !opener_post_first.is_empty() && !matches!(op.suit, None | Some(NOTRUMP)) {
            let r = opener_post_first[0].1;
            if r.level == 2
                && !matches!(r.suit, None | Some(NOTRUMP))
                && r.suit != op.suit
                && cuebid_rank(r.suit.unwrap()) > cuebid_rank(op.suit.unwrap())
            {
                ctx.forcing = ForcingContext::ForcingOneRound;
            }
        }
    }

    ctx.captain = Some(opener_seat);
    if let Some(tr) = &ctx.trump {
        if tr.setter == partner_of_opener && matches!(tr.mechanism, TrumpMechanism::Splinter | TrumpMechanism::Jacoby2nt) {
            ctx.captain = Some(partner_of_opener);
        }
    }
    if let (Some(bidder), true) = (ctx.last_4nt_bidder, ctx.last_4nt_is_rkc) {
        ctx.captain = Some(bidder);
    }

    if let Some(f) = first_4nt_idx {
        ctx.last_4nt_bidder = Some(bids[f].0);
        ctx.slam_zone_entered = true;
        let mut prev_natural_nt = false;
        for k in (0..f).rev() {
            let pb = &bids[k].1;
            if pass_x_xx(pb) {
                continue;
            }
            prev_natural_nt = pb.suit == Some(NOTRUMP);
            break;
        }
        if ctx.trump.is_none() && ctx.fallback_last_suit.is_none() {
            ctx.last_4nt_is_quantitative = true;
        } else if ctx.trump.is_none()
            && ctx.opener_rebid_nt
            && !ctx.opening_was_strong_artificial
            && !(SW.STRONG_2C_4NT_RKC && _suit_at_4_after_strong_2c_nt(state, &ctx, f as i64)?)
        {
            ctx.last_4nt_is_quantitative = true;
        } else if ctx.trump.is_none() && prev_natural_nt {
            ctx.last_4nt_is_quantitative = true;
        } else {
            ctx.last_4nt_is_rkc = true;
        }
    }

    Ok(ctx)
}

pub const FNS: &[(&str, Fun)] = &[];

pub fn trump_set_via(state: &AuctionState) -> Result<Option<TrumpAgreement>, String> {
    Ok(derive_context(state, None)?.trump)
}
