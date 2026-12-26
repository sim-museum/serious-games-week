// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::advisor_label::advisor_label_set_text;
use crate::advisor::{build_card_advice, AdviceEv, build_pot_odds_header, Ctx, HandCounts, History169, Opp, SetupSource, StyleHistory, Texture};
use crate::cards::{evaluate, handtype, Card, Deck};
use crate::equity::{calc_equity_hidden, calc_equity_perfect};
use crate::hero_outs::{refresh_commit_panel, update_outs, OutsView};
use crate::logic::classify_board;
use crate::pystats::{c_pow, Num};
use crate::rng::PyRandom;
use std::collections::HashMap;

pub const STREETS: [&str; 4] = ["Preflop", "Flop", "Turn", "River"];
pub const RANKS13: [char; 13] = ['A', 'K', 'Q', 'J', 'T', '9', '8', '7', '6', '5', '4', '3', '2'];
pub const BLIND_LEVELS: [(i64, i64); 10] =
    [(1, 2), (2, 4), (3, 6), (5, 10), (10, 20), (15, 30), (25, 50), (50, 100), (75, 150), (100, 200)];
pub const STARTING_STACK: i64 = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Range {
    keys: Vec<String>,
    vals: Vec<f64>,
    idx: HashMap<String, usize>,
}

impl Range {
    pub fn new() -> Range {
        Range::default()
    }
    pub fn len(&self) -> usize {
        self.keys.len()
    }
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
    pub fn insert(&mut self, k: &str, v: f64) {
        if let Some(&i) = self.idx.get(k) {
            self.vals[i] = v;
        } else {
            self.idx.insert(k.to_string(), self.keys.len());
            self.keys.push(k.to_string());
            self.vals.push(v);
        }
    }
    pub fn get(&self, k: &str) -> Option<f64> {
        self.idx.get(k).map(|&i| self.vals[i])
    }
    pub fn contains(&self, k: &str) -> bool {
        self.idx.contains_key(k)
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> + '_ {
        self.keys.iter().map(|s| s.as_str()).zip(self.vals.iter().copied())
    }
    pub fn keys(&self) -> &[String] {
        &self.keys
    }
    pub fn set_at(&mut self, i: usize, v: f64) {
        self.vals[i] = v;
    }
    pub fn val_at(&self, i: usize) -> f64 {
        self.vals[i]
    }
}

pub fn py_title(s: &str) -> String {
    let mut out = String::new();
    let mut prev_alpha = false;
    for c in s.chars() {
        if c.is_alphabetic() {
            if prev_alpha {
                out.extend(c.to_lowercase());
            } else {
                out.extend(c.to_uppercase());
            }
            prev_alpha = true;
        } else {
            out.push(c);
            prev_alpha = false;
        }
    }
    out
}

pub fn html_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#x27;"),
            c => o.push(c),
        }
    }
    o
}

fn rank_value(r: char) -> i64 {
    "23456789TJQKA".find(r).map(|i| i as i64 + 2).unwrap_or(0)
}

fn rank13(r: char) -> Option<usize> {
    RANKS13.iter().position(|&x| x == r)
}

struct StyleRow {
    open: [&'static str; 3],
    call: [&'static str; 3],
    flop_continue: f64,
}

fn style_row(style: &str) -> StyleRow {
    match style {
        "tight" => StyleRow {
            open: [
                "AA, KK, QQ, JJ, TT, 99, 88, AKs, AQs, AJs, AKo, AQo",
                "AA, KK, QQ, JJ, TT, 99, AKs, AQs, AKo",
                "AA, KK, QQ, JJ, AKs, AKo",
            ],
            call: ["AA-66, AKs-A9s, KQs-KTs, AKo-ATo", "AA-77, AKs-ATs, KQs, AKo-AJo", "AA-99, AKs-AQs, AKo"],
            flop_continue: 0.6,
        },
        "aggressive" => StyleRow {
            open: [
                "AA-22, AKs-A2s, KQs-K5s, suited connectors, AKo-A5o, KQo-K9o",
                "AA-55, AKs-A7s, KQs-KTs, QJs-QTs, JTs, T9s, 98s, 87s, 76s, AKo-ATo, KQo-KJo",
                "AA-77, AKs-A9s, KQs-KJs, QJs, JTs, AKo-AJo, KQo",
            ],
            call: [
                "AA-22, AKs-A2s, any suited connector, AKo-A5o",
                "AA-22, AKs-A2s, suited connectors, AKo-ATo",
                "AA-44, AKs-A7s, KQs-KTs, suited connectors, AKo-AJo",
            ],
            flop_continue: 0.75,
        },
        "optimal" => StyleRow {
            open: [
                "AA-44, AKs-A7s, KQs-K9s, QJs-Q9s, JTs-J9s, T9s, 98s, 87s, AKo-A9o, KQo-KTo",
                "AA-66, AKs-A9s, KQs-KTs, QJs-QTs, JTs, T9s, AKo-AJo, KQo",
                "AA-88, AKs-ATs, KQs-KJs, QJs, AKo-AQo, KQo",
            ],
            call: [
                "AA-22, AKs-A5s, suited connectors, AKo-A9o",
                "AA-44, AKs-A8s, suited connectors, AKo-ATo",
                "AA-66, AKs-ATs, KQs, AKo-AJo",
            ],
            flop_continue: 0.65,
        },
        _ => StyleRow {
            open: [
                "AA-22, any suited, any broadway, any connector",
                "AA-22, AKs-A2s, KQs-K2s, QJs-Q8s, JTs-J8s, T9s-T8s, 98s-97s, 87s, 76s, AKo-A2o, KQo-K9o",
                "AA-22, AKs-A5s, KQs-K9s, QJs-Q9s, JTs-J9s, AKo-A8o, KQo-KTo",
            ],
            call: [
                "AA-22, any suited, any broadway, any connector",
                "AA-22, any suited, any broadway",
                "AA-22, AKs-A2s, KQs-K5s, any broadway",
            ],
            flop_continue: 0.8,
        },
    }
}

fn mode_slot(mode: &str) -> usize {
    match mode {
        "loose" => 0,
        "tight" => 2,
        _ => 1,
    }
}

fn three_bet(style: &str, mode: &str) -> &'static str {
    let rows: [&str; 3] = match style {
        "tight" => ["AA, KK, QQ, JJ, AKs, AKo", "AA, KK, QQ, AKs", "AA, KK"],
        "tom" => ["AA, KK, QQ, JJ, AKs, AKo, AQs", "AA, KK, QQ, AKs, AKo", "AA, KK, QQ, AKs"],
        "loose" => [
            "AA, KK, QQ, JJ, TT, AKs, AKo, AQs, AQo",
            "AA, KK, QQ, JJ, AKs, AKo, AQs",
            "AA, KK, QQ, JJ",
        ],
        "aggressive" => [
            "AA, KK, QQ, JJ, TT, AKs, AKo, AQs, AQo, AJs, KQs",
            "AA, KK, QQ, JJ, AKs, AKo, AQs, AQo",
            "AA, KK, QQ, JJ, AKs",
        ],
        _ => ["AA, KK, QQ, JJ, AKs, AKo, AQs", "AA, KK, QQ, AKs, AKo", "AA, KK, QQ"],
    };
    rows[mode_slot(mode)]
}

fn four_bet(style: &str) -> &'static str {
    match style {
        "tight" => "AA, KK",
        "tom" => "AA, KK, QQ, AKs",
        "loose" => "AA, KK, QQ, AKs",
        "aggressive" => "AA, KK, QQ, AKs, AKo",
        _ => "AA, KK, AKs",
    }
}

const FIVE_BET_PLUS: &str = "AA, KK";

pub fn parse_range_notation(notation: &str) -> Range {
    let mut rd = Range::new();
    let ranks = RANKS13;
    let rv = |c: char| rank13(c).map(|i| i as i64).unwrap_or(-1);
    let add_pair_range = |rd: &mut Range, high: char, low: char| {
        let (hi, lo) = (rv(high), rv(low));
        if hi >= 0 && lo >= 0 {
            for i in hi..=lo {
                let r = ranks[i as usize];
                rd.insert(&format!("{r}{r}"), 1.0);
            }
        }
    };
    let cleaned = notation.replace(' ', "");
    for raw in cleaned.split(',') {
        let part: String = py_strip(raw);
        if part.is_empty() {
            continue;
        }
        let p: Vec<char> = part.chars().collect();
        let lower = part.to_lowercase();
        if lower.contains("anysuited") {
            for i in 0..13 {
                for j in 0..13 {
                    if i < j {
                        rd.insert(&format!("{}{}s", ranks[i], ranks[j]), 0.7);
                    }
                }
            }
            continue;
        }
        if lower.contains("anybroadway") {
            let b = ['A', 'K', 'Q', 'J', 'T'];
            for i in 0..5 {
                for j in 0..5 {
                    if i < j {
                        rd.insert(&format!("{}{}s", b[i], b[j]), 0.8);
                        rd.insert(&format!("{}{}o", b[i], b[j]), 0.6);
                    } else if i == j {
                        rd.insert(&format!("{}{}", b[i], b[j]), 0.9);
                    }
                }
            }
            continue;
        }
        if lower.contains("suitedconnectors") {
            let conns = [('A', 'K'), ('K', 'Q'), ('Q', 'J'), ('J', 'T'), ('T', '9'), ('9', '8'), ('8', '7'), ('7', '6'), ('6', '5'), ('5', '4')];
            for (r1, r2) in conns {
                rd.insert(&format!("{r1}{r2}s"), 0.8);
            }
            continue;
        }
        if part.contains('-') && p.len() >= 5 && p[0] == p[1] {
            add_pair_range(&mut rd, p[0], p[3]);
            continue;
        }
        if p.len() == 2 && p[0] == p[1] && ranks.contains(&p[0]) {
            rd.insert(&part, 1.0);
            continue;
        }
        if part.contains('+') {
            let base: Vec<char> = part.replace('+', "").chars().collect();
            if base.len() == 3 && (base[2] == 's' || base[2] == 'o') {
                let (r1, r2, suit) = (base[0], base[1], base[2]);
                let (start, end) = (rv(r2), rv(r1));
                if start >= 0 && end >= 0 {
                    for i in (end + 1)..=start {
                        rd.insert(&format!("{}{}{}", r1, ranks[i as usize], if suit == 's' { 's' } else { 'o' }), 1.0);
                    }
                }
            } else if base.len() == 2 && base[0] == base[1] {
                add_pair_range(&mut rd, 'A', base[0]);
            }
            continue;
        }
        if part.contains('-') && p.len() >= 7 {
            let parts2: Vec<&str> = part.split('-').collect();
            if parts2.len() == 2 {
                let h1: Vec<char> = parts2[0].chars().collect();
                let h2: Vec<char> = parts2[1].chars().collect();
                if h1.len() == 3 && h2.len() == 3 && h1[0] == h2[0] {
                    let r1 = h1[0];
                    let (start, end) = (rv(h1[1]), rv(h2[1]));
                    let suit = h1[2];
                    if start >= 0 && end >= 0 {
                        for i in start..=end {
                            rd.insert(&format!("{}{}{}", r1, ranks[i as usize], suit), 1.0);
                        }
                    }
                }
            }
            continue;
        }
        if p.len() == 3 && (p[2] == 's' || p[2] == 'o') {
            rd.insert(&part, 1.0);
        } else if p.len() == 2 && ranks.contains(&p[0]) && ranks.contains(&p[1]) {
            if p[0] != p[1] {
                let (r1, r2) = if rv(p[0]) < rv(p[1]) { (p[0], p[1]) } else { (p[1], p[0]) };
                rd.insert(&format!("{r1}{r2}s"), 0.8);
                rd.insert(&format!("{r1}{r2}o"), 0.6);
            } else {
                rd.insert(&part, 1.0);
            }
        }
    }
    rd
}

pub fn py_strip(s: &str) -> String {
    s.trim_matches(py_isspace).to_string()
}
pub fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

pub fn expand_range_to_combos(range: &Range, threshold: f64) -> Vec<(Card, Card)> {
    let suits = ['s', 'h', 'd', 'c'];
    let mut combos = vec![];
    let cd = |r: char, s: char| Card::parse(&format!("{r}{s}")).unwrap();
    for (hand, weight) in range.iter() {
        if weight < threshold {
            continue;
        }
        let h: Vec<char> = hand.chars().collect();
        if h.len() == 2 {
            let r = h[0];
            for i in 0..4 {
                for j in (i + 1)..4 {
                    combos.push((cd(r, suits[i]), cd(r, suits[j])));
                }
            }
        } else if h.len() == 3 {
            let (r1, r2, suited) = (h[0], h[1], h[2]);
            if suited == 's' {
                for s in suits {
                    combos.push((cd(r1, s), cd(r2, s)));
                }
            } else {
                for s1 in suits {
                    for s2 in suits {
                        if s1 != s2 {
                            combos.push((cd(r1, s1), cd(r2, s2)));
                        }
                    }
                }
            }
        }
    }
    combos
}

fn hand_ranks(hand: &str) -> Option<(char, char, bool)> {
    let h: Vec<char> = hand.chars().collect();
    if h.len() < 2 {
        return None;
    }
    let (mut r1, mut r2) = (h[0], h[1]);
    let suited = h.len() >= 3 && h[2] == 's';
    if r1 == r2 {
        return Some((r1, r2, false));
    }
    if rank_value(r1) < rank_value(r2) {
        std::mem::swap(&mut r1, &mut r2);
    }
    Some((r1, r2, suited))
}

pub fn board_connection_score(hand: &str, board: &[String]) -> f64 {
    let Some((r1, r2, suited)) = hand_ranks(hand) else { return 0.0 };
    if board.is_empty() {
        return 0.0;
    }
    let (v1, v2) = (rank_value(r1), rank_value(r2));
    let mut board_ranks: Vec<i64> = vec![];
    let mut board_suits: Vec<Option<char>> = vec![];
    for c in board {
        let cs: Vec<char> = c.chars().collect();
        board_ranks.push(rank_value(cs[0]));
        board_suits.push(cs.get(1).copied());
    }
    board_ranks.retain(|&b| b > 0);
    if board_ranks.is_empty() {
        return 0.0;
    }
    let top_board = *board_ranks.iter().max().unwrap();
    if r1 == r2 {
        if board_ranks.contains(&v1) {
            return 1.0;
        }
        if v1 > top_board {
            return 1.0;
        }
        let overs = board_ranks.iter().filter(|&&b| b > v1).count();
        return if overs <= 1 { 0.55 } else { 0.35 };
    }
    let mut score = 0.10f64;
    if board_ranks.contains(&v1) && board_ranks.contains(&v2) {
        score = score.max(0.85);
    } else if v1 == top_board {
        score = score.max(if v2 >= 10 { 0.95 } else { 0.85 });
    } else if board_ranks.contains(&v1) {
        score = score.max(0.75);
    } else if board_ranks.contains(&v2) {
        score = score.max(0.55);
    }
    if v1 > top_board && v2 > top_board {
        score = score.max(0.30);
    }
    let mut all_ranks: Vec<i64> = board_ranks.clone();
    all_ranks.push(v1);
    all_ranks.push(v2);
    if all_ranks.contains(&14) {
        all_ranks.push(1);
    }
    for low in 1..=10i64 {
        let window: Vec<i64> = (low..low + 5).collect();
        let present: Vec<i64> = window.iter().copied().filter(|x| all_ranks.contains(x)).collect();
        let uses_hole = window.contains(&v1) || window.contains(&v2) || ((v1 == 14 || v2 == 14) && window.contains(&1));
        if !uses_hole {
            continue;
        }
        if present.len() >= 5 {
            score = score.max(0.95);
            break;
        }
        if present.len() == 4 {
            let missing = window.iter().copied().find(|x| !all_ranks.contains(x)).unwrap();
            if missing == low || missing == low + 4 {
                score = score.max(0.75);
            } else {
                score = score.max(0.55);
            }
        }
    }
    if suited {
        for s in board_suits.iter().flatten() {
            if board_suits.iter().filter(|x| **x == Some(*s)).count() >= 2 {
                score = score.max(0.75);
                break;
            }
        }
    }
    score.min(1.0)
}

#[derive(Clone, Debug, Default)]
pub struct ActionTags {
    pub raised: bool,
    pub raised_postflop: bool,
    pub bet_postflop: bool,
    pub called: bool,
    pub called_postflop: bool,
    pub three_bet: bool,
    pub four_bet: bool,
    pub five_bet_plus: bool,
}
impl ActionTags {
    fn is_empty(&self) -> bool {
        !(self.raised || self.raised_postflop || self.bet_postflop || self.called || self.called_postflop || self.three_bet || self.four_bet || self.five_bet_plus)
    }
}

pub struct RangeEstimate {
    pub range: Range,
    pub notation: String,
    pub explanation: String,
    pub board_hits: Range,
}

fn sorted_unique_first8(v: &[String]) -> (String, bool) {
    let mut u: Vec<&String> = v.iter().collect();
    u.sort();
    u.dedup();
    let more = u.len() > 8;
    let s = u.iter().take(8).map(|x| x.as_str()).collect::<Vec<_>>().join(", ");
    (s, more)
}

pub fn estimate_range(style_in: &str, mode: &str, street: &str, actions: &ActionTags, board: &[String], style_override: Option<&str>) -> RangeEstimate {
    let style = style_override.unwrap_or(style_in);
    let row = style_row(style);
    let slot = mode_slot(mode);
    let (base_notation, action_desc): (&str, &str) = if actions.five_bet_plus {
        (FIVE_BET_PLUS, "5-bet+ preflop (premium-only)")
    } else if actions.four_bet {
        (four_bet(style), "4-bet preflop")
    } else if actions.three_bet {
        (three_bet(style, mode), "3-bet preflop")
    } else if actions.raised {
        (row.open[slot], "opened/raised preflop")
    } else {
        (row.call[slot], "called preflop")
    };
    let mode_desc = match mode {
        "loose" => "(assuming weak)",
        "neutral" => "",
        "tight" => "(assuming strong)",
        _ => "",
    };
    let mut ex: Vec<String> = vec![
        format!("Player Style: {}", py_title(style)),
        format!("Range Mode: {} {}", py_title(mode), mode_desc),
        format!("Action: {action_desc}"),
        String::new(),
        "Preflop Range Estimate:".to_string(),
        format!("  {base_notation}"),
    ];
    let mut range_multiplier = 1.0f64;
    if street != "Preflop" {
        let flop_continue = row.flop_continue;
        if actions.bet_postflop || actions.raised_postflop {
            range_multiplier *= 0.5;
            ex.push(String::new());
            ex.push("Postflop betting narrows range significantly.".into());
            ex.push("Likely has: top pair+, draws, or bluffs".into());
        } else if actions.called_postflop {
            range_multiplier *= flop_continue;
            ex.push(String::new());
            ex.push("Called postflop - still wide but connected to board.".into());
        }
        if !board.is_empty() {
            let br: Vec<char> = board.iter().map(|c| c.chars().next().unwrap()).collect();
            let bs: Vec<char> = board.iter().map(|c| c.chars().nth(1).unwrap()).collect();
            if bs.iter().filter(|&&s| s == bs[0]).count() >= 3 {
                ex.push("Flush possible - could have suited hands.".into());
            }
            if br.iter().any(|r| "AKQJT".contains(*r)) {
                ex.push("Broadway on board - broadway hands more likely.".into());
            }
        }
    }
    let mut range = parse_range_notation(base_notation);
    if range_multiplier < 1.0 {
        for i in 0..range.len() {
            let v = range.val_at(i) * range_multiplier;
            range.set_at(i, v);
        }
    }
    let mut board_hits = Range::new();
    if street != "Preflop" && !board.is_empty() {
        let postflop_call = actions.called_postflop && !actions.raised_postflop && !actions.bet_postflop;
        for i in 0..range.len() {
            if range.val_at(i) <= 0.0 {
                continue;
            }
            let hand = range.keys()[i].clone();
            let hit = board_connection_score(&hand, board);
            board_hits.insert(&hand, hit);
            if postflop_call {
                let floor = 0.15f64;
                let bump = 1.0 + (hit - 0.5).max(0.0);
                let w = range.val_at(i);
                let nw = (w * floor.max(hit) * bump).max(0.0);
                range.set_at(i, nw.min(1.0));
            }
        }
        if postflop_call {
            let strong: Vec<String> = board_hits.iter().filter(|(h, s)| *s >= 0.85 && range.get(h).unwrap_or(0.0) > 0.2).map(|(h, _)| h.to_string()).collect();
            let draws: Vec<String> =
                board_hits.iter().filter(|(h, s)| (0.55..0.85).contains(s) && range.get(h).unwrap_or(0.0) > 0.2).map(|(h, _)| h.to_string()).collect();
            if !strong.is_empty() || !draws.is_empty() {
                ex.push(String::new());
                ex.push("Range narrowed by board connection — combos that hit the board are highlighted (yellow).".into());
            }
            if !strong.is_empty() {
                let (s, more) = sorted_unique_first8(&strong);
                ex.push(format!("Made hands likely: {}{}", s, if more { "…" } else { "" }));
            }
            if !draws.is_empty() {
                let (s, more) = sorted_unique_first8(&draws);
                ex.push(format!("Draws / second pair: {}{}", s, if more { "…" } else { "" }));
            }
        }
    }
    RangeEstimate { range, notation: base_notation.to_string(), explanation: ex.join("\n"), board_hits }
}

fn ch0(s: &str) -> char {
    s.chars().next().unwrap()
}
fn ch1(s: &str) -> char {
    s.chars().nth(1).unwrap()
}

pub fn calculate_scare_cards(hero_hand: &[String], board: &[String]) -> Vec<String> {
    if board.len() < 3 {
        return vec![];
    }
    let ranks = "AKQJT98765432";
    let board_ranks: Vec<char> = board.iter().map(|c| ch0(c)).collect();
    let board_suits: Vec<char> = board.iter().map(|c| ch1(c)).collect();
    let mut hero_ranks: Vec<char> = vec![];
    if hero_hand.len() >= 2 {
        hero_ranks = hero_hand[..2].iter().map(|c| ch0(c)).collect();
    }
    let mut scare: Vec<String> = vec![];
    let mut suit_counts: Vec<(char, usize)> = vec![];
    for &s in &board_suits {
        if let Some(e) = suit_counts.iter_mut().find(|(k, _)| *k == s) {
            e.1 += 1;
        } else {
            suit_counts.push((s, 1));
        }
    }
    for &(suit, count) in &suit_counts {
        if count >= 3 {
            let name = match suit {
                'h' => '♥',
                's' => '♠',
                'd' => '♦',
                'c' => '♣',
                o => o,
            };
            scare.push(format!("Any {name} (flush)"));
            break;
        }
    }
    let mut board_vals: Vec<i64> = board_ranks.iter().map(|&r| ranks.find(r).unwrap() as i64).collect();
    board_vals.sort();
    for i in 0..13i64 {
        let mut test = board_vals.clone();
        test.push(i);
        test.sort();
        if test.len() >= 5 {
            for j in 0..(test.len() - 4) {
                if test[j + 4] - test[j] == 4 {
                    let card_rank = ranks.chars().nth(i as usize).unwrap();
                    if !board_ranks.contains(&card_rank) && !hero_ranks.contains(&card_rank) {
                        scare.push(format!("{card_rank} (straight)"));
                    }
                    break;
                }
            }
        }
    }
    for &r in &board_ranks {
        if board_ranks.iter().filter(|&&x| x == r).count() == 1 && !hero_ranks.contains(&r) {
            scare.push(format!("{r} (pairs board)"));
        }
    }
    for r in ['A', 'K', 'Q'] {
        if board_ranks.contains(&r) || hero_ranks.contains(&r) {
            continue;
        }
        scare.push(format!("{r} (hits broadways)"));
    }
    let mut seen: Vec<String> = vec![];
    let mut unique = vec![];
    for sc in scare {
        if !seen.contains(&sc) {
            seen.push(sc.clone());
            unique.push(sc);
        }
    }
    unique.truncate(6);
    unique
}

pub fn calculate_outs(hero_hand: &[String], board: &[String]) -> (i64, String) {
    if hero_hand.is_empty() || board.len() < 3 {
        return (0, String::new());
    }
    let order = ["Straight Flush", "Quads", "Four of a Kind", "Full House", "Flush", "Straight", "Trips", "Three of a Kind", "Two Pair", "Pair", "High Card"];
    let idx = |name: &str| order.iter().position(|&o| o == name).unwrap_or(order.len());
    let hero_c: Vec<Card> = hero_hand[..2].iter().map(|c| Card::parse(c).unwrap()).collect();
    let board_c: Vec<Card> = board.iter().map(|c| Card::parse(c).unwrap()).collect();
    let mut base = hero_c.clone();
    base.extend(&board_c);
    let cur_rank = evaluate(&base);
    let cur_class = handtype(cur_rank);
    let cur_idx = idx(cur_class);
    let pair_idx = idx("Pair");
    let high_card_idx = idx("High Card");
    let mut used: Vec<String> = hero_hand[..2].to_vec();
    used.extend(board.iter().cloned());
    let hero_ranks: Vec<char> = hero_hand[..2].iter().map(|c| ch0(c)).collect();
    let board_rank_set: Vec<char> = board.iter().map(|c| ch0(c)).collect();
    let rank_order = "AKQJT98765432";
    let board_high_idx = board_rank_set.iter().filter_map(|&r| rank_order.find(r)).min().unwrap_or(0);
    const PAIR_FAMILY: [&str; 7] = ["Pair", "Two Pair", "Trips", "Three of a Kind", "Full House", "Quads", "Four of a Kind"];
    let mut count = 0i64;
    for r in rank_order.chars() {
        for s in ['s', 'h', 'd', 'c'] {
            let key = format!("{r}{s}");
            if used.contains(&key) {
                continue;
            }
            let mut v7 = base.clone();
            v7.push(Card::parse(&key).unwrap());
            let new_rank = evaluate(&v7);
            let new_class = handtype(new_rank);
            if board_rank_set.contains(&r) && !hero_ranks.contains(&r) && PAIR_FAMILY.contains(&new_class) {
                continue;
            }
            let new_idx = idx(new_class);
            if new_idx < cur_idx && new_idx < pair_idx {
                count += 1;
                continue;
            }
            if cur_idx == high_card_idx && new_idx == pair_idx && hero_ranks.contains(&r) && rank_order.find(r).unwrap() <= board_high_idx {
                count += 1;
                continue;
            }
            if hero_ranks.contains(&r) && new_idx == cur_idx && new_rank > cur_rank && new_idx <= pair_idx {
                count += 1;
            }
        }
    }
    let mut desc: Vec<&str> = vec![];
    let all_suits: Vec<char> = hero_hand[..2].iter().chain(board.iter()).map(|c| ch1(c)).collect();
    let all_ranks: Vec<char> = hero_hand[..2].iter().chain(board.iter()).map(|c| ch0(c)).collect();
    if all_suits.iter().any(|&s| all_suits.iter().filter(|&&x| x == s).count() == 4) {
        desc.push("Flush draw");
    }
    let mut all_vals: Vec<i64> = all_ranks.iter().map(|&r| rank_order.find(r).unwrap() as i64).collect();
    all_vals.sort();
    all_vals.dedup();
    let mut oesd = false;
    let mut gutshots = 0;
    let mut seen_windows: Vec<[i64; 4]> = vec![];
    if all_vals.len() >= 4 {
        for i in 0..(all_vals.len() - 3) {
            let w = [all_vals[i], all_vals[i + 1], all_vals[i + 2], all_vals[i + 3]];
            if seen_windows.contains(&w) {
                continue;
            }
            seen_windows.push(w);
            let spread = all_vals[i + 3] - all_vals[i];
            if spread == 3 {
                oesd = true;
            } else if spread == 4 {
                gutshots += 1;
            }
        }
    }
    if oesd {
        desc.push("OESD");
    } else if gutshots >= 2 {
        desc.push("Double gutshot");
    } else if gutshots == 1 {
        desc.push("Gutshot");
    }
    if cur_idx <= pair_idx && count > 0 && !(oesd || gutshots > 0) {
        desc.push("pair → 2-pair/trips");
    }
    let d = if desc.is_empty() { "No draws".to_string() } else { desc.join(" + ") };
    (count, d)
}

#[derive(Clone, Debug, Default)]
pub struct TextureInfo {
    pub flush: String,
    pub straight: String,
    pub paired: String,
    pub high: String,
    pub texture: String,
}

pub fn analyze_board_texture(board: &[String]) -> (String, Option<TextureInfo>) {
    if board.len() < 3 {
        return ("Preflop".into(), None);
    }
    let ranks = "AKQJT98765432";
    let br: Vec<char> = board.iter().map(|c| ch0(c)).collect();
    let bs: Vec<char> = board.iter().map(|c| ch1(c)).collect();
    let max_suit = bs.iter().map(|&s| bs.iter().filter(|&&x| x == s).count()).max().unwrap();
    let flush = if max_suit >= 4 {
        "FOUR-FLUSH"
    } else if max_suit == 3 {
        "THREE-FLUSH"
    } else {
        "RAINBOW"
    };
    let mut vals: Vec<i64> = br.iter().map(|&r| ranks.find(r).unwrap() as i64).collect();
    vals.sort();
    let spread = vals[vals.len() - 1] - vals[0];
    let straight = if spread <= 4 {
        "CONNECTED"
    } else if spread <= 6 {
        "SEMI-CONNECTED"
    } else {
        "DISCONNECTED"
    };
    let mut uniq = br.clone();
    uniq.sort();
    uniq.dedup();
    let paired = if uniq.len() < br.len() { "PAIRED" } else { "UNPAIRED" };
    let high_count = br.iter().filter(|r| "AKQJ".contains(**r)).count();
    let high = if high_count >= 2 {
        "BROADWAY"
    } else if high_count == 1 {
        "ONE-HIGH"
    } else {
        "LOW"
    };
    let mut wet = 0i64;
    if flush == "FOUR-FLUSH" || flush == "THREE-FLUSH" {
        wet += if flush == "FOUR-FLUSH" { 2 } else { 1 };
    }
    if straight == "CONNECTED" {
        wet += 2;
    } else if straight == "SEMI-CONNECTED" {
        wet += 1;
    }
    if paired == "PAIRED" {
        wet -= 1;
    }
    let texture = if wet >= 3 {
        "VERY WET"
    } else if wet >= 1 {
        "WET"
    } else if wet <= -1 {
        "DRY"
    } else {
        "NEUTRAL"
    };
    (
        texture.to_string(),
        Some(TextureInfo { flush: flush.into(), straight: straight.into(), paired: paired.into(), high: high.into(), texture: texture.into() }),
    )
}

pub fn classify_betting_spike(player_name: &str, history: &[String]) -> Option<&'static str> {
    if history.is_empty() {
        return None;
    }
    let mut cur = "Preflop";
    let mut per: [Vec<&str>; 4] = [vec![], vec![], vec![], vec![]];
    let si = |s: &str| STREETS.iter().position(|&x| x == s).unwrap();
    for line in history {
        if line.contains("--- Flop") {
            cur = "Flop";
            continue;
        }
        if line.contains("--- Turn") {
            cur = "Turn";
            continue;
        }
        if line.contains("--- River") {
            cur = "River";
            continue;
        }
        if !line.contains(player_name) {
            continue;
        }
        let low = line.to_lowercase();
        let k = si(cur);
        if low.contains("raise") {
            per[k].push("raise");
        } else if low.contains("bet") {
            per[k].push("bet");
        } else if low.contains("call") {
            per[k].push("call");
        } else if low.contains("check") {
            per[k].push("check");
        } else if low.contains("fold") {
            per[k].push("fold");
        }
    }
    let aggressive = |a: &Vec<&str>| a.iter().any(|x| *x == "bet" || *x == "raise");
    let (pre, flop, turn, river) = (&per[0], &per[1], &per[2], &per[3]);
    if aggressive(flop) && aggressive(turn) && aggressive(river) {
        return Some("three_street_barrel");
    }
    for seq in [flop, turn, river] {
        for i in 0..seq.len().saturating_sub(1) {
            if seq[i] == "check" && seq[i + 1] == "raise" {
                return Some("check_raise_flop");
            }
        }
    }
    if !aggressive(pre) && !aggressive(flop) && aggressive(turn) {
        return Some("delayed_turn_raise");
    }
    if !aggressive(pre) && !aggressive(flop) && !aggressive(turn) && aggressive(river) {
        return Some("delayed_river_raise");
    }
    None
}

fn guess_player_outs(board: &[String], pattern: &str) -> String {
    let suits: Vec<char> = board.iter().map(|c| ch1(c)).collect();
    let ranks: Vec<char> = board.iter().map(|c| ch0(c)).collect();
    let mut tags: Vec<String> = vec![];
    let mut order: Vec<char> = vec![];
    for &s in &suits {
        if !order.contains(&s) {
            order.push(s);
        }
    }
    for s in order {
        if suits.iter().filter(|&&x| x == s).count() >= 2 {
            tags.push(format!("flush draw on {s} (~9 outs if 4-flush)"));
            break;
        }
    }
    let order_s = "A23456789TJQK";
    let mut idx: Vec<i64> = ranks.iter().filter_map(|&r| order_s.find(r).map(|i| i as i64)).collect();
    idx.sort();
    idx.dedup();
    if idx.len() >= 3 {
        for i in 0..(idx.len() - 2) {
            if idx[i + 2] - idx[i] == 2 {
                tags.push("straight draws around connected board".into());
                break;
            }
        }
    }
    if ranks.iter().any(|&r| ranks.iter().filter(|&&x| x == r).count() >= 2) {
        tags.push("trips on paired board".into());
    }
    if tags.is_empty() && pattern.to_lowercase().starts_with("check-raised") {
        tags.push("set or two-pair (massive hand)".into());
    }
    tags.join("; ")
}

pub type StreetActions = Vec<(String, Vec<String>)>;

pub fn infer_player_read(player_name: &str, street_actions: &StreetActions, board: &[String], current_street: &str) -> String {
    if street_actions.is_empty() {
        return String::new();
    }
    let prefix = format!("{player_name}: ");
    let mut per: Vec<(String, Vec<char>)> = vec![];
    for (street_name, entries) in street_actions {
        let mut tagged: Vec<char> = vec![];
        for e in entries {
            let Some(tail) = e.strip_prefix(prefix.as_str()) else { continue };
            if tail.starts_with("Raises") || tail.starts_with("Bets") {
                tagged.push('r');
            } else if tail.starts_with("Calls") {
                tagged.push('c');
            } else if tail.starts_with("Checks") {
                tagged.push('k');
            } else if tail.starts_with("Folds") {
                tagged.push('f');
            } else {
                tagged.push('?');
            }
        }
        if !tagged.is_empty() {
            if let Some(e) = per.iter_mut().find(|(k, _)| k == street_name) {
                e.1 = tagged;
            } else {
                per.push((street_name.clone(), tagged));
            }
        }
    }
    if per.is_empty() {
        return String::new();
    }
    let get = |n: &str| -> Vec<char> { per.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).unwrap_or_default() };
    let (pre, flop, turn, river) = (get("Preflop"), get("Flop"), get("Turn"), get("River"));
    let last_verb = |s: &Vec<char>| s.last().copied();
    let any_r = |s: &Vec<char>| s.iter().any(|&c| c == 'r');
    let any_raise_pre = any_r(&pre);
    let bet_flop = any_r(&flop);
    let bet_turn = any_r(&turn);
    let bet_river = any_r(&river);
    let check_raise = |s: &Vec<char>| {
        let mut saw = false;
        for &a in s {
            if a == 'k' {
                saw = true;
            } else if a == 'r' && saw {
                return true;
            }
        }
        false
    };
    let (cr_flop, cr_turn) = (check_raise(&flop), check_raise(&turn));
    let passive_pre = !pre.is_empty() && !any_raise_pre;
    let mut fto: Vec<char> = flop.clone();
    fto.extend(&turn);
    fto.extend(&river);
    let first_nonempty = if !flop.is_empty() {
        &flop
    } else if !turn.is_empty() {
        &turn
    } else {
        &river
    };
    let (pattern, verdict): (&str, &str) = if bet_flop && bet_turn && bet_river {
        ("Three-street barrel", "Top pair-plus or air with strong story")
    } else if any_raise_pre && bet_flop && bet_turn {
        ("Raised PF, c-bet flop, fired turn", "Strong overpair / top pair-good kicker / set")
    } else if any_raise_pre && bet_flop && !bet_turn && !turn.is_empty() {
        ("Raised PF, c-bet flop, slowed on turn", "AK/AQ miss or weakening one-pair hand")
    } else if any_raise_pre && bet_flop && turn.is_empty() {
        ("Raised PF, c-bet flop", "Standard c-bet — could be anything strong")
    } else if cr_turn {
        ("Check-raised turn", "Big hand: set, two-pair, or made straight")
    } else if cr_flop {
        ("Check-raised flop", "Set, two-pair, or strong combo draw")
    } else if passive_pre && (!flop.is_empty() || !turn.is_empty() || !river.is_empty()) && !any_r(&fto) {
        ("Limped pre, called postflop", "Speculative hand that connected; weak pair / draw")
    } else if any_raise_pre && flop.is_empty() && turn.is_empty() {
        ("Raised preflop only", "Premium pair / big-ace if tight; wide if aggro")
    } else if last_verb(first_nonempty) == Some('f') {
        ("Folded after some action", "Couldn't continue — missed flop or gave up")
    } else if last_verb(first_nonempty) == Some('k') {
        ("Showing weakness with checks", "Marginal pair / busted draw")
    } else {
        return String::new();
    };
    let mut lines = vec![format!("BETTING PATTERN: {pattern}"), format!("LIKELY HOLDING:  {verdict}")];
    if (3..=4).contains(&board.len()) && current_street != "River" {
        let o = guess_player_outs(board, pattern);
        if !o.is_empty() {
            lines.push(format!("POSSIBLE OUTS:  {o}"));
        }
    }
    lines.join("\n")
}

pub fn suit_order_ambiguous(board: &[String]) -> bool {
    let suits: Vec<char> = board.iter().map(|c| ch1(c)).collect();
    let mut d = suits.clone();
    d.sort();
    d.dedup();
    d.iter().filter(|&&s| suits.iter().filter(|&&x| x == s).count() >= 2).count() >= 2
}

pub fn equity_vs_maps(hero: &[Card], maps: &[Range], board: &[Card], iterations: i64, rng: &mut PyRandom) -> f64 {
    if hero.is_empty() || maps.is_empty() {
        return 0.0;
    }
    let lists: Vec<Vec<((Card, Card), f64)>> = maps
        .iter()
        .map(|r| {
            let mut v = vec![];
            for (hand, w) in r.iter() {
                if w <= 0.0 {
                    continue;
                }
                let mut one = Range::new();
                one.insert(hand, 1.0);
                v.extend(expand_range_to_combos(&one, 0.0).into_iter().map(|c| (c, w)));
            }
            v
        })
        .collect();
    let mut known = [false; 52];
    for c in hero.iter().chain(board.iter()) {
        known[c.0 as usize] = true;
    }
    let (mut wins, mut ties, mut n) = (0.0f64, 0.0f64, 0i64);
    for _ in 0..iterations {
        let mut used = known;
        let mut opp: Vec<[Card; 2]> = vec![];
        let mut ok = true;
        for list in &lists {
            let avail: Vec<&((Card, Card), f64)> = list.iter().filter(|(c, _)| !used[c.0 .0 as usize] && !used[c.1 .0 as usize]).collect();
            let pick = if avail.is_empty() {
                let rest: Vec<u8> = (0..52u8).filter(|&i| !used[i as usize]).collect();
                if rest.len() < 2 {
                    ok = false;
                    break;
                }
                let a = rest[rng.randbelow(rest.len() as u64) as usize];
                let rest2: Vec<u8> = rest.into_iter().filter(|&x| x != a).collect();
                let b = rest2[rng.randbelow(rest2.len() as u64) as usize];
                (Card(a), Card(b))
            } else {
                let total: f64 = avail.iter().map(|(_, w)| w).sum();
                let mut x = rng.random() * total;
                let mut chosen = avail[avail.len() - 1].0;
                for (c, w) in &avail {
                    if x < *w {
                        chosen = *c;
                        break;
                    }
                    x -= w;
                }
                chosen
            };
            used[pick.0 .0 as usize] = true;
            used[pick.1 .0 as usize] = true;
            opp.push([pick.0, pick.1]);
        }
        if !ok {
            continue;
        }
        let mut deck = Deck { cards: (0..52).filter(|&i| !used[i as usize]).map(Card).collect() };
        deck.shuffle(rng);
        let mut full = board.to_vec();
        full.extend(deck.deal(5 - board.len()));
        let mut h = hero.to_vec();
        h.extend(&full);
        let me = evaluate(&h);
        let best = opp
            .iter()
            .map(|o| {
                let mut x = o.to_vec();
                x.extend(&full);
                evaluate(&x)
            })
            .max()
            .unwrap();
        n += 1;
        if me > best {
            wins += 1.0;
        } else if me == best {
            ties += 1.0;
        }
    }
    if n == 0 { 0.0 } else { (wins + ties / 2.0) / n as f64 }
}

pub fn map_top(r: &Range, k: usize) -> (Vec<String>, bool) {
    let top = r.iter().map(|(_, w)| w).fold(0.0f64, f64::max);
    if top <= 0.0 {
        return (vec![], false);
    }
    let mut v: Vec<(&str, f64)> = r.iter().filter(|(_, w)| *w >= 0.8 * top).collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let more = v.len() > k;
    (v.into_iter().take(k).map(|(h, _)| h.to_string()).collect(), more)
}

pub fn calculate_equity_vs_ranges(hero_hand: &[String], all_ranges: &[(String, Range)], board: &[String], iterations: Option<i64>, rng: &mut PyRandom) -> f64 {
    if hero_hand.is_empty() {
        return 0.0;
    }
    let iterations = iterations.unwrap_or(if board.is_empty() { 800 } else { 400 });
    let hero: Vec<Card> = hero_hand.iter().map(|c| Card::parse(c).unwrap()).collect();
    let board_c: Vec<Card> = board.iter().map(|c| Card::parse(c).unwrap()).collect();
    let mut all_combos: Vec<Vec<(Card, Card)>> = vec![];
    for (_, r) in all_ranges {
        let combos = expand_range_to_combos(r, 0.3);
        if !combos.is_empty() {
            all_combos.push(combos);
        }
    }
    if all_combos.is_empty() {
        let n = all_ranges.len().max(1);
        return calc_equity_hidden(&hero, &board_c, iterations, n, rng);
    }
    let mut known = [false; 52];
    for c in hero.iter().chain(board_c.iter()) {
        known[c.0 as usize] = true;
    }
    let (mut wins, mut ties, mut valid_sims) = (0i64, 0i64, 0i64);
    for _ in 0..iterations {
        let mut used = known;
        let mut opp: Vec<[Card; 2]> = vec![];
        let mut valid = true;
        for combos in &all_combos {
            let available: Vec<&(Card, Card)> = combos.iter().filter(|c| !used[c.0 .0 as usize] && !used[c.1 .0 as usize]).collect();
            if available.is_empty() {
                valid = false;
                break;
            }
            let combo = **rng.choice(&available);
            used[combo.0 .0 as usize] = true;
            used[combo.1 .0 as usize] = true;
            opp.push([combo.0, combo.1]);
        }
        if !valid {
            continue;
        }
        let mut deck = Deck { cards: (0..52).filter(|&i| !used[i as usize]).map(Card).collect() };
        deck.shuffle(rng);
        let needed = 5 - board_c.len();
        let full_board: Vec<Card> = if needed > 0 {
            if deck.cards.len() < needed {
                continue;
            }
            let mut fb = board_c.clone();
            fb.extend(deck.deal(needed));
            fb
        } else {
            board_c.clone()
        };
        let mut h = hero.clone();
        h.extend(&full_board);
        let hero_score = evaluate(&h);
        let best = opp
            .iter()
            .map(|o| {
                let mut v = o.to_vec();
                v.extend(&full_board);
                evaluate(&v)
            })
            .max()
            .unwrap();
        if hero_score > best {
            wins += 1;
        } else if hero_score == best {
            ties += 1;
        }
        valid_sims += 1;
    }
    if valid_sims == 0 {
        return 0.5;
    }
    (wins as f64 + ties as f64 * 0.5) / valid_sims as f64
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell169 {
    pub seen: i64,
    pub played: i64,
    pub raised: i64,
    pub called: i64,
    pub folded: i64,
    pub won: i64,
    pub lost: i64,
    pub net_cash: i64,
}

pub type PlayerHist = Vec<(String, Cell169)>;

#[derive(Clone, Debug, Default)]
pub struct Window169 {
    pub players: Vec<(String, PlayerHist)>,
    pub hand_pfr_seen: Vec<String>,
    pub hand_vpip_seen: Vec<String>,
}

impl Window169 {
    fn cell(&mut self, player: &str, hand_key: &str) -> &mut Cell169 {
        let pi = match self.players.iter().position(|(n, _)| n == player) {
            Some(i) => i,
            None => {
                self.players.push((player.to_string(), vec![]));
                self.players.len() - 1
            }
        };
        let bucket = &mut self.players[pi].1;
        let ci = match bucket.iter().position(|(k, _)| k == hand_key) {
            Some(i) => i,
            None => {
                bucket.push((hand_key.to_string(), Cell169::default()));
                bucket.len() - 1
            }
        };
        &mut bucket[ci].1
    }
    pub fn history_of(&self, player: &str) -> Option<&PlayerHist> {
        self.players.iter().find(|(n, _)| n == player).map(|(_, h)| h)
    }
    pub fn bump_seen(&mut self, player: &str, hand_key: &str) {
        self.cell(player, hand_key).seen += 1;
    }
    pub fn bump_action(&mut self, player: &str, hand_key: &str, action: char, street: &str) {
        if hand_key.is_empty() || hand_key == "??" {
            return;
        }
        let pfr_seen = self.hand_pfr_seen.iter().any(|n| n == player);
        let vpip_seen = self.hand_vpip_seen.iter().any(|n| n == player);
        let mut add_pfr = false;
        let mut add_vpip = false;
        {
            let cell = self.cell(player, hand_key);
            if street == "Preflop" {
                if action == 'r' && !pfr_seen {
                    cell.raised += 1;
                    add_pfr = true;
                    if !vpip_seen {
                        cell.played += 1;
                        add_vpip = true;
                    }
                } else if action == 'c' && !vpip_seen {
                    cell.called += 1;
                    cell.played += 1;
                    add_vpip = true;
                } else if action == 'f' && !vpip_seen {
                    cell.folded += 1;
                }
            }
        }
        if add_pfr {
            self.hand_pfr_seen.push(player.to_string());
        }
        if add_vpip {
            self.hand_vpip_seen.push(player.to_string());
        }
    }
    pub fn bump_outcome(&mut self, player: &str, hand_key: &str, net_cash: i64, won: bool) {
        if hand_key.is_empty() || hand_key == "??" {
            return;
        }
        let cell = self.cell(player, hand_key);
        cell.net_cash += net_cash;
        if won {
            cell.won += 1;
        } else if net_cash < 0 {
            cell.lost += 1;
        }
    }
}

pub fn hand_class(hand: &[String]) -> String {
    if hand.len() < 2 {
        return "??".into();
    }
    let (r1, r2) = (ch0(&hand[0]), ch0(&hand[1]));
    let (s1, s2) = (ch1(&hand[0]), ch1(&hand[1]));
    let order = "23456789TJQKA";
    let (a, b) = if order.find(r1).unwrap() >= order.find(r2).unwrap() { (r1, r2) } else { (r2, r1) };
    if r1 == r2 {
        return format!("{a}{a}");
    }
    format!("{a}{b}{}", if s1 == s2 { 's' } else { 'o' })
}

fn sums169(h: &PlayerHist) -> (i64, i64, i64) {
    (h.iter().map(|(_, c)| c.seen).sum(), h.iter().map(|(_, c)| c.played).sum(), h.iter().map(|(_, c)| c.raised).sum())
}

#[derive(Clone, Debug)]
pub struct PlayerIn {
    pub name: String,
    pub style: String,
    pub active: bool,
    pub stack: i64,
    pub total_invested: i64,
    pub hand: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct HubInfo {
    pub tilt_score: Option<i64>,
    pub stats: Option<HubStats>,
}
#[derive(Clone, Debug)]
pub struct HubStats {
    pub bankroll: f64,
    pub ror: Option<f64>,
    pub lifetime_hands: i64,
    pub ror_min_hands: i64,
}

#[derive(Clone, Debug, Default)]
pub struct WindowCtx {
    pub history: Window169,
    pub adapt: Vec<(String, AdaptStat)>,
    pub hub: Option<HubInfo>,
    pub hero_aggressive_acts: i64,
    pub hero_passive_acts: i64,
    pub hero_realized_sum: f64,
    pub hero_raw_equity_sum: f64,
    pub hero_equity_n: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdaptStat {
    pub hands: i64,
    pub aggr_hands: i64,
    pub shown_aggr: i64,
    pub shown_bluff: i64,
    pub shown_strong: i64,
}

impl WindowCtx {
    pub fn adapt_stat(&mut self, name: &str) -> &mut AdaptStat {
        let i = match self.adapt.iter().position(|(n, _)| n == name) {
            Some(i) => i,
            None => {
                self.adapt.push((name.to_string(), AdaptStat::default()));
                self.adapt.len() - 1
            }
        };
        &mut self.adapt[i].1
    }
}

pub fn showdown_is_weak(hole: &[Card], board: &[Card]) -> Option<bool> {
    if hole.len() < 2 || board.len() < 3 {
        return None;
    }
    let mut all: Vec<Card> = hole.to_vec();
    all.extend_from_slice(board);
    let ty = evaluate(&all) >> 24;
    let top = board.iter().map(|c| c.rank()).max().unwrap_or(0);
    Some(match ty {
        0 => true,
        1 => {
            let mut pair = 0u8;
            for r in 0..13u8 {
                if all.iter().filter(|c| c.rank() == r).count() == 2 {
                    pair = r;
                }
            }
            let in_hole = hole.iter().any(|c| c.rank() == pair);
            !(in_hole && pair >= top)
        }
        _ => false,
    })
}

pub fn adapt_widen(style: &str, st: Option<&AdaptStat>) -> (f64, String) {
    let base = match style {
        "tight" => 0.12,
        "optimal" => 0.20,
        "tom" => 0.25,
        "loose" => 0.22,
        "aggressive" => 0.40,
        _ => 0.20,
    };
    let empty = AdaptStat::default();
    let st = st.unwrap_or(&empty);
    if st.hands == 0 {
        return (1.0, "no earlier hands seen yet, so the usual read for this style".into());
    }
    let f = (st.aggr_hands as f64 + base * 5.0) / (st.hands as f64 + 5.0);
    let ratio = f / base;
    let mut bias = 1.0;
    if st.shown_aggr > 0 {
        let w = st.shown_aggr as f64 / (st.shown_aggr as f64 + 2.0);
        let share = st.shown_bluff as f64 / st.shown_aggr as f64;
        bias = 1.0 + w * (share - 0.35) * 2.5;
    }
    let widen = (ratio.powf(0.8) * bias).clamp(0.5, 3.0);
    let mut why = format!("seen betting or raising in {} of {} hands (usual for this style: about {:.0})", st.aggr_hands, st.hands, base * st.hands as f64);
    if st.shown_aggr > 0 {
        let times = |n: i64| if n == 1 { "once".to_string() } else { format!("{n} times") };
        why.push_str(&format!(
            "; showed a weak hand {} and a strong hand {} after betting",
            times(st.shown_bluff),
            times(st.shown_strong)
        ));
    }
    let verdict = if widen > 1.08 {
        "range widened"
    } else if widen < 0.92 {
        "range narrowed"
    } else {
        "range about as usual"
    };
    (widen, format!("{why} → {verdict}"))
}

pub struct UpdateIn<'a> {
    pub players: &'a [PlayerIn],
    pub street: &'a str,
    pub board: &'a [String],
    pub hero_hand: &'a [String],
    pub action_history: &'a [String],
    pub pot: Option<i64>,
    pub current_bet: i64,
    pub hero_bet: i64,
    pub hero_position: &'a str,
    pub bb_amount: i64,
    pub street_actions: Option<&'a StreetActions>,
    pub window: Option<&'a WindowCtx>,
}

#[derive(Clone, Debug)]
pub struct TabUpdate {
    pub name: String,
    pub range: Range,
    pub notation: String,
    pub explanation: String,
    pub board_hits: Range,
}

#[derive(Clone, Debug, Default)]
pub struct Dashboard {
    pub equity_pct: f64,
    pub pot_odds_pct: Option<f64>,
    pub implied_pct: Option<f64>,
    pub spr: Option<f64>,
    pub commit_pct: Option<f64>,
    pub outs: Option<i64>,
    pub stack_bb: Option<f64>,
    pub unraised_preflop: bool,
    pub reverse_implied_pct: Option<f64>,
    pub mdf_pct: Option<f64>,
    pub bluff_catch_pct: Option<f64>,
    pub range_adv_pct: Option<f64>,
    pub tilt_score: Option<i64>,
    pub hero_vpip_pct: Option<f64>,
    pub hero_pfr_pct: Option<f64>,
    pub hero_agf: Option<f64>,
    pub ror_pct: Option<f64>,
    pub ror_note: Option<String>,
    pub realized_ratio_pct: Option<f64>,
    pub m_ratio: Option<f64>,
    pub bankroll_buyins: Option<f64>,
    pub lifetime_hands: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct WsopState {
    pub equity: f64,
    pub pot: i64,
    pub to_call: i64,
    pub stack: i64,
    pub invested: i64,
    pub bb: i64,
}

#[derive(Clone, Debug, Default)]
pub struct TomOut {
    pub tabs: Vec<TabUpdate>,
    pub pot_label: String,
    pub pot_odds_label: String,
    pub implied_odds_label: String,
    pub outs_label: String,
    pub outs_style: &'static str,
    pub scare_cards_label: String,
    pub scare_style: &'static str,
    pub equity_label: String,
    pub equity_style: &'static str,
    pub board_texture_label: String,
    pub actions_label: String,
    pub advisor_advice: String,
    pub advisor_summary: String,
    pub decision_script: String,
    pub decision_odds: String,
    pub hero_made_label: Option<String>,
    pub hero_view: Option<OutsView>,
    pub dashboard: Option<Dashboard>,
    pub wsop: Option<WsopState>,
}

pub const STYLE_OUTS_HIT: &str = "color: #0f0; padding: 6px; background: #222; border: 2px solid #0a0;";
pub const STYLE_GREY6: &str = "color: #888; padding: 6px; background: #222; border: 2px solid #444;";
pub const STYLE_SCARE_HIT: &str = "color: #f80; padding: 6px; background: #222; border: 2px solid #a50;";
pub const STYLE_EQ_UNRAISED: &str = "color: #0af; padding: 8px; background: #222; border: 2px solid #444;";
pub const STYLE_EQ_GREEN: &str = "color: #0f0; padding: 8px; background: #222; border: 2px solid #0a0;";
pub const STYLE_EQ_RED: &str = "color: #f00; padding: 8px; background: #222; border: 2px solid #a00;";

#[derive(Clone, Debug)]
pub struct TomState {
    pub final_range_estimates: Vec<(String, Range)>,
    pub range_mode: String,
    pub use_visible_cards_only: bool,
    pub fiona_history: StyleHistory,
    pub hero_history: StyleHistory,
    pub last_hero_equity_vs_ranges: Option<f64>,
    pub hero_position: String,
    pub raise_level_fix: bool,
    pub adapt_fix: bool,
    pub pane_fix: bool,
    pub advice_ev_fix: bool,
    pub ev_scale: f64,
    pub hero_view: Option<OutsView>,
}

impl Default for TomState {
    fn default() -> Self {
        TomState {
            final_range_estimates: vec![],
            range_mode: "neutral".into(),
            use_visible_cards_only: true,
            fiona_history: StyleHistory::default(),
            hero_history: StyleHistory::default(),
            last_hero_equity_vs_ranges: None,
            hero_position: String::new(),
            raise_level_fix: true,
            adapt_fix: true,
            pane_fix: false,
            advice_ev_fix: false,
            ev_scale: 1.0,
            hero_view: None,
        }
    }
}

fn set_final(list: &mut Vec<(String, Range)>, name: &str, r: Range) {
    if let Some(e) = list.iter_mut().find(|(n, _)| n == name) {
        e.1 = r;
    } else {
        list.push((name.to_string(), r));
    }
}

fn is_real_action(line: &str) -> bool {
    let ll = line.to_lowercase();
    if ll.contains("posts") || ll.contains("---") {
        return false;
    }
    ["raises", "calls", "checks", "bets", "folds"].iter().any(|k| ll.contains(k))
}

fn update_hero_history(h: &mut StyleHistory, action: &str, street: &str) {
    h.hands += 1;
    let a = action.to_lowercase();
    if a.contains("raise") || a.contains("bet") {
        h.aggression.push(1);
        if street == "Preflop" {
            h.pfr += 1;
        }
    } else if a.contains("call") {
        h.aggression.push(0);
        if street == "Preflop" {
            h.vpip += 1;
        }
    }
}

impl TomState {
    pub fn get_range_multiplier(&self) -> f64 {
        match self.range_mode.as_str() {
            "loose" => 1.25,
            "tight" => 0.85,
            _ => 1.0,
        }
    }

    pub fn hand_actions_text(street_actions: Option<&StreetActions>) -> String {
        let mut parts: Vec<String> = vec![];
        for street in STREETS {
            let acts: &[String] = street_actions.and_then(|sa| sa.iter().find(|(k, _)| k == street)).map(|(_, v)| v.as_slice()).unwrap_or(&[]);
            if acts.is_empty() {
                continue;
            }
            parts.push(format!("<b style='color:#fc0'>{}</b>", html_escape(street)));
            parts.push(acts.iter().map(|a| format!("&nbsp;&nbsp;{}", html_escape(a))).collect::<Vec<_>>().join("<br>"));
        }
        if parts.is_empty() {
            "No actions yet this hand.".into()
        } else {
            parts.join("<br>")
        }
    }

    fn advice_evs(&self, players: &[PlayerIn], inp: &UpdateIn, pot: i64, equity: f64) -> Option<AdviceEv> {
        let hero = players.first()?;
        if hero.style != "human" {
            return None;
        }
        let spot = crate::logic::EvSpot {
            pot,
            current_bet: inp.current_bet,
            bet_in_round: inp.hero_bet,
            board_n: inp.board.len(),
            hero_stack: hero.stack,
            opp_stacks: players.iter().skip(1).filter(|p| p.active && p.stack > 0).map(|p| p.stack).collect(),
            bb: inp.bb_amount as f64,
        };
        let to_call = (inp.current_bet - inp.hero_bet).max(0);
        let amt = crate::logic::badge_raise_amount(inp.bb_amount as f64, pot as f64);
        let sc = self.ev_scale;
        Some(AdviceEv {
            can_check: to_call <= 0,
            call: crate::logic::spot_action_ev(&spot, 'c', 0.0, equity, sc),
            raise: if hero.stack > to_call && !spot.opp_stacks.is_empty() { Some(crate::logic::spot_action_ev(&spot, 'r', amt, equity, sc)) } else { None },
        })
    }

    pub fn update_analysis(&mut self, inp: &UpdateIn, rng: &mut PyRandom) -> TomOut {
        let mut out = TomOut::default();
        let players = inp.players;
        let board = inp.board;
        let street = inp.street;
        let history = inp.action_history;
        let hero_hand = inp.hero_hand;
        self.hero_position = inp.hero_position.to_string();
        let active_opponents: Vec<&PlayerIn> = players.iter().filter(|p| p.active && p.style != "human").collect();

        let (_texture, texture_info) = analyze_board_texture(board);
        let board_text = if board.len() >= 3 {
            let cls = classify_board(board);
            let main = cls.label.to_uppercase();
            let cbet = cls.cbet.clone();
            let details: Vec<String> = match &texture_info {
                Some(t) => vec![t.flush.clone(), t.straight.clone()].into_iter().filter(|d| !d.is_empty()).collect(),
                None => vec![],
            };
            let details = details.join(" | ");
            format!(
                "Board: {main}{}{}",
                if details.is_empty() { String::new() } else { format!("    [{details}]") },
                if cbet.is_empty() { String::new() } else { format!("    →  c-bet: {cbet}") }
            )
        } else {
            "Board: Preflop".to_string()
        };
        out.board_texture_label = board_text;

        {
            let mut dead: Vec<String> = vec![];
            let mut hero_player: Option<&PlayerIn> = None;
            for p in players {
                if p.style != "human" && p.active && p.hand.len() >= 2 && !(self.pane_fix && self.use_visible_cards_only) {
                    dead.extend(p.hand.iter().cloned());
                }
                if p.style == "human" {
                    hero_player = Some(p);
                }
            }
            let hero_stack_v = hero_player.map(|p| p.stack);
            let to_call_v = if inp.current_bet != 0 || inp.hero_bet != 0 { (inp.current_bet - inp.hero_bet).max(0) } else { 0 };
            let view = update_outs(hero_hand, board, &dead, inp.pot, Some(to_call_v), hero_stack_v, None);
            out.hero_made_label = Some(view.made_label.clone());
            self.hero_view = Some(view);
        }
        out.actions_label = Self::hand_actions_text(inp.street_actions);

        let range_mult = self.get_range_multiplier();
        let any_action_seen = history.iter().any(|a| is_real_action(a));
        let mut all_ranges: Vec<(String, Range)> = vec![];
        let set_all = |all: &mut Vec<(String, Range)>, name: &str, r: Range| {
            if let Some(e) = all.iter_mut().find(|(n, _)| n == name) {
                e.1 = r;
            } else {
                all.push((name.to_string(), r));
            }
        };

        for player in players {
            if player.style == "human" {
                continue;
            }
            for action in history {
                if action.contains("Fiona") {
                    self.fiona_history.update_fiona(action, street);
                }
                if action.contains("Hero") {
                    update_hero_history(&mut self.hero_history, action, street);
                }
            }
            let fix = self.raise_level_fix;
            let own_prefix = format!("{}:", player.name);
            let mine = |a: &str| if fix { a.starts_with(own_prefix.as_str()) } else { a.contains(player.name.as_str()) };
            let mut tags = ActionTags::default();
            let mut cur_street = "Preflop";
            let mut preflop_raise_count = 0i64;
            let mut my_first_raise_index = 0i64;
            let mut my_last_raise_index = 0i64;
            let mut my_called_level = 0i64;
            for action in history {
                if action.contains("--- Flop") {
                    cur_street = "Flop";
                    continue;
                }
                if action.contains("--- Turn") {
                    cur_street = "Turn";
                    continue;
                }
                if action.contains("--- River") {
                    cur_street = "River";
                    continue;
                }
                let is_pre = cur_street == "Preflop";
                let has_raise = action.contains("Raises") || action.contains("raises");
                if is_pre && has_raise {
                    preflop_raise_count += 1;
                    if mine(action) && my_first_raise_index == 0 {
                        my_first_raise_index = preflop_raise_count;
                    }
                    if mine(action) {
                        my_last_raise_index = preflop_raise_count;
                    }
                }
                if is_pre && !has_raise && my_last_raise_index > 0 && mine(action) && (action.contains("Calls") || action.contains("calls")) {
                    my_called_level = my_called_level.max(preflop_raise_count);
                }
                if mine(action) {
                    if has_raise {
                        if is_pre {
                            tags.raised = true;
                        } else {
                            tags.raised_postflop = true;
                        }
                    } else if action.contains("Bets") || action.contains("bets") {
                        tags.bet_postflop = true;
                    } else if action.contains("Calls") || action.contains("calls") {
                        if is_pre {
                            tags.called = true;
                        } else {
                            tags.called_postflop = true;
                        }
                    }
                }
            }
            let raise_index = if fix { my_last_raise_index.max(my_called_level) } else { my_first_raise_index };
            if raise_index == 2 {
                tags.three_bet = true;
            } else if raise_index == 3 {
                tags.four_bet = true;
            } else if raise_index >= 4 {
                tags.five_bet_plus = true;
            }
            if tags.is_empty() {
                tags.called = true;
            }
            let style_override: Option<&str> = if player.name == "Fluid Fiona" { self.fiona_history.adjusted_range() } else { None };
            let est = estimate_range(&player.style, &self.range_mode, street, &tags, board, style_override);
            let (mut range, notation, mut explanation, board_hits) = (est.range, est.notation, est.explanation, est.board_hits);

            if range_mult != 1.0 {
                for i in 0..range.len() {
                    let w = range.val_at(i);
                    if w > 0.0 {
                        let nw = w * range_mult;
                        range.set_at(i, 0.25f64.max(nw.min(1.0)));
                    }
                }
            }

            if let Some(win) = inp.window {
                if player.style != "human" {
                    let empty: PlayerHist = vec![];
                    let hist = win.history.history_of(&player.name).unwrap_or(&empty);
                    let (seen, played, raised) = sums169(hist);
                    if seen >= 6 {
                        let actual_vpip = played as f64 / seen as f64;
                        let nv = match player.style.as_str() {
                            "tight" => 0.15,
                            "optimal" => 0.22,
                            "aggressive" => 0.30,
                            "loose" => 0.45,
                            _ => 0.22,
                        };
                        let smoothed = (played as f64 + nv * 10.0) / (seen + 10) as f64;
                        let ratio = smoothed / nv;
                        if (ratio - 1.0).abs() >= 0.15 {
                            for i in 0..range.len() {
                                let w = range.val_at(i);
                                if w > 0.0 {
                                    range.set_at(i, 0.15f64.max((w * ratio).min(1.0)));
                                }
                            }
                            let actual_pfr = if seen != 0 { raised as f64 / seen as f64 } else { 0.0 };
                            explanation.push_str(&format!(
                                "\n\n[Session calibration: VPIP {:.0}% vs nominal {:.0}% · PFR {:.0}% · n={} → range scale ×{:.2}]",
                                actual_vpip * 100.0,
                                nv * 100.0,
                                actual_pfr * 100.0,
                                seen,
                                ratio
                            ));
                        }
                    }
                }
            }

            let mut adapt_line = String::new();
            let raises = history.iter().filter(|a| mine(a) && {
                let l = a.to_lowercase();
                l.contains("raises") || l.contains("bets")
            }).count() as i32;
            if raises > 0 {
                let tighten = match player.style.as_str() {
                    "tight" => 0.55,
                    "optimal" => 0.65,
                    "tom" => 0.7,
                    "loose" => 0.8,
                    "aggressive" => 0.85,
                    _ => 0.7,
                };
                let mut squeeze = 0.15f64.max(c_pow(tighten, raises as f64));
                let mut adapt_note = String::new();
                let mut widen_by = 1.0;
                if self.adapt_fix {
                    let st = inp.window.and_then(|w| w.adapt.iter().find(|(n, _)| *n == player.name)).map(|(_, s)| s);
                    let (widen, why) = adapt_widen(&player.style, st);
                    squeeze = 0.15f64.max(squeeze * widen);
                    widen_by = widen;
                    adapt_note = why;
                }
                const PREMIUM: [&str; 7] = ["AA", "KK", "QQ", "JJ", "AKs", "AKo", "AQs"];
                for i in 0..range.len() {
                    if range.val_at(i) <= 0.0 {
                        continue;
                    }
                    let v = range.val_at(i);
                    if PREMIUM.contains(&range.keys()[i].as_str()) {
                        range.set_at(i, (v * 1.05).min(1.0));
                    } else {
                        range.set_at(i, (v * squeeze).clamp(0.0, 1.0));
                    }
                }
                if self.adapt_fix && widen_by > 1.0 {
                    let frac = (widen_by - 1.0).min(1.0);
                    let wide = estimate_range("loose", &self.range_mode, street, &tags, board, None).range;
                    for (k, v) in wide.iter() {
                        if v <= 0.0 {
                            continue;
                        }
                        let target = (v * frac * 0.6).min(1.0);
                        if target > range.get(k).unwrap_or(0.0) {
                            range.insert(k, target);
                        }
                    }
                }
                if self.adapt_fix {
                    adapt_line = format!("READ: {adapt_note}. Bet or raised {raises}× this hand (range scale ×{squeeze:.2}).");
                } else {
                    explanation.push_str(&format!("\n\n[Aggression {raises}× → range tightened toward premium combos (squeeze={squeeze:.2})]"));
                }
            }

            if let Some(spike) = classify_betting_spike(&player.name, history) {
                let factor = match spike {
                    "delayed_turn_raise" => 0.35,
                    "delayed_river_raise" => 0.25,
                    "three_street_barrel" => 0.45,
                    "check_raise_flop" => 0.40,
                    _ => 0.6,
                };
                for i in 0..range.len() {
                    let w = range.val_at(i);
                    if w <= 0.0 {
                        continue;
                    }
                    let connection = board_hits.get(&range.keys()[i]).unwrap_or(0.0);
                    let new_w = w * factor + connection * 0.6;
                    range.set_at(i, new_w.min(1.0).max(0.0));
                }
                explanation.push_str(&format!("\n\n[Spike: {} → range shifted toward board-connected made hands (factor {:.2})]", spike.replace('_', " "), factor));
            }

            if !any_action_seen {
                let blank = Range::new();
                if player.active {
                    set_all(&mut all_ranges, &player.name, blank.clone());
                }
                set_final(&mut self.final_range_estimates, &player.name, blank.clone());
                out.tabs.push(TabUpdate {
                    name: player.name.clone(),
                    range: blank,
                    notation: "(awaiting action)".into(),
                    explanation: "Range will populate once betting begins.".into(),
                    board_hits: Range::new(),
                });
                continue;
            }
            let mut notation = notation;
            if player.active {
                set_all(&mut all_ranges, &player.name, range.clone());
            } else {
                if self.pane_fix {
                    explanation = explanation
                        .lines()
                        .map(|l| if l.starts_with("Action: ") { "Action: folded" } else { l })
                        .collect::<Vec<_>>()
                        .join("\n");
                }
                explanation = format!("[FOLDED]\n\n{explanation}");
                notation = format!("[FOLDED] {notation}");
            }
            set_final(&mut self.final_range_estimates, &player.name, range.clone());
            let empty_sa: StreetActions = vec![];
            let read = infer_player_read(&player.name, inp.street_actions.unwrap_or(&empty_sa), board, street);
            if !read.is_empty() {
                explanation = format!("{read}\n\n{explanation}");
            }
            if !adapt_line.is_empty() {
                explanation = format!("{adapt_line}\n\n{explanation}");
            }
            out.tabs.push(TabUpdate { name: player.name.clone(), range, notation, explanation, board_hits });
        }

        let pot: i64 = inp.pot.unwrap_or_else(|| players.iter().map(|p| p.total_invested).sum());
        let active_count = players.iter().filter(|p| p.active && p.style != "human").count() as i64;
        out.pot_label = format!("Pot: ${pot}");
        let to_call = (inp.current_bet - inp.hero_bet).max(0);
        let unraised_preflop = street == "Preflop" && inp.current_bet > 0 && inp.current_bet <= inp.bb_amount;
        let pot_odds: f64;
        if to_call > 0 && pot > 0 {
            pot_odds = to_call as f64 / (pot + to_call) as f64;
            let ratio = pot as f64 / to_call as f64;
            if self.pane_fix {
                out.pot_odds_label = format!(
                    "Pot odds: ${to_call} to call -> ${} pot after you call: need {:.1}%{}",
                    pot + to_call,
                    pot_odds * 100.0,
                    if unraised_preflop { " (unraised)" } else { "" }
                );
            } else if unraised_preflop {
                out.pot_odds_label = format!("Pot Odds: {:.1}% (unraised — not a fold signal)", pot_odds * 100.0);
            } else {
                out.pot_odds_label = format!("Pot Odds: {:.1}% ({:.1}:1)", pot_odds * 100.0, ratio);
            }
        } else {
            pot_odds = 0.0;
            out.pot_odds_label = "Pot Odds: --".into();
        }
        let opp_stacks: Vec<i64> = active_opponents.iter().map(|p| p.stack).filter(|&s| s > 0).collect();
        let avg_opp_stack = if opp_stacks.is_empty() { 0.0 } else { opp_stacks.iter().sum::<i64>() as f64 / opp_stacks.len() as f64 };
        let implied_odds: f64;
        if to_call > 0 && avg_opp_stack > 0.0 {
            implied_odds = to_call as f64 / (pot as f64 + to_call as f64 + avg_opp_stack * 0.5);
            out.implied_odds_label = if self.pane_fix {
                let later = (avg_opp_stack * 0.5).trunc() as i64;
                format!(
                    "Counting ${later} you might win later: need {:.1}% (${to_call} to call -> ${} pot)",
                    implied_odds * 100.0,
                    pot + to_call + later
                )
            } else {
                format!("Implied: {:.1}% (${} behind)", implied_odds * 100.0, avg_opp_stack.trunc() as i64)
            };
        } else {
            implied_odds = 0.0;
            out.implied_odds_label = "Implied: --".into();
        }

        if !hero_hand.is_empty() && board.len() >= 3 && street != "River" {
            let (outs, desc) = calculate_outs(hero_hand, board);
            if outs > 0 {
                let prob = if street == "Flop" { outs * 4 } else { outs * 2 };
                out.outs_label = format!("Outs: {outs} ({prob}% to hit) - {desc}");
                out.outs_style = STYLE_OUTS_HIT;
            } else {
                out.outs_label = "Outs: Made hand or no draws".into();
                out.outs_style = STYLE_GREY6;
            }
            let scare = calculate_scare_cards(hero_hand, board);
            if !scare.is_empty() {
                out.scare_cards_label = format!("Scare Cards: {}", scare.iter().take(5).cloned().collect::<Vec<_>>().join(", "));
                out.scare_style = STYLE_SCARE_HIT;
            } else {
                out.scare_cards_label = "Scare Cards: None identified".into();
                out.scare_style = STYLE_GREY6;
            }
        } else if street == "River" {
            out.outs_label = "Outs: N/A (River)".into();
            out.outs_style = STYLE_GREY6;
            out.scare_cards_label = "Final board - no more cards".into();
            out.scare_style = STYLE_GREY6;
        } else {
            out.outs_label = "Outs: --".into();
            out.outs_style = STYLE_GREY6;
            out.scare_cards_label = "Scare Cards: --".into();
            out.scare_style = STYLE_GREY6;
        }

        if !hero_hand.is_empty() {
            let (hero_equity, mode_s) = if self.use_visible_cards_only {
                (calculate_equity_vs_ranges(hero_hand, &all_ranges, board, None, rng), "vs Ranges")
            } else {
                let opp_hands: Vec<Vec<Card>> =
                    active_opponents.iter().filter(|p| !p.hand.is_empty()).map(|p| p.hand.iter().map(|c| Card::parse(c).unwrap()).collect()).collect();
                if !opp_hands.is_empty() {
                    let hero_c: Vec<Card> = hero_hand.iter().map(|c| Card::parse(c).unwrap()).collect();
                    let board_c: Vec<Card> = board.iter().map(|c| Card::parse(c).unwrap()).collect();
                    (calc_equity_perfect(&hero_c, &opp_hands, &board_c, 500, rng), "vs Actual")
                } else {
                    (calculate_equity_vs_ranges(hero_hand, &all_ranges, board, None, rng), "vs Ranges")
                }
            };
            out.equity_label = format!("Equity ({mode_s}): {:.1}%", hero_equity * 100.0);
            self.last_hero_equity_vs_ranges = Some(hero_equity);
            let hero_p = players.iter().find(|p| p.style == "human");
            if let Some(hp) = hero_p {
                out.wsop = Some(WsopState {
                    equity: hero_equity,
                    pot,
                    to_call: (inp.current_bet - inp.hero_bet).max(0),
                    stack: hp.stack,
                    invested: hp.total_invested,
                    bb: inp.bb_amount,
                });
            }
            {
                let commit = refresh_commit_panel(
                    Some(pot),
                    Some((inp.current_bet - inp.hero_bet).max(0)),
                    hero_p.map(|p| p.stack),
                    Some(hero_equity * 100.0),
                );
                if let Some(v) = self.hero_view.as_mut() {
                    v.commit = commit;
                }
            }
            out.equity_style = if unraised_preflop {
                STYLE_EQ_UNRAISED
            } else if pot_odds > 0.0 {
                if hero_equity > pot_odds {
                    STYLE_EQ_GREEN
                } else {
                    STYLE_EQ_RED
                }
            } else {
                STYLE_EQ_UNRAISED
            };
            let second_draw = calculate_equity_vs_ranges(hero_hand, &all_ranges, board, None, rng);
            let no_peek = if self.pane_fix && self.use_visible_cards_only { hero_equity } else { second_draw };

            let hero_stack_ctx = if players.is_empty() { STARTING_STACK } else { players[0].stack };
            let ctx = Ctx {
                hero_hand: Some(hero_hand.to_vec()),
                street: Some(street.to_string()),
                equity: Some(hero_equity),
                pot: Some(Num::I(pot)),
                pot_odds: Some(pot_odds),
                to_call: Some(Num::I(to_call)),
                num_opponents: Some(active_count),
                opponents: Some(active_opponents.iter().map(|p| Opp { name: p.name.clone(), style: p.style.clone() }).collect()),
                players: None,
                board: Some(board.to_vec()),
                texture: texture_info.as_ref().map(|t| Texture { texture: Some(t.texture.clone()), flush: Some(t.flush.clone()), straight: Some(t.straight.clone()) }),
                hero_stack: Some(Num::I(hero_stack_ctx)),
                hero_position: Some(self.hero_position.clone()),
                implied_odds: Some(implied_odds),
                current_bet: Some(Num::I(inp.current_bet)),
                bb_amount: Some(Num::I(inp.bb_amount)),
                no_peek_equity: Some(no_peek),
                sums: self.pane_fix,
                ev: if self.advice_ev_fix { self.advice_evs(players, inp, pot, hero_equity) } else { None },
            };
            let header = build_pot_odds_header(&ctx);
            let hand_key = if hero_hand.is_empty() { "??".to_string() } else { hand_class(hero_hand) };
            let hist_conv: Option<Vec<(String, History169)>> = inp.window.map(|w| {
                w.history
                    .players
                    .iter()
                    .map(|(n, h)| {
                        (
                            n.clone(),
                            h.iter()
                                .map(|(k, c)| (k.clone(), vec![HandCounts { seen: c.seen, played: c.played, raised: c.raised }]))
                                .collect::<History169>(),
                        )
                    })
                    .collect()
            });
            let src = SetupSource { history: hist_conv.as_deref() };
            let gordon = build_card_advice(&ctx, &hand_key, inp.bb_amount as f64, &src);
            {
                let bbf = inp.bb_amount.max(1) as f64;
                let opponents: Vec<crate::script::ScriptOpp> = active_opponents
                    .iter()
                    .map(|p| crate::script::ScriptOpp {
                        name: p.name.clone(),
                        style: p.style.clone(),
                        stack_bb: p.stack as f64 / bbf,
                        notation: out.tabs.iter().find(|t| t.name == p.name).map(|t| t.notation.clone()).unwrap_or_default(),
                    })
                    .collect();
                let si = crate::script::ScriptIn {
                    advice: crate::advisor::card_advice(&ctx, &hand_key, inp.bb_amount as f64, &src),
                    hand_key: hand_key.clone(),
                    hero_cards: hero_hand.to_vec(),
                    hero_name: players.iter().find(|p| p.style == "human").map(|p| p.name.clone()).unwrap_or_default(),
                    board: board.to_vec(),
                    opponents,
                    street_actions: inp.street_actions,
                    pot,
                    to_call,
                    bb: inp.bb_amount,
                    equity: hero_equity,
                    equity_basis: mode_s.to_string(),
                    pot_odds,
                    implied_odds,
                    texture: out.board_texture_label.clone(),
                    outs: out.outs_label.clone(),
                    made: out.hero_made_label.clone().unwrap_or_default(),
                    scare: out.scare_cards_label.clone(),
                };
                out.decision_script = crate::script::script_html(&crate::script::decision_script(&si), street);
            }
            let header_lines: Vec<String> = header.split('\n').map(html_escape).collect();
            let header_html = format!("<div style='color:#cccccc; font-family:monospace; font-size:18pt; text-align:justify;'>{}</div>", header_lines.join("<br>"));
            out.decision_odds = advisor_label_set_text(&header_html).0;
            let (a, sm) = advisor_label_set_text(&format!("{header_html}<br>{gordon}"));
            out.advisor_advice = a;
            out.advisor_summary = sm;

            let hero_stack_val = if players.is_empty() { STARTING_STACK } else { players[0].stack };
            let (spr_v, commit_v) = if to_call > 0 && hero_stack_val > 0 {
                let pot_after = pot + to_call;
                let stack_after = (hero_stack_val - to_call).max(0);
                (Some(if pot_after > 0 { stack_after as f64 / pot_after as f64 } else { 0.0 }), Some(100.0 * to_call as f64 / hero_stack_val as f64))
            } else {
                (if pot > 0 { Some(hero_stack_val as f64 / pot as f64) } else { None }, None)
            };
            let mut outs_v = None;
            if !board.is_empty() && (3..=4).contains(&board.len()) {
                outs_v = Some(calculate_outs(hero_hand, board).0);
            }
            let bb = inp.bb_amount;
            let stack_bb_v = if bb != 0 { Some(hero_stack_val as f64 / bb as f64) } else { None };
            let sb_v: f64 = BLIND_LEVELS.iter().find(|&&(_, b)| b == bb).map(|&(s, _)| s as f64).unwrap_or(if bb != 0 { bb as f64 / 2.0 } else { 0.0 });
            let m_ratio_v = if bb != 0 && hero_stack_val > 0 { Some(hero_stack_val as f64 / (sb_v + bb as f64)) } else { None };
            let mut ri_pct = None;
            if !board.is_empty() {
                let eq_now = hero_equity;
                if (0.35..=0.70).contains(&eq_now) {
                    let mut base = (1.0 - eq_now) * 35.0;
                    let ranks: Vec<char> = board.iter().map(|c| ch0(c)).collect();
                    let suits: Vec<char> = board.iter().map(|c| ch1(c)).collect();
                    let mut ur = ranks.clone();
                    ur.sort();
                    ur.dedup();
                    let mut us = suits.clone();
                    us.sort();
                    us.dedup();
                    let paired = ur.len() < ranks.len();
                    let mono = us.len() == 1;
                    let two_tone = us.len() == 2 && us.iter().map(|&s| suits.iter().filter(|&&x| x == s).count()).max().unwrap() >= 2;
                    base += if mono {
                        5.0
                    } else if two_tone {
                        3.0
                    } else if paired {
                        2.0
                    } else {
                        0.0
                    };
                    ri_pct = Some(30.0f64.min(base.max(0.0)));
                } else {
                    ri_pct = Some(0.0);
                }
            }
            let (mut mdf_pct, mut bluff_catch_pct) = (None, None);
            if to_call > 0 {
                let bet_size = to_call as f64;
                let pot_pre = (pot as f64 - bet_size).max(0.0);
                let denom = pot_pre + 2.0 * bet_size;
                if denom > 0.0 {
                    let mdf = 100.0 * (pot_pre + bet_size) / denom;
                    mdf_pct = Some(mdf);
                    bluff_catch_pct = Some(100.0 - mdf);
                }
            }
            let mut range_adv_pct = None;
            if board.len() >= 3 {
                let broadway = board[..3].iter().filter(|c| "AKQJT".contains(ch0(c))).count() as f64;
                let empty_sa: Vec<String> = vec![];
                let pre_actions: &[String] = inp.street_actions.and_then(|sa| sa.iter().find(|(k, _)| k == "Preflop")).map(|(_, v)| v.as_slice()).unwrap_or(&empty_sa);
                let hero_name = players.iter().find(|p| p.style == "human").map(|p| p.name.as_str()).unwrap_or("");
                let mut last_raiser: Option<String> = None;
                for entry in pre_actions {
                    if entry.starts_with(&format!("{hero_name}: Raises")) || entry.starts_with(&format!("{hero_name}: Bets")) {
                        last_raiser = Some(hero_name.to_string());
                    } else if entry.contains(": Raises") || entry.contains(": Bets") {
                        last_raiser = Some(entry.split(':').next().unwrap().to_string());
                    }
                }
                let initiative = last_raiser.as_deref() == Some(hero_name);
                let base = 4.0 * broadway - 5.0;
                range_adv_pct = Some(if initiative { base } else { -base * 0.6 });
            }
            let mut d = Dashboard {
                equity_pct: hero_equity * 100.0,
                pot_odds_pct: if pot_odds != 0.0 { Some(pot_odds * 100.0) } else { None },
                implied_pct: if implied_odds != 0.0 { Some(implied_odds * 100.0) } else { None },
                spr: spr_v,
                commit_pct: commit_v,
                outs: outs_v,
                stack_bb: stack_bb_v,
                unraised_preflop,
                reverse_implied_pct: ri_pct,
                mdf_pct,
                bluff_catch_pct,
                range_adv_pct,
                m_ratio: m_ratio_v,
                ..Default::default()
            };
            if let Some(win) = inp.window {
                if let Some(hub) = &win.hub {
                    d.tilt_score = hub.tilt_score;
                    if let Some(st) = &hub.stats {
                        d.bankroll_buyins = Some(st.bankroll / STARTING_STACK as f64);
                        d.lifetime_hands = Some(st.lifetime_hands);
                        match st.ror {
                            Some(r) => d.ror_pct = Some(r * 100.0),
                            None => d.ror_note = Some(format!("{}/{} hands", st.lifetime_hands, st.ror_min_hands)),
                        }
                    }
                }
                let hero_name = players.iter().find(|p| p.style == "human").map(|p| p.name.as_str()).unwrap_or("");
                let empty: PlayerHist = vec![];
                let hist = win.history.history_of(hero_name).unwrap_or(&empty);
                let (seen, played, raised) = sums169(hist);
                if seen >= 3 {
                    d.hero_vpip_pct = Some(100.0 * played as f64 / seen as f64);
                    d.hero_pfr_pct = Some(100.0 * raised as f64 / seen as f64);
                }
                let (agg, pas) = (win.hero_aggressive_acts, win.hero_passive_acts);
                if pas > 0 {
                    d.hero_agf = Some(agg as f64 / pas as f64);
                } else if agg > 0 {
                    d.hero_agf = Some(agg as f64);
                }
                if win.hero_equity_n >= 3 && win.hero_raw_equity_sum > 0.0 {
                    d.realized_ratio_pct = Some(100.0 * win.hero_realized_sum / win.hero_raw_equity_sum);
                }
            }
            out.dashboard = Some(d);
        } else {
            out.equity_label = "Hero Equity vs Ranges: --".into();
            out.equity_style = STYLE_EQ_UNRAISED;
            let (a, sm) = advisor_label_set_text("Deal a hand to see strategic advice");
            out.advisor_advice = a;
            out.advisor_summary = sm;
        }
        out.hero_view = self.hero_view.clone();
        out
    }
}

pub fn headline_of(explanation: &str) -> String {
    let mut out: Vec<String> = vec![];
    for line in explanation.split(|c| matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')) {
        let t = py_strip(line);
        if t.is_empty() || t.starts_with("Player Style:") || t.starts_with("Range Mode:") {
            continue;
        }
        if t.ends_with(':') {
            break;
        }
        out.push(t);
        if out.len() >= 3 {
            break;
        }
    }
    out.join("\n")
}
