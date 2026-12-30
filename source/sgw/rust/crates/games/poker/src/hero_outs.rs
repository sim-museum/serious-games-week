// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::{evaluate, handtype, Card};

pub const HAND_CLASS_ORDER: [&str; 11] = [
    "Straight Flush",
    "Quads",
    "Four of a Kind",
    "Full House",
    "Flush",
    "Straight",
    "Trips",
    "Three of a Kind",
    "Two Pair",
    "Pair",
    "High Card",
];
pub const SUITS_ORDER: [char; 4] = ['s', 'h', 'd', 'c'];
pub const RANKS_ORDER: [char; 13] = ['A', 'K', 'Q', 'J', 'T', '9', '8', '7', '6', '5', '4', '3', '2'];
const PAIR_FAMILY: [&str; 7] = ["Pair", "Two Pair", "Trips", "Three of a Kind", "Full House", "Quads", "Four of a Kind"];

pub fn class_index(hand_class: &str) -> usize {
    HAND_CLASS_ORDER.iter().position(|&c| c == hand_class).unwrap_or(HAND_CLASS_ORDER.len())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Unknown,
    Hole,
    Board,
    Out,
    Dead,
}
impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::Unknown => "unknown",
            Role::Hole => "hole",
            Role::Board => "board",
            Role::Out => "out",
            Role::Dead => "dead",
        }
    }
}

pub fn cell_keys() -> Vec<String> {
    let mut v = vec![];
    for s in SUITS_ORDER {
        for r in RANKS_ORDER {
            v.push(format!("{r}{s}"));
        }
    }
    v
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommitPanel {
    pub ratio: String,
    pub spr: String,
    pub equity: String,
    pub math: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutsView {
    pub made_label: String,
    pub outs_count: String,
    pub outs_text: String,
    pub outs: Vec<String>,
    pub roles: Vec<(String, Role)>,
    pub commit: CommitPanel,
}

fn comma(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

pub fn refresh_commit_panel(pot: Option<i64>, to_call: Option<i64>, hero_stack: Option<i64>, equity_pct: Option<f64>) -> CommitPanel {
    let (pot_v, tc_v, stk_v) = (pot, to_call, hero_stack);
    let live = matches!((pot_v, stk_v, tc_v), (Some(_), Some(_), Some(t)) if t > 0);
    if !live {
        if let (Some(p), Some(s)) = (pot_v, stk_v) {
            if p > 0 {
                let spr_now = s as f64 / p as f64;
                let zone_short = if spr_now < 1.0 {
                    "<b style='color:#ff7777;'>POT-COMMITTED</b> (SPR &lt; 1)"
                } else if spr_now < 3.0 {
                    "<span style='color:#ffd966;'>Borderline</span> (SPR 1–3)"
                } else {
                    "<span style='color:#88ff88;'>Not committed</span> (SPR ≥ 3)"
                };
                return CommitPanel {
                    ratio: "<i style='color:#aaa;'>No bet to face — pot odds don't apply yet.</i>".into(),
                    spr: format!("<b>SPR</b> (stack ÷ pot): <b>{spr_now:.2}</b> &nbsp; → {zone_short}"),
                    equity: String::new(),
                    math: format!("Pot ${} &nbsp;·&nbsp; behind ${}", comma(p), comma(s)),
                };
            }
        }
        return CommitPanel {
            ratio: "<i style='color:#999;'>(no live bet to call — commitment math appears here when there's a bet to face)</i>".into(),
            ..Default::default()
        };
    }
    let (pot_v, tc_v, stk_v) = (pot_v.unwrap(), tc_v.unwrap(), stk_v.unwrap());
    let stack_after = (stk_v - tc_v).max(0);
    let pot_after = pot_v + tc_v;
    let spr = if pot_after > 0 { stack_after as f64 / pot_after as f64 } else { 0.0 };
    let pot_odds_pct = if pot_after > 0 { 100.0 * tc_v as f64 / pot_after as f64 } else { 0.0 };
    let commit_ratio_pct = if stk_v > 0 { 100.0 * tc_v as f64 / stk_v as f64 } else { 100.0 };
    let zone_tag = if spr < 1.0 {
        "<b style='color:#ff7777;'>POT-COMMITTED</b> (SPR &lt; 1)"
    } else if spr < 3.0 {
        "<span style='color:#ffd966;'>Borderline</span> (SPR 1–3)"
    } else {
        "<span style='color:#88ff88;'>Not committed</span> (SPR ≥ 3)"
    };
    let ratio_tag = if commit_ratio_pct >= 33.0 {
        "<b style='color:#ff7777;'>EFFECTIVELY COMMITTED</b>"
    } else if commit_ratio_pct >= 15.0 {
        "<span style='color:#ffd966;'>Meaningful</span>"
    } else {
        "<span style='color:#88ff88;'>Light</span>"
    };
    let ratio = format!("<b>Pot Commitment Ratio</b>: <b>{commit_ratio_pct:.1}%</b> of your stack &nbsp; → {ratio_tag}");
    let spr_s = format!("<b>SPR after call</b>: <b>{spr:.2}</b> &nbsp; → {zone_tag}");
    let equity = match equity_pct {
        Some(eq) => {
            let verdict = if eq < pot_odds_pct {
                "<span style='color:#ff7777;'><b>Unprofitable call</b></span>"
            } else {
                "<span style='color:#88ff88;'><b>Profitable call</b></span>"
            };
            format!("Pot odds <b>{pot_odds_pct:.1}%</b> &nbsp; vs &nbsp; Equity <b>{eq:.1}%</b> &nbsp; → {verdict}")
        }
        None => String::new(),
    };
    let math = format!(
        "Putting in ${} of ${} stack — ${} behind into a ${} pot.",
        comma(tc_v),
        comma(stk_v),
        comma(stack_after),
        comma(pot_after)
    );
    CommitPanel { ratio, spr: spr_s, equity, math }
}

pub fn update_outs(
    hero_hand: &[String],
    board: &[String],
    dead_cards: &[String],
    pot: Option<i64>,
    to_call: Option<i64>,
    hero_stack: Option<i64>,
    equity_pct: Option<f64>,
) -> OutsView {
    let commit = refresh_commit_panel(pot, to_call, hero_stack, equity_pct);
    let keys = cell_keys();
    let mut roles: Vec<(String, Role)> = keys.iter().map(|k| (k.clone(), Role::Unknown)).collect();
    let set_role = |key: &str, role: Role, roles: &mut Vec<(String, Role)>| {
        if let Some(e) = roles.iter_mut().find(|(k, _)| k == key) {
            e.1 = role;
        }
    };
    if hero_hand.len() >= 2 {
        for c in &hero_hand[..2] {
            set_role(c, Role::Hole, &mut roles);
        }
    }
    for c in board {
        set_role(c, Role::Board, &mut roles);
    }
    for c in dead_cards {
        set_role(c, Role::Dead, &mut roles);
    }

    let mut outs: Vec<String> = vec![];
    let mut made = String::new();
    if hero_hand.len() >= 2 && (3..=4).contains(&board.len()) {
        let hero_c: Vec<Card> = hero_hand[..2].iter().map(|c| Card::parse(c).expect("card")).collect();
        let board_c: Vec<Card> = board.iter().map(|c| Card::parse(c).expect("card")).collect();
        let mut base = hero_c.clone();
        base.extend(&board_c);
        let cur_rank = evaluate(&base);
        let cur_class = handtype(cur_rank);
        made = format!("Best now: {cur_class}");
        let mut used: Vec<&str> = hero_hand[..2].iter().map(|s| s.as_str()).collect();
        used.extend(board.iter().map(|s| s.as_str()));
        used.extend(dead_cards.iter().map(|s| s.as_str()));
        let pair_idx = class_index("Pair");
        let high_card_idx = class_index("High Card");
        let first = |s: &String| s.chars().next().unwrap();
        let hero_ranks: Vec<char> = hero_hand[..2].iter().map(first).collect();
        let board_ranks: Vec<char> = board.iter().map(first).collect();
        let rank_idx = |c: char| RANKS_ORDER.iter().position(|&r| r == c);
        let board_high_idx = board_ranks.iter().filter_map(|&c| rank_idx(c)).min().unwrap_or(0);
        let cur_idx = class_index(cur_class);
        for key in &keys {
            if used.contains(&key.as_str()) {
                continue;
            }
            let mut v7 = base.clone();
            v7.push(Card::parse(key).unwrap());
            let new_rank = evaluate(&v7);
            let new_class = handtype(new_rank);
            let new_idx = class_index(new_class);
            let r = key.chars().next().unwrap();
            if board_ranks.contains(&r) && !hero_ranks.contains(&r) && PAIR_FAMILY.contains(&new_class) {
                continue;
            }
            if new_idx < cur_idx && new_idx < pair_idx {
                outs.push(key.clone());
                continue;
            }
            if cur_idx == high_card_idx
                && new_idx == pair_idx
                && hero_ranks.contains(&r)
                && rank_idx(r).is_some_and(|i| i <= board_high_idx)
            {
                outs.push(key.clone());
                continue;
            }
            if hero_ranks.contains(&r) && new_idx == cur_idx && new_rank > cur_rank && new_idx <= pair_idx {
                outs.push(key.clone());
            }
        }
        for k in &outs {
            set_role(k, Role::Out, &mut roles);
        }
    } else if hero_hand.len() >= 2 && board.is_empty() {
        made = "Preflop — outs depend on flop".to_string();
    }
    let made_label = if made.is_empty() { "(deal a hand)".to_string() } else { made };
    let outs_count = format!("Outs: {}", outs.len());
    let mut outs_text = String::new();
    if !outs.is_empty() {
        let symbols = [('s', '♠'), ('h', '♥'), ('d', '♦'), ('c', '♣')];
        let mut parts: Vec<String> = vec![];
        for (s, sym) in symbols {
            let mut ranks: Vec<char> = outs.iter().filter(|k| k.chars().nth(1) == Some(s)).map(|k| k.chars().next().unwrap()).collect();
            if !ranks.is_empty() {
                ranks.sort_by_key(|&r| RANKS_ORDER.iter().position(|&x| x == r).unwrap_or(99));
                let rs: Vec<String> = ranks.iter().map(|r| r.to_string()).collect();
                parts.push(format!("{sym} {}", rs.join(" ")));
            }
        }
        outs_text = parts.join("  ");
    }
    OutsView { made_label, outs_count, outs_text, outs, roles, commit }
}
