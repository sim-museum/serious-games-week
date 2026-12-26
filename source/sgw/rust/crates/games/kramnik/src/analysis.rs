// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai::{book, strip_checks};
use crate::rules::*;
use crate::uci_engine::EngineEnv;
use iq_engine::UciProc;

pub const ADV: i32 = 100;
pub const EVEN: i32 = 50;
pub const BLUNDER: i32 = 300;
pub const MATE: i32 = 10000;
pub const DECIDED: i32 = 1000;

fn uci_text(m: &Move) -> String {
    crate::fen::uci_of(m)
}

pub fn evaluate_game(
    env: &EngineEnv,
    uci_moves: &[String],
    nodes: u32,
    mut progress: Option<&mut dyn FnMut(usize, usize)>,
    mut cancel: Option<&mut dyn FnMut() -> bool>,
) -> Result<Option<Vec<i32>>, String> {
    let mut p = UciProc::spawn(&env.binary, &[], &env.extra_env).map_err(|e| e.to_string())?;
    let r = (|| -> Result<Option<Vec<i32>>, String> {
        let e = |x: std::io::Error| x.to_string();
        for c in ["uci".to_string(), format!("setoption name VariantPath value {}", env.variants), "setoption name UCI_Variant value kramnik".to_string(), "isready".to_string()] {
            p.send(&c).map_err(e)?;
        }
        p.wait("readyok").map_err(|_| "engine ended".to_string())?;
        let (mut b, mut turn, mut ep, mut out) = (init_board(), Color::W, None, vec![]);
        for i in 0..=uci_moves.len() {
            if let Some(c) = cancel.as_mut() {
                if c() {
                    return Ok(None);
                }
            }
            let v = if legal_moves(&b, turn, ep).is_empty() {
                if in_check(&b, turn) { if turn == Color::W { -MATE } else { MATE } } else { 0 }
            } else {
                let pos = if i > 0 { format!("position startpos moves {}", uci_moves[..i].join(" ")) } else { "position startpos".to_string() };
                p.send(&pos).map_err(e)?;
                p.send(&format!("go nodes {nodes}")).map_err(e)?;
                let mut score = 0;
                while let Some(line) = p.read_line() {
                    if line.starts_with("info") && line.contains(" score ") {
                        let t: Vec<&str> = line.split_whitespace().collect();
                        let k = t.iter().position(|x| *x == "score").unwrap();
                        match t.get(k + 1) {
                            Some(&"cp") => score = t.get(k + 2).and_then(|x| x.parse().ok()).unwrap_or(score),
                            Some(&"mate") => {
                                if let Some(n) = t.get(k + 2).and_then(|x| x.parse::<i32>().ok()) {
                                    score = (MATE - n.abs()) * if n > 0 { 1 } else { -1 };
                                }
                            }
                            _ => {}
                        }
                    } else if line.starts_with("bestmove") {
                        break;
                    }
                }
                if turn == Color::W { score } else { -score }
            };
            out.push(v);
            if let Some(pr) = progress.as_mut() {
                pr(i, uci_moves.len());
            }
            if i < uci_moves.len() {
                let m = legal_moves(&b, turn, ep).into_iter().find(|m| uci_text(m) == uci_moves[i]).ok_or("illegal move in the game")?;
                b = apply_move(&b, &m);
                ep = ep_after(&m);
                turn = turn.opp();
            }
        }
        Ok(Some(out))
    })();
    p.quit(3);
    r
}

pub fn blunders(evals: &[i32]) -> Vec<(usize, i32)> {
    let mut out = vec![];
    for i in 1..evals.len() {
        let mover_white = i % 2 == 1;
        let (before, after) = (evals[i - 1].clamp(-DECIDED, DECIDED), evals[i].clamp(-DECIDED, DECIDED));
        let loss = if mover_white { before - after } else { after - before };
        if loss >= BLUNDER && before.abs() < DECIDED {
            out.push((i, loss));
        }
    }
    out
}

pub fn classify(evals: &[i32], result: f64) -> &'static str {
    let even = evals.iter().filter(|v| v.abs() < EVEN).count() as f64 / evals.len().max(1) as f64;
    let (white_adv, black_adv) = (evals.iter().any(|&v| v >= ADV), evals.iter().any(|&v| v <= -ADV));
    let decisive = result == 0.0 || result == 1.0;
    if decisive {
        let sign = if result == 1.0 { 1 } else { -1 };
        let w: Vec<i32> = evals.iter().map(|v| sign * v).collect();
        for (ply, _) in blunders(evals) {
            let loser_moved = (ply % 2 == 1) != (result == 1.0);
            if loser_moved && w[ply - 1].abs() <= ADV && w[ply..].iter().all(|&x| x > ADV) {
                return "Blunder";
            }
        }
        if *w.iter().min().unwrap() > -ADV {
            return "Dominated";
        }
    }
    if white_adv && black_adv {
        return "Disputed";
    }
    if even > 0.4 {
        "Balanced"
    } else if decisive {
        "Dominated"
    } else {
        "Balanced"
    }
}

pub fn gm_plies(sans: &[String]) -> usize {
    let bk = book();
    let mut n = 0;
    for (i, san) in sans.iter().enumerate() {
        let key = sans[..i].iter().map(|s| strip_checks(s)).collect::<Vec<_>>().join(" ");
        if bk.get(&key).map_or(false, |m| m.contains_key(&strip_checks(san))) {
            n += 1;
        } else {
            break;
        }
    }
    n
}

pub fn suggest_opponent(people: &[(String, i64)], current: &str, my_rating: i64, score: f64) -> Option<usize> {
    let target = my_rating + if score == 1.0 { 100 } else if score == 0.0 { -100 } else { 0 };
    let mut best: Option<(usize, i64)> = None;
    for (i, (name, rating)) in people.iter().enumerate() {
        if name == current {
            continue;
        }
        let d = (rating - target).abs();
        if best.map_or(true, |(_, bd)| d < bd) {
            best = Some((i, d));
        }
    }
    best.map(|(i, _)| i)
}

pub fn band(my_rating: i64, opp_rating: i64) -> &'static str {
    let gap = opp_rating - my_rating;
    if gap <= -300 {
        "much weaker"
    } else if gap <= -100 {
        "weaker"
    } else if gap < 100 {
        "even"
    } else if gap < 300 {
        "stronger"
    } else {
        "much stronger"
    }
}

pub fn verdict(band: &str, outcome: &str) -> &'static str {
    match (band, outcome) {
        ("much weaker", "win") => "the result your rating expects",
        ("much weaker", "draw") => "a costly draw for you",
        ("much weaker", "loss") => "a real setback",
        ("weaker", "win") => "a sound win",
        ("weaker", "draw") => "half a point dropped",
        ("weaker", "loss") => "an upset against you",
        ("even", "win") => "a good win against an equal",
        ("even", "draw") => "a fair share of the point",
        ("even", "loss") => "a loss to an equal",
        ("stronger", "win") => "a win above your rating",
        ("stronger", "draw") => "a useful draw",
        ("stronger", "loss") => "no shame against a stronger player",
        ("much stronger", "win") => "an upset in your favour",
        ("much stronger", "draw") => "an excellent draw",
        ("much stronger", "loss") => "the expected result",
        _ => panic!("unknown band/outcome"),
    }
}

pub fn comment_texts(kind: &str, outcome: &str) -> Option<[&'static str; 3]> {
    Some(match (kind, outcome) {
        ("Blunder", "win") => [
            "{opp} let the game slip with one bad move and you took it: {verdict}.",
            "One mistake by {opp} decided it, and you made it count: {verdict}.",
            "The game turned on a single error by {opp}; you converted it. {Verdict}.",
        ],
        ("Blunder", "loss") => [
            "One move threw away a level game against {opp}: {verdict}.",
            "You held {opp} until a single error; it was enough. {Verdict}.",
            "A level game, lost to one bad move against {opp}: {verdict}.",
        ],
        ("Dominated", "win") => [
            "You were never worse against {opp}: {verdict}.",
            "From the opening on you had the better of {opp}: {verdict}.",
            "A clean game: {opp} never got a foothold. {Verdict}.",
        ],
        ("Dominated", "loss") => [
            "{opp} kept the upper hand from start to finish: {verdict}.",
            "You never got level against {opp}: {verdict}.",
            "{opp} controlled the whole game: {verdict}.",
        ],
        ("Disputed", "win") => [
            "The advantage changed hands, and you had it last: {verdict}.",
            "A fight in which {opp} was ahead at times; you came out on top. {Verdict}.",
            "Both sides had their chances against {opp}; yours counted. {Verdict}.",
        ],
        ("Disputed", "draw") => [
            "Both sides were ahead at some point, and it ended level: {verdict}.",
            "A swinging game against {opp} that came back to equality: {verdict}.",
            "Chances for both, and a draw at the end: {verdict}.",
        ],
        ("Disputed", "loss") => [
            "You were ahead against {opp} at one point, but not at the end: {verdict}.",
            "A game of swings that {opp} won: {verdict}.",
            "Chances for both, and {opp} took the last one: {verdict}.",
        ],
        ("Balanced", "win") => [
            "A long, even game against {opp}, decided late in your favour: {verdict}.",
            "Little separated you and {opp} for most of the game; you found the difference. {Verdict}.",
            "A quiet game that you edged: {verdict}.",
        ],
        ("Balanced", "draw") => [
            "An even game against {opp} from start to finish: {verdict}.",
            "Neither side got much against {opp}: {verdict}.",
            "A quiet, level game: {verdict}.",
        ],
        ("Balanced", "loss") => [
            "A mostly even game against {opp} that slipped away late: {verdict}.",
            "Little separated you and {opp} until the end; it went their way. {Verdict}.",
            "A quiet game that {opp} edged: {verdict}.",
        ],
        _ => return None,
    })
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn fill(text: &str, opp: &str, verdict: &str) -> String {
    let mut cap = verdict.to_string();
    if let Some(c) = cap.chars().next() {
        cap = c.to_uppercase().collect::<String>() + &verdict[c.len_utf8()..];
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if let Some(r) = rest.strip_prefix("{opp}") {
            out.push_str(opp);
            rest = r;
        } else if let Some(r) = rest.strip_prefix("{verdict}") {
            out.push_str(verdict);
            rest = r;
        } else if let Some(r) = rest.strip_prefix("{Verdict}") {
            out.push_str(&cap);
            rest = r;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

pub fn comment(kind: &str, my_score: f64, my_rating: i64, opp_rating: i64, opp: &str, sans: &[String]) -> String {
    let outcome = if my_score == 1.0 { "win" } else if my_score == 0.5 { "draw" } else if my_score == 0.0 { "loss" } else { panic!("score") };
    let kind = if comment_texts(kind, outcome).is_none() { "Balanced" } else { kind };
    let v = verdict(band(my_rating, opp_rating), outcome);
    let text = comment_texts(kind, outcome).unwrap()[(crc32(sans.join(" ").as_bytes()) % 3) as usize];
    fill(text, opp, v)
}

pub fn summary(evals: &[i32], result: f64, sans: &[String], white: &str, black: &str) -> (&'static str, String) {
    let kind = classify(evals, result);
    let who = if result == 1.0 { format!("{white} won") } else if result == 0.0 { format!("{black} won") } else { "Drawn".to_string() };
    let mut lines = vec![format!("{who} in {} moves. Game type: {kind}.", (sans.len() + 1) / 2)];
    let bl = blunders(evals);
    if !bl.is_empty() {
        let mut by_loss = bl.clone();
        by_loss.sort_by_key(|x| -x.1);
        let mut worst: Vec<(usize, i32)> = by_loss.into_iter().take(3).collect();
        worst.sort();
        let parts: Vec<String> = worst
            .iter()
            .map(|&(ply, loss)| format!("{}{} {} (-{:.1})", (ply + 1) / 2, if ply % 2 == 1 { "." } else { "..." }, sans[ply - 1], loss as f64 / 100.0))
            .collect();
        lines.push(format!("Costliest moves: {}.", parts.join(", ")));
    }
    let g = gm_plies(sans);
    lines.push(if g > 0 { format!("Opening: followed grandmaster games for {g} plies.") } else { "Opening: left grandmaster practice at once.".to_string() });
    (kind, lines.join(" "))
}
