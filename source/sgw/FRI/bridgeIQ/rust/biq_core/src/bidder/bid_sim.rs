// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::side_systems::{self, SysArg};
use crate::bidder_base::{self as bb, evaluate_hand, parse_auction, AuctionState, HandEval};
use crate::bidding_systems::{get_system, BiddingSystem};
use crate::dds::{self, DdTable};
use crate::models::{seat_is_ns, seat_next, seat_partner, suit_to_char, Bid, Card, Hand, Seat, Suit, Vulnerability, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use iq_common::pyrandom::PyRandom;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use crate::ovcell::{OvCell, SwVal};
use std::sync::{LazyLock, Mutex, OnceLock};

type R<T> = Result<T, String>;

pub const LEARNED_STUB: &str = "learned_infer not ported yet";

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok()
}
fn env_s(k: &str, d: &str) -> String {
    env(k).unwrap_or_else(|| d.to_string())
}
fn env_f(k: &str, d: f64) -> f64 {
    env(k).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(d)
}
fn env_i(k: &str, d: i64) -> i64 {
    env(k).and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(d)
}

#[derive(Clone)]
pub struct Sw {
    pub n_samples: i64,
    pub budget: f64,
    pub margin: f64,
    pub stall: i64,
    pub t_min: f64,
    pub keep_action: bool,
    pub sim_slam_mode: String,
    pub sim_slam: bool,
    pub sim_slam_min: f64,
    pub sim_slam_ask: bool,
    pub sim_pm: bool,
    pub down_noise: bool,
    pub down_noise_def: bool,
    pub dbl_risk: String,
    pub alert_gate: String,
    pub learned_bid: String,
    pub learned_bid_pool: i64,
    pub learned_bid_alpha: f64,
    pub penx: String,
    pub penx_hcp: i64,
    pub penx_dt: f64,
    pub penx_bar: Vec<f64>,
    pub penx_esc: f64,
    pub sim_save: i64,
    pub sim_game: bool,
    pub sim_game_min: f64,
    pub sampler_system: String,
}

pub const MIN_SAMPLES: usize = 12;

pub fn penx_letters(v: &str) -> String {
    let v = v.trim().to_lowercase();
    if v.is_empty() || v == "0" {
        String::new()
    } else if v == "1" {
        "hfunrckst".to_string()
    } else {
        v
    }
}

pub static SW: OvCell<Sw> = OvCell::new(|| {
    let sim_slam_mode = env_s("BIQ_SIM_SLAM", "auto");
    let dn = env_s("BIQ_SIM_DOWN_NOISE", "0");
    let bar = {
        let s = env_s("BIQ_SIM_PENX_BAR", "4,4");
        let parsed: Result<Vec<f64>, _> = s.split(',').map(|x| x.trim().parse::<f64>()).collect();
        match parsed {
            Ok(mut v) => {
                v.truncate(2);
                v
            }
            Err(_) => vec![4.0, 4.0],
        }
    };
    Sw {
        n_samples: env_i("BIQ_BID_SIM_SAMPLES", 64),
        budget: env_f("BIQ_BID_SIM_BUDGET", 6.0),
        margin: env_f("BIQ_BID_SIM_MARGIN", 0.8),
        stall: env_i("BIQ_SAMPLER_STALL", 300),
        t_min: env_f("BIQ_BID_SIM_TMIN", 2.0),
        keep_action: env_s("BIQ_SIM_KEEP_ACTION", "1") == "1",
        sim_slam: sim_slam_mode != "0",
        sim_slam_mode,
        sim_slam_min: env_f("BIQ_SIM_SLAM_MIN", 30.0),
        sim_slam_ask: env_s("BIQ_SIM_SLAM_ASK", "1") == "1",
        sim_pm: env_s("BIQ_SIM_PM", "0") == "1",
        down_noise: dn == "1",
        down_noise_def: dn == "def",
        dbl_risk: env_s("BIQ_SIM_DBL_RISK", "0"),
        alert_gate: env_s("BIQ_SIM_ALERT_GATE", "comp"),
        learned_bid: env_s("BIQ_LEARNED_BID", "off").trim().to_lowercase(),
        learned_bid_pool: env_i("BIQ_LEARNED_BID_POOL", 8),
        learned_bid_alpha: env_f("BIQ_LEARNED_BID_ALPHA", 1.0),
        penx: penx_letters(&env_s("BIQ_SIM_PENX", "0")),
        penx_hcp: env_i("BIQ_SIM_PENX_HCP", 6),
        penx_dt: env_f("BIQ_SIM_PENX_DT", 2.0),
        penx_bar: bar,
        penx_esc: env_f("BIQ_SIM_PENX_ESC", 0.5),
        sim_save: env("BIQ_SIM_SAVE").map(|v| if v.is_empty() { 0 } else { v.trim().parse::<i64>().unwrap_or(0) }).unwrap_or(0),
        sim_game: env_s("BIQ_SIM_GAME", "0") == "1",
        sim_game_min: env_f("BIQ_SIM_GAME_MIN", 22.0),
        sampler_system: env_s("BIQ_SAMPLER_SYSTEM", "table").trim().to_lowercase(),
    }
});

pub fn set_switch(name: &str, v: &SwVal) -> Result<(), String> {
    let mut s: Sw = SW.get().clone();
    match name {
        "N_SAMPLES" => s.n_samples = v.i(name)?,
        "BUDGET" => s.budget = v.f(name)?,
        "MARGIN" => s.margin = v.f(name)?,
        "STALL" => s.stall = v.i(name)?,
        "T_MIN" => s.t_min = v.f(name)?,
        "KEEP_ACTION" => s.keep_action = v.b(name)?,
        "SIM_SLAM_MODE" => s.sim_slam_mode = v.s(name)?,
        "SIM_SLAM" => s.sim_slam = v.b(name)?,
        "SIM_SLAM_MIN" => s.sim_slam_min = v.f(name)?,
        "SIM_SLAM_ASK" => s.sim_slam_ask = v.b(name)?,
        "SIM_PM" => s.sim_pm = v.b(name)?,
        "DOWN_NOISE" => s.down_noise = v.b(name)?,
        "DOWN_NOISE_DEF" => s.down_noise_def = v.b(name)?,
        "DBL_RISK" => s.dbl_risk = v.s(name)?,
        "ALERT_GATE" => s.alert_gate = v.s(name)?,
        "LEARNED_BID" => s.learned_bid = v.s(name)?,
        "LEARNED_BID_POOL" => s.learned_bid_pool = v.i(name)?,
        "LEARNED_BID_ALPHA" => s.learned_bid_alpha = v.f(name)?,
        "PENX" => s.penx = v.s(name)?,
        "PENX_HCP" => s.penx_hcp = v.i(name)?,
        "PENX_DT" => s.penx_dt = v.f(name)?,
        "PENX_BAR" => s.penx_bar = v.l(name)?,
        "PENX_ESC" => s.penx_esc = v.f(name)?,
        "SIM_SAVE" => s.sim_save = v.i(name)?,
        "SIM_GAME" => s.sim_game = v.b(name)?,
        "SIM_GAME_MIN" => s.sim_game_min = v.f(name)?,
        "SAMPLER_SYSTEM" => s.sampler_system = v.s(name)?,
        other => return Err(format!("no such bid_sim switch: {other}")),
    }
    SW.set(s);
    Ok(())
}

pub const SWITCH_NAMES: [&str; 27] = ["N_SAMPLES", "BUDGET", "MARGIN", "STALL", "T_MIN", "KEEP_ACTION", "SIM_SLAM_MODE", "SIM_SLAM", "SIM_SLAM_MIN", "SIM_SLAM_ASK", "SIM_PM", "DOWN_NOISE", "DOWN_NOISE_DEF", "DBL_RISK", "ALERT_GATE", "LEARNED_BID", "LEARNED_BID_POOL", "LEARNED_BID_ALPHA", "PENX", "PENX_HCP", "PENX_DT", "PENX_BAR", "PENX_ESC", "SIM_SAVE", "SIM_GAME", "SIM_GAME_MIN", "SAMPLER_SYSTEM"];

static ENABLED: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(env_s("BIQ_BID_SIM", "1") == "1"));

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn _slam_on(system: &BiddingSystem) -> bool {
    if !SW.sim_slam {
        return false;
    }
    if SW.sim_slam_mode == "auto" && system.strong_open_call == "1C" {
        return false;
    }
    true
}

pub static SLAM_STATS: [AtomicI64; 3] = [AtomicI64::new(0), AtomicI64::new(0), AtomicI64::new(0)];
pub static PENX_STATS: [AtomicI64; 2] = [AtomicI64::new(0), AtomicI64::new(0)];
pub static GAME_STATS: [AtomicI64; 3] = [AtomicI64::new(0), AtomicI64::new(0), AtomicI64::new(0)];
fn bump(a: &AtomicI64) {
    a.fetch_add(1, Ordering::Relaxed);
}

#[derive(Clone, Debug)]
pub struct TraceRec {
    pub cands: Vec<String>,
    pub unexplained: bool,
    pub ess: Option<f64>,
    pub scores: Vec<(String, Vec<Vec<f64>>)>,
}
pub static PENX_TRACE: Mutex<Option<Vec<TraceRec>>> = Mutex::new(None);

pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

pub fn psum(xs: &[f64]) -> f64 {
    let mut f = 0.0f64;
    let mut c = 0.0f64;
    for &x in xs {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    if c != 0.0 && c.is_finite() {
        f += c;
    }
    f
}

fn sq(x: f64) -> f64 {
    x.powf(2.0)
}

pub fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5A827999u32),
                1 => (b ^ c ^ d, 0x6ED9EBA1),
                2 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

const SUITS: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];
const HCP: [i64; 13] = [4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const IMPTAB: [i64; 24] = [20, 50, 90, 130, 170, 220, 270, 320, 370, 430, 500, 600, 750, 900, 1100, 1300, 1500, 1750, 2000, 2250, 2500, 3000, 3500, 4000];
const ORDER: [Suit; 5] = [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP];
const SEATS: [Seat; 4] = [0, 1, 2, 3];

fn order_index(s: Suit) -> usize {
    ORDER.iter().position(|&x| x == s).unwrap_or(99)
}

fn strain_str(s: Option<Suit>) -> &'static str {
    match s {
        Some(SPADES) => "S",
        Some(HEARTS) => "H",
        Some(DIAMONDS) => "D",
        Some(CLUBS) => "C",
        Some(NOTRUMP) => "NT",
        _ => "?",
    }
}

pub fn _imp(diff: f64) -> i64 {
    let a = diff.abs();
    let mut n = 0;
    for &t in IMPTAB.iter() {
        if a >= t as f64 {
            n += 1;
        } else {
            break;
        }
    }
    if diff >= 0.0 { n } else { -n }
}

pub fn _key(b: &Bid) -> String {
    if b.is_pass {
        return "P".into();
    }
    if b.is_double {
        return "X".into();
    }
    if b.is_redouble {
        return "XX".into();
    }
    format!("{}{}", b.level, strain_str(b.suit))
}

fn is_call(b: &Bid) -> bool {
    !(b.is_pass || b.is_double || b.is_redouble)
}

pub fn _hand_of(cards: &[u8]) -> Hand {
    Hand { cards: cards.iter().map(|&c| Card::from_code52(c)).collect() }
}
pub fn _code(c: &Card) -> u8 {
    c.suit * 13 + c.rank
}

fn sl(e: &HandEval, s: Option<Suit>) -> i64 {
    match s {
        Some(x) if (x as usize) < 4 => e.suit_lengths[x as usize],
        _ => 0,
    }
}

fn side_sys<'a>(seat: Seat, system: &'a BiddingSystem) -> Cow<'a, BiddingSystem> {
    if !side_systems::active() {
        return Cow::Borrowed(system);
    }
    Cow::Owned(side_systems::for_seat(seat, Some(system)).unwrap())
}
pub fn _side_sys(seat: Seat, system: &BiddingSystem) -> BiddingSystem {
    side_sys(seat, system).into_owned()
}

fn legal(state: &AuctionState, b: &Bid) -> bool {
    bb::is_legal_bid(Some(b), state.seat, &state.bids).unwrap_or(false)
}

pub fn duplicate_score(level: i64, suit: Suit, tricks: i64, vul: bool, dbl: i64) -> i64 {
    let need = level + 6;
    if tricks >= need {
        let per = if suit == CLUBS || suit == DIAMONDS { 20 } else { 30 };
        let mult = [1, 2, 4][dbl as usize];
        let trick_pts = (per * level + if suit == NOTRUMP { 10 } else { 0 }) * mult;
        let mut s = trick_pts + if trick_pts >= 100 { if vul { 500 } else { 300 } } else { 50 };
        if level == 6 {
            s += if vul { 750 } else { 500 };
        }
        if level == 7 {
            s += if vul { 1500 } else { 1000 };
        }
        if dbl != 0 {
            s += [50, 50, 100][dbl as usize];
            s += (tricks - need) * if vul { 200 } else { 100 } * dbl;
        } else {
            s += (tricks - need) * per;
        }
        return s;
    }
    let down = need - tricks;
    if dbl == 0 {
        return -down * if vul { 100 } else { 50 };
    }
    let pen = if vul { 200 + 300 * (down - 1) } else { 100 + 200 * (down - 1).min(2) + 300 * (down - 3).max(0) };
    -pen * dbl
}

pub fn _side_vul(vul: Vulnerability, seat: Seat) -> bool {
    vul == Vulnerability::Both || (vul == Vulnerability::NS && seat_is_ns(seat)) || (vul == Vulnerability::EW && !seat_is_ns(seat))
}

pub type Con = Option<(i64, Suit, Seat, i64)>;

pub fn final_contract(auction: &[Bid], dealer: Seat) -> Con {
    let mut seat = dealer;
    let mut last: Option<(i64, Option<Suit>)> = None;
    let mut last_seat = dealer;
    let mut dbl = 0;
    let mut first: Vec<((bool, Option<Suit>), Seat)> = Vec::new();
    for b in auction {
        if b.is_double {
            dbl = 1;
        } else if b.is_redouble {
            dbl = 2;
        } else if !b.is_pass {
            last = Some((b.level, b.suit));
            last_seat = seat;
            dbl = 0;
            let k = (seat_is_ns(seat), b.suit);
            if !first.iter().any(|(kk, _)| *kk == k) {
                first.push((k, seat));
            }
        }
        seat = seat_next(seat);
    }
    let (lvl, su) = last?;
    let k = (seat_is_ns(last_seat), su);
    let decl = first.iter().find(|(kk, _)| *kk == k).map(|(_, s)| *s)?;
    Some((lvl, su.unwrap_or(NOTRUMP), decl, dbl))
}

const NOISE: [(i64, f64); 3] = [(-1, 0.2), (0, 0.6), (1, 0.2)];
const NOISE_DOWN: [(i64, f64); 5] = [(-2, 0.02), (-1, 0.12), (0, 0.48), (1, 0.27), (2, 0.11)];

pub fn _exp_score(level: i64, suit: Suit, t: i64, vul: bool, dbl: i64, noise: bool, down: bool) -> f64 {
    if !noise {
        return duplicate_score(level, suit, t, vul, dbl) as f64;
    }
    let dist: &[(i64, f64)] = if (SW.down_noise || down) && t < level + 6 { &NOISE_DOWN } else { &NOISE };
    let terms: Vec<f64> = dist.iter().map(|&(d, p)| p * duplicate_score(level, suit, (t + d).min(13).max(0), vul, dbl) as f64).collect();
    psum(&terms)
}

fn tab_get(tab: &DdTable, seat: Seat, suit: Suit) -> Option<i64> {
    if (suit as usize) < 5 { tab[seat as usize][suit as usize].map(|x| x as i64) } else { None }
}

pub fn robust_result(contract: Con, tab: &DdTable, vulnerability: Vulnerability, noise: bool, competent_ns: Option<bool>, risk: &str, down: Option<bool>) -> R<f64> {
    let down = down.unwrap_or(SW.down_noise_def);
    let Some((level, suit, decl, dbl)) = contract else { return Ok(0.0) };
    let decl_ns = seat_is_ns(decl);
    let t = tab_get(tab, decl, suit).ok_or("KeyError")?;
    let v = _side_vul(vulnerability, decl);
    if competent_ns == Some(decl_ns) {
        let mut sc = _exp_score(level, suit, t, v, dbl, noise, down);
        if dbl == 1 && (risk == "esc" || risk == "1") {
            let mine: Vec<Seat> = SEATS.iter().copied().filter(|&s| seat_is_ns(s) == decl_ns).collect();
            for &st in ORDER.iter() {
                if st == suit {
                    continue;
                }
                let lvl = if order_index(st) > order_index(suit) { level } else { level + 1 };
                if lvl > 7 {
                    continue;
                }
                for &d in &mine {
                    let Some(tt) = tab_get(tab, d, st) else { continue };
                    let alt = _exp_score(lvl, st, tt, v, 0, noise, false).min(_exp_score(lvl, st, tt, v, 1, noise, false));
                    if alt > sc {
                        sc = alt;
                    }
                }
            }
        }
        return Ok(if decl_ns { sc } else { -sc });
    }
    let decl_score = if dbl == 0 || (dbl == 1 && (risk == "roll" || risk == "1")) {
        let plain = _exp_score(level, suit, t, v, 0, noise, false);
        let doubled = _exp_score(level, suit, t, v, 1, noise, false);
        plain.min(doubled)
    } else {
        _exp_score(level, suit, t, v, dbl, noise, false)
    };
    let defenders: Vec<Seat> = SEATS.iter().copied().filter(|&s| seat_is_ns(s) != decl_ns).collect();
    let dv = _side_vul(vulnerability, defenders[0]);
    let mut best_def = -decl_score;
    for &st in ORDER.iter() {
        let lvl = if order_index(st) > order_index(suit) { level } else { level + 1 };
        if lvl > 7 {
            continue;
        }
        for &d in &defenders {
            let Some(tt) = tab_get(tab, d, st) else { continue };
            let sc = _exp_score(lvl, st, tt, dv, 0, noise, false).min(_exp_score(lvl, st, tt, dv, 1, noise, false));
            if sc > best_def {
                best_def = sc;
            }
        }
    }
    Ok(if !decl_ns { best_def } else { -best_def })
}

pub fn _over(auction: &[Bid]) -> bool {
    let n = auction.len();
    if n >= 4 && auction[n - 4..].iter().all(|b| b.is_pass) {
        return true;
    }
    n >= 4 && auction[n - 3..].iter().all(|b| b.is_pass) && auction[..n - 3].iter().any(|b| !b.is_pass)
}

pub fn _alert_blocks(state: &AuctionState, k: usize, s: Seat) -> bool {
    let g = SW.alert_gate.as_str();
    if g == "off" {
        return false;
    }
    if g == "any" {
        return true;
    }
    if g == "comp" {
        let pd = seat_partner(state.seat);
        return !state.bids.iter().any(|(s2, b2)| *s2 != state.seat && *s2 != pd && !b2.is_pass);
    }
    if g == "comp2" {
        return !_contested_comp2(state);
    }
    let later = state.bids[k + 1..].iter().any(|(s2, b2)| *s2 == s && !b2.is_pass);
    if later {
        return false;
    }
    if g == "partner" {
        return s == seat_partner(state.seat);
    }
    true
}

pub fn _contested_comp2(state: &AuctionState) -> bool {
    let pd = seat_partner(state.seat);
    let ours = |s: Seat| s == state.seat || s == pd;
    let mut last: Option<(Seat, &Bid)> = None;
    for (s2, b2) in &state.bids {
        if b2.is_pass {
            continue;
        }
        if !ours(*s2) && !((b2.is_double || b2.is_redouble) && last.is_some_and(|(ls, lb)| ours(ls) && lb.alert)) {
            return true;
        }
        last = Some((*s2, b2));
    }
    false
}

pub fn should_simulate(state: &AuctionState, rule_bid: &Bid, _system: &BiddingSystem) -> bool {
    if state.opener_seat.is_none() {
        return false;
    }
    if rule_bid.alert {
        return false;
    }
    let why = rule_bid.explanation.to_lowercase();
    if CONVENTIONAL.iter().any(|k| why.contains(&k.to_lowercase())) {
        return false;
    }
    let pd = seat_partner(state.seat);
    let ours = |s: Seat| s == state.seat || s == pd;
    for (k, (s, b)) in state.bids.iter().enumerate() {
        if !is_call(b) {
            continue;
        }
        if ours(*s) && b.alert && _alert_blocks(state, k, *s) {
            return false;
        }
        if ours(*s) && b.suit == Some(NOTRUMP) && b.level >= 4 {
            return false;
        }
    }
    if state.last_level >= 6 {
        return false;
    }
    let partner_opened = state.opener_seat == Some(pd);
    if partner_opened && state.my_bids.is_empty() && !state.opp_overcalled {
        return false;
    }
    match super::nb_l34b::_partner_was_forcing(state) {
        Ok(true) | Err(_) => return false,
        Ok(false) => {}
    }
    if super::nb_l0::_slam_already_explored(state) {
        return false;
    }
    true
}

pub const CONVENTIONAL: &[&str] = &[
    "after partner's forcing pass",
    "rho bid again, partner silent",
    "partner's second x is takeout",
    "take out partner's double",
    "reopening 1nt (11-14)",
    ": reopening, ",
    "partner's takeout x of 1nt",
    "strong 1c, partner's x of",
    "(partner's 3-level overcall)",
    "after my game raise (",
    "kokish: 3h, heart support",
    "kokish: hearts and ",
    "balancing x of their 1",
    "1s-2c: ",
    ": four of their ",
    "(strong 1c)",
    "kokish 2h: hearts or",
    "overcall over weak 2d: ",
    "leaping michaels 4",
    "at the three level",
    "): x, 5-7 hcp",
    "x, 5-7 hcp, short in theirs",
    "advance partner's x of their strong 1c",
    "accept partner's jump after my negative x",
    "six-card suit, four of their",
    "x of their 1nt overcall",
    " over their x: ",
    " over their 1nt: ",
    "pass their 1nt: ",
    "after partner's 3",
    "over their jump: ",
    "4nt rkc for ",
    "jump shift over the forcing 1nt",
    "probe for 3nt over partner's 3",
    "major over partner's new 3",
    "three trumps over their bid, ",
    "over their overcall",
    "reopening with a six-card ",
    "forcing auction, no pass at the three level",
    "cue-bid after my negative x",
    "of theirs: no penalty pass",
    "ask after my 2nt limit raise",
    "preemptive jump raise of the overcall: ",
    "stayman after 1c-1h-1nt",
    "weak jump overcall: six ",
    "for partner's overcall over their 4",
    "for 3nt (after my probe)",
    "partner's 3h probe",
    "partner's 3s probe",
    "answering the 3h probe",
    "no stopper for 3nt (partner's probe)",
    "four-card raise, ",
    "too weak for a negative x at the two level",
    "back to my four-card major over partner's second x",
    "and shortness over their 4",
    "partner's 3h was competitive",
    "partner's 3s was competitive",
    "trumps and shortness",
    "negative x, 8+ hcp, no clear positive",
    "invitational raise after 1d-1",
    "invitation after 1d-1",
    "after partner's forcing jump",
    "over partner's forcing jump after my 1nt",
    "over the weak two: six ",
    "seven-card suit over partner's preempt",
    "over their 4h: ",
    "over their 4s: ",
    "balancing: no x of their",
    "kokish: 2nt, big balanced",
    "precision 2d-2nt relay",
    "stayman: five-card",
    "(stayman",
    "is a cue below game",
    "in competition after my negative x",
    "hcp, no shortness",
    "pass the weak two: misfit",
    "three trumps opposite a six-card major",
    ": four h and five",
    ": four s and five",
    "competitive jump raise (4 trumps",
    "with values: ",
    "seven-card side suit,",
    "seven-card major, ",
    "-card suit, short in their",
    "rkc",
    "blackwood",
    "keycard",
    "key card",
    "king",
    "gerber",
    "cuebid",
    "cue-bid",
    "cue bid",
    "control",
    "asking",
    "relay",
    "stayman",
    "transfer",
    "jacoby",
    "lebensohl",
    "michaels",
    "landy",
    "ghestem",
    "unusual",
    "kokish",
    "drury",
    "bergen",
    "truscott",
    "splinter",
    "smolen",
    "new minor",
    "fourth-suit",
    "fourth suit",
    "nmf",
    "puppet",
    "waiting",
    "strong, artificial",
    "strong artificial",
    "quant",
    "grand",
    "slam",
    "super-accept",
    "negative double",
    "responsive",
    "support double",
    "ucb",
    "unassuming",
    "sandwich",
    "forcing",
    "their strong 1c",
    "2nt-3s",
    "both minors",
    "three-suiter",
    "for partner's takeout x",
    "cue of theirs",
    "behind them",
    "preference to partner's first suit",
    "instead of a takeout double",
    "no raise to the",
    "accept the invitation (",
    "passed-hand limit raise",
    "Stayman over 1C-1H-1NT",
    "Stayman answer",
    "after Stayman",
    "(Stayman first)",
    "2NT inquiry (feature ask), balanced",
    "over the forcing 1NT",
    "opposite 18-19",
    "opposite the jump rebid",
    "preference, doubleton",
    "Pass 1NT: 5-3-3-2 minimum",
    "over the double: 4-card major",
    "over the double: 5-card major",
    "(partner's both majors)",
    "both majors (5+S, 4+H)",
    "opener chose the major",
    "natural over the balanced 1H",
    "Cue raise: ",
    "opposite the cue raise",
    "accept the cue raise",
    "six-card suit over their 1NT, to play",
    "balanced with four clubs",
    "game try after the raise (",
    "control, fit for partner's",
    "slam try after opener's jump raise",
    "No weak jump overcall",
    "Pass the raise: 4 trumps",
    "weak 5-5",
    "weak two-suiter",
    "weak, six-card suit over 1NT",
    "weak, five of partner's minor",
    "checkback over the 2NT rebid",
    "Checkback answer",
    "four trumps opposite the weak two",
    "seven-card weak two, partner raised",
];

static REFPROG: OnceLock<Value> = OnceLock::new();

pub fn refprog_enabled() -> bool {
    env_s("BIQ_OPP_MODEL", "biq") == "refprog"
}

fn refprog_table(data_dir: &Path) -> &'static Value {
    REFPROG.get_or_init(|| {
        std::fs::read_to_string(data_dir.join("refprog_call_profiles.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .unwrap_or_else(|| Value::Object(Default::default()))
    })
}

pub fn refprog_context(prefix_keys: &[String], dealer_value: i64, seat_value: i64) -> Vec<String> {
    let rel = ["M", "L", "P", "R"];
    let mut out = Vec::new();
    let mut s = dealer_value;
    for k in prefix_keys {
        out.push(format!("{}:{}", rel[((s - seat_value).rem_euclid(4)) as usize], k));
        s = (s + 1) % 4;
    }
    out
}

pub fn refprog_keys(ctx: &[String], call: &str) -> Vec<(&'static str, String)> {
    let nonpass: Vec<&String> = ctx.iter().filter(|t| !t.ends_with(":P")).collect();
    let mine: Vec<&str> = nonpass.iter().filter(|t| t.starts_with("M:")).map(|t| &t[2..]).collect();
    let part: Vec<&str> = nonpass.iter().filter(|t| t.starts_with("P:")).map(|t| &t[2..]).collect();
    let opp: Vec<&str> = nonpass.iter().filter(|t| t.starts_with('L') || t.starts_with('R')).map(|t| &t[2..]).collect();
    let cu = if opp.is_empty() { "u" } else { "c" };
    let role = if nonpass.is_empty() {
        format!("open@{}", ctx.len())
    } else if !mine.is_empty() {
        format!("rebid:{}:{}:{}", mine[0], part.last().copied().unwrap_or("-"), cu)
    } else if !part.is_empty() {
        format!("resp:{}:{}", part[0], cu)
    } else {
        format!("ovc:{}:{}", opp.last().copied().unwrap_or(""), opp.len())
    };
    let np: Vec<&str> = nonpass.iter().map(|s| s.as_str()).collect();
    vec![
        ("K1", format!("{} => {}", ctx.join(" "), call)),
        ("K2", format!("{} => {}", np.join(" "), call)),
        ("K3", format!("{} => {}", role, call)),
    ]
}

const MIN_N: [(&str, i64); 3] = [("K1", 6), ("K2", 6), ("K3", 10)];

pub fn refprog_profile(data_dir: &Path, ctx: &[String], call: &str) -> Option<&'static Value> {
    let t = refprog_table(data_dir);
    for (lvl, k) in refprog_keys(ctx, call) {
        if let Some(p) = t.get(&k) {
            let n = p.get("n").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let need = MIN_N.iter().find(|(l, _)| *l == lvl).unwrap().1;
            if n >= need as f64 {
                return Some(p);
            }
        }
    }
    None
}

pub fn refprog_fits(p: &Value, hcp: i64, lens: &[i64; 4]) -> bool {
    let slack = 1;
    let g = |v: &Value, i: usize| v.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0);
    let h = &p["hcp"];
    let (lo, hi) = (g(h, 0), g(h, 1));
    if (hcp as f64) < lo - slack as f64 || (hcp as f64) > hi + slack as f64 {
        return false;
    }
    for i in 0..4 {
        let (a, b) = (g(&p["len"][i], 0), g(&p["len"][i], 1));
        if (lens[i] as f64) < a || (lens[i] as f64) > b {
            return false;
        }
    }
    true
}

pub fn _refprog_bad(data_dir: &Path, dealer: Seat, auction: &[Bid], idx: usize, seat: Seat, actual: &Bid, cards: &[u8]) -> Option<i64> {
    let keys: Vec<String> = auction[..idx].iter().map(_key).collect();
    let ctx = refprog_context(&keys, dealer as i64, seat as i64);
    let p = refprog_profile(data_dir, &ctx, &_key(actual))?;
    let mut lens = [0i64; 4];
    for &x in cards {
        lens[(x / 13) as usize] += 1;
    }
    let hcp: i64 = cards.iter().map(|&x| HCP[(x % 13) as usize]).sum();
    Some(if refprog_fits(p, hcp, &lens) { 0 } else { 1 })
}

pub type Layout = [Vec<u8>; 4];

#[derive(Clone, Debug)]
pub struct Lim {
    pub hcp_min: i64,
    pub hcp_max: i64,
    pub suit_len: Vec<(i64, (i64, i64))>,
}

type CKey = (Seat, Vec<u8>);
fn ckey(seat: Seat, cards: &[u8]) -> CKey {
    let mut v = cards.to_vec();
    v.sort();
    (seat, v)
}

#[derive(Clone, Debug, Default)]
pub struct SamplerInfo {
    pub level: f64,
    pub ess: Option<f64>,
}

pub struct Sampler<'a> {
    dd: &'a Path,
    system: &'a BiddingSystem,
    rng: &'a mut PyRandom,
    deadline: f64,
    stall: i64,
    me: Seat,
    dealer: Seat,
    vul: Vulnerability,
    auction: Vec<Bid>,
    pub hidden: Vec<Seat>,
    unknown: Vec<u8>,
    calls: [Vec<(usize, Bid)>; 4],
    cache: HashMap<CKey, i64>,
    nofit: HashSet<CKey>,
    opp_model: bool,
    limits: [Option<Lim>; 4],
    pub level: f64,
    pub ess: Option<f64>,
}

impl<'a> Sampler<'a> {
    pub fn new(dd: &'a Path, state: &AuctionState, hand: &Hand, system: &'a BiddingSystem, rng: &'a mut PyRandom, deadline: f64, stall: Option<i64>) -> Sampler<'a> {
        let me = state.seat;
        let hidden: Vec<Seat> = SEATS.iter().copied().filter(|&s| s != me).collect();
        let mine: HashSet<u8> = hand.cards.iter().map(_code).collect();
        let unknown: Vec<u8> = (0..52u8).filter(|c| !mine.contains(c)).collect();
        let auction: Vec<Bid> = state.bids.iter().map(|(_, b)| b.clone()).collect();
        let mut calls: [Vec<(usize, Bid)>; 4] = Default::default();
        let mut seat = state.dealer;
        for (i, b) in auction.iter().enumerate() {
            if hidden.contains(&seat) {
                calls[seat as usize].push((i, b.clone()));
            }
            seat = seat_next(seat);
        }
        let mut s = Sampler {
            dd,
            system,
            rng,
            deadline,
            stall: stall.unwrap_or(SW.stall),
            me,
            dealer: state.dealer,
            vul: state.vulnerability,
            auction,
            hidden,
            unknown,
            calls,
            cache: HashMap::new(),
            nofit: HashSet::new(),
            opp_model: refprog_enabled(),
            limits: Default::default(),
            level: 0.0,
            ess: None,
        };
        s.limits = s._learned_limits();
        s
    }

    pub fn info(&self) -> SamplerInfo {
        SamplerInfo { level: self.level, ess: self.ess }
    }

    fn _learned_limits(&mut self) -> [Option<Lim>; 4] {
        let written = self._soft_limits();
        let mut out: [Option<Lim>; 4] = Default::default();
        for seat in self.hidden.clone() {
            if self.calls[seat as usize].is_empty() {
                continue;
            }
            let mut hits: Vec<Vec<u8>> = Vec::new();
            let mut tries = 0;
            while hits.len() < 60 && tries < 2500 && now() < self.deadline {
                tries += 1;
                let unknown = self.unknown.clone();
                let cards = self.rng.sample(&unknown, 13);
                if self._fits(seat, &cards) {
                    hits.push(cards);
                }
            }
            if hits.len() >= 12 {
                let mut hcps: Vec<i64> = hits.iter().map(|h| h.iter().map(|&c| HCP[(c % 13) as usize]).sum()).collect();
                hcps.sort();
                let lens: Vec<Vec<i64>> = (0..4).map(|sv| hits.iter().map(|h| h.iter().filter(|&&c| (c / 13) as usize == sv).count() as i64).collect()).collect();
                out[seat as usize] = Some(Lim {
                    hcp_min: hcps[0],
                    hcp_max: *hcps.last().unwrap(),
                    suit_len: (0..4).map(|sv| (sv as i64, (*lens[sv].iter().min().unwrap(), *lens[sv].iter().max().unwrap()))).collect(),
                });
            } else if let Some(w) = &written[seat as usize] {
                out[seat as usize] = Some(w.clone());
            }
        }
        out
    }

    fn _soft_limits(&self) -> [Option<Lim>; 4] {
        let board = super::auction_inference::Board {
            dealer: self.dealer,
            vulnerability: self.vul,
            auction: self.auction.clone(),
            tricks: vec![],
            current_trick: None,
        };
        let cons = super::auction_inference::infer_constraints(&board, Some(self.system));
        let mut out: [Option<Lim>; 4] = Default::default();
        for &s in &self.hidden {
            let c = &cons[s as usize];
            out[s as usize] = Some(Lim { hcp_min: c.hcp_min, hcp_max: c.hcp_max, suit_len: c.suit_len.clone() });
        }
        out
    }

    fn _soft(&self, seat: Seat, cards: &[u8]) -> f64 {
        let Some(c) = &self.limits[seat as usize] else { return 0.0 };
        let hcp: i64 = cards.iter().map(|&x| HCP[(x % 13) as usize]).sum();
        let mut v = (c.hcp_min - hcp).max(0) + (hcp - c.hcp_max).max(0);
        if !c.suit_len.is_empty() {
            let mut lens = [0i64; 4];
            for &x in cards {
                lens[(x / 13) as usize] += 1;
            }
            for &(sv, (lo, hi)) in &c.suit_len {
                let l = lens[sv as usize];
                v += (lo - l).max(0) + (l - hi).max(0);
            }
        }
        v as f64
    }

    fn bid_for(&self, seat: Seat, e: &HandEval, idx: usize) -> R<Bid> {
        let st = parse_auction(seat, self.dealer, &self.auction[..idx], self.vul);
        crate::fixes::without_bid_24r2(|| super::nb_top::decide_bid(self.dd, &st, e, &side_sys(seat, self.system), None))
    }

    fn _mismatch(&mut self, seat: Seat, cards: &[u8]) -> i64 {
        let key = ckey(seat, cards);
        if let Some(&g) = self.cache.get(&key) {
            return g;
        }
        let mut e: Option<HandEval> = None;
        let mut bad = 0;
        let opp_q = self.opp_model && seat != self.me && seat != seat_partner(self.me);
        let calls = self.calls[seat as usize].clone();
        for (idx, actual) in &calls {
            if opp_q {
                if let Some(q) = _refprog_bad(self.dd, self.dealer, &self.auction, *idx, seat, actual, cards) {
                    bad += q;
                    continue;
                }
            }
            if e.is_none() {
                e = Some(evaluate_hand(&_hand_of(cards)));
            }
            match self.bid_for(seat, e.as_ref().unwrap(), *idx) {
                Err(_) => {
                    bad += 1;
                    continue;
                }
                Ok(b) => {
                    if _key(&b) != _key(actual) {
                        bad += 1;
                    }
                }
            }
        }
        self.cache.insert(key, bad);
        bad
    }

    fn _fits(&mut self, seat: Seat, cards: &[u8]) -> bool {
        let key = ckey(seat, cards);
        if let Some(&g) = self.cache.get(&key) {
            return g == 0;
        }
        if self.nofit.contains(&key) {
            return false;
        }
        let mut e: Option<HandEval> = None;
        let opp_q = self.opp_model && seat != self.me && seat != seat_partner(self.me);
        let calls = self.calls[seat as usize].clone();
        for (idx, actual) in &calls {
            if opp_q {
                if let Some(q) = _refprog_bad(self.dd, self.dealer, &self.auction, *idx, seat, actual, cards) {
                    if q != 0 {
                        self.nofit.insert(key);
                        return false;
                    }
                    continue;
                }
            }
            if e.is_none() {
                e = Some(evaluate_hand(&_hand_of(cards)));
            }
            match self.bid_for(seat, e.as_ref().unwrap(), *idx) {
                Err(_) => {
                    self.nofit.insert(key);
                    return false;
                }
                Ok(b) => {
                    if _key(&b) != _key(actual) {
                        self.nofit.insert(key);
                        return false;
                    }
                }
            }
        }
        self.cache.insert(key, 0);
        true
    }

    fn _weight_mism(&self, seat: Seat, m: i64) -> f64 {
        (if seat == seat_partner(self.me) { 3.0 } else { 1.0 }) * m as f64
    }

    fn _deal(&mut self) -> Layout {
        let mut cards = self.unknown.clone();
        self.rng.shuffle(&mut cards);
        let mut out: Layout = Default::default();
        for (i, &s) in self.hidden.iter().enumerate() {
            out[s as usize] = cards[13 * i..13 * (i + 1)].to_vec();
        }
        out
    }

    fn _swap(&mut self, hands: &mut Layout) -> (Seat, Seat, usize, usize) {
        let hidden = self.hidden.clone();
        let ab = self.rng.sample(&hidden, 2);
        let (a, b) = (ab[0], ab[1]);
        let i = self.rng.randrange(0, 13) as usize;
        let j = self.rng.randrange(0, 13) as usize;
        let t = hands[a as usize][i];
        hands[a as usize][i] = hands[b as usize][j];
        hands[b as usize][j] = t;
        (a, b, i, j)
    }

    fn unswap(hands: &mut Layout, a: Seat, b: Seat, i: usize, j: usize) {
        let t = hands[a as usize][i];
        hands[a as usize][i] = hands[b as usize][j];
        hands[b as usize][j] = t;
    }

    fn _seat_cost(&mut self, seat: Seat, cards: &[u8]) -> (f64, f64) {
        let m = self._mismatch(seat, cards);
        (self._weight_mism(seat, m), self._soft(seat, cards))
    }

    pub fn _find_start(&mut self) -> Option<(Layout, f64)> {
        let mut best: Option<(Layout, f64)> = None;
        for restart in 0..6usize {
            let sw = [0.5, 0.5, 0.25, 0.0, 0.0, 0.0][restart];
            let mut hands = self._deal();
            let mut cost: [(f64, f64); 4] = [(0.0, 0.0); 4];
            for x in self.hidden.clone() {
                cost[x as usize] = self._seat_cost(x, &hands[x as usize]);
            }
            let mut exact = psum(&self.hidden.iter().map(|&x| cost[x as usize].0).collect::<Vec<_>>());
            let mut soft = psum(&self.hidden.iter().map(|&x| cost[x as usize].1).collect::<Vec<_>>());
            let mut temp = 1.0f64;
            let (mut best_here, mut since) = (exact, 0i64);
            for _step in 0..1500 {
                if exact == 0.0 && (soft <= 2.0 || sw == 0.0) {
                    break;
                }
                if now() > self.deadline {
                    break;
                }
                if self.stall != 0 {
                    if exact < best_here {
                        best_here = exact;
                        since = 0;
                    } else {
                        since += 1;
                        if since > self.stall {
                            break;
                        }
                    }
                }
                let (a, b, i, j) = self._swap(&mut hands);
                let ca = self._seat_cost(a, &hands[a as usize].clone());
                let cb = self._seat_cost(b, &hands[b as usize].clone());
                let e2 = exact - cost[a as usize].0 - cost[b as usize].0 + ca.0 + cb.0;
                let s2 = soft - cost[a as usize].1 - cost[b as usize].1 + ca.1 + cb.1;
                let old = exact * 4.0 + soft * sw;
                let new = e2 * 4.0 + s2 * sw;
                if new <= old || self.rng.random() < ((old - new) / temp).exp() {
                    exact = e2;
                    soft = s2;
                    cost[a as usize] = ca;
                    cost[b as usize] = cb;
                } else {
                    Self::unswap(&mut hands, a, b, i, j);
                }
                temp = (temp * 0.995).max(0.05);
            }
            if best.is_none() || exact < best.as_ref().unwrap().1 {
                best = Some((hands.clone(), exact));
            }
            if exact == 0.0 || now() > self.deadline {
                break;
            }
            if self.stall != 0 && restart >= 3 {
                break;
            }
        }
        best
    }

    pub fn sample(&mut self, n: usize) -> Vec<Layout> {
        let Some((mut hands, level)) = self._find_start() else { return vec![] };
        self.level = level;
        let mut exact_of = [0.0f64; 4];
        for x in self.hidden.clone() {
            exact_of[x as usize] = self._seat_cost(x, &hands[x as usize].clone()).0;
        }
        let mut exact = psum(&self.hidden.iter().map(|&x| exact_of[x as usize]).collect::<Vec<_>>());
        let mut out: Vec<Layout> = Vec::new();
        let thin = 10;
        let mut steps = 0;
        while out.len() < n && now() < self.deadline {
            let (a, b, i, j) = self._swap(&mut hands);
            let ma = self._mismatch(a, &hands[a as usize].clone());
            let ea = self._weight_mism(a, ma);
            let mb = self._mismatch(b, &hands[b as usize].clone());
            let eb = self._weight_mism(b, mb);
            let e2 = exact - exact_of[a as usize] - exact_of[b as usize] + ea + eb;
            if e2 > level {
                Self::unswap(&mut hands, a, b, i, j);
            } else {
                exact = e2;
                exact_of[a as usize] = ea;
                exact_of[b as usize] = eb;
            }
            steps += 1;
            if steps % thin == 0 {
                out.push(hands.clone());
            }
        }
        out
    }
}

fn learned_available() -> bool {
    let dir = env("BIQ_LEARNED_INFER_DIR").unwrap_or_else(|| format!("{}/bridge_data/learned_infer", env_s("HOME", "")));
    Path::new(&dir).join("model.npz").exists()
}

pub fn _layouts(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, rng: &mut PyRandom, deadline: f64, n: usize) -> R<(Vec<Layout>, SamplerInfo)> {
    let mut sampler = Sampler::new(dd, state, hand, system, rng, deadline, None);
    if (SW.learned_bid == "weight" || SW.learned_bid == "sample") && learned_available() {
        return Err(LEARNED_STUB.to_string());
    }
    let out = sampler.sample(n);
    Ok((out, sampler.info()))
}

fn px(c: char) -> bool {
    SW.penx.contains(c)
}

pub fn _strong_artificial(state: &AuctionState, system: Option<&BiddingSystem>) -> Vec<usize> {
    let mut out = Vec::new();
    let bids: Vec<(usize, Seat, &Bid)> = state.bids.iter().enumerate().filter(|(_, (_, b))| is_call(b)).map(|(k, (s, b))| (k, *s, b)).collect();
    if bids.is_empty() {
        return out;
    }
    let (k0, s0, b0) = bids[0];
    if s0 == state.seat || s0 == seat_partner(state.seat) {
        return out;
    }
    let strong = match system {
        Some(sy) => _side_sys(s0, sy).strong_open_call.clone(),
        None => "2C".to_string(),
    };
    if _key(b0) != strong {
        return out;
    }
    out.push(k0);
    let resp: Vec<(usize, &Bid)> = bids[1..].iter().filter(|(_, s, _)| *s == seat_partner(s0)).map(|(k, _, b)| (*k, *b)).collect();
    if let Some((k, b)) = resp.first() {
        if b.level == b0.level && b.suit == Some(DIAMONDS) {
            out.push(*k);
        }
    }
    out
}

pub fn _penx_cat(state: &AuctionState, system: Option<&BiddingSystem>) -> &'static str {
    let pd = seat_partner(state.seat);
    let ours = |s: Seat| s == state.seat || s == pd;
    let art = _strong_artificial(state, system);
    let bids: Vec<(usize, Seat, &Bid)> = state.bids.iter().enumerate().filter(|(_, (_, b))| is_call(b) && b.suit.is_some()).map(|(k, (s, b))| (k, *s, b)).collect();
    if bids.is_empty() {
        return "ok";
    }
    let (lk, ls, last) = bids[bids.len() - 1];
    let mut first: Vec<(Suit, Seat)> = Vec::new();
    for &(k, s, b) in &bids {
        let su = b.suit.unwrap();
        if su != NOTRUMP && !first.iter().any(|(x, _)| *x == su) && !art.contains(&k) {
            first.push((su, s));
        }
    }
    let lsuit = last.suit.unwrap();
    if lsuit != NOTRUMP && first.iter().find(|(x, _)| *x == lsuit).is_some_and(|(_, s)| ours(*s)) {
        return "cue";
    }
    if last.level == 4 && lsuit == NOTRUMP {
        return "ask";
    }
    let pseat = seat_partner(ls);
    let side: Vec<(usize, Seat, &Bid)> = bids.iter().filter(|(k, s, _)| !ours(*s) && *k < lk).copied().collect();
    if let Some(&(_, ss, lp)) = side.last() {
        if ss == pseat {
            if lp.suit == Some(NOTRUMP) && (lp.level == 4 || lp.level == 5) {
                return "ask";
            }
            if lp.level == 4 && lp.suit == Some(CLUBS) && lsuit != CLUBS && side.iter().any(|(_, s, b)| *s == ls && b.suit == Some(NOTRUMP)) {
                return "ask";
            }
        }
    }
    if lsuit != NOTRUMP {
        let nat: Vec<(Seat, &Bid)> = side.iter().filter(|(k, _, _)| !art.contains(k)).map(|(_, s, b)| (*s, *b)).collect();
        let escaped = !side.is_empty() && {
            let from = side[side.len() - 1].0 + 1;
            state.bids[from..lk].iter().any(|(s, b)| ours(*s) && b.is_double)
        };
        if !escaped && !nat.iter().any(|(_, b)| b.suit == Some(lsuit)) {
            let theirs = |who: Seat| -> Vec<Suit> {
                let mut v: Vec<Suit> = Vec::new();
                for (s, b) in &nat {
                    if *s == who {
                        if let Some(su) = b.suit {
                            if su != NOTRUMP && !v.contains(&su) {
                                v.push(su);
                            }
                        }
                    }
                }
                v
            };
            let (a, c) = (theirs(pseat), theirs(ls));
            let agreed: Vec<Suit> = a.into_iter().filter(|x| c.contains(x)).collect();
            let rank = last.level * 5 + order_index(lsuit) as i64;
            if agreed.iter().any(|&t| rank < 6 * 5 + order_index(t) as i64) {
                return "ctrl";
            }
        }
    }
    "ok"
}

pub fn _penx_dt(state: &AuctionState, hand: &Hand) -> f64 {
    let st = state.last_non_pass.as_ref().and_then(|(_, b)| b.suit);
    let mut dt = 0.0f64;
    for &s in SUITS.iter() {
        let rk: Vec<u8> = hand.cards.iter().filter(|c| c.suit == s).map(|c| c.rank).collect();
        let n = rk.len() as i64;
        let has = |r: u8| rk.contains(&r);
        if Some(s) == st {
            let hon = rk.iter().filter(|&&r| r == 0 || r == 1 || r == 2).count();
            dt += (has(0) as i64 as f64) + ((has(1) && n >= 2) as i64 as f64) + ((has(2) && n >= 3) as i64 as f64) + (if n >= 4 && hon == 0 { 0.5 } else { 0.0 }) + 0.5 * ((n - 4).max(0) as f64);
        } else {
            dt += (has(0) as i64 as f64) + 0.5 * ((has(1) && n >= 2) as i64 as f64);
        }
    }
    dt
}

pub fn _penx_hand_ok(state: &AuctionState, hand: &Hand) -> bool {
    if px('t') && _penx_dt(state, hand) < SW.penx_dt {
        return false;
    }
    true
}

pub fn _penx_spot(state: &AuctionState, system: Option<&BiddingSystem>) -> bool {
    let pd = seat_partner(state.seat);
    let ours = |s: Seat| s == state.seat || s == pd;
    let mut last: Option<(Seat, &Bid)> = None;
    let mut dbl = false;
    let mut we_bid = false;
    for (s, b) in &state.bids {
        if b.is_pass {
            continue;
        }
        if b.is_double || b.is_redouble {
            dbl = true;
            continue;
        }
        last = Some((*s, b));
        dbl = false;
        we_bid = we_bid || ours(*s);
    }
    let Some((ls, b)) = last else { return false };
    if dbl || ours(ls) {
        return false;
    }
    let Some(su) = b.suit else { return false };
    if !(b.level >= 4 || (b.level == 3 && su == NOTRUMP)) {
        return false;
    }
    if px('r') && (!we_bid || (b.level == 3 && su == NOTRUMP)) {
        return false;
    }
    if px('c') || px('k') {
        let cat = _penx_cat(state, system);
        if (px('c') && cat == "cue") || (px('k') && (cat == "ask" || cat == "ctrl")) {
            return false;
        }
    }
    true
}

pub fn _their_game_stands(state: &AuctionState) -> bool {
    let pd = seat_partner(state.seat);
    let Some((s, b)) = state.bids.iter().rev().find(|(_, b)| !b.is_pass) else { return false };
    if *s == state.seat || *s == pd || b.is_double || b.is_redouble || b.suit.is_none() {
        return false;
    }
    let su = b.suit.unwrap();
    b.level >= 6 || (su == NOTRUMP && b.level >= 3) || ((su == HEARTS || su == SPADES) && b.level >= 4) || ((su == CLUBS || su == DIAMONDS) && b.level >= 5)
}

pub fn _freely_bid_game(state: &AuctionState) -> bool {
    let pd = seat_partner(state.seat);
    let ours = |s: Seat| s == state.seat || s == pd;
    let mut last_bid: Option<(Seat, &Bid)> = None;
    let mut our_max = 0;
    for (s, b) in &state.bids {
        if !is_call(b) || b.suit.is_none() {
            continue;
        }
        last_bid = Some((*s, b));
        if ours(*s) {
            our_max = our_max.max(b.level);
        }
    }
    let Some((s, b)) = last_bid else { return false };
    if ours(s) {
        return false;
    }
    let su = b.suit.unwrap();
    let game = b.level >= 6 || (su == NOTRUMP && b.level >= 3) || ((su == HEARTS || su == SPADES) && b.level >= 4) || ((su == CLUBS || su == DIAMONDS) && b.level >= 5);
    game && our_max <= 2
}

pub fn _partner_mean(dd: &Path, state: &AuctionState, system: &BiddingSystem) -> f64 {
    if let Ok(Some(pv)) = super::partner_model::partner_range(dd, state, &SysArg::Obj(system.clone())) {
        if let Some(m) = pv.get("hcp_mean").and_then(|v| v.as_f64()) {
            return m;
        }
    }
    match super::nb_l34b::_partner_floor_hcp(dd, state, Some(system)) {
        Ok(f) => f as f64 + 2.0,
        Err(_) => 0.0,
    }
}

pub fn _partner_lengths(dd: &Path, state: &AuctionState, system: &BiddingSystem) -> Vec<(Suit, i64)> {
    let mut out: Vec<(Suit, i64)> = super::nb_l0::_partner_suit_lengths(state, Some(system));
    if let Ok(Some(pv)) = super::partner_model::partner_range(dd, state, &SysArg::Obj(system.clone())) {
        for (i, &s) in SUITS.iter().enumerate() {
            let Some(v) = pv.get("len").and_then(|l| l.get(i)).and_then(|x| x.get(1)).and_then(|x| x.as_f64()) else { break };
            let v = v.trunc() as i64;
            match out.iter_mut().find(|(k, _)| *k == s) {
                Some(slot) => slot.1 = slot.1.max(v),
                None => out.push((s, v.max(0))),
            }
        }
    }
    out
}

fn pl_get(plens: &[(Suit, i64)], s: Suit) -> i64 {
    plens.iter().find(|(k, _)| *k == s).map(|(_, v)| *v).unwrap_or(0)
}

pub fn slam_candidates(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem) -> Vec<Bid> {
    if !_slam_on(system) || state.opener_seat.is_none() || state.last_level >= 6 {
        return vec![];
    }
    let pd = seat_partner(state.seat);
    if !state.bids.iter().any(|(s, b)| (*s == state.seat || *s == pd) && is_call(b)) {
        return vec![];
    }
    if super::nb_l0::_slam_already_explored(state) {
        return vec![];
    }
    let e = evaluate_hand(hand);
    let pm = _partner_mean(dd, state, system);
    if (e.hcp as f64) + pm < SW.sim_slam_min {
        return vec![];
    }
    let plens = _partner_lengths(dd, state, system);
    let theirs = &state.suit_bid_by_opps;
    let mut out: Vec<Bid> = Vec::new();
    for &s in SUITS.iter() {
        let mine = sl(&e, Some(s));
        if theirs.contains(&s) && !state.suit_bid_by_partner.contains(&s) && !state.suit_bid_by_me.contains(&s) {
            continue;
        }
        if mine + pl_get(&plens, s) >= 8 || mine >= 7 {
            out.push(bb::bid(6, s, false, &format!("Simulation candidate: 6{}", suit_to_char(s))));
        }
    }
    if (e.hcp as f64) + pm >= SW.sim_slam_min + 2.0 {
        out.push(bb::bid(6, NOTRUMP, false, "Simulation candidate: 6NT"));
    }
    if SW.sim_slam_ask && out.iter().any(|b| b.suit != Some(NOTRUMP) && b.suit.is_some()) {
        out.insert(0, bb::bid(4, NOTRUMP, false, "Simulation candidate: 4NT (ask for keycards)"));
    }
    out.into_iter().filter(|b| legal(state, b)).collect()
}

pub fn candidates(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, rule_bid: &Bid) -> R<Vec<Bid>> {
    let e = evaluate_hand(hand);
    let mut out: Vec<Bid> = vec![rule_bid.clone()];
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(_key(rule_bid));
    let pmin: i64 = if SW.sim_pm { super::nb_l34b::_partner_floor_hcp(dd, state, Some(system)) } else { super::nb_l2::_partner_min_hcp(state, None) }.unwrap_or(0);
    let plens: Vec<(Suit, i64)> = super::nb_l0::_partner_suit_lengths(state, Some(system));
    let mut pmean: Option<f64> = None;
    let penx = !SW.penx.is_empty() && _penx_spot(state, Some(system));
    let penx_no_x = penx && !_penx_hand_ok(state, hand);

    let op = state.opening_bid.as_ref();
    let preempted = op.is_some_and(|op| {
        state.opener_seat == Some(state.seat)
            && op.suit.is_some_and(|s| s != NOTRUMP)
            && (op.level == 3 || (op.level == 2 && op.suit != Some(CLUBS)))
            && state.partner_bids.iter().all(|b| b.is_pass)
    });

    let mut add = |b: Bid, force: bool, out: &mut Vec<Bid>, seen: &mut HashSet<String>, pmean: &mut Option<f64>| {
        let k = _key(&b);
        if seen.contains(&k) || !legal(state, &b) {
            return;
        }
        if preempted && !b.is_pass {
            return;
        }
        if !(b.is_pass || b.is_double) && b.level > (if SW.sim_slam { 6 } else { 5 }) {
            return;
        }
        if !force {
            let ok = (|| -> bool {
                if b.is_pass {
                    return true;
                }
                let game_on_mean = |pmean: &mut Option<f64>| -> bool {
                    if !SW.sim_game {
                        return false;
                    }
                    let su = b.suit;
                    let lv = b.level;
                    let is_game = (su == Some(NOTRUMP) && lv == 3) || (matches!(su, Some(HEARTS) | Some(SPADES)) && lv == 4) || (matches!(su, Some(CLUBS) | Some(DIAMONDS)) && lv == 5);
                    if !is_game {
                        return false;
                    }
                    if pmean.is_none() {
                        *pmean = Some(_partner_mean(dd, state, system));
                    }
                    let need = SW.sim_game_min + if su == Some(NOTRUMP) { 1.0 } else if matches!(su, Some(CLUBS) | Some(DIAMONDS)) { 3.0 } else { 0.0 };
                    let ok = (e.hcp as f64) + pmean.unwrap() >= need;
                    if ok {
                        bump(&GAME_STATS[0]);
                    }
                    ok
                };
                if b.level == 6 && !(b.is_double || b.is_redouble) {
                    return (e.hcp as f64) + _partner_mean(dd, state, system) >= SW.sim_slam_min;
                }
                if b.is_double {
                    if penx && px('h') && e.hcp >= SW.penx_hcp {
                        return true;
                    }
                    return e.hcp >= 10 || (e.hcp >= 8 && pmin >= 10);
                }
                if b.suit == Some(NOTRUMP) {
                    if e.hcp + pmin >= (if b.level >= 3 { 23 } else { 19 }) {
                        return true;
                    }
                    return game_on_mean(pmean);
                }
                let n = sl(&e, b.suit);
                let fit = n + b.suit.map_or(0, |s| pl_get(&plens, s));
                if b.level <= 2 {
                    return n >= 5 || fit >= 8;
                }
                if fit >= b.level + 6 || n >= b.level + 3 || (fit >= 8 && e.hcp + pmin >= 20 + 2 * (b.level - 3)) {
                    return true;
                }
                fit >= 8 && game_on_mean(pmean)
            })();
            if !ok {
                return;
            }
        }
        seen.insert(k);
        out.push(b);
    };

    let rwhy = rule_bid.explanation.to_lowercase();
    let keep_action = SW.keep_action && !rule_bid.is_pass && (rwhy.contains("advance takeout") || (rwhy.contains("overcall") && !rwhy.contains("raise") && !rwhy.contains("rebid")));
    if !keep_action {
        add(bb::passb("Simulation candidate: pass"), false, &mut out, &mut seen, &mut pmean);
    }
    let pd = seat_partner(state.seat);
    let last = state.last_non_pass.as_ref();
    let rule_is_bid = !(rule_bid.is_pass || rule_bid.is_double || rule_bid.is_redouble);
    if let Some((ls, lb)) = last {
        if *ls != state.seat && *ls != pd && !rule_is_bid && !lb.is_double && !lb.is_redouble && ((penx && px('f')) || !_freely_bid_game(state)) && !penx_no_x {
            add(bb::double("Simulation candidate: double"), false, &mut out, &mut seen, &mut pmean);
        }
    }
    let opp_suits = &state.suit_bid_by_opps;
    let mut suits: Vec<Suit> = Vec::new();
    for &s in SUITS.iter() {
        let mine = sl(&e, Some(s));
        if opp_suits.contains(&s) && !state.suit_bid_by_partner.contains(&s) && !state.suit_bid_by_me.contains(&s) {
            continue;
        }
        if pl_get(&plens, s) + mine >= 8 || mine >= 6 || (state.suit_bid_by_me.contains(&s) && mine >= 5) {
            suits.push(s);
        }
    }
    for &s in &suits {
        let lvl = super::nb_l0::_cheapest_level_over_auction(state, s)?;
        let game = if s == HEARTS || s == SPADES { 4 } else { 5 };
        if lvl <= 5 {
            add(bb::bid(lvl, s, false, &format!("Simulation candidate: {}{}", lvl, suit_to_char(s))), false, &mut out, &mut seen, &mut pmean);
        }
        if lvl < game && game <= 5 {
            add(bb::bid(game, s, false, &format!("Simulation candidate: {}{}", game, suit_to_char(s))), false, &mut out, &mut seen, &mut pmean);
        }
    }
    if SW.sim_save != 0 && _their_game_stands(state) {
        for &s in &suits {
            let mine = sl(&e, Some(s));
            if mine + pl_get(&plens, s) < SW.sim_save {
                continue;
            }
            let lvl = super::nb_l0::_cheapest_level_over_auction(state, s)?;
            let game = if s == HEARTS || s == SPADES { 4 } else { 5 };
            let mut lvs = vec![lvl, lvl.max(game)];
            lvs.sort();
            lvs.dedup();
            for lv in lvs {
                if (4..=5).contains(&lv) {
                    add(bb::bid(lv, s, false, &format!("Simulation candidate: {}{} (save)", lv, suit_to_char(s))), true, &mut out, &mut seen, &mut pmean);
                }
            }
        }
    }
    add(bb::bid(3, NOTRUMP, false, "Simulation candidate: 3NT"), false, &mut out, &mut seen, &mut pmean);
    let mut base: Vec<Bid> = out.iter().take(8).cloned().collect();
    for b in slam_candidates(dd, state, hand, system) {
        let k = out.len();
        add(b, false, &mut out, &mut seen, &mut pmean);
        if out.len() > k {
            base.push(out[out.len() - 1].clone());
            bump(&SLAM_STATS[0]);
        }
    }
    Ok(base)
}

pub fn _rollout(state: &AuctionState, system: &BiddingSystem, evals: &[HandEval; 4], first: &Bid, dd: &Path) -> Con {
    let mut auction: Vec<Bid> = state.bids.iter().map(|(_, b)| b.clone()).collect();
    auction.push(first.clone());
    let mut seat = seat_next(state.seat);
    for _ in 0..24 {
        if _over(&auction) {
            break;
        }
        let st = parse_auction(seat, state.dealer, &auction, state.vulnerability);
        let b = (|| -> R<Bid> {
            let b = super::nb_top::decide_bid(dd, &st, &evals[seat as usize], &side_sys(seat, system), None)?;
            bb::legalize_bid(Some(&b), st.seat, &st.bids)
        })()
        .unwrap_or_else(|_| bb::passb(""));
        auction.push(b);
        seat = seat_next(seat);
    }
    final_contract(&auction, state.dealer)
}

pub fn _seed(state: &AuctionState, hand: &Hand) -> u64 {
    let mut ks: Vec<String> = hand.cards.iter().map(|c| format!("{}{:02}", c.suit, c.rank)).collect();
    ks.sort();
    let mut key = ks.join(",");
    key.push('|');
    key.push_str(&state.bids.iter().map(|(_, b)| _key(b)).collect::<Vec<_>>().join(" "));
    key.push_str(&format!("|{}", state.seat));
    u64::from_str_radix(&sha1_hex(key.as_bytes())[..12], 16).unwrap()
}

pub fn _pbn(hands: &Layout) -> String {
    let ranks = b"AKQJT98765432";
    let mut parts = Vec::new();
    for s in SEATS {
        let mut by: [Vec<u8>; 4] = Default::default();
        for &c in &hands[s as usize] {
            by[(c / 13) as usize].push(c % 13);
        }
        let strs: Vec<String> = by
            .iter_mut()
            .map(|x| {
                x.sort();
                x.iter().map(|&r| ranks[r as usize] as char).collect::<String>()
            })
            .collect();
        parts.push(strs.join("."));
    }
    format!("N:{}", parts.join(" "))
}

fn bid_of(chosen: &Bid, explanation: String) -> Bid {
    Bid { level: chosen.level, suit: chosen.suit, is_pass: chosen.is_pass, is_double: chosen.is_double, is_redouble: chosen.is_redouble, explanation, ..Default::default() }
}

fn or_reason(b: &Bid) -> String {
    if b.explanation.is_empty() { "no reason given".to_string() } else { b.explanation.clone() }
}

fn evals_for(hand: &Hand, lay: &Layout, me: Seat) -> [HandEval; 4] {
    let mk = |s: Seat| -> HandEval { if s == me { evaluate_hand(hand) } else { evaluate_hand(&_hand_of(&lay[s as usize])) } };
    [mk(0), mk(1), mk(2), mk(3)]
}

fn dd_tables(layouts: &[Layout], my_cards: &[u8], me: Seat) -> R<Vec<DdTable>> {
    let pbns: Vec<String> = layouts
        .iter()
        .map(|lay| {
            let mut full = lay.clone();
            full[me as usize] = my_cards.to_vec();
            _pbn(&full)
        })
        .collect();
    let refs: Vec<&str> = pbns.iter().map(|s| s.as_str()).collect();
    dds::solve_dd_tables(&refs, [true; 5])
}

pub fn _decide(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, rule_bid: &Bid, budget: f64, cands: Option<Vec<Bid>>) -> R<Bid> {
    let t0 = now();
    let mut rng = PyRandom::new(_seed(state, hand) as u128);
    let mut cands = match cands {
        Some(c) => c,
        None => candidates(dd, state, hand, system, rule_bid)?,
    };
    if cands.len() < 2 {
        return Ok(rule_bid.clone());
    }
    let (layouts, info) = _layouts(dd, state, hand, system, &mut rng, t0 + budget * 3.0, SW.n_samples.max(0) as usize)?;
    let t_lay = now() - t0;
    if layouts.len() < MIN_SAMPLES {
        return Ok(rule_bid.clone());
    }
    let unexplained = info.level > 0.0;
    if unexplained {
        let keep_x = px('u') && _penx_spot(state, Some(system));
        let keep: Vec<usize> = std::iter::once(0).chain((1..cands.len()).filter(|&k| keep_x || !cands[k].is_double)).collect();
        cands = keep.into_iter().map(|k| cands[k].clone()).collect();
        if cands.len() < 2 {
            return Ok(rule_bid.clone());
        }
    }
    let my_cards: Vec<u8> = hand.cards.iter().map(_code).collect();
    let mut results: Vec<Vec<Con>> = Vec::new();
    for lay in &layouts {
        let evals = evals_for(hand, lay, state.seat);
        results.push(cands.iter().map(|c| _rollout(state, system, &evals, c, dd)).collect());
        if now() > t0 + budget * 3.0 {
            break;
        }
    }
    if results.len() < MIN_SAMPLES {
        return Ok(rule_bid.clone());
    }
    let layouts = &layouts[..results.len()];
    let t_roll = now() - t0;
    let tables = dd_tables(layouts, &my_cards, state.seat)?;
    if std::env::var("BIQ_SIM_TIMING").is_ok() {
        eprintln!("sim timing: layouts {:.3} s, rollouts {:.3} s, dds {:.3} s ({} layouts, {} cands)", t_lay, t_roll - t_lay, now() - t0 - t_roll, layouts.len(), cands.len());
    }
    let ours_ns = seat_is_ns(state.seat);
    let nc = cands.len();
    let mut gains = vec![0.0f64; nc];
    let mut per: Vec<Vec<f64>> = vec![vec![]; nc];
    for (row, tab) in results.iter().zip(tables.iter()) {
        let mut scores = Vec::with_capacity(nc);
        for c in row {
            let ns = robust_result(*c, tab, state.vulnerability, true, Some(!ours_ns), &SW.dbl_risk, None)?;
            scores.push(if ours_ns { ns } else { -ns });
        }
        let base = scores[0];
        for (k, sc) in scores.iter().enumerate() {
            let g = _imp(sc - base);
            gains[k] += g as f64;
            per[k].push(g as f64);
        }
    }
    let n = results.len();
    let avg: Vec<f64> = gains.iter().map(|g| g / n as f64).collect();
    let kx: Vec<usize> = (1..nc).filter(|&k| cands[k].is_double).collect();
    if !kx.is_empty() && !SW.penx.is_empty() && _penx_spot(state, Some(system)) && (px('s') || PENX_TRACE.lock().unwrap().is_some()) {
        let sx = _penx_scores(&results, &tables, state, &cands)?;
        if let Some(tr) = PENX_TRACE.lock().unwrap().as_mut() {
            tr.push(TraceRec { cands: cands.iter().map(_key).collect(), unexplained, ess: info.ess, scores: sx.clone() });
        }
        if px('s') {
            return _penx_two_stage(state, rule_bid, &cands, &per, &avg, n, unexplained, info.ess, &sx, kx[0]);
        }
    }
    let mut best = 0usize;
    for k in 1..nc {
        if avg[k] > avg[best] {
            best = k;
        }
    }
    let (mut margin, mut tmin) = (SW.margin, SW.t_min);
    if cands[best].is_double {
        margin = margin.max(2.0);
        tmin = tmin.max(3.0);
    }
    if unexplained {
        margin = margin.max(2.0 * SW.margin);
        tmin = tmin.max(3.0);
    }
    if best == 0 || avg[best] < margin {
        return Ok(rule_bid.clone());
    }
    let xs = &per[best];
    let var = psum(&xs.iter().map(|x| sq(x - avg[best])).collect::<Vec<_>>()) / (std::cmp::max(1, n as i64 - 1)) as f64;
    let mut se = if n > 1 { (var / n as f64).sqrt() } else { f64::INFINITY };
    if let Some(ess) = info.ess {
        if 0.0 < ess && ess < n as f64 {
            se *= (n as f64 / ess).sqrt();
        }
    }
    if se > 0.0 && avg[best] / se < tmin {
        return Ok(rule_bid.clone());
    }
    let chosen = &cands[best];
    Ok(bid_of(
        chosen,
        format!("Simulation: {} gains {:+.1} IMP over the rules' {} on {} hands consistent with the auction (rules: {})", _key(chosen), avg[best], _key(rule_bid), n, or_reason(rule_bid)),
    ))
}

pub fn _penx_scores(results: &[Vec<Con>], tables: &[DdTable], state: &AuctionState, _cands: &[Bid]) -> R<Vec<(String, Vec<Vec<f64>>)>> {
    let ours_ns = seat_is_ns(state.seat);
    let mut out = Vec::new();
    let specs: [(&str, Option<bool>, String); 4] = [("std", None, SW.dbl_risk.clone()), ("down", Some(true), SW.dbl_risk.clone()), ("esc", None, "esc".to_string()), ("escd", Some(true), "esc".to_string())];
    for (name, down, risk) in specs.iter() {
        let mut rows = Vec::new();
        for (row, tab) in results.iter().zip(tables.iter()) {
            let mut sc = Vec::new();
            for c in row {
                let ns = robust_result(*c, tab, state.vulnerability, true, Some(!ours_ns), risk, *down)?;
                let v = if ours_ns { ns } else { -ns };
                sc.push(format!("{:.2}", v).parse::<f64>().unwrap());
            }
            rows.push(sc);
        }
        out.push((name.to_string(), rows));
    }
    Ok(out)
}

fn sx_get<'a>(sx: &'a [(String, Vec<Vec<f64>>)], name: &str) -> &'a Vec<Vec<f64>> {
    &sx.iter().find(|(n, _)| n == name).unwrap().1
}

pub fn _penx_gain(sx: &[(String, Vec<Vec<f64>>)], a: usize, b: usize, scorer: &str, p_esc: f64) -> Vec<f64> {
    let base = sx_get(sx, scorer);
    let mut out: Vec<f64> = base.iter().map(|r| _imp(r[a] - r[b]) as f64).collect();
    if p_esc > 0.0 {
        let esc = sx_get(sx, if scorer == "down" { "escd" } else { "esc" });
        out = out.iter().zip(esc.iter()).map(|(x, r)| (1.0 - p_esc) * x + p_esc * _imp(r[a] - r[b]) as f64).collect();
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn _penx_two_stage(state: &AuctionState, rule_bid: &Bid, cands: &[Bid], per: &[Vec<f64>], avg: &[f64], n: usize, unexplained: bool, ess: Option<f64>, sx: &[(String, Vec<Vec<f64>>)], ix: usize) -> R<Bid> {
    let se_of = |xs: &[f64], m: f64| -> f64 {
        if xs.len() < 2 {
            return f64::INFINITY;
        }
        let v = psum(&xs.iter().map(|x| sq(x - m)).collect::<Vec<_>>()) / (xs.len() - 1) as f64;
        let mut se = (v / xs.len() as f64).sqrt();
        if let Some(e) = ess {
            if 0.0 < e && e < xs.len() as f64 {
                se *= (xs.len() as f64 / e).sqrt();
            }
        }
        se
    };
    let rest: Vec<usize> = (0..cands.len()).filter(|&k| k != ix).collect();
    let mut best = rest[0];
    for &k in &rest[1..] {
        if avg[k] > avg[best] {
            best = k;
        }
    }
    let (mut margin, mut tmin) = (SW.margin, SW.t_min);
    if unexplained {
        margin = margin.max(2.0 * SW.margin);
        tmin = tmin.max(3.0);
    }
    let mut c0 = 0usize;
    if best != 0 && avg[best] >= margin {
        let se = se_of(&per[best], avg[best]);
        if se > 0.0 && avg[best] / se >= tmin {
            c0 = best;
        }
    }
    let g = _penx_gain(sx, ix, c0, if px('d') { "down" } else { "std" }, if px('e') { SW.penx_esc } else { 0.0 });
    let m = psum(&g) / g.len() as f64;
    let se = se_of(&g, m);
    if SW.penx_bar.len() != 2 {
        return Err("ValueError: PENX_BAR".into());
    }
    let (pm, pt) = (SW.penx_bar[0], SW.penx_bar[1]);
    if m >= pm && (se == 0.0 || m / se >= pt) {
        bump(&PENX_STATS[1]);
        let x = &cands[ix];
        return Ok(Bid {
            level: x.level,
            suit: x.suit,
            is_pass: false,
            is_double: true,
            is_redouble: false,
            explanation: format!(
                "Simulation: X gains {:+.1} IMP (SE {:.1}) over {} on {} hands consistent with the auction (penalty double of their game; rules: {})",
                m,
                se,
                _key(&cands[c0]),
                n,
                or_reason(rule_bid)
            ),
            ..Default::default()
        });
    }
    if c0 == 0 {
        return Ok(rule_bid.clone());
    }
    let chosen = &cands[c0];
    Ok(bid_of(
        chosen,
        format!("Simulation: {} gains {:+.1} IMP over the rules' {} on {} hands consistent with the auction (rules: {})", _key(chosen), avg[c0], _key(rule_bid), n, or_reason(rule_bid)),
    ))
}

fn swallow(r: R<Bid>, rule_bid: &Bid) -> R<Bid> {
    match r {
        Ok(b) => Ok(b),
        Err(e) if e.starts_with("learned_infer not ported") => Err(e),
        Err(_) => Ok(rule_bid.clone()),
    }
}

pub fn maybe_penx(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, rule_bid: &Bid, budget: Option<f64>) -> R<Option<Bid>> {
    if !px('n') || !rule_bid.is_pass || !_penx_spot(state, Some(system)) {
        return Ok(None);
    }
    let e = evaluate_hand(hand);
    if e.hcp < SW.penx_hcp || !_penx_hand_ok(state, hand) {
        return Ok(None);
    }
    let x = bb::double("Simulation candidate: double");
    if !legal(state, &x) {
        return Ok(None);
    }
    bump(&PENX_STATS[0]);
    let out = _decide(dd, state, hand, system, rule_bid, budget.unwrap_or(SW.budget), Some(vec![rule_bid.clone(), x]))?;
    if out.is_double {
        bump(&PENX_STATS[1]);
        return Ok(Some(out));
    }
    Ok(None)
}

pub fn maybe_slam(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, rule_bid: &Bid, budget: Option<f64>) -> R<Bid> {
    if !(enabled() && _slam_on(system)) || hand.cards.len() != 13 {
        return Ok(rule_bid.clone());
    }
    let inner = || -> R<Bid> {
        if rule_bid.suit == Some(NOTRUMP) && (rule_bid.level == 4 || rule_bid.level == 5) {
            return Ok(rule_bid.clone());
        }
        if is_call(rule_bid) && rule_bid.level >= 6 {
            return Ok(rule_bid.clone());
        }
        let rk = _key(rule_bid);
        let sc: Vec<Bid> = slam_candidates(dd, state, hand, system).into_iter().filter(|b| _key(b) != rk).collect();
        if sc.is_empty() {
            return Ok(rule_bid.clone());
        }
        bump(&SLAM_STATS[1]);
        let mut cands = vec![rule_bid.clone()];
        cands.extend(sc);
        let out = _decide(dd, state, hand, system, rule_bid, budget.unwrap_or(SW.budget), Some(cands))?;
        if _key(&out) != rk {
            bump(&SLAM_STATS[2]);
        }
        Ok(out)
    };
    swallow(inner(), rule_bid)
}

pub fn maybe_override(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, rule_bid: &Bid, budget: Option<f64>) -> R<Bid> {
    if !enabled() || hand.cards.len() != 13 {
        return Ok(rule_bid.clone());
    }
    let inner = || -> R<Bid> {
        if !should_simulate(state, rule_bid, system) {
            let px_out = if !SW.penx.is_empty() { maybe_penx(dd, state, hand, system, rule_bid, budget)? } else { None };
            if let Some(p) = px_out {
                return Ok(p);
            }
            return maybe_slam(dd, state, hand, system, rule_bid, budget);
        }
        _decide(dd, state, hand, system, rule_bid, budget.unwrap_or(SW.budget), None)
    };
    swallow(inner(), rule_bid)
}

#[derive(Clone, Debug, PartialEq)]
pub struct CallRes {
    pub call: String,
    pub imp: f64,
    pub se: f64,
    pub better: i64,
    pub worse: i64,
    pub contracts: Vec<(String, f64, f64)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Compare {
    pub n: usize,
    pub calls: Vec<CallRes>,
}

pub fn compare_calls(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, calls: &[Bid], n_samples: Option<usize>, budget: f64) -> R<Option<Compare>> {
    let t0 = now();
    let mut rng = PyRandom::new(_seed(state, hand) as u128);
    let ns = match n_samples {
        Some(v) if v != 0 => v,
        _ => SW.n_samples.max(0) as usize,
    };
    let (layouts, _info) = _layouts(dd, state, hand, system, &mut rng, t0 + budget, ns)?;
    if layouts.len() < MIN_SAMPLES {
        return Ok(None);
    }
    let my_cards: Vec<u8> = hand.cards.iter().map(_code).collect();
    let mut results: Vec<Vec<Con>> = Vec::new();
    for lay in &layouts {
        let evals = evals_for(hand, lay, state.seat);
        results.push(calls.iter().map(|c| _rollout(state, system, &evals, c, dd)).collect());
        if now() > t0 + budget {
            break;
        }
    }
    if results.len() < MIN_SAMPLES {
        return Ok(None);
    }
    let layouts = &layouts[..results.len()];
    let tables = dd_tables(layouts, &my_cards, state.seat)?;
    let ours_ns = seat_is_ns(state.seat);
    let nc = calls.len();
    let mut per: Vec<Vec<i64>> = vec![vec![]; nc];
    let mut seen: Vec<Vec<(String, [i64; 2])>> = vec![vec![]; nc];
    for (row, tab) in results.iter().zip(tables.iter()) {
        let mut scores = Vec::new();
        for (k, c) in row.iter().enumerate() {
            let ns = robust_result(*c, tab, state.vulnerability, true, Some(!ours_ns), &SW.dbl_risk, None)?;
            scores.push(if ours_ns { ns } else { -ns });
            let (txt, made) = match c {
                None => ("passed out".to_string(), true),
                Some((lvl, suit, decl, dbl)) => {
                    let strain = if *suit == NOTRUMP { "NT".to_string() } else { suit_to_char(*suit).to_string() };
                    let txt = format!("{}{}{} by {}", lvl, strain, "X".repeat(*dbl as usize), crate::models::seat_to_char(*decl));
                    let made = tab_get(tab, *decl, *suit).ok_or("KeyError")? >= lvl + 6;
                    (txt, made)
                }
            };
            let pos = seen[k].iter().position(|(t, _)| *t == txt);
            let ent = match pos {
                Some(p) => &mut seen[k][p].1,
                None => {
                    seen[k].push((txt, [0, 0]));
                    &mut seen[k].last_mut().unwrap().1
                }
            };
            ent[0] += 1;
            ent[1] += made as i64;
        }
        for (k, sc) in scores.iter().enumerate() {
            per[k].push(_imp(sc - scores[0]));
        }
    }
    let n = results.len();
    let mut out = Compare { n, calls: vec![] };
    for (k, c) in calls.iter().enumerate() {
        let xs = &per[k];
        let m = xs.iter().sum::<i64>() as f64 / n as f64;
        let se = if n > 1 { (psum(&xs.iter().map(|&x| sq(x as f64 - m)).collect::<Vec<_>>()) / (std::cmp::max(1, n as i64 - 1)) as f64 / n as f64).sqrt() } else { 0.0 };
        let mut top: Vec<&(String, [i64; 2])> = seen[k].iter().collect();
        top.sort_by_key(|kv| -kv.1[0]);
        top.truncate(3);
        out.calls.push(CallRes {
            call: _key(c),
            imp: m,
            se,
            better: xs.iter().filter(|&&x| x > 0).count() as i64,
            worse: xs.iter().filter(|&&x| x < 0).count() as i64,
            contracts: top.iter().map(|(t, v)| (t.clone(), v[0] as f64 / n as f64, v[1] as f64 / v[0] as f64)).collect(),
        });
    }
    Ok(Some(out))
}

pub fn compare_text(res: Option<&Compare>, your_call: &str, biq_call: &str) -> String {
    let Some(res) = res else { return "Not enough hands consistent with the auction to compare the two calls.".to_string() };
    let (biq, you) = (&res.calls[0], &res.calls[1]);
    let mut lines: Vec<String> = vec![
        format!("Dealt {} hands for the other three players that fit the auction so far, then bid each on with the computer's rules and scored the contract double dummy.", res.n),
        String::new(),
    ];
    for (lab, c) in [(format!("the computer's {}", biq_call), biq), (format!("your {}", your_call), you)] {
        let cs: Vec<String> = c.contracts.iter().map(|(t, sh, md)| format!("{} {}% (makes {}%)", t, format!("{:.0}", sh * 100.0), format!("{:.0}", md * 100.0))).collect();
        lines.push(format!("After {}: {}", lab, cs.join(", ")));
    }
    let (d, se) = (you.imp, you.se);
    lines.push(String::new());
    let verdict = if d.abs() < 2.0 * se || d.abs() < 0.3 {
        "about the same: the difference is within the simulation's noise"
    } else if d > 0.0 {
        "your call scores better on these hands"
    } else {
        "the computer's call scores better on these hands"
    };
    lines.push(format!("Your {} vs the computer's {}: {:+.1} IMP per deal (\u{b1} {:.1}); better on {}, worse on {} of {} - {}.", your_call, biq_call, d, se, you.better, you.worse, res.n, verdict));
    lines.join("\n")
}

static PLAY_SYSTEM: Mutex<Option<BiddingSystem>> = Mutex::new(None);
static SAYC: Mutex<Option<BiddingSystem>> = Mutex::new(None);

pub fn set_play_system(sys_dir: &Path, name: Option<&str>) {
    let name = env("BIQ_PLAY_SYSTEM").filter(|v| !v.is_empty()).or_else(|| name.filter(|n| !n.is_empty()).map(|s| s.to_string()));
    match name {
        None => *PLAY_SYSTEM.lock().unwrap() = None,
        Some(n) => {
            let s = get_system(sys_dir, &n);
            *PLAY_SYSTEM.lock().unwrap() = Some(s);
        }
    }
}

pub fn play_system(sys_dir: &Path) -> Option<BiddingSystem> {
    if PLAY_SYSTEM.lock().unwrap().is_none() && env("BIQ_PLAY_SYSTEM").is_some_and(|v| !v.is_empty()) {
        set_play_system(sys_dir, None);
    }
    PLAY_SYSTEM.lock().unwrap().clone()
}

pub fn sampler_table() -> bool {
    SW.sampler_system != "sayc"
}

pub fn sampler_system(sys_dir: &Path, given: Option<&BiddingSystem>) -> Option<BiddingSystem> {
    if let Some(g) = given {
        return Some(g.clone());
    }
    if sampler_table() {
        return play_system(sys_dir);
    }
    None
}

pub fn set_table_system_from_prefs(sys_dir: &Path, prefs: Option<&side_systems::Prefs>) {
    if !sampler_table() || prefs.is_none() {
        return;
    }
    let (ns, _ew) = side_systems::side_names_from_prefs(prefs);
    set_play_system(sys_dir, Some(&ns));
}

#[allow(clippy::too_many_arguments)]
pub fn auction_mismatch(dd: &Path, sys_dir: &Path, dealer: Seat, vul: Vulnerability, auction: &[Bid], seat: Seat, cards: &[u8], system: Option<&BiddingSystem>, cache: Option<&mut HashMap<(Seat, Vec<u8>), i64>>, opponent: bool) -> i64 {
    let sys: BiddingSystem = match system.map(|s| side_sys(seat, s).into_owned()).or_else(|| side_systems::for_seat(seat, None)) {
        Some(s) => s,
        None => {
            let mut g = SAYC.lock().unwrap();
            if g.is_none() {
                *g = Some(get_system(sys_dir, "SAYC"));
            }
            g.clone().unwrap()
        }
    };
    let key = ckey(seat, cards);
    if let Some(c) = cache.as_deref() {
        if let Some(&v) = c.get(&key) {
            return v;
        }
    }
    let opp_q = opponent && refprog_enabled();
    let e = evaluate_hand(&_hand_of(cards));
    let mut bad = 0;
    let mut s = dealer;
    for (i, actual) in auction.iter().enumerate() {
        if s == seat {
            if opp_q {
                if let Some(q) = _refprog_bad(dd, dealer, auction, i, seat, actual, cards) {
                    bad += q;
                    s = seat_next(s);
                    continue;
                }
            }
            let st = parse_auction(seat, dealer, &auction[..i], vul);
            match crate::fixes::without_bid_24r2(|| super::nb_top::decide_bid(dd, &st, &e, &sys, None)) {
                Ok(b) => {
                    if _key(&b) != _key(actual) {
                        bad += 1;
                    }
                }
                Err(_) => bad += 1,
            }
        }
        s = seat_next(s);
    }
    if let Some(c) = cache {
        c.insert(key, bad);
    }
    bad
}
