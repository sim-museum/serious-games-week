// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::{evaluate, handtype, Card};

const ORDER: &str = "AKQJT98765432";

pub fn rank_char(c: Card) -> char {
    crate::cards::RANKS[c.rank() as usize] as char
}

pub fn rank_name(r: char) -> &'static str {
    match r {
        'A' => "Ace",
        'K' => "King",
        'Q' => "Queen",
        'J' => "Jack",
        'T' => "Ten",
        '9' => "Nine",
        '8' => "Eight",
        '7' => "Seven",
        '6' => "Six",
        '5' => "Five",
        '4' => "Four",
        '3' => "Three",
        _ => "Two",
    }
}

pub fn pos(r: char) -> usize {
    ORDER.find(r).unwrap_or(99)
}

pub fn start_name(h: &[Card]) -> String {
    if h.len() < 2 {
        return "unknown".into();
    }
    let (mut r1, mut r2) = (rank_char(h[0]), rank_char(h[1]));
    let (mut s1, mut s2) = (h[0].suit(), h[1].suit());
    if pos(r1) > pos(r2) {
        std::mem::swap(&mut r1, &mut r2);
        std::mem::swap(&mut s1, &mut s2);
    }
    if r1 == r2 {
        format!("pocket {}s", rank_name(r1))
    } else {
        format!("{}-{}{}", rank_name(r1), rank_name(r2), if s1 == s2 { " suited" } else { "" })
    }
}

fn counts(ranks: &[char]) -> Vec<(char, usize)> {
    let mut v: Vec<(char, usize)> = vec![];
    for &r in ranks {
        match v.iter_mut().find(|x| x.0 == r) {
            Some(x) => x.1 += 1,
            None => v.push((r, 1)),
        }
    }
    v
}

pub fn made_name(hole: &[Card], board: &[Card]) -> String {
    if hole.len() < 2 || board.is_empty() {
        return "no hand".into();
    }
    if hole.len() + board.len() < 5 {
        return "no hand".into();
    }
    let mut all = hole.to_vec();
    all.extend_from_slice(board);
    let category = handtype(evaluate(&all)).to_lowercase();
    let all_ranks: Vec<char> = all.iter().map(|&c| rank_char(c)).collect();
    let hole_ranks: Vec<char> = hole.iter().map(|&c| rank_char(c)).collect();
    let board_ranks: Vec<char> = board.iter().map(|&c| rank_char(c)).collect();
    let rc = counts(&all_ranks);
    let brc = counts(&board_ranks);
    let first_n = |n: usize| rc.iter().find(|x| x.1 >= n).map(|x| x.0);
    match category.as_str() {
        "straight flush" => "straight flush".into(),
        "quads" => first_n(4).map_or("four of a kind".into(), |q| format!("quads ({q}s)")),
        "full house" => {
            let trips = first_n(3);
            let pair = rc.iter().find(|x| x.1 >= 2 && Some(x.0) != trips).map(|x| x.0);
            match (trips, pair) {
                (Some(t), Some(p)) => format!("full house ({t}s full of {p}s)"),
                _ => "full house".into(),
            }
        }
        "flush" => "flush".into(),
        "straight" => "straight".into(),
        "trips" => {
            let trips = first_n(3);
            match trips {
                Some(t) if hole_ranks[0] == hole_ranks[1] && hole_ranks[0] == t => format!("set of {t}s"),
                Some(t) if brc.iter().find(|x| x.0 == t).map_or(0, |x| x.1) >= 2 => format!("trips ({t}s)"),
                _ => "three of a kind".into(),
            }
        }
        "two pair" => {
            let pairs: Vec<char> = rc.iter().filter(|x| x.1 >= 2).map(|x| x.0).collect();
            if hole_ranks.iter().any(|r| pairs.contains(r)) { "two pair".into() } else { "two pair (board)".into() }
        }
        "pair" => {
            let Some(p) = first_n(2) else { return "pair".into() };
            if hole_ranks[0] == hole_ranks[1] && hole_ranks[0] == p {
                if board_ranks.iter().all(|&b| pos(p) < pos(b)) {
                    return format!("overpair ({p}{p})");
                }
                return format!("pocket pair ({p}{p})");
            }
            if hole_ranks.contains(&p) && board_ranks.contains(&p) {
                let mut sb: Vec<char> = vec![];
                for &b in &board_ranks {
                    if !sb.contains(&b) {
                        sb.push(b);
                    }
                }
                sb.sort_by_key(|&r| pos(r));
                if p == sb[0] {
                    return format!("top pair ({p}s)");
                }
                if sb.len() > 1 && p == sb[1] {
                    return format!("second pair ({p}s)");
                }
                return format!("bottom pair ({p}s)");
            }
            "pair on board".into()
        }
        "high card" => {
            if board.len() < 5 {
                let mut suit_counts = [0usize; 4];
                for c in &all {
                    suit_counts[c.suit() as usize] += 1;
                }
                if hole.iter().any(|c| suit_counts[c.suit() as usize] == 4) {
                    return "flush draw".into();
                }
                let mut vals: Vec<usize> = all_ranks.iter().map(|&r| pos(r)).collect();
                vals.sort();
                vals.dedup();
                if vals.len() >= 4 && (0..vals.len() - 3).any(|i| vals[i + 3] - vals[i] <= 4) {
                    return "straight draw".into();
                }
            }
            let high = hole_ranks.iter().copied().min_by_key(|&r| pos(r)).unwrap();
            format!("{high}-high")
        }
        other => other.to_string(),
    }
}

pub fn preflop_category(h: &[Card]) -> String {
    if h.len() < 2 {
        return "unknown".into();
    }
    let (r1, r2) = (rank_char(h[0]), rank_char(h[1]));
    let suited = h[0].suit() == h[1].suit();
    let (v1, v2) = (pos(r1), pos(r2));
    if r1 == r2 {
        return match r1 {
            'A' | 'K' => "premium pair",
            'Q' | 'J' | 'T' => "high pair",
            '9' | '8' | '7' => "medium pair",
            _ => "small pair",
        }
        .into();
    }
    let high = v1.min(v2);
    let gap = v1.abs_diff(v2);
    if high <= 1 && gap <= 1 {
        if suited { "big slick" } else { "big slick offsuit" }
    } else if high <= 3 && gap <= 2 {
        if suited { "suited broadway" } else { "broadway" }
    } else if suited && gap == 1 {
        "suited connector"
    } else if suited && gap <= 2 {
        "suited one-gapper"
    } else if r1 == 'A' || r2 == 'A' {
        if suited { "suited ace" } else { "ace-rag" }
    } else if suited {
        "suited cards"
    } else {
        "offsuit junk"
    }
    .into()
}

pub fn card_impact(new_card: &str, board: &[String]) -> Option<String> {
    let nc: Vec<char> = new_card.chars().collect();
    let (rank, suit) = (nc[0], nc[1]);
    let suits: Vec<char> = board.iter().map(|c| c.chars().nth(1).unwrap()).collect();
    let ranks: Vec<char> = board.iter().map(|c| c.chars().next().unwrap()).collect();
    let mut v: Vec<String> = vec![];
    if suits.iter().filter(|&&s| s == suit).count() >= 3 {
        v.push(format!("possible flush completion in {suit}"));
    }
    if ranks[..ranks.len().saturating_sub(1)].contains(&rank) {
        v.push("paired the board".into());
    }
    if "AKQ".contains(rank) {
        v.push(format!("{rank} on board - could have hit someone"));
    }
    let mut vals: Vec<usize> = ranks.iter().map(|&r| pos(r)).collect();
    vals.sort();
    if let (Some(&hi), Some(&lo)) = (vals.last(), vals.first()) {
        if hi - lo <= 4 {
            v.push("straight possible".into());
        }
    }
    if v.is_empty() { None } else { Some(v.join(" | ")) }
}

pub fn explain_loss(loser: &[Card], winner: &[Card], board: &[Card]) -> String {
    if loser.is_empty() || winner.is_empty() {
        return "folded".into();
    }
    let ld = made_name(loser, board);
    let wd = made_name(winner, board);
    if ld.contains("pair") && wd.contains("pair") {
        return format!("outkicked - had {ld}");
    }
    if ld.contains("draw") {
        return format!("missed the {ld}");
    }
    let wr: Vec<char> = winner.iter().map(|&c| rank_char(c)).collect();
    if wr.contains(&rank_char(loser[0])) || wr.contains(&rank_char(loser[1])) {
        return format!("dominated - {ld} vs {wd}");
    }
    format!("lost with {ld} vs {wd}")
}

fn cards_text(h: &[Card]) -> String {
    h.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
}

pub fn round_half_even(x: f64) -> i64 {
    let f = x.floor();
    let d = x - f;
    if d == 0.5 {
        if (f as i64) % 2 == 0 { f as i64 } else { f as i64 + 1 }
    } else {
        x.round() as i64
    }
}

pub fn pct0(x: f64) -> String {
    format!("{}%", round_half_even(x * 100.0))
}

fn signed(net: i64) -> String {
    format!("{}${}", if net >= 0 { "+" } else { "-" }, net.abs())
}

pub fn winner_seats(w: &crate::window::Window, active: &[usize]) -> Vec<usize> {
    if active.len() > 1 {
        w.winner_nets.iter().filter_map(|(n, _)| w.g.players.iter().position(|p| p.name == *n)).collect()
    } else {
        active.to_vec()
    }
}

pub fn hand_interpretation_now(w: &crate::window::Window) -> String {
    hand_interpretation_lines_now(w).join("\n")
}

pub fn hand_interpretation_lines_now(w: &crate::window::Window) -> Vec<String> {
    let g = &w.g;
    let active: Vec<usize> = (0..g.players.len()).filter(|&i| g.players[i].active).collect();
    let winners = winner_seats(w, &active);
    let results: Option<Vec<String>> = (active.len() > 1).then(|| {
        active
            .iter()
            .map(|&i| {
                let mut c = g.players[i].hand.clone();
                c.extend(g.board.iter().copied());
                format!("{}: {}", g.players[i].name, handtype(evaluate(&c)))
            })
            .collect()
    });
    hand_interpretation_lines(w, &active, &winners, results.as_deref())
}

pub fn hand_interpretation(w: &crate::window::Window, active: &[usize], winners: &[usize], results: Option<&[String]>) -> String {
    hand_interpretation_lines(w, active, winners, results).join("\n")
}

pub fn hand_interpretation_lines(w: &crate::window::Window, active: &[usize], winners: &[usize], results: Option<&[String]>) -> Vec<String> {
    let g = &w.g;
    let mut humans: Vec<usize> = vec![0];
    for &s in &w.network_seats {
        if s < g.players.len() && !humans.contains(&s) {
            humans.push(s);
        }
    }
    let name = |i: usize| g.players[i].name.as_str();
    let start = |i: usize| g.starting_stacks.get(i).copied().unwrap_or(g.players[i].stack);
    let mut lines: Vec<String> = vec![];
    lines.push(format!("Hand #{} Analysis", g.hand_number));
    lines.push("-".repeat(40));
    lines.push("HOLE CARDS:".into());
    for p in &g.players {
        if !p.hand.is_empty() {
            lines.push(format!("  {}: {} ({})", p.name, cards_text(&p.hand), preflop_category(&p.hand)));
        }
    }
    lines.push(String::new());
    for &h in &humans {
        if !g.players[h].hand.is_empty() {
            lines.push(format!("{} held: {} ({})", name(h), start_name(&g.players[h].hand), cards_text(&g.players[h].hand)));
        }
    }
    let eq = |street: &str, who: &str| -> Option<f64> {
        w.street_equities.iter().find(|(s, _)| s == street).and_then(|(_, v)| v.iter().find(|(n, _)| n == who)).map(|(_, e)| *e)
    };
    let board_of = |street: &str| w.board_by_street.iter().find(|(s, _)| s == street).map(|(_, b)| b.clone());
    for street in ["Flop", "Turn", "River"] {
        let Some(bc) = board_of(street) else { continue };
        if street == "Flop" && bc.len() >= 3 {
            lines.push(format!("\n{street}: {}", cards_text(&bc[..3])));
            for &h in &humans {
                if let Some(e) = eq(street, name(h)) {
                    lines.push(format!("  {} equity: {}", name(h), pct0(e)));
                }
            }
            for &i in active {
                if !g.players[i].hand.is_empty() && !humans.contains(&i) {
                    lines.push(format!("  {}: {}", name(i), made_name(&g.players[i].hand, &bc[..3])));
                }
            }
        } else if street == "Turn" || street == "River" {
            let new_card = bc[bc.len() - 1].to_string();
            let prev_street = if street == "Turn" { "Flop" } else { "Turn" };
            lines.push(format!("\n{street}: {new_card}"));
            let bs: Vec<String> = bc.iter().map(|c| c.to_string()).collect();
            if let Some(ci) = card_impact(&new_card, &bs) {
                lines.push(format!("  {ci}"));
            }
            for &h in &humans {
                let Some(cur) = eq(street, name(h)) else { continue };
                let prev = eq(prev_street, name(h)).unwrap_or(cur);
                let delta = cur - prev;
                if delta > 0.15 {
                    lines.push(format!("  {} equity improved: {} \u{2192} {}", name(h), pct0(prev), pct0(cur)));
                } else if delta < -0.15 {
                    lines.push(format!("  {} equity dropped: {} \u{2192} {}", name(h), pct0(prev), pct0(cur)));
                } else {
                    lines.push(format!("  {} equity: {}", name(h), pct0(cur)));
                }
            }
        }
    }
    lines.push(String::new());
    lines.push("=".repeat(30));
    lines.push("SHOWDOWN RESULTS:".into());
    match results {
        Some(res) if !res.is_empty() => {
            for r in res {
                lines.push(format!("  {r}"));
            }
            lines.push(String::new());
            if !w.last_pot_breakdown.is_empty() {
                lines.push("POT BREAKDOWN:".into());
                for pot in &w.last_pot_breakdown {
                    let tag = if pot.uncalled { " (uncalled)" } else { "" };
                    lines.push(format!("  {}: ${} -> {}{tag}", pot.label, pot.amount, pot.winners.join(", ")));
                }
                lines.push(String::new());
            }
            if !winners.is_empty() {
                if winners.len() > 1 {
                    lines.push(format!("SPLIT/MULTI-POT: {} winners", winners.len()));
                    for &x in winners {
                        lines.push(format!("  {}: {}", name(x), signed(g.players[x].stack - start(x))));
                    }
                } else {
                    let x = winners[0];
                    lines.push(format!("WINNER: {} ({})", name(x), signed(g.players[x].stack - start(x))));
                }
                lines.push(String::new());
                lines.push("Analysis:".into());
                for &x in winners {
                    if !g.players[x].hand.is_empty() {
                        lines.push(format!("  {}: won with {}", name(x), made_name(&g.players[x].hand, &g.board)));
                    }
                }
                for &i in active {
                    if !winners.contains(&i) && !g.players[i].hand.is_empty() {
                        lines.push(format!("  {}: {}", name(i), explain_loss(&g.players[i].hand, &g.players[winners[0]].hand, &g.board)));
                    }
                }
                for &h in &humans {
                    let hn = if g.players[h].hand.is_empty() { "no hand".to_string() } else { start_name(&g.players[h].hand) };
                    if winners.contains(&h) {
                        lines.push(format!("  {} WON with {hn}!", name(h)));
                    } else if active.contains(&h) {
                        lines.push(format!("  {} lost with {hn}", name(h)));
                    } else if !g.players[h].hand.is_empty() {
                        lines.push(format!("  {} folded {hn}", name(h)));
                    }
                }
            }
        }
        _ => {
            if let Some(&x) = winners.first() {
                lines.push(format!("{} wins {} uncontested", name(x), signed(g.players[x].stack - start(x))));
            }
        }
    }
    lines
}

pub fn made_hands_by_street(w: &crate::window::Window) -> serde_json::Value {
    let mut out = serde_json::Map::new();
    for street in ["Preflop", "Flop", "Turn", "River"] {
        let board = w.board_by_street.iter().find(|(s, _)| s == street).map(|(_, b)| b.clone()).unwrap_or_default();
        let mut m = serde_json::Map::new();
        for p in &w.g.players {
            if p.hand.is_empty() {
                continue;
            }
            if street == "Preflop" {
                m.insert(p.name.clone(), preflop_category(&p.hand).into());
            } else if !board.is_empty() {
                m.insert(p.name.clone(), made_name(&p.hand, &board).into());
            }
        }
        out.insert(street.into(), serde_json::Value::Object(m));
    }
    serde_json::Value::Object(out)
}

pub fn position_for_seat(g: &crate::game::Game, seat: usize) -> &'static str {
    let n = g.players.len();
    let dealer = g.dealer_idx;
    let sb = (dealer + 1) % n;
    let bb = (dealer + 2) % n;
    let mut utg = (bb + 1) % n;
    while !g.players[utg].active && utg != bb {
        utg = (utg + 1) % n;
    }
    let mut co = (dealer + n - 1) % n;
    while !g.players[co].active && co != dealer {
        co = (co + n - 1) % n;
    }
    if seat == dealer {
        "BTN"
    } else if seat == sb {
        "SB"
    } else if seat == bb {
        "BB"
    } else if seat == utg {
        "UTG"
    } else if seat == co {
        "CO"
    } else {
        "MP"
    }
}

pub fn tom_advice(g: &crate::game::Game, seat: usize, player_name: &str, street: &str) -> String {
    let p = &g.players[seat];
    let hand = if p.hand.is_empty() { "(not dealt)".to_string() } else { cards_text(&p.hand) };
    let board = if g.board.is_empty() { "\u{2014}".to_string() } else { cards_text(&g.board) };
    let pot = g.pot;
    let to_call = (g.current_bet - p.bet_in_round).max(0);
    let mut lines = vec![
        format!("Hi {player_name} \u{2014} advice for seat {}:", seat + 1),
        format!("  Your hand: {hand}"),
        format!("  Street: {street}   Position: {}", position_for_seat(g, seat)),
        format!("  Pot: ${pot}   To call: ${to_call}"),
        format!("  Board: {board}"),
    ];
    if to_call <= 0 && street != "Preflop" {
        lines.push("  No bet to face. Consider checking or betting for value if ahead.".into());
    } else if to_call > 0 && pot > 0 {
        let odds = to_call as f64 / (pot + to_call) as f64 * 100.0;
        lines.push(format!("  Pot odds \u{2248} {:.1}%. Call only with equity beating that.", odds));
    }
    lines.join("\n")
}
