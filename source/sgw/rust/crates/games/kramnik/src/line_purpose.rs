// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::purpose::{self, LineBrief};
use iq_llm::Request;
use serde_json::Value;

use crate::kansas_core::find;
use crate::rules::*;
use crate::summary::fmt_eval;
use crate::uci_engine::AnalysisLine;

pub const LINES: usize = 3;
pub const PLIES: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub texts: Vec<String>,
    pub ucis: Vec<String>,
    pub score: String,
    pub brief: LineBrief,
    pub computed: String,
}

fn value(k: Kind) -> i32 {
    match k {
        Kind::P => 1,
        Kind::N | Kind::B => 3,
        Kind::R => 5,
        Kind::Q => 9,
        Kind::K => 0,
    }
}

fn piece_name(k: Kind) -> &'static str {
    match k {
        Kind::P => "pawn",
        Kind::N => "knight",
        Kind::B => "bishop",
        Kind::R => "rook",
        Kind::Q => "queen",
        Kind::K => "king",
    }
}

fn side(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

fn colour_word(c: Color) -> &'static str {
    if c == Color::W { "white" } else { "black" }
}

fn number_word(n: i32) -> String {
    const W: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    W.get(n as usize).map_or_else(|| "many".to_string(), |w| w.to_string())
}

fn material(b: &Board, c: Color) -> i32 {
    b.iter().flatten().filter(|p| p.color == c).map(|p| value(p.kind)).sum()
}

fn wing(sq: usize) -> &'static str {
    match sq & 7 {
        0..=2 => "on the queenside",
        3 | 4 => "in the centre",
        _ => "on the kingside",
    }
}

fn numbered(ply: usize, first: bool, san: &str) -> String {
    let n = ply.div_ceil(2);
    if ply % 2 == 1 {
        format!("{n}. {san}")
    } else if first {
        format!("{n}... {san}")
    } else {
        san.to_string()
    }
}

pub fn looks_like_move(w: &str) -> bool {
    let w = w.trim_end_matches(['+', '#']);
    if w == "O-O" || w == "O-O-O" || w == "0-0" || w == "0-0-0" {
        return true;
    }
    let w = match w.len().checked_sub(2).map(|i| w.split_at(i)) {
        Some((head, tail)) if tail.starts_with('=') => head,
        _ => w,
    };
    let b = w.as_bytes();
    if b.len() < 2 || b.len() > 6 {
        return false;
    }
    let (head, sq) = b.split_at(b.len() - 2);
    (b'a'..=b'h').contains(&sq[0]) && (b'1'..=b'8').contains(&sq[1]) && head.iter().all(|c| b"KQRBNabcdefgh12345678x".contains(c))
}

pub fn lines(b: &Board, turn: Color, ep: Option<u8>, first_ply: usize, found: &[AnalysisLine]) -> Vec<Line> {
    found.iter().take(LINES).filter_map(|l| line(b, turn, ep, first_ply, l)).collect()
}

fn line(b0: &Board, turn0: Color, ep0: Option<u8>, first_ply: usize, l: &AnalysisLine) -> Option<Line> {
    let (mut b, mut turn, mut ep) = (*b0, turn0, ep0);
    let (mut texts, mut ucis, mut allowed, mut facts) = (vec![], vec![], vec![], vec![]);
    let (mut checks, mut first) = (0, String::new());
    for (k, u) in l.0.iter().take(PLIES).enumerate() {
        let Some(m) = find(&b, turn, ep, u) else { break };
        let san = san_of(&b, &m, ep);
        let text = numbered(first_ply + k, k == 0, &san);
        let p = b[m.frm as usize].expect("a piece moves");
        let (from, to) = (sqname(m.frm as usize), sqname(m.to as usize));
        let after = apply_move(&b, &m);
        let mut f = match m.kind {
            MoveKind::Enemy => {
                let v = b[m.to as usize].map_or("piece", |x| piece_name(x.kind));
                format!("{}'s {} on {from} takes the {} {v} on {to}", side(turn), piece_name(p.kind), colour_word(turn.opp()))
            }
            MoveKind::Ep => format!("{}'s pawn on {from} takes a pawn en passant, landing on {to}", side(turn)),
            MoveKind::SelfCap => {
                let v = b[m.to as usize].map_or("piece", |x| piece_name(x.kind));
                format!("{}'s {} on {from} removes its own {v} on {to} (a self-capture, allowed in Kramnik Chess)", side(turn), piece_name(p.kind))
            }
            MoveKind::Move => format!("{}'s {} goes from {from} to {to}", side(turn), piece_name(p.kind)),
        };
        if let Some(q) = m.promo {
            f.push_str(&format!(" and becomes a {}", piece_name(q)));
        }
        let check = in_check(&after, turn.opp());
        if check {
            checks += 1;
            f.push_str(", giving check");
        }
        if k == 0 {
            first = match m.kind {
                MoveKind::Enemy | MoveKind::Ep => format!("{} starts by taking on {to} with the {}", side(turn), piece_name(p.kind)),
                MoveKind::SelfCap => format!("{} starts with a self-capture: the {} removes its own piece on {to}", side(turn), piece_name(p.kind)),
                MoveKind::Move if check => format!("{} starts with a check from the {} on {to}", side(turn), piece_name(p.kind)),
                MoveKind::Move => format!("{} starts with a {} move to {to} {}", side(turn), piece_name(p.kind), wing(m.to as usize)),
            };
        }
        facts.push(format!("Move {}, {text}: {f}.", k + 1));
        allowed.extend([san.clone(), from, to]);
        texts.push(text);
        ucis.push(u.clone());
        b = after;
        ep = ep_after(&m);
        turn = turn.opp();
    }
    if texts.is_empty() {
        return None;
    }
    let gain = (material(&b, turn0) - material(&b, turn0.opp())) - (material(b0, turn0) - material(b0, turn0.opp()));
    let mat = match gain {
        0 => "the material balance is the same as now".to_string(),
        g => {
            let (who, n) = if g > 0 { (turn0, g) } else { (turn0.opp(), -g) };
            format!("{} has gained material worth {} pawn{}", side(who), number_word(n), if n == 1 { "" } else { "s" })
        }
    };
    facts.push(format!("At the end of the line {mat}."));
    let mated = legal_moves(&b, turn, ep).is_empty() && in_check(&b, turn);
    if mated {
        facts.push(format!("The line ends in checkmate: {} has no move.", side(turn)));
    }
    let mut loose: Vec<(i32, String)> = (0..64)
        .filter_map(|sq| {
            let p = b[sq]?;
            (p.kind != Kind::K && attacked(&b, sq, p.color.opp()) && !attacked(&b, sq, p.color)).then(|| {
                allowed.push(sqname(sq));
                (value(p.kind), format!("the {} {} on {} is attacked and not defended", colour_word(p.color), piece_name(p.kind), sqname(sq)))
            })
        })
        .collect();
    loose.sort_by_key(|x| -x.0);
    for (_, t) in loose.iter().take(2) {
        facts.push(format!("At the end of the line {t}."));
    }
    if checks > 1 {
        facts.push(format!("The line holds {} checks.", number_word(checks)));
    }
    let score = fmt_eval(if turn0 == Color::W { l.1 } else { -l.1 });
    let end = if mated {
        "It ends in checkmate.".to_string()
    } else {
        let mut s = format!("By its end {mat}");
        if let Some((_, t)) = loose.first().filter(|x| x.0 >= 3) {
            s.push_str(&format!(", and {t}"));
        }
        s.push('.');
        s
    };
    let computed = format!("{first}. {end}");
    let brief = LineBrief { moves: texts.clone(), allowed, facts };
    Some(Line { texts, ucis, score, brief, computed })
}

pub fn position_text(b: &Board, turn: Color, first_ply: usize) -> String {
    format!(
        "{} to move, move {}. Material counted in pawns (knight and bishop three, rook five, queen nine): White {}, Black {}.",
        side(turn),
        first_ply.div_ceil(2),
        material(b, Color::W),
        material(b, Color::B)
    )
}

pub fn request(position: &str, lines: &[Line]) -> Request {
    let briefs: Vec<LineBrief> = lines.iter().map(|l| l.brief.clone()).collect();
    purpose::request("Kramnik Chess (chess in which a piece may also capture a piece of its own side)", position, &briefs)
}

pub fn accept(answer: &Value, lines: &[Line]) -> Vec<Option<String>> {
    let briefs: Vec<LineBrief> = lines.iter().map(|l| l.brief.clone()).collect();
    purpose::accept(answer, &briefs, &looks_like_move)
}

pub fn render(lines: &[Line], purposes: &[Option<String>]) -> String {
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        let p = purposes.get(i).cloned().flatten();
        let (text, mark) = match &p {
            Some(t) => (t.as_str(), ""),
            None => (l.computed.as_str(), if purposes.iter().any(|x| x.is_some()) { " (computed)" } else { "" }),
        };
        out.push_str(&format!("Line {} ({}): {}\n{text}{mark}\n\n", i + 1, l.score, l.texts.join(" ")));
    }
    out.trim_end().to_string()
}
