// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_report::{Diagram, Meta, Report};

use crate::export::{self, part_end_comment, part_start_comment};
use crate::pgn_ideas::Ideas;
use crate::summary::{fmt_eval, nag, variation_text, Facts, MoveFacts};

pub const MAX_DIAGRAMS: usize = 12;

pub fn diagram_plies(f: &Facts) -> Vec<usize> {
    let mut v = crate::pgn_ideas::key_moments(f, 8);
    for t in &f.turning_points {
        if matches!(t.kind.as_str(), "self-capture-spotted" | "self-capture-played") && !v.contains(&t.ply) && v.len() < MAX_DIAGRAMS {
            v.push(t.ply);
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

fn numbered(m: &MoveFacts) -> String {
    format!("{}{} {}{}", m.move_number, if m.side == "white" { "." } else { "..." }, m.san, nag(&m.class))
}

fn side(m: &MoveFacts) -> &'static str {
    if m.side == "white" { "White" } else { "Black" }
}

fn numbers_in_words(m: &MoveFacts) -> String {
    let mut s = format!("The engine's score went from {} to {} (pawns, from White's side)", fmt_eval(m.eval_before), fmt_eval(m.eval_after));
    if matches!(m.class.as_str(), "inaccuracy" | "mistake" | "blunder") {
        s.push_str(&format!(": {} {} that cost {} {:.2} pawns", if m.class == "inaccuracy" { "an" } else { "a" }, m.class, side(m), m.loss as f64 / 100.0));
    }
    s.push('.');
    s
}

fn notes(f: &Facts, m: &MoveFacts) -> Vec<String> {
    let mut out: Vec<String> = f.turning_points.iter().filter(|t| t.ply == m.ply && t.kind != "blunder").map(|t| t.text.clone()).collect();
    if let Some(k) = f.coach.as_ref().and_then(|c| c.pgn_note(m.ply)) {
        out.push(k);
    }
    out.extend(crate::summary::table_notes(f, m.ply));
    if let Some(k) = f.aids.as_ref().and_then(|a| a.mark(m.ply)) {
        out.push(k);
    }
    out
}

fn line_words(m: &MoveFacts, ideas: &Ideas) -> Option<String> {
    let v = variation_text(m)?;
    let mut s = format!("The engine's line: {} (score {}).", v.trim_start_matches('(').trim_end_matches(')'), fmt_eval(m.eval_before));
    if let Some(i) = ideas.get(m.ply) {
        s.push(' ');
        s.push_str(i);
    }
    Some(s)
}

fn squares(uci: &str) -> Option<(String, String)> {
    Some((uci.get(0..2)?.to_string(), uci.get(2..4)?.to_string()))
}

fn diagram(m: &MoveFacts, flipped: bool) -> Diagram {
    Diagram::Chess {
        fen: m.fen_before.clone(),
        last_move: squares(&m.uci),
        arrow: m.best_move_uci.as_deref().filter(|b| *b != m.uci).and_then(squares),
        flipped,
    }
}

fn caption(f: &Facts, m: &MoveFacts, ideas: &Ideas) -> String {
    let mut s = format!("Before {}: the tinted squares show the move played", numbered(m));
    match (&m.best_move_san, m.best_move_uci.as_deref() != Some(m.uci.as_str())) {
        (Some(b), true) => s.push_str(&format!(", the arrow the engine's choice {b}. ")),
        _ => s.push_str(", which was the engine's choice too. "),
    }
    s.push_str(&numbers_in_words(m));
    if let Some(l) = line_words(m, ideas) {
        s.push(' ');
        s.push_str(&l);
    }
    for n in notes(f, m) {
        s.push(' ');
        s.push_str(&n);
    }
    s
}

fn result_words(r: &str) -> &'static str {
    match r {
        "1-0" => "1-0 (White won)",
        "0-1" => "0-1 (Black won)",
        "1/2-1/2" => "1/2-1/2 (a draw)",
        _ => "* (not finished)",
    }
}

pub fn game_report(f: &Facts, ideas: &Ideas, flipped: bool) -> Report {
    let mut annot = export::annotator(f);
    if let Some(w) = ideas.writer.as_ref().filter(|_| !ideas.is_empty()) {
        annot.push_str(&format!("; explanations of the engine's lines written by the {w}"));
    }
    let meta = Meta::new(format!("Kramnik Chess: {} - {}", f.white, f.black))
        .row("White", f.white.clone())
        .row("Black", f.black.clone())
        .row("Date", f.date.clone())
        .row("Result", result_words(&f.result))
        .row("Analysis", annot)
        .creator("Kramnik Chess");
    let mut r = Report::new(meta);
    r = r.add_text(crate::summary::summary_comment(&Facts { aids: None, ..f.clone() }));
    for l in &f.table {
        r = r.add_text(l.clone());
    }
    if let Some(c) = f.coach.as_ref().and_then(|c| c.pgn_summary()) {
        r = r.add_text(c);
    }
    if let Some(a) = f.aids.as_ref() {
        r = r.add_heading("Aids used".to_string());
        for l in a.summary.iter().chain(a.timeline.iter()) {
            r = r.add_text(l.clone());
        }
    }
    let with_diagram = diagram_plies(f);
    let parts = export::parts(f);
    let n = parts.len();
    if n > 1 {
        r = r.add_text(format!("A self-capture cannot be written in standard game files, so the game files split this game into {n} parts at its self-captures; this report keeps the same parts."));
    }
    for (i, part) in parts.iter().enumerate() {
        r = r.add_heading(if n > 1 { format!("Part {} of {n}", i + 1) } else { "The game".to_string() });
        if let Some(sc) = part.started_by {
            r = r.add_comment(part_start_comment(sc, i + 1, n));
        }
        let mut buf: Vec<String> = vec![];
        let flush = |r: Report, buf: &mut Vec<String>| if buf.is_empty() { r } else { r.add_move_text(std::mem::take(buf).join(" ")) };
        for m in &part.moves {
            let t = if m.side == "white" || buf.is_empty() {
                numbered(m)
            } else {
                format!("{}{}", m.san, nag(&m.class))
            };
            buf.push(t);
            let ns = notes(f, m);
            if with_diagram.contains(&m.ply) {
                r = flush(r, &mut buf);
                r = r.add_diagram(diagram(m, flipped), caption(f, m, ideas));
            } else if m.recommended.is_some() || !ns.is_empty() {
                r = flush(r, &mut buf);
                let mut c = numbers_in_words(m);
                if let Some(l) = line_words(m, ideas) {
                    c.push(' ');
                    c.push_str(&l);
                }
                for x in ns {
                    c.push(' ');
                    c.push_str(&x);
                }
                r = r.add_comment(c);
            }
        }
        r = flush(r, &mut buf);
        if let Some(sc) = part.ended_by {
            let mut c = part_end_comment(sc, i + 1, n);
            for x in notes(f, sc) {
                c.push(' ');
                c.push_str(&x);
            }
            if let Some(l) = line_words(sc, ideas) {
                c.push(' ');
                c.push_str(&l);
            }
            r = r.add_move_text(format!("{} (a self-capture)", numbered(sc)));
            r = r.add_comment(c);
        }
    }
    r.add_text(format!("Result: {}.", result_words(&f.result)))
}

pub fn game_pdf(f: &Facts, ideas: &Ideas, flipped: bool) -> Vec<u8> {
    game_report(f, ideas, flipped).to_bytes()
}
