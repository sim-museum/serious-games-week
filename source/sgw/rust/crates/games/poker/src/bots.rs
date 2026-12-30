// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::equity::{calc_equity_hidden, calc_equity_perfect};
use crate::game::Game;
use crate::rng::PyRandom;

fn int(x: f64) -> i64 {
    x as i64
}

#[derive(Clone, Copy)]
enum Size {
    Fixed(f64),
    Range(f64, f64),
    Spr,
}

#[derive(Clone, Copy)]
enum Orelse {
    Call,
    Margin(f64),
}

struct Rung {
    hu: f64,
    p: Option<f64>,
    slow: Option<f64>,
    size: Size,
    min: Option<i64>,
    cond: bool,
    orelse: Orelse,
}

struct Bluff {
    p: f64,
    eq: f64,
    size: f64,
    min: i64,
}

struct Row {
    cap: Option<i64>,
    fold_first: Option<f64>,
    fold_below: Option<f64>,
    shared: bool,
    ladder: Vec<Rung>,
    tail: Option<f64>,
    bluff: Option<Bluff>,
}

fn rung(hu: f64, p: Option<f64>, slow: Option<f64>, size: Size, min: Option<i64>, cond: bool, orelse: Orelse) -> Rung {
    Rung { hu, p, slow, size, min, cond, orelse }
}

fn style_row(style: &str) -> Option<Row> {
    let base = Row { cap: None, fold_first: None, fold_below: None, shared: false, ladder: vec![], tail: None, bluff: None };
    use Orelse::*;
    use Size::*;
    Some(match style {
        "tight" => Row {
            fold_first: Some(0.15),
            ladder: vec![rung(0.75, None, None, Fixed(0.75), None, false, Call)],
            ..base
        },
        "loose" => Row { fold_first: Some(-0.05), ..base },
        "station" => Row { fold_below: Some(0.08), ..base },
        "aggressive" => Row {
            cap: Some(4),
            shared: true,
            ladder: vec![
                rung(0.80, None, None, Range(0.9, 1.1), Some(2), false, Call),
                rung(0.50, Some(0.85), None, Range(0.6, 0.95), Some(2), false, Call),
                rung(0.25, Some(0.35), None, Range(0.5, 0.75), Some(2), false, Margin(0.02)),
            ],
            tail: Some(0.0),
            ..base
        },
        "optimal" => Row {
            cap: Some(3),
            ladder: vec![
                rung(0.80, None, None, Fixed(0.8), None, false, Call),
                rung(0.60, None, None, Fixed(0.5), None, false, Call),
            ],
            tail: Some(0.0),
            ..base
        },
        "shark" => Row {
            cap: Some(4),
            ladder: vec![
                rung(0.85, None, Some(0.25), Spr, Some(2), false, Call),
                rung(0.70, Some(0.66), None, Fixed(0.75), Some(2), false, Call),
                rung(0.55, Some(0.5), None, Fixed(0.5), Some(1), true, Call),
            ],
            tail: Some(0.04),
            bluff: Some(Bluff { p: 0.12, eq: 0.20, size: 0.55, min: 1 }),
            ..base
        },
        _ => return None,
    })
}

pub fn calculate_current_stats(g: &Game, seat: usize, god: bool, rng: &mut PyRandom) -> (f64, f64, i64) {
    let p = &g.players[seat];
    let to_call = (g.current_bet - p.bet_in_round).max(0);
    let total_pot = g.pot;
    let pot_odds = if total_pot + to_call > 0 { to_call as f64 / (total_pot + to_call) as f64 } else { 0.0 };
    let equity = if god && p.style == "human" {
        let villains: Vec<Vec<crate::cards::Card>> =
            g.players.iter().enumerate().filter(|(j, q)| *j != seat && q.active).map(|(_, q)| q.hand.clone()).collect();
        calc_equity_perfect(&p.hand, &villains, &g.board, 500, rng)
    } else {
        let n = g.players.iter().enumerate().filter(|(j, q)| *j != seat && q.active).count();
        calc_equity_hidden(&p.hand, &g.board, 400, n.max(1), rng)
    };
    (equity, pot_odds, to_call)
}

pub fn stats_block(g: &Game, rng: &mut PyRandom) -> String {
    let mut s = String::from("  [STATS]\n");
    for i in 0..g.players.len() {
        let p = &g.players[i];
        if p.active && !p.hand.is_empty() {
            let (equity, pot_odds, _) = calculate_current_stats(g, i, true, rng);
            let cards: Vec<String> = p.hand.iter().map(|c| c.to_string()).collect();
            s.push_str(&format!(
                "    {:<15} Cards: {}  Equity: {:.1}%  PotOdds: {:.1}%\n",
                p.name,
                cards.join(" "),
                equity * 100.0,
                pot_odds * 100.0
            ));
        }
    }
    s
}

pub fn real_bot(g: &mut Game, seat: usize, rng: &mut PyRandom) -> (char, i64) {
    let (action, mut amount) = style_action(g, seat, rng);
    if action == 'r' {
        amount = commit_rule(g, seat, amount);
    }
    (action, amount)
}

pub(crate) fn commit_rule(g: &Game, seat: usize, amount: i64) -> i64 {
    let p = &g.players[seat];
    let bb = g.bb_amount();
    let to_call = (g.current_bet - p.bet_in_round).max(0);
    let chips = amount.max(to_call);
    if chips >= p.stack {
        return p.stack;
    }
    let start = p.stack + p.total_invested;
    if p.stack - chips < 4 * bb || (p.total_invested + chips) as f64 >= 0.4 * start as f64 {
        return p.stack;
    }
    chips
}

fn style_action(g: &mut Game, seat: usize, rng: &mut PyRandom) -> (char, i64) {
    g.players[seat].actions_this_round += 1;
    let (equity, pot_odds, to_call) = calculate_current_stats(g, seat, false, rng);
    let hu_equity = if !g.players[seat].hand.is_empty() {
        let n_opp = 1;
        calc_equity_hidden(&g.players[seat].hand, &g.board, 200, n_opp, rng)
    } else {
        equity
    };
    let p = &g.players[seat];
    let stack = p.stack;
    let pot_i = g.pot;
    if to_call as f64 > stack as f64 * 0.25 && equity < 0.60 {
        return ('f', 0);
    }
    let style = p.style.clone();
    if let Some(row) = style_row(&style) {
        return table_action(g, seat, &row, equity, hu_equity, pot_odds, to_call, rng);
    }
    let bb = g.bb_amount();
    let pot = pot_i.max(1);
    let actions = p.actions_this_round;
    let opps: Vec<&crate::game::Player> =
        g.players.iter().enumerate().filter(|(j, q)| *j != seat && q.active).map(|(_, q)| q).collect();
    match style.as_str() {
        "exploit" => {
            if actions > 4 {
                return ('c', 0);
            }
            let tight_n = opps.iter().filter(|q| q.style == "tight").count();
            let loose_n = opps.iter().filter(|q| q.style == "loose" || q.style == "station").count();
            let aggro_n = opps.iter().filter(|q| q.style == "aggressive").count();
            let steal_freq = if tight_n > loose_n { 0.28 } else { 0.10 };
            let value_bet_size = if loose_n > 0 { 0.85 } else { 0.65 };
            let slowplay = aggro_n > 0;
            let potf = pot as f64;
            if hu_equity > 0.80 {
                if slowplay && rng.random() < 0.5 {
                    return ('c', 0);
                }
                let bet = int(potf * value_bet_size);
                return ('r', bet.max(to_call + 2 * bb));
            }
            if hu_equity > 0.60 {
                if slowplay && to_call > 0 {
                    return ('c', 0);
                }
                let bet = int(potf * (value_bet_size * 0.7));
                return ('r', bet.max(to_call + bb));
            }
            if equity >= pot_odds + 0.03 {
                return ('c', 0);
            }
            if to_call == 0 && rng.random() < steal_freq {
                let bet = int(potf * 0.5);
                return ('r', bet.max(2 * bb));
            }
            if to_call == 0 {
                return ('c', 0);
            }
            ('f', 0)
        }
        "icm" => {
            let potf = pot as f64;
            let spr = stack as f64 / potf;
            if spr < 3.0 && stack <= 25 * bb {
                if hu_equity >= 0.55 {
                    return ('r', stack + to_call);
                }
                if to_call > 0 {
                    return ('f', 0);
                }
                return ('c', 0);
            }
            if hu_equity > 0.80 {
                return ('r', int(potf * 0.8));
            }
            if hu_equity > 0.60 {
                return ('r', int(potf * 0.5));
            }
            if equity >= pot_odds + 0.03 {
                return ('c', 0);
            }
            ('f', 0)
        }
        "tom" => {
            if actions > 3 {
                return ('c', 0);
            }
            let tight_o = opps.iter().filter(|q| q.style == "tight").count();
            let loose_o = opps.iter().filter(|q| q.style == "loose").count();
            let aggro_o = opps.iter().filter(|q| q.style == "aggressive").count();
            let potf = pot_i as f64;
            let mut adjusted_hu = hu_equity;
            if tight_o > 0 && to_call as f64 > potf * 0.5 {
                adjusted_hu *= 0.8;
            }
            if loose_o > 0 && hu_equity > 0.6 {
                adjusted_hu *= 1.1;
            }
            let mut adj_eq_call = equity;
            if aggro_o > 0 && to_call > 0 && equity > 0.35 {
                let alt = pot_odds + 0.05;
                adj_eq_call = if alt > equity { alt } else { equity };
            }
            if adjusted_hu > 0.75 {
                return ('r', int(potf * 0.75));
            } else if adjusted_hu > 0.55 {
                if rng.random() < 0.3 {
                    return ('r', int(potf * 0.5));
                }
                return ('c', 0);
            } else if adj_eq_call >= pot_odds {
                return ('c', 0);
            }
            if rng.random() < 0.15 && (to_call as f64) < potf * 0.3 && hu_equity > 0.35 {
                return ('r', int(potf * 0.6));
            }
            ('f', 0)
        }
        _ => ('c', 0),
    }
}

#[allow(clippy::too_many_arguments)]
fn table_action(
    g: &Game,
    seat: usize,
    row: &Row,
    equity: f64,
    hu_equity: f64,
    pot_odds: f64,
    to_call: i64,
    rng: &mut PyRandom,
) -> (char, i64) {
    let p = &g.players[seat];
    if let Some(cap) = row.cap {
        if p.actions_this_round > cap {
            return ('c', 0);
        }
    }
    if let Some(ff) = row.fold_first {
        if equity < pot_odds + ff {
            return ('f', 0);
        }
    }
    if let Some(fb) = row.fold_below {
        if equity < fb && to_call > 0 {
            return ('f', 0);
        }
    }
    let bb = g.bb_amount();
    let pot = g.pot.max(1);
    let potf = pot as f64;
    let shared = if row.shared { Some(rng.random()) } else { None };
    let chance = |pr: f64, rng: &mut PyRandom| -> bool { shared.unwrap_or_else(|| rng.random()) < pr };
    let stack = p.stack;
    let raise_by = |size: Size, min: Option<i64>, rng: &mut PyRandom| -> (char, i64) {
        let frac = match size {
            Size::Spr => {
                if stack as f64 / potf > 2.0 {
                    1.0
                } else {
                    0.7
                }
            }
            Size::Range(a, b) => rng.uniform(a, b),
            Size::Fixed(f) => f,
        };
        let bet = int(potf * frac);
        ('r', match min {
            None => bet,
            Some(m) => bet.max(to_call + m * bb),
        })
    };
    for r in &row.ladder {
        if hu_equity <= r.hu {
            continue;
        }
        if let Some(slow) = r.slow {
            if rng.random() < slow {
                return ('c', 0);
            }
        }
        let mut ok = true;
        if let Some(pr) = r.p {
            ok = chance(pr, rng);
        }
        if ok && r.cond && !((to_call as f64) < potf * 0.4) {
            ok = false;
        }
        if ok {
            return raise_by(r.size, r.min, rng);
        }
        return match r.orelse {
            Orelse::Call => ('c', 0),
            Orelse::Margin(m) => {
                if equity >= pot_odds + m {
                    ('c', 0)
                } else {
                    ('f', 0)
                }
            }
        };
    }
    match row.tail {
        None => return ('c', 0),
        Some(t) => {
            if equity >= pot_odds + t {
                return ('c', 0);
            }
        }
    }
    if let Some(bl) = &row.bluff {
        if (to_call as f64) < potf * 0.4 && equity > bl.eq && rng.random() < bl.p {
            return raise_by(Size::Fixed(bl.size), Some(bl.min), rng);
        }
        if to_call == 0 {
            return ('c', 0);
        }
    }
    ('f', 0)
}

pub const DEFAULT_BOT_LINEUP: [(&str, &str); 5] = [
    ("Tight Tim", "tight"),
    ("Loose Bruce", "loose"),
    ("Aggro Angela", "aggressive"),
    ("Sharkey Steve", "shark"),
    ("Fluid Fiona", "tom"),
];

pub fn make_random_bot_lineup(rng: &mut PyRandom) -> Vec<(&'static str, &'static str)> {
    let mut pool: Vec<(&str, &str)> = DEFAULT_BOT_LINEUP.to_vec();
    rng.shuffle(&mut pool);
    pool
}
