// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::{json, Value};

use crate::client::Request;

#[derive(Clone, Debug, PartialEq)]
pub struct LineBrief {
    pub moves: Vec<String>,
    pub allowed: Vec<String>,
    pub facts: Vec<String>,
}

pub const JUDGING: &[&str] = &[
    "should", "instead", "better", "best", "worse", "worst", "mistake", "mistakes", "blunder", "blunders", "winning",
    "losing", "advantage", "advantageous", "evaluation", "recommend", "recommended", "inaccuracy", "excellent",
    "brilliant", "dubious", "strongest", "weakest", "accurate", "inaccurate", "optimal", "correct", "incorrect",
];

pub const SYSTEM: &str = "You describe engine lines for a club-level player. The engine already chose the moves and \
judged them. You do not play the game and you are not an expert: use only the facts given. For each line write one \
or two plain sentences that say what the line is trying to do. Do not suggest other moves, do not name any move or \
square that is not in that line, do not give scores or numbers, and do not say whether a move is good or bad.";

pub fn request(game: &str, position: &str, lines: &[LineBrief]) -> Request {
    let mut p = format!("Game: {game}.\nPosition: {position}\n\n");
    for (i, l) in lines.iter().enumerate() {
        p.push_str(&format!("Line {}: {}\n", i + 1, l.moves.join(" ")));
        for f in &l.facts {
            p.push_str(&format!("- {f}\n"));
        }
        p.push('\n');
    }
    p.push_str(
        "For every line, give its number and one or two plain sentences on its purpose (what it attacks, wins, \
defends, builds or prepares), using only the facts above. Plain international English, no idioms.",
    );
    let schema = json!({
        "type": "object",
        "properties": {"lines": {"type": "array", "items": {"type": "object",
            "properties": {"line": {"type": "integer", "minimum": 1}, "purpose": {"type": "string"}},
            "required": ["line", "purpose"]}}},
        "required": ["lines"]
    });
    Request::new(p, schema).with_system(SYSTEM)
}

pub fn accept(answer: &Value, lines: &[LineBrief], looks_like_move: &dyn Fn(&str) -> bool) -> Vec<Option<String>> {
    let mut out = vec![None; lines.len()];
    for item in answer["lines"].as_array().into_iter().flatten() {
        let (Some(n), Some(text)) = (item["line"].as_u64(), item["purpose"].as_str()) else { continue };
        let Some(i) = (n as usize).checked_sub(1).filter(|&i| i < lines.len()) else { continue };
        if out[i].is_none() {
            out[i] = check(text, &lines[i], looks_like_move);
        }
    }
    out
}

pub const MAX_CHARS: usize = 320;
pub const KEEP_SENTENCES: usize = 2;
pub const KEEP_CHARS: usize = 240;
pub const ASK_LENGTH: &str = "one or two short sentences, at most 40 words in all, in plain chess terms; write moves without \
move numbers (Nc6, not 9...Nc6)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reject {
    Empty,
    TooLong,
    Judging(String),
    Score(String),
    Number(String),
    Outside(String),
}

pub fn strip_move_numbers(text: &str, looks_like_move: &dyn Fn(&str) -> bool) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    for (k, w) in words.iter().enumerate() {
        let digits = w.chars().take_while(|c| c.is_ascii_digit()).count();
        let dots = w[digits..].chars().take_while(|&c| c == '.' || c == '\u{2026}').count();
        if digits > 0 && dots > 0 {
            let rest: String = w[digits..].chars().skip(dots).collect();
            if rest.is_empty() {
                let next = words.get(k + 1).map(|n| n.trim_matches(|c: char| !c.is_alphanumeric() && c != '+' && c != '#' && c != '='));
                if next.is_some_and(|n| looks_like_move(n.trim_end_matches(['+', '#']))) {
                    continue;
                }
            } else if rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
                out.push(rest);
                continue;
            }
        }
        out.push(w.to_string());
    }
    out.join(" ")
}

fn sentences(t: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let chars: Vec<char> = t.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        cur.push(c);
        if matches!(c, '.' | '!' | '?') && chars.get(i + 1).is_some_and(|n| *n == ' ') {
            out.push(cur.trim().to_string());
            cur.clear();
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn sentence_ok(t: &str, line: &LineBrief, looks_like_move: &dyn Fn(&str) -> bool) -> Result<(), Reject> {
    let norm = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '+' && c != '=' && c != '#').to_string();
    let bare = |w: &str| w.trim_end_matches(['+', '#', '!', '?']).to_string();
    let allowed: Vec<String> = line.allowed.iter().map(|a| bare(a).to_lowercase()).collect();
    for raw in t.split_whitespace() {
        let w = norm(raw);
        if w.is_empty() {
            continue;
        }
        let lw = w.to_lowercase();
        let alpha = lw.trim_matches(|c: char| !c.is_alphabetic()).to_string();
        if JUDGING.contains(&alpha.as_str()) {
            return Err(Reject::Judging(alpha));
        }
        if raw.contains('%') || ((w.starts_with('+') || w.starts_with('-')) && w[1..].starts_with(|c: char| c.is_ascii_digit())) {
            return Err(Reject::Score(w));
        }
        if w.contains('.') && w.chars().any(|c| c.is_ascii_digit()) {
            return Err(Reject::Number(w));
        }
        if looks_like_move(&bare(&w)) && !allowed.contains(&bare(&w).to_lowercase()) {
            return Err(Reject::Outside(w));
        }
    }
    Ok(())
}

pub fn check_report(text: &str, line: &LineBrief, looks_like_move: &dyn Fn(&str) -> bool) -> Result<String, Reject> {
    let t = strip_move_numbers(&text.split_whitespace().collect::<Vec<_>>().join(" "), looks_like_move);
    let mut kept: Vec<String> = vec![];
    for s in sentences(&t).into_iter().take(KEEP_SENTENCES) {
        if kept.is_empty() && s.chars().count() > MAX_CHARS {
            return Err(Reject::TooLong);
        }
        if let Err(e) = sentence_ok(&s, line, looks_like_move) {
            if kept.is_empty() {
                return Err(e);
            }
            break;
        }
        if !kept.is_empty() && kept.iter().map(|k| k.chars().count() + 1).sum::<usize>() + s.chars().count() > KEEP_CHARS {
            break;
        }
        kept.push(s);
    }
    if kept.is_empty() {
        return Err(Reject::Empty);
    }
    Ok(kept.join(" "))
}

pub fn check(text: &str, line: &LineBrief, looks_like_move: &dyn Fn(&str) -> bool) -> Option<String> {
    check_report(text, line, looks_like_move).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chessish(w: &str) -> bool {
        let b = w.as_bytes();
        b.len() >= 2 && b.len() <= 6 && b[b.len() - 1].is_ascii_digit() && (b'a'..=b'h').contains(&b[b.len() - 2])
    }

    fn line() -> LineBrief {
        LineBrief { moves: vec!["1. e4".into(), "e5".into(), "2. Nf3".into()], allowed: vec!["e4".into(), "e5".into(), "Nf3".into(), "e2".into(), "e7".into(), "g1".into(), "f3".into()], facts: vec![] }
    }

    #[test]
    fn rules_of_an_answer() {
        let l = line();
        assert_eq!(check("White takes the centre with e4 and brings the knight to f3.", &l, &chessish).as_deref(), Some("White takes the centre with e4 and brings the knight to f3."));
        assert!(check("White plays e4. Then Nf3 attacks e5.", &l, &chessish).is_some(), "two sentences");
        assert_eq!(check("One. Two. Three.", &l, &chessish).as_deref(), Some("One. Two."), "the leading two sentences");
        assert_eq!(check("White plays e4. Then the knight goes to d4.", &l, &chessish).as_deref(), Some("White plays e4."), "a later sentence with a stray square is left out");
        assert_eq!(check("After 2.Nf3 the pawn on e5 is attacked; 1... e5 came first.", &l, &chessish).as_deref(), Some("After Nf3 the pawn on e5 is attacked; e5 came first."), "move numbers out");
        assert!(check(&"White takes the centre with e4 ".repeat(12), &l, &chessish).is_none(), "too long");
        assert_eq!(check_report("It is the best line.", &l, &chessish), Err(Reject::Judging("best".into())));
        assert!(check("White should play d4 here.", &l, &chessish).is_none(), "judges");
        assert!(check("The knight goes to f3 and then to d4.", &l, &chessish).is_none(), "a square not in the line");
        assert!(check("After Nc3 the centre is safe.", &l, &chessish).is_none(), "a move not in the line");
        assert!(check("White ends up +0.4 in the centre.", &l, &chessish).is_none(), "a score");
        assert!(check("White ends up 0.4 ahead in the centre.", &l, &chessish).is_none(), "a number");
        assert!(check("White gets a 70% chance.", &l, &chessish).is_none(), "a percentage");
        assert!(check("It is the best line.", &l, &chessish).is_none(), "judges");
        assert!(check("", &l, &chessish).is_none());
        let ans = json!({"lines": [{"line": 1, "purpose": "White takes the centre with e4."}, {"line": 2, "purpose": "x"}, {"line": 1, "purpose": "again"}]});
        assert_eq!(accept(&ans, &[l.clone()], &chessish), vec![Some("White takes the centre with e4.".to_string())]);
        let r = request("chess", "White to move.", &[l]);
        assert!(r.prompt.contains("Line 1: 1. e4 e5 2. Nf3"), "{}", r.prompt);
        assert!(r.system.unwrap().contains("Do not suggest other moves"));
    }
}
