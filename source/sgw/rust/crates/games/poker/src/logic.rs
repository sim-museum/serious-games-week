// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bots::calculate_current_stats;
use crate::game::Game;
use crate::pystats::{c_pow, float_repr, mean, pstdev, py_sum, stdev, Num};
use crate::rng::PyRandom;
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

pub fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if (c as u32) < 0x7f => out.push(c),
            c => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{:04x}", u));
                }
            }
        }
    }
    out.push('"');
    out
}

impl Json {
    pub fn dumps(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => if *b { "true" } else { "false" }.into(),
            Json::Int(i) => i.to_string(),
            Json::Float(f) => {
                if f.is_nan() {
                    "NaN".into()
                } else if f.is_infinite() {
                    if *f > 0.0 { "Infinity".into() } else { "-Infinity".into() }
                } else {
                    float_repr(*f)
                }
            }
            Json::Str(s) => json_str(s),
            Json::List(v) => format!("[{}]", v.iter().map(|x| x.dumps()).collect::<Vec<_>>().join(", ")),
            Json::Obj(v) => format!("{{{}}}", v.iter().map(|(k, x)| format!("{}: {}", json_str(k), x.dumps())).collect::<Vec<_>>().join(", ")),
        }
    }
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(v) => v.iter().find(|(k, _)| k == key).map(|(_, x)| x),
            _ => None,
        }
    }
    fn as_number(&self) -> Option<f64> {
        match self {
            Json::Int(i) => Some(*i as f64),
            Json::Float(f) => Some(*f),
            Json::Bool(b) => Some(*b as i64 as f64),
            _ => None,
        }
    }
}

pub struct SessionStats {
    pub hand_results: Vec<Num>,
    pub bb_amount: f64,
    pub decision_times: VecDeque<f64>,
    pub lifetime_hands: i64,
    pub lifetime_profit: f64,
    pub lifetime_sumsq: f64,
    pub emotion_at_start: Option<i64>,
    pub emotion_log: Vec<(i64, i64)>,
}

pub const ROR_MIN_HANDS: i64 = 100;

fn clamp0(x: f64) -> f64 {
    if x > 0.0 { x } else { 0.0 }
}

impl SessionStats {
    pub fn new(lifetime_hands: i64, lifetime_profit: f64, lifetime_sumsq: f64) -> SessionStats {
        SessionStats {
            hand_results: vec![],
            bb_amount: 2.0,
            decision_times: VecDeque::new(),
            lifetime_hands,
            lifetime_profit,
            lifetime_sumsq,
            emotion_at_start: None,
            emotion_log: vec![],
        }
    }
    pub fn record_hand_result(&mut self, profit: Num) {
        self.hand_results.push(profit);
        self.lifetime_hands += 1;
        self.lifetime_profit += profit.as_f64();
        self.lifetime_sumsq += match profit {
            Num::I(i) => (i as i128 * i as i128) as f64,
            Num::F(f) => f * f,
        };
    }
    pub fn record_decision_time(&mut self, seconds: f64) {
        if self.decision_times.len() == 200 {
            self.decision_times.pop_front();
        }
        self.decision_times.push_back(seconds);
    }
    pub fn session_hands(&self) -> usize {
        self.hand_results.len()
    }
    pub fn session_bb_per_100(&self) -> f64 {
        if self.hand_results.is_empty() || self.bb_amount <= 0.0 {
            return 0.0;
        }
        let bb_sum = py_sum(&self.hand_results) / self.bb_amount;
        bb_sum / self.session_hands().max(1) as f64 * 100.0
    }
    pub fn session_std(&self) -> f64 {
        if self.hand_results.len() < 2 {
            return 0.0;
        }
        let v: Vec<f64> = self.hand_results.iter().map(|x| x.as_f64()).collect();
        stdev(&v)
    }
    pub fn lifetime_bb_per_100(&self) -> f64 {
        if self.lifetime_hands == 0 || self.bb_amount <= 0.0 {
            return 0.0;
        }
        self.lifetime_profit / self.bb_amount / self.lifetime_hands.max(1) as f64 * 100.0
    }
    pub fn lifetime_std(&self) -> f64 {
        let n = self.lifetime_hands;
        if n < 2 {
            return 0.0;
        }
        let mean = self.lifetime_profit / n as f64;
        let var = clamp0(self.lifetime_sumsq / n as f64 - mean * mean);
        var.sqrt()
    }
    pub fn edge_confidence_interval(&self) -> (f64, f64) {
        let n = self.lifetime_hands;
        if n < 30 {
            return (0.0, 0.0);
        }
        let sigma_per_hand = self.lifetime_std() / self.bb_amount.max(1.0);
        let se = sigma_per_hand / (n as f64).sqrt();
        let edge = self.lifetime_bb_per_100() / 100.0;
        ((edge - 1.96 * se) * 100.0, (edge + 1.96 * se) * 100.0)
    }
    pub fn risk_of_ruin(&self, bankroll: f64) -> Option<f64> {
        if self.lifetime_hands < ROR_MIN_HANDS {
            return None;
        }
        let mean = self.lifetime_profit / self.lifetime_hands as f64;
        if mean <= 0.0 {
            return Some(1.0);
        }
        let var = c_pow(self.lifetime_std(), 2.0);
        if var <= 0.0 {
            return None;
        }
        Some((-2.0 * mean * bankroll / var).exp())
    }
    pub fn kelly_fraction(&self) -> f64 {
        if self.lifetime_hands < 100 || self.lifetime_std() <= 0.0 {
            return 0.0;
        }
        let mean = self.lifetime_profit / self.lifetime_hands as f64;
        clamp0(mean / c_pow(self.lifetime_std(), 2.0))
    }
}

pub fn tilt_score(stats: &SessionStats) -> (i64, String) {
    let dt: Vec<f64> = stats.decision_times.iter().copied().collect();
    if dt.len() < 12 {
        return (0, "Need 12+ decisions for a baseline.".into());
    }
    let recent = &dt[dt.len() - 6..];
    let baseline = &dt[..dt.len() - 6];
    let bavg = mean(baseline);
    let p = pstdev(baseline);
    let bstd = if p != 0.0 { p } else { 1e-3 };
    let ravg = mean(recent);
    let z = (ravg - bavg) / bstd;
    if z < -1.5 {
        return (
            100.min(((40.0 + z.abs() * 20.0).trunc()) as i64),
            format!(
                "Decision time dropped {:.0}% in the last 6 hands (z={:.2}σ).  Possible auto-pilot / steam tilt.",
                (1.0 - ravg / bavg) * 100.0,
                z
            ),
        );
    }
    if z > 1.5 {
        return (
            100.min(((30.0 + z * 15.0).trunc()) as i64),
            format!("Decision time JUMPED {:.0}% (z={:.2}σ) — possible despair / overthink tilt.", (ravg / bavg - 1.0) * 100.0, z),
        );
    }
    (0, "Baseline.  No tilt signal in last 6 hands.".into())
}

#[derive(Default)]
pub struct DecisionJournal {
    pub pending: Vec<Vec<(String, Json)>>,
}

impl DecisionJournal {
    pub fn record(&mut self, ts: &str, fields: Vec<(String, Json)>) -> String {
        let mut entry: Vec<(String, Json)> = vec![("ts".into(), Json::Str(ts.to_string()))];
        for (k, v) in fields {
            if let Some(slot) = entry.iter_mut().find(|(kk, _)| *kk == k) {
                slot.1 = v;
            } else {
                entry.push((k, v));
            }
        }
        let line = Json::Obj(entry.clone()).dumps();
        self.pending.push(entry);
        line
    }
    pub fn attach_result(&mut self, hand_number: i64, result: Json) {
        for e in &mut self.pending {
            let hn = e.iter().find(|(k, _)| k == "hand_number").and_then(|(_, v)| v.as_number());
            let has_result = e.iter().any(|(k, _)| k == "result");
            if hn == Some(hand_number as f64) && !has_result {
                e.push(("result".into(), result.clone()));
            }
        }
    }
    pub fn session_predictions(&self) -> Vec<(f64, f64)> {
        let mut out = vec![];
        for e in &self.pending {
            let obj = Json::Obj(e.clone());
            let p = obj.get("predicted_equity");
            let r = obj.get("result");
            let (Some(p), Some(r)) = (p, r) else { continue };
            if *p == Json::Null || *r == Json::Null {
                continue;
            }
            let (Some(pv), Some(rv)) = (p.as_number(), r.as_number()) else { continue };
            out.push((pv, if rv > 0.0 { 1.0 } else { 0.0 }));
        }
        out
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub hands: i64,
    pub vpip: i64,
    pub pfr: i64,
    pub fold_to_3bet: i64,
    pub faced_3bet: i64,
    pub raises: i64,
    pub calls: i64,
    pub checks: i64,
    pub folds: i64,
    pub river_calls: i64,
    pub river_faced_bet: i64,
}

#[derive(Default)]
pub struct OpponentModel {
    pub stats: Vec<(String, Slot)>,
}

impl OpponentModel {
    fn slot(&mut self, name: &str) -> &mut Slot {
        if let Some(i) = self.stats.iter().position(|(n, _)| n == name) {
            return &mut self.stats[i].1;
        }
        self.stats.push((name.to_string(), Slot::default()));
        &mut self.stats.last_mut().unwrap().1
    }
    pub fn record_action(&mut self, name: &str, action: &str, street: &str, faced_3bet: bool, faced_river_bet: bool) {
        let s = self.slot(name);
        let a = action.to_lowercase();
        if a.starts_with("rais") || a.starts_with("bet") {
            s.raises += 1;
            if street == "Preflop" {
                s.pfr += 1;
                s.vpip += 1;
            }
        } else if a.starts_with("call") {
            s.calls += 1;
            if street == "Preflop" {
                s.vpip += 1;
            }
            if street == "River" && faced_river_bet {
                s.river_calls += 1;
            }
        } else if a.starts_with("check") {
            s.checks += 1;
        } else if a.starts_with("fold") {
            s.folds += 1;
            if faced_3bet {
                s.fold_to_3bet += 1;
            }
        }
        if faced_3bet {
            s.faced_3bet += 1;
        }
        if street == "River" && faced_river_bet {
            s.river_faced_bet += 1;
        }
    }
    pub fn record_hand(&mut self, name: &str) {
        self.slot(name).hands += 1;
    }
    fn get(&self, name: &str) -> Option<&Slot> {
        self.stats.iter().find(|(n, _)| n == name).map(|(_, s)| s)
    }
    pub fn level_of(&self, name: &str) -> i64 {
        let Some(s) = self.get(name) else { return 1 };
        if s.hands < 10 {
            return 1;
        }
        let agg = s.raises as f64 / 1.max(s.raises + s.calls + s.checks + s.folds) as f64;
        if agg < 0.05 {
            0
        } else if agg < 0.20 {
            1
        } else if agg < 0.35 {
            2
        } else {
            3
        }
    }
    pub fn biggest_leak(&self, name: &str) -> Option<String> {
        let s = self.get(name)?;
        if s.hands < 5 {
            return None;
        }
        let total = s.raises + s.calls + s.checks + s.folds;
        if total == 0 {
            return None;
        }
        let fold_pct = s.folds as f64 / total as f64;
        if s.faced_3bet >= 3 {
            let f3b = s.fold_to_3bet as f64 / 1.max(s.faced_3bet) as f64;
            if f3b > 0.75 {
                return Some(format!("folds to 3-bet {:.0}% — widen 3-bet bluffs", f3b * 100.0));
            }
        }
        if fold_pct > 0.6 {
            return Some(format!("folds {:.0}% — c-bet a lot, value-bet thinner", fold_pct * 100.0));
        }
        if s.river_faced_bet >= 3 {
            let rc = s.river_calls as f64 / 1.max(s.river_faced_bet) as f64;
            if rc > 0.65 {
                return Some(format!("calls river {:.0}% — never bluff, value-bet wider", rc * 100.0));
            }
            if rc < 0.20 {
                return Some(format!("folds river {:.0}% — increase river bluffs", rc * 100.0));
            }
        }
        if s.raises as f64 / 1.max(total) as f64 > 0.3 {
            return Some("raises heavily — slow-play monsters, induce bluffs".into());
        }
        None
    }
    pub fn to_json(&self) -> String {
        Json::Obj(
            self.stats
                .iter()
                .map(|(n, s)| {
                    (
                        n.clone(),
                        Json::Obj(
                            [
                                ("hands", s.hands),
                                ("vpip", s.vpip),
                                ("pfr", s.pfr),
                                ("fold_to_3bet", s.fold_to_3bet),
                                ("faced_3bet", s.faced_3bet),
                                ("raises", s.raises),
                                ("calls", s.calls),
                                ("checks", s.checks),
                                ("folds", s.folds),
                                ("river_calls", s.river_calls),
                                ("river_faced_bet", s.river_faced_bet),
                            ]
                            .iter()
                            .map(|(k, v)| (k.to_string(), Json::Int(*v)))
                            .collect(),
                        ),
                    )
                })
                .collect(),
        )
        .dumps()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardTexture {
    pub label: String,
    pub cbet: String,
    pub flags: Option<(bool, bool, bool)>,
}

pub fn classify_board(board: &[String]) -> BoardTexture {
    if board.len() < 3 {
        return BoardTexture { label: "preflop".into(), cbet: String::new(), flags: None };
    }
    let rank_order = "AKQJT98765432";
    let ranks: Vec<char> = board[..3].iter().map(|c| c.chars().next().unwrap()).collect();
    let suits: Vec<char> = board[..3].iter().map(|c| c.chars().nth(1).unwrap()).collect();
    let distinct = |v: &[char]| {
        let mut s: Vec<char> = vec![];
        for &x in v {
            if !s.contains(&x) {
                s.push(x);
            }
        }
        s.len()
    };
    let paired = distinct(&ranks) < 3;
    let max_suit = suits.iter().map(|&s| suits.iter().filter(|&&x| x == s).count()).max().unwrap();
    let flushy = max_suit >= 2;
    let monotone = max_suit == 3;
    let mut idxs: Vec<i64> = ranks.iter().map(|&r| rank_order.find(r).unwrap() as i64).collect();
    idxs.sort();
    let spread = idxs[2] - idxs[0];
    let connected = spread <= 4 && distinct(&ranks) == 3;
    let label = if paired {
        "paired"
    } else if monotone {
        "wet (monotone)"
    } else if flushy && connected {
        "wet & dynamic"
    } else if flushy || connected {
        "dynamic"
    } else {
        "dry"
    };
    let cbet = if label == "dry" {
        "small (33% pot) — range bet, you have range advantage"
    } else if label == "paired" {
        "small (33% pot) — paired boards favour the pre-flop raiser"
    } else if label.contains("dynamic") || label.contains("wet") {
        "big (66-75% pot) — polarised; charge draws"
    } else {
        "mixed (~50% pot)"
    };
    BoardTexture { label: label.into(), cbet: cbet.into(), flags: Some((paired, flushy, connected)) }
}

pub fn sklansky_distance(actual_action: &str, actual_amount: f64, perfect_action: &str, perfect_amount: f64, pot: f64) -> f64 {
    if actual_action.is_empty() || perfect_action.is_empty() {
        return 0.0;
    }
    let aa = actual_action.chars().next().unwrap().to_lowercase().next().unwrap();
    let pa = perfect_action.chars().next().unwrap().to_lowercase().next().unwrap();
    if aa == pa {
        if aa == 'r' {
            let d = if pot != 0.0 {
                pot
            } else if perfect_amount != 0.0 {
                perfect_amount
            } else {
                1.0
            };
            let denom = if 1.0 >= d { 1.0 } else { d };
            let v = (actual_amount - perfect_amount).abs() / denom * 5.0;
            return if v < 10.0 { v } else { 10.0 };
        }
        return 0.0;
    }
    match (aa, pa) {
        ('f', 'c') | ('c', 'f') => 6.0,
        ('f', 'r') | ('r', 'f') => 9.0,
        ('c', 'r') | ('r', 'c') => 4.0,
        _ => 8.0,
    }
}

const NASH: [(i64, f64); 11] =
    [(5, 0.45), (6, 0.40), (7, 0.35), (8, 0.30), (9, 0.27), (10, 0.25), (12, 0.22), (15, 0.18), (18, 0.15), (20, 0.13), (25, 0.10)];

pub fn nash_push_pct(stack_bb: f64) -> f64 {
    if stack_bb <= NASH[0].0 as f64 {
        return NASH[0].1;
    }
    if stack_bb >= NASH[NASH.len() - 1].0 as f64 {
        return NASH[NASH.len() - 1].1;
    }
    for (k, v) in NASH {
        if k as f64 >= stack_bb {
            return v;
        }
    }
    0.10
}

pub fn hand_strength_percentile(hole: &[String]) -> f64 {
    if hole.len() < 2 {
        return 0.0;
    }
    let val = |c: char| -> i64 {
        match c {
            'A' => 12,
            'K' => 11,
            'Q' => 10,
            'J' => 9,
            'T' => 8,
            '9' => 7,
            '8' => 6,
            '7' => 5,
            '6' => 4,
            '5' => 3,
            '4' => 2,
            '3' => 1,
            '2' => 0,
            _ => 0,
        }
    };
    let (c1, c2): (Vec<char>, Vec<char>) = (hole[0].chars().collect(), hole[1].chars().collect());
    let (r1, r2) = (val(c1[0]), val(c2[0]));
    let suited = c1[1] == c2[1];
    let pair = r1 == r2;
    let score = if pair {
        0.55 + (r1 as f64 / 12.0) * 0.45
    } else {
        let (hi, lo) = (r1.max(r2), r1.min(r2));
        let gap = if hi > lo { hi - lo - 1 } else { 0 };
        let mut s = (hi as f64 / 12.0) * 0.55 + (lo as f64 / 12.0) * 0.25;
        s -= gap as f64 * 0.03;
        if suited {
            s += 0.08;
        }
        s
    };
    let m = if 1.0 < score { 1.0 } else { score };
    if 0.0 >= m { 0.0 } else { m }
}

pub fn hero_action_ev(
    g: &Game,
    seat: usize,
    bb_amount: f64,
    action: char,
    raise_amount: f64,
    equity_override: Option<f64>,
    rng: &mut PyRandom,
) -> f64 {
    hero_action_ev_implied(g, seat, bb_amount, action, raise_amount, equity_override, 1.0, rng)
}

pub fn implied_assumption(g: &Game, seat: usize) -> (f64, f64, f64) {
    let player = &g.players[seat];
    let (call, raise) = match g.board.len() {
        0 => (0.30, 0.15),
        3 => (0.40, 0.20),
        4 => (0.25, 0.12),
        _ => (0.0, 0.0),
    };
    let opp: Vec<i64> = g.players.iter().enumerate().filter(|(j, p)| *j != seat && p.active && p.stack > 0).map(|(_, p)| p.stack).collect();
    let avg = if opp.is_empty() { 0.0 } else { opp.iter().sum::<i64>() as f64 / opp.len() as f64 };
    let eff = if avg > 0.0 { avg.min(player.stack as f64) } else { 0.0 };
    (eff, call, raise)
}

#[allow(clippy::too_many_arguments)]
pub fn hero_action_ev_implied(
    g: &Game,
    seat: usize,
    bb_amount: f64,
    action: char,
    raise_amount: f64,
    equity_override: Option<f64>,
    implied_scale: f64,
    rng: &mut PyRandom,
) -> f64 {
    let player = &g.players[seat];
    let equity = match equity_override {
        Some(e) => e,
        None => calculate_current_stats(g, seat, false, rng).0,
    };
    let opp_stacks: Vec<i64> =
        g.players.iter().enumerate().filter(|(j, p)| *j != seat && p.active && p.stack > 0).map(|(_, p)| p.stack).collect();
    let spot = EvSpot {
        pot: g.pot,
        current_bet: g.current_bet,
        bet_in_round: player.bet_in_round,
        board_n: g.board.len(),
        hero_stack: player.stack,
        opp_stacks,
        bb: bb_amount,
    };
    spot_action_ev(&spot, action, raise_amount, equity, implied_scale)
}

#[derive(Clone, Debug, PartialEq)]
pub struct EvSpot {
    pub pot: i64,
    pub current_bet: i64,
    pub bet_in_round: i64,
    pub board_n: usize,
    pub hero_stack: i64,
    pub opp_stacks: Vec<i64>,
    pub bb: f64,
}

pub fn spot_action_ev(s: &EvSpot, action: char, raise_amount: f64, equity: f64, implied_scale: f64) -> f64 {
    let bb_amount = s.bb;
    let pot = s.pot as f64;
    let current_bet = s.current_bet as f64;
    let to_call = clamp0(current_bet - s.bet_in_round as f64);
    let (impl_call, impl_raise) = match s.board_n {
        0 => (0.30, 0.15),
        3 => (0.40, 0.20),
        4 => (0.25, 0.12),
        _ => (0.0, 0.0),
    };
    let opp_stacks = &s.opp_stacks;
    let avg_opp_stack = if !opp_stacks.is_empty() { opp_stacks.iter().sum::<i64>() as f64 / opp_stacks.len() as f64 } else { 0.0 };
    let eff_stack = if avg_opp_stack > 0.0 {
        let ps = s.hero_stack as f64;
        if avg_opp_stack < ps { avg_opp_stack } else { ps }
    } else {
        0.0
    };
    let implied_call_pot = eff_stack * impl_call * implied_scale;
    let implied_raise_pot = eff_stack * impl_raise * implied_scale;
    if action == 'f' {
        return 0.0;
    }
    if action == 'c' {
        if to_call <= 0.0 {
            return 0.0;
        }
        return equity * (pot + to_call + implied_call_pot) - to_call;
    }
    if action == 'r' {
        let players_left = 1.max(opp_stacks.len());
        let per_player_fold = if current_bet > 2.0 * bb_amount { 0.25 } else { 0.40 };
        let all_fold = c_pow(per_player_fold, players_left as f64);
        let discounted_eq = equity * 0.70;
        let floor = to_call + bb_amount * 2.0;
        let raise_above_call = if raise_amount >= floor { raise_amount } else { floor };
        let cost = to_call + raise_above_call;
        let called_pot = pot + cost + raise_above_call;
        return all_fold * pot + (1.0 - all_fold) * (discounted_eq * (called_pot + implied_raise_pot) - cost);
    }
    0.0
}

pub fn badge_raise_amount(bb: f64, pot: f64) -> f64 {
    (bb * 2.0).max(pot * 0.6)
}
