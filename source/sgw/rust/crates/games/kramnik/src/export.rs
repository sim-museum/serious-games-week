// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::from_fen;
use crate::kansas_core::find;
use crate::rules::*;
use crate::summary::{annotated_pgn, fmt_eval, nag, Facts, MoveFacts, SideCounts};

const ENGINE_NAME: &str = "Fairy-Stockfish";
pub const PLAIN_ENGINE: &str = "Kramnik Chess analysis engine";

pub fn annotator(f: &Facts) -> String {
    match (&f.coach, &f.writer) {
        (Some(_), Some(w)) => format!("{PLAIN_ENGINE}; notes written by the {w}"),
        (Some(_), None) => format!("{PLAIN_ENGINE}; notes written by a language model"),
        _ => PLAIN_ENGINE.to_string(),
    }
}

pub fn native_pgn(f: &Facts) -> String {
    annotated_pgn(f)
}

pub fn native_pgn_with(f: &Facts, ideas: &crate::pgn_ideas::Ideas) -> String {
    crate::summary::annotated_pgn_with(f, ideas)
}

pub fn line_has_selfcap(fen: &str, ucis: &[String]) -> bool {
    let Ok((mut b, mut turn, mut ep, _, _)) = from_fen(fen) else { return true };
    for u in ucis {
        let Some(m) = find(&b, turn, ep, u) else { return true };
        if m.kind == MoveKind::SelfCap {
            return true;
        }
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
    }
    false
}

#[derive(Clone, Debug)]
pub struct Part<'a> {
    pub moves: Vec<&'a MoveFacts>,
    pub ended_by: Option<&'a MoveFacts>,
    pub started_by: Option<&'a MoveFacts>,
    pub start_fen: Option<String>,
}

pub fn parts(f: &Facts) -> Vec<Part<'_>> {
    let mut out = vec![];
    let (mut cur, mut started_by): (Vec<&MoveFacts>, Option<&MoveFacts>) = (vec![], None);
    for m in &f.moves {
        if is_selfcap(m) {
            out.push(Part { moves: std::mem::take(&mut cur), ended_by: Some(m), started_by, start_fen: started_by.map(fen_after) });
            started_by = Some(m);
        } else {
            cur.push(m);
        }
    }
    out.push(Part { moves: cur, ended_by: None, started_by, start_fen: started_by.map(fen_after) });
    out
}

pub fn fen_after(m: &MoveFacts) -> String {
    let (b, turn, ep, half, full) = from_fen(&m.fen_before).expect("the FEN of a recorded move");
    let mv = find(&b, turn, ep, &m.uci).expect("a recorded move is legal");
    let pawn = b[mv.frm as usize].is_some_and(|p| p.kind == Kind::P);
    let half = if pawn || mv.kind != MoveKind::Move { 0 } else { half + 1 };
    crate::fen::to_fen(&apply_move(&b, &mv), turn.opp(), ep_after(&mv), half, full + (turn == Color::B) as u32)
}

fn piece_word(k: Kind) -> &'static str {
    match k {
        Kind::P => "pawn",
        Kind::N => "knight",
        Kind::B => "bishop",
        Kind::R => "rook",
        Kind::Q => "queen",
        Kind::K => "king",
    }
}

pub fn selfcap_words(m: &MoveFacts) -> String {
    let (from, to) = (m.uci.get(0..2).unwrap_or(""), m.uci.get(2..4).unwrap_or(""));
    let (mut letter, mut victim) = (String::new(), "piece");
    if let Ok((b, _, _, _, _)) = from_fen(&m.fen_before) {
        let at = |s: &str| (0..64).find(|&i| sqname(i) == s).and_then(|i| b[i]);
        if let Some(p) = at(from).filter(|p| p.kind != Kind::P) {
            letter = p.kind.ch().to_ascii_uppercase().to_string();
        }
        victim = at(to).map_or("piece", |p| piece_word(p.kind));
    }
    format!("{}{} {letter}{from}x{to} (own {victim})", m.move_number, if m.side == "white" { "." } else { "..." })
}

pub fn part_start_comment(sc: &MoveFacts, part: usize, n: usize) -> String {
    format!("Self-capture: {} was played here; this part ({part} of {n}) starts after it.", selfcap_words(sc))
}

pub fn part_end_comment(sc: &MoveFacts, part: usize, n: usize) -> String {
    format!(
        "Next: {}, a self-capture (legal only in Kramnik Chess), which standard PGN cannot write as a move; the game continues in part {} of {n} (Round \"1.{}\"). Engine score after it: {}.",
        selfcap_words(sc),
        part + 1,
        part + 1,
        eval_tag(sc.eval_after)
    )
    .replace('"', "")
}

fn is_selfcap(m: &MoveFacts) -> bool {
    m.themes.iter().any(|t| t == "self-capture")
}

pub(crate) fn eval_tag(cp: i32) -> String {
    if crate::summary::is_mate_score(cp) {
        format!("#{}{}", if cp < 0 { "-" } else { "" }, crate::analysis::MATE - cp.abs())
    } else {
        format!("{:+.2}", cp as f64 / 100.0)
    }
}

fn clean(s: &str) -> String {
    s.replace(['{', '}'], "(").replace(ENGINE_NAME, "the analysis engine")
}

fn label(m: &MoveFacts) -> String {
    format!("{}{}{}", m.move_number, if m.side == "white" { "." } else { "..." }, m.san)
}

fn counts_text(c: &SideCounts) -> String {
    format!("{} blunders, {} mistakes, {} inaccuracies, {} best of {} moves", c.blunders, c.mistakes, c.inaccuracies, c.best, c.moves)
}

pub fn lessons_paragraph(f: &Facts) -> String {
    let with = |pred: &dyn Fn(&MoveFacts) -> bool| -> String {
        let l: Vec<String> = f.moves.iter().filter(|m| pred(m)).take(3).map(label).collect();
        if l.is_empty() { String::new() } else { format!(" (see {})", l.join(", ")) }
    };
    let kind = |k: &'static str| move |m: &MoveFacts| m.explain.iter().any(|x| x.kind == k);
    let mut items: Vec<String> = vec![];
    if f.moves.iter().any(|m| kind("undeveloped")(m)) {
        items.push(format!("development: pieces left at home while pawns and other pieces moved cost time{}", with(&kind("undeveloped"))));
    }
    if f.moves.iter().any(|m| kind("king")(m)) {
        items.push(format!("king safety without castling: the king has to be walked to safety by hand, and an open file or diagonal towards it is dangerous{}", with(&kind("king"))));
    }
    if f.moves.iter().any(is_selfcap) {
        items.push(format!("self-captures open lines: a piece that takes its own piece clears a file or a diagonal for another{}", with(&is_selfcap)));
    }
    if f.moves.iter().any(|m| kind("hanging")(m)) {
        items.push(format!("loose pieces: before each move, ask what is attacked and what is defended{}", with(&kind("hanging"))));
    }
    if f.moves.iter().any(|m| kind("pawn-break")(m)) {
        items.push(format!("pawn breaks: a lever against an advanced pawn decides who gets the open lines{}", with(&kind("pawn-break"))));
    }
    let mut t = format!("{} (White): {}. {} (Black): {}.", f.white, counts_text(&f.white_counts), f.black, counts_text(&f.black_counts));
    if items.is_empty() {
        t.push_str(" No theme stands out in this game.");
    } else {
        t.push_str(" Lessons of the game:");
        for (i, it) in items.iter().enumerate() {
            t.push_str(&format!(" ({}) {it};", i + 1));
        }
        t.pop();
        t.push('.');
    }
    if let Some(s) = f.coach.as_ref().and_then(|c| c.pgn_summary()) {
        t.push(' ');
        t.push_str(&s);
    }
    t.push_str(&format!(" Scores are from the program's own analysis ({} nodes per position), so treat small differences with care.", f.settings.nodes));
    t
}

fn comment_for(f: &Facts, m: &MoveFacts) -> String {
    let t = comment_text(f, m);
    format!("{{ [%eval {}]{}{t} }}", eval_tag(m.eval_after), if t.is_empty() { "" } else { " " })
}

pub fn comment_text(f: &Facts, m: &MoveFacts) -> String {
    let mut bits: Vec<String> = vec![];
    if matches!(m.class.as_str(), "inaccuracy" | "mistake" | "blunder") {
        let mut c = m.class.clone();
        c[..1].make_ascii_uppercase();
        let mut s = format!("{c}: {} to {}, it lost {:.2} pawns", fmt_eval(m.eval_before), fmt_eval(m.eval_after), m.loss as f64 / 100.0);
        if let Some(b) = &m.best_move_san {
            s.push_str(&format!("; the engine preferred {b}"));
        }
        s.push('.');
        bits.push(s);
    }
    bits.extend(m.explain.iter().map(|x| x.text.clone()));
    if let Some(k) = f.coach.as_ref().and_then(|c| c.pgn_note(m.ply)) {
        bits.push(k);
    }
    bits.extend(crate::summary::table_notes(f, m.ply));
    clean(&bits.join(" "))
}

fn variation_text(m: &MoveFacts) -> Option<String> {
    let r = m.recommended.as_ref()?;
    let white = m.side == "white";
    let mut out = vec![];
    for (k, san) in r.line_san.iter().enumerate() {
        let n = (m.ply + k + 1) / 2;
        if (k % 2 == 0) == white {
            out.push(format!("{n}. {san}"));
        } else if k == 0 {
            out.push(format!("{n}... {san}"));
        } else {
            out.push(san.clone());
        }
    }
    Some(out.join(" "))
}

fn variation_tokens(m: &MoveFacts) -> Option<String> {
    let txt = variation_text(m)?;
    if line_has_selfcap(&m.fen_before, &m.pv_uci) {
        Some(format!("{{ Better (contains a self-capture, legal only in Kramnik Chess): {} }}", clean(&txt)))
    } else {
        Some(format!("({txt})"))
    }
}

pub fn round(part: usize, parts: usize) -> String {
    if parts > 1 { format!("1.{part}") } else { "-".into() }
}

fn headers(f: &Facts, part: usize, parts: usize, fen: Option<&str>, result: &str) -> String {
    let mut h = vec![
        ("Event", "Kramnik Chess".to_string()),
        ("Site", f.site.clone()),
        ("Date", f.date.clone()),
        ("Round", round(part, parts)),
        ("White", f.white.clone()),
        ("Black", f.black.clone()),
        ("Result", result.to_string()),
        ("Annotator", annotator(f)),
    ];
    if let Some(fen) = fen {
        h.push(("SetUp", "1".into()));
        h.push(("FEN", fen.to_string()));
    }
    let tags: Vec<(&str, String)> = f.tags.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
    h.extend(tags);
    h.iter().map(|(k, v)| format!("[{k} \"{}\"]", v.replace('"', "'"))).collect::<Vec<_>>().join("\n")
}

pub(crate) fn wrap(tokens: &[String]) -> String {
    let mut words: Vec<String> = vec![];
    for w in tokens.iter().flat_map(|t| t.split_whitespace()) {
        match words.last_mut() {
            Some(last) if last == "[%eval" => {
                last.push(' ');
                last.push_str(w);
            }
            _ => words.push(w.to_string()),
        }
    }
    let mut lines: Vec<String> = vec![];
    let mut cur = String::new();
    for w in &words {
        if !cur.is_empty() && cur.chars().count() + 1 + w.chars().count() > 79 {
            lines.push(std::mem::take(&mut cur));
        }
        if cur.is_empty() && w.starts_with('[') && !lines.is_empty() {
            let last = lines.pop().unwrap();
            match last.rsplit_once(' ') {
                Some((head, tail)) => {
                    lines.push(head.to_string());
                    cur.push_str(tail);
                }
                None => cur.push_str(&last),
            }
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    lines.push(cur);
    lines.join("\n")
}

pub fn standard_pgn(f: &Facts) -> String {
    let parts = parts(f);
    let n = parts.len();
    let mut out: Vec<String> = vec![];
    for (i, part) in parts.iter().enumerate() {
        let last = i + 1 == n;
        let mut toks: Vec<String> = vec![];
        if i == 0 {
            let mut t = lessons_paragraph(f);
            for l in &f.table {
                t.push(' ');
                t.push_str(l);
            }
            if n > 1 {
                t.push_str(&format!(" Because of self-captures the game is split into {n} parts; each later part starts from the position after the self-capture."));
            }
            toks.push(format!("{{ {} }}", clean(&t)));
        }
        if let Some(sc) = part.started_by {
            toks.push(format!("{{ {} }}", clean(&part_start_comment(sc, i + 1, n))));
        }
        for m in &part.moves {
            toks.push(format!("{} {}{}", if m.side == "white" { format!("{}.", m.move_number) } else { format!("{}...", m.move_number) }, m.san, nag(&m.class)));
            toks.push(comment_for(f, m));
            if let Some(v) = variation_tokens(m) {
                toks.push(v);
            }
        }
        if let Some(m) = part.ended_by {
            let mut c = part_end_comment(m, i + 1, n);
            for x in &m.explain {
                c.push(' ');
                c.push_str(&x.text);
            }
            if let Some(k) = f.coach.as_ref().and_then(|c| c.pgn_note(m.ply)) {
                c.push(' ');
                c.push_str(&k);
            }
            if let Some(v) = variation_text(m) {
                c.push_str(&format!(" The engine's line instead of it: {v}."));
            }
            toks.push(format!("{{ {} }}", clean(&c)));
        }
        if last && part.moves.is_empty() && part.started_by.is_some() {
            toks.push(format!("{{ The game ended in this position: {}. }}", f.result));
        }
        let result = if last { f.result.as_str() } else { "*" };
        toks.push(result.to_string());
        out.push(format!("{}\n\n{}\n", headers(f, i + 1, n, part.start_fen.as_deref(), result), wrap(&toks)));
    }
    out.join("\n")
}
