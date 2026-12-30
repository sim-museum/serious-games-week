// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use iq_books::cache::{hash_parts, Cache};
use iq_books::Book;
use iq_llm::purpose;
use iq_llm::{Backend, Config, Request};
use iq_report::{Diagram, GoMark, MarkStyle, Meta, Report, Stone};
use serde_json::{json, Value};

use crate::line_purpose::{self, lead_text, looks_like_move, Candidate};
use crate::move_names::{self, Data, Previous};
use crate::sgf::{Colour, Move, NodeId, Tree};

pub const DEFAULT_MAX_MOMENTS: usize = 8;
pub const VARIATION_MOVES: usize = 8;
pub const MOMENT_MIN_LOSS: f64 = 1.0;
pub const NOTE_MIN_LOSS: f64 = 1.5;
pub const MAX_GOOD: usize = 3;
pub const MAX_ENV: &str = "GO_ANNOTATED_IDEAS";
pub const DEFAULT_TIMEOUT_SECS: u64 = 45;
pub const TIMEOUT_ENV: &str = "GO_ANNOTATED_IDEAS_TIMEOUT";
pub const PROMPT_VERSION: &str = "go-annotated-ideas-2";
pub const REFERENCE_CHARS: usize = 4500;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Setup {
    pub size: (i32, i32),
    pub komi: f64,
    pub handicap: i64,
    pub rules: String,
    pub black: String,
    pub white: String,
    pub black_rank: String,
    pub white_rank: String,
    pub date: String,
    pub result: String,
    pub event: String,
    pub time: Option<[String; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MoveNote {
    pub node: NodeId,
    pub number: usize,
    pub colour: Colour,
    pub mv: Move,
    pub names: Vec<String>,
    pub winrate: Option<f64>,
    pub lead: Option<f64>,
    pub loss: Option<f64>,
    pub best: Option<String>,
    pub note: String,
    pub before: Data,
    pub after: Data,
    pub setup: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub index: usize,
    pub line: Vec<Move>,
    pub line_names: Vec<Vec<String>>,
    pub line_lead: f64,
    pub lead_before: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Annotated {
    pub setup: Setup,
    pub root_setup: Vec<(String, Vec<String>)>,
    pub root_note: String,
    pub start: Data,
    pub moves: Vec<MoveNote>,
    pub moments: Vec<Moment>,
    pub good: Vec<usize>,
    pub analysed: usize,
    pub table: String,
    pub vars: Vec<PlayerVar>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerVar {
    pub index: usize,
    pub sgf: String,
    pub line: Vec<Move>,
    pub line_names: Vec<Vec<String>>,
    pub after: Data,
    pub notes: Vec<String>,
    pub nodes: usize,
    pub branches: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ideas {
    pub by_move: BTreeMap<usize, String>,
    pub writer: Option<String>,
    pub review: Option<Review>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Review {
    pub summary: String,
    pub turning_points: Vec<String>,
    pub lessons: Vec<String>,
    pub practice: String,
    pub writer: String,
}

impl Review {
    pub fn move_of(text: &str) -> Option<usize> {
        let low = text.to_lowercase();
        let mut rest = low.as_str();
        while let Some(i) = rest.find("move") {
            let after = rest[i + 4..].trim_start_matches('s').trim_start();
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(n) = digits.parse::<usize>() {
                return Some(n);
            }
            rest = &rest[i + 4..];
        }
        None
    }

    pub fn turning_points_at(&self, number: usize) -> Vec<&str> {
        self.turning_points.iter().filter(|t| Self::move_of(t) == Some(number)).map(String::as_str).collect()
    }

    pub fn text(&self, moves: usize) -> String {
        let mut out = format!("Review by the {}:", self.writer);
        if !self.summary.is_empty() {
            out.push_str(&format!("\n{}", self.summary));
        }
        let loose: Vec<&String> = self.turning_points.iter().filter(|t| Self::move_of(t).is_none_or(|n| n == 0 || n > moves)).collect();
        for t in loose {
            out.push_str(&format!("\nTurning point: {t}"));
        }
        for (i, l) in self.lessons.iter().enumerate() {
            out.push_str(&format!("\nLesson {}: {l}", i + 1));
        }
        if !self.practice.is_empty() {
            out.push_str(&format!("\nPractice point: {}", self.practice));
        }
        if self.turning_points.iter().any(|t| Self::move_of(t).is_some_and(|n| n >= 1 && n <= moves)) {
            out.push_str("\nThe turning points are on their moves.");
        }
        out
    }
}

impl Ideas {
    pub fn get(&self, number: usize) -> Option<&str> {
        self.by_move.get(&number).map(String::as_str)
    }
    pub fn len(&self) -> usize {
        self.by_move.len()
    }
    pub fn is_empty(&self) -> bool {
        self.by_move.is_empty()
    }
}

fn colour_name(c: Colour) -> &'static str {
    if c == Colour::B { "Black" } else { "White" }
}

fn sign(c: Colour) -> i32 {
    if c == Colour::B { 1 } else { -1 }
}

fn point(m: &Move, size: (i32, i32)) -> Option<(i32, i32)> {
    m.coords.filter(|&(x, y)| x >= 0 && y >= 0 && x < size.0 && y < size.1).map(|(x, y)| (x, size.1 - 1 - y))
}

fn apply_setup(tree: &Tree, id: NodeId, d: &mut Data, size: (i32, i32)) {
    for m in tree.clear_placements(id).unwrap_or_default() {
        if let Some((x, y)) = point(&m, size) {
            d[y as usize][x as usize] = 0;
        }
    }
    for m in tree.placements(id).unwrap_or_default() {
        if let (Some((x, y)), Some(c)) = (point(&m, size), m.player) {
            d[y as usize][x as usize] = sign(c);
        }
    }
}

fn setup_props(tree: &Tree, id: NodeId) -> Vec<(String, Vec<String>)> {
    ["AB", "AW", "AE"].iter().filter_map(|k| tree.node(id).properties.get(*k).filter(|v| !v.is_empty()).map(|v| (k.to_string(), v.clone()))).collect()
}

fn own_note(tree: &Tree, id: NodeId) -> String {
    let n = tree.node(id);
    let mut s = strip_generated(n.note.trim()).to_string();
    if let Some(c) = n.get("C").map(str::trim).filter(|c| !c.is_empty() && !c.contains(crate::sgf::SGF_INTERNAL_COMMENTS_MARKER)) {
        if !s.contains(c) {
            s = if s.is_empty() { c.to_string() } else { format!("{s}\n{c}") };
        }
    }
    s
}

pub fn strip_generated(c: &str) -> &str {
    let first = c.lines().next().unwrap_or("");
    let generated_move = first.strip_prefix("Move ").and_then(|r| r.split_once(':')).is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|ch| ch.is_ascii_digit()));
    let generated_root = c.contains("\nAnnotation: the engine's");
    if !(generated_move || generated_root) {
        return c;
    }
    c.split_once("\n\n").map(|(_, own)| own.trim()).unwrap_or("")
}

fn best_line(tree: &Tree, id: NodeId) -> Option<(Vec<String>, f64)> {
    let c = tree.candidate_moves(id).ok()?;
    let d = c.first()?;
    let pv: Vec<String> = d.get("pv")?.as_array()?.iter().filter_map(|m| m.as_str().map(String::from)).collect();
    (!pv.is_empty()).then_some(())?;
    Some((pv, d.get("scoreLead")?.as_f64()?))
}

fn play_line(before: &Data, size: (i32, i32), first: Colour, pv: &[String], max: usize) -> (Vec<Move>, Vec<Vec<String>>) {
    let (mut d, mut c, mut prev) = (before.clone(), first, Previous::default());
    let (mut moves, mut names) = (vec![], vec![]);
    for g in pv.iter().take(max) {
        let Some(m) = Move::from_gtp(&g.to_uppercase(), c) else { break };
        let p = point(&m, size);
        if m.coords.is_some() && p.is_none() {
            break;
        }
        if let Some((x, y)) = p {
            if d[y as usize][x as usize] != 0 {
                break;
            }
        }
        names.push(move_names::names(&d, sign(c), p, &prev));
        let captured = match p {
            Some(q) => move_names::play(&mut d, sign(c), q),
            None => vec![],
        };
        prev = Previous { at: p, captured };
        moves.push(m);
        c = c.opponent();
    }
    (moves, names)
}

pub fn collect(tree: &Tree, end: NodeId, names: (&str, &str), result: Option<&str>, max_moments: usize) -> Annotated {
    let size = tree.board_size().unwrap_or((19, 19));
    let root = tree.node(0);
    let prop = |k: &str| root.get(k).map(str::trim).filter(|v| !v.is_empty() && !v.contains(crate::sgf::SGF_INTERNAL_COMMENTS_MARKER)).map(String::from);
    let setup = Setup {
        size,
        komi: tree.komi(),
        handicap: match tree.handicap() {
            0 => Some(tree.expanded_placements(0, Some(Colour::B)).map(|v| v.len()).unwrap_or(0) as i64)
                .filter(|&n| n >= 2 && tree.expanded_placements(0, Some(Colour::W)).map(|v| v.is_empty()).unwrap_or(false))
                .unwrap_or(0),
            h => h,
        },
        rules: tree.ruleset(),
        black: prop("PB").unwrap_or_else(|| names.0.to_string()),
        white: prop("PW").unwrap_or_else(|| names.1.to_string()),
        black_rank: prop("BR").unwrap_or_default(),
        white_rank: prop("WR").unwrap_or_default(),
        date: prop("DT").unwrap_or_default(),
        result: result.map(String::from).filter(|r| !r.trim().is_empty()).or_else(|| prop("RE")).unwrap_or_default(),
        event: prop("EV").unwrap_or_default(),
        time: crate::timelimit::side_limits_from_tree(tree),
    };
    let mut path = tree.nodes_from_root(end);
    let mut last = *path.last().unwrap_or(&0);
    while let Some(&c) = tree.ordered_children(last).first() {
        path.push(c);
        last = c;
    }
    let mut d: Data = vec![vec![0; size.0.max(0) as usize]; size.1.max(0) as usize];
    apply_setup(tree, 0, &mut d, size);
    let start = d.clone();
    let mut moves: Vec<MoveNote> = vec![];
    let mut prev = Previous::default();
    let mut number = 0;
    let mut pending: Vec<(String, Vec<String>)> = vec![];
    for &id in path.iter().skip(1) {
        let before = {
            apply_setup(tree, id, &mut d, size);
            d.clone()
        };
        pending.extend(setup_props(tree, id));
        let Some(mv) = tree.single_move(id).ok().flatten() else { continue };
        let colour = mv.player.unwrap_or(Colour::B);
        number += 1;
        let p = point(&mv, size);
        let names = if mv.is_pass() { vec![] } else { move_names::names(&before, sign(colour), p, &prev) };
        let captured = match p {
            Some(q) if before[q.1 as usize][q.0 as usize] == 0 => move_names::play(&mut d, sign(colour), q),
            _ => vec![],
        };
        prev = Previous { at: p, captured };
        let parent = tree.node(id).parent.unwrap_or(0);
        let best = best_line(tree, parent).and_then(|(pv, _)| pv.into_iter().next()).filter(|b| !b.eq_ignore_ascii_case(&mv.gtp()));
        moves.push(MoveNote {
            node: id,
            number,
            colour,
            mv,
            names,
            winrate: tree.winrate(id),
            lead: tree.score(id),
            loss: tree.points_lost(id).ok().flatten(),
            best,
            note: own_note(tree, id),
            before,
            after: d.clone(),
            setup: std::mem::take(&mut pending),
        });
    }
    let analysed = moves.iter().filter(|m| m.lead.is_some()).count();
    let mut cands: Vec<(usize, f64)> =
        moves.iter().enumerate().filter_map(|(i, m)| m.loss.filter(|&l| l >= MOMENT_MIN_LOSS && m.best.is_some()).map(|l| (i, l))).collect();
    cands.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    let mut moments = vec![];
    for (i, _) in cands {
        if moments.len() >= max_moments {
            break;
        }
        let m = &moves[i];
        let parent = tree.node(m.node).parent.unwrap_or(0);
        let Some((pv, line_lead)) = best_line(tree, parent) else { continue };
        let (line, line_names) = play_line(&m.before, size, m.colour, &pv, VARIATION_MOVES);
        if line.is_empty() || line[0] == m.mv {
            continue;
        }
        moments.push(Moment { index: i, line, line_names, line_lead, lead_before: tree.score(parent) });
    }
    moments.sort_by_key(|m| m.index);
    let mut good: Vec<(usize, f64)> = vec![];
    for i in 1..moves.len() {
        let (p, m) = (&moves[i - 1], &moves[i]);
        let punished = p.loss.unwrap_or(0.0);
        if punished >= 2.0 * MOMENT_MIN_LOSS && m.best.is_none() && m.loss.is_some_and(|l| l < 0.5) && !m.mv.is_pass() {
            good.push((i, punished));
        }
    }
    good.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let mut good: Vec<usize> = good.into_iter().take(MAX_GOOD).map(|g| g.0).collect();
    good.sort_unstable();
    let vars = player_vars(tree, &path, &moves, &start, size);
    Annotated { setup, root_setup: setup_props(tree, 0), root_note: own_note(tree, 0), start, moves, moments, good, analysed, table: String::new(), vars }
}

fn player_vars(tree: &Tree, path: &[NodeId], moves: &[MoveNote], start: &Data, size: (i32, i32)) -> Vec<PlayerVar> {
    let mut out = vec![];
    for (k, &p) in path.iter().enumerate() {
        let next = path.get(k + 1).copied();
        let index = path[k + 1..].iter().find_map(|id| moves.iter().position(|m| m.node == *id)).unwrap_or(moves.len());
        for c in tree.ordered_children(p) {
            if Some(c) == next || undone(tree, c) {
                continue;
            }
            let mut sgf = String::new();
            let (mut nodes, mut branches) = (0, 0);
            var_sgf(tree, c, size, &mut sgf, true, &mut nodes, &mut branches);
            if nodes == 0 {
                continue;
            }
            let mut d = moves.iter().rev().find(|m| path[..=k].contains(&m.node)).map(|m| m.after.clone()).unwrap_or_else(|| start.clone());
            let (mut line, mut line_names, mut notes) = (vec![], vec![], vec![]);
            let mut prev = Previous::default();
            let mut n = Some(c);
            while let Some(id) = n {
                apply_setup(tree, id, &mut d, size);
                if let Some(mv) = tree.single_move(id).ok().flatten() {
                    let colour = mv.player.unwrap_or(Colour::B);
                    let q = point(&mv, size);
                    let names = match q {
                        Some(q) if d[q.1 as usize][q.0 as usize] == 0 => move_names::names(&d, sign(colour), Some(q), &prev),
                        _ => vec![],
                    };
                    let captured = match q {
                        Some(q) if d[q.1 as usize][q.0 as usize] == 0 => move_names::play(&mut d, sign(colour), q),
                        _ => vec![],
                    };
                    prev = Previous { at: q, captured };
                    let note = own_note(tree, id);
                    if !note.is_empty() {
                        notes.push(format!("move {}: {}", line.len() + 1, note.replace('\n', " ")));
                    }
                    line.push(mv);
                    line_names.push(names);
                }
                n = tree.ordered_children(id).first().copied();
            }
            out.push(PlayerVar { index, sgf, line, line_names, after: d, notes, nodes, branches });
        }
    }
    out
}

fn undone(tree: &Tree, id: NodeId) -> bool {
    let n = tree.node(id);
    n.taken_back || n.auto_undo == Some(true)
}

fn var_sgf(tree: &Tree, id: NodeId, size: (i32, i32), out: &mut String, first: bool, nodes: &mut usize, branches: &mut usize) {
    out.push('(');
    let mut id = id;
    let mut first = first;
    let mut k = 0;
    loop {
        out.push(';');
        for (p, vals) in setup_props(tree, id) {
            out.push_str(&p);
            for v in vals {
                out.push('[');
                out.push_str(&esc(&v));
                out.push(']');
            }
        }
        let mut c: Vec<String> = vec![];
        if let Some(mv) = tree.single_move(id).ok().flatten() {
            k += 1;
            *nodes += 1;
            move_prop(out, &mv, size);
            if first {
                c.push(format!("Your variation (not played in the game): {} {}.", colour_name(mv.player.unwrap_or(Colour::B)), mv.gtp()));
            }
            match (tree.winrate(id), tree.score(id)) {
                (Some(w), Some(l)) => c.push(format!("Black win rate {:.1}%, score lead {}.", w * 100.0, lead_text(l))),
                (None, Some(l)) => c.push(format!("Score lead {}.", lead_text(l))),
                _ => {}
            }
            if let Some(w) = tree.winrate(id) {
                prop(out, "SBKV", &format!("{:.2}", w * 100.0));
            }
            first = false;
        }
        let note = own_note(tree, id);
        if !note.is_empty() {
            c.push(note);
        }
        if !c.is_empty() {
            prop(out, "C", &c.join("\n"));
        }
        let kids: Vec<NodeId> = tree.ordered_children(id).into_iter().filter(|&x| !undone(tree, x)).collect();
        match kids.len() {
            0 => break,
            1 => id = kids[0],
            _ => {
                for x in kids {
                    *branches += 1;
                    out.push('\n');
                    var_sgf(tree, x, size, out, false, nodes, branches);
                }
                break;
            }
        }
        if k % 8 == 7 {
            out.push('\n');
        }
    }
    out.push(')');
}

fn names_text(n: &[String]) -> String {
    n.join(", ")
}

fn winrate_line(m: &MoveNote) -> Option<String> {
    match (m.winrate, m.lead) {
        (Some(w), Some(l)) => Some(format!("Black win rate {:.1}%, score lead {}.", w * 100.0, lead_text(l))),
        (None, Some(l)) => Some(format!("Score lead {}.", lead_text(l))),
        (Some(w), None) => Some(format!("Black win rate {:.1}%.", w * 100.0)),
        _ => None,
    }
}

fn gtp_list(moves: &[Move]) -> String {
    moves.iter().map(|m| format!("{} {}", if m.player == Some(Colour::W) { "W" } else { "B" }, m.gtp())).collect::<Vec<_>>().join(" ")
}

pub fn line_key(tree: &Tree, end: NodeId) -> String {
    let mut path = tree.nodes_from_root(end);
    let mut last = *path.last().unwrap_or(&0);
    while let Some(&c) = tree.ordered_children(last).first() {
        path.push(c);
        last = c;
    }
    path.iter().skip(1).filter_map(|&id| tree.single_move(id).ok().flatten()).map(|m| m.gtp()).collect::<Vec<_>>().join(" ")
}

impl Annotated {
    pub fn key(&self) -> String {
        self.moves.iter().map(|m| m.mv.gtp()).collect::<Vec<_>>().join(" ")
    }

    pub fn moment_of(&self, index: usize) -> Option<&Moment> {
        self.moments.iter().find(|m| m.index == index)
    }

    pub fn move_comment(&self, i: usize) -> String {
        let m = &self.moves[i];
        let mut s = format!("Move {}: {} {}", m.number, colour_name(m.colour), m.mv.gtp());
        if !m.names.is_empty() {
            s.push_str(&format!(" - {}", names_text(&m.names)));
        }
        s.push('.');
        if let Some(w) = winrate_line(m) {
            s.push('\n');
            s.push_str(&w);
        }
        if let Some(l) = m.loss {
            if l >= 0.05 {
                s.push_str(&format!("\nPoints lost: {l:.1}."));
                if let Some(b) = &m.best {
                    s.push_str(&format!(" The engine's first choice was {b}."));
                }
            } else if l <= -0.5 {
                s.push_str(&format!("\nPoints gained over the engine's estimate: {:.1}.", -l));
            }
        }
        if self.moment_of(i).is_some() {
            s.push_str("\nKey moment: the variation holds the engine's line.");
        }
        if self.good.contains(&i) {
            s.push_str("\nGood move: the engine's first choice, answering the opponent's mistake.");
        }
        if !m.note.is_empty() {
            s.push_str("\n\n");
            s.push_str(&m.note);
        }
        s
    }

    pub fn variation_comment(&self, mo: &Moment, idea: Option<&str>) -> String {
        let m = &self.moves[mo.index];
        let mut s = format!("The engine's line instead of move {} ({} {}): {}.", m.number, colour_name(m.colour), m.mv.gtp(), gtp_list(&mo.line));
        let played = m.lead.map(lead_text).unwrap_or_else(|| "not known".into());
        s.push_str(&format!("\nScore lead after the engine's line: {}; after the move played: {played}", lead_text(mo.line_lead)));
        if let Some(l) = m.loss {
            s.push_str(&format!(" (the move played lost {l:.1} points)"));
        }
        s.push('.');
        let named: Vec<String> =
            mo.line.iter().zip(&mo.line_names).filter(|(_, n)| !n.is_empty()).map(|(mv, n)| format!("{} {}", mv.gtp(), names_text(n))).collect();
        if !named.is_empty() {
            s.push_str(&format!("\nThe moves: {}.", named.join("; ")));
        }
        if let Some(t) = idea {
            s.push_str(&format!("\nWhy: {t}"));
        }
        s
    }

    pub fn summary(&self, ideas: &Ideas) -> String {
        let s = &self.setup;
        let mut out = String::new();
        out.push_str(&format!("{} (Black) v {} (White)", s.black, s.white));
        if !s.result.is_empty() {
            out.push_str(&format!(", result {}", s.result));
        }
        out.push_str(&format!(". {} moves", self.moves.len()));
        if self.analysed > 0 {
            out.push_str(&format!(", {} with the engine's figures", self.analysed));
        }
        out.push('.');
        for c in [Colour::B, Colour::W] {
            let l: Vec<f64> = self.moves.iter().filter(|m| m.colour == c).filter_map(|m| m.loss).map(|l| l.max(0.0)).collect();
            if !l.is_empty() {
                out.push_str(&format!(" {} lost {:.1} points a move on average.", colour_name(c), l.iter().sum::<f64>() / l.len() as f64));
            }
        }
        if !self.table.is_empty() {
            out.push_str(&format!("\n{}", self.table));
        }
        let mut worst: Vec<&MoveNote> = self.moves.iter().filter(|m| m.loss.is_some_and(|l| l >= MOMENT_MIN_LOSS)).collect();
        worst.sort_by(|a, b| b.loss.partial_cmp(&a.loss).unwrap_or(std::cmp::Ordering::Equal));
        if worst.is_empty() {
            if self.analysed == 0 {
                out.push_str("\nThe engine did not analyse this game: the comments give the move names only.");
            } else {
                out.push_str("\nNo move lost a point or more.");
            }
        } else {
            out.push_str("\nThe biggest mistakes: ");
            let w: Vec<String> = worst.iter().take(5).map(|m| format!("move {} ({} {}, {:.1} points)", m.number, colour_name(m.colour), m.mv.gtp(), m.loss.unwrap_or(0.0))).collect();
            out.push_str(&w.join("; "));
            out.push('.');
        }
        if !self.moments.is_empty() {
            out.push_str(&format!("\nAt the {} key moment{} the engine's line is a variation of the game.", self.moments.len(), if self.moments.len() == 1 { "" } else { "s" }));
        }
        out.push_str("\nAnnotation: the engine's win rates, score leads and lines; move names by rule from the board");
        match &ideas.writer {
            Some(w) if !ideas.is_empty() => out.push_str(&format!("; why the engine's lines work, described by the {w} (it describes the engine's lines only).")),
            _ => out.push('.'),
        }
        if let Some(r) = &ideas.review {
            out.push('\n');
            out.push_str(&r.text(self.moves.len()));
        }
        out
    }

    pub fn move_comment_with(&self, i: usize, ideas: &Ideas) -> String {
        let mut s = self.move_comment(i);
        if let Some(r) = &ideas.review {
            for t in r.turning_points_at(self.moves[i].number) {
                s = match s.split_once("\n\n") {
                    Some((made, own)) => format!("{made}\nTurning point ({}): {t}\n\n{own}", r.writer),
                    None => format!("{s}\nTurning point ({}): {t}", r.writer),
                };
            }
        }
        s
    }
}

fn esc(v: &str) -> String {
    Tree::escape_value(v)
}

fn prop(out: &mut String, k: &str, v: &str) {
    out.push_str(k);
    out.push('[');
    out.push_str(&esc(v));
    out.push(']');
}

fn move_prop(out: &mut String, m: &Move, size: (i32, i32)) {
    let k = if m.player == Some(Colour::W) { "W" } else { "B" };
    out.push_str(k);
    out.push('[');
    out.push_str(&m.sgf(size));
    out.push(']');
}

fn fmt_komi(k: f64) -> String {
    if k == k.trunc() { format!("{k:.0}") } else { format!("{k}") }
}

pub fn to_sgf(a: &Annotated, ideas: &Ideas) -> String {
    let s = &a.setup;
    let (app, ver) = crate::sgf::writer_id();
    let mut out = String::from("(;GM[1]FF[4]CA[UTF-8]");
    prop(&mut out, "AP", &format!("{app}:{ver}"));
    if s.size.0 == s.size.1 {
        prop(&mut out, "SZ", &s.size.0.to_string());
    } else {
        prop(&mut out, "SZ", &format!("{}:{}", s.size.0, s.size.1));
    }
    prop(&mut out, "KM", &fmt_komi(s.komi));
    if s.handicap > 0 {
        prop(&mut out, "HA", &s.handicap.to_string());
    }
    if !s.rules.is_empty() {
        prop(&mut out, "RU", &s.rules);
    }
    for (k, v) in [("PB", &s.black), ("PW", &s.white), ("BR", &s.black_rank), ("WR", &s.white_rank), ("DT", &s.date), ("RE", &s.result), ("EV", &s.event)] {
        if !v.is_empty() {
            prop(&mut out, k, v);
        }
    }
    if let Some([b, w]) = &s.time {
        prop(&mut out, "OT", &format!("Black: {b}; White: {w}"));
        prop(&mut out, "BTL", b);
        prop(&mut out, "WTL", w);
    }
    prop(&mut out, "GN", &format!("{} v {} (annotated)", s.black, s.white));
    let mut root_c = a.summary(ideas);
    if !a.root_note.is_empty() {
        root_c = format!("{root_c}\n\n{}", a.root_note);
    }
    prop(&mut out, "C", &root_c);
    for (k, vals) in &a.root_setup {
        out.push_str(k);
        for v in vals {
            out.push('[');
            out.push_str(&esc(v));
            out.push(']');
        }
    }
    write_from(&mut out, a, ideas, 0);
    out.push_str(")\n");
    out
}

fn write_from(out: &mut String, a: &Annotated, ideas: &Ideas, mut i: usize) {
    let size = a.setup.size;
    while i < a.moves.len() {
        let own: Vec<&PlayerVar> = a.vars.iter().filter(|v| v.index == i).collect();
        if a.moment_of(i).is_none() && !own.is_empty() {
            write_setup(out, &a.moves[i]);
            out.push_str("\n(");
            write_move(out, a, ideas, i);
            write_from(out, a, ideas, i + 1);
            out.push(')');
            for v in own {
                out.push('\n');
                out.push_str(&v.sgf);
            }
            return;
        }
        if let Some(mo) = a.moment_of(i) {
            write_setup(out, &a.moves[i]);
            out.push_str("\n(");
            write_move(out, a, ideas, i);
            write_from(out, a, ideas, i + 1);
            out.push_str(")\n(");
            let m = &a.moves[i];
            for (k, (mv, names)) in mo.line.iter().zip(&mo.line_names).enumerate() {
                out.push(';');
                move_prop(out, mv, size);
                let c = if k == 0 {
                    a.variation_comment(mo, ideas.get(m.number))
                } else {
                    let mut c = format!("The engine's line, move {}: {} {}", k + 1, colour_name(mv.player.unwrap_or(Colour::B)), mv.gtp());
                    if !names.is_empty() {
                        c.push_str(&format!(" - {}", names_text(names)));
                    }
                    c.push('.');
                    c
                };
                prop(out, "C", &c);
            }
            out.push(')');
            for v in own {
                out.push('\n');
                out.push_str(&v.sgf);
            }
            return;
        }
        write_setup(out, &a.moves[i]);
        write_move(out, a, ideas, i);
        i += 1;
    }
    let after: Vec<&PlayerVar> = a.vars.iter().filter(|v| v.index >= a.moves.len()).collect();
    if !after.is_empty() {
        for v in after {
            out.push('\n');
            out.push_str(&v.sgf);
        }
    }
}

fn write_setup(out: &mut String, m: &MoveNote) {
    if m.setup.is_empty() {
        return;
    }
    out.push(';');
    for (p, vals) in &m.setup {
        out.push_str(p);
        for v in vals {
            out.push('[');
            out.push_str(&esc(v));
            out.push(']');
        }
    }
}

fn write_move(out: &mut String, a: &Annotated, ideas: &Ideas, i: usize) {
    let m = &a.moves[i];
    out.push(';');
    move_prop(out, &m.mv, a.setup.size);
    prop(out, "C", &a.move_comment_with(i, ideas));
    if let Some(w) = m.winrate {
        prop(out, "SBKV", &format!("{:.2}", w * 100.0));
    }
    match m.loss {
        Some(l) if l >= 6.0 => prop(out, "BM", "2"),
        Some(l) if l >= 3.0 => prop(out, "BM", "1"),
        Some(l) if l >= NOTE_MIN_LOSS => out.push_str("DO[]"),
        _ => {}
    }
    if a.good.contains(&i) {
        prop(out, "TE", "1");
    }
    if i + 1 == a.moves.len() || i % 8 == 7 {
        out.push('\n');
    }
}

fn stones_of(d: &Data) -> Vec<(usize, usize, Stone)> {
    let h = d.len();
    let mut v = vec![];
    for (y, row) in d.iter().enumerate() {
        for (x, &s) in row.iter().enumerate() {
            if s != 0 {
                v.push((x, h - 1 - y, if s > 0 { Stone::Black } else { Stone::White }));
            }
        }
    }
    v
}

fn bottom_point(m: &Move) -> Option<(usize, usize)> {
    m.coords.filter(|&(x, y)| x >= 0 && y >= 0).map(|(x, y)| (x as usize, y as usize))
}

pub fn moment_diagram(a: &Annotated, mo: &Moment) -> Diagram {
    let m = &a.moves[mo.index];
    let mut marks: Vec<GoMark> = vec![];
    let h = a.setup.size.1;
    let after_empty = |p: (usize, usize)| m.after.get(h as usize - 1 - p.1).and_then(|r| r.get(p.0)).is_some_and(|&s| s == 0);
    for (k, mv) in mo.line.iter().enumerate() {
        let Some(p) = bottom_point(mv) else { continue };
        if !after_empty(p) || marks.iter().any(|x| (x.x, x.y) == p) {
            break;
        }
        let stone = if mv.player == Some(Colour::W) { Stone::White } else { Stone::Black };
        marks.push(GoMark { x: p.0, y: p.1, label: (k + 1).to_string(), style: if k == 0 { MarkStyle::Better } else { MarkStyle::Line(stone) } });
    }
    Diagram::Go { size: a.setup.size.0.max(a.setup.size.1) as usize, stones: stones_of(&m.after), last: bottom_point(&m.mv), marks }
}

fn move_token(m: &MoveNote) -> String {
    let mut t = format!("{}. {} {}", m.number, if m.colour == Colour::B { "B" } else { "W" }, m.mv.gtp());
    if let Some(n) = m.names.first() {
        t.push(' ');
        t.push_str(n);
    }
    t
}

pub fn to_report(a: &Annotated, ideas: &Ideas) -> Report {
    let s = &a.setup;
    let (app, _) = crate::sgf::writer_id();
    let who = |n: &str, r: &str| if r.is_empty() { n.to_string() } else { format!("{n} ({r})") };
    let mut meta = Meta::new(format!("Go: {} v {}", s.black, s.white)).creator(app);
    if !s.date.is_empty() {
        meta = meta.row("Date", s.date.clone());
    }
    meta = meta.row("Black", who(&s.black, &s.black_rank)).row("White", who(&s.white, &s.white_rank));
    if !s.result.is_empty() {
        meta = meta.row("Result", s.result.clone());
    }
    let mut board = format!("{}x{}, komi {}", s.size.0, s.size.1, fmt_komi(s.komi));
    if s.handicap > 0 {
        board.push_str(&format!(", handicap {}", s.handicap));
    }
    if !s.rules.is_empty() {
        let mut c = s.rules.chars();
        let rules = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
        board.push_str(&format!(", {rules} rules"));
    }
    meta = meta.row("Board", board);
    if let Some([b, w]) = &s.time {
        meta = meta.row("Time", crate::timelimit::sides_text(b, w));
    }
    let mut r = Report::new(meta).add_heading("Summary");
    for para in a.summary(ideas).split('\n') {
        r = r.add_text(para);
    }
    r = r.add_heading("The game");
    let mut run: Vec<String> = vec![];
    let flush = |r: Report, run: &mut Vec<String>| -> Report {
        if run.is_empty() {
            return r;
        }
        let t = run.join("  \u{b7}  ");
        run.clear();
        r.add_move_text(t)
    };
    for (i, m) in a.moves.iter().enumerate() {
        run.push(move_token(m));
        let mo = a.moment_of(i);
        let good = a.good.contains(&i);
        let turning: Vec<&str> = ideas.review.as_ref().map(|r| r.turning_points_at(m.number)).unwrap_or_default();
        let noted = m.loss.is_some_and(|l| l >= NOTE_MIN_LOSS) || !m.note.is_empty() || !turning.is_empty();
        if mo.is_none() && !good && !noted {
            continue;
        }
        r = flush(r, &mut run);
        let mut c = format!("Move {}", m.number);
        if m.names.len() > 1 {
            c.push_str(&format!(" - {} -", names_text(&m.names)));
        }
        if let Some(l) = m.loss.filter(|&l| l >= 0.5) {
            c.push_str(&format!(" lost {l:.1} points"));
            if let Some(b) = &m.best {
                c.push_str(&format!("; the engine preferred {b}"));
            }
        } else if good {
            c.push_str(" was the engine's first choice, answering the opponent's mistake");
        } else if m.names.len() > 1 {
            c.truncate(c.len() - 2);
        }
        c.push('.');
        if let Some(w) = winrate_line(m) {
            c.push(' ');
            c.push_str(&w);
        }
        if !m.note.is_empty() {
            c.push_str(&format!(" Note: {}", m.note.replace('\n', " ")));
        }
        let writer = ideas.review.as_ref().map(|x| x.writer.as_str()).unwrap_or_default();
        for t in &turning {
            c.push_str(&format!(" Turning point ({writer}): {t}"));
        }
        r = r.add_comment(c);
        if let Some(mo) = mo {
            let cap = format!(
                "Move {}: {} {}{} (ringed in red). Numbers: the engine's line from the position before the move, 1 in blue.\n{}",
                m.number,
                colour_name(m.colour),
                m.mv.gtp(),
                m.names.first().map(|n| format!(", {n}")).unwrap_or_default(),
                a.variation_comment(mo, ideas.get(m.number))
            );
            r = r.add_diagram(moment_diagram(a, mo), cap);
        } else if good {
            let d = Diagram::Go { size: s.size.0.max(s.size.1) as usize, stones: stones_of(&m.after), last: bottom_point(&m.mv), marks: vec![] };
            let cap = format!(
                "Move {}: {} {}{} (ringed in red), a good move: the engine's first choice right after the opponent lost {:.1} points.",
                m.number,
                colour_name(m.colour),
                m.mv.gtp(),
                m.names.first().map(|n| format!(", {n}")).unwrap_or_default(),
                a.moves[i - 1].loss.unwrap_or(0.0)
            );
            r = r.add_diagram(d, cap);
        } else if !turning.is_empty() {
            let d = Diagram::Go { size: s.size.0.max(s.size.1) as usize, stones: stones_of(&m.after), last: bottom_point(&m.mv), marks: vec![] };
            let cap = format!(
                "Move {}: {} {}{} (ringed in red), a turning point: {}",
                m.number,
                colour_name(m.colour),
                m.mv.gtp(),
                m.names.first().map(|n| format!(", {n}")).unwrap_or_default(),
                turning.join(" ")
            );
            r = r.add_diagram(d, cap);
        }
    }
    r = flush(r, &mut run);
    if !s.result.is_empty() {
        r = r.add_comment(format!("Result: {}.", s.result));
    }
    if !a.vars.is_empty() {
        r = r.add_heading("Your variations");
        for v in &a.vars {
            let (head, d) = var_report(a, v);
            r = r.add_comment(head);
            r = r.add_diagram(d.0, d.1);
        }
    }
    r
}

fn var_report(a: &Annotated, v: &PlayerVar) -> (String, (Diagram, String)) {
    let instead = a.moves.get(v.index).map(|m| format!("in place of move {} ({} {})", m.number, colour_name(m.colour), m.mv.gtp())).unwrap_or_else(|| "after the game's last move".to_string());
    let moves: Vec<String> = v
        .line
        .iter()
        .zip(&v.line_names)
        .enumerate()
        .map(|(k, (mv, names))| {
            let mut t = format!("{}. {} {}", k + 1, if mv.player == Some(Colour::W) { "W" } else { "B" }, mv.gtp());
            if let Some(n) = names.first() {
                t.push(' ');
                t.push_str(n);
            }
            t
        })
        .collect();
    let mut head = format!("A variation {instead}: {}.", moves.join("  \u{b7}  "));
    if v.branches > 0 {
        head.push_str(&format!(" It has {} branch{} of its own ({} moves in all; the SGF holds them).", v.branches, if v.branches == 1 { "" } else { "es" }, v.nodes));
    }
    for n in &v.notes {
        head.push_str(&format!(" Note on {n}"));
    }
    let h = a.setup.size.1;
    let mut marks: Vec<GoMark> = vec![];
    for (k, mv) in v.line.iter().enumerate() {
        let Some(p) = bottom_point(mv) else { continue };
        let on = v.after.get(h as usize - 1 - p.1).and_then(|r| r.get(p.0)).is_some_and(|&s| s != 0);
        if !on || marks.iter().any(|x| (x.x, x.y) == p) {
            continue;
        }
        marks.push(GoMark { x: p.0, y: p.1, label: (k + 1).to_string(), style: MarkStyle::Text });
    }
    let last = v.line.last().and_then(bottom_point);
    let d = Diagram::Go { size: a.setup.size.0.max(a.setup.size.1) as usize, stones: stones_of(&v.after), last, marks };
    let cap = format!("Your variation {instead}: the board after its {} move{}, numbered in red in the order played.", v.line.len(), if v.line.len() == 1 { "" } else { "s" });
    (head, (d, cap))
}

pub fn save(a: &Annotated, ideas: &Ideas, base: &Path) -> std::io::Result<(PathBuf, PathBuf)> {
    if let Some(dir) = base.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let sgf = base.with_extension("sgf");
    let pdf = base.with_extension("pdf");
    std::fs::write(&sgf, to_sgf(a, ideas))?;
    to_report(a, ideas).write(&pdf)?;
    Ok((sgf, pdf))
}

pub fn max_ideas() -> usize {
    std::env::var(MAX_ENV).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(DEFAULT_MAX_MOMENTS)
}

pub fn timeout() -> Duration {
    Duration::from_secs(std::env::var(TIMEOUT_ENV).ok().and_then(|v| v.trim().parse().ok()).filter(|&s: &u64| s > 0).unwrap_or(DEFAULT_TIMEOUT_SECS))
}

pub const SYSTEM: &str = "You describe one engine line for a club-level Go player. The engine already chose the \
moves of the line and judged them. You only describe the engine's line: you never choose, suggest or compare moves. \
Use only the facts given, and the background only for general ideas and terms. Write one or two plain sentences on \
the idea behind the line: what it accomplishes (territory, influence, the safety or weakness of a group, a cut or a \
connection, an attack, life and death, a capture, sente or gote, the endgame). Do not name any move or point that is \
not in the line or in the move played, do not give scores or numbers, do not say whether a move is good or bad, and \
do not name any person or book.";

#[derive(Clone, Debug)]
pub struct MomentRequest {
    pub number: usize,
    pub brief: purpose::LineBrief,
    pub request: Request,
    pub bare_prompt: String,
}

fn phase(a: &Annotated, number: usize) -> &'static str {
    let area = (a.setup.size.0.max(2) * a.setup.size.1.max(2)) as usize;
    if number < area / 9 {
        "opening"
    } else if number >= (a.moves.len() * 2 / 3).max(area / 3) {
        "endgame"
    } else {
        "middle game"
    }
}

pub fn background(book: &Book, a: &Annotated, mo: &Moment) -> String {
    let m = &a.moves[mo.index];
    let all: Vec<&String> = m.names.iter().chain(mo.line_names.iter().flatten()).collect();
    let has = |w: &str| all.iter().any(|n| n.contains(w));
    let mut keys: Vec<&str> = vec![];
    if has("capture") || has("atari") || has("snapback") {
        keys.push("7. Capturing races");
    }
    if has("ko") {
        keys.push("8. Ko and seki");
    }
    if has("hane") || has("cut") || has("tiger") || has("bamboo") || has("triangle") || has("keima") || has("jump") {
        keys.push("2. Shape reference");
    }
    match phase(a, m.number) {
        "opening" => keys.extend(["3. Opening principles", "4. Territory v influence"]),
        "endgame" => keys.extend(["9. Endgame values"]),
        _ => keys.extend(["5. Weak groups", "6. Life and death"]),
    }
    keys.push("Rules of thumb used by strong players");
    let keys: Vec<String> = keys.into_iter().map(String::from).collect();
    let sections = iq_books::reference::parse(&book.reference);
    let picked = iq_books::reference::pick(&sections, &keys, REFERENCE_CHARS);
    let parts: Vec<String> = iq_books::reference::in_document_order(&picked).iter().map(|s| s.text.trim().to_string()).collect();
    if parts.is_empty() {
        return String::new();
    }
    format!(
        "BACKGROUND FROM GO BOOKS (general knowledge, not facts about this game: use its ideas and terms to say WHY the line \
works; never take moves or numbers from it; do not name any person or book):\n\n{}",
        parts.join("\n\n")
    )
}

pub fn moment_request(a: &Annotated, mo: &Moment, book: Option<&Book>) -> Option<MomentRequest> {
    let m = &a.moves[mo.index];
    let size = a.setup.size;
    let stones: Vec<Move> = stones_of(&m.before)
        .into_iter()
        .map(|(x, y, s)| Move::new(Some((x as i32, y as i32)), if s == Stone::Black { Colour::B } else { Colour::W }))
        .collect();
    let pv: Vec<String> = mo.line.iter().map(|x| x.gtp()).collect();
    let lines = line_purpose::lines(size, &stones, m.colour, mo.lead_before, &[Candidate { pv, score_lead: mo.line_lead }]);
    let line = lines.into_iter().next()?;
    let mut brief = line.brief.clone();
    for (k, (mv, n)) in mo.line.iter().zip(&mo.line_names).enumerate() {
        if !n.is_empty() {
            brief.facts.insert(k.min(brief.facts.len()), format!("Move {} of the line, {}, is a {}.", k + 1, mv.gtp(), names_text(n)));
        }
    }
    brief.allowed.push(m.mv.gtp());
    brief.allowed.extend(stones.iter().map(|s| s.gtp()));
    let mut p = String::new();
    p.push_str("Game: Go.\n");
    p.push_str(&format!(
        "{}\n",
        line_purpose::position_text(size, m.colour, m.number, (0, 0)).split(" Stones captured").next().unwrap_or_default()
    ));
    p.push_str(&format!("The phase of the game: {}.\n", phase(a, m.number)));
    p.push_str(&format!(
        "Move played in the game: {} {}{}.",
        colour_name(m.colour),
        m.mv.gtp(),
        if m.names.is_empty() { String::new() } else { format!(" ({})", names_text(&m.names)) }
    ));
    if let (Some(b), Some(after)) = (mo.lead_before, m.lead) {
        p.push_str(&format!(" The engine's score lead went from {} to {} (Black's point of view).", lead_text(b), lead_text(after)));
    }
    p.push_str(&format!("\n\nThe engine's line from the same position: {} (score lead after it {}).\n", line.moves.join(" "), line.score));
    p.push_str("Facts of the engine's line, computed by the program:\n");
    for f in &brief.facts {
        p.push_str(&format!("- {f}\n"));
    }
    p.push_str(&format!(
        "\nIn {}, say what the engine's line accomplishes and why it works, using Go terms where they fit (shape, \
thickness, a weak group, sente, territory, influence, a cut or a connection); the main point only. You only describe \
the engine's line; do not choose or suggest moves. Name only points of the engine's line, of the move played or of \
stones on the board. Plain international English for a club player, no idioms, no numbers, no names of people or books.",
        purpose::ASK_LENGTH.replace(" (Nc6, not 9...Nc6)", "")
    ));
    let bare_prompt = p.clone();
    if let Some(bg) = book.map(|bk| background(bk, a, mo)).filter(|t| !t.is_empty()) {
        p = format!("{bg}\n\n=== THE MOMENT ===\n{p}");
    }
    let schema = json!({"type": "object", "properties": {"idea": {"type": "string"}}, "required": ["idea"]});
    let mut request = Request::new(p, schema).with_system(SYSTEM);
    request.max_retries = 1;
    Some(MomentRequest { number: m.number, brief, request, bare_prompt })
}

pub fn accept(answer: &Value, r: &MomentRequest) -> Option<String> {
    let text = answer["idea"].as_str()?;
    purpose::check(text, &r.brief, &looks_like_move)
}

pub fn cache_key(r: &MomentRequest, book: Option<&Book>, model_id: &str) -> String {
    hash_parts(&[SYSTEM, &r.bare_prompt, &book.map(|b| b.hash()).unwrap_or_default(), PROMPT_VERSION, model_id])
}

pub trait Describer: Send + Sync {
    fn ask(&self, req: &Request) -> Result<Value, String>;
    fn model_id(&self) -> String;
    fn writer(&self) -> String;
}

pub struct OnlineDescriber {
    setting: Config,
    client: iq_llm::Client,
}

impl Describer for OnlineDescriber {
    fn ask(&self, req: &Request) -> Result<Value, String> {
        if self.setting.current_backend() != Backend::Online {
            return Err("the language model setting is no longer online".into());
        }
        self.client.ask_json(req).map_err(|e| self.setting.plain_error(&e))
    }
    fn model_id(&self) -> String {
        iq_books::cache::model_id(self.client.config())
    }
    fn writer(&self) -> String {
        Backend::Online.writer().to_string()
    }
}

pub fn describer_for(cfg: &Config) -> Option<Box<dyn Describer>> {
    match cfg.current_backend() {
        Backend::Online => {
            let mut fixed = cfg.clone().with_backend(Backend::Online);
            fixed.timeout_secs = timeout().as_secs();
            Some(Box::new(OnlineDescriber { setting: cfg.clone(), client: iq_llm::Client::new(fixed) }))
        }
        Backend::Local | Backend::None => None,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub ideas: Ideas,
    pub total: usize,
    pub asked: usize,
    pub from_cache: usize,
    pub failed: usize,
    pub no_answer: usize,
    pub unusable: usize,
    pub cancelled: bool,
}

pub fn explain(
    a: &Annotated,
    describer: &dyn Describer,
    book: Option<&Book>,
    cache: Option<&Cache>,
    max: usize,
    cancel: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(usize, usize, &Ideas),
) -> Outcome {
    let mut ms: Vec<&Moment> = a.moments.iter().collect();
    ms.sort_by(|x, y| a.moves[y.index].loss.partial_cmp(&a.moves[x.index].loss).unwrap_or(std::cmp::Ordering::Equal));
    ms.truncate(max);
    let total = ms.len();
    let mut out = Outcome { total, ideas: Ideas { by_move: BTreeMap::new(), writer: Some(describer.writer()), review: None }, ..Outcome::default() };
    let model = describer.model_id();
    for (i, mo) in ms.into_iter().enumerate() {
        if cancel() {
            out.cancelled = true;
            break;
        }
        match moment_request(a, mo, book) {
            Some(r) => {
                let key = cache_key(&r, book, &model);
                let answer = match cache.and_then(|c| c.load(&key)) {
                    Some(v) => {
                        out.from_cache += 1;
                        Some(v)
                    }
                    None => {
                        out.asked += 1;
                        let res = describer.ask(&r.request);
                        if let (Some(c), Ok(v)) = (cache, &res) {
                            let _ = c.store(&key, v);
                        }
                        res.ok()
                    }
                };
                match (answer.is_some(), answer.as_ref().and_then(|v| accept(v, &r))) {
                    (_, Some(t)) => {
                        out.ideas.by_move.insert(r.number, t);
                    }
                    (false, None) => {
                        out.failed += 1;
                        out.no_answer += 1;
                    }
                    (true, None) => {
                        out.failed += 1;
                        out.unusable += 1;
                    }
                }
            }
            None => {
                out.failed += 1;
                out.unusable += 1;
            }
        }
        progress(i + 1, total, &out.ideas);
    }
    if out.ideas.is_empty() {
        out.ideas.writer = None;
    }
    out
}

pub fn explain_for_game(
    a: &Annotated,
    describer: &dyn Describer,
    max: usize,
    cancel: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(usize, usize, &Ideas),
) -> Outcome {
    let book = Book::for_topic(crate::commentary::BOOK_TOPIC);
    let cache = crate::commentary::cache();
    explain(a, describer, book.as_ref(), cache.as_ref(), max, cancel, progress)
}

pub fn progress_text(done: usize, total: usize) -> String {
    format!("Adding explanations to the annotated SGF and PDF... {done} of {total}.")
}
