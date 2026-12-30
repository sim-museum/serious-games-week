// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case, clippy::too_many_arguments, clippy::type_complexity)]

use super::learned_infer;
use crate::bidder::{bid_sim, side_systems};
use crate::models::*;
use iq_common::pyrandom::PyRandom;
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, RwLock};

pub type R<T> = Result<T, String>;
pub const ALL: [Seat; 4] = [NORTH, EAST, SOUTH, WEST];
pub type Assign = [Vec<u8>; 4];
pub const HCP52: [i64; 13] = [4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub static RNG: LazyLock<Mutex<PyRandom>> = LazyLock::new(|| Mutex::new(PyRandom::new(0)));
thread_local! {
    static OWN: std::cell::RefCell<Option<PyRandom>> = const { std::cell::RefCell::new(None) };
}

pub fn with_rng<T>(f: impl FnOnce(&mut PyRandom) -> T) -> T {
    OWN.with(|o| {
        if o.borrow().is_some() {
            f(o.borrow_mut().as_mut().unwrap())
        } else {
            f(&mut RNG.lock().unwrap())
        }
    })
}

pub struct OwnStream {
    prev: Option<Option<PyRandom>>,
}
impl OwnStream {
    pub fn begin_scoped(seed: u128) -> OwnStream {
        let prev = OWN.with(|o| o.borrow_mut().replace(PyRandom::new(seed)));
        OwnStream { prev: Some(prev) }
    }
    pub fn begin(seed: u128) -> OwnStream {
        OWN.with(|o| *o.borrow_mut() = Some(PyRandom::new(seed)));
        OwnStream { prev: None }
    }
}
impl Drop for OwnStream {
    fn drop(&mut self) {
        let prev = self.prev.take().flatten();
        OWN.with(|o| *o.borrow_mut() = prev);
    }
}

pub fn seed_global(n: u128) {
    with_rng(|r| r.seed(n));
}
pub fn rnd_random() -> f64 {
    with_rng(|r| r.random())
}
pub fn rnd_randrange(n: i64) -> i64 {
    with_rng(|r| r.randrange(0, n))
}
pub fn rnd_shuffle<T>(x: &mut [T]) {
    with_rng(|r| r.shuffle(x))
}

pub static PATHS: RwLock<(PathBuf, PathBuf)> = RwLock::new((PathBuf::new(), PathBuf::new()));
pub fn set_paths(dd: &str, sys: &str) {
    *PATHS.write().unwrap() = (PathBuf::from(dd), PathBuf::from(sys));
}

pub type NopeekFn = fn(&BoardState, Seat, &[Card]) -> R<Card>;
pub static NOPEEK: RwLock<Option<NopeekFn>> = RwLock::new(None);
pub fn nopeek_decide(rb: &BoardState, seat: Seat, trick: &[Card]) -> R<Card> {
    let hook = *NOPEEK.read().unwrap();
    match hook {
        Some(f) => f(rb, seat, trick),
        None => super::nopeek::rollout_decide(rb, seat, trick),
    }
}

#[derive(Clone, Debug)]
pub struct LTab {
    pub l: Vec<f64>,
    pub h: Vec<f64>,
}
impl LTab {
    pub fn seat_lr(&self, lens: &[i64; 4], hcp: i64) -> f64 {
        self.l[lens[0] as usize] + self.l[14 + lens[1] as usize] + self.l[28 + lens[2] as usize] + self.l[42 + lens[3] as usize] + self.h[hcp as usize]
    }
}
pub static LI_AVAIL: RwLock<Option<bool>> = RwLock::new(None);
pub static LEARNED_VIEW: RwLock<Option<[LTab; 4]>> = RwLock::new(None);
fn li_available() -> bool {
    LI_AVAIL.read().unwrap().unwrap_or_else(learned_infer::available)
}

#[derive(Clone, Debug)]
pub struct PlayInfer {
    pub available: bool,
    pub lr: Vec<f64>,
    pub hr: Vec<f64>,
    pub hw: Vec<(u8, f64)>,
}
pub static PLAY_INFER: RwLock<Option<PlayInfer>> = RwLock::new(None);

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    S(String),
    I(i64),
    F(f64),
}
pub static LEARNED_LAST: Mutex<Vec<(String, Val)>> = Mutex::new(Vec::new());
fn ll_set(k: &str, v: Val) {
    let mut g = LEARNED_LAST.lock().unwrap();
    match g.iter_mut().find(|(a, _)| a == k) {
        Some(e) => e.1 = v,
        None => g.push((k.to_string(), v)),
    }
}
fn ll_clear() {
    LEARNED_LAST.lock().unwrap().clear();
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub play_auction: bool,
    pub oversample: i64,
    pub play_minlen: bool,
    pub learned_def: String,
    pub playinf_terms: BTreeSet<String>,
    pub learned_def_alpha: f64,
    pub learned_def_pool: i64,
    pub def_partner_w: f64,
    pub def_partner_opp: bool,
    pub def_fit_soft: f64,
    pub def_minlen: String,
}

fn env_s(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}
fn env_i(k: &str, d: i64) -> i64 {
    env_s(k, "").trim().parse().unwrap_or(d)
}
fn env_f(k: &str, d: f64) -> f64 {
    env_s(k, "").trim().parse().unwrap_or(d)
}

pub static SETTINGS: LazyLock<RwLock<Settings>> = LazyLock::new(|| {
    RwLock::new(Settings {
        play_auction: env_s("BIQ_PLAY_AUCTION", "1") == "1",
        oversample: env_i("BIQ_PLAY_OVERSAMPLE", 8),
        play_minlen: env_s("BIQ_PLAY_MINLEN", "1") == "1",
        learned_def: env_s("BIQ_LEARNED_DEF", "off").trim().to_lowercase(),
        playinf_terms: env_s("BIQ_PLAYINF_TERMS", "len,hcp,hon").split(',').map(|t| t.trim().to_string()).collect(),
        learned_def_alpha: env_f("BIQ_LEARNED_DEF_ALPHA", 1.0),
        learned_def_pool: env_i("BIQ_LEARNED_DEF_POOL", 16),
        def_partner_w: env_f("BIQ_DEF_PARTNER_W", 3.0),
        def_partner_opp: env_s("BIQ_DEF_PARTNER_OPP", "0") == "1",
        def_fit_soft: env_f("BIQ_DEF_FIT_SOFT", 0.0),
        def_minlen: env_s("BIQ_DEF_MINLEN", "hard"),
    })
});
pub fn settings() -> Settings {
    SETTINGS.read().unwrap().clone()
}

#[inline]
pub fn sadd(s: Seat, n: i64) -> Seat {
    (s as i64 + n).rem_euclid(4) as Seat
}
pub fn _c52(c: &Card) -> u8 {
    c.suit * 13 + c.rank
}
pub fn _winner(cards: &[Card], leader: Seat, trump: Option<Suit>) -> Seat {
    trick_winner(cards, leader, trump)
}
fn bhand(board: &BoardState, s: Seat) -> &[Card] {
    board.hands[s as usize].as_ref().map(|h| h.cards.as_slice()).unwrap_or(&[])
}
fn hand_of(board: &BoardState, s: Seat) -> R<&Hand> {
    board.hands[s as usize].as_ref().ok_or_else(|| format!("KeyError: {}", s))
}

pub fn _defending(seat: Seat, declarer: Seat, known_seats: Option<&[Seat]>) -> bool {
    known_seats.is_some() && seat != declarer && seat != seat_partner(declarer)
}

pub type Mins = Vec<(Seat, Vec<(Suit, i64)>)>;

pub fn _min_lengths_eff(board: &BoardState, seats: &[Seat], defending: bool) -> Mins {
    let st = settings();
    let mode: &str = if defending { &st.def_minlen } else { "hard" };
    let mins = _min_lengths(board, seats, mode == "smart");
    match mode {
        "off" => mins.into_iter().map(|(d, _)| (d, vec![])).collect(),
        "loose" => mins.into_iter().map(|(d, m)| (d, m.into_iter().filter(|(_, n)| n - 1 > 0).map(|(su, n)| (su, n - 1)).collect())).collect(),
        "five" => mins.into_iter().map(|(d, m)| (d, m.into_iter().map(|(su, n)| (su, if n == 5 { 4 } else { n })).collect())).collect(),
        _ => mins,
    }
}

pub fn _soft_pick(costs: &[f64], k: usize, w: f64) -> Vec<usize> {
    let lo = costs.iter().cloned().fold(f64::INFINITY, |a, b| if b < a { b } else { a });
    let mut keys: Vec<(f64, i64)> = Vec::new();
    for (i, &c) in costs.iter().enumerate() {
        let wt = w.powf(c - lo);
        let u = rnd_random();
        keys.push((if wt > 0.0 { u.powf(1.0 / wt) } else { 0.0 }, -(i as i64)));
    }
    let mut order: Vec<usize> = (0..costs.len()).collect();
    order.sort_by(|&a, &b| keys[b].0.partial_cmp(&keys[a].0).unwrap().then(keys[b].1.cmp(&keys[a].1)));
    order.truncate(k);
    order
}

fn mins_set(v: &mut Vec<(Suit, i64)>, su: Suit, need: i64) {
    match v.iter_mut().find(|(s, _)| *s == su) {
        Some(e) => e.1 = e.1.max(need),
        None => v.push((su, need)),
    }
}

pub fn _min_lengths(board: &BoardState, seats: &[Seat], smart: bool) -> Mins {
    let auction = &board.auction;
    let mut out: Mins = seats.iter().map(|&d| (d, vec![])).collect();
    if auction.is_empty() {
        return out;
    }
    let (dd, sd) = { let p = PATHS.read().unwrap(); (p.0.clone(), p.1.clone()) };
    let _ = dd;
    let mut sysm = bid_sim::play_system(&sd);
    if bid_sim::sampler_table() {
        let mut s_ = board.dealer;
        for b in auction {
            if !(b.is_pass || b.is_double || b.is_redouble) && b.suit.is_some() {
                sysm = side_systems::for_seat(s_, sysm.as_ref());
                break;
            }
            s_ = seat_next(s_);
        }
    }
    let strong_club = sysm.as_ref().map(|s| s.strong_open_call.as_str()).unwrap_or("2C") == "1C";
    let maj_min = sysm.as_ref().map(|s| s.one_major_card_min).unwrap_or(5);
    let mut seat = board.dealer;
    let mut opener: Option<Seat> = None;
    let mut opening: Option<&Bid> = None;
    let mut bid_by: [Vec<Suit>; 4] = Default::default();
    let mut last: [Option<&Bid>; 4] = [None, None, None, None];
    for b in auction {
        if !(b.is_pass || b.is_double || b.is_redouble) && b.suit.is_some() {
            let bs = b.suit.unwrap();
            let side_ns = seat_is_ns(seat);
            if opener.is_none() {
                opener = Some(seat);
                opening = Some(b);
            }
            if bs == NOTRUMP {
                bid_by[seat as usize].push(bs);
                last[seat as usize] = Some(b);
                seat = seat_next(seat);
                continue;
            }
            let mut need = 0i64;
            let opp_has = (0..4).any(|s_| seat_is_ns(s_ as Seat) != side_ns && bid_by[s_].contains(&bs));
            let op = opener.unwrap();
            let opening_b = opening.unwrap();
            if opp_has {
                need = 0;
            } else if seat == op && bid_by[seat as usize].is_empty() {
                if b.level == 1 && (bs == HEARTS || bs == SPADES) {
                    need = maj_min;
                } else if b.level == 2 && (bs == HEARTS || bs == SPADES) {
                    need = 6;
                } else if b.level == 2 && bs == CLUBS && strong_club {
                    need = 6;
                } else if b.level == 3 {
                    need = 6;
                } else if b.level == 4 && (bs == HEARTS || bs == SPADES) {
                    need = 7;
                }
            } else if seat_is_ns(op) != side_ns && bid_by[seat as usize].is_empty() {
                let op_nt = opening_b.suit == Some(NOTRUMP) || (opening_b.level == 2 && opening_b.suit == Some(CLUBS) && !strong_club);
                if !op_nt && b.level <= 3 {
                    need = 5;
                }
            } else if seat_is_ns(op) == side_ns
                && seat != op
                && bid_by[seat as usize].is_empty()
                && opening_b.suit != Some(NOTRUMP)
                && !(opening_b.level == 1 && opening_b.suit == Some(CLUBS) && strong_club)
                && b.level == 1
            {
                need = 4;
            } else if bid_by[seat as usize].contains(&bs) {
                need = 5;
            }
            if smart && need != 0 && (seat != op || !bid_by[seat as usize].is_empty()) {
                let pb = &bid_by[seat_partner(seat) as usize];
                let p_last = last[seat_partner(seat) as usize];
                if pb.contains(&bs) {
                    need = 0;
                } else if opening_b.suit == Some(NOTRUMP) && seat_is_ns(op) == side_ns {
                    need = 0;
                } else if p_last.is_some_and(|p| p.is_double) && bid_by[seat as usize].is_empty() {
                    need = need.min(4);
                }
            }
            if need != 0 {
                if let Some(e) = out.iter_mut().find(|(d, _)| *d == seat) {
                    mins_set(&mut e.1, bs, need);
                }
            }
            bid_by[seat as usize].push(bs);
        }
        if !b.is_pass {
            last[seat as usize] = Some(b);
        }
        seat = seat_next(seat);
    }
    out
}

pub fn _rank(s: Suit) -> i64 {
    match s {
        CLUBS => 0,
        DIAMONDS => 1,
        HEARTS => 2,
        SPADES => 3,
        _ => 4,
    }
}

fn played_seats(board: &BoardState, seat: Seat, cur: &[Card], mut f: impl FnMut(Seat, &Card)) {
    for t in &board.tricks {
        for (i, c) in t.cards.iter().enumerate() {
            f(sadd(t.leader, i as i64), c);
        }
    }
    if !cur.is_empty() {
        let lead = sadd(seat, -(cur.len() as i64));
        for (i, c) in cur.iter().enumerate() {
            f(sadd(lead, i as i64), c);
        }
    }
}

pub fn _sample_defenders(board: &BoardState, seat: Seat, cur: &[Card], declarer: Seat, k: i64, known_seats: Option<&[Seat]>) -> R<(Vec<Assign>, Vec<Seat>)> {
    let st = settings();
    if matches!(st.learned_def.as_str(), "sample" | "weight" | "play") && k > 0 {
        if let Some(got) = _learned_defenders(board, seat, cur, declarer, k, known_seats)? {
            return Ok(got);
        }
    }
    let defending = _defending(seat, declarer, known_seats);
    if !st.play_auction || board.auction.len() < 4 || k <= 0 {
        return Ok(_sample_defenders_raw(board, seat, cur, declarer, k, known_seats));
    }
    let (raw, hidden) = _sample_defenders_raw(board, seat, cur, declarer, k * st.oversample, known_seats);
    if raw.len() as i64 <= k {
        return Ok((raw, hidden));
    }
    let mut played: [Vec<u8>; 4] = Default::default();
    played_seats(board, seat, cur, |p, c| {
        if hidden.contains(&p) {
            played[p as usize].push(_c52(c));
        }
    });
    let mut cache: HashMap<(Seat, Vec<u8>), i64> = HashMap::new();
    let partner = seat_partner(seat);
    let pw = if defending { st.def_partner_w } else { 3.0 };
    let p_opp = defending && st.def_partner_opp;
    let (dd, sd) = { let p = PATHS.read().unwrap(); (p.0.clone(), p.1.clone()) };
    let psys = bid_sim::play_system(&sd);
    let mut costs: Vec<f64> = Vec::with_capacity(raw.len());
    for a in &raw {
        let mut tot = 0.0f64;
        for &d in &hidden {
            let mut orig: Vec<u8> = a[d as usize].clone();
            orig.extend(played[d as usize].iter());
            if orig.len() != 13 {
                continue;
            }
            let m = bid_sim::auction_mismatch(&dd, &sd, board.dealer, board.vul(), &board.auction, d, &orig, psys.as_ref(), Some(&mut cache), d != partner || p_opp);
            tot += (if d == partner { pw } else { 1.0 }) * m as f64;
        }
        costs.push(tot);
    }
    let idx: Vec<usize> = if defending && 0.0 < st.def_fit_soft && st.def_fit_soft < 1.0 {
        _soft_pick(&costs, k as usize, st.def_fit_soft)
    } else {
        let mut o: Vec<usize> = (0..raw.len()).collect();
        o.sort_by(|&a, &b| costs[a].partial_cmp(&costs[b]).unwrap().then(a.cmp(&b)));
        o.truncate(k as usize);
        o
    };
    Ok((idx.into_iter().map(|i| raw[i].clone()).collect(), hidden))
}

pub fn _played_by_seat(board: &BoardState, seat: Seat, cur: &[Card]) -> [Vec<u8>; 4] {
    let mut out: [Vec<u8>; 4] = Default::default();
    played_seats(board, seat, cur, |p, c| out[p as usize].push(_c52(c)));
    out
}

pub fn _learned_tables(board: &BoardState, seat: Seat, played: &[Vec<u8>; 4]) -> Option<[LTab; 4]> {
    if !li_available() {
        return None;
    }
    let mine = bhand(board, seat).len() + played[seat as usize].len();
    if mine != 13 || board.auction.len() < 4 {
        return None;
    }
    LEARNED_VIEW.read().unwrap().clone()
}

pub fn _seat_lr(t: &LTab, lens: &[i64; 4], hcp: i64) -> f64 {
    t.seat_lr(lens, hcp)
}

pub fn _orig_stats(cards: &[u8], played: &[u8]) -> ([i64; 4], i64) {
    let mut lens = [0i64; 4];
    let mut hcp = 0;
    for &c in cards.iter().chain(played.iter()) {
        lens[(c / 13) as usize] += 1;
        hcp += HCP52[(c % 13) as usize];
    }
    (lens, hcp)
}

fn shown_of(board: &BoardState, seat: Seat, cur: &[Card], hidden: &[Seat]) -> [u8; 4] {
    let mut shown = [0u8; 4];
    let mut tl: Vec<(Seat, &[Card])> = board.tricks.iter().map(|t| (t.leader, t.cards.as_slice())).collect();
    if !cur.is_empty() {
        tl.push((sadd(seat, -(cur.len() as i64)), cur));
    }
    for (leader, cards) in tl {
        for (i, c) in cards.iter().enumerate() {
            let p = sadd(leader, i as i64);
            if hidden.contains(&p) && c.suit != cards[0].suit {
                shown[p as usize] |= 1 << cards[0].suit;
            }
        }
    }
    shown
}

pub fn _learned_defenders(board: &BoardState, seat: Seat, cur: &[Card], declarer: Seat, k: i64, known_seats: Option<&[Seat]>) -> R<Option<(Vec<Assign>, Vec<Seat>)>> {
    let st = settings();
    let dummy = seat_partner(declarer);
    if seat == declarer || seat == dummy {
        return Ok(None);
    }
    let decl_side: Vec<Seat> = match known_seats {
        Some(k) => k.to_vec(),
        None => vec![seat, dummy],
    };
    let hidden: Vec<Seat> = ALL.iter().cloned().filter(|s| !decl_side.contains(s)).collect();
    if hidden.len() != 2 || hidden.contains(&seat) {
        return Ok(None);
    }
    let played = _played_by_seat(board, seat, cur);
    if st.learned_def == "play" {
        return _play_defenders(board, seat, cur, declarer, k, &hidden, &decl_side, &played);
    }
    let tabs = match _learned_tables(board, seat, &played) {
        None => return Ok(None),
        Some(t) => t,
    };
    let rel = |d: Seat| ((d as i64 - seat as i64).rem_euclid(4)) as usize;
    let alpha = st.learned_def_alpha;
    ll_clear();
    ll_set("mode", Val::S(st.learned_def.clone()));
    if st.learned_def == "weight" {
        let (raw, hid) = _sample_defenders_raw(board, seat, cur, declarer, k * st.learned_def_pool.max(1), known_seats);
        if raw.is_empty() {
            return Ok(None);
        }
        let mut lw: Vec<f64> = Vec::new();
        for a in &raw {
            let mut t = 0.0f64;
            for &d in &hid {
                let (lens, hcp) = _orig_stats(&a[d as usize], &played[d as usize]);
                t += _seat_lr(&tabs[rel(d)], &lens, hcp);
            }
            lw.push(alpha * t);
        }
        let top = lw.iter().cloned().fold(lw[0], |a, b| if b > a { b } else { a });
        let w: Vec<f64> = lw.iter().map(|x| (x - top).exp()).collect();
        let tw = bid_sim::psum(&w);
        let sq: Vec<f64> = w.iter().map(|x| x * x).collect();
        let ess = tw * tw / bid_sim::psum(&sq);
        ll_set("pool", Val::I(raw.len() as i64));
        ll_set("ess", Val::F(ess));
        let step = tw / k as f64;
        let u = rnd_random() * step;
        let mut out: Vec<Assign> = Vec::new();
        let (mut acc, mut i) = (w[0], 0usize);
        for j in 0..k {
            let t = u + j as f64 * step;
            while acc < t && i < w.len() - 1 {
                i += 1;
                acc += w[i];
            }
            let mut a: Assign = Default::default();
            for &d in &hid {
                a[d as usize] = raw[i][d as usize].clone();
            }
            out.push(a);
        }
        rnd_shuffle(&mut out);
        return Ok(Some((out, hid)));
    }
    let mut known = [false; 52];
    for &s in &decl_side {
        for c in bhand(board, s) {
            known[_c52(c) as usize] = true;
        }
    }
    let mut gone = [false; 52];
    for s in ALL {
        for &c in &played[s as usize] {
            gone[c as usize] = true;
        }
    }
    let unseen: Vec<u8> = (0..52u8).filter(|&x| !known[x as usize] && !gone[x as usize]).collect();
    let mut counts = [0i64; 4];
    for &d in &hidden {
        counts[d as usize] = 13 - played[d as usize].len() as i64;
    }
    let (a, b) = (hidden[0], hidden[1]);
    if counts[a as usize] + counts[b as usize] != unseen.len() as i64 {
        return Ok(None);
    }
    let shown = shown_of(board, seat, cur, &hidden);
    let mut hands: [Vec<u8>; 4] = Default::default();
    let mut free: Vec<u8> = Vec::new();
    for &x in &unseen {
        let s_ = x / 13;
        let (sa, sb) = (shown[a as usize] >> s_ & 1 == 1, shown[b as usize] >> s_ & 1 == 1);
        if sa && sb {
            return Ok(None);
        }
        if sa {
            hands[b as usize].push(x);
        } else if sb {
            hands[a as usize].push(x);
        } else {
            free.push(x);
        }
    }
    rnd_shuffle(&mut free);
    let need_a = counts[a as usize] - hands[a as usize].len() as i64;
    if need_a < 0 || need_a > free.len() as i64 {
        return Ok(None);
    }
    let na_ = need_a as usize;
    hands[a as usize].extend_from_slice(&free[..na_]);
    hands[b as usize].extend_from_slice(&free[na_..]);
    if hands[b as usize].len() as i64 != counts[b as usize] {
        return Ok(None);
    }
    let mk = |h: &[Vec<u8>; 4]| -> Assign {
        let mut o: Assign = Default::default();
        o[a as usize] = h[a as usize].clone();
        o[b as usize] = h[b as usize].clone();
        o
    };
    if hands[a as usize].is_empty() || hands[b as usize].is_empty() {
        return Ok(Some(((0..k).map(|_| mk(&hands)).collect(), hidden)));
    }
    let mut sta = (_orig_stats(&hands[a as usize], &played[a as usize]), 0.0f64);
    let mut stb = (_orig_stats(&hands[b as usize], &played[b as usize]), 0.0f64);
    let (ta, tb) = (&tabs[rel(a)], &tabs[rel(b)]);
    sta.1 = _seat_lr(ta, &sta.0 .0, sta.0 .1);
    stb.1 = _seat_lr(tb, &stb.0 .0, stb.0 .1);
    let (burn, thin) = (300i64, 8i64);
    let total = burn + k * thin;
    let mut out: Vec<Assign> = Vec::new();
    let mut acc_n = 0i64;
    let (na, nb) = (hands[a as usize].len() as i64, hands[b as usize].len() as i64);
    for step in 1..=total {
        let i = rnd_randrange(na) as usize;
        let j = rnd_randrange(nb) as usize;
        let (x, y) = (hands[a as usize][i], hands[b as usize][j]);
        let (sx, sy) = (x / 13, y / 13);
        let reject = sx != sy && (shown[b as usize] >> sx & 1 == 1 || shown[a as usize] >> sy & 1 == 1);
        if !reject {
            let (mut la, mut ha) = (sta.0 .0, sta.0 .1);
            let (mut lb, mut hb) = (stb.0 .0, stb.0 .1);
            la[sx as usize] -= 1;
            la[sy as usize] += 1;
            lb[sy as usize] -= 1;
            lb[sx as usize] += 1;
            let dh = HCP52[(y % 13) as usize] - HCP52[(x % 13) as usize];
            ha += dh;
            hb -= dh;
            let (ra, rb) = (_seat_lr(ta, &la, ha), _seat_lr(tb, &lb, hb));
            let dlt = alpha * (ra + rb - sta.1 - stb.1);
            if dlt >= 0.0 || rnd_random() < dlt.exp() {
                hands[a as usize][i] = y;
                hands[b as usize][j] = x;
                sta = ((la, ha), ra);
                stb = ((lb, hb), rb);
                acc_n += 1;
            }
        }
        if step > burn && (step - burn) % thin == 0 {
            out.push(mk(&hands));
        }
    }
    ll_set("steps", Val::I(total));
    ll_set("accept", Val::F(acc_n as f64 / total as f64));
    rnd_shuffle(&mut out);
    Ok(Some((out, hidden)))
}

pub fn _play_start(board: &BoardState, seat: Seat, cur: &[Card], hidden: &[Seat], decl_side: &[Seat], played: &[Vec<u8>; 4]) -> Option<([Vec<u8>; 4], [u8; 4], [Vec<u8>; 4], Vec<u8>)> {
    let mut known = [false; 52];
    for &s in decl_side {
        for c in bhand(board, s) {
            known[_c52(c) as usize] = true;
        }
    }
    let mut gone = [false; 52];
    for s in ALL {
        for &c in &played[s as usize] {
            gone[c as usize] = true;
        }
    }
    let unseen: Vec<u8> = (0..52u8).filter(|&x| !known[x as usize] && !gone[x as usize]).collect();
    let mut counts = [0i64; 4];
    for &d in hidden {
        counts[d as usize] = 13 - played[d as usize].len() as i64;
    }
    let (a, b) = (hidden[0], hidden[1]);
    if counts[a as usize] + counts[b as usize] != unseen.len() as i64 {
        return None;
    }
    let shown = shown_of(board, seat, cur, hidden);
    let mut fixed: [Vec<u8>; 4] = Default::default();
    let mut free: Vec<u8> = Vec::new();
    for &x in &unseen {
        let s_ = x / 13;
        let (sa, sb) = (shown[a as usize] >> s_ & 1 == 1, shown[b as usize] >> s_ & 1 == 1);
        if sa && sb {
            return None;
        }
        if sa {
            fixed[b as usize].push(x);
        } else if sb {
            fixed[a as usize].push(x);
        } else {
            free.push(x);
        }
    }
    let need_a = counts[a as usize] - fixed[a as usize].len() as i64;
    if need_a < 0 || need_a > free.len() as i64 || counts[b as usize] - fixed[b as usize].len() as i64 != free.len() as i64 - need_a {
        return None;
    }
    let mut f2 = free.clone();
    rnd_shuffle(&mut f2);
    let n = need_a as usize;
    let mut hands: [Vec<u8>; 4] = Default::default();
    hands[a as usize] = fixed[a as usize].iter().chain(f2[..n].iter()).cloned().collect();
    hands[b as usize] = fixed[b as usize].iter().chain(f2[n..].iter()).cloned().collect();
    Some((hands, shown, fixed, free))
}

pub fn _play_defenders(board: &BoardState, seat: Seat, cur: &[Card], declarer: Seat, k: i64, hidden: &[Seat], decl_side: &[Seat], played: &[Vec<u8>; 4]) -> R<Option<(Vec<Assign>, Vec<Seat>)>> {
    let st = settings();
    let pi = match PLAY_INFER.read().unwrap().clone() {
        Some(p) if p.available => p,
        _ => return Ok(None),
    };
    if !hidden.contains(&declarer) {
        return Ok(None);
    }
    let (mut hands, shown, fixed, free) = match _play_start(board, seat, cur, hidden, decl_side, played) {
        None => return Ok(None),
        Some(x) => x,
    };
    let d = declarer;
    let p = if hidden[1] == d { hidden[0] } else { hidden[1] };
    let mk = |h: &[Vec<u8>; 4]| -> Assign {
        let mut o: Assign = Default::default();
        for &x in hidden {
            o[x as usize] = h[x as usize].clone();
        }
        o
    };
    if hands[d as usize].is_empty() || hands[p as usize].is_empty() || free.is_empty() {
        return Ok(Some(((0..k).map(|_| mk(&hands)).collect(), hidden.to_vec())));
    }
    let _ = fixed;
    let tt = &st.playinf_terms;
    let _ = tt;
    let hw = |c: u8| -> f64 { pi.hw.iter().find(|(x, _)| *x == c).map(|(_, v)| *v).unwrap_or(0.0) };
    let alpha = st.learned_def_alpha;
    let (mut lens, mut hcp) = _orig_stats(&hands[d as usize], &played[d as usize]);
    let score = |l: &[i64; 4], h: i64, hon: f64| -> f64 {
        pi.lr[l[0] as usize] + pi.lr[14 + l[1] as usize] + pi.lr[28 + l[2] as usize] + pi.lr[42 + l[3] as usize] + pi.hr[h as usize] + hon
    };
    let hon_terms: Vec<f64> = hands[d as usize].iter().map(|&c| hw(c)).collect();
    let mut hon = bid_sim::psum(&hon_terms);
    let mut cur_s = score(&lens, hcp, hon);
    ll_clear();
    ll_set("mode", Val::S("play".into()));
    let (burn, thin) = (300i64, 8i64);
    let total = burn + k * thin;
    let mut out: Vec<Assign> = Vec::new();
    let mut acc_n = 0i64;
    let (nd, np_) = (hands[d as usize].len() as i64, hands[p as usize].len() as i64);
    for step in 1..=total {
        let i = rnd_randrange(nd) as usize;
        let j = rnd_randrange(np_) as usize;
        let (x, y) = (hands[d as usize][i], hands[p as usize][j]);
        let (sx, sy) = (x / 13, y / 13);
        if !(sx != sy && (shown[p as usize] >> sx & 1 == 1 || shown[d as usize] >> sy & 1 == 1)) {
            let mut l2 = lens;
            l2[sx as usize] -= 1;
            l2[sy as usize] += 1;
            let h2 = hcp - HCP52[(x % 13) as usize] + HCP52[(y % 13) as usize];
            let o2 = hon - hw(x) + hw(y);
            let new = score(&l2, h2, o2);
            let dlt = alpha * (new - cur_s);
            if dlt >= 0.0 || rnd_random() < dlt.exp() {
                hands[d as usize][i] = y;
                hands[p as usize][j] = x;
                lens = l2;
                hcp = h2;
                hon = o2;
                cur_s = new;
                acc_n += 1;
            }
        }
        if step > burn && (step - burn) % thin == 0 {
            out.push(mk(&hands));
        }
    }
    ll_set("steps", Val::I(total));
    ll_set("accept", Val::F(acc_n as f64 / total as f64));
    rnd_shuffle(&mut out);
    Ok(Some((out, hidden.to_vec())))
}

pub fn _sample_defenders_raw(board: &BoardState, seat: Seat, cur: &[Card], declarer: Seat, k: i64, known_seats: Option<&[Seat]>) -> (Vec<Assign>, Vec<Seat>) {
    let dummy = seat_partner(declarer);
    let decl_side: Vec<Seat> = match known_seats {
        Some(k) => k.to_vec(),
        None => vec![declarer, dummy],
    };
    let defenders: Vec<Seat> = ALL.iter().cloned().filter(|s| !decl_side.contains(s)).collect();
    let mut known = [false; 52];
    for &s in &decl_side {
        for c in bhand(board, s) {
            known[_c52(c) as usize] = true;
        }
    }
    let mut played = [false; 52];
    for t in &board.tricks {
        for c in &t.cards {
            played[_c52(c) as usize] = true;
        }
    }
    for c in cur {
        played[_c52(c) as usize] = true;
    }
    let unseen: Vec<u8> = (0..52u8).filter(|&x| !known[x as usize] && !played[x as usize]).collect();
    let mut played_n = [0i64; 4];
    played_seats(board, seat, cur, |p, _| played_n[p as usize] += 1);
    let mut counts = [0i64; 4];
    for &d in &defenders {
        counts[d as usize] = 13 - played_n[d as usize];
    }
    let mut shown = [0u8; 4];
    for t in &board.tricks {
        if !t.cards.is_empty() {
            let led = t.cards[0].suit;
            for (i, c) in t.cards.iter().enumerate() {
                let p = sadd(t.leader, i as i64);
                if defenders.contains(&p) && c.suit != led {
                    shown[p as usize] |= 1 << led;
                }
            }
        }
    }
    if !cur.is_empty() {
        let led = cur[0].suit;
        let cl = sadd(seat, -(cur.len() as i64));
        for (i, c) in cur.iter().enumerate() {
            let p = sadd(cl, i as i64);
            if defenders.contains(&p) && c.suit != led {
                shown[p as usize] |= 1 << led;
            }
        }
    }
    let mut reserve: Vec<((Seat, Suit), i64)> = Vec::new();
    if settings().play_minlen {
        let mins = _min_lengths_eff(board, &defenders, _defending(seat, declarer, known_seats));
        let mut played_suit = [[0i64; 4]; 4];
        played_seats(board, seat, cur, |p, c| {
            if defenders.contains(&p) {
                played_suit[p as usize][c.suit as usize] += 1;
            }
        });
        let mut avail = [0i64; 4];
        for &x in &unseen {
            avail[(x / 13) as usize] += 1;
        }
        for &d in &defenders {
            if let Some((_, m)) = mins.iter().find(|(s, _)| *s == d) {
                for &(su, n) in m {
                    let r_ = n - played_suit[d as usize][su as usize];
                    if r_ > 0 && shown[d as usize] >> su & 1 == 0 {
                        reserve.push(((d, su), r_));
                    }
                }
            }
        }
        let mut need_suit = [0i64; 4];
        let mut need_seat = [0i64; 4];
        for &((d, su), r_) in &reserve {
            need_suit[su as usize] += r_;
            need_seat[d as usize] += r_;
        }
        if (0..4).any(|su| need_suit[su] > avail[su]) || (0..4).any(|d| need_seat[d] > counts[d]) {
            reserve.clear();
        }
    }
    let mut out: Vec<Assign> = Vec::new();
    for _ in 0..k.max(0) {
        let mut rem = counts;
        let mut assign: Assign = Default::default();
        let mut pool = unseen.clone();
        rnd_shuffle(&mut pool);
        for &((d, su), r_) in &reserve {
            let got: Vec<u8> = pool.iter().cloned().filter(|x| x / 13 == su).take(r_ as usize).collect();
            for x in got {
                let pos = pool.iter().position(|&y| y == x).unwrap();
                pool.remove(pos);
                assign[d as usize].push(x);
                rem[d as usize] -= 1;
            }
        }
        let mut ok = true;
        for &c in &pool {
            let su = c / 13;
            let elig: Vec<Seat> = defenders.iter().cloned().filter(|&d| rem[d as usize] > 0 && shown[d as usize] >> su & 1 == 0).collect();
            if elig.is_empty() {
                ok = false;
                break;
            }
            let wts: Vec<f64> = elig.iter().map(|&d| rem[d as usize] as f64).collect();
            let ch = *with_rng(|r| r.choices_weighted(&elig, &wts, 1)[0]);
            assign[ch as usize].push(c);
            rem[ch as usize] -= 1;
        }
        if ok {
            out.push(assign);
        }
    }
    (out, defenders)
}

pub fn _rollout(board: &BoardState, seat: Seat, cur: &[Card], declarer: Seat, trump: Option<Suit>, assign: &Assign, defenders: &[Seat], candidate: Card) -> R<i64> {
    let decl_ns = seat_is_ns(declarer);
    let mut hands: [Option<Hand>; 4] = Default::default();
    for s in ALL {
        hands[s as usize] = Some(if defenders.contains(&s) {
            Hand { cards: assign[s as usize].iter().map(|&c| Card::from_code52(c)).collect() }
        } else {
            Hand { cards: hand_of(board, s)?.cards.clone() }
        });
    }
    let mut rb = BoardState {
        board_number: 1,
        dealer: declarer,
        vulnerability: board.vulnerability,
        hands,
        auction: board.auction.clone(),
        contract: board.contract,
        tricks: board.tricks.iter().map(|t| Trick { cards: t.cards.clone(), leader: t.leader, winner: t.winner }).collect(),
        current_trick: None,
        declarer_tricks: 0,
        defense_tricks: 0,
    };
    let mut dt: i64 = rb.tricks.iter().filter(|t| t.winner.is_some_and(|w| w != 0 && seat_is_ns(w) == decl_ns)).count() as i64;
    let mut leader = if !cur.is_empty() { sadd(seat, -(cur.len() as i64)) } else { seat };
    let mut trick: Vec<Card> = cur.to_vec();
    trick.push(candidate);
    rb.hands[seat as usize].as_mut().unwrap().cards.retain(|c| !(c.suit == candidate.suit && c.rank == candidate.rank));
    let mut curs = seat_next(seat);
    loop {
        rb.current_trick = Some(Trick { cards: trick.clone(), leader, winner: None });
        while trick.len() < 4 {
            let card = nopeek_decide(&rb, curs, &trick.clone())?;
            rb.hands[curs as usize].as_mut().unwrap().cards.retain(|c| !(c.suit == card.suit && c.rank == card.rank));
            trick.push(card);
            curs = seat_next(curs);
        }
        let w = _winner(&trick, leader, trump);
        rb.tricks.push(Trick { cards: trick.clone(), leader, winner: Some(w) });
        rb.current_trick = None;
        dt += (seat_is_ns(w) == decl_ns) as i64;
        if !ALL.iter().any(|&s| !rb.hands[s as usize].as_ref().unwrap().cards.is_empty()) {
            break;
        }
        leader = w;
        curs = w;
        trick = Vec::new();
    }
    Ok(dt)
}

pub fn best_lead(board: &BoardState, seat: Seat, declarer: Seat, trump: Option<Suit>, candidates: &[Card], samples: i64) -> R<Option<Card>> {
    let (smp, defenders) = _sample_defenders(board, seat, &[], declarer, samples, None)?;
    if smp.is_empty() {
        return Ok(None);
    }
    let (mut best_c, mut best_v): (Option<Card>, Option<f64>) = (None, None);
    for &cand in candidates {
        let mut total = 0i64;
        for a in &smp {
            total += _rollout(board, seat, &[], declarer, trump, a, &defenders, cand)?;
        }
        let avg = total as f64 / smp.len() as f64;
        if best_v.is_none() || avg > best_v.unwrap() {
            best_v = Some(avg);
            best_c = Some(cand);
        }
    }
    Ok(best_c)
}
