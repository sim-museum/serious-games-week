// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::logic::{hand_strength_percentile, nash_push_pct};
use crate::pystats::{c_pow, float_repr, py_sum, Num};

const RANKS: &str = "AKQJT98765432";

fn ridx(c: char) -> i64 {
    RANKS.find(c).expect("rank") as i64
}
fn pct0(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}
fn has(s: &str, c: char) -> bool {
    s.contains(c)
}
fn ch(s: &str, i: usize) -> char {
    s.chars().nth(i).unwrap()
}

impl Num {
    pub fn py_str(self) -> String {
        match self {
            Num::I(i) => i.to_string(),
            Num::F(f) => float_repr(f),
        }
    }
    pub fn mul_int(self, k: i64) -> Num {
        match self {
            Num::I(i) => Num::I(i * k),
            Num::F(f) => Num::F(f * k as f64),
        }
    }
}

fn int_of(x: f64) -> i64 {
    x.trunc() as i64
}

pub fn hand_to_range_notation(hand: &[String]) -> Option<String> {
    if hand.len() < 2 {
        return None;
    }
    let (mut r1, mut r2) = (ch(&hand[0], 0), ch(&hand[1], 0));
    let (mut s1, mut s2) = (ch(&hand[0], 1), ch(&hand[1], 1));
    if ridx(r1) > ridx(r2) {
        std::mem::swap(&mut r1, &mut r2);
        std::mem::swap(&mut s1, &mut s2);
    }
    Some(if r1 == r2 {
        format!("{r1}{r2}")
    } else if s1 == s2 {
        format!("{r1}{r2}s")
    } else {
        format!("{r1}{r2}o")
    })
}

struct Hand {
    c1: String,
    c2: String,
    r1: char,
    r2: char,
    s1: char,
    s2: char,
    is_suited: bool,
    is_pair: bool,
    high_val: i64,
    low_val: i64,
    high_rank: char,
    low_rank: char,
    gap: i64,
    hand_str: String,
}

fn parse_hand(h: &[String]) -> Hand {
    let (c1, c2) = (h[0].clone(), h[1].clone());
    let (r1, r2, s1, s2) = (ch(&c1, 0), ch(&c2, 0), ch(&c1, 1), ch(&c2, 1));
    let is_suited = s1 == s2;
    let is_pair = r1 == r2;
    let (r1v, r2v) = (ridx(r1), ridx(r2));
    let high_val = r1v.min(r2v);
    let low_val = r1v.max(r2v);
    let high_rank = ch(RANKS, high_val as usize);
    let low_rank = ch(RANKS, low_val as usize);
    let hand_str = if is_pair {
        format!("{r1}{r2}")
    } else if is_suited {
        format!("{high_rank}{low_rank}s")
    } else {
        format!("{high_rank}{low_rank}o")
    };
    Hand { c1, c2, r1, r2, s1, s2, is_suited, is_pair, high_val, low_val, high_rank, low_rank, gap: low_val - high_val, hand_str }
}

fn board_ranks_of(board: &[String]) -> Vec<char> {
    board.iter().map(|c| ch(c, 0)).collect()
}
fn board_suits_of(board: &[String]) -> Vec<char> {
    board.iter().map(|c| ch(c, 1)).collect()
}
fn count_of<T: PartialEq + Copy>(v: &[T], x: T) -> usize {
    v.iter().filter(|&&y| y == x).count()
}
fn distinct<T: PartialEq + Copy>(v: &[T]) -> usize {
    let mut seen: Vec<T> = vec![];
    for &x in v {
        if !seen.contains(&x) {
            seen.push(x);
        }
    }
    seen.len()
}

#[derive(Clone, Debug, Default)]
pub struct StyleHistory {
    pub vpip: i64,
    pub pfr: i64,
    pub hands: i64,
    pub aggression: Vec<i64>,
}

impl StyleHistory {
    pub fn update_fiona(&mut self, action: &str, street: &str) {
        self.hands += 1;
        let a = action.to_lowercase();
        if a.contains("raise") || a.contains("bet") {
            self.aggression.push(1);
            if street == "Preflop" {
                self.pfr += 1;
            }
        } else if a.contains("call") {
            self.aggression.push(0);
            if street == "Preflop" {
                self.vpip += 1;
            }
        } else if a.contains("fold") {
            self.aggression.push(-1);
        }
    }
    pub fn adjusted_range(&self) -> Option<&'static str> {
        if self.hands < 3 {
            return None;
        }
        let n = self.aggression.len();
        let recent = if n > 10 { &self.aggression[n - 10..] } else { &self.aggression[..] };
        if recent.is_empty() {
            return None;
        }
        let avg = recent.iter().sum::<i64>() as f64 / recent.len() as f64;
        Some(if avg > 0.5 {
            "aggressive"
        } else if avg < -0.3 {
            "tight"
        } else {
            "loose"
        })
    }
}

pub fn get_opponent_advice(fiona: &StyleHistory, player_style: &str, num_opponents: i64, player_name: Option<&str>) -> String {
    let mut a: Vec<String> = vec![];
    if num_opponents == 1 {
        a.push("HEADS-UP STRATEGY:".into());
        if player_style == "tight" {
            a.push("vs TIGHT: They only play premium hands. Steal blinds aggressively.".into());
            a.push("When they bet big, BELIEVE them - they have it. Fold marginal hands.".into());
            a.push("Bluff rarely - tight players call with strong hands only.".into());
        } else if player_style == "loose" {
            a.push("vs LOOSE: They play too many hands. Value bet relentlessly.".into());
            a.push("Don't bluff - they call with anything. Let them hang themselves.".into());
            a.push("Your top pair is often good. Bet for value, not protection.".into());
        } else if player_style == "aggressive" {
            a.push("vs AGGRO: They bet/raise constantly. Trap with strong hands.".into());
            a.push("Check-call or check-raise. Let them bluff into you.".into());
            a.push("Don't get into raising wars without the nuts.".into());
        } else if player_style == "tom" && player_name == Some("Fluid Fiona") {
            if let Some(fs) = fiona.adjusted_range() {
                a.push(format!("vs FIONA (playing {} this session):", fs.to_uppercase()));
                if fs == "aggressive" {
                    a.push("She's been aggressive - expect more bluffs. Call lighter.".into());
                } else if fs == "tight" {
                    a.push("She's been tight - her bets mean strength. Fold more.".into());
                } else {
                    a.push("She's been loose - value bet wider. Don't bluff.".into());
                }
            } else {
                a.push("vs FIONA: Adaptive player. Watch for patterns.".into());
            }
        } else {
            a.push("vs BALANCED: Mix your play. Don't be predictable.".into());
        }
    } else if num_opponents == 2 {
        a.push("THREE-WAY STRATEGY:".into());
        a.push("Tighten up significantly. One opponent likely has a hand.".into());
        a.push("Bluffs work half as often. Need real equity to continue.".into());
    }
    a.join("\n")
}

pub fn get_strategy_advice(equity: f64, street: &str, hero_hand: &[String], board: &[String]) -> String {
    if hero_hand.len() < 2 {
        return "Deal cards to receive strategic advice.".into();
    }
    let h = parse_hand(hero_hand);
    let (r1, r2, s1, s2) = (h.r1, h.r2, h.s1, h.s2);
    let (high_rank, low_rank, high_val, low_val, gap) = (h.high_rank, h.low_rank, h.high_val, h.low_val, h.gap);
    let hs = &h.hand_str;
    let mut lines: Vec<String> = vec![];

    if street == "Preflop" {
        if h.is_pair {
            if high_val <= 1 {
                lines.push(format!("[{hs}] TIER 1 - PREMIUM PAIR"));
                lines.push("Action: Raise 3-4x BB. Re-raise all-in vs 3-bet.".into());
                if r1 == 'A' {
                    lines.push("AA: 85% vs random. Slow-play occasionally vs aggressive.".into());
                } else {
                    lines.push("KK: 82% vs random. Watch for aces on flop.".into());
                }
            } else if high_val <= 3 {
                lines.push(format!("[{hs}] TIER 1 - PREMIUM PAIR"));
                lines.push("Action: Raise any position. Call 3-bets, fold to 4-bet shoves from tight players.".into());
                lines.push("These overpairs are strong but vulnerable to A/K on board.".into());
            } else if high_val <= 5 {
                lines.push(format!("[{hs}] TIER 2 - STRONG PAIR"));
                lines.push("Action: Raise in position, call raises for set value.".into());
                lines.push("Set mining math: 12% flop set = need 8:1 implied odds.".into());
            } else if high_val <= 8 {
                lines.push(format!("[{hs}] TIER 3 - MEDIUM PAIR"));
                lines.push("Action: Raise if folded to, otherwise set-mine.".into());
                lines.push("Rarely win unimproved multiway. Need to hit set.".into());
            } else {
                lines.push(format!("[{hs}] TIER 4 - SMALL PAIR"));
                lines.push("Action: Call for set value only. Need 15:1 implied odds.".into());
                lines.push("Fold to raises unless very deep (20x+ effective stacks).".into());
            }
        } else if high_rank == 'A' {
            if low_rank == 'K' {
                lines.push(format!("[{hs}] TIER 1 - BIG SLICK"));
                lines.push("Action: Raise/3-bet from any position.".into());
                lines.push("Best unpaired hand. Still just ace-high until it connects!".into());
                if h.is_suited {
                    lines.push("Suited: Nut flush potential adds ~3% equity.".into());
                }
            } else if has("QJ", low_rank) {
                lines.push(format!("[{hs}] TIER 2 - STRONG BROADWAY"));
                lines.push(
                    if h.is_suited { "Action: Raise. Call 3-bets in position." } else { "Action: Raise. Fold to 3-bets from tight players." }
                        .into(),
                );
                lines.push("Beware domination by AK. Top pair often outkicked.".into());
            } else if low_rank == 'T' {
                lines.push(if h.is_suited { format!("[{hs}] TIER 3 - BROADWAY") } else { format!("[{hs}] TIER 4 - MARGINAL ACE") });
                lines.push(if h.is_suited { "Action: Raise in position." } else { "Action: Open late position only." }.into());
                lines.push("AT dominated by AJ/AQ/AK. Proceed with caution.".into());
            } else if h.is_suited && low_val >= 9 {
                lines.push(format!("[{hs}] TIER 3 - WHEEL ACE SUITED"));
                lines.push("Action: Good 3-bet bluff hand. Call for implied odds.".into());
                lines.push("Wheel straight potential (A-2-3-4-5) + nut flush.".into());
            } else if h.is_suited {
                lines.push(format!("[{hs}] TIER 4 - SUITED ACE"));
                lines.push("Action: Call in position for flush potential.".into());
                lines.push("Need to make flush to win big pots.".into());
            } else {
                if low_val <= 6 {
                    lines.push(format!("[{hs}] TIER 5 - TROUBLE HAND"));
                    lines.push("Action: Open button only. Fold to aggression.".into());
                } else {
                    lines.push(format!("[{hs}] FOLD - ACE RAG"));
                    lines.push("Action: Not profitable. Wait for better.".into());
                }
                lines.push("'Ace-rag offsuit loses more money than any other hand type.'".into());
            }
        } else if high_rank == 'K' {
            if low_rank == 'Q' {
                lines.push(if h.is_suited { format!("[{hs}] TIER 2 - ROYAL DRAW") } else { format!("[{hs}] TIER 3 - TRAP HAND") });
                lines.push("Action: Raise first-in. Fold to 3-bets from tight players.".into());
                lines.push("KQ often dominated by AK/AQ. Looks better than it plays.".into());
            } else if has("JT", low_rank) {
                lines.push(if h.is_suited { format!("[{hs}] TIER 3 - SUITED BROADWAY") } else { format!("[{hs}] TIER 4 - BROADWAY") });
                lines.push("Action: Raise in position. Good multiway hand if suited.".into());
            } else if h.is_suited {
                lines.push(format!("[{hs}] TIER 5 - SUITED KING"));
                lines.push("Action: Play from button/BB only. Flush potential.".into());
            } else {
                lines.push(format!("[{hs}] FOLD - KING RAG"));
                lines.push("Action: Not profitable long-term.".into());
            }
        } else if has("QJ", high_rank) && has("JT9", low_rank) {
            lines.push(if h.is_suited { format!("[{hs}] TIER 3 - BROADWAY CONNECTOR") } else { format!("[{hs}] TIER 4 - BROADWAY") });
            lines.push("Action: Raise in position. Good for straights/flushes.".into());
            lines.push("These hands flop well but often make second-best.".into());
        } else if h.is_suited && gap <= 2 && high_val >= 4 {
            lines.push(format!("[{hs}] TIER 3 - SUITED CONNECTOR"));
            lines.push("Action: Call with deep stacks. Best multiway.".into());
            lines.push(format!(
                "Need 15-20x implied odds. {}",
                if gap == 1 { "Connected: straights both ways." } else { "One-gapper: fewer straights." }
            ));
        } else if h.is_suited && gap <= 3 {
            lines.push(format!("[{hs}] TIER 5 - SUITED GAPPER"));
            lines.push("Action: Button/BB only with deep stacks.".into());
        } else if h.is_suited {
            lines.push(format!("[{hs}] TIER 5 - WEAK SUITED"));
            lines.push("Action: Defend BB cheaply. Rarely open.".into());
        } else {
            lines.push(format!("[{hs}] FOLD"));
            lines.push("Action: Not playable.".into());
        }
    } else {
        let board_ranks = board_ranks_of(board);
        let board_suits = board_suits_of(board);
        let has_pair_r1 = board_ranks.contains(&r1);
        let has_pair_r2 = board_ranks.contains(&r2);
        let has_overpair = if !board_ranks.is_empty() { h.is_pair && board_ranks.iter().all(|&br| ridx(r1) < ridx(br)) } else { false };
        let top_board_rank = board_ranks.first().copied();
        let has_top_pair = match top_board_rank {
            Some(t) => r1 == t || r2 == t,
            None => false,
        };
        let mut all_suits = vec![s1, s2];
        all_suits.extend(board_suits.iter().copied());
        let mut suit_counts: Vec<(char, usize)> = vec![];
        for &s in &all_suits {
            match suit_counts.iter_mut().find(|(c, _)| *c == s) {
                Some(e) => e.1 += 1,
                None => suit_counts.push((s, 1)),
            }
        }
        let sc = |s: char| suit_counts.iter().find(|(c, _)| *c == s).map(|e| e.1).unwrap_or(0);
        let max_suit_count = suit_counts.iter().map(|e| e.1).max().unwrap_or(0);
        let hero_flush_suit = if sc(s1) >= 4 {
            Some(s1)
        } else if sc(s2) >= 4 {
            Some(s2)
        } else {
            None
        };
        let has_flush = max_suit_count >= 5 && hero_flush_suit.is_some();
        let has_flush_draw = max_suit_count == 4 && hero_flush_suit.is_some();
        let board_paired = board_ranks.len() != distinct(&board_ranks);
        let monotone = if board_suits.len() >= 3 { distinct(&board_suits) == 1 } else { false };

        lines.push(format!("[{hs}] on {}", board.join(" ")));
        if has_flush {
            lines.push("MADE FLUSH - Strong! Bet for value.".into());
            if high_rank == 'A' && Some(s1) == hero_flush_suit {
                lines.push("Nut flush - can bet big/raise for stacks.".into());
            } else {
                lines.push("Watch for higher flushes on paired/4-flush boards.".into());
            }
        } else if h.is_pair && board_ranks.contains(&r1) {
            lines.push("SET - Monster! Build the pot aggressively.".into());
            lines.push("Don't slowplay wet boards. Get money in now.".into());
        } else if has_overpair {
            lines.push("OVERPAIR - Strong on dry boards.".into());
            lines.push(format!("Your {hs} beats all unpaired hands. Value bet 50-66% pot."));
        } else if has_top_pair {
            let t = top_board_rank.unwrap();
            let kicker = if r1 == t { high_rank } else { low_rank };
            let kicker_val = if kicker != t { ridx(kicker) } else { low_val };
            if kicker_val <= 2 {
                lines.push("TOP PAIR TOP KICKER - Strong value hand.".into());
                lines.push("Bet for value. Raise for protection on wet boards.".into());
            } else if kicker_val <= 5 {
                lines.push("TOP PAIR GOOD KICKER - Solid hand.".into());
                lines.push("Value bet but control pot vs aggression.".into());
            } else {
                lines.push("TOP PAIR WEAK KICKER - Vulnerable.".into());
                lines.push("Bet small for value/protection. Fold to big raises.".into());
            }
        } else if has_pair_r1 || has_pair_r2 {
            lines.push("MIDDLE/BOTTOM PAIR - Marginal showdown.".into());
            lines.push("Check-call small bets. Fold to significant aggression.".into());
        } else if has_flush_draw {
            let outs = 9;
            if street == "Flop" {
                lines.push(format!("FLUSH DRAW - {outs} outs = ~{}% to river", outs * 4));
                lines.push("Rule of 4: Need ~2:1 pot odds. Semi-bluff or check-call.".into());
            } else {
                lines.push(format!("FLUSH DRAW - {outs} outs = ~{}% to river", outs * 2));
                lines.push("Rule of 2: Need ~4:1 pot odds. Often fold without odds.".into());
            }
        } else {
            lines.push("NO MADE HAND".into());
            if equity > 0.35 {
                lines.push("Some equity present. Semi-bluff or check-call.".into());
            } else {
                lines.push("Weak holding. Check-fold without a good bluff story.".into());
            }
        }

        lines.push(String::new());
        let e = pct0(equity);
        if equity > 0.70 {
            lines.push(format!("EQUITY {e}: VALUE HARD"));
            lines.push("Bet 66-100% pot. Look for check-raise spots.".into());
        } else if equity > 0.50 {
            lines.push(format!("EQUITY {e}: VALUE BET"));
            lines.push("Bet 50-66% pot for value + protection.".into());
        } else if equity > 0.35 {
            lines.push(format!("EQUITY {e}: POT CONTROL"));
            lines.push("Small bets or check-call. Don't bloat the pot.".into());
        } else if equity > 0.20 {
            lines.push(format!("EQUITY {e}: DRAWING/MARGINAL"));
            lines.push("Need pot odds to continue. Check-call or fold.".into());
        } else {
            lines.push(format!("EQUITY {e}: GIVE UP"));
            lines.push("Check-fold. Only bluff with a believable story.".into());
        }
        if monotone && !has_flush && !has_flush_draw {
            lines.push("WARNING: Monotone board - someone likely has flush!".into());
        }
        if board_paired {
            lines.push("CAUTION: Paired board - full houses possible.".into());
        }
    }
    lines.join("\n")
}

#[derive(Clone, Debug)]
pub struct Opp {
    pub name: String,
    pub style: String,
}

#[derive(Clone, Debug, Default)]
pub struct HandCounts {
    pub seen: i64,
    pub played: i64,
    pub raised: i64,
}
pub type History169 = Vec<(String, Vec<HandCounts>)>;

#[derive(Clone, Debug, Default)]
pub struct Texture {
    pub texture: Option<String>,
    pub flush: Option<String>,
    pub straight: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Ctx {
    pub hero_hand: Option<Vec<String>>,
    pub street: Option<String>,
    pub equity: Option<f64>,
    pub pot: Option<Num>,
    pub pot_odds: Option<f64>,
    pub to_call: Option<Num>,
    pub num_opponents: Option<i64>,
    pub opponents: Option<Vec<Opp>>,
    pub players: Option<Vec<Opp>>,
    pub board: Option<Vec<String>>,
    pub texture: Option<Texture>,
    pub hero_stack: Option<Num>,
    pub hero_position: Option<String>,
    pub implied_odds: Option<f64>,
    pub current_bet: Option<Num>,
    pub bb_amount: Option<Num>,
    pub no_peek_equity: Option<f64>,
    pub sums: bool,
    pub ev: Option<AdviceEv>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AdviceEv {
    pub can_check: bool,
    pub call: f64,
    pub raise: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pick {
    Fold,
    Passive,
    Raise,
}

pub fn best_action(ev: &AdviceEv) -> char {
    match pick_best(ev) {
        Pick::Fold => 'f',
        Pick::Passive => 'c',
        Pick::Raise => 'r',
    }
}

fn pick_best(ev: &AdviceEv) -> Pick {
    let passive = if ev.can_check { 0.0 } else { ev.call };
    let (mut best, mut v) = if ev.can_check { (Pick::Passive, 0.0) } else { (Pick::Fold, 0.0) };
    if passive > v {
        best = Pick::Passive;
        v = passive;
    }
    if let Some(r) = ev.raise {
        if r > v {
            best = Pick::Raise;
        }
    }
    best
}

fn strip_tags(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn money(x: f64) -> String {
    format!("{}${:.1}", if x < 0.0 { "-" } else { "+" }, x.abs())
}

fn truthy(n: Option<Num>) -> Option<Num> {
    match n {
        Some(Num::I(0)) | None => None,
        Some(Num::F(f)) if f == 0.0 => None,
        x => x,
    }
}
fn or_num(n: Option<Num>, d: Num) -> Num {
    truthy(n).unwrap_or(d)
}

pub fn classify_hand_tier(is_pair: bool, is_suited: bool, high_val: i64, low_val: i64, gap: i64, position: &str) -> (i64, &'static str) {
    let high_rank = ch(RANKS, high_val as usize);
    let low_rank = ch(RANKS, low_val as usize);
    let is_late = position == "BTN" || position == "CO";
    let is_blind = position == "SB" || position == "BB";
    if is_pair && high_val <= 3 {
        return (1, "PREMIUM PAIR");
    }
    if high_rank == 'A' && low_rank == 'K' {
        return (1, "BIG SLICK");
    }
    if is_suited && high_rank == 'A' && low_rank == 'Q' {
        return (1, "PREMIUM SUITED");
    }
    if is_pair && high_val <= 5 {
        return (2, "STRONG PAIR");
    }
    if high_rank == 'A' && has("QJ", low_rank) {
        return (2, "STRONG ACE");
    }
    if is_suited && high_rank == 'K' && low_rank == 'Q' {
        return (2, "SUITED BROADWAY");
    }
    if is_late && high_rank == 'A' && low_rank == 'T' {
        return (2, "STRONG ACE (BTN)");
    }
    if is_pair && high_val <= 8 {
        return (3, "MEDIUM PAIR");
    }
    if is_suited && high_rank == 'A' {
        return (3, "SUITED ACE");
    }
    if is_suited && gap <= 1 && high_val >= 3 && high_val <= 8 {
        return (3, "SUITED CONNECTOR");
    }
    if has("KQ", high_rank) && has("QJT", low_rank) {
        return (3, "BROADWAY");
    }
    if is_late {
        if has("KQJ", high_rank) && has("JT9", low_rank) {
            return (3, "BROADWAY (LATE POS)");
        }
        if is_suited && gap <= 2 && high_val <= 8 {
            return (3, "SUITED GAPPER (LATE)");
        }
    }
    if is_pair {
        return (4, "SMALL PAIR");
    }
    if is_suited && gap <= 2 {
        return (4, "SUITED GAPPER");
    }
    if is_suited {
        return (4, "WEAK SUITED");
    }
    if is_late && has("AKQJT", high_rank) && has("KQJT9", low_rank) {
        return (4, "OFFSUIT BROADWAY (LATE)");
    }
    if is_blind && (has("AKQJ", high_rank) || is_suited) {
        return (4, "BLIND DEFENSE");
    }
    if is_late && (has("AKQJT", high_rank) || is_suited) {
        return (4, "STEAL CANDIDATE (BTN)");
    }
    (5, "FOLD")
}

pub fn analyze_made_hand(hero_hand: &[String], board: &[String], street: Option<&str>) -> (String, i64) {
    if board.is_empty() {
        return ("Preflop".into(), 0);
    }
    let is_river = street == Some("River") || board.len() >= 5;
    let (r1, r2) = (ch(&hero_hand[0], 0), ch(&hero_hand[1], 0));
    let (s1, s2) = (ch(&hero_hand[0], 1), ch(&hero_hand[1], 1));
    let board_ranks = board_ranks_of(board);
    let board_suits = board_suits_of(board);
    let mut all_ranks = vec![r1, r2];
    all_ranks.extend(board_ranks.iter().copied());
    let mut all_suits = vec![s1, s2];
    all_suits.extend(board_suits.iter().copied());

    fn counts(v: &[char]) -> Vec<(char, usize)> {
        let mut out: Vec<(char, usize)> = vec![];
        for &x in v {
            match out.iter_mut().find(|(c, _)| *c == x) {
                Some(e) => e.1 += 1,
                None => out.push((x, 1)),
            }
        }
        out
    }
    let rank_counts = counts(&all_ranks);
    let board_rank_counts = counts(&board_ranks);
    let suit_counts = counts(&all_suits);
    let rc = |r: char| rank_counts.iter().find(|(c, _)| *c == r).map(|e| e.1).unwrap_or(0);
    let brc = |r: char| board_rank_counts.iter().find(|(c, _)| *c == r).map(|e| e.1).unwrap_or(0);
    let sc = |s: char| suit_counts.iter().find(|(c, _)| *c == s).map(|e| e.1).unwrap_or(0);
    let is_pair = r1 == r2;

    let mut trips_rank: Option<char> = None;
    let mut pair_rank: Option<char> = None;
    for &(r, cnt) in &rank_counts {
        if cnt >= 3 {
            trips_rank = Some(r);
        } else if cnt == 2 {
            pair_rank = Some(r);
        }
    }
    if let (Some(t), Some(p)) = (trips_rank, pair_rank) {
        return (format!("FULL HOUSE ({t}s full of {p}s)"), 6);
    }
    for suit in [s1, s2] {
        if sc(suit) >= 5 {
            return ("FLUSH".into(), 5);
        }
    }
    if is_pair && rc(r1) >= 3 {
        return (format!("SET of {r1}s"), 5);
    }
    for hole_rank in [r1, r2] {
        if rc(hole_rank) >= 3 && brc(hole_rank) >= 2 {
            return (format!("TRIPS ({hole_rank}s)"), 5);
        }
    }
    let mut all_vals: Vec<i64> = all_ranks.iter().map(|&r| ridx(r)).collect();
    all_vals.sort();
    all_vals.dedup();
    if all_vals.len() >= 5 {
        for i in 0..all_vals.len() - 4 {
            if all_vals[i + 4] - all_vals[i] == 4 {
                let hero_vals = [ridx(r1), ridx(r2)];
                let sv = &all_vals[i..i + 5];
                if hero_vals.iter().any(|hv| sv.contains(hv)) {
                    return ("STRAIGHT".into(), 5);
                }
            }
        }
    }
    let pairs: Vec<char> = rank_counts.iter().filter(|(_, c)| *c >= 2).map(|e| e.0).collect();
    let hero_in_pairs: Vec<char> = [r1, r2].iter().copied().filter(|r| pairs.contains(r)).collect();
    let board_pairs: Vec<char> = board_rank_counts.iter().filter(|(_, c)| *c >= 2).map(|e| e.0).collect();
    if pairs.len() >= 2 && !hero_in_pairs.is_empty() {
        let contributed = hero_in_pairs.len();
        if contributed >= 2 {
            return ("TWO PAIR".into(), 4);
        } else if contributed == 1 && !board_pairs.is_empty() {
            return ("TWO PAIR (board pair)".into(), 2);
        } else {
            return ("TWO PAIR".into(), 3);
        }
    }
    if is_pair {
        let r1_val = ridx(r1);
        if board_ranks.iter().all(|&br| r1_val < ridx(br)) {
            return (format!("OVERPAIR ({r1}{r1})"), 3);
        } else {
            return (format!("POCKET PAIR ({r1}{r1})"), 2);
        }
    }
    let mut sorted_board = board_ranks.clone();
    sorted_board.sort_by_key(|&x| ridx(x));
    let top_rank = sorted_board[0];
    if r1 == top_rank || r2 == top_rank {
        let kicker = if r1 == top_rank { r2 } else { r1 };
        let kv = ridx(kicker);
        return if kv <= 2 {
            ("TOP PAIR TOP KICKER".into(), 3)
        } else if kv <= 5 {
            ("TOP PAIR GOOD KICKER".into(), 2)
        } else {
            ("TOP PAIR WEAK KICKER".into(), 2)
        };
    }
    if board_ranks.contains(&r1) || board_ranks.contains(&r2) {
        let paired_rank = if board_ranks.contains(&r1) { r1 } else { r2 };
        if sorted_board.len() >= 2 && paired_rank == sorted_board[1] {
            return (format!("SECOND PAIR ({paired_rank}s)"), 2);
        }
        return (format!("BOTTOM PAIR ({paired_rank}s)"), 2);
    }
    if !is_river {
        for suit in [s1, s2] {
            if sc(suit) == 4 {
                return ("FLUSH DRAW (9 outs)".into(), 1);
            }
        }
        if all_vals.len() >= 4 {
            for i in 0..all_vals.len() - 3 {
                if all_vals[i + 3] - all_vals[i] <= 4 {
                    return ("STRAIGHT DRAW".into(), 1);
                }
            }
        }
        let board_high = board_ranks.iter().map(|&b| ridx(b)).min().unwrap();
        let hero_high = ridx(r1).min(ridx(r2));
        if hero_high < board_high {
            return ("OVERCARDS".into(), 1);
        }
    }
    ("HIGH CARD".into(), 0)
}

pub fn count_outs(hero_hand: &[String], board: &[String]) -> i64 {
    let (r1, r2) = (ch(&hero_hand[0], 0), ch(&hero_hand[1], 0));
    let (s1, s2) = (ch(&hero_hand[0], 1), ch(&hero_hand[1], 1));
    let mut all_suits = vec![s1, s2];
    all_suits.extend(board_suits_of(board));
    let sc = |s: char| count_of(&all_suits, s);
    let mut outs = 0;
    if sc(s1) == 4 || sc(s2) == 4 {
        outs += 9;
    }
    let board_ranks = board_ranks_of(board);
    let mut all_vals: Vec<i64> = [r1, r2].iter().copied().chain(board_ranks.iter().copied()).map(ridx).collect();
    all_vals.sort();
    all_vals.dedup();
    if all_vals.len() >= 4 {
        for i in 0..all_vals.len() - 3 {
            let spread = all_vals[i + 3] - all_vals[i];
            if spread == 3 {
                outs += 8;
            } else if spread == 4 {
                outs += 4;
            }
        }
    }
    if !board_ranks.is_empty() {
        let board_high = board_ranks.iter().map(|&b| ridx(b)).min().unwrap();
        if ridx(r1) < board_high {
            outs += 3;
        }
        if ridx(r2) < board_high {
            outs += 3;
        }
    }
    outs.min(21)
}

#[allow(clippy::too_many_arguments)]
fn get_strategy_tip(
    street: &str,
    strength: i64,
    texture: Option<&str>,
    equity: f64,
    pot_odds: f64,
    to_call: Num,
    num_opps: i64,
    position: &str,
) -> Option<String> {
    let late = position == "CO" || position == "BTN";
    let wet = matches!(texture, Some("WET") | Some("VERY WET"));
    let tc_pos = num_gt0(to_call);
    let tc_zero = !tc_pos && num_eq0(to_call);
    let _ = tc_zero;
    let s: String = if street == "Preflop" {
        match strength {
            1 => "\"With premium hands, your goal is to get money in. Raise for value and don't slow-play - you want action with AA/KK.\"".into(),
            2 => {
                if late {
                    "\"Position is power. With a strong hand on the button, you can play more aggressively because you act last on every street.\"".into()
                } else {
                    "\"Strong hands play well, but be ready to let them go if a tight player shows real aggression.\"".into()
                }
            }
            3 => {
                if late {
                    "\"Suited connectors and small pairs are 'implied odds hands' - you need 15-20x your investment behind to make calling profitable. Play them cheaply in position.\"".into()
                } else {
                    "\"From early position, speculative hands are dangerous. You need great implied odds (15:1+) to play them profitably.\"".into()
                }
            }
            4 => "\"Marginal hands lose money in the long run. The difference between pros and amateurs is discipline to fold trash.\"".into(),
            _ => {
                if tc_pos {
                    "\"When facing a raise with a weak hand, folding is almost always correct. Don't pay to see flops with garbage.\"".into()
                } else {
                    "\"Even from the blinds, some hands should be folded. Saving bets is as important as winning them.\"".into()
                }
            }
        }
    } else if street == "River" {
        if strength >= 5 {
            format!("\"On the river with a monster, bet for value! Your equity is {}. Size your bet to get called by worse hands - usually 50-75% pot.\"", pct0(equity))
        } else if strength >= 3 {
            if tc_pos {
                format!("\"River decision: You have {} equity. If you think you're ahead more than {} of the time, calling is profitable.\"", pct0(equity), pct0(pot_odds))
            } else {
                format!("\"With a strong hand on the river ({} equity), bet for thin value. Worse hands will call more often than you think.\"", pct0(equity))
            }
        } else if strength == 2 {
            if tc_pos {
                format!("\"Medium hands on the river are tough. You need to be right {} of the time to call. Trust your reads on opponent tendencies.\"", pct0(pot_odds))
            } else {
                "\"With a medium hand and no bet facing you, checking is usually best. You rarely get called by worse or fold out better.\"".into()
            }
        } else if num_eq0(to_call) {
            let bluff_freq = if pot_odds > 0.0 { pot_odds } else { 0.33 };
            format!("\"River bluff math: Your bluff needs to work {} of the time to break even. Does your opponent fold that often? Consider their tendencies.\"", pct0(bluff_freq))
        } else {
            "\"Facing a river bet with nothing - this is where reads matter. Tight players rarely bluff the river. Fold unless you have a strong read.\"".into()
        }
    } else if strength >= 5 {
        if wet {
            "\"On wet boards with a monster, bet now! Don't give free cards. Make opponents pay to chase their draws.\"".into()
        } else {
            "\"With a monster on a dry board, you can slow-play for one street to let opponents catch up - but don't get too tricky.\"".into()
        }
    } else if strength == 4 {
        if num_opps > 1 {
            "\"Two pair is vulnerable multiway. Bet to protect your hand and charge draws - don't let the whole table see free cards.\"".into()
        } else {
            "\"Two pair is usually the best hand heads-up. Value bet and don't slow-play on coordinated boards.\"".into()
        }
    } else if strength == 3 {
        if wet {
            "\"Top pair on a wet board is a one-pair hand in a two-pair world. Bet for protection but be ready to fold to heavy heat.\"".into()
        } else {
            "\"Top pair, top kicker on a dry board is often best. Value bet two streets but control the pot size.\"".into()
        }
    } else if strength == 2 {
        "\"With medium-strength hands, pot control is key. Check-call to keep the pot small and get to showdown cheaply.\"".into()
    } else if strength == 1 {
        if pot_odds > 0.0 && equity > pot_odds {
            format!("\"POT ODDS: You have {} equity vs {} needed - this is a +EV call! IMPLIED ODDS make it even better if stacks are deep.\"", pct0(equity), pct0(pot_odds))
        } else if pot_odds > 0.0 {
            format!("\"POT ODDS: You have {} equity but need {}. Consider IMPLIED ODDS - can you win a big pot if you hit? If not, fold or semi-bluff.\"", pct0(equity), pct0(pot_odds))
        } else {
            "\"With a draw and no bet to call, semi-bluff! You can win by making them fold OR by hitting your hand. Bet 50-66% pot.\"".into()
        }
    } else if num_eq0(to_call) {
        "\"When you have nothing but it's checked to you, a well-timed bluff can take it down. But pick your spots - bluff dry boards, not wet ones.\"".into()
    } else {
        "\"When you've got nothing and facing a bet, folding is not weak - it's smart. Live to fight another hand.\"".into()
    };
    Some(s)
}

fn num_gt0(n: Num) -> bool {
    n.as_f64() > 0.0
}
fn num_eq0(n: Num) -> bool {
    n.as_f64() == 0.0
}

pub fn get_strategy_advice_v2(ctx: &Ctx) -> String {
    let Some(hero_hand) = ctx.hero_hand.as_ref().filter(|h| h.len() >= 2) else {
        return "Deal cards to receive strategic advice.".into();
    };
    let h = parse_hand(hero_hand);
    let hs = h.hand_str.clone();
    let street = ctx.street.clone().unwrap_or_else(|| "Preflop".into());
    let equity = ctx.equity.unwrap_or(0.5);
    let pot = ctx.pot.unwrap_or(Num::I(0));
    let pot_odds = ctx.pot_odds.unwrap_or(0.0);
    let to_call = ctx.to_call.unwrap_or(Num::I(0));
    let num_opps = ctx.num_opponents.unwrap_or(1);
    let empty: Vec<Opp> = vec![];
    let opponents = ctx.opponents.as_ref().unwrap_or(&empty);
    let board: Vec<String> = ctx.board.clone().unwrap_or_default();
    let texture = ctx.texture.as_ref();
    let hero_stack = ctx.hero_stack.unwrap_or(Num::I(200));
    let hero_position = ctx.hero_position.clone().unwrap_or_else(|| "MP".into());
    let hp = hero_position.as_str();

    let has_tight = opponents.iter().any(|o| o.style == "tight");
    let has_loose = opponents.iter().any(|o| o.style == "loose");
    let has_aggro = opponents.iter().any(|o| o.style == "aggressive");

    let mut lines: Vec<String> = vec![];
    let mut tier: i64 = 5;
    let mut hand_strength: i64 = 0;
    let mut tex_desc = "NEUTRAL".to_string();
    let tc = to_call.as_f64();

    if street == "Preflop" {
        let pos_name = match hp {
            "UTG" => "Under the Gun",
            "MP" => "Middle Position",
            "CO" => "Cutoff",
            "BTN" => "Button",
            "SB" => "Small Blind",
            "BB" => "Big Blind",
            other => other,
        };
        lines.push(format!("═══ PREFLOP: {hs} from {pos_name} ═══"));
        let (t, tier_name) = classify_hand_tier(h.is_pair, h.is_suited, h.high_val, h.low_val, h.gap, hp);
        tier = t;
        lines.push(format!("Hand Tier: {tier} - {tier_name}"));
        lines.push(String::new());
        lines.push(format!("▶ YOUR ACTION ({hp}):"));
        let set_mine = format!("• Set mining: Need 15:1 implied (~${} behind)", int_of(to_call.mul_int(15).as_f64()));
        let mut push = |s: &str| lines.push(s.to_string());
        if tier == 1 {
            push("• RAISE 3-4x BB");
            push("• vs 3-bet: 4-bet or call (never fold)");
            if num_opps > 2 {
                push("• vs multiple callers: Raise larger (4-5x)");
            }
            if h.is_pair && h.high_val <= 1 {
                push(&format!("• {hs}: Consider slow-play trap if maniac behind"));
            }
        } else if tier == 2 {
            match hp {
                "UTG" => {
                    push("• Raise 2.5-3x (only TT+, AK from here)");
                    push("• Be ready to fold to a 3-bet from tight players");
                }
                "MP" => {
                    push("• Raise 3x");
                    push("• Call a 3-bet if deep stacked");
                }
                "CO" | "BTN" => {
                    push("• Raise 3.5x to isolate");
                    push("• Can 3-bet light occasionally");
                }
                "SB" => {
                    push("• Raise 3x or complete and see flop");
                    push("• 3-bet vs late position steals");
                }
                _ => {
                    push("• Defend vs steals - 3-bet or call");
                    push("• Squeeze if multiple callers");
                }
            }
        } else if tier == 3 {
            match hp {
                "UTG" => push("• FOLD - too vulnerable from early position"),
                "MP" => {
                    push("• Raise if folded to, otherwise call/fold");
                    if h.is_pair {
                        push(&set_mine);
                    }
                }
                "CO" | "BTN" => {
                    push("• RAISE 3.5x to steal blinds");
                    push("• Can call a 3-bet with position");
                    if h.is_pair {
                        push(&set_mine);
                    }
                }
                "SB" => {
                    push("• Complete or fold (out of position)");
                    push("• 3-bet occasionally to mix it up");
                }
                _ => {
                    push("• Defend vs steals - good pot odds");
                    push("• Can 3-bet squeeze vs LP opens");
                }
            }
        } else if tier == 4 {
            match hp {
                "UTG" | "MP" => push("• FOLD - hand too weak for early position"),
                "CO" => {
                    push("• Open-raise ONLY if folded to you");
                    push("• Fold to any resistance");
                }
                "BTN" => {
                    push("• Raise to steal blinds if folded to");
                    push("• Can call small 3-bets with deep stacks");
                }
                "SB" => push("• Complete if cheap, otherwise fold"),
                _ => {
                    push("• Defend cheaply, fold to big raises");
                    if h.is_pair {
                        push("• Set mine only with good implied odds");
                    }
                }
            }
        } else if hp == "BB" && tc > 0.0 && pot.as_f64() > 0.0 {
            let pot_ratio = pot.as_f64() / tc;
            if pot_ratio >= 3.0 {
                push(&format!("• Getting {:.1}:1 - can call with any two", pot_ratio));
            } else {
                push("• FOLD - pot odds not good enough");
            }
        } else if hp == "BTN" {
            push("• Consider stealing if very weak blinds");
            push("• Otherwise FOLD");
        } else {
            push("• FOLD - hand not playable from this position");
        }

        lines.push(String::new());
        lines.push("▶ vs OPPONENT TYPES:".into());
        if has_tight {
            lines.push("• vs TIGHT: Their raise = premium. Fold marginals.".into());
        }
        if has_loose {
            lines.push("• vs LOOSE: Tighten up, value bet wider.".into());
        }
        if has_aggro {
            lines.push("• vs AGGRO: Trap with premiums. 3-bet polar.".into());
        }
        if tc > 0.0 {
            lines.push(String::new());
            lines.push("▶ FACING A RAISE:".into());
            if tier <= 2 {
                lines.push(format!("• Your {hs} can 3-bet for value"));
                lines.push(format!("• 3-bet size: {}-{} (3-4x their raise)", to_call.mul_int(3).py_str(), to_call.mul_int(4).py_str()));
            } else if tier == 3 && h.is_pair {
                let implied = hero_stack.as_f64() / tc;
                if implied >= 15.0 {
                    lines.push(format!("• CALL for set value (implied odds {:.0}:1)", implied));
                } else {
                    lines.push(format!("• FOLD - implied odds only {:.0}:1 (need 15:1)", implied));
                }
            } else {
                lines.push(format!("• FOLD - {hs} doesn't play well vs raises"));
            }
        }
    } else {
        let board_str = board.join(" ");
        lines.push(format!("═══ {}: {hs} on {board_str} ═══", street.to_uppercase()));
        let (made_hand, hstr) = analyze_made_hand(hero_hand, &board, Some(&street));
        hand_strength = hstr;
        lines.push(format!("Made Hand: {made_hand}"));
        tex_desc = match texture {
            Some(t) => t.texture.clone().unwrap_or_else(|| "NEUTRAL".into()),
            None => "NEUTRAL".into(),
        };
        lines.push(format!("Board Texture: {tex_desc}"));
        if let Some(t) = texture {
            if t.flush.as_deref() == Some("THREE-FLUSH") {
                lines.push("⚠ Flush draw possible".into());
            }
            if t.straight.as_deref() == Some("CONNECTED") {
                lines.push("⚠ Straight draws likely".into());
            }
        }
        lines.push(String::new());
        let wet = tex_desc == "WET" || tex_desc == "VERY WET";
        if hand_strength >= 4 {
            lines.push("▶ MONSTER HAND - BUILD THE POT".into());
            lines.push(format!("• Bet 60-75% pot (${})", int_of(pot.as_f64() * 0.66)));
            if wet {
                lines.push("• WET BOARD: Bet NOW - don't slow-play!".into());
                lines.push("• Charge draws - they have ~35% to hit".into());
            } else {
                lines.push("• DRY BOARD: Can slow-play for one street".into());
                lines.push("• Check-raise if opponent is aggressive".into());
            }
        } else if hand_strength == 3 {
            lines.push("▶ STRONG HAND - VALUE + PROTECTION".into());
            lines.push(format!("• Bet 50-66% pot (${})", int_of(pot.as_f64() * 0.55)));
            lines.push("• Don't slow-play - charge draws".into());
            if num_opps > 1 {
                lines.push(format!("• CAUTION: {num_opps} opponents - someone may have you beat"));
            }
            lines.push("• If raised big: Re-evaluate, may be beaten".into());
        } else if hand_strength == 2 {
            lines.push("▶ MEDIUM HAND - POT CONTROL".into());
            lines.push("• Small bet (33-50% pot) or check-call".into());
            lines.push("• Avoid bloating the pot".into());
            lines.push("• Fold to heavy aggression (2+ bets)".into());
            if has_aggro {
                lines.push("• vs AGGRO: Check-call, let them bluff".into());
            }
        } else if hand_strength == 1 {
            lines.push("▶ DRAWING HAND - ODDS CALCULATION".into());
            let outs = count_outs(hero_hand, &board);
            let win_pct;
            if street == "Flop" {
                win_pct = outs * 4;
                lines.push(format!("• {outs} outs × 4 = {win_pct}% to river"));
            } else {
                win_pct = outs * 2;
                lines.push(format!("• {outs} outs × 2 = {win_pct}% to river"));
            }
            if pot_odds > 0.0 {
                if win_pct as f64 / 100.0 > pot_odds {
                    lines.push(format!("• POT ODDS: {} - CALL (+EV)", pct0(pot_odds)));
                } else {
                    lines.push(format!("• POT ODDS: {} - need {win_pct}%", pct0(pot_odds)));
                    if ctx.implied_odds.unwrap_or(0.0) > 0.0 {
                        lines.push("• Consider implied odds if stacks deep".into());
                    } else {
                        lines.push("• FOLD unless good semi-bluff spot".into());
                    }
                }
            }
            lines.push("• SEMI-BLUFF: Bet if fold equity exists".into());
        } else {
            lines.push("▶ NO MADE HAND".into());
            if equity > 0.40 {
                lines.push("• Some equity - can semi-bluff".into());
                lines.push("• Bet 50-66% pot as bluff if checked to".into());
            } else {
                lines.push("• CHECK-FOLD without a story".into());
                lines.push("• Only bluff if board favors YOUR range".into());
            }
        }
        if tc > 0.0 {
            lines.push(String::new());
            lines.push(format!("▶ FACING BET: ${} to call", to_call.py_str()));
            lines.push(format!("  Pot odds: {} | Your equity: {}", pct0(pot_odds), pct0(equity)));
            if equity > pot_odds {
                lines.push("  ✓ PROFITABLE CALL (+EV)".into());
            } else {
                lines.push("  ✗ LOSING CALL - need bluffs or fold".into());
            }
        }
        if !opponents.is_empty() {
            lines.push(String::new());
            lines.push("▶ OPPONENT READS:".into());
            for opp in opponents.iter().take(2) {
                match opp.style.as_str() {
                    "tight" => lines.push(format!("• {} (TIGHT): Their bet = strength. Fold marginals.", opp.name)),
                    "loose" => lines.push(format!("• {} (LOOSE): Value bet relentlessly. No bluffs!", opp.name)),
                    "aggressive" => lines.push(format!("• {} (AGGRO): Check-call to trap. Let them bluff.", opp.name)),
                    "optimal" => lines.push(format!("• {} (GTO): Play balanced. Tough opponent.", opp.name)),
                    _ => {}
                }
            }
        }
        lines.push(String::new());
        if street == "Flop" {
            lines.push("▶ FLOP STRATEGY:".into());
            lines.push("• C-bet 50-66% pot if you were pre-flop raiser".into());
            lines.push("• C-bet success ~65% on dry boards".into());
            lines.push("• Check back weak hands for pot control".into());
        } else if street == "Turn" {
            lines.push("▶ TURN STRATEGY:".into());
            lines.push("• Double-barrel with strong hands (60-75% pot)".into());
            lines.push("• Turn brings draws closer - bet to deny odds".into());
            lines.push("• Give up weak bluffs that got called".into());
        } else if street == "River" {
            lines.push("▶ RIVER STRATEGY:".into());
            lines.push("• Value bet thin - worse hands may call".into());
            lines.push("• Bluff only with credible story".into());
            lines.push(format!("• Bluff needs {} folds to break even", pct0(pot_odds)));
        }
    }

    let tip = if street == "Preflop" {
        get_strategy_tip(&street, tier, None, equity, pot_odds, to_call, num_opps, hp)
    } else {
        get_strategy_tip(&street, hand_strength, Some(&tex_desc), equity, pot_odds, to_call, num_opps, hp)
    };
    if let Some(t) = tip {
        lines.push(String::new());
        lines.push("═══ ADVISOR'S TIP ═══".into());
        lines.push(t);
    }
    lines.join("\n")
}

pub fn build_pot_odds_header(ctx: &Ctx) -> String {
    let pot = or_num(ctx.pot, Num::I(0));
    let to_call = or_num(ctx.to_call, Num::I(0));
    let pot_odds = ctx.pot_odds.filter(|x| *x != 0.0).unwrap_or(0.0);
    let no_peek = ctx.no_peek_equity;
    let num_opps = ctx.num_opponents.filter(|x| *x != 0).unwrap_or(0);
    let street = ctx.street.clone().unwrap_or_else(|| "Preflop".into());
    let is_preflop = street == "Preflop";
    let bb_amount = or_num(ctx.bb_amount, Num::I(2)).as_f64();
    let current_bet_ctx = or_num(ctx.current_bet, Num::I(0)).as_f64();
    let tc = to_call.as_f64();
    let unraised_preflop = is_preflop && tc > 0.0 && current_bet_ctx <= bb_amount;
    let mut lines = vec!["═══ POT ODDS & EQUITY ═══".to_string()];
    if tc > 0.0 && ctx.sums {
        let after = match (pot, to_call) {
            (Num::I(p), Num::I(c)) => Num::I(p + c),
            _ => Num::F(pot.as_f64() + tc),
        };
        let sum = format!("${} to call -> ${} pot after you call", to_call.py_str(), after.py_str());
        if unraised_preflop {
            lines.push(format!(
                "Pot ${}  |  {sum}: would need {:.1}%  |  no real raise, so pot odds don't drive the decision",
                pot.py_str(),
                pot_odds * 100.0
            ));
        } else {
            lines.push(format!("Pot ${}  |  {sum}: need {:.1}% equity ({:.1}:1)", pot.py_str(), pot_odds * 100.0, pot.as_f64() / tc));
        }
    } else if tc > 0.0 {
        let ratio = pot.as_f64() / tc;
        if unraised_preflop {
            lines.push(format!(
                "Pot ${}  |  To call ${} (BB to enter)  |  no real raise — pot odds don't drive the decision",
                pot.py_str(),
                to_call.py_str()
            ));
        } else {
            lines.push(format!(
                "Pot ${}  |  To call ${}  |  Pot odds {:.1}:1 (need {:.1}% equity)",
                pot.py_str(),
                to_call.py_str(),
                ratio,
                pot_odds * 100.0
            ));
        }
    } else if pot.as_f64() > 0.0 {
        lines.push(format!("Pot ${}  |  No bet to call right now", pot.py_str()));
    } else {
        lines.push("No pot yet".into());
    }
    if let Some(np) = no_peek {
        let opp_label = format!("vs {num_opps} opp range{}", if num_opps != 1 { "s" } else { "" });
        let mut line = format!("Hand equity ({opp_label}, {street}): {:.1}%", np * 100.0);
        if unraised_preflop {
            line.push_str("   →   decide by HAND TIER + POSITION (no raise to fold to)");
        } else if tc > 0.0 {
            let margin = (np - pot_odds) * 100.0;
            if margin >= 0.0 {
                line.push_str(&format!("   →   +{:.1}% over pot odds (+EV call)", margin));
            } else {
                line.push_str(&format!("   →   {:.1}% under pot odds (-EV call)", margin));
            }
        }
        lines.push(line);
        lines.push("(No-peek: computed vs estimated ranges, never actual cards.)".into());
    }
    lines.join("\n")
}

pub fn card_tier(hand_key: &str) -> i64 {
    match hand_key {
        "AA" | "KK" | "QQ" | "JJ" | "AKs" | "AKo" | "AQs" => 1,
        "TT" | "99" | "AQo" | "AJs" | "KQs" | "AJo" | "KQo" => 2,
        "88" | "77" | "66" | "ATs" | "KJs" | "QJs" | "JTs" | "KTs" | "QTs" | "T9s" | "98s" | "87s" | "76s" | "ATo" | "KJo" | "QJo"
        | "JTo" => 3,
        "55" | "44" | "33" | "22" | "A9s" | "A8s" | "A7s" | "A6s" | "A5s" | "A4s" | "A3s" | "A2s" | "K9s" | "Q9s" | "J9s" | "T8s"
        | "97s" | "86s" | "75s" | "65s" | "54s" | "KTo" | "QTo" | "T9o" | "98o" => 4,
        _ => 6,
    }
}

fn card_nickname(hand_key: &str) -> &'static str {
    match hand_key {
        "AA" => "Pocket Rockets",
        "KK" => "Cowboys",
        "QQ" => "Ladies",
        "JJ" => "Fishhooks / Jacks",
        "TT" => "Dimes / TNT",
        "99" => "Nines",
        "88" => "Snowmen",
        "77" => "Hockey Sticks",
        "66" => "Sixty-six",
        "55" => "Speed Limit",
        "44" => "Sailboats",
        "33" => "Crabs",
        "22" => "Ducks / Deuces",
        "AKs" => "Big Slick (suited)",
        "AKo" => "Big Slick (offsuit)",
        "AQs" => "Big Chick / Little Slick (suited)",
        "AQo" => "Big Chick / Little Slick (offsuit)",
        "AJs" => "AJ (suited)",
        "AJo" => "AJ (offsuit)",
        "KQs" => "Royal Couple (suited)",
        "KQo" => "Royal Couple (offsuit)",
        "KJs" => "King-Jack (suited)",
        "KJo" => "King-Jack (offsuit)",
        "QJs" => "Queen-Jack (suited)",
        "JTs" => "Ten-Jack (suited)",
        "T9s" => "T-Niner (suited)",
        "98s" => "Nine-Eight (suited)",
        "76s" => "Trombones (suited)",
        "65s" => "Six-Five (suited)",
        "54s" => "Five-Four (suited)",
        "72o" => "The Hammer — worst hand in poker",
        "K9o" => "Canine",
        "Q3o" => "Queen-Three (offsuit)",
        "T2o" => "Ten-Deuce (offsuit)",
        "J5o" => "Jack-Five (offsuit)",
        _ => "",
    }
}

pub fn card_combo_description(hand_key: &str) -> String {
    if hand_key.is_empty() || hand_key == "??" {
        return String::new();
    }
    let order = RANKS;
    let r1 = ch(hand_key, 0);
    let (r2, suited, is_pair);
    if hand_key.chars().count() == 2 {
        r2 = r1;
        suited = false;
        is_pair = true;
    } else {
        r2 = ch(hand_key, 1);
        suited = hand_key.chars().last().unwrap().to_ascii_lowercase() == 's';
        is_pair = false;
    }
    let i1 = ridx(r1);
    let i2 = ridx(r2);
    let gap = (i1 - i2).abs();
    let high = i1.min(i2);
    let nickname = card_nickname(hand_key);
    let hint: &str = if is_pair {
        if high <= 1 {
            "premium — raise / 3-bet always. Don't go broke pre vs the 4th raise (AA only)."
        } else if high <= 3 {
            "premium pair — open / 3-bet always; fold to a tight player's 4-bet shove."
        } else if high <= 5 {
            "strong pair — open / 3-bet; set-mine if 4-bet. Need 8:1 implied (12% set flop)."
        } else if high <= 8 {
            "medium pair — raise if folded to, otherwise set-mine. Lose unimproved multi-way."
        } else {
            "small pair — call cheap for set value. Need 15:1 implied; fold to raises."
        }
    } else if r1 == 'A' || r2 == 'A' {
        let other = if r1 == 'A' { r2 } else { r1 };
        let other_i = ridx(other);
        if other == 'K' {
            "Big Slick — best unpaired. Raise / 3-bet any seat. Ace-high until it connects."
        } else if has("QJ", other) {
            if suited {
                "strong broadway (suited) — open / call 3-bets in position."
            } else {
                "broadway offsuit — open, fold to 3-bets from tight players. Watch for AK domination."
            }
        } else if other == 'T' {
            if suited {
                "suited Broadway — open / call in position."
            } else {
                "marginal ace — open late position only. Dominated by AJ/AQ/AK."
            }
        } else if suited && other_i >= 9 {
            "wheel ace suited — nut-flush + A-5 straight potential. Great 3-bet bluff hand."
        } else if suited {
            "suited ace — flush-only equity; call in position with implied odds."
        } else if other_i <= 6 {
            "trouble ace offsuit — open button only, fold to aggression."
        } else {
            "ace-rag offsuit — dominated by every better ace; fold."
        }
    } else if r1 == 'K' || r2 == 'K' {
        let other = if r1 == 'K' { r2 } else { r1 };
        let other_i = ridx(other);
        if other == 'Q' {
            if suited {
                "Royal draw (suited)."
            } else {
                "KQ offsuit — trap hand; often dominated by AK/AQ. Looks better than it plays."
            }
        } else if has("JT", other) {
            if suited {
                "suited broadway — raise in position; strong multi-way."
            } else {
                "broadway offsuit — raise in position only."
            }
        } else if suited && other_i <= 9 {
            "suited king — button / BB only. Flush potential, vulnerable kicker."
        } else {
            "king-rag — not profitable long-term. Fold."
        }
    } else if has("QJ", r1) && has("QJT9", r2) {
        if suited {
            "Broadway connector (suited) — open in position; flops well into straights / flushes."
        } else {
            "broadway offsuit — open in position. Often makes second-best top pair."
        }
    } else if suited && gap == 1 && high >= 4 {
        "suited connector — best multi-way speculator. Need 15-20x implied odds; deep stacks only."
    } else if suited && gap == 2 && high >= 4 {
        "suited one-gapper — speculative; late position with depth, otherwise fold."
    } else if suited && gap == 3 {
        "suited two-gapper — button / BB only. Marginal."
    } else if suited {
        "weak suited — defend BB cheaply, rarely open. Flush potential is the only redemption."
    } else if gap == 1 && high <= 4 {
        "connected offsuit — speculative; rarely open. Better hands offsuit lose more than they win."
    } else {
        "trash — fold."
    };
    let _ = order;
    if !nickname.is_empty() {
        format!("{nickname} — {hint}")
    } else {
        format!("{hand_key} — {hint}")
    }
}

pub fn card_open_size(position: &str, bb: f64) -> String {
    let m: f64 = match position {
        "UTG" | "EP" => 2.5,
        "MP" => 3.0,
        "CO" | "BTN" => 3.5,
        "SB" | "BB" => 3.0,
        _ => 3.0,
    };
    let mstr = if m == m.trunc() { format!("{}", m as i64) } else { format!("{m}") };
    format!("RAISE to {mstr}× BB  (${})", int_of(m * bb.max(1.0)))
}

pub struct SetupSource<'a> {
    pub history: Option<&'a [(String, History169)]>,
}

fn sums(h: &History169) -> (i64, i64, i64) {
    let mut t = (0, 0, 0);
    for (_, counts) in h.iter().map(|(k, v)| (k, v)) {
        for c in counts {
            t.0 += c.seen;
            t.1 += c.played;
            t.2 += c.raised;
        }
    }
    t
}

fn setup_answers(ctx: &Ctx, position: &str, src: &SetupSource) -> [String; 4] {
    let mut style_ans = "n/a yet (need a few hands of sample)".to_string();
    let mut image_ans = "no sample yet".to_string();
    let hero_name: String = {
        let list = match (&ctx.players, &ctx.opponents) {
            (Some(p), _) if !p.is_empty() => p.as_slice(),
            (_, Some(o)) => o.as_slice(),
            _ => &[],
        };
        list.iter().find(|p| p.style == "human").map(|p| p.name.clone()).unwrap_or_default()
    };
    if let Some(hist_all) = src.history {
        let (mut opp_v, mut opp_p, mut opp_n) = (0i64, 0i64, 0i64);
        for (nm, hist) in hist_all {
            if *nm == hero_name {
                continue;
            }
            let (seen, played, raised) = sums(hist);
            if seen >= 3 {
                opp_v += played;
                opp_p += raised;
                opp_n += seen;
            }
        }
        if opp_n >= 6 {
            let vpip = 100.0 * opp_v as f64 / opp_n as f64;
            let pfr = 100.0 * opp_p as f64 / opp_n as f64;
            let tag = if vpip < 20.0 {
                "TIGHT"
            } else if vpip < 35.0 {
                "NORMAL"
            } else {
                "LOOSE"
            };
            style_ans = format!("<b>{tag}</b>  ·  field VPIP {:.0}%, PFR {:.0}%  ·  n={opp_n}", vpip, pfr);
        }
        let empty: History169 = vec![];
        let hist = hist_all.iter().find(|(n, _)| *n == hero_name).map(|(_, h)| h).unwrap_or(&empty);
        let (seen, played, raised) = sums(hist);
        if seen >= 3 {
            let vpip = 100.0 * played as f64 / seen as f64;
            let pfr = 100.0 * raised as f64 / seen as f64;
            let (tag, tail) = if vpip < 20.0 {
                ("TIGHT image", "they fold to your bets, fold-equity is high")
            } else if vpip < 35.0 {
                ("balanced image", "standard respect — neither overly called nor folded to")
            } else {
                ("LOOSE image", "they call you down — value-bet thin, bluff less")
            };
            image_ans = format!("<b>{tag}</b>  ·  your VPIP {:.0}% / PFR {:.0}%  ·  {tail}", vpip, pfr);
        }
    }
    let ranges_ans = "see per-bot tabs — each opponent's estimated range narrows as the betting progresses".to_string();
    let position_ans = match position.to_uppercase().as_str() {
        "UTG" | "EP" => "<b style='color:#ff7777'>EARLY</b> — act first; play tight.",
        "MP" => "<b style='color:#ffd966'>MIDDLE</b> — neutral.",
        "CO" => "<b style='color:#88ff88'>LATE</b> — second-best seat; wide opens are profitable.",
        "BTN" => "<b style='color:#88ff88'>LATE</b> — best seat; widest open range.",
        "SB" | "BB" => "<b style='color:#ff7777'>BLIND</b> — out of position post-flop; -EV seat.",
        _ => "n/a",
    }
    .to_string();
    [style_ans, ranges_ans, image_ans, position_ans]
}

#[derive(Clone, Debug, Default)]
pub struct CardAdvice {
    pub tier: i64,
    pub position: String,
    pub stack_bb: f64,
    pub street: String,
    pub combo: String,
    pub setup: [String; 4],
    pub bet_raise: bool,
    pub check_fold: bool,
    pub action_line: String,
    pub why_line: String,
    pub watch: String,
    pub unraised: bool,
}

pub fn card_advice(ctx: &Ctx, hand_key: &str, bb_amount: f64, src: &SetupSource) -> CardAdvice {
    let position = ctx.hero_position.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "MP".into()).to_uppercase();
    let position = position.as_str();
    let street = ctx.street.clone().unwrap_or_else(|| "Preflop".into());
    let to_call = or_num(ctx.to_call, Num::I(0)).as_f64();
    let pot = or_num(ctx.pot, Num::I(0)).as_f64();
    let equity = ctx.equity.filter(|x| *x != 0.0).unwrap_or(0.0);
    let pot_odds = ctx.pot_odds.filter(|x| *x != 0.0).unwrap_or(0.0);
    let current_bet = or_num(ctx.current_bet, Num::I(0)).as_f64();
    let num_opps = ctx.num_opponents.filter(|x| *x != 0).unwrap_or(0);
    let tier = card_tier(hand_key);
    let hero_stack = or_num(ctx.hero_stack, Num::I(200)).as_f64();
    let stack_bb = if bb_amount != 0.0 { hero_stack / bb_amount } else { 50.0 };
    let unraised = street == "Preflop" && current_bet > 0.0 && current_bet <= bb_amount;

    let mut bet_raise = false;
    let mut check_fold = false;
    let mut action_line = String::new();
    let mut why_line = String::new();

    if street == "Preflop" {
        let n_raises = int_of((current_bet / bb_amount.max(1.0)) - 1.0).max(0);
        let first_in = to_call <= bb_amount && current_bet <= bb_amount;
        let facing_raise = current_bet > bb_amount;
        if stack_bb <= 15.0 {
            let empty: Vec<String> = vec![];
            let pct = hand_strength_percentile(ctx.hero_hand.as_ref().unwrap_or(&empty));
            let push_band = nash_push_pct(stack_bb);
            if pct >= (1.0 - push_band) {
                bet_raise = true;
                action_line = format!("PUSH ALL-IN  (game theory @ {:.0}bb: top {:.0}%)", stack_bb, push_band * 100.0);
                why_line = "Folding equity + ICM beats blinding out.".into();
            } else {
                check_fold = true;
                action_line = "FOLD  (outside the game-theory push range)".into();
                why_line = "Conserve chips for a better spot.".into();
            }
        } else if facing_raise && n_raises >= 3 {
            if tier == 1 && hand_key == "AA" {
                bet_raise = true;
                action_line = "SHOVE — call any all-in (AA)".into();
                why_line = "Only AA beats AA; get it all in.".into();
            } else {
                check_fold = true;
                action_line = "FOLD  (4th raise ≈ AA)".into();
                why_line = "Standard rule: the 4th raise means aces. Save chips for a clean spot.".into();
            }
        } else if facing_raise {
            let is_pocket_pair = hand_key.chars().count() == 2;
            let implied_ratio = if to_call > 0.0 { hero_stack / to_call.max(1.0) } else { 1e9 };
            if tier <= 2 {
                bet_raise = true;
                action_line = format!("3-BET  (tier {tier} hand vs raise)");
                why_line = "Re-raise to isolate / take the lead. Standard advice: 3x the previous bet.".into();
            } else if is_pocket_pair && implied_ratio >= 15.0 {
                action_line = format!("CALL — set mine ({:.0}:1)", implied_ratio);
                why_line = "Small pair + deep stacks: 12% to flop a set, big implied odds. Call cheap for set value; fold the flop without a set.".into();
            } else if tier == 3 && (position == "CO" || position == "BTN") {
                action_line = "CALL in position".into();
                why_line = "Set/draw equity + positional advantage.".into();
            } else {
                check_fold = true;
                let why_pair = if is_pocket_pair { format!(" (implied {:.0}:1 < 15:1)", implied_ratio) } else { String::new() };
                action_line = format!("FOLD  (tier {tier} vs raise){why_pair}");
                why_line = "Out of position / dominated; wait.".into();
            }
        } else if first_in {
            let is_steal_seat = position == "CO" || position == "BTN";
            if tier <= 3 {
                bet_raise = true;
                action_line = card_open_size(position, bb_amount);
                why_line = "First in → always raise (the 5 reasons: thin field, take lead, define ranges, conceal strength, win blinds).".into();
            } else if tier == 4 {
                if is_steal_seat {
                    bet_raise = true;
                    action_line = card_open_size(position, bb_amount);
                    why_line = "Tier 4 from LP — open for steal value; positional advantage post-flop.".into();
                } else {
                    check_fold = true;
                    action_line = "FOLD  (tier 4 — open only LP)".into();
                    why_line = "Avoid weak hands out of position.".into();
                }
            } else if tier == 5 {
                if is_steal_seat {
                    bet_raise = true;
                    action_line = format!("{} — steal", card_open_size(position, bb_amount));
                    why_line = "Standard advice: BTN / CO are 'kind of money' steal seats — open this even with a marginal hand.".into();
                } else {
                    check_fold = true;
                    action_line = "FOLD".into();
                    why_line = "No reason to play.".into();
                }
            } else if position == "BTN" {
                bet_raise = true;
                action_line = format!("{} — BTN steal", card_open_size(position, bb_amount));
                why_line = "BTN, folded around — even trash is +EV against just two blinds. Steal cheap, fold to any resistance.".into();
            } else if position == "CO" {
                action_line = "CALL — light CO limp".into();
                why_line = "Trash from CO: limp for cheap speculation, no commitment.".into();
            } else {
                check_fold = true;
                action_line = "FOLD  (trash from this seat)".into();
                why_line = "Wait for a real spot.".into();
            }
        } else if tier <= 3 {
            bet_raise = true;
            action_line = "RAISE limpers".into();
            why_line = "Standard advice: punish weak limps with a pot-sized squeeze in position.".into();
        } else {
            action_line = "CHECK".into();
            why_line = "Take the free flop with this trash.".into();
        }
    } else {
        let equity_pct = equity * 100.0;
        let pot_odds_pct = pot_odds * 100.0;
        if to_call <= 0.0 {
            if equity_pct >= 60.0 || (num_opps == 1 && equity_pct >= 50.0) {
                bet_raise = true;
                action_line = "BET 2/3 pot (value)".into();
                why_line = "Standard advice: big hand → big pot. Charge draws, extract value.".into();
            } else if equity_pct >= 35.0 && num_opps == 1 {
                bet_raise = true;
                action_line = "C-BET ½ pot".into();
                why_line = "Standard advice: continuation bet wins ~65% of the time HU when villain misses.".into();
            } else {
                action_line = "CHECK".into();
                why_line = "Pot control with a weak/marginal hand.".into();
            }
        } else if equity_pct >= 75.0 && pot >= bb_amount * 8.0 {
            bet_raise = true;
            action_line = "RAISE — get it in".into();
            why_line = "Top of the range; build the pot.".into();
        } else if equity_pct >= pot_odds_pct {
            if equity_pct >= 60.0 {
                bet_raise = true;
                action_line = "RAISE for value / protection".into();
                why_line = "Standard advice: big hand → big pot. Don't slow-play on draws.".into();
            } else {
                action_line = "CALL".into();
                why_line = if ctx.sums {
                    format!("Equity {:.0}% beats the {:.0}% needed (${:.0} to call -> ${:.0} pot after you call).", equity_pct, pot_odds_pct, to_call, pot + to_call)
                } else {
                    format!("Equity {:.0}% beats pot odds {:.0}%.", equity_pct, pot_odds_pct)
                };
            }
        } else {
            check_fold = true;
            action_line = "FOLD".into();
            why_line = if ctx.sums {
                format!("Equity {:.0}% is under the {:.0}% needed (${:.0} to call -> ${:.0} pot after you call); no implied path.", equity_pct, pot_odds_pct, to_call, pot + to_call)
            } else {
                format!("Equity {:.0}% < pot odds {:.0}%; no implied path.", equity_pct, pot_odds_pct)
            };
        }
    }

    if let Some(ev) = ctx.ev.as_ref() {
        let tier_pick = if bet_raise { Pick::Raise } else if check_fold { Pick::Fold } else { Pick::Passive };
        let best = pick_best(ev);
        let tier_pick = if tier_pick == Pick::Fold && ev.can_check { Pick::Passive } else { tier_pick };
        let set_mine = action_line.starts_with("CALL — set mine") && best == Pick::Fold;
        if set_mine {
            why_line = format!("{why_line}  <i>The Call button's figure ({}) counts none of the later winnings this rule is about.</i>", money(ev.call));
        } else if tier_pick != best || (ev.can_check && check_fold) {
            let tier_said = action_line.clone();
            let call_name = if ev.can_check { "Checking" } else { "Calling" };
            let passive = if ev.can_check { 0.0 } else { ev.call };
            let raise_s = ev.raise.map(money);
            let (line, why) = match best {
                Pick::Raise => {
                    let r = ev.raise.unwrap_or(0.0);
                    let alt = if ev.can_check { 0.0 } else { passive.max(0.0) };
                    let alt_name = if ev.can_check { "checking" } else if passive > 0.0 { "calling" } else { "folding" };
                    (
                        "RAISE".to_string(),
                        format!("Raising is worth ${:.1} more than {alt_name} here (raise EV {}, {} EV {}, fold $0.0).", r - alt, money(r), if ev.can_check { "check" } else { "call" }, money(passive)),
                    )
                }
                Pick::Passive => {
                    let rtxt = match &raise_s {
                        Some(r) => format!("raising {r}"),
                        None => "no raise possible".to_string(),
                    };
                    let more = ev.raise.map(|r| passive - r);
                    let why = if tier_pick == Pick::Raise {
                        format!("{call_name} is worth ${:.1} more than raising here ({} {}, {rtxt}).", more.unwrap_or(0.0).max(0.0), call_name.to_lowercase(), money(passive))
                    } else {
                        format!("{call_name} is worth {} ({rtxt}, folding $0.0).", money(passive))
                    };
                    (if ev.can_check { "CHECK".to_string() } else { "CALL".to_string() }, why)
                }
                Pick::Fold => {
                    let rtxt = match &raise_s {
                        Some(r) => format!("raising {r}, calling {}", money(ev.call)),
                        None => format!("calling {}", money(ev.call)),
                    };
                    let loss = ev.raise.unwrap_or(f64::MIN).max(ev.call);
                    ("FOLD".to_string(), format!("Folding ($0.0) is worth ${:.1} more than the best other action ({rtxt}).", (-loss).max(0.0)))
                }
            };
            action_line = line;
            why_line = format!("{why}  <i>The usual rule of thumb here says: {}.</i>", strip_tags(&tier_said));
            bet_raise = best == Pick::Raise;
            check_fold = best == Pick::Fold;
        }
    }

    let mut watch = String::new();
    let board = ctx.board.as_ref().filter(|b| !b.is_empty());
    if street == "Preflop" && current_bet > 3.0 * bb_amount && tier >= 3 {
        watch = "WATCH: big preflop pot ≈ they're not folding.".into();
    } else if street == "Flop" && board.is_some() {
        let b = board.unwrap();
        let first3: Vec<&String> = b.iter().take(3).collect();
        let ranks: Vec<char> = first3.iter().map(|c| ch(c, 0)).collect();
        if distinct(&ranks) < ranks.len() {
            watch = "WATCH: paired board — first to bet usually wins.".into();
        } else {
            let suits: Vec<char> = first3.iter().map(|c| ch(c, 1)).collect();
            if distinct(&suits) == 1 {
                watch = "WATCH: monotone flop — flush draws everywhere.".into();
            }
        }
    } else if stack_bb <= 20.0 && stack_bb > 15.0 && street == "Preflop" {
        watch = "WATCH: ~20 BB — push/fold soon.".into();
    }

    let setup = setup_answers(ctx, position, src);
    CardAdvice {
        tier,
        position: position.to_string(),
        stack_bb,
        street,
        combo: card_combo_description(hand_key),
        setup,
        bet_raise,
        check_fold,
        action_line,
        why_line,
        watch,
        unraised,
    }
}

pub fn build_card_advice(ctx: &Ctx, hand_key: &str, bb_amount: f64, src: &SetupSource) -> String {
    let a = card_advice(ctx, hand_key, bb_amount, src);
    let hand_str = hand_key;
    let CardAdvice { tier, position, stack_bb, street, setup, bet_raise, check_fold, action_line, why_line, watch, unraised, .. } = a;
    let position = position.as_str();
    let q1_tag = if bet_raise { "<span style='color:#88ff88'>YES</span>" } else { "<span style='color:#888'>no</span>" };
    let q2_tag = if check_fold { "<span style='color:#ff7777'>YES</span>" } else { "<span style='color:#888'>no</span>" };
    let action_color = if bet_raise {
        "#88ff88"
    } else if check_fold {
        "#ff7777"
    } else {
        "#ffd966"
    };
    let combo_desc = card_combo_description(hand_key);
    let q = "<span style='color:#9cd6ff'>";
    let e = "</span>";
    let mut lines = vec![
        format!("<b>Hand</b> [{hand_str}]  tier {tier}  ·  pos {position}  ·  {:.0}bb  ·  {street}", stack_bb),
        format!("<span style='color:#9cd6ff'>{combo_desc}</span>"),
        "<b>Standard script</b> — run through every turn:".to_string(),
        format!("{q}Q. How are my opponents playing?{e}  {}", setup[0]),
        format!("{q}Q. What hands are they likely to hold?{e}  {}", setup[1]),
        format!("{q}Q. What do they think I have?{e}  {}", setup[2]),
        format!("{q}Q. Am I in good position?{e}  {}", setup[3]),
        format!("<b>Q. Should I bet / raise?</b>  → {q1_tag}    <b>Q. Should I check / fold?</b>  → {q2_tag}"),
        format!("<b style='color:{action_color}'>ACTION:</b>  {action_line}"),
        format!("<b>WHY:</b>  {why_line}"),
    ];
    if !watch.is_empty() {
        lines.push(format!("<b style='color:#ffd966'>⚠ {watch}</b>"));
    }
    if unraised {
        lines.push("<span style='color:#888'><i>Unraised pot — decision is hand-tier × position, not pot odds.</i></span>".into());
    }
    lines.join("<br>")
}

#[derive(Clone, Debug, Default)]
pub struct TellState {
    pub decision_times: Option<Vec<f64>>,
    pub last_action: Option<String>,
    pub bet_sizes_bb: Option<Vec<f64>>,
    pub history: History169Entry,
    pub shown: Option<Vec<String>>,
}
pub type History169Entry = Vec<HandCounts>;

fn fsum(v: &[f64]) -> f64 {
    let n: Vec<Num> = v.iter().map(|&x| Num::F(x)).collect();
    py_sum(&n)
}

fn pop_stddev(v: &[f64]) -> Option<f64> {
    let n = v.len();
    if n < 2 {
        return None;
    }
    let mean = fsum(v) / n as f64;
    let sq: Vec<f64> = v.iter().map(|x| c_pow(x - mean, 2.0)).collect();
    Some((fsum(&sq) / n as f64).sqrt())
}

pub fn tells_for(st: &TellState) -> String {
    let mut parts: Vec<String> = vec![];
    if let Some(dts) = st.decision_times.as_ref().filter(|d| !d.is_empty()) {
        let last = *dts.last().unwrap();
        let sd = pop_stddev(dts);
        let (median, err_tag);
        if dts.len() >= 3 {
            let mut sorted = dts.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            median = sorted[sorted.len() / 2];
            err_tag = match sd {
                Some(s) => format!("±{:.1}s", s),
                None => "(?)".into(),
            };
        } else {
            median = last;
            err_tag = "(?)".into();
        }
        if last >= 6.0f64.max(1.5 * median) {
            parts.push(format!("TANK {:.1}s {err_tag}", last));
        } else if last <= 1.2f64.min(0.5 * median.max(0.5)) {
            parts.push(format!("snap {:.1}s {err_tag}", last));
        } else {
            parts.push(format!("{:.1}s {err_tag}", last));
        }
    }
    let verb = st.last_action.as_deref().filter(|v| !v.is_empty());
    if let Some(v) = verb {
        parts.push(v.to_string());
    }
    let bets = st.bet_sizes_bb.as_ref().filter(|b| !b.is_empty());
    if let Some(bets) = bets {
        if verb == Some("raise") || verb == Some("bet") {
            let last_bb = *bets.last().unwrap();
            let n_bets = bets.len();
            let sd_b = pop_stddev(bets);
            let err_b = match sd_b {
                Some(s) if n_bets >= 3 => format!("±{:.1}BB", s),
                _ => "(?)".into(),
            };
            if last_bb >= 6.0 {
                parts.push(format!("big {:.0}BB {err_b}", last_bb));
            } else if last_bb >= 3.5 {
                parts.push(format!("std {:.0}BB {err_b}", last_bb));
            } else if 0.0 < last_bb && last_bb < 2.2 {
                parts.push(format!("min {:.1}BB {err_b}", last_bb));
            } else {
                parts.push(format!("{:.1}BB {err_b}", last_bb));
            }
        }
        if bets.len() >= 3 {
            let avg = fsum(bets) / bets.len() as f64;
            let sd_avg = pop_stddev(bets);
            let err_a = match sd_avg {
                Some(s) => format!("±{:.1}", s),
                None => "(?)".into(),
            };
            parts.push(format!("avg {:.1}BB {err_a} (n={})", avg, bets.len()));
        }
    }
    let (seen, played, raised) = {
        let mut t = (0i64, 0i64, 0i64);
        for c in &st.history {
            t.0 += c.seen;
            t.1 += c.played;
            t.2 += c.raised;
        }
        t
    };
    if seen >= 2 {
        let vpip = played as f64 / seen as f64;
        let pfr = raised as f64 / seen as f64;
        let err_vpip = (vpip * (1.0 - vpip) / seen as f64).sqrt();
        let err_pfr = (pfr * (1.0 - pfr) / seen as f64).sqrt();
        let unc = if seen < 5 { "(?)" } else { "" };
        let s = format!(
            "VPIP {:.0}±{:.0}% / PFR {:.0}±{:.0}% (n={seen}) {unc}",
            vpip * 100.0,
            err_vpip * 100.0,
            pfr * 100.0,
            err_pfr * 100.0
        );
        parts.push(s.trim_end().to_string());
    } else if seen == 0 {
        parts.push("VPIP n=0 (?)".into());
    }
    if let Some(shown) = st.shown.as_ref().filter(|s| !s.is_empty()) {
        let mut seen_keys: Vec<&String> = vec![];
        for k in shown.iter().rev() {
            if !seen_keys.contains(&k) {
                seen_keys.push(k);
            }
            if seen_keys.len() >= 4 {
                break;
            }
        }
        let extra = shown.len().saturating_sub(seen_keys.len());
        let tail = if extra == 0 { String::new() } else { format!(" +{extra}") };
        let keys: Vec<&str> = seen_keys.iter().map(|s| s.as_str()).collect();
        parts.push(format!("shown: {}{tail}", keys.join(", ")));
    }
    if parts.is_empty() {
        "— no data yet (?)".into()
    } else {
        parts.join(" · ")
    }
}

pub const THIN: f64 = 0.05;

pub fn verdict(equity: f64, pot_odds: f64) -> (&'static str, String, &'static str) {
    if pot_odds <= 0.0 {
        return ("✓", "nothing to call: check is free".into(), "good");
    }
    let edge = equity - pot_odds;
    if edge >= THIN {
        return ("▲", format!("ahead by {:.0} pts", edge * 100.0), "good");
    }
    if edge > -THIN {
        return ("◆", format!("thin edge, {:+.0} pts", edge * 100.0), "thin");
    }
    ("▼", format!("behind by {:.0} pts", -edge * 100.0), "bad")
}

#[derive(Clone, Debug)]
pub struct StatRow {
    pub god_equity: Option<f64>,
    pub equity: Option<f64>,
    pub pot_odds: f64,
    pub is_active: bool,
    pub is_hero: bool,
}

pub fn action_title(rows: &[StatRow], god_mode: bool, tells_mode: bool) -> String {
    let Some(hero) = rows.iter().find(|r| r.is_hero && r.is_active) else {
        return "You are out of this hand: watch how the others play the price".into();
    };
    let eq = if god_mode && hero.god_equity.is_some() { hero.god_equity } else { hero.equity };
    let po = hero.pot_odds;
    if tells_mode || eq.is_none() {
        return if po > 0.0 {
            format!("Calling costs {} of the pot you would win: you need that much equity", pct0(po))
        } else {
            "No bet to call: checking is free".into()
        };
    }
    let eq = eq.unwrap();
    let (_, _, kind) = verdict(eq, po);
    if po <= 0.0 {
        return format!("No bet to call: checking is free ({} equity)", pct0(eq));
    }
    let act = match kind {
        "good" => "calling pays",
        "thin" => "close call",
        _ => "folding saves chips",
    };
    let edge = (eq - po) * 100.0;
    let wh = if kind == "good" {
        format!("ahead of the price by {:.0} pts", edge)
    } else if kind == "bad" {
        format!("behind the price by {:.0} pts", -edge)
    } else {
        format!("a thin edge ({:+.0} pts)", edge)
    };
    format!("You: {} equity against a {} price, {wh}: {act}", pct0(eq), pct0(po))
}
