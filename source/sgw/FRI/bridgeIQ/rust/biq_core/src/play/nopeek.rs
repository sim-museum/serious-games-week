// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case, clippy::too_many_arguments, clippy::type_complexity, clippy::needless_range_loop)]

use super::declarer_search::{self as ds, Assign, ALL};
use super::{alphamu, cardplay_plan, cardplay_planner as cpl, decl_infer, declarer_plan, def_follow, def_onlead, defender_search, disc_read, lead_sim, native_lead,
    play_belief, signal_read, signal_trust, signals};
use crate::bidder::bid_sim;
use crate::dds;
use crate::models::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{LazyLock, Mutex, RwLock};

pub type R<T> = Result<T, String>;
type Hands = [u64; 4];

#[derive(Clone, Debug)]
pub struct DiscShadowCfg {
    pub disc: Option<(Option<String>, Option<f64>)>,
    pub sigm: Option<BTreeMap<String, Option<f64>>>,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub amu_worlds: i64,
    pub amu_depth: i64,
    pub amu_budget: f64,
    pub amu_solves: i64,
    pub amu_defense: bool,
    pub def_pimc: i64,
    pub def_pimc_weight: bool,
    pub def_algo: String,
    pub def_line_k: i64,
    pub def_line_solves: i64,
    pub def_line_from: i64,
    pub def_sig_soft: f64,
    pub def_onlead_best: bool,
    pub sig_m: BTreeMap<String, Option<f64>>,
    pub sig_m_shadow: Vec<(String, BTreeMap<String, Option<f64>>)>,
    pub disc_shadow: Vec<(String, DiscShadowCfg)>,
    pub def_follow_shadow: BTreeSet<String>,
    pub def_sig_fill: f64,
    pub def_rollout: bool,
    pub def_rollout_leaf: bool,
    pub read_signals: bool,
    pub signal_margin: f64,
    pub signal_safe: bool,
    pub second_low: f64,
    pub play_weight: bool,
    pub play_sig_miss: f64,
    pub play_sig_clear: bool,
    pub play_lead: bool,
    pub play_hdisc: bool,
    pub play_third_low: bool,
    pub play_fourth_win: bool,
    pub decl_infer: BTreeSet<String>,
    pub decl_pimc: i64,
    pub decl_goal: String,
    pub fork_reseed: bool,
    pub fork_seed_salt: String,
}

fn env_s(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}
fn env_i(k: &str, d: i64) -> i64 {
    env_s(k, "").trim().parse().unwrap_or(d)
}
fn env_f(k: &str, d: f64) -> f64 {
    match std::env::var(k) {
        Ok(v) => disc_read::py_float(&v).unwrap_or(d),
        Err(_) => d,
    }
}
fn env_b(k: &str, d: &str) -> bool {
    env_s(k, d) == "1"
}

pub const SIG_M_BASE: [&str; 5] = ["disc", "ruffdisc", "read", "unread", "unread2"];

fn sig_m_from_env() -> BTreeMap<String, Option<f64>> {
    let mut keys: Vec<String> = SIG_M_BASE.iter().map(|s| s.to_string()).collect();
    for k in SIG_M_BASE {
        for s in ["nt", "suit"] {
            keys.push(format!("{}_{}", k, s));
        }
    }
    keys.into_iter()
        .map(|k| {
            let default = if k == "disc" { "0" } else { "" };
            let v = env_s(&format!("BIQ_SIG_M_{}", k.to_uppercase()), default);
            let v = v.trim();
            let val = if v.is_empty() { None } else { disc_read::py_float(v) };
            (k, val)
        })
        .collect()
}

fn parse_decl_infer(raw: &str) -> BTreeSet<String> {
    raw.to_lowercase().replace("all", "lead,card").split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty() && x != "off").collect()
}

pub fn settings_from_env() -> Settings {
    Settings {
        amu_worlds: env_i("BIQ_AMU_WORLDS", 40),
        amu_depth: env_i("BIQ_AMU_DEPTH", 2),
        amu_budget: env_f("BIQ_AMU_BUDGET", 12.0),
        amu_solves: env_i("BIQ_AMU_SOLVES", 5000),
        amu_defense: env_b("BIQ_AMU_DEFENSE", "1"),
        def_pimc: env_i("BIQ_DEF_PIMC", 60),
        def_pimc_weight: env_b("BIQ_DEF_PIMC_WEIGHT", "0"),
        def_algo: env_s("BIQ_DEF_ALGO", "pimc"),
        def_line_k: env_i("BIQ_DEF_LINE_K", 4),
        def_line_solves: env_i("BIQ_DEF_LINE_SOLVES", 1000),
        def_line_from: env_i("BIQ_DEF_LINE_FROM", 1),
        def_sig_soft: env_f("BIQ_DEF_SIG_SOFT", 0.0),
        def_onlead_best: env_b("BIQ_DEF_ONLEAD_BEST", "1"),
        sig_m: sig_m_from_env(),
        sig_m_shadow: vec![],
        disc_shadow: vec![],
        def_follow_shadow: BTreeSet::new(),
        def_sig_fill: env_f("BIQ_DEF_SIG_FILL", 0.0),
        def_rollout: env_b("BIQ_DEF_ROLLOUT", "0"),
        def_rollout_leaf: env_b("BIQ_DEF_ROLLOUT_LEAF", "0"),
        read_signals: env_b("BIQ_READ_SIGNALS", "1"),
        signal_margin: env_f("BIQ_SIGNAL_MARGIN", 0.15),
        signal_safe: env_b("BIQ_SIGNAL_SAFE", "1"),
        second_low: env_f("BIQ_SECOND_LOW", 0.8),
        play_weight: env_b("BIQ_PLAY_WEIGHT", "1"),
        play_sig_miss: env_f("BIQ_PLAY_SIG_MISS", 0.25),
        play_sig_clear: env_b("BIQ_PLAY_SIG_CLEAR", "0"),
        play_lead: env_b("BIQ_PLAY_LEAD", "1"),
        play_hdisc: env_b("BIQ_PLAY_HDISC", "0"),
        play_third_low: env_b("BIQ_PLAY_THIRD_LOW", "0"),
        play_fourth_win: env_b("BIQ_PLAY_FOURTH_WIN", "0"),
        decl_infer: parse_decl_infer(&env_s("BIQ_DECL_INFER", "all")),
        decl_pimc: env_i("BIQ_DECL_PIMC", 60),
        decl_goal: env_s("BIQ_DECL_GOAL", "tricks").trim().to_lowercase(),
        fork_reseed: env_b("BIQ_FORK_RESEED", "0"),
        fork_seed_salt: env_s("BIQ_FORK_SEED_SALT", ""),
    }
}

pub static SETTINGS: LazyLock<RwLock<Settings>> = LazyLock::new(|| RwLock::new(settings_from_env()));
pub fn settings() -> Settings {
    SETTINGS.read().unwrap().clone()
}
pub fn settings_mut<T>(f: impl FnOnce(&mut Settings) -> T) -> T {
    f(&mut SETTINGS.write().unwrap())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DefLast {
    pub set: bool,
    pub avg: Vec<(u8, f64)>,
    pub n: usize,
    pub margin: f64,
    pub mshadow: Option<Vec<(String, u8)>>,
    pub shadow: Option<Vec<(String, u8)>>,
    pub rule: Option<(String, u8)>,
    pub dshadow: Option<Vec<(String, u8)>>,
}
pub static DEF_LAST: Mutex<DefLast> = Mutex::new(DefLast { set: false, avg: Vec::new(), n: 0, margin: 0.0, mshadow: None, shadow: None, rule: None, dshadow: None });
pub fn def_last() -> DefLast {
    DEF_LAST.lock().unwrap().clone()
}

#[derive(Clone, Debug, Default)]
pub struct HintStats {
    pub seat: Seat,
    pub declarer: Seat,
    pub defending: bool,
    pub cards: Vec<u8>,
    pub tricks: Vec<Vec<i32>>,
    pub weights: Vec<f64>,
    pub worlds: Vec<[u64; 4]>,
    pub hidden: Vec<Seat>,
}

thread_local! {
    static HINT_STATS: std::cell::RefCell<Option<HintStats>> = const { std::cell::RefCell::new(None) };
}

thread_local! {
    static HINT_SAMPLES: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

pub fn set_hint_samples(n: Option<i64>) {
    HINT_SAMPLES.with(|c| c.set(n));
}

fn hint_samples(base: i64) -> i64 {
    HINT_SAMPLES.with(|c| c.get()).map(|k| base.max(k)).unwrap_or(base)
}

pub fn clear_hint_stats() {
    HINT_STATS.with(|h| *h.borrow_mut() = None);
}

pub fn take_hint_stats() -> Option<HintStats> {
    HINT_STATS.with(|h| h.borrow_mut().take())
}

fn record_hint_stats(seat: Seat, declarer: Seat, defending: bool, res: &[(u8, Vec<i32>)], n: usize, wts: Option<&[f64]>, worlds: &[Hands], hidden: &[Seat]) {
    let k = n.min(worlds.len());
    let weights: Vec<f64> = match wts {
        Some(w) if w.len() >= k && psum(&w[..k]) > 0.0 => w[..k].to_vec(),
        _ => vec![1.0; k],
    };
    let st = HintStats {
        seat,
        declarer,
        defending,
        cards: res.iter().map(|(c, _)| *c).collect(),
        tricks: res.iter().map(|(_, v)| v[..k.min(v.len())].to_vec()).collect(),
        weights,
        worlds: worlds[..k].to_vec(),
        hidden: hidden.to_vec(),
    };
    HINT_STATS.with(|h| *h.borrow_mut() = Some(st));
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineStats {
    pub calls: i64,
    pub changed: i64,
    pub solves: i64,
    pub secs: f64,
    pub mismatch: i64,
    pub capped: i64,
}
pub static DEF_LINE_STATS: Mutex<LineStats> = Mutex::new(LineStats { calls: 0, changed: 0, solves: 0, secs: 0.0, mismatch: 0, capped: 0 });
pub fn def_line_stats() -> LineStats {
    DEF_LINE_STATS.lock().unwrap().clone()
}
pub fn def_line_stats_reset() {
    *DEF_LINE_STATS.lock().unwrap() = LineStats::default();
}

pub static AMU_EFFORT: Mutex<Vec<(Vec<i64>, f64, bool)>> = Mutex::new(Vec::new());

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Explain {
    pub on: bool,
    pub tag: Option<String>,
    pub reason: Option<String>,
}
impl Explain {
    pub fn off() -> Self {
        Explain::default()
    }
    pub fn dict() -> Self {
        Explain { on: true, tag: None, reason: None }
    }
    pub fn why(&mut self, tag: &str, reason: &str) {
        if self.on {
            self.tag = Some(tag.to_string());
            self.reason = Some(reason.to_string());
        }
    }
}

fn pymax_f(xs: impl Iterator<Item = f64>) -> Option<f64> {
    let mut it = xs;
    let mut m = it.next()?;
    for x in it {
        if x > m {
            m = x;
        }
    }
    Some(m)
}
fn psum(xs: &[f64]) -> f64 {
    bid_sim::psum(xs)
}
fn hand_of(b: &BoardState, s: Seat) -> R<&Hand> {
    b.hands[s as usize].as_ref().ok_or_else(|| format!("KeyError: {}", s))
}
fn bhand(b: &BoardState, s: Seat) -> &[Card] {
    b.hands[s as usize].as_ref().map(|h| h.cards.as_slice()).unwrap_or(&[])
}
fn sadd(s: Seat, n: i64) -> Seat {
    ds::sadd(s, n)
}
fn c52(c: &Card) -> u8 {
    c.code52()
}
fn same_card(a: &Card, b: &Card) -> bool {
    a.suit == b.suit && a.rank == b.rank
}
fn max_first<T: Clone, K: PartialOrd>(items: &[T], key: impl Fn(&T) -> K) -> Option<T> {
    let mut best: Option<(K, &T)> = None;
    for it in items {
        let k = key(it);
        match &best {
            Some((bk, _)) if !(k > *bk) => {}
            _ => best = Some((k, it)),
        }
    }
    best.map(|(_, t)| t.clone())
}
fn mask_of(cs: &[u8]) -> u64 {
    cs.iter().fold(0u64, |m, &c| m | (1u64 << c))
}
fn mask_cards(cs: &[Card]) -> u64 {
    cs.iter().fold(0u64, |m, c| m | (1u64 << c.code52()))
}
fn bset32(cs: &[u8]) -> BTreeSet<i32> {
    cs.iter().map(|&c| c as i32).collect()
}
fn bset64(cs: &[u8]) -> BTreeSet<i64> {
    cs.iter().map(|&c| c as i64).collect()
}
fn bid_str(b: &Bid) -> R<String> {
    if b.is_pass {
        return Ok("PASS".into());
    }
    if b.is_double {
        return Ok("X".into());
    }
    if b.is_redouble {
        return Ok("XX".into());
    }
    let s = b.suit.ok_or("AttributeError: 'NoneType' object has no attribute 'to_char'")?;
    let suit_str = if s == NOTRUMP { "NT".to_string() } else { suit_to_char(s).to_string() };
    Ok(format!("{}{}", b.level, suit_str))
}

pub fn _dummy_seat(board: &BoardState) -> Option<Seat> {
    board.contract.map(|c| seat_partner(c.declarer))
}

pub fn _dummy_exposed(board: &BoardState, cur: &[Card]) -> bool {
    !board.tricks.is_empty() || !cur.is_empty()
}

pub fn redact(board: &BoardState, seat: Seat, cur: &[Card]) -> BoardState {
    let mut ent = [false; 4];
    ent[seat as usize] = true;
    if let Some(c) = board.contract {
        let decl = c.declarer;
        let dummy = seat_partner(decl);
        if _dummy_exposed(board, cur) {
            ent[dummy as usize] = true;
        }
        if seat == decl {
            ent[dummy as usize] = true;
        }
        if seat == dummy {
            ent[decl as usize] = true;
        }
    }
    let mut hands: [Option<Hand>; 4] = Default::default();
    for s in 0..4usize {
        hands[s] = Some(match &board.hands[s] {
            Some(h) if ent[s] => Hand { cards: h.cards.clone() },
            _ => Hand { cards: vec![] },
        });
    }
    BoardState {
        board_number: board.board_number,
        dealer: board.dealer,
        vulnerability: board.vulnerability,
        hands,
        auction: board.auction.clone(),
        contract: board.contract,
        tricks: board.tricks.clone(),
        current_trick: None,
        declarer_tricks: 0,
        defense_tricks: 0,
    }
}

pub fn _hi_lo(cards: &[Card]) -> Vec<Card> {
    let mut v = cards.to_vec();
    v.sort_by_key(|c| (c.suit, c.rank));
    v
}

pub fn _legal(hand: &Hand, lead_suit: Option<Suit>) -> Vec<Card> {
    if let Some(ls) = lead_suit {
        let follow: Vec<Card> = hand.cards.iter().filter(|c| c.suit == ls).cloned().collect();
        if !follow.is_empty() {
            return _hi_lo(&follow);
        }
    }
    _hi_lo(&hand.cards)
}

pub type By = Vec<(Suit, Vec<Card>)>;
pub fn _by_suit(cards: &[Card]) -> By {
    let mut out: By = Vec::new();
    for c in cards {
        match out.iter_mut().find(|(s, _)| *s == c.suit) {
            Some((_, v)) => v.push(*c),
            None => out.push((c.suit, vec![*c])),
        }
    }
    for (_, v) in out.iter_mut() {
        v.sort_by_key(|c| c.rank);
    }
    out
}
fn by_get(by: &By, s: Suit) -> Option<&Vec<Card>> {
    by.iter().find(|(x, _)| *x == s).map(|(_, v)| v)
}

pub fn _winning_index(trick: &[Card], trump: Option<Suit>) -> usize {
    let lead = trick[0].suit;
    let (mut wi, mut wc) = (0usize, trick[0]);
    for (i, c) in trick.iter().enumerate().skip(1) {
        let c_t = trump.is_some_and(|t| c.suit == t);
        let w_t = trump.is_some_and(|t| wc.suit == t);
        if c_t && !w_t {
            wi = i;
            wc = *c;
        } else if c_t && w_t && c.rank < wc.rank {
            wi = i;
            wc = *c;
        } else if !c_t && !w_t && c.suit == lead && c.rank < wc.rank {
            wi = i;
            wc = *c;
        }
    }
    wi
}

pub fn _beats(card: &Card, win_card: &Card, _lead: Suit, trump: Option<Suit>) -> bool {
    let win_is_trump = trump.is_some_and(|t| win_card.suit == t);
    if win_is_trump && Some(card.suit) != trump {
        return false;
    }
    if card.suit == win_card.suit {
        return card.rank < win_card.rank;
    }
    false
}

pub fn _opening_lead(board: &BoardState, seat: Seat, ex: &mut Explain) -> R<Card> {
    let attempt: Option<(Card, String)> = (|| {
        let contract = board.contract.as_ref()?;
        let hand = board.hands[seat as usize].as_ref()?;
        let d = native_lead::select_opening_lead(hand, contract, &board.auction, board.dealer, seat, board.vulnerability).ok()?;
        let (dd, sd) = {
            let p = ds::PATHS.read().unwrap();
            (p.0.clone(), p.1.clone())
        };
        let dirs = lead_sim::Dirs { dd: &dd, sys: &sd };
        if let Some((c, why)) = lead_sim::choose_opening_lead(board, seat, d.card, None, &dirs) {
            return Some((c, why));
        }
        let reason: Vec<&str> = [d.suit_choice_reason.as_str(), d.card_choice_reason.as_str()].into_iter().filter(|r| !r.is_empty()).collect();
        let joined = reason.join(" ");
        let reason = joined.trim();
        Some((d.card, if reason.is_empty() { "\u{0}".to_string() } else { reason.to_string() }))
    })();
    if let Some((c, why)) = attempt {
        if why == "\u{0}" {
            ex.why("Opening lead", "Opening lead from the standard lead tables.");
        } else {
            ex.why("Opening lead", &why);
        }
        return Ok(c);
    }
    ex.why("Opening lead", "Low from the longest suit.");
    let by = _by_suit(&hand_of(board, seat)?.cards);
    let keys: Vec<Suit> = by.iter().map(|(s, _)| *s).collect();
    let s = max_first(&keys, |s| by_get(&by, *s).map(|v| v.len()).unwrap_or(0)).ok_or("ValueError: max() iterable argument is empty")?;
    Ok(*by_get(&by, s).unwrap().last().unwrap())
}

pub fn _safe_defender_lead(board: &BoardState, seat: Seat, legal: &[Card], trump: Option<Suit>, ex: &mut Explain) -> R<Card> {
    let non_trump: Vec<Card> = legal.iter().filter(|c| Some(c.suit) != trump).cloned().collect();
    let mut by = _by_suit(&non_trump);
    if by.is_empty() {
        by = _by_suit(legal);
    }
    let seq_top = |cards: &[Card]| -> Option<Card> {
        let v: Vec<i64> = cards.iter().map(|c| c.rank as i64).collect();
        if cards.len() >= 3 {
            for i in 0..cards.len() - 2 {
                if v[i] + 1 == v[i + 1] && v[i + 1] + 1 == v[i + 2] && cards[i].rank <= 3 {
                    return Some(cards[i]);
                }
            }
        }
        if trump.is_some() && cards.len() >= 2 && cards[0].rank == 0 && cards[1].rank == 1 {
            return Some(cards[1]);
        }
        None
    };
    let mut order: Vec<usize> = (0..by.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(by[i].1.len()));
    for &i in &order {
        if let Some(top) = seq_top(&by[i].1) {
            ex.why(
                "Safe defensive lead",
                "Leading the top of a touching-honour sequence (or an A-K) \u{2014} a safe, aggressive lead that never gives declarer a trick by underleading an honour.",
            );
            return Ok(top);
        }
    }
    let partner = seat_partner(seat);
    let mut partner_suit: Option<Suit> = None;
    for t in &board.tricks {
        if !t.cards.is_empty() && t.leader == partner {
            partner_suit = Some(t.cards[0].suit);
            break;
        }
    }
    if let Some(ps) = partner_suit {
        if Some(ps) != trump {
            if let Some(cards) = by_get(&by, ps) {
                ex.why(
                    "Return partner's suit",
                    "Continuing the suit partner attacked \u{2014} returning the higher of a remaining doubleton, otherwise low to preserve count.",
                );
                return Ok(if cards.len() == 2 { cards[0] } else { *cards.last().unwrap() });
            }
        }
    }
    if trump.is_some() {
        for (_, v) in &by {
            if v.len() == 1 {
                ex.why("Singleton lead (ruff try)", "Leading a singleton in a side suit, hoping to ruff the next round.");
                return Ok(v[0]);
            }
        }
    }
    let honourless: Vec<usize> = (0..by.len()).filter(|&i| by[i].1.iter().all(|c| c.rank > 2)).collect();
    if !honourless.is_empty() {
        let i = max_first(&honourless, |&i| by[i].1.len()).unwrap();
        ex.why("Safe low lead", "Leading low from a suit with no honour to protect \u{2014} a passive, safe exit that gives nothing away.");
        return Ok(*by[i].1.last().unwrap());
    }
    let idx: Vec<usize> = (0..by.len()).collect();
    let i = max_first(&idx, |&i| by[i].1.len()).ok_or("ValueError: max() iterable argument is empty")?;
    ex.why("Passive lead", "No safe attacking lead available \u{2014} leading low from the longest suit.");
    Ok(*by[i].1.last().unwrap())
}

pub fn _played_values(board: &BoardState, suit: Suit) -> BTreeSet<i64> {
    board.tricks.iter().flat_map(|t| t.cards.iter()).filter(|c| c.suit == suit).map(|c| c.rank as i64).collect()
}

pub fn _develop_finesse(board: &BoardState, seat: Seat, legal: &[Card], trump: Option<Suit>, declarer: Seat, ex: &mut Explain) -> R<Option<Card>> {
    let dummy = seat_partner(declarer);
    let other = if seat == dummy { declarer } else { dummy };
    if board.hands[other as usize].is_none() {
        return Ok(None);
    }
    let (mut best_card, mut best_len): (Option<Card>, i64) = (None, -1);
    for suit in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if Some(suit) == trump {
            continue;
        }
        let mine: Vec<Card> = legal.iter().filter(|c| c.suit == suit).cloned().collect();
        if mine.is_empty() {
            continue;
        }
        let ov: BTreeSet<i64> = bhand(board, other).iter().filter(|c| c.suit == suit).map(|c| c.rank as i64).collect();
        let mv: BTreeSet<i64> = hand_of(board, seat)?.cards.iter().filter(|c| c.suit == suit).map(|c| c.rank as i64).collect();
        let played = _played_values(board, suit);
        let finesse = (0..11i64).any(|v| ov.contains(&v) && ov.contains(&(v + 2)) && (v + 1) <= 4 && !ov.contains(&(v + 1)) && !mv.contains(&(v + 1)) && !played.contains(&(v + 1)));
        if finesse && mine.len() as i64 > best_len {
            best_card = Some(*mine.last().unwrap());
            best_len = mine.len() as i64;
        }
    }
    if best_card.is_some() {
        ex.why("Finesse", "Leading a low card toward a split tenace in the other hand (e.g. A-Q or K-J), taking the finesse against the missing honour.");
    }
    Ok(best_card)
}

pub fn _establish_suit(board: &BoardState, seat: Seat, legal: &[Card], trump: Option<Suit>, declarer: Seat, ex: &mut Explain) -> R<Option<Card>> {
    let dummy = seat_partner(declarer);
    let other = if seat == dummy { declarer } else { dummy };
    let (mut best, mut blen): (Option<Suit>, i64) = (None, 4);
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if Some(su) == trump {
            continue;
        }
        let mine: Vec<Card> = hand_of(board, seat)?.cards.iter().filter(|c| c.suit == su).cloned().collect();
        let pard: Vec<Card> = if board.hands[other as usize].is_some() { bhand(board, other).iter().filter(|c| c.suit == su).cloned().collect() } else { vec![] };
        let comb = (mine.len() + pard.len()) as i64;
        let tops: BTreeSet<u8> = mine.iter().chain(pard.iter()).filter(|c| c.rank <= 3).map(|c| c.rank).collect();
        if comb >= 5 && tops.len() >= 2 && comb > blen {
            best = Some(su);
            blen = comb;
        }
    }
    let best = match best {
        None => return Ok(None),
        Some(b) => b,
    };
    let mut here: Vec<Card> = legal.iter().filter(|c| c.suit == best).cloned().collect();
    here.sort_by_key(|c| c.rank);
    if here.is_empty() {
        return Ok(None);
    }
    let top = here[0];
    if cpl::is_boss_card(top, board, seat, &[], declarer) {
        ex.why("Establish long suit", "Attacking our longest combined side suit to set up length tricks \u{2014} cashing the top winner in it.");
        return Ok(Some(top));
    }
    if here.len() >= 2 && top.rank <= 3 && here[1].rank == top.rank + 1 {
        ex.why("Establish long suit", "Establishing our longest side suit \u{2014} leading the top of a touching-honour sequence to force out the missing honour.");
        return Ok(Some(top));
    }
    ex.why("Establish long suit", "Establishing our longest side suit \u{2014} conceding a low round now to set up length winners later.");
    Ok(Some(*here.last().unwrap()))
}

pub fn _outstanding_trumps(board: &BoardState, trump: Option<Suit>, declarer: Seat) -> i64 {
    let tr = match trump {
        None => return 0,
        Some(t) => t,
    };
    let dummy = seat_partner(declarer);
    let mut ours = 0i64;
    for s in [declarer, dummy] {
        if board.hands[s as usize].is_some() {
            ours += bhand(board, s).iter().filter(|c| c.suit == tr).count() as i64;
        }
    }
    let played = board.tricks.iter().flat_map(|t| t.cards.iter()).filter(|c| c.suit == tr).count() as i64;
    (13 - ours - played).max(0)
}

pub fn _lead(board: &BoardState, seat: Seat, legal: &[Card], trump: Option<Suit>, declarer: Seat, ex: &mut Explain) -> R<Card> {
    let decl_side = seat_is_ns(seat) == seat_is_ns(declarer);
    if decl_side {
        if trump.is_some() && _outstanding_trumps(board, trump, declarer) > 0 {
            let mut my_trumps: Vec<Card> = legal.iter().filter(|c| Some(c.suit) == trump).cloned().collect();
            my_trumps.sort_by_key(|c| c.rank);
            if !my_trumps.is_empty() {
                ex.why(
                    "Draw trumps",
                    "Drawing trumps \u{2014} the defenders still hold some, so leading a high trump forces theirs out and stops them ruffing our winners.",
                );
                return Ok(my_trumps[0]);
            }
        }
        if let Some(planned) = cardplay_plan::planned_lead(board, seat, &[]) {
            if legal.iter().any(|c| c.suit == planned.suit && c.rank == planned.rank) {
                ex.why("Declarer plan", "Following the pre-computed declarer plan for this deal.");
                return Ok(planned);
            }
        }
        if let Some(est) = _establish_suit(board, seat, legal, trump, declarer, ex)? {
            return Ok(est);
        }
        let bosses: Vec<Card> = legal.iter().filter(|c| cpl::is_boss_card(**c, board, seat, &[], declarer)).cloned().collect();
        if !bosses.is_empty() {
            let by = _by_suit(&bosses);
            let longest = by.iter().max_by_key(|(s, v)| (v.len() as i64, -(*s as i64))).unwrap().0;
            ex.why(
                "Cash a winner",
                "Cashing a guaranteed winner (a master card), taking it from our longest such suit to keep communications.",
            );
            return Ok(by_get(&by, longest).unwrap()[0]);
        }
        if let Some(fin) = _develop_finesse(board, seat, legal, trump, declarer, ex)? {
            return Ok(fin);
        }
        if let Some(pc) = declarer_plan::plan_lead(board, seat, declarer, trump) {
            if legal.iter().any(|c| c.suit == pc.suit && c.rank == pc.rank) {
                ex.why("Cross to the other hand", "Crossing to the partner (dummy/declarer) hand, which holds the winners we want to reach.");
                return Ok(pc);
            }
        }
        let nt: Vec<Card> = legal.iter().filter(|c| Some(c.suit) != trump).cloned().collect();
        let mut by = _by_suit(&nt);
        if by.is_empty() {
            by = _by_suit(legal);
        }
        if !by.is_empty() {
            let longest = by.iter().max_by_key(|(s, v)| (v.len() as i64, -(*s as i64))).unwrap().0;
            ex.why("Passive lead", "Nothing active to do \u{2014} leading low from our longest side suit.");
            return Ok(*by_get(&by, longest).unwrap().last().unwrap());
        }
        ex.why("Forced lead", "Leading our lowest remaining card.");
        return legal.last().cloned().ok_or_else(|| "IndexError: list index out of range".to_string());
    }
    _safe_defender_lead(board, seat, legal, trump, ex)
}

pub fn _should_holdup(board: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, legal: &[Card]) -> R<bool> {
    if seat_is_ns(seat) != seat_is_ns(declarer) {
        return Ok(false);
    }
    let pos = trick.len() as i64;
    let leader = sadd(seat, -pos);
    if seat_is_ns(leader) == seat_is_ns(seat) {
        return Ok(false);
    }
    let led = trick[0].suit;
    let my: Vec<&Card> = legal.iter().filter(|c| c.suit == led).collect();
    if my.len() < 2 {
        return Ok(false);
    }
    let dummy = seat_partner(declarer);
    let other = if seat == dummy { declarer } else { dummy };
    let mut comb: Vec<Card> = hand_of(board, seat)?.cards.iter().filter(|c| c.suit == led).cloned().collect();
    if board.hands[other as usize].is_some() {
        comb.extend(bhand(board, other).iter().filter(|c| c.suit == led).cloned());
    }
    comb.sort_by_key(|c| c.rank);
    if !cpl::is_boss_card(comb[0], board, seat, trick, declarer) {
        return Ok(false);
    }
    if comb.len() >= 2 && cpl::is_boss_card(comb[1], board, seat, trick, declarer) {
        return Ok(false);
    }
    let small = comb.len() as i64 - 1;
    let rounds_already = board.tricks.iter().filter(|t| !t.cards.is_empty() && t.cards[0].suit == led).count() as i64;
    Ok(small >= 1 && rounds_already < small)
}

pub fn _follow(board: &BoardState, seat: Seat, legal: &[Card], trick: &[Card], trump: Option<Suit>, declarer: Seat, ex: &mut Explain) -> R<Card> {
    let led = trick[0].suit;
    let pos = trick.len() as i64;
    let wi = _winning_index(trick, trump);
    let win_card = trick[wi];
    let win_seat = sadd(sadd(seat, -pos), wi as i64);
    let our_side_winning = seat_is_ns(win_seat) == seat_is_ns(seat);
    let low = *legal.last().ok_or("IndexError: list index out of range")?;
    if our_side_winning && (pos == 2 || pos == 3) {
        ex.why(
            "Signal",
            "Our side already wins this trick, so the card is free \u{2014} playing the standard signal (attitude in partner's suit, count in declarer's) to tell partner about this suit.",
        );
        return signals::choose_signal_card(legal, board, seat, trick, declarer, trump);
    }
    let beating: Vec<Card> = legal.iter().filter(|c| _beats(c, &win_card, led, trump)).cloned().collect();
    if beating.is_empty() {
        ex.why("Signal", "Can't beat the card that's winning, so this trick is lost anyway \u{2014} playing the standard signal to inform partner.");
        return signals::choose_signal_card(legal, board, seat, trick, declarer, trump);
    }
    if trump.is_none() && _should_holdup(board, seat, trick, declarer, legal)? {
        ex.why("Hold-up", "Hold-up play: ducking with our single stopper to sever the defenders' communications before we have to win.");
        return Ok(low);
    }
    let cheapest = *beating.last().unwrap();
    if pos == 1 {
        let led_card = trick[0];
        if (1..=3).contains(&led_card.rank) {
            let honours: Vec<Card> = beating.iter().filter(|c| c.rank <= 3).cloned().collect();
            let leader = sadd(seat, -pos);
            let seq = match &board.hands[leader as usize] {
                Some(lh) => lh.cards.iter().any(|c| c.suit == led && c.rank == led_card.rank + 1),
                None => false,
            };
            if !honours.is_empty() && !seq {
                ex.why("Cover an honour", "Covering the led honour with an honour to promote our side's spot cards.");
                return Ok(*honours.last().unwrap());
            }
        }
        ex.why("Second hand low", "Second hand low \u{2014} no reason to spend an honour before seeing what third hand does.");
        return Ok(low);
    }
    if pos == 2 {
        ex.why("Third hand high", "Third hand high \u{2014} playing the cheapest card that still wins the trick for our side.");
        return Ok(cheapest);
    }
    ex.why("Fourth hand", "Fourth hand \u{2014} winning as cheaply as possible.");
    Ok(cheapest)
}

pub fn _discard(board: &BoardState, seat: Seat, legal: &[Card], trick: &[Card], declarer: Seat, ex: &mut Explain) -> R<Card> {
    let safe = cpl::filter_safe_discards(legal, board, seat, trick, declarer);
    let trump = match board.contract {
        Some(c) if c.suit != NOTRUMP => Some(c.suit),
        _ => None,
    };
    ex.why(
        "Discard",
        "Void in the led suit and can't ruff usefully \u{2014} pitching a safe card that also signals (suit-preference / attitude) while keeping our winners and guards intact.",
    );
    signals::choose_signal_card(&safe, board, seat, trick, declarer, trump)
}

pub fn _sig_situation(b: &BoardState, seat: Seat, trick: &[Card], trump: Option<Suit>) -> R<Option<&'static str>> {
    if trick.is_empty() {
        return Ok(None);
    }
    let led = trick[0].suit;
    let hand = &hand_of(b, seat)?.cards;
    if hand.iter().any(|c| c.suit == led) {
        if signal_read::readable_now(b, seat, trick, trump)? {
            return Ok(Some("read"));
        }
        return Ok(Some(if trick.len() == 1 { "unread2" } else { "unread" }));
    }
    if let Some(t) = trump {
        if led != t && hand.iter().any(|c| c.suit == t) {
            return Ok(Some("ruffdisc"));
        }
    }
    Ok(Some("disc"))
}

pub fn _sig_margin(b: &BoardState, seat: Seat, trick: &[Card], trump: Option<Suit>, base: f64, cfg: Option<&BTreeMap<String, Option<f64>>>) -> R<f64> {
    let st;
    let cfg = match cfg {
        Some(c) => c,
        None => {
            st = settings();
            &st.sig_m
        }
    };
    if trick.is_empty() || !cfg.values().any(|v| v.is_some()) {
        return Ok(base);
    }
    let sit = _sig_situation(b, seat, trick, trump)?;
    let sit = match sit {
        Some(s) => s,
        None => return Ok(base),
    };
    let mut v = cfg.get(&format!("{}_{}", sit, if trump.is_none() { "nt" } else { "suit" })).copied().flatten();
    if v.is_none() {
        v = cfg.get(sit).copied().flatten();
    }
    Ok(v.unwrap_or(base))
}

pub fn decision_seed(board: &BoardState, seat: Seat, trick: Option<&[Card]>, salt: &str) -> R<u64> {
    let mut played: Vec<Card> = board.tricks.iter().flat_map(|t| t.cards.iter().cloned()).collect();
    played.extend(trick.unwrap_or(&[]).iter().cloned());
    let gone: BTreeSet<(u8, u8)> = played.iter().map(|c| (c.suit, c.rank)).collect();
    let mut own: Vec<(u8, u8)> = hand_of(board, seat)?.cards.iter().map(|c| (c.suit, c.rank)).filter(|x| !gone.contains(x)).collect();
    own.sort();
    let mut auction = Vec::new();
    for b in &board.auction {
        auction.push(bid_str(b)?);
    }
    let cstr = match &board.contract {
        Some(c) => format!("{}{}", c.to_str(), ["N", "E", "S", "W"][c.declarer as usize]),
        None => "-".to_string(),
    };
    let seat_name = ["NORTH", "EAST", "SOUTH", "WEST"][seat as usize];
    let key = [
        salt.to_string(),
        seat_name.to_string(),
        own.iter().map(|(s, r)| format!("{}{:02}", s, r)).collect::<Vec<_>>().join(","),
        auction.join(" "),
        cstr,
        played.iter().map(|c| c.to_str()).collect::<Vec<_>>().join(" "),
    ]
    .join("|");
    let h = bid_sim::sha1_hex(key.as_bytes());
    Ok(u64::from_str_radix(&h[..16], 16).unwrap())
}

pub fn fork_reseed(board: &BoardState, seat: Seat, trick: Option<&[Card]>) -> R<bool> {
    let st = settings();
    if !st.fork_reseed {
        return Ok(false);
    }
    let n = decision_seed(board, seat, trick, &st.fork_seed_salt)?;
    ds::seed_global(n as u128);
    Ok(true)
}

pub fn _goal_utility(b: &BoardState, _seat: Seat, _trick: &[Card], trump: Option<Suit>) -> Option<Vec<i64>> {
    let c = b.contract?;
    let decl_ns = seat_is_ns(c.declarer);
    let mut won = 0i64;
    for t in &b.tricks {
        let mut w = t.winner;
        if w.is_none() && t.cards.len() == 4 {
            w = Some(ds::_winner(&t.cards, t.leader, trump));
        }
        if let Some(w) = w {
            won += (seat_is_ns(w) == decl_ns) as i64;
        }
    }
    let vul = match b.vulnerability {
        Some(Vulnerability::Both) => true,
        Some(Vulnerability::NS) => decl_ns,
        Some(Vulnerability::EW) => !decl_ns,
        _ => false,
    };
    let dbl = if c.redoubled { 2 } else if c.doubled { 1 } else { 0 };
    let base = bid_sim::duplicate_score(c.level as i64, c.suit, c.level as i64 + 6, vul, dbl);
    let left = 13 - b.tricks.len() as i64;
    Some((0..=left).map(|r| crate::scoring::diff_to_imps(bid_sim::duplicate_score(c.level as i64, c.suit, 13.min(won + r), vul, dbl) - base) as i64).collect())
}

pub fn _natural_declarer_card(tied: &[Card], b: &BoardState, seat: Seat, trick: &[Card], trump: Option<Suit>) -> Option<Card> {
    if tied.is_empty() {
        return None;
    }
    if !trick.is_empty() {
        let lead = trick[0].suit;
        let follow: Vec<Card> = tied.iter().filter(|c| c.suit == lead).cloned().collect();
        if !follow.is_empty() {
            let wi = _winning_index(trick, trump);
            let leader = sadd(seat, -(trick.len() as i64));
            let ours = seat_is_ns(sadd(leader, wi as i64)) == seat_is_ns(seat);
            let winners: Vec<Card> = follow.iter().filter(|c| _beats(c, &trick[wi], lead, trump)).cloned().collect();
            let pool = if !winners.is_empty() && !ours { winners } else { follow };
            return max_first(&pool, |c| c.rank);
        }
        let ruffs: Vec<Card> = tied.iter().filter(|c| Some(c.suit) == trump).cloned().collect();
        if !ruffs.is_empty() && ruffs.len() == tied.len() {
            return max_first(&ruffs, |c| c.rank);
        }
        let mut non_trump: Vec<Card> = tied.iter().filter(|c| Some(c.suit) != trump).cloned().collect();
        if non_trump.is_empty() {
            non_trump = tied.to_vec();
        }
        return max_first(&non_trump, |c| c.rank);
    }
    let mut gone: BTreeSet<(u8, u8)> = b.tricks.iter().flat_map(|t| t.cards.iter()).map(|c| (c.suit, c.rank)).collect();
    for h in b.hands.iter().flatten() {
        gone.extend(h.cards.iter().map(|c| (c.suit, c.rank)));
    }
    let mut sorted = tied.to_vec();
    sorted.sort_by_key(|c| c.rank);
    for c in &sorted {
        if (0..c.rank).all(|r| gone.contains(&(c.suit, r))) {
            return Some(*c);
        }
    }
    let first_suit = tied[0].suit;
    let same: Vec<Card> = tied.iter().filter(|c| c.suit == first_suit).cloned().collect();
    max_first(&same, |c| c.rank)
}

pub struct Fit {
    pub m: &'static decl_infer::Model,
    pub hid: Vec<i64>,
    pub trump: Option<i64>,
    pub nt: bool,
    pub lead: Option<(i64, i64, decl_infer::LeadCtx, f64)>,
    pub card: Option<(Vec<decl_infer::Event>, f64)>,
    pub recal: Option<Vec<f64>>,
    pub plays: HashMap<i64, Vec<i64>>,
}

fn tl_i64(tl: &[(Seat, Vec<i64>)]) -> Vec<(i64, Vec<i64>)> {
    tl.iter().map(|(s, v)| (*s as i64, v.clone())).collect()
}

fn _alpha(env: &str, m: &decl_infer::Model, key: &str) -> R<f64> {
    if let Ok(v) = std::env::var(format!("BIQ_DECL_INFER_ALPHA_{}", env)) {
        if !v.is_empty() {
            return disc_read::py_float(&v).ok_or_else(|| format!("ValueError: could not convert string to float: '{}'", v));
        }
    }
    Ok(m.alpha.get(key).copied().unwrap_or(1.0))
}

pub fn _decl_infer_setup(b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>, hidden: &[Seat]) -> R<Option<Fit>> {
    let m = match decl_infer::model() {
        None => return Ok(None),
        Some(m) => m,
    };
    let st = settings();
    let tl = play_belief::tricks_so_far(b, Some(trick), Some(seat))?;
    let tl64 = tl_i64(&tl);
    let hid: Vec<i64> = hidden.iter().map(|&d| d as i64).collect();
    let t_i: Option<i64> = trump.map(|t| t as i64);
    let mut fit = Fit { m, hid: hid.clone(), trump: t_i, nt: t_i.is_none(), lead: None, card: None, recal: None, plays: HashMap::new() };
    if st.decl_infer.contains("lead") && !tl.is_empty() && !tl[0].1.is_empty() && hid.contains(&(tl[0].0 as i64)) && b.contract.is_some() {
        let r: R<(i64, i64, decl_infer::LeadCtx, f64)> = (|| {
            let ctx = decl_infer::lead_context(b, tl[0].0)?;
            let al = _alpha("LEAD", m, "lead")?;
            Ok((tl[0].0 as i64, tl[0].1[0], ctx, al))
        })();
        if let Ok(x) = r {
            fit.lead = Some(x);
        }
    }
    if st.decl_infer.contains("card") && m.follow.is_some() && m.discard.is_some() {
        let dummy = seat_partner(declarer);
        let mut d_orig: BTreeSet<i64> = bhand(b, dummy).iter().map(|c| c.code52() as i64).collect();
        d_orig.extend(decl_infer::plays_of(&tl64, dummy as i64));
        let mut opp: BTreeSet<i64> = BTreeSet::new();
        for s_ in [declarer, dummy] {
            opp.extend(native_lead::bid_suits_by_seat(&b.auction, b.dealer, s_).into_iter().map(|x| x as i64));
        }
        let dv: Vec<i64> = d_orig.into_iter().collect();
        let ov: Vec<i64> = opp.into_iter().collect();
        let ev = decl_infer::play_events(&tl64, &hid, t_i, &dv, &ov);
        fit.card = Some((ev, _alpha("CARD", m, "card")?));
    }
    if st.decl_infer.contains("recal") {
        if let Some(lm) = &m.lead_miss {
            fit.recal = Some(lm.clone());
        }
    }
    for &d in &hid {
        fit.plays.insert(d, decl_infer::plays_of(&tl64, d));
    }
    Ok(Some(fit))
}

pub fn _decl_infer_logw(fit: &Fit, a: &Assign, hidden: &[Seat]) -> R<f64> {
    let m = fit.m;
    let mut lw = 0.0f64;
    let rem: HashMap<i64, BTreeSet<i64>> = hidden.iter().map(|&d| (d as i64, bset64(&a[d as usize]))).collect();
    if let Some((leader, card, ctx, al)) = &fit.lead {
        let mut orig: BTreeSet<i64> = rem.get(leader).ok_or("KeyError")?.clone();
        orig.extend(fit.plays.get(leader).ok_or("KeyError")?.iter().cloned());
        let ov: Vec<i64> = orig.into_iter().collect();
        lw += al * m.lead_logp(&ov, *card, ctx)?;
    }
    if let Some((ev, al)) = &fit.card {
        lw += al * decl_infer::events_logp(m, ev, &rem, &fit.plays, fit.trump, fit.nt)?;
    }
    Ok(lw)
}

fn lead_misses(v: &[f64]) -> R<(f64, f64)> {
    if v.len() == 2 {
        Ok((v[0], v[1]))
    } else {
        Err("ValueError: wrong number of values to unpack".into())
    }
}

pub fn play_weights(b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>, samples: &[Assign], hidden: &[Seat]) -> R<Vec<f64>> {
    let st = settings();
    let mut recs: HashMap<Seat, Vec<signal_read::SigRec>> = HashMap::new();
    if signals::is_enabled() {
        for &d in hidden {
            recs.insert(d, signal_read::read(b, seat_partner(d), declarer, trump).unwrap_or_default());
        }
    }
    let plays = play_belief::plays_so_far(b, Some(trick), Some(seat))?;
    let tlist = if st.play_third_low || st.play_fourth_win { play_belief::tricks_so_far(b, Some(trick), Some(seat))? } else { vec![] };
    let t_i: Option<i64> = trump.map(|t| t as i64);
    let lead_seat: Option<Seat> = b.tricks.first().map(|t| t.leader);
    let played_by: HashMap<Seat, BTreeSet<i64>> = hidden.iter().map(|&d| (d, plays.iter().filter(|(who, _, _)| *who == d).map(|(_, c, _)| *c).collect())).collect();
    let fit = if !st.decl_infer.is_empty() { _decl_infer_setup(b, seat, trick, declarer, trump, hidden)? } else { None };
    let use_lead = fit.as_ref().is_some_and(|f| f.lead.is_some());
    let use_card = fit.as_ref().is_some_and(|f| f.card.is_some());
    let use_recal = fit.as_ref().is_some_and(|f| f.recal.is_some()) && !use_lead;
    if use_card {
        recs.clear();
    }
    let mut out: Vec<f64> = Vec::new();
    let mut lws: Vec<f64> = Vec::new();
    for a in samples {
        let mut w = 1.0f64;
        let mut lw = 0.0f64;
        if let Some(f) = &fit {
            lw = _decl_infer_logw(f, a, hidden)?;
        }
        lws.push(lw);
        for &d in hidden {
            let rem = bset32(&a[d as usize]);
            if let Some(rs) = recs.get(&d) {
                for rec in rs {
                    let held = signal_read::hand_at(rec, &rem);
                    let conv = signal_read::convention_card(rec, &held);
                    if let Some(cv) = conv {
                        if cv != rec.card52 {
                            if st.play_sig_clear && !signal_read::is_clear_spot(rec, &held) {
                                continue;
                            }
                            w *= st.play_sig_miss;
                        }
                    }
                }
            }
        }
        if !use_card {
            for &d in hidden {
                let rem = bset64(&a[d as usize]);
                w *= play_belief::restricted_choice(&plays, d, &rem).0;
                if st.play_hdisc {
                    w *= play_belief::honour_discard(&plays, d, &rem).0;
                }
                if st.play_third_low {
                    w *= play_belief::third_hand_low(&tlist, d, &rem, t_i).0;
                }
                if st.play_fourth_win {
                    w *= play_belief::fourth_hand_wins(&tlist, d, &rem, t_i).0;
                }
            }
        }
        if st.play_lead && lead_seat.is_some_and(|l| hidden.contains(&l)) && !use_lead {
            let ls = lead_seat.unwrap();
            let mut orig = bset64(&a[ls as usize]);
            orig.extend(played_by[&ls].iter().cloned());
            if use_recal {
                let mi = lead_misses(fit.as_ref().unwrap().recal.as_ref().unwrap())?;
                w *= play_belief::lead_factor(b, &orig, Some(mi));
            } else {
                w *= play_belief::lead_factor(b, &orig, None);
            }
        }
        out.push(w);
    }
    if fit.is_some() && !lws.is_empty() {
        let top = pymax_f(lws.iter().cloned()).unwrap();
        out = out.iter().zip(lws.iter()).map(|(w, lw)| w * (lw - top).exp()).collect();
    }
    Ok(out)
}

fn seats_all() -> [Seat; 4] {
    ALL
}

fn world_masks(b: &BoardState, a: &Assign, hidden: &[Seat]) -> R<Hands> {
    let mut w: Hands = [0; 4];
    for s in seats_all() {
        w[s as usize] = if hidden.contains(&s) { mask_of(&a[s as usize]) } else { mask_cards(&hand_of(b, s)?.cards) };
    }
    Ok(w)
}

fn solve3(trump: Option<Suit>, trick: &[Card], seat: Seat, pbns: &[String]) -> Vec<(u8, Vec<i32>)> {
    let leader = sadd(seat, -(trick.len() as i64));
    let t52: Vec<u8> = trick.iter().map(c52).collect();
    let refs: Vec<&str> = pbns.iter().map(|s| s.as_str()).collect();
    dds::solve(alphamu::_strain_i(trump), leader as i32, &t52, &refs, 3)
}

fn weighted_avg(res: &[(u8, Vec<i32>)], wts: Option<&[f64]>, n: usize) -> Vec<(u8, f64)> {
    if let Some(w) = wts {
        let tw = psum(&w[..n.min(w.len())]);
        if n > 0 && tw > 0.0 {
            return res
                .iter()
                .map(|(c, v)| {
                    let terms: Vec<f64> = w[..n.min(w.len())].iter().zip(v[..n].iter()).map(|(w, x)| w * (*x as f64)).collect();
                    (*c, psum(&terms) / tw)
                })
                .collect();
        }
    }
    res.iter().map(|(c, v)| (*c, v[..n].iter().map(|&x| x as i64).sum::<i64>() as f64 / n as f64)).collect()
}

pub fn _alphamu_card(b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>, ex: &mut Explain) -> R<Option<Card>> {
    let st = settings();
    let dummy = seat_partner(declarer);
    let defending = seat_is_ns(seat) != seat_is_ns(declarer);
    let known_seats: Vec<Seat>;
    let biq_seats: Vec<Seat>;
    if defending {
        if b.hands[dummy as usize].is_none() || bhand(b, dummy).is_empty() {
            return Ok(None);
        }
        known_seats = vec![seat, dummy];
        biq_seats = vec![seat];
    } else {
        known_seats = vec![declarer, dummy];
        biq_seats = vec![declarer, dummy];
        if st.decl_pimc > 0 {
            let (samples, hidden) = ds::_sample_defenders(b, seat, trick, declarer, hint_samples(st.decl_pimc), Some(known_seats.as_slice()))?;
            if !samples.is_empty() {
                let mut pbns: Vec<String> = Vec::new();
                for a in &samples {
                    pbns.push(alphamu::_pbn(&world_masks(b, a, &hidden)?));
                }
                let res = solve3(trump, trick, seat, &pbns);
                let wts = if st.play_weight { Some(play_weights(b, seat, trick, declarer, trump, &samples, &hidden)?) } else { None };
                if !res.is_empty() {
                    let n = res.iter().map(|(_, v)| v.len()).min().unwrap();
                    let wn: Option<&[f64]> = wts.as_deref().map(|w| &w[..n.min(w.len())]);
                    let wpos = wn.is_some_and(|w| psum(w) > 0.0);
                    if n > 0 {
                        let worlds: Vec<Hands> = samples.iter().map(|a| world_masks(b, a, &hidden)).collect::<R<Vec<Hands>>>()?;
                        record_hint_stats(seat, declarer, false, &res, n, wts.as_deref(), &worlds, &hidden);
                    }
                    let mut avg: Vec<(u8, f64)> = vec![];
                    if n > 0 && wpos {
                        avg = weighted_avg(&res, wn, n);
                    } else if n > 0 {
                        avg = weighted_avg(&res, None, n);
                    }
                    let util = if n > 0 && st.decl_goal == "imp" { _goal_utility(b, seat, trick, trump) } else { None };
                    if let Some(util) = util {
                        let ww: Vec<f64> = if wpos { wn.unwrap().to_vec() } else { vec![1.0; n] };
                        let tw = psum(&ww);
                        let uavg: Vec<(u8, f64)> = res
                            .iter()
                            .map(|(c, v)| {
                                let terms: Vec<f64> = ww.iter().zip(v[..n].iter()).map(|(w, &x)| w * (util[(x as i64).min(util.len() as i64 - 1) as usize] as f64)).collect();
                                (*c, psum(&terms) / tw)
                            })
                            .collect();
                        let ubest = pymax_f(uavg.iter().map(|x| x.1)).unwrap();
                        avg = avg.into_iter().filter(|(c, _)| uavg.iter().find(|u| u.0 == *c).unwrap().1 >= ubest - 1e-9).collect();
                    }
                    if n > 0 {
                        let best = pymax_f(avg.iter().map(|x| x.1)).ok_or("ValueError: max() iterable argument is empty")?;
                        let tied: Vec<Card> = avg.iter().filter(|(_, m)| *m >= best - 1e-9).map(|(c, _)| Card::from_code52(*c)).collect();
                        let pick = if tied.len() > 1 { _natural_declarer_card(&tied, b, seat, trick, trump) } else { tied.first().cloned() };
                        ex.why("Monte-Carlo search", &format!("Double-dummy average over {} sampled layouts.", pbns.len()));
                        return Ok(pick);
                    }
                }
            }
        }
    }
    let signalling = signals::is_enabled();
    let nw = if defending && st.def_pimc > 0 { hint_samples(st.def_pimc) } else { st.amu_worlds };
    let mut sig_wts: Option<Vec<f64>> = None;
    let samples: Vec<Assign>;
    let hidden: Vec<Seat>;
    if defending && st.read_signals && signalling && signal_trust::reading_active() {
        let recs = signal_read::read(b, seat, declarer, trump)?;
        let (raw, hid) = ds::_sample_defenders(b, seat, trick, declarer, nw * 4, Some(known_seats.as_slice()))?;
        hidden = hid;
        let nwu = nw.max(0) as usize;
        if !recs.is_empty() && !raw.is_empty() && st.def_sig_soft > 0.0 && defending && st.def_pimc > 0 {
            let partner = seat_partner(seat);
            samples = raw.clone();
            sig_wts = Some(raw.iter().map(|a| st.def_sig_soft.powf(signal_misses(&recs, &bset32(&a[partner as usize])) as f64)).collect());
        } else if !recs.is_empty() && !raw.is_empty() {
            let partner = seat_partner(seat);
            let ok: Vec<bool> = raw.iter().map(|a| signal_read::consistent(&recs, &bset32(&a[partner as usize]))).collect();
            let kept: Vec<Assign> = raw.iter().zip(ok.iter()).filter(|(_, o)| **o).map(|(a, _)| a.clone()).collect();
            if st.def_sig_fill > 0.0 && defending && st.def_pimc > 0 && (kept.len() as i64) < nw {
                let rest: Vec<Assign> = raw.iter().zip(ok.iter()).filter(|(_, o)| !**o).map(|(a, _)| a.clone()).collect();
                let miss: Vec<i64> = rest.iter().map(|a| signal_misses(&recs, &bset32(&a[partner as usize]))).collect();
                let mut idx: Vec<usize> = (0..rest.len()).collect();
                idx.sort_by_key(|&i| (miss[i], i));
                idx.truncate((nw - kept.len() as i64).max(0) as usize);
                let mut s = kept.clone();
                s.extend(idx.iter().map(|&i| rest[i].clone()));
                let mut w = vec![1.0f64; kept.len()];
                w.extend(idx.iter().map(|&i| st.def_sig_fill.powf(1.max(miss[i]) as f64)));
                sig_wts = Some(w);
                samples = s;
            } else if kept.len() >= 2 {
                samples = kept.into_iter().take(nwu).collect();
            } else {
                samples = raw.into_iter().take(nwu).collect();
            }
        } else {
            samples = raw.into_iter().take(nwu).collect();
        }
    } else {
        let (s, h) = ds::_sample_defenders(b, seat, trick, declarer, nw, Some(known_seats.as_slice()))?;
        samples = s;
        hidden = h;
    }
    if samples.is_empty() {
        return Ok(None);
    }
    let mut disc_shadow: Option<Vec<(String, Option<Vec<f64>>, DiscShadowCfg)>> = None;
    if defending && st.def_pimc > 0 && signalling && st.read_signals {
        let dres = _disc_weights(b, seat, trick, declarer, trump, &samples).unwrap_or((None, vec![]));
        let (dw, dvar) = dres;
        if !st.disc_shadow.is_empty() {
            let mut v = Vec::new();
            for (nm, w) in dvar {
                let cfg = st.disc_shadow.iter().find(|(n, _)| *n == nm).map(|(_, c)| c.clone()).unwrap();
                let comb = match (&sig_wts, &w) {
                    (sw, None) => sw.clone(),
                    (None, Some(w)) => Some(w.clone()),
                    (Some(sw), Some(w)) => Some(sw.iter().zip(w.iter()).map(|(x, y)| x * y).collect()),
                };
                v.push((nm, comb, cfg));
            }
            disc_shadow = Some(v);
        }
        if let Some(dw) = dw {
            sig_wts = Some(match &sig_wts {
                None => dw,
                Some(sw) => sw.iter().zip(dw.iter()).map(|(x, y)| x * y).collect(),
            });
        }
    }
    if defending && st.def_pimc > 0 {
        let ds_ref = disc_shadow.as_ref().filter(|d| !d.is_empty());
        let pick = _defence_pimc(b, seat, trick, declarer, trump, &samples, &hidden, signalling, sig_wts.as_deref(), ds_ref)?;
        if let Some(p) = pick {
            ex.why(
                "Monte-Carlo defence",
                &format!(
                    "Double-dummy average over {} sampled layouts of declarer's and partner's hands consistent with the bidding and play{}",
                    samples.len(),
                    if signalling { " (ties broken by the standard signal)." } else { "." }
                ),
            );
            return Ok(Some(p));
        }
    }
    let mut worlds: Vec<Hands> = Vec::new();
    for a in &samples {
        worlds.push(world_masks(b, a, &hidden)?);
    }
    let mut amu = alphamu::AlphaMu::new(
        trump,
        declarer,
        st.amu_depth,
        st.amu_budget,
        Some(biq_seats.as_slice()),
        defending && st.def_rollout_leaf,
        b.vulnerability,
        if signalling && defending { st.signal_margin } else { 0.0 },
        if defending && trump.is_none() { st.second_low } else { 0.0 },
        st.amu_solves,
    );
    let err: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
    let mut tb_sig = |tied: &[u8]| -> Option<u8> {
        let cards: Vec<Card> = tied.iter().map(|&c| Card::from_code52(c)).collect();
        match signals::choose_signal_card(&cards, b, seat, trick, declarer, trump) {
            Ok(c) => Some(c.code52()),
            Err(e) => {
                *err.borrow_mut() = Some(e);
                None
            }
        }
    };
    let mut tb_nat = |tied: &[u8]| -> Option<u8> {
        let cards: Vec<Card> = tied.iter().map(|&c| Card::from_code52(c)).collect();
        _natural_declarer_card(&cards, b, seat, trick, trump).map(|c| c.code52())
    };
    let tb: Option<&mut dyn FnMut(&[u8]) -> Option<u8>> = if defending && signalling {
        Some(&mut tb_sig)
    } else if !defending {
        Some(&mut tb_nat)
    } else {
        None
    };
    let t0 = bid_sim::now();
    let chosen = amu.choose(seat, trick, &worlds, tb)?;
    if let Some(e) = err.borrow_mut().take() {
        return Err(e);
    }
    {
        let mut g = AMU_EFFORT.lock().unwrap();
        if g.len() < 100000 {
            let secs = format!("{:.2}", bid_sim::now() - t0).parse::<f64>().unwrap_or(0.0);
            g.push((amu.effort(), secs, amu.hang_guard_fired));
        }
    }
    if chosen.is_some() {
        let side = if defending { "defence" } else { "declarer play" };
        ex.why(
            "Alpha-mu search",
            &format!(
                "Alpha-mu single-dummy search ({}): sampled {} hidden layouts consistent with the play so far, double-dummy evaluated each, and committed to the one line that maximises tricks across all of them{}",
                side,
                worlds.len(),
                if defending && signalling { " \u{2014} ties broken by the standard signal." } else { "." }
            ),
        );
    }
    Ok(chosen.map(Card::from_code52))
}

fn signal_misses(recs: &[signal_read::SigRec], partner_remaining: &BTreeSet<i32>) -> i64 {
    let mut n = 0;
    for rec in recs {
        if let Some(conv) = signal_read::convention_card(rec, &signal_read::hand_at(rec, partner_remaining)) {
            if conv != rec.card52 {
                n += 1;
            }
        }
    }
    n
}
pub fn _signal_misses(recs: &[signal_read::SigRec], partner_remaining: &BTreeSet<i32>) -> i64 {
    signal_misses(recs, partner_remaining)
}

pub fn _disc_weights(_b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>, samples: &[Assign]) -> R<(Option<Vec<f64>>, Vec<(String, Option<Vec<f64>>)>)> {
    let st = settings();
    let partner = seat_partner(seat);
    let ptype = disc_read::partner_type(partner);
    let live: Option<&'static str> = if signal_trust::discard_reading_active(Some(partner as i64), Some(&ptype)) { disc_read::reader_for(&ptype, None) } else { None };
    let shadow: Vec<(String, Option<&'static str>)> = st
        .disc_shadow
        .iter()
        .map(|(nm, v)| {
            let mode = match &v.disc {
                None => "off".to_string(),
                Some((m, _)) => m.clone().unwrap_or_else(|| "off".to_string()),
            };
            (nm.clone(), disc_read::reader_for(&ptype, Some(&mode)))
        })
        .collect();
    if live.is_none() && !shadow.iter().any(|(_, r)| r.is_some()) {
        return Ok((None, shadow.into_iter().map(|(n, _)| (n, None)).collect()));
    }
    let recs = disc_read::records(_b, seat, declarer, trump, trick);
    if recs.is_empty() {
        return Ok((None, shadow.into_iter().map(|(n, _)| (n, None)).collect()));
    }
    let hands: Vec<Vec<i64>> = samples.iter().map(|a| bset64(&a[partner as usize]).into_iter().collect()).collect();
    let w_for = |reader: Option<&str>, alpha: f64| -> R<Option<Vec<f64>>> {
        match reader {
            None => Ok(None),
            Some(r) => disc_read::weights(&recs, &hands, Some(r), &ptype, alpha),
        }
    };
    let dw = w_for(live, disc_read::cfg().alpha)?;
    let mut dvar = Vec::new();
    for (nm, r) in &shadow {
        let alpha = st.disc_shadow.iter().find(|(n, _)| n == nm).and_then(|(_, v)| v.disc.as_ref().and_then(|d| d.1)).unwrap_or(1.0);
        dvar.push((nm.clone(), w_for(*r, alpha)?));
    }
    Ok((dw, dvar))
}

pub fn _variant_margin(b: &BoardState, seat: Seat, trick: &[Card], trump: Option<Suit>, signalling: bool, sigm: Option<&BTreeMap<String, Option<f64>>>) -> R<f64> {
    let st = settings();
    let mut margin = if signalling { st.signal_margin } else { 0.0 };
    if signalling && !trick.is_empty() {
        let mut merged = st.sig_m.clone();
        if let Some(s) = sigm {
            for (k, v) in s {
                merged.insert(k.clone(), *v);
            }
        }
        margin = _sig_margin(b, seat, trick, trump, margin, Some(&merged))?;
    }
    if st.def_onlead_best && trick.is_empty() && !b.tricks.is_empty() {
        margin = 0.0;
    }
    Ok(margin)
}

pub fn _final_card(avg: &[(u8, f64)], margin: f64, b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>, signalling: bool) -> R<Card> {
    let pick = _pimc_pick(avg, margin, signalling, b, seat, trick, declarer, trump)?;
    if !trick.is_empty() && def_follow::any_on() {
        if let Some(alt) = def_follow::rule_pick(b, seat, trick, avg, pick, None)? {
            return Ok(Card::from_code52(alt.0));
        }
    }
    if trick.is_empty() && !b.tricks.is_empty() {
        if let Ok(Some(alt)) = def_onlead::choose(b, seat, declarer, trump, avg, pick.code52()) {
            return Ok(Card::from_code52(alt));
        }
    }
    Ok(pick)
}

pub fn _pimc_pick(avg: &[(u8, f64)], margin: f64, signalling: bool, b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>) -> R<Card> {
    let best = pymax_f(avg.iter().map(|x| x.1)).ok_or("ValueError: max() iterable argument is empty")?;
    let mm = if margin > 1e-9 { margin } else { 1e-9 };
    let tied: Vec<Card> = avg.iter().filter(|(_, m)| *m >= best - mm).map(|(c, _)| Card::from_code52(*c)).collect();
    if tied.len() == 1 {
        return Ok(tied[0]);
    }
    if signalling {
        return signals::choose_signal_card(&tied, b, seat, trick, declarer, trump);
    }
    let exact: Vec<Card> = avg.iter().filter(|(_, m)| *m >= best - 1e-9).map(|(c, _)| Card::from_code52(*c)).collect();
    max_first(&exact, |c| c.rank).ok_or_else(|| "ValueError: max() iterable argument is empty".to_string())
}

pub fn _defence_pimc(
    b: &BoardState,
    seat: Seat,
    trick: &[Card],
    declarer: Seat,
    trump: Option<Suit>,
    samples: &[Assign],
    hidden: &[Seat],
    signalling: bool,
    sig_wts: Option<&[f64]>,
    disc_shadow: Option<&Vec<(String, Option<Vec<f64>>, DiscShadowCfg)>>,
) -> R<Option<Card>> {
    let st = settings();
    let mut pbns: Vec<String> = Vec::new();
    for a in samples {
        pbns.push(alphamu::_pbn(&world_masks(b, a, hidden)?));
    }
    let res = solve3(trump, trick, seat, &pbns);
    if res.is_empty() {
        return Ok(None);
    }
    let n = res.iter().map(|(_, v)| v.len()).min().unwrap();
    if n == 0 {
        return Ok(None);
    }
    let wts: Option<Vec<f64>> = if st.def_pimc_weight { Some(_defence_weights(b, seat, trick, declarer, samples, hidden)?) } else { None };
    let wts0 = wts.clone();
    let mut wts = wts;
    if let Some(sw) = sig_wts {
        wts = Some(match &wts {
            None => sw.to_vec(),
            Some(w) => w.iter().zip(sw.iter()).map(|(x, y)| x * y).collect(),
        });
    }
    let positive = |w: &[f64]| psum(&w[..n.min(w.len())]) > 0.0;
    {
        let worlds: Vec<Hands> = samples.iter().map(|a| world_masks(b, a, hidden)).collect::<R<Vec<Hands>>>()?;
        record_hint_stats(seat, declarer, true, &res, n, wts.as_deref(), &worlds, hidden);
    }
    let mut avg: Vec<(u8, f64)> = match &wts {
        Some(w) if positive(w) => weighted_avg(&res, Some(w), n),
        _ => weighted_avg(&res, None, n),
    };
    let mut margin = if signalling { st.signal_margin } else { 0.0 };
    if signalling && !trick.is_empty() {
        margin = _sig_margin(b, seat, trick, trump, margin, None)?;
    }
    if st.def_onlead_best && trick.is_empty() && !b.tricks.is_empty() {
        margin = 0.0;
    }
    if st.def_algo == "line" && avg.len() > 1 && (b.tricks.len() as i64 + 1) >= st.def_line_from {
        let line = _defence_line(b, seat, trick, declarer, trump, samples, hidden, &res, &avg, n, wts.as_deref(), margin)?;
        if let Some(l) = line {
            avg = l;
        }
    }
    {
        let mut g = DEF_LAST.lock().unwrap();
        *g = DefLast { set: true, avg: avg.clone(), n, margin, ..Default::default() };
    }
    let pick = _pimc_pick(&avg, margin, signalling, b, seat, trick, declarer, trump)?;
    if !trick.is_empty() && signalling && !st.sig_m_shadow.is_empty() {
        let mut mine = pick;
        if def_follow::any_on() {
            if let Some(alt) = def_follow::rule_pick(b, seat, trick, &avg, pick, None)? {
                mine = Card::from_code52(alt.0);
            }
        }
        let mut ms: Vec<(String, u8)> = Vec::new();
        for (nm, cfg) in &st.sig_m_shadow {
            let m2 = _sig_margin(b, seat, trick, trump, st.signal_margin, Some(cfg))?;
            if m2 == margin {
                continue;
            }
            let mut c2 = _pimc_pick(&avg, m2, signalling, b, seat, trick, declarer, trump)?;
            if def_follow::any_on() {
                if let Some(alt) = def_follow::rule_pick(b, seat, trick, &avg, c2, None)? {
                    c2 = Card::from_code52(alt.0);
                }
            }
            if c2.code52() != mine.code52() {
                ms.push((nm.clone(), c2.code52()));
            }
        }
        DEF_LAST.lock().unwrap().mshadow = Some(ms);
    }
    if !trick.is_empty() && !st.def_follow_shadow.is_empty() {
        let mut sh: Vec<(String, u8)> = Vec::new();
        for nm in &st.def_follow_shadow {
            if let Some(r) = def_follow::rule_pick(b, seat, trick, &avg, pick, Some(nm.as_str()))? {
                sh.push((nm.clone(), r.0));
            }
        }
        DEF_LAST.lock().unwrap().shadow = Some(sh);
    }
    let mut result = pick;
    if !trick.is_empty() && def_follow::any_on() {
        if let Some((card, name)) = def_follow::rule_pick(b, seat, trick, &avg, pick, None)? {
            DEF_LAST.lock().unwrap().rule = Some((name.to_string(), pick.code52()));
            result = Card::from_code52(card);
        }
    } else if trick.is_empty() && !b.tricks.is_empty() {
        if let Ok(Some(alt)) = def_onlead::choose(b, seat, declarer, trump, &avg, pick.code52()) {
            result = Card::from_code52(alt);
        }
    }
    if let Some(dsh) = disc_shadow {
        if st.def_algo != "line" {
            let mut dm: Vec<(String, u8)> = Vec::new();
            for (nm, sw, cfg) in dsh {
                let mut wv: Option<Vec<f64>> = wts0.clone();
                if let Some(sw) = sw {
                    wv = Some(match &wv {
                        None => sw.clone(),
                        Some(w) => w.iter().zip(sw.iter()).map(|(x, y)| x * y).collect(),
                    });
                }
                let av: Vec<(u8, f64)> = match &wv {
                    Some(w) if positive(w) => weighted_avg(&res, Some(w), n),
                    _ => weighted_avg(&res, None, n),
                };
                let mv = _variant_margin(b, seat, trick, trump, signalling, cfg.sigm.as_ref())?;
                let cv = _final_card(&av, mv, b, seat, trick, declarer, trump, signalling)?;
                if cv.code52() != result.code52() {
                    dm.push((nm.clone(), cv.code52()));
                }
            }
            DEF_LAST.lock().unwrap().dshadow = Some(dm);
        }
    }
    Ok(Some(result))
}

pub fn _line_tiebreak(cards: &[u8]) -> u8 {
    *cards.iter().max_by_key(|&&c| ((c % 13) as i64, -((c / 13) as i64))).unwrap()
}

pub struct LineRes {
    pub seen: Option<Vec<u8>>,
    pub won: i64,
    pub nxt: Option<Vec<(u8, i64)>>,
    pub solves: i64,
}

pub fn _line_play_on(hands: &Hands, trick: &[(Seat, u8)], leader: Seat, me: Seat, card: u8, strain_i: i32, trump_i: Option<u8>) -> R<LineRes> {
    let mut hands = *hands;
    hands[me as usize] &= !(1u64 << card);
    let mut trick: Vec<(Seat, u8)> = trick.to_vec();
    trick.push((me, card));
    let (mut seen, mut won, mut solves): (Vec<u8>, i64, i64) = (vec![], 0, 0);
    let mut leader = leader;
    let mut nxt = seat_next(me);
    loop {
        if trick.len() == 4 {
            let win = alphamu::_trick_winner(&trick, trump_i);
            if seat_is_ns(win) == seat_is_ns(me) {
                won += 1;
            }
            trick = vec![];
            leader = win;
            nxt = win;
            if hands.iter().all(|&h| h == 0) {
                return Ok(LineRes { seen: Some(seen), won, nxt: None, solves });
            }
        }
        let pbn = alphamu::_pbn(&hands);
        let cur: Vec<u8> = trick.iter().map(|(_, c)| *c).collect();
        if nxt == me {
            let res = dds::solve(strain_i, leader as i32, &cur, &[pbn.as_str()], 3);
            solves += 1;
            let d: Vec<(u8, i64)> = res.iter().filter(|(_, v)| !v.is_empty()).map(|(c, v)| (*c, v[0] as i64)).collect();
            return Ok(LineRes { seen: Some(seen), won, nxt: Some(d), solves });
        }
        let res = dds::solve(strain_i, leader as i32, &cur, &[pbn.as_str()], 2);
        solves += 1;
        if res.is_empty() {
            return Ok(LineRes { seen: None, won, nxt: None, solves });
        }
        let keys: Vec<u8> = res.iter().map(|(c, _)| *c).collect();
        let pick = _line_tiebreak(&keys);
        hands[nxt as usize] &= !(1u64 << pick);
        trick.push((nxt, pick));
        seen.push(pick);
        nxt = seat_next(nxt);
    }
}

fn res_get<'a>(res: &'a [(u8, Vec<i32>)], c: u8) -> &'a Vec<i32> {
    &res.iter().find(|(k, _)| *k == c).unwrap().1
}

pub fn _defence_line(
    b: &BoardState,
    seat: Seat,
    trick: &[Card],
    _declarer: Seat,
    trump: Option<Suit>,
    samples: &[Assign],
    hidden: &[Seat],
    res: &[(u8, Vec<i32>)],
    avg: &[(u8, f64)],
    n: usize,
    wts: Option<&[f64]>,
    margin: f64,
) -> R<Option<Vec<(u8, f64)>>> {
    let st = settings();
    let t0 = bid_sim::now();
    DEF_LINE_STATS.lock().unwrap().calls += 1;
    let strain_i = alphamu::_strain_i(trump);
    let trump_i: Option<u8> = trump;
    let leader = sadd(seat, -(trick.len() as i64));
    let cur: Vec<(Seat, u8)> = trick.iter().enumerate().map(|(i, c)| (sadd(leader, i as i64), c.code52())).collect();
    let mut worlds: Vec<Hands> = Vec::new();
    for a in samples.iter().take(n) {
        worlds.push(world_masks(b, a, hidden)?);
    }
    let w: Vec<f64> = match wts {
        Some(w) if psum(&w[..n.min(w.len())]) > 0.0 => w[..n.min(w.len())].to_vec(),
        _ => vec![1.0; n],
    };
    let tw = psum(&w);
    let mut order: Vec<usize> = (0..avg.len()).collect();
    order.sort_by(|&x, &y| (-avg[x].1).partial_cmp(&(-avg[y].1)).unwrap_or(std::cmp::Ordering::Equal));
    let mut reps: Vec<u8> = vec![];
    let mut same: Vec<(u8, Vec<u8>)> = vec![];
    for &oi in &order {
        let c = avg[oi].0;
        let mut found = false;
        for &r in &reps {
            if r / 13 == c / 13 && res_get(res, r)[..n] == res_get(res, c)[..n] {
                match same.iter_mut().find(|(k, _)| *k == r) {
                    Some((_, v)) => v.push(c),
                    None => same.push((r, vec![c])),
                }
                found = true;
                break;
            }
        }
        if !found {
            reps.push(c);
        }
    }
    let avg_of = |c: u8| avg.iter().find(|(k, _)| *k == c).unwrap().1;
    let mut out: Vec<(u8, f64)> = vec![];
    let mut best_line: Option<f64> = None;
    let mut solves = 0i64;
    let mut first_cost: Option<i64> = None;
    let k_lim = st.def_line_k.max(1) as usize;
    for &c in reps.iter().take(k_lim) {
        if let Some(bl) = best_line {
            if avg_of(c) < bl - margin - 1e-9 {
                break;
            }
        }
        if let Some(fc) = first_cost {
            if st.def_line_solves > 0 && solves + fc > st.def_line_solves {
                DEF_LINE_STATS.lock().unwrap().capped += 1;
                break;
            }
        }
        let before = solves;
        let mut groups: Vec<(Vec<u8>, Vec<(usize, i64, Option<Vec<(u8, i64)>>)>)> = vec![];
        let mut failed = false;
        for (i, wd) in worlds.iter().enumerate() {
            let r = _line_play_on(wd, &cur, leader, seat, c, strain_i, trump_i)?;
            solves += r.solves;
            let seen = match r.seen {
                None => {
                    failed = true;
                    break;
                }
                Some(s) => s,
            };
            if let Some(nx) = &r.nxt {
                let mx = nx.iter().map(|x| x.1).max().ok_or("ValueError: max() iterable argument is empty")?;
                if r.won + mx != res_get(res, c)[i] as i64 {
                    DEF_LINE_STATS.lock().unwrap().mismatch += 1;
                }
            }
            match groups.iter_mut().find(|(k, _)| *k == seen) {
                Some((_, v)) => v.push((i, r.won, r.nxt)),
                None => groups.push((seen, vec![(i, r.won, r.nxt)])),
            }
        }
        if failed {
            let mut g = DEF_LINE_STATS.lock().unwrap();
            g.solves += solves;
            g.secs += bid_sim::now() - t0;
            return Ok(None);
        }
        let mut tot = 0.0f64;
        for (_, g) in &groups {
            if g[0].2.is_none() {
                let terms: Vec<f64> = g.iter().map(|(i, won, _)| w[*i] * (*won as f64)).collect();
                tot += psum(&terms);
                continue;
            }
            let mut keyset: Option<BTreeSet<u8>> = None;
            for x in g {
                let nx = x.2.as_ref().ok_or("TypeError: 'NoneType' object is not iterable")?;
                let ks: BTreeSet<u8> = nx.iter().map(|p| p.0).collect();
                keyset = Some(match keyset {
                    None => ks,
                    Some(k) => k.intersection(&ks).cloned().collect(),
                });
            }
            let keys = keyset.unwrap();
            if keys.is_empty() {
                let mut terms: Vec<f64> = vec![];
                for (i, won, nx) in g {
                    let mx = nx.as_ref().unwrap().iter().map(|x| x.1).max().ok_or("ValueError: max() iterable argument is empty")?;
                    terms.push(w[*i] * ((*won + mx) as f64));
                }
                tot += psum(&terms);
                continue;
            }
            let mut best: Option<f64> = None;
            for k in &keys {
                let terms: Vec<f64> = g.iter().map(|(i, won, nx)| w[*i] * ((*won + nx.as_ref().unwrap().iter().find(|p| p.0 == *k).unwrap().1) as f64)).collect();
                let s = psum(&terms);
                best = Some(match best {
                    Some(bb) if !(s > bb) => bb,
                    _ => s,
                });
            }
            tot += best.unwrap();
        }
        if first_cost.is_none() {
            first_cost = Some(solves - before);
        }
        let v = tot / tw;
        let set = |c: u8, v: f64, out: &mut Vec<(u8, f64)>| match out.iter_mut().find(|(k, _)| *k == c) {
            Some(e) => e.1 = v,
            None => out.push((c, v)),
        };
        set(c, v, &mut out);
        if let Some((_, es)) = same.iter().find(|(k, _)| *k == c) {
            for &e in es {
                set(e, v, &mut out);
            }
        }
        best_line = Some(match best_line {
            None => v,
            Some(bl) => {
                if v > bl {
                    v
                } else {
                    bl
                }
            }
        });
    }
    {
        let mut g = DEF_LINE_STATS.lock().unwrap();
        g.solves += solves;
        g.secs += bid_sim::now() - t0;
    }
    if out.is_empty() {
        return Ok(None);
    }
    let r0 = reps[0];
    let gap = avg_of(r0) - out.iter().find(|(k, _)| *k == r0).unwrap().1;
    for &(c, a) in avg {
        if !out.iter().any(|(k, _)| *k == c) {
            out.push((c, a - gap));
        }
    }
    let pimc_best = pymax_f(avg.iter().map(|x| x.1)).unwrap();
    let mut top: Option<(u8, f64, f64)> = None;
    for &(c, v) in &out {
        let a = avg_of(c);
        match top {
            Some((_, tv, ta)) if !(v > tv || (v == tv && a > ta)) => {}
            _ => top = Some((c, v, a)),
        }
    }
    let tc = top.unwrap().0;
    if !avg.iter().any(|(c, a)| *c == tc && *a >= pimc_best - 1e-9) {
        DEF_LINE_STATS.lock().unwrap().changed += 1;
    }
    Ok(Some(out))
}

pub fn _defence_weights(b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, samples: &[Assign], hidden: &[Seat]) -> R<Vec<f64>> {
    let st = settings();
    let plays = play_belief::plays_so_far(b, Some(trick), Some(seat))?;
    let lead_seat: Option<Seat> = b.tricks.first().map(|t| t.leader);
    let played_by: HashMap<Seat, BTreeSet<i64>> = hidden.iter().map(|&d| (d, plays.iter().filter(|(who, _, _)| *who == d).map(|(_, c, _)| *c).collect())).collect();
    let mut out = vec![];
    for a in samples {
        let mut w = 1.0f64;
        for &d in hidden {
            w *= play_belief::restricted_choice(&plays, d, &bset64(&a[d as usize])).0;
        }
        if st.play_lead && lead_seat.is_some_and(|l| hidden.contains(&l) && l != declarer) {
            let ls = lead_seat.unwrap();
            let mut orig = bset64(&a[ls as usize]);
            orig.extend(played_by[&ls].iter().cloned());
            w *= play_belief::lead_factor(b, &orig, None);
        }
        out.push(w);
    }
    Ok(out)
}

pub fn _defense_rollout_card(b: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>, legal: &[Card]) -> R<Option<Card>> {
    let st = settings();
    defender_search::best_defense(b, seat, trick, declarer, trump, legal, st.amu_worlds, st.amu_budget)
}

pub fn _lead_candidates(legal: &[Card]) -> Vec<Card> {
    let by = _by_suit(legal);
    let mut out = vec![];
    for (_, cs) in &by {
        out.push(cs[0]);
        if cs.len() > 1 {
            out.push(*cs.last().unwrap());
        }
    }
    out
}

pub fn decide(board: &BoardState, seat: Seat, current_trick_cards: &[Card], search: bool, ex: &mut Explain) -> R<Option<Card>> {
    let st = settings();
    let trick: Vec<Card> = current_trick_cards.to_vec();
    let b = redact(board, seat, &trick);
    let hand = hand_of(&b, seat)?;
    if hand.cards.is_empty() {
        return Ok(None);
    }
    let lead_suit = trick.first().map(|c| c.suit);
    let legal = _legal(hand, lead_suit);
    if legal.len() == 1 {
        ex.why("Forced", "Only one legal card to play.");
        return Ok(Some(legal[0]));
    }
    let trump: Option<Suit> = match board.contract {
        Some(c) if c.suit != NOTRUMP => Some(c.suit),
        _ => None,
    };
    let declarer = board.contract.map(|c| c.declarer).unwrap_or(seat);
    let on_lead = trick.is_empty();
    let opening = on_lead && board.tricks.is_empty();
    if opening {
        return Ok(Some(_opening_lead(&b, seat, ex)?));
    }
    if search && board.contract.is_some() {
        let defending = seat_is_ns(seat) != seat_is_ns(declarer);
        let spots_only = !st.signal_safe || legal.iter().all(|c| c.rank >= 6);
        if defending && signals::is_enabled() && lead_suit.is_some() && !legal.is_empty() && legal[0].suit == lead_suit.unwrap() && spots_only {
            let wi = _winning_index(&trick, trump);
            if !legal.iter().any(|c| _beats(c, &trick[wi], lead_suit.unwrap(), trump)) {
                ex.why(
                    "Signal",
                    "Following suit but unable to win this trick, so the choice of spot is free \u{2014} playing the standard signal (attitude / count) so partner can read our holding.",
                );
                return Ok(Some(signals::choose_signal_card(&legal, &b, seat, &trick, declarer, trump)?));
            }
        }
        let mut amc: Option<Card> = None;
        if defending && st.def_rollout {
            amc = _defense_rollout_card(&b, seat, &trick, declarer, trump, &legal)?;
            if amc.is_some() {
                ex.why("Defensive rollout", "Chose the defensive card by Monte-Carlo rollout against a realistic (no-peek) partner.");
            }
        } else if !defending || st.amu_defense {
            amc = _alphamu_card(&b, seat, &trick, declarer, trump, ex)?;
        }
        if let Some(a) = amc {
            if legal.iter().any(|c| c.suit == a.suit && c.rank == a.rank) {
                return Ok(Some(a));
            }
        }
    }
    if on_lead {
        return Ok(Some(_lead(&b, seat, &legal, trump, declarer, ex)?));
    }
    let ls = lead_suit.unwrap();
    if legal.iter().any(|c| c.suit == ls) {
        return Ok(Some(_follow(&b, seat, &legal, &trick, trump, declarer, ex)?));
    }
    Ok(Some(_discard(&b, seat, &legal, &trick, declarer, ex)?))
}

pub fn rollout_decide(rb: &BoardState, seat: Seat, trick: &[Card]) -> R<Card> {
    decide(rb, seat, trick, false, &mut Explain::off())?.ok_or_else(|| "AttributeError: 'NoneType' object has no attribute 'suit'".to_string())
}
