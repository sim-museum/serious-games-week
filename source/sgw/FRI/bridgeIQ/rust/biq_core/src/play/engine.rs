// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::declarer_search::with_rng;
use super::{cardplay_plan, cardplay_planner, lead_sim, native_lead};
use crate::bidder::{auction_inference as ai, bid_sim as bs, nb_top};
use crate::bidder_base as bb;
use crate::bidding_systems::{self as sysm, BiddingSystem};
use crate::dds;
use crate::models::*;
use crate::scoring;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Mutex;

pub const SYSTEM_CONFIGS: [(&str, &str); 8] = [
    ("SAYC", "SAYC"),
    ("2/1", "2/1"),
    ("21GF", "21GF"),
    ("2/1GF", "2/1GF"),
    ("Precision90M", "Precision90M"),
    ("StandardAcol", "StandardAcol"),
    ("StandardFrench", "StandardFrench"),
    ("DEFAULT", "SAYC"),
];

const SEAT_NAMES: [&str; 4] = ["NORTH", "EAST", "SOUTH", "WEST"];
const SUIT_NAMES: [&str; 5] = ["SPADES", "HEARTS", "DIAMONDS", "CLUBS", "NOTRUMP"];
const RANK_NAMES: [&str; 13] = ["ACE", "KING", "QUEEN", "JACK", "TEN", "NINE", "EIGHT", "SEVEN", "SIX", "FIVE", "FOUR", "THREE", "TWO"];

pub type R<T> = Result<T, String>;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    None,
    Bid(Bid),
    Card(Card),
}

#[derive(Clone, Debug, PartialEq)]
pub struct BidCandidate {
    pub bid: Bid,
    pub score: f64,
    pub explanation: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardCandidate {
    pub card: Card,
    pub score: f64,
    pub expected_tricks: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Candidates {
    Bids(Vec<BidCandidate>),
    Cards(Vec<CardCandidate>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct EngineResponse {
    pub action: Action,
    pub candidates: Option<Candidates>,
    pub quality: f64,
    pub who: String,
    pub auction_inferences: Option<Vec<String>>,
    pub reason: String,
    pub reason_tag: String,
}

impl EngineResponse {
    fn new(action: Action, who: &str) -> Self {
        EngineResponse { action, candidates: None, quality: 0.0, who: who.to_string(), auction_inferences: None, reason: String::new(), reason_tag: String::new() }
    }
    fn card(c: Option<Card>, who: &str, reason: &str, tag: &str) -> Self {
        let mut r = EngineResponse::new(c.map_or(Action::None, Action::Card), who);
        r.reason = reason.to_string();
        r.reason_tag = tag.to_string();
        r
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClaimInfo {
    pub claimer_side: &'static str,
    pub tricks_to_claim: i64,
    pub declarer_side_tricks: i64,
    pub defense_side_tricks: i64,
}

pub struct Engine {
    pub verbose: bool,
    pub initialized: bool,
    pub dds_present: bool,
    pub current_system: String,
    pub cardplay_relax_inference: i64,
    pub config_path: Option<String>,
    pub sys_dir: PathBuf,
    pub data_dir: PathBuf,
    pub native_bidding_system: Option<String>,
}

pub fn guard<T>(f: impl FnOnce() -> T) -> R<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|p| {
        if let Some(s) = p.downcast_ref::<String>() {
            s.clone()
        } else if let Some(s) = p.downcast_ref::<&str>() {
            s.to_string()
        } else {
            "panic".to_string()
        }
    })
}

fn pbn_too_long(pbn: &str) -> Option<String> {
    (pbn.len() > 80).then(|| format!("bytes too long ({}, maximum length 80)", pbn.len()))
}

fn seat_name(s: Seat) -> &'static str {
    SEAT_NAMES[s as usize]
}

fn seat_mod(x: i64) -> Seat {
    x.rem_euclid(4) as Seat
}

fn py_str_list(xs: &[String]) -> String {
    format!("[{}]", xs.iter().map(|s| format!("'{}'", s)).collect::<Vec<_>>().join(", "))
}

fn py_int_list<T: std::fmt::Display>(xs: &[T]) -> String {
    format!("[{}]", xs.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
}

fn card_repr(c: &Card) -> String {
    format!("Card(suit=<Suit.{}: {}>, rank=<Rank.{}: {}>)", SUIT_NAMES[c.suit as usize], c.suit, RANK_NAMES[c.rank as usize], c.rank)
}

fn first_max_by<T: Copy, K: PartialOrd>(xs: &[T], key: impl Fn(&T) -> K) -> Option<T> {
    let mut it = xs.iter();
    let mut best = *it.next()?;
    let mut bk = key(&best);
    for x in it {
        let k = key(x);
        if k > bk {
            best = *x;
            bk = k;
        }
    }
    Some(best)
}

fn first_min_by<T: Copy, K: PartialOrd>(xs: &[T], key: impl Fn(&T) -> K) -> Option<T> {
    let mut it = xs.iter();
    let mut best = *it.next()?;
    let mut bk = key(&best);
    for x in it {
        let k = key(x);
        if k < bk {
            best = *x;
            bk = k;
        }
    }
    Some(best)
}

pub struct Mt {
    key: [u32; 624],
    pos: usize,
}

impl Mt {
    pub fn new(seed: u32) -> Self {
        let mut m = Mt { key: [0; 624], pos: 624 };
        m.seed(seed);
        m
    }
    pub fn seed(&mut self, seed: u32) {
        let mut s = seed;
        for pos in 0..624usize {
            self.key[pos] = s;
            s = 1812433253u32.wrapping_mul(s ^ (s >> 30)).wrapping_add(pos as u32 + 1);
        }
        self.pos = 624;
    }
    fn regen(&mut self) {
        const N: usize = 624;
        const M: usize = 397;
        let mix = |u: u32, v: u32| -> u32 { (u & 0x8000_0000) | (v & 0x7fff_ffff) };
        for kk in 0..N - M {
            let y = mix(self.key[kk], self.key[kk + 1]);
            self.key[kk] = self.key[kk + M] ^ (y >> 1) ^ if y & 1 != 0 { 0x9908_b0df } else { 0 };
        }
        for kk in N - M..N - 1 {
            let y = mix(self.key[kk], self.key[kk + 1]);
            self.key[kk] = self.key[kk + M - N] ^ (y >> 1) ^ if y & 1 != 0 { 0x9908_b0df } else { 0 };
        }
        let y = mix(self.key[N - 1], self.key[0]);
        self.key[N - 1] = self.key[M - 1] ^ (y >> 1) ^ if y & 1 != 0 { 0x9908_b0df } else { 0 };
        self.pos = 0;
    }
    pub fn next_u32(&mut self) -> u32 {
        if self.pos == 624 {
            self.regen();
        }
        let mut y = self.key[self.pos];
        self.pos += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }
    pub fn interval(&mut self, max: u32) -> u32 {
        if max == 0 {
            return 0;
        }
        let mut mask = max;
        mask |= mask >> 1;
        mask |= mask >> 2;
        mask |= mask >> 4;
        mask |= mask >> 8;
        mask |= mask >> 16;
        loop {
            let v = self.next_u32() & mask;
            if v <= max {
                return v;
            }
        }
    }
}

pub static NP_RNG: Mutex<Option<Mt>> = Mutex::new(None);

pub fn np_seed(seed: i64) -> R<()> {
    if !(0..=0xffff_ffff).contains(&seed) {
        return Err("ValueError: Seed must be between 0 and 2**32 - 1".into());
    }
    let mut g = NP_RNG.lock().unwrap();
    match g.as_mut() {
        Some(m) => m.seed(seed as u32),
        None => *g = Some(Mt::new(seed as u32)),
    }
    Ok(())
}

fn np_randint(low: i64, high: i64) -> i64 {
    let mut g = NP_RNG.lock().unwrap();
    let m = g.get_or_insert_with(|| Mt::new(0));
    let rng = (high - low - 1) as u64;
    if rng == 0 {
        return low;
    }
    let mut mask = rng;
    mask |= mask >> 1;
    mask |= mask >> 2;
    mask |= mask >> 4;
    mask |= mask >> 8;
    mask |= mask >> 16;
    loop {
        let v = m.next_u32() as u64 & mask;
        if v <= rng {
            return low + v as i64;
        }
    }
}

pub fn board_dealer_vuln(number: i64) -> (Seat, Vulnerability) {
    use Vulnerability::*;
    const V: [Vulnerability; 16] = [None, NS, EW, Both, NS, EW, Both, None, EW, Both, None, NS, Both, None, NS, EW];
    ((number - 1).rem_euclid(4) as Seat, V[(number - 1).rem_euclid(16) as usize])
}

fn ai_board(board: &BoardState) -> ai::Board {
    let tr = |t: &crate::models::Trick| ai::Trick { cards: t.cards.clone(), leader: t.leader };
    ai::Board {
        dealer: board.dealer,
        vulnerability: board.vul(),
        auction: board.auction.clone(),
        tricks: board.tricks.iter().map(tr).collect(),
        current_trick: board.current_trick.as_ref().map(tr),
    }
}

pub type HcpRanges = [(i64, i64); 4];
pub type ShapeRanges = [Vec<(i64, (i64, i64))>; 4];

pub fn derive_hcp_constraints(board: &BoardState, system: Option<&BiddingSystem>) -> HcpRanges {
    let mut ranges: HcpRanges = [(0, 37); 4];
    if board.auction.is_empty() {
        return ranges;
    }
    let nt_min = system.map_or(15, |s| s.one_nt_min_hcp);
    let nt_max = system.map_or(17, |s| s.one_nt_max_hcp);
    let strong_call: &str = system.map_or("2C", |s| s.strong_open_call.as_str());
    let precision_2d_three_suiter = system.is_some_and(|s| s.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter")));

    let mut first_action: [Option<&Bid>; 4] = [None; 4];
    let mut cur = board.dealer;
    for b in &board.auction {
        if first_action[cur as usize].is_none() && !b.is_pass {
            first_action[cur as usize] = Some(b);
        }
        cur = seat_next(cur);
    }
    let range_for = |b: Option<&Bid>| -> (i64, i64) {
        let Some(b) = b else { return (0, 9) };
        if b.is_double || b.is_redouble {
            return (0, 37);
        }
        let Some(suit) = b.suit else { return (0, 37) };
        if b.level == 1 {
            if suit == NOTRUMP {
                return (nt_min, nt_max);
            }
            if strong_call == "1C" && suit == CLUBS {
                return (16, 37);
            }
            if strong_call == "1C" {
                return (10, 15);
            }
            return (10, 21);
        }
        if b.level == 2 {
            if suit == CLUBS {
                if strong_call == "2C" {
                    return (22, 37);
                }
                return (11, 15);
            }
            if suit == DIAMONDS {
                if precision_2d_three_suiter {
                    return (11, 15);
                }
                return (5, 11);
            }
            if suit == NOTRUMP {
                return (20, 22);
            }
            return (5, 11);
        }
        if b.level == 3 {
            if suit == NOTRUMP {
                return (0, 21);
            }
            return (4, 10);
        }
        if b.level == 4 {
            if suit == NOTRUMP {
                return (0, 37);
            }
            return (4, 10);
        }
        (0, 37)
    };
    for s in 0..4usize {
        ranges[s] = range_for(first_action[s]);
    }
    ranges
}

pub fn derive_shape_constraints(board: &BoardState, system: Option<&BiddingSystem>) -> ShapeRanges {
    let mut shapes: ShapeRanges = Default::default();
    if board.auction.is_empty() {
        return shapes;
    }
    let strong_call: &str = system.map_or("2C", |s| s.strong_open_call.as_str());
    let precision_2d_three_suiter = system.is_some_and(|s| s.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter")));
    let open_1m_min_clubs: i64 = if strong_call == "2C" { 3 } else { 2 };

    let mut first_action: [Option<&Bid>; 4] = [None; 4];
    let mut cur = board.dealer;
    for b in &board.auction {
        if first_action[cur as usize].is_none() && !b.is_pass {
            first_action[cur as usize] = Some(b);
        }
        cur = seat_next(cur);
    }
    let all4 = || -> Vec<(i64, (i64, i64))> { [SPADES, HEARTS, DIAMONDS, CLUBS].iter().map(|&s| (s as i64, (2, 5))).collect() };
    let shape_for = |b: Option<&Bid>| -> Vec<(i64, (i64, i64))> {
        let Some(b) = b else { return vec![] };
        if b.is_pass || b.is_double || b.is_redouble {
            return vec![];
        }
        let Some(suit) = b.suit else { return vec![] };
        let sv = suit as i64;
        if b.level == 1 && suit == NOTRUMP {
            return all4();
        }
        if b.level == 1 && (suit == HEARTS || suit == SPADES) {
            return vec![(sv, (5, 13))];
        }
        if b.level == 1 && (suit == CLUBS || suit == DIAMONDS) {
            if strong_call == "1C" && suit == CLUBS {
                return vec![];
            }
            return vec![(sv, (open_1m_min_clubs, 13)), (HEARTS as i64, (0, 4)), (SPADES as i64, (0, 4))];
        }
        if b.level == 2 {
            if suit == CLUBS {
                if strong_call == "2C" {
                    return vec![];
                }
                return vec![(sv, (6, 13))];
            }
            if suit == DIAMONDS {
                if precision_2d_three_suiter {
                    return vec![(DIAMONDS as i64, (0, 1)), (HEARTS as i64, (3, 6)), (SPADES as i64, (3, 6))];
                }
                return vec![(sv, (5, 6))];
            }
            if suit == NOTRUMP {
                return all4();
            }
            return vec![(sv, (5, 6))];
        }
        if b.level == 3 && suit != NOTRUMP {
            return vec![(sv, (6, 7))];
        }
        if b.level == 4 && matches!(suit, HEARTS | SPADES | CLUBS | DIAMONDS) {
            return vec![(sv, (6, 8))];
        }
        vec![]
    };
    for s in 0..4usize {
        shapes[s] = shape_for(first_action[s]);
    }
    shapes
}

#[allow(clippy::too_many_arguments)]
pub fn position_override_card(
    tied_cards: &[u8],
    board: &BoardState,
    seat: Seat,
    current_trick_cards: &[Card],
    lead_suit: Option<Suit>,
    declarer: Option<Seat>,
    legal_in_suit: Option<&[u8]>,
) -> R<Option<u8>> {
    let (Some(declarer), Some(lead_suit)) = (declarer, lead_suit) else { return Ok(None) };
    if tied_cards.is_empty() {
        return Ok(None);
    }
    let dummy = seat_partner(declarer);
    let is_defender = seat != declarer && seat != dummy;
    if !is_defender {
        return Ok(None);
    }
    let trick_leader = if !current_trick_cards.is_empty() { seat_mod(seat as i64 - current_trick_cards.len() as i64) } else { return Ok(None) };
    let trump = board.contract.map(|c| c.suit);
    if trump == Some(lead_suit) {
        return Ok(None);
    }
    let tied_in_suit: Vec<u8> = tied_cards.iter().copied().filter(|&c| c / 13 == lead_suit).collect();
    if tied_in_suit.is_empty() {
        let Some(hand_d) = board.hand(seat) else { return Ok(None) };
        let mut by_suit: Vec<(u8, Vec<u8>)> = Vec::new();
        for &c in tied_cards {
            match by_suit.iter_mut().find(|(s, _)| *s == c / 13) {
                Some((_, v)) => v.push(c),
                None => by_suit.push((c / 13, vec![c])),
            }
        }
        let mut best_suit: Option<u8> = None;
        let mut best_hcp = 0i64;
        for (su, _) in &by_suit {
            if trump == Some(*su) {
                continue;
            }
            let shcp: i64 = hand_d.cards.iter().filter(|c| c.suit == *su).map(|c| if c.rank <= 3 { 4 - c.rank as i64 } else { 0 }).sum();
            if shcp > best_hcp {
                best_hcp = shcp;
                best_suit = Some(*su);
            }
        }
        if let Some(bs_) = best_suit {
            if best_hcp >= 2 {
                let small: Vec<u8> = by_suit.iter().find(|(s, _)| *s == bs_).unwrap().1.iter().copied().filter(|c| c % 13 >= 4).collect();
                if !small.is_empty() {
                    return Ok(first_min_by(&small, |c| c % 13));
                }
            }
        }
        return Ok(first_max_by(tied_cards, |c| c % 13));
    }

    let mut played_in_suit = 0i64;
    for trick in &board.tricks {
        for (i, c) in trick.cards.iter().enumerate() {
            let ps = seat_mod(trick.leader as i64 + i as i64);
            if ps == seat && c.suit == lead_suit {
                played_in_suit += 1;
            }
        }
    }
    if played_in_suit > 1 {
        return Ok(None);
    }
    if played_in_suit == 0 && seat_partner(trick_leader) != seat {
        return Ok(None);
    }
    let hand = board.hand(seat);
    let remaining_in_suit = hand.map_or(0, |h| h.cards.iter().filter(|c| c.suit == lead_suit).count() as i64);
    let original_count = played_in_suit + remaining_in_suit;

    let led_card = current_trick_cards[0];
    let led_is_honor = led_card.rank <= 1;
    if played_in_suit == 0 && seat_partner(trick_leader) == seat && led_is_honor {
        let hand = hand.ok_or("AttributeError: 'NoneType' object has no attribute 'cards'")?;
        let suit_hcp_held: i64 = hand.cards.iter().filter(|c| c.suit == lead_suit).map(|c| if c.rank <= 3 { 4 - c.rank as i64 } else { 0 }).sum();
        let pool: &[u8] = match legal_in_suit {
            Some(l) if !l.is_empty() => l,
            _ => &tied_in_suit,
        };
        let small_pool: Vec<u8> = pool.iter().copied().filter(|c| c % 13 >= 4).collect();
        if !small_pool.is_empty() {
            if suit_hcp_held >= 1 {
                return Ok(first_min_by(&small_pool, |c| c % 13));
            }
            return Ok(first_max_by(&small_pool, |c| c % 13));
        }
        return Ok(None);
    }
    if matches!(original_count, 2 | 4 | 6) {
        return Ok(first_max_by(&tied_in_suit, |c| c % 13));
    }
    if matches!(original_count, 3 | 5) {
        let small_tied: Vec<u8> = tied_in_suit.iter().copied().filter(|c| c % 13 >= 4).collect();
        if !small_tied.is_empty() {
            return Ok(first_min_by(&small_tied, |c| c % 13));
        }
        return Ok(None);
    }
    Ok(None)
}

impl Engine {
    pub fn new(sys_dir: &str, data_dir: &str, config_path: Option<String>, verbose: bool) -> Self {
        Engine {
            verbose,
            initialized: false,
            dds_present: false,
            current_system: "DEFAULT".to_string(),
            cardplay_relax_inference: 0,
            config_path,
            sys_dir: PathBuf::from(sys_dir),
            data_dir: PathBuf::from(data_dir),
            native_bidding_system: None,
        }
    }

    pub fn initialize(&mut self) -> bool {
        if self.initialized {
            return true;
        }
        self.dds_present = true;
        self.initialized = true;
        if self.verbose {
            println!("Engine initialized (DDS only, NN-free).");
            println!("DDS Solver version: {} (system)", crate::dds::LIB_NAME);
        }
        true
    }

    pub fn set_bidding_system(&mut self, name: &str) -> bool {
        self.current_system = name.to_string();
        let _ = guard(|| bs::set_play_system(&self.sys_dir, Some(name)));
        if self.verbose {
            println!("Bidding system set to: {}", name);
        }
        true
    }

    pub fn all_hands_visible(board: &BoardState) -> bool {
        let mut played = [0usize; 4];
        for t in &board.tricks {
            for i in 0..t.cards.len() {
                played[seat_mod(t.leader as i64 + i as i64) as usize] += 1;
            }
        }
        if let Some(t) = &board.current_trick {
            for i in 0..t.cards.len() {
                played[seat_mod(t.leader as i64 + i as i64) as usize] += 1;
            }
        }
        for s in 0..4usize {
            let remaining = board.hands[s].as_ref().map_or(0, |h| h.cards.len());
            if remaining + played[s] == 0 {
                return false;
            }
        }
        true
    }

    pub fn get_available_systems(&self) -> Vec<&'static str> {
        SYSTEM_CONFIGS.iter().map(|(k, _)| *k).collect()
    }

    pub fn get_current_system(&self) -> &str {
        &self.current_system
    }

    pub fn is_ready(&self) -> bool {
        self.initialized
    }

    pub fn cleanup(&mut self) {
        self.dds_present = false;
        self.initialized = false;
    }

    pub fn shutdown(&mut self) {
        self.cleanup();
    }

    pub fn get_bid(&self, board: &BoardState, seat: Seat) -> EngineResponse {
        let sys_name = match &self.native_bidding_system {
            Some(s) if !s.is_empty() => s.clone(),
            _ => "SAYC".to_string(),
        };
        let system = sysm::get_system(&self.sys_dir, &sys_name);
        let pass = Bid { is_pass: true, ..Default::default() };
        let hand = match board.hand(seat) {
            Some(h) if !h.cards.is_empty() => h,
            _ => return EngineResponse::new(Action::Bid(pass), "NoHand"),
        };
        let run = || -> R<Bid> {
            let eval_ = bb::evaluate_hand(hand);
            let state = bb::parse_auction(seat, board.dealer, &board.auction, board.vul());
            let chosen = nb_top::decide_bid(&self.data_dir, &state, &eval_, &system, Some(hand))?;
            bb::legalize_bid(Some(&chosen), state.seat, &state.bids)
        };
        match guard(run).and_then(|r| r) {
            Ok(chosen) => {
                let mut r = EngineResponse::new(Action::Bid(chosen.clone()), &format!("Native ({})", system.name));
                r.candidates = Some(Candidates::Bids(vec![BidCandidate { bid: chosen.clone(), score: 1.0, explanation: chosen.explanation.clone() }]));
                r.quality = 0.6;
                r
            }
            Err(ex) => EngineResponse::new(Action::Bid(pass), &format!("NativeError: {}", strip_exc_type(&ex))),
        }
    }

    pub fn get_opening_lead(&self, board: &BoardState) -> EngineResponse {
        match guard(|| self.opening_lead_inner(board)).and_then(|r| r) {
            Ok(r) => r,
            Err(e) => {
                if self.verbose {
                    println!("Error getting opening lead: {}", e);
                }
                EngineResponse::new(Action::None, "Error")
            }
        }
    }

    fn opening_lead_inner(&self, board: &BoardState) -> R<EngineResponse> {
        let Some(contract) = board.contract else { return Ok(EngineResponse::new(Action::None, "NoContract")) };
        let leader = seat_next(contract.declarer);
        let Some(hand) = board.hand(leader) else { return Ok(EngineResponse::new(Action::None, "NoHand")) };
        let decision = native_lead::select_opening_lead(hand, &contract, &board.auction, board.dealer, leader, board.vulnerability)?;
        let parts: Vec<&str> = [decision.suit_choice_reason.as_str(), decision.card_choice_reason.as_str()].into_iter().filter(|r| !r.is_empty()).collect();
        let reason = parts.join(" ").trim().to_string();
        let d = lead_sim::Dirs { dd: &self.data_dir, sys: &self.sys_dir };
        let sim = lead_sim::choose_opening_lead(board, leader, decision.card, None, &d);
        if let Some((c, why)) = sim {
            let mut r = EngineResponse::new(Action::Card(c), "sim-lead");
            r.candidates = Some(Candidates::Cards(vec![CardCandidate { card: c, score: 1.0, expected_tricks: None }]));
            r.reason = why;
            r.reason_tag = "Opening lead".into();
            return Ok(r);
        }
        let mut r = EngineResponse::new(Action::Card(decision.card), "native-lead");
        r.candidates = Some(Candidates::Cards(vec![CardCandidate { card: decision.card, score: 1.0, expected_tricks: None }]));
        r.reason = if reason.is_empty() { "Opening lead from the standard lead tables.".to_string() } else { reason };
        r.reason_tag = "Opening lead".into();
        Ok(r)
    }

    fn legal_cards(hand: &Hand, cur: &[Card]) -> (Option<Suit>, Vec<Card>) {
        let lead_suit = cur.first().map(|c| c.suit);
        let legal = match lead_suit {
            Some(ls) => {
                let sc: Vec<Card> = hand.cards.iter().copied().filter(|c| c.suit == ls).collect();
                if sc.is_empty() { hand.cards.clone() } else { sc }
            }
            None => hand.cards.clone(),
        };
        (lead_suit, legal)
    }

    pub fn get_card_play(&self, board: &BoardState, seat: Seat, cur: &[Card]) -> R<EngineResponse> {
        let hand = match board.hand(seat) {
            Some(h) if !h.cards.is_empty() => h,
            _ => return Ok(EngineResponse::new(Action::None, "NoCards")),
        };
        let (lead_suit, legal_cards) = Self::legal_cards(hand, cur);
        if legal_cards.is_empty() {
            return Ok(EngineResponse::new(Action::None, "NoCards"));
        }
        if board.contract.is_some() {
            let planned = guard(|| cardplay_plan::planned_card(board, seat, cur))?;
            if let Some(p) = planned {
                if legal_cards.iter().any(|c| c.suit == p.suit && c.rank == p.rank) {
                    return Ok(EngineResponse::card(
                        Some(p),
                        "Fallback-Planner",
                        "Following the strategic card-play plan for this deal (the double-dummy solve was unavailable here).",
                        "Card-play plan",
                    ));
                }
            }
        }
        let is_discard = lead_suit.is_some() && !legal_cards.iter().any(|c| Some(c.suit) == lead_suit);
        if is_discard {
            if let Some(contract) = board.contract {
                let safe = guard(|| cardplay_planner::filter_safe_discards(&legal_cards, board, seat, cur, contract.declarer))?;
                let pick = first_max_by(&safe, |c| (c.rank, c.suit)).ok_or("ValueError: max() arg is an empty sequence")?;
                return Ok(EngineResponse::card(
                    Some(pick),
                    "Fallback",
                    "Void in the led suit \u{2014} discarding the lowest safe card, keeping our winners and guards.",
                    "Discard",
                ));
            }
        }
        Ok(EngineResponse::card(Some(legal_cards[0]), "Fallback", "Following suit with a low card.", "Follow suit"))
    }

    pub fn analyze_double_dummy(&mut self, board: &BoardState) -> Option<dds::DdTable> {
        if !Self::all_hands_visible(board) {
            return None;
        }
        if !self.initialized && !self.initialize() {
            return None;
        }
        match solve_table(board) {
            Ok(t) => Some(t),
            Err(e) => {
                if self.verbose {
                    println!("Error in DD analysis: {}", e);
                }
                None
            }
        }
    }

    pub fn get_dd_tricks(&mut self, board: &BoardState, suit: Suit, seat: Seat) -> Option<i32> {
        if !Self::all_hands_visible(board) {
            return None;
        }
        if !self.initialized && !self.initialize() {
            return None;
        }
        match solve_table(board) {
            Ok(t) => t.get(seat as usize).and_then(|row| row.get(suit as usize)).copied().flatten(),
            Err(e) => {
                if self.verbose {
                    println!("Error in DD solve: {}", e);
                }
                None
            }
        }
    }

    pub fn can_claim_remaining(&self, board: &BoardState) -> Option<ClaimInfo> {
        self.claim_for(board, None)
    }

    pub fn can_claim_by(&self, board: &BoardState, claimer_ns: bool) -> Option<ClaimInfo> {
        self.claim_for(board, Some(claimer_ns))
    }

    fn claim_for(&self, board: &BoardState, claimer: Option<bool>) -> Option<ClaimInfo> {
        if !Self::all_hands_visible(board) {
            return None;
        }
        let contract = board.contract?;
        let played = board.declarer_tricks + board.defense_tricks;
        if played >= 13 {
            return None;
        }
        let remaining = 13 - played;
        if remaining < 2 {
            return None;
        }
        let cur_trick = board.current_trick.as_ref();
        let cards_in_cur: &[Card] = cur_trick.map_or(&[], |t| &t.cards);
        let leader_seat = match cur_trick {
            Some(t) if !cards_in_cur.is_empty() => t.leader,
            _ => {
                let last = board.tricks.last()?;
                last.winner?
            }
        };
        let max_tricks = (|| -> Option<i32> {
            let mut remaining_cards: Vec<Vec<Card>> = Vec::new();
            for s in 0..4usize {
                remaining_cards.push(board.hands[s].as_ref()?.cards.clone());
            }
            let drop = |rc: &mut Vec<Vec<Card>>, seat: Seat, card: &Card| {
                let bucket = &mut rc[seat as usize];
                if let Some(i) = bucket.iter().position(|x| x.suit == card.suit && x.rank == card.rank) {
                    bucket.remove(i);
                }
            };
            for tk in &board.tricks {
                let mut s = tk.leader;
                for c in &tk.cards {
                    drop(&mut remaining_cards, s, c);
                    s = seat_mod(s as i64 + 1);
                }
            }
            if let Some(t) = cur_trick {
                let mut s = t.leader;
                for c in &t.cards {
                    drop(&mut remaining_cards, s, c);
                    s = seat_mod(s as i64 + 1);
                }
            }
            const RANK_CHAR: &[u8; 13] = b"AKQJT98765432";
            let hand_pbn = |cards: &[Card]| -> String {
                let mut parts: Vec<String> = Vec::new();
                for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                    let mut ranks: Vec<u8> = cards.iter().filter(|c| c.suit == su).map(|c| c.rank).collect();
                    ranks.sort();
                    let s: String = ranks.iter().map(|&r| RANK_CHAR[r as usize] as char).collect();
                    parts.push(if s.is_empty() { "-".to_string() } else { s });
                }
                parts.join(".")
            };
            let pbn = format!("N:{}", [NORTH, EAST, SOUTH, WEST].iter().map(|&s| hand_pbn(&remaining_cards[s as usize])).collect::<Vec<_>>().join(" "));
            let strain_i = contract.suit as i32 + 1;
            let cur52: Vec<u8> = cards_in_cur.iter().map(|c| c.suit * 13 + c.rank).collect();
            if pbn_too_long(&pbn).is_some() {
                return None;
            }
            let results = dds::solve(strain_i, leader_seat as i32, &cur52, &[pbn.as_str()], 3);
            if results.is_empty() {
                return None;
            }
            results.iter().flat_map(|(_, v)| v.iter().copied()).filter(|t| (0..=13).contains(t)).max()
        })()?;
        if let Some(claimer_ns) = claimer {
            let mover_ns = seat_is_ns(seat_mod(leader_seat as i64 + cards_in_cur.len() as i64));
            let claimer_takes = if claimer_ns == mover_ns { max_tricks as i64 } else { remaining - max_tricks as i64 };
            if claimer_takes < remaining {
                return None;
            }
            let declarer_side = claimer_ns == seat_is_ns(contract.declarer);
            let (declarer_takes, defense_takes) = if declarer_side { (remaining, 0) } else { (0, remaining) };
            return Some(ClaimInfo {
                claimer_side: if claimer_ns { "NS" } else { "EW" },
                tricks_to_claim: remaining,
                declarer_side_tricks: board.declarer_tricks + declarer_takes,
                defense_side_tricks: board.defense_tricks + defense_takes,
            });
        }
        if (max_tricks as i64) < remaining {
            return None;
        }
        let leader_is_ns = seat_is_ns(leader_seat);
        let declarer_is_ns = seat_is_ns(contract.declarer);
        let (declarer_takes, defense_takes) = if leader_is_ns == declarer_is_ns { (remaining, 0) } else { (0, remaining) };
        Some(ClaimInfo {
            claimer_side: if leader_is_ns { "NS" } else { "EW" },
            tricks_to_claim: remaining,
            declarer_side_tricks: board.declarer_tricks + declarer_takes,
            defense_side_tricks: board.defense_tricks + defense_takes,
        })
    }

    pub fn get_dd_card_play(&mut self, board: &BoardState, seat: Seat, cur: &[Card]) -> R<EngineResponse> {
        if !Self::all_hands_visible(board) {
            return Ok(EngineResponse::new(Action::None, "NoDD"));
        }
        if !self.initialized && !self.initialize() {
            return Ok(EngineResponse::new(Action::None, "Error"));
        }
        let hand = match board.hand(seat) {
            Some(h) if !h.cards.is_empty() => h,
            _ => return Ok(EngineResponse::new(Action::None, "NoCards")),
        };
        let (lead_suit, legal_cards) = Self::legal_cards(hand, cur);
        if legal_cards.is_empty() {
            return Ok(EngineResponse::new(Action::None, "NoCards"));
        }
        if legal_cards.len() == 1 {
            return Ok(EngineResponse::new(Action::Card(legal_cards[0]), "DD-Forced"));
        }
        let mut best_card: Option<Card> = None;
        let mut best_tricks: i64 = -1;
        let mut candidates: Vec<CardCandidate> = Vec::new();
        for &card in &legal_cards {
            let score: i64 = match lead_suit {
                None => hand.suit_length(card.suit) as i64 * 10 + (13 - card.rank as i64),
                Some(ls) if card.suit == ls => 13 - card.rank as i64,
                Some(_) => -(hand.suit_length(card.suit) as i64) * 10 + card.rank as i64,
            };
            candidates.push(CardCandidate { card, score: score as f64, expected_tricks: None });
            if score > best_tricks {
                best_tricks = score;
                best_card = Some(card);
            }
        }
        candidates.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        let mut r = EngineResponse::new(Action::Card(best_card.unwrap_or(legal_cards[0])), "DD");
        r.candidates = Some(Candidates::Cards(candidates));
        Ok(r)
    }

    pub fn calculate_score(&self, contract: Option<&Contract>, tricks: i32, vulnerable: bool) -> i64 {
        match contract {
            Some(c) => scoring::calculate_contract_score(c, tricks, vulnerable) as i64,
            None => {
                if self.verbose {
                    println!("Error calculating score: 'NoneType' object has no attribute 'level'");
                }
                0
            }
        }
    }

    pub fn random_deal(&self, board_number: Option<i64>) -> R<BoardState> {
        let board_number = match board_number {
            Some(n) => n,
            None => np_randint(1, 1000),
        };
        np_seed(board_number)?;
        let mut all_cards: Vec<u8> = (0..52).collect();
        {
            let mut g = NP_RNG.lock().unwrap();
            let m = g.as_mut().unwrap();
            for i in (1..all_cards.len()).rev() {
                let j = m.interval(i as u32) as usize;
                all_cards.swap(i, j);
            }
        }
        let mut board = BoardState { board_number, ..Default::default() };
        let (dealer, vuln) = board_dealer_vuln(board_number);
        board.dealer = dealer;
        board.vulnerability = Some(vuln);
        for (i, seat) in [NORTH, EAST, SOUTH, WEST].iter().enumerate() {
            board.hands[*seat as usize] = Some(Hand { cards: all_cards[i * 13..(i + 1) * 13].iter().map(|&c| Card::from_code52(c)).collect() });
        }
        Ok(board)
    }

    pub fn get_mc_card_play(&mut self, board: &BoardState, seat: Seat, cur: &[Card], num_samples: i64) -> R<EngineResponse> {
        let debug_log = std::env::var("MC_DEBUG_LOG").ok().filter(|v| !v.is_empty());
        let log_fb = |reason: &str| {
            if let Some(p) = &debug_log {
                if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(p) {
                    let _ = writeln!(f, "{}", reason);
                }
            }
        };
        if !self.initialized && !self.initialize() {
            return Ok(EngineResponse::new(Action::None, "Error"));
        }
        match guard(|| self.mc_inner(board, seat, cur, num_samples, &log_fb)).and_then(|r| r) {
            Ok(Mc::Done(r)) => Ok(r),
            Ok(Mc::Fallback) => self.get_card_play(board, seat, cur),
            Err(e) => {
                if self.verbose {
                    println!("Error in MC card play: {}", e);
                }
                log_fb(&format!("outer-exception:{}", exception_text(&e)));
                self.get_card_play(board, seat, cur)
            }
        }
    }

    fn mc_inner(&self, board: &BoardState, seat: Seat, cur: &[Card], num_samples: i64, log_fb: &dyn Fn(&str)) -> R<Mc> {
        let hand = match board.hand(seat) {
            Some(h) if !h.cards.is_empty() => h,
            _ => return Ok(Mc::Done(EngineResponse::new(Action::None, "NoCards"))),
        };
        let (lead_suit, legal_cards) = Self::legal_cards(hand, cur);
        if legal_cards.len() <= 1 {
            return Ok(Mc::Done(EngineResponse::card(legal_cards.first().copied(), "MC-Forced", "Only one legal card to play.", "Forced")));
        }
        if let Some(p) = cardplay_plan::planned_card(board, seat, cur) {
            if legal_cards.iter().any(|c| c.suit == p.suit && c.rank == p.rank) {
                return Ok(Mc::Done(EngineResponse::card(
                    Some(p),
                    "MC-Planner",
                    "Following the strategic card-play plan for this deal (e.g. drawing trumps) \u{2014} textbook knowledge the double-dummy score can't see at the single-card level.",
                    "Card-play plan",
                )));
            }
        }
        let mut known: [Option<BTreeSet<u8>>; 4] = Default::default();
        known[seat as usize] = Some(hand.cards.iter().map(|c| c.code52()).collect());
        if let Some(contract) = board.contract {
            let dummy_seat = seat_partner(contract.declarer);
            if let Some(dh) = board.hand(dummy_seat) {
                if !dh.cards.is_empty() {
                    known[dummy_seat as usize] = Some(dh.cards.iter().map(|c| c.code52()).collect());
                }
            }
            if seat == dummy_seat {
                if let Some(dh) = board.hand(contract.declarer) {
                    if !dh.cards.is_empty() {
                        known[contract.declarer as usize] = Some(dh.cards.iter().map(|c| c.code52()).collect());
                    }
                }
            }
        }
        let mut played_cards: BTreeSet<u8> = BTreeSet::new();
        for t in &board.tricks {
            for c in &t.cards {
                played_cards.insert(c.code52());
            }
        }
        for c in cur {
            played_cards.insert(c.code52());
        }
        let mut shown_out = [0u8; 4];
        for t in &board.tricks {
            if let Some(first) = t.cards.first() {
                let led = first.suit;
                for (i, c) in t.cards.iter().enumerate() {
                    let player = seat_mod(t.leader as i64 + i as i64);
                    if c.suit != led {
                        shown_out[player as usize] |= 1 << led;
                    }
                }
            }
        }
        let mut all_known: BTreeSet<u8> = BTreeSet::new();
        for k in known.iter().flatten() {
            all_known.extend(k.iter().copied());
        }
        all_known.extend(played_cards.iter().copied());
        let unknown_cards: Vec<u8> = (0..52u8).filter(|c| !all_known.contains(c)).collect();
        let unknown_seats: Vec<Seat> = (0..4u8).filter(|&s| known[s as usize].is_none()).collect();

        let mut played_per_seat = [0i64; 4];
        for t in &board.tricks {
            for i in 0..t.cards.len() {
                played_per_seat[seat_mod(t.leader as i64 + i as i64) as usize] += 1;
            }
        }
        if !cur.is_empty() {
            let cur_leader = seat_mod(seat as i64 - cur.len() as i64);
            for i in 0..cur.len() {
                played_per_seat[seat_mod(cur_leader as i64 + i as i64) as usize] += 1;
            }
        }
        let mut played_hcp_seat = [0i64; 4];
        let mut played_len_seat = [[0i64; 4]; 4];
        {
            let mut note = |p: Seat, c: &Card| {
                played_len_seat[p as usize][c.suit as usize] += 1;
                if c.rank <= 3 {
                    played_hcp_seat[p as usize] += 4 - c.rank as i64;
                }
            };
            for t in &board.tricks {
                for (i, c) in t.cards.iter().enumerate() {
                    note(seat_mod(t.leader as i64 + i as i64), c);
                }
            }
            if !cur.is_empty() {
                let cur_leader = seat_mod(seat as i64 - cur.len() as i64);
                for (i, c) in cur.iter().enumerate() {
                    note(seat_mod(cur_leader as i64 + i as i64), c);
                }
            }
        }
        let fix_ranges = crate::fixes::on_actor("MC_REMAINING_RANGES");
        let mut cards_per_seat = [0i64; 4];
        for s in 0..4usize {
            cards_per_seat[s] = match &known[s] {
                Some(k) => k.len() as i64,
                None => match &board.hands[s] {
                    Some(h) if !h.cards.is_empty() => h.cards.len() as i64,
                    _ => (13 - played_per_seat[s]).max(0),
                },
            };
        }
        let trump_suit = board.contract.map_or(NOTRUMP, |c| c.suit);
        let trick_leader = if !cur.is_empty() { seat_mod(seat as i64 - cur.len() as i64) } else { seat };
        let current_trick_52: Vec<u8> = cur.iter().map(|c| c.code52()).collect();

        let mut effective = shown_out;
        for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if !unknown_cards.iter().any(|c| c / 13 == su) {
                continue;
            }
            let eligible = unknown_seats.iter().any(|&s| effective[s as usize] & (1 << su) == 0);
            if !eligible {
                for &s in &unknown_seats {
                    effective[s as usize] &= !(1 << su);
                }
            }
        }

        let sys_obj = sysm::get_system(&self.sys_dir, &self.current_system);
        let inferred = guard(|| {
            let b = ai_board(board);
            let mut c = ai::infer_constraints(&b, Some(&sys_obj));
            ai::tighten_from_play(&b, &mut c);
            let h: HcpRanges = {
                let v = ai::hcp_ranges_from_constraints(&c);
                let mut a = [(0i64, 37i64); 4];
                for (s, r) in v {
                    a[s as usize] = r;
                }
                a
            };
            let sh: ShapeRanges = {
                let v = ai::shape_ranges_from_constraints(&c);
                let mut a: ShapeRanges = Default::default();
                for (s, r) in v {
                    a[s as usize] = r;
                }
                a
            };
            (h, sh)
        });
        let (mut hcp_ranges, mut shape_ranges) = match inferred {
            Ok(x) => x,
            Err(_) => (derive_hcp_constraints(board, Some(&sys_obj)), derive_shape_constraints(board, Some(&sys_obj))),
        };
        let fmt_ranges = |r: &HcpRanges| -> String {
            format!("{{{}}}", (0..4usize).map(|s| format!("'{}': ({}, {})", SEAT_NAMES[s], r[s].0, r[s].1)).collect::<Vec<_>>().join(", "))
        };
        let mut shapes_dropped = false;
        if self.cardplay_relax_inference != 0 {
            let slack = self.cardplay_relax_inference;
            if debug_on(log_fb) {
                log_fb(&format!("pre-relax-hcp ranges={}", fmt_ranges(&hcp_ranges)));
            }
            for r in hcp_ranges.iter_mut() {
                *r = ((0i64).max(r.0 - slack), (37i64).min(r.1 + slack));
            }
            shapes_dropped = true;
            shape_ranges = Default::default();
            if debug_on(log_fb) {
                log_fb(&format!("post-relax-hcp slack={} ranges={}", slack, fmt_ranges(&hcp_ranges)));
            }
        }
        let _ = shapes_dropped;
        let hcp_of_c52 = |i: u8| -> i64 {
            let rank = i % 13;
            if rank < 4 { [4, 3, 2, 1][rank as usize] } else { 0 }
        };
        let mut known_hcp = [0i64; 4];
        for s in 0..4usize {
            if let Some(k) = &known[s] {
                known_hcp[s] = k.iter().map(|&c| hcp_of_c52(c)).sum();
            }
        }

        let mut sample_hands_pbn: Vec<String> = Vec::new();
        for relax_level in 0..3 {
            if !sample_hands_pbn.is_empty() {
                break;
            }
            let active_shown_out: [u8; 4] = if relax_level >= 2 { [0; 4] } else { effective };
            let use_constraints = relax_level == 0;
            for _ in 0..num_samples {
                let mut pool = unknown_cards.clone();
                with_rng(|r| r.shuffle(&mut pool));
                let mut sample: [Vec<u8>; 4] = Default::default();
                for s in 0..4usize {
                    if let Some(k) = &known[s] {
                        sample[s] = k.iter().copied().collect();
                    }
                }
                let mut remaining = [0i64; 4];
                for &s in &unknown_seats {
                    remaining[s as usize] = cards_per_seat[s as usize];
                }
                let mut valid = true;
                for &c52 in &pool {
                    let c_suit = c52 / 13;
                    let eligible: Vec<Seat> = unknown_seats.iter().copied().filter(|&s| remaining[s as usize] > 0 && active_shown_out[s as usize] & (1 << c_suit) == 0).collect();
                    if eligible.is_empty() {
                        valid = false;
                        break;
                    }
                    let weights: Vec<f64> = eligible.iter().map(|&s| remaining[s as usize] as f64).collect();
                    let chosen = *with_rng(|r| r.choices_weighted(&eligible, &weights, 1)[0]);
                    sample[chosen as usize].push(c52);
                    remaining[chosen as usize] -= 1;
                }
                if !valid || unknown_seats.iter().any(|&s| remaining[s as usize] > 0) {
                    continue;
                }
                if use_constraints {
                    let mut ok = true;
                    for &s in &unknown_seats {
                        let (lo, hi) = hcp_ranges[s as usize];
                        let mut hcp = known_hcp[s as usize] + sample[s as usize].iter().map(|&c| hcp_of_c52(c)).sum::<i64>();
                        if fix_ranges {
                            hcp += played_hcp_seat[s as usize];
                        }
                        if hcp < lo || hcp > hi {
                            ok = false;
                            break;
                        }
                    }
                    if !ok {
                        if debug_on(log_fb) {
                            log_fb("sample-rejected-hcp");
                        }
                        continue;
                    }
                    let mut ok = true;
                    for &s in &unknown_seats {
                        let seat_shape = &shape_ranges[s as usize];
                        if seat_shape.is_empty() {
                            continue;
                        }
                        let mut seat_cards: BTreeSet<u8> = sample[s as usize].iter().copied().collect();
                        if let Some(k) = &known[s as usize] {
                            seat_cards.extend(k.iter().copied());
                        }
                        for (suit_val, (mn, mx)) in seat_shape {
                            let mut n = seat_cards.iter().filter(|&&c| (c / 13) as i64 == *suit_val).count() as i64;
                            if fix_ranges {
                                n += played_len_seat[s as usize][*suit_val as usize];
                            }
                            if n < *mn || n > *mx {
                                ok = false;
                                break;
                            }
                        }
                        if !ok {
                            break;
                        }
                    }
                    if !ok {
                        if debug_on(log_fb) {
                            log_fb("sample-rejected-shape");
                        }
                        continue;
                    }
                }
                let mut hand_strs: Vec<String> = Vec::new();
                for s in [NORTH, EAST, SOUTH, WEST] {
                    let mut suits: [String; 4] = Default::default();
                    let mut cs = sample[s as usize].clone();
                    cs.sort();
                    for c in cs {
                        suits[(c / 13) as usize].push(rank_to_char(c % 13));
                    }
                    hand_strs.push(suits.iter().map(|x| if x.is_empty() { "-".to_string() } else { x.clone() }).collect::<Vec<_>>().join("."));
                }
                sample_hands_pbn.push(format!("N:{}", hand_strs.join(" ")));
            }
        }

        if sample_hands_pbn.is_empty() {
            let shown_txt: Vec<String> = (0..4usize)
                .filter(|&s| shown_out[s] != 0)
                .map(|s| {
                    let names: Vec<String> = (0..4u8).filter(|&su| shown_out[s] & (1 << su) != 0).map(|su| SUIT_NAMES[su as usize].to_string()).collect();
                    format!("'{}': {}", SEAT_NAMES[s], py_str_list(&names))
                })
                .collect();
            log_fb(&format!(
                "no-valid-samples seat={} trump={} leader={} unknown_seats={} cards_per_seat={{{}}} shown_out={{{}}} unknown_cards_n={} cur_trick={}",
                seat_name(seat),
                SUIT_NAMES[trump_suit as usize],
                seat_name(trick_leader),
                py_str_list(&unknown_seats.iter().map(|&s| seat_name(s).to_string()).collect::<Vec<_>>()),
                (0..4usize).map(|s| format!("'{}': {}", SEAT_NAMES[s], cards_per_seat[s])).collect::<Vec<_>>().join(", "),
                shown_txt.join(", "),
                unknown_cards.len(),
                py_int_list(&current_trick_52),
            ));
            return Ok(Mc::Fallback);
        }

        if let Some(m) = sample_hands_pbn.iter().find_map(|p| pbn_too_long(p)) {
            if self.verbose {
                println!("MC DDS solve error: {}", m);
            }
            log_fb(&format!("dds-exception:ValueError:{}", m));
            return Ok(Mc::Fallback);
        }
        let refs: Vec<&str> = sample_hands_pbn.iter().map(|s| s.as_str()).collect();
        let dd_results = dds::solve(trump_suit as i32 + 1, trick_leader as i32, &current_trick_52, &refs, 3);
        if dd_results.is_empty() {
            log_fb("dds-empty-result");
            return Ok(Mc::Fallback);
        }
        let avg_tricks: Vec<(u8, f64)> = dd_results.iter().map(|(c, v)| (*c, v.iter().map(|&x| x as i64).sum::<i64>() as f64 / v.len() as f64)).collect();
        let legal_codes: BTreeSet<u8> = legal_cards.iter().map(|c| c.code52()).collect();
        let mut legal_results: Vec<(u8, f64)> = avg_tricks.iter().copied().filter(|(c, _)| legal_codes.contains(c)).collect();

        if !cur.is_empty() && board.contract.is_some() && !legal_cards.iter().any(|c| c.suit == cur[0].suit) {
            let legal_card_objs: Vec<Card> = legal_codes.iter().map(|&c| Card::from_code52(c)).collect();
            let safe = cardplay_planner::filter_safe_discards(&legal_card_objs, board, seat, cur, board.contract.unwrap().declarer);
            if std::env::var("PLANNER_TRACE").is_ok_and(|v| !v.is_empty()) {
                eprintln!(
                    "[planner] seat={} legal=[{}] safe=[{}]",
                    seat_name(seat),
                    legal_card_objs.iter().map(card_repr).collect::<Vec<_>>().join(", "),
                    safe.iter().map(card_repr).collect::<Vec<_>>().join(", ")
                );
            }
            let safe_codes: BTreeSet<u8> = safe.iter().map(|c| c.code52()).collect();
            let filtered: Vec<(u8, f64)> = legal_results.iter().copied().filter(|(c, _)| safe_codes.contains(c)).collect();
            if !filtered.is_empty() {
                legal_results = filtered;
            }
        }

        if legal_results.is_empty() {
            let mut keys: Vec<u8> = avg_tricks.iter().map(|(c, _)| *c).collect();
            keys.sort();
            let lc: Vec<u8> = legal_codes.iter().copied().collect();
            log_fb(&format!(
                "no-legal-results seat={} dds_keys={} legal={} trump={} leader={} cur_trick={} sample_pbn[0]={}",
                seat_name(seat),
                py_int_list(&keys),
                py_int_list(&lc),
                SUIT_NAMES[trump_suit as usize],
                seat_name(trick_leader),
                py_int_list(&current_trick_52),
                sample_hands_pbn[0]
            ));
            return Ok(Mc::Fallback);
        }

        let mut best_score = legal_results[0].1;
        for (_, s) in &legal_results[1..] {
            if *s > best_score {
                best_score = *s;
            }
        }
        let tied: Vec<u8> = legal_results.iter().filter(|(_, s)| best_score - *s < 0.01).map(|(c, _)| *c).collect();
        let legal_in_suit: Vec<u8> = legal_cards.iter().filter(|c| Some(c.suit) == lead_suit).map(|c| c.code52()).collect();
        let override_ = position_override_card(&tied, board, seat, cur, lead_suit, board.contract.map(|c| c.declarer), Some(&legal_in_suit))?;
        let best_card52 = match override_ {
            Some(c) => {
                if debug_on(log_fb) {
                    log_fb("override-present-count");
                }
                c
            }
            None => first_max_by(&tied, |c| c % 13).unwrap(),
        };
        let best_card = Card::from_code52(best_card52);

        let mut sorted = legal_results.clone();
        sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let candidates: Vec<CardCandidate> = sorted.iter().map(|&(c, avg)| CardCandidate { card: Card::from_code52(c), score: avg, expected_tricks: Some(avg) }).collect();

        let inferences = guard(|| ai::explain(&ai_board(board), Some(&sys_obj))).ok().filter(|v| !v.is_empty());
        let best_avg = legal_results.iter().find(|(c, _)| *c == best_card52).map(|(_, a)| *a);
        let mut reason = String::from(
            "Monte-Carlo + double-dummy: generated random layouts consistent with the bidding and the cards played, solved each double-dummy, and picked the card with the highest average trick count",
        );
        match best_avg {
            Some(a) => reason.push_str(&format!(" ({:.2} expected tricks).", a)),
            None => reason.push('.'),
        }
        let mut r = EngineResponse::new(Action::Card(best_card), "MC");
        r.candidates = Some(Candidates::Cards(candidates));
        r.auction_inferences = inferences;
        r.reason = reason;
        r.reason_tag = "Monte-Carlo + DDS".into();
        Ok(Mc::Done(r))
    }
}

enum Mc {
    Done(EngineResponse),
    Fallback,
}

fn debug_on(_f: &dyn Fn(&str)) -> bool {
    std::env::var("MC_DEBUG_LOG").is_ok_and(|v| !v.is_empty())
}

fn strip_exc_type(e: &str) -> &str {
    if let Some((head, rest)) = e.split_once(": ") {
        if head.chars().all(|c| c.is_ascii_alphabetic()) && (head.ends_with("Error") || head.ends_with("Exception")) && head != "KeyError" {
            return rest;
        }
    }
    e
}

fn exception_text(e: &str) -> String {
    if let Some(n) = e.strip_prefix("KeyError: hand ") {
        if let Ok(s) = n.trim().parse::<usize>() {
            if s < 4 {
                return format!("KeyError:<Seat.{}: {}>", SEAT_NAMES[s], s);
            }
        }
    }
    e.to_string()
}

fn solve_table(board: &BoardState) -> R<dds::DdTable> {
    let pbn = to_pbn_deal(board);
    if let Some(m) = pbn_too_long(&pbn) {
        return Err(format!("ValueError: {}", m));
    }
    dds::solve_dd_table(&pbn)
}

pub fn to_pbn_deal(board: &BoardState) -> String {
    let hands: Vec<String> = (0..4usize).map(|s| board.hands[s].as_ref().map_or(String::new(), |h| h.to_pbn())).collect();
    format!("N:{}", hands.join(" "))
}
