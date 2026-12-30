// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::*;
use crate::play::nopeek::HintStats;
use crate::scoring::{calculate_contract_score, diff_to_imps};

#[derive(Clone, Debug, PartialEq)]
pub struct CardLine {
    pub card: Card,
    pub goal_layouts: usize,
    pub goal_share: f64,
    pub avg_tricks: f64,
    pub imps: f64,
    pub extra_layouts: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub holder: Seat,
    pub layouts: usize,
    pub goal_layouts: usize,
    pub avg_tricks: f64,
    pub best_other: Option<(Card, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyCard {
    pub card: Card,
    pub cases: [Case; 2],
}

#[derive(Clone, Debug)]
pub struct HintReport {
    pub seat: Seat,
    pub defending: bool,
    pub contract: Contract,
    pub n: usize,
    pub need: i64,
    pub lines: Vec<CardLine>,
    pub engine_card: Card,
    pub card: Card,
    pub changed: bool,
    pub key: Option<KeyCard>,
    pub text: String,
    pub stats: HintStats,
}

pub const HINT_LAYOUTS: i64 = 500;

const SUITS: [&str; 4] = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"];

pub fn card_sym(c: Card) -> String {
    let r = match rank_to_char(c.rank) {
        'T' => "10".to_string(),
        x => x.to_string(),
    };
    format!("{}{}", SUITS[c.suit as usize], r)
}

pub fn seat_word(s: Seat) -> &'static str {
    ["North", "East", "South", "West"][s as usize]
}

fn tricks_won(b: &BoardState) -> (i64, i64) {
    let trump = b.contract.and_then(|c| {
        if c.suit == NOTRUMP {
            None
        } else {
            Some(c.suit)
        }
    });
    let (mut ns, mut ew) = (0, 0);
    for t in &b.tricks {
        let w = t.winner.or_else(|| {
            if t.cards.len() == 4 {
                Some(crate::play::declarer_search::_winner(
                    &t.cards, t.leader, trump,
                ))
            } else {
                None
            }
        });
        if let Some(w) = w {
            if seat_is_ns(w) {
                ns += 1
            } else {
                ew += 1
            }
        }
    }
    (ns, ew)
}

pub fn report(b: &BoardState, st: &HintStats, engine_card: Card) -> Option<HintReport> {
    let c = b.contract?;
    let n = st.worlds.len();
    if n == 0 || st.cards.is_empty() || st.tricks.iter().any(|v| v.len() < n) {
        return None;
    }
    let decl_ns = seat_is_ns(c.declarer);
    let me_ns = seat_is_ns(st.seat);
    let (ns_won, ew_won) = tricks_won(b);
    let (decl_won, def_won) = if decl_ns {
        (ns_won, ew_won)
    } else {
        (ew_won, ns_won)
    };
    let left = 13 - b.tricks.len() as i64;
    let level = c.level as i64;
    let need = if st.defending {
        (8 - level) - def_won
    } else {
        (6 + level) - decl_won
    };
    let vul = b.vul().is_vulnerable(c.declarer);
    let score = |d: i64| calculate_contract_score(&c, d.clamp(0, 13) as i32, vul) as i64;
    let base = score(6 + level);
    let tw: f64 = st.weights.iter().sum();
    let tw = if tw > 0.0 { tw } else { n as f64 };
    let w = |i: usize| {
        if st.weights.iter().sum::<f64>() > 0.0 {
            st.weights[i]
        } else {
            1.0
        }
    };
    let _ = me_ns;
    let mut lines: Vec<CardLine> = Vec::new();
    for (ci, &code) in st.cards.iter().enumerate() {
        let (mut gl, mut gs, mut avg, mut imps, mut extra) = (0usize, 0.0, 0.0, 0.0, 0usize);
        for i in 0..n {
            let x = st.tricks[ci][i] as i64;
            let decl_final = decl_won + if st.defending { left - x } else { x };
            let diff = score(decl_final) - base;
            let gain = if st.defending {
                -diff_to_imps(diff)
            } else {
                diff_to_imps(diff)
            } as f64;
            let ok = x >= need;
            if ok {
                gl += 1;
                gs += w(i);
            }
            if x > need {
                extra += 1;
            }
            avg += w(i) * x as f64;
            imps += w(i) * gain;
        }
        lines.push(CardLine {
            card: Card::from_code52(code),
            goal_layouts: gl,
            goal_share: gs / tw,
            avg_tricks: avg / tw,
            imps: imps / tw,
            extra_layouts: extra,
        });
    }
    let better = |a: &CardLine, b: &CardLine| {
        (a.imps - b.imps > 1e-9)
            || ((a.imps - b.imps).abs() <= 1e-9 && a.avg_tricks - b.avg_tricks > 1e-9)
    };
    let mut order = lines.clone();
    let mut sorted: Vec<CardLine> = Vec::new();
    for l in order.drain(..) {
        let pos = sorted
            .iter()
            .position(|s| better(&l, s))
            .unwrap_or(sorted.len());
        sorted.insert(pos, l);
    }
    let engine_line = sorted.iter().find(|l| l.card == engine_card).cloned();
    let top = sorted.first()?.clone();
    let (card, changed) = match &engine_line {
        Some(e) if top.imps - e.imps < 0.15 => (e.card, false),
        Some(_) => (top.card, true),
        None => (top.card, true),
    };
    let chosen = sorted.iter().find(|l| l.card == card)?.clone();
    let key = key_card(st, &chosen, need);
    let mut r = HintReport {
        seat: st.seat,
        defending: st.defending,
        contract: c,
        n,
        need,
        lines: sorted,
        engine_card,
        card,
        changed,
        key,
        text: String::new(),
        stats: st.clone(),
    };
    r.text = explain(b, st, &r);
    Some(r)
}

fn key_card(st: &HintStats, chosen: &CardLine, need: i64) -> Option<KeyCard> {
    let n = st.worlds.len();
    if st.hidden.len() != 2 {
        return None;
    }
    let ci = st.cards.iter().position(|&c| c == chosen.card.code52())?;
    let goal: Vec<bool> = (0..n).map(|i| st.tricks[ci][i] as i64 >= need).collect();
    let k = goal.iter().filter(|g| **g).count();
    if k == 0 || k == n {
        return None;
    }
    let (a, b) = (st.hidden[0], st.hidden[1]);
    let min_group = 3.max(n / 10);
    let mut best: Option<(f64, u8, u8)> = None;
    for pass in 0..2 {
        if best.is_some() {
            break;
        }
        for code in 0..52u8 {
            if pass == 0 && Card::from_code52(code).suit != chosen.card.suit {
                continue;
            }
            let (mut held, mut g_held, mut g_not) = (0usize, 0usize, 0usize);
            for i in 0..n {
                let has = st.worlds[i][a as usize] & (1u64 << code) != 0;
                let in_b = st.worlds[i][b as usize] & (1u64 << code) != 0;
                if !has && !in_b {
                    held = usize::MAX;
                    break;
                }
                if has {
                    held += 1;
                    g_held += goal[i] as usize;
                } else {
                    g_not += goal[i] as usize;
                }
            }
            if held == usize::MAX || held < min_group || n - held < min_group {
                continue;
            }
            let diff = (g_held as f64 / held as f64 - g_not as f64 / (n - held) as f64).abs();
            if diff < if pass == 0 { 0.15 } else { 0.2 } {
                continue;
            }
            let tie = 255 - (code % 13);
            if best
                .map(|(d, t, _)| diff > d + 1e-9 || ((diff - d).abs() <= 1e-9 && tie > t))
                .unwrap_or(true)
            {
                best = Some((diff, tie, code));
            }
        }
    }
    let (_, _, code) = best?;
    let mut cases = Vec::new();
    for &h in &[a, b] {
        let idx: Vec<usize> = (0..n)
            .filter(|&i| (st.worlds[i][a as usize] & (1u64 << code) != 0) == (h == a))
            .collect();
        let tw: f64 = idx.iter().map(|&i| st.weights[i]).sum();
        let tw = if tw > 0.0 { tw } else { idx.len() as f64 };
        let avg = |c: usize| {
            idx.iter()
                .map(|&i| st.weights[i] * st.tricks[c][i] as f64)
                .sum::<f64>()
                / tw
        };
        let best_other = (0..st.cards.len())
            .filter(|&c| c != ci)
            .map(|c| (c, avg(c)))
            .fold(None, |m: Option<(usize, f64)>, x| match m {
                Some(y) if y.1 >= x.1 - 1e-9 => Some(y),
                _ => Some(x),
            });
        cases.push(Case {
            holder: h,
            layouts: idx.len(),
            goal_layouts: idx.iter().filter(|&&i| goal[i]).count(),
            avg_tricks: avg(ci),
            best_other: best_other.map(|(c, v)| (Card::from_code52(st.cards[c]), v)),
        });
    }
    let b_case = cases.pop()?;
    let a_case = cases.pop()?;
    Some(KeyCard {
        card: Card::from_code52(code),
        cases: [a_case, b_case],
    })
}

fn role(b: &BoardState, st: &HintStats, s: Seat) -> String {
    if s == seat_partner(st.seat) {
        format!("{} (your partner)", seat_word(s))
    } else if Some(s) == b.contract.map(|c| c.declarer) {
        format!("{} (declarer)", seat_word(s))
    } else {
        seat_word(s).to_string()
    }
}

fn explain(b: &BoardState, st: &HintStats, r: &HintReport) -> String {
    let n = r.n;
    let (verb, noun, past) = if r.defending {
        ("beats", "beat", "beaten")
    } else {
        ("makes", "make", "made")
    };
    let cs = r.contract.to_str();
    let chosen = r.lines.iter().find(|l| l.card == r.card).unwrap();
    let me = card_sym(r.card);
    let mut t = String::new();
    if r.need <= 0 {
        t.push_str(&format!("The contract {cs} is already {past} for your side. {me} takes {:.1} more tricks on average over {n} sampled layouts{}.", chosen.avg_tricks, second_best(r)));
    } else {
        let need = format!(
            "your side needs {} more trick{} to {noun} {cs}",
            r.need,
            if r.need == 1 { "" } else { "s" }
        );
        let best_goal = r.lines.iter().map(|l| l.goal_layouts).max().unwrap_or(0);
        if chosen.goal_layouts == 0 && best_goal == 0 {
            t.push_str(&format!("No card {} {cs} in any of {n} sampled layouts ({need}); {me} is chosen because it takes the most tricks, {:.1} on average{}.", noun, chosen.avg_tricks, second_best(r)));
        } else if r.lines.iter().all(|l| l.goal_layouts == n) {
            t.push_str(&format!("Every card keeps {cs} {past} in all {n} sampled layouts ({need}); {me} is chosen because it takes the most tricks, {:.1} on average{}.", chosen.avg_tricks, second_best(r)));
        } else {
            t.push_str(&format!(
                "{me} {verb} {cs} in {} of {n} sampled layouts ({need}).",
                chosen.goal_layouts
            ));
            let share = chosen.goal_layouts as f64 / n.max(1) as f64;
            let pct = (share * 100.0).round() as i64;
            let margin = (1.96 * (share * (1.0 - share) / n.max(1) as f64).sqrt() * 100.0).ceil().max(1.0) as i64;
            t.push_str(&format!(" That is about {pct}% of the layouts consistent with what you have seen, give or take {margin} points (the layouts are a sample)."));
            if let Some(k) = &r.key {
                let kc = card_sym(k.card);
                t.push_str(&format!(" It depends on the {kc}:"));
                for (i, c) in k.cases.iter().enumerate() {
                    t.push_str(&format!(
                        "{} {} holds it in {} layouts, and {me} {verb} {cs} in {} of them{}",
                        if i == 0 { "" } else { ";" },
                        role(b, st, c.holder),
                        c.layouts,
                        c.goal_layouts,
                        if i == 1 { "." } else { "" }
                    ));
                }
                let mut costly = Vec::new();
                for c in &k.cases {
                    if let Some((o, v)) = c.best_other {
                        if v - c.avg_tricks >= 0.1 {
                            costly.push(format!("with {} holding it, {} would take {:.1} tricks on average against {:.1} for {me}", seat_word(c.holder), card_sym(o), v, c.avg_tricks));
                        }
                    }
                }
                if costly.is_empty() {
                    t.push_str(" No other card does clearly better in either case.");
                } else {
                    t.push_str(&format!(" But {}.", costly.join("; ")));
                }
            }
            let mut others: Vec<String> = Vec::new();
            for su in 0..4u8 {
                let best = r
                    .lines
                    .iter()
                    .filter(|l| l.card.suit == su && l.card != r.card)
                    .max_by(|a, b| {
                        a.goal_layouts
                            .cmp(&b.goal_layouts)
                            .then(b.card.rank.cmp(&a.card.rank))
                    });
                if let Some(l) = best {
                    others.push(format!("{} in {}", card_sym(l.card), l.goal_layouts));
                }
            }
            if !others.is_empty() {
                let max_other = r
                    .lines
                    .iter()
                    .filter(|l| l.card != r.card)
                    .map(|l| l.goal_layouts)
                    .max()
                    .unwrap_or(0);
                if max_other == 0 {
                    t.push_str(&format!(" No other card {verb} it in any layout."));
                } else {
                    t.push_str(&format!(
                        " The best card of each suit among the others {verb} it in: {} (of {n}).",
                        others.join(", ")
                    ));
                }
            }
            if chosen.extra_layouts > 0 && !r.defending {
                t.push_str(&format!(
                    " It also takes an overtrick in {} of the layouts.",
                    chosen.extra_layouts
                ));
            }
        }
    }
    if r.changed {
        let c = chosen.imps
            - r.lines
                .iter()
                .find(|l| l.card == r.engine_card)
                .map(|l| l.imps)
                .unwrap_or(0.0);
        t.push_str(&format!(" The ordinary search averages tricks and would play {}; when the contract decides the board {me} is worth {c:.1} IMPs more.", card_sym(r.engine_card)));
    }
    t.push_str(&format!(" Basis: {n} layouts of the hands you cannot see, each consistent with the bidding and the cards played, each solved with all four hands open."));
    t
}

fn second_best(r: &HintReport) -> String {
    match r.lines.iter().find(|l| l.card != r.card) {
        Some(l) => format!(" (next best {} {:.1})", card_sym(l.card), l.avg_tricks),
        None => String::new(),
    }
}
