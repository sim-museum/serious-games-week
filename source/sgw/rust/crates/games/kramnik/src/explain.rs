// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::uci_of;
use crate::insight::{attackers, features, name, pieces, val};
use crate::kansas_core::find;
use crate::rules::*;
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Fact {
    pub kind: String,
    pub concept: String,
    pub text: String,
    pub anchors: Vec<String>,
}

fn side_word(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

fn label(full: u32, c: Color, san: &str) -> String {
    if c == Color::W { format!("{full}.{san}") } else { format!("{full}...{san}") }
}

fn words(n: usize) -> &'static str {
    ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"].get(n).copied().unwrap_or("many")
}

fn times(n: usize) -> String {
    match n {
        1 => "once".into(),
        2 => "twice".into(),
        n => format!("{} times", words(n)),
    }
}

fn bal(b: &Board) -> i32 {
    b.iter().flatten().map(|p| if p.color == Color::W { val(p.kind) } else { -val(p.kind) }).sum()
}

fn ahead(bal: i32) -> String {
    if bal == 0 {
        "material is level".into()
    } else {
        format!("{} is ahead by material worth {} pawn{}", if bal > 0 { "White" } else { "Black" }, if bal.abs() > 10 { "more than ten" } else { words(bal.unsigned_abs() as usize) }, if bal.abs() == 1 { "" } else { "s" })
    }
}

fn file_char(i: usize) -> char {
    (b'a' + (i & 7) as u8) as char
}

struct Step {
    color: Color,
    kind: MoveKind,
    captured: Option<Piece>,
    piece: Piece,
    to: usize,
    after: Board,
}

struct Line {
    text: String,
    end: Board,
    steps: Vec<Step>,
}

fn walk(b0: &Board, turn0: Color, ep0: Option<u8>, full0: u32, ucis: &[String]) -> Line {
    let (mut b, mut turn, mut ep, mut full) = (*b0, turn0, ep0, full0);
    let (mut parts, mut steps) = (vec![], vec![]);
    for (k, u) in ucis.iter().enumerate() {
        let Some(m) = find(&b, turn, ep, u) else { break };
        let san = san_of(&b, &m, ep);
        let piece = b[m.frm as usize].expect("piece");
        let captured = match m.kind {
            MoveKind::Enemy | MoveKind::SelfCap => b[m.to as usize],
            MoveKind::Ep => m.ep.and_then(|s| b[s as usize]),
            MoveKind::Move => None,
        };
        parts.push(if turn == Color::W {
            format!("{full}.{san}")
        } else if k == 0 {
            format!("{full}...{san}")
        } else {
            san
        });
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        if turn == Color::B {
            full += 1;
        }
        steps.push(Step { color: turn, kind: m.kind, captured, piece, to: m.to as usize, after: b });
        turn = turn.opp();
    }
    Line { text: parts.join(" "), end: b, steps }
}

fn gain(start: &Board, line: &Line, who: Color) -> i32 {
    let d = bal(&line.end) - bal(start);
    if who == Color::W { d } else { -d }
}

fn biggest_win(line: &Line, winner: Color) -> Option<Kind> {
    line.steps.iter().filter(|s| s.color == winner && matches!(s.kind, MoveKind::Enemy | MoveKind::Ep)).filter_map(|s| s.captured).map(|p| p.kind).max_by_key(|k| val(*k))
}

fn quiet_mob(b: &Board, color: Color) -> [usize; 64] {
    let mut m = [0usize; 64];
    for mv in pseudo_moves(b, color, None) {
        if mv.kind != MoveKind::SelfCap {
            m[mv.frm as usize] += 1;
        }
    }
    m
}

fn king_flight(b: &Board, color: Color) -> usize {
    let Some(k) = king_sq(b, color) else { return 0 };
    pseudo_moves(b, color, None).iter().filter(|m| m.frm as usize == k && m.kind != MoveKind::SelfCap && !attacked(b, m.to as usize, color.opp())).count()
}

struct Hang {
    sq: usize,
    piece: Piece,
    att: usize,
    def: usize,
    low: Kind,
}

fn hanging(nb: &Board, mover: Color, moved_to: usize) -> Vec<Hang> {
    let mut out = vec![];
    for sq in pieces(nb, mover, None) {
        let p = nb[sq].unwrap();
        if p.kind == Kind::K || (p.kind == Kind::P && sq != moved_to) {
            continue;
        }
        let att = attackers(nb, sq, mover.opp());
        if att.is_empty() {
            continue;
        }
        let def = attackers(nb, sq, mover).into_iter().filter(|&a| a != sq).count();
        let low = att.iter().map(|&a| nb[a].unwrap().kind).min_by_key(|k| if *k == Kind::K { 99 } else { val(*k) }).unwrap();
        let lowv = if low == Kind::K { 99 } else { val(low) };
        if def == 0 || lowv < val(p.kind) {
            out.push(Hang { sq, piece: p, att: att.len(), def, low });
        }
    }
    out.sort_by_key(|h| (-val(h.piece.kind), h.sq));
    out.truncate(2);
    out
}

fn exposure(b: &Board, c: Color) -> Vec<String> {
    let Some(k) = king_sq(b, c) else { return vec![] };
    let (kr, kc) = ((k >> 3) as i32, (k & 7) as i32);
    let pawn_on = |f: usize, col: Color| (0..8).any(|r| matches!(b[r * 8 + f], Some(p) if p.kind == Kind::P && p.color == col));
    let mut out = vec![];
    for f in (kc - 1).max(0)..=(kc + 1).min(7) {
        let f = f as usize;
        let (own, enemy) = (pawn_on(f, c), pawn_on(f, c.opp()));
        if !own && !enemy {
            out.push(format!("the open {}-file", file_char(f)));
        } else if !own {
            out.push(format!("the half-open {}-file", file_char(f)));
        }
    }
    for (dr, dc) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
        let (mut r, mut col, mut last, mut n) = (kr + dr, kc + dc, k, 0);
        let mut first_own = false;
        while (0..8).contains(&r) && (0..8).contains(&col) {
            let s = (r * 8 + col) as usize;
            match b[s] {
                None => {
                    last = s;
                    n += 1;
                }
                Some(p) => {
                    first_own = p.color == c;
                    break;
                }
            }
            r += dr;
            col += dc;
        }
        if n >= 3 && !first_own {
            out.push(format!("the open diagonal {}-{}", sqname(k), sqname(last)));
        }
    }
    out
}

fn king_zone_counts(b: &Board, c: Color) -> (usize, usize) {
    let Some(k) = king_sq(b, c) else { return (0, 0) };
    let g = geo();
    let zone: Vec<usize> = std::iter::once(k).chain(g.king[k].iter().map(|&x| x as usize)).collect();
    let uniq = |by: Color| {
        let mut v: Vec<usize> = zone.iter().flat_map(|&s| attackers(b, s, by)).filter(|&a| b[a].unwrap().kind != Kind::K).collect();
        v.sort_unstable();
        v.dedup();
        v.len()
    };
    (uniq(c.opp()), uniq(c))
}

fn push_anchor(v: &mut Vec<String>, w: &str) {
    let w = w.to_lowercase();
    if !v.contains(&w) {
        v.push(w);
    }
}

struct Anchors<'a> {
    excl: &'a [usize],
}

impl Anchors<'_> {
    fn make(&self, base: &[&str], sqs: &[usize], kinds: &[Kind]) -> Vec<String> {
        let mut v = vec![];
        for w in base {
            push_anchor(&mut v, w);
        }
        for k in kinds {
            push_anchor(&mut v, name(*k));
        }
        for &s in sqs {
            if !self.excl.contains(&s) {
                push_anchor(&mut v, &sqname(s));
            }
        }
        v
    }
}

pub fn explain(b: &Board, turn: Color, ep: Option<u8>, m: &Move, full: u32, best_pv: &[String], reply_pv: &[String]) -> Vec<Fact> {
    let mover = turn;
    let opp = turn.opp();
    let san = san_of(b, m, ep);
    let lab = label(full, mover, &san);
    let nb = apply_move(b, m);
    let ep2 = ep_after(m);
    let moved = b[m.frm as usize].expect("piece");
    let played_uci = uci_of(m);
    let mut excl = vec![m.frm as usize, m.to as usize];
    if let Some(bm) = best_pv.first().and_then(|u| find(b, turn, ep, u)) {
        excl.push(bm.frm as usize);
        excl.push(bm.to as usize);
    }
    let an = Anchors { excl: &excl };
    let next_full = full + (turn == Color::B) as u32;
    let reply = walk(&nb, opp, ep2, next_full, reply_pv);
    let reply_loss = -gain(&nb, &reply, mover);
    let mut out: Vec<Fact> = vec![];
    let fact = |kind: &str, concept: &str, text: String, anchors: Vec<String>| Fact { kind: kind.into(), concept: concept.into(), text, anchors };
    let phase_early = full <= 12;

    let hang = hanging(&nb, mover, m.to as usize);
    let win_text = || {
        let piece = biggest_win(&reply, opp).map(|k| format!(" a {}", name(k))).unwrap_or_else(|| " material".into());
        format!("In the engine's reply line {} {} wins{} and {}.", reply.text, side_word(opp), piece, ahead(bal(&reply.end)))
    };
    if !hang.is_empty() {
        let mut parts = vec![];
        let (mut sqs, mut kinds) = (vec![], vec![]);
        for h in &hang {
            let def = if h.def == 0 { "nothing defends it".to_string() } else { format!("it is defended only {}", times(h.def)) };
            let cheaper = if h.def > 0 { ", and the weakest attacker is cheaper than the piece" } else { "" };
            parts.push(format!("After {lab} the {} on {} is attacked {} by a {} at the least, and {def}{cheaper}.", name(h.piece.kind), sqname(h.sq), times(h.att), name(h.low)));
            sqs.push(h.sq);
            kinds.push(h.piece.kind);
            kinds.push(h.low);
        }
        if reply_loss >= 1 {
            parts.push(win_text());
            if let Some(k) = biggest_win(&reply, opp) {
                kinds.push(k);
            }
        }
        out.push(fact("hanging", "hanging_pieces", parts.join(" "), an.make(&["hanging", "undefended", "unprotected", "attacked", "defended", "protected", "loose"], &sqs, &kinds)));
    } else if reply_loss >= 1 {
        let mut kinds = vec![];
        if let Some(k) = biggest_win(&reply, opp) {
            kinds.push(k);
        }
        out.push(fact("threat", "opponent_threats", format!("After {lab} the opponent has a strong reply. {}", win_text()), an.make(&["threat", "threatens", "reply", "wins"], &[], &kinds)));
    }

    let (mb, ma) = (quiet_mob(b, mover), quiet_mob(&nb, mover));
    let mut blocked: Vec<(usize, usize, usize)> = pieces(&nb, mover, None)
        .into_iter()
        .filter(|&s| s != m.to as usize && matches!(nb[s], Some(p) if matches!(p.kind, Kind::N | Kind::B | Kind::R | Kind::Q)) && b[s] == nb[s])
        .filter(|&s| (ma[s] == 0 && mb[s] > 0) || (mb[s] >= ma[s] + 4 && ma[s] * 2 <= mb[s]))
        .map(|s| (s, mb[s], ma[s]))
        .collect();
    blocked.sort_by_key(|&(s, b0, a0)| (std::cmp::Reverse(b0 - a0), s));
    blocked.truncate(2);
    if !blocked.is_empty() {
        let mut parts = vec![];
        let (mut sqs, mut kinds) = (vec![], vec![]);
        for &(s, _, a0) in &blocked {
            let pn = name(nb[s].unwrap().kind);
            if a0 == 0 {
                parts.push(format!("{lab} blocks the {pn} on {}: it has no moves left.", sqname(s)));
            } else {
                parts.push(format!("{lab} cramps the {pn} on {}: most of its squares are gone.", sqname(s)));
            }
            sqs.push(s);
            kinds.push(nb[s].unwrap().kind);
        }
        let (s0, _, _) = blocked[0];
        let concept = if rank_of_home(s0, mover) { "development" } else { "piece_activity" };
        out.push(fact("blocked", concept, parts.join(" "), an.make(&["blocks", "blocked", "cramps", "shuts", "trapped", "mobility", "stuck"], &sqs, &kinds)));
    }

    let undev: Vec<usize> = features(&nb, mover).side(mover).undeveloped.clone();
    if !undev.is_empty() && phase_early && !matches!(moved.kind, Kind::N | Kind::B) && (matches!(moved.kind, Kind::Q | Kind::R | Kind::K) || (undev.len() >= 3 && full >= 4)) {
        let list: Vec<String> = undev.iter().map(|&s| format!("the {} on {}", name(nb[s].unwrap().kind), sqname(s))).collect();
        let tail = if moved.kind == Kind::Q { ", while the queen has already moved" } else { "" };
        let kinds: Vec<Kind> = undev.iter().map(|&s| nb[s].unwrap().kind).collect();
        out.push(fact(
            "undeveloped",
            "development",
            format!("After {lab} {} has not yet developed {}; they still stand on the first rank{tail}.", side_word(mover), list.join(", ")),
            an.make(&["undeveloped", "develop", "developed", "development"], &undev, &kinds),
        ));
    }

    let strikes = |step: &Step| -> Option<usize> {
        if step.piece.kind != Kind::P || step.kind != MoveKind::Move {
            return None;
        }
        let (r, c) = ((step.to >> 3) as i32, (step.to & 7) as i32);
        let tr = r + if step.color == Color::W { -1 } else { 1 };
        [c - 1, c + 1].into_iter().filter(|cc| (0..8).contains(cc) && (0..8).contains(&tr)).map(|cc| (tr * 8 + cc) as usize).find(|&t| matches!(step.after[t], Some(p) if p.kind == Kind::P && p.color == step.color.opp()))
    };
    let played_line = walk(b, turn, ep, full, std::slice::from_ref(&played_uci));
    let mut played_break = false;
    if let Some(step) = played_line.steps.first() {
        if let Some(t) = strikes(step) {
            played_break = true;
            let concept = if matches!(t & 7, 3 | 4) { "centre" } else { "pawn_breaks" };
            out.push(fact("pawn-break", concept, format!("{lab} is a pawn break: the pawn strikes at the pawn on {}.", sqname(t)), an.make(&["break", "strikes", "strike", "undermine", "challenge", "challenges"], &[t], &[])));
        }
    }
    let best_line = walk(b, turn, ep, full, best_pv);
    if best_pv.first().map(String::as_str) != Some(played_uci.as_str()) || !played_break {
        for (k, step) in best_line.steps.iter().enumerate() {
            if step.color != mover {
                continue;
            }
            if let Some(t) = strikes(step) {
                if k == 0 && played_break {
                    break;
                }
                let mv_label = best_line.text.split(' ').nth(k).unwrap_or("").to_string();
                let concept = if matches!(t & 7, 3 | 4) { "centre" } else { "pawn_breaks" };
                out.push(fact("pawn-break", concept, format!("The engine's line {} has the pawn break {mv_label}, which strikes at the pawn on {}.", best_line.text, sqname(t)), an.make(&["break", "strikes", "strike", "undermine", "challenge", "challenges"], &[t], &[])));
                break;
            }
        }
    }

    let (eb, ea) = (exposure(b, mover), exposure(&nb, mover));
    let enemy_force = nb.iter().flatten().filter(|p| p.color == opp && matches!(p.kind, Kind::Q | Kind::R | Kind::B | Kind::N)).map(|p| val(p.kind)).sum::<i32>();
    let enemy_queen = !pieces(&nb, opp, Some(Kind::Q)).is_empty();
    if ea.len() > eb.len() && (enemy_queen || enemy_force >= 13) {
        let ksq = king_sq(&nb, mover).unwrap();
        let (att, def) = king_zone_counts(&nb, mover);
        let aim = if att == 0 { format!("no {} piece aims at the squares around it yet", side_word(opp)) } else { format!("{} {} piece{} aim{} at the squares around it, and {}", words(att), side_word(opp), if att == 1 { "" } else { "s" }, if att == 1 { "s" } else { "" }, if def == 0 { "nothing guards them".to_string() } else { format!("{} of its own pieces guard{} them", words(def), if def == 1 { "s" } else { "" }) }) };
        let sentence = format!("After {lab} the {} king on {} has {} beside it; {aim}.", side_word(mover).to_lowercase(), sqname(ksq), ea.join(" and "));
        out.push(fact("king", "king_safety", sentence, an.make(&["king", "exposed", "shelter", "half-open", "file", "diagonal", "safety"], &[ksq], &[])));
    }

    if m.kind == MoveKind::SelfCap {
        let gone = b[m.to as usize].map(|p| p.kind).unwrap_or(Kind::P);
        let mut effects: Vec<String> = vec![];
        let (mut sqs, mut kinds) = (vec![m.to as usize], vec![gone]);
        let line_of = |s: usize, k: Kind| -> String {
            let (sf, ff, tf) = (s & 7, m.frm as usize & 7, m.to as usize & 7);
            let (sr, fr, tr) = (s >> 3, m.frm as usize >> 3, m.to as usize >> 3);
            if matches!(k, Kind::R | Kind::Q) && (sf == ff || sf == tf) {
                format!("the {}-file", file_char(s))
            } else if matches!(k, Kind::R | Kind::Q) && (sr == fr || sr == tr) {
                "the rank".to_string()
            } else {
                "the diagonal".to_string()
            }
        };
        for s in pieces(&nb, mover, None) {
            let p = nb[s].unwrap();
            if s == m.to as usize || !matches!(p.kind, Kind::R | Kind::Q | Kind::B) || b[s] != nb[s] {
                continue;
            }
            if ma[s] >= mb[s] + 2 {
                effects.push(format!("it opens {} for the {} on {}", line_of(s, p.kind), name(p.kind), sqname(s)));
                sqs.push(s);
                kinds.push(p.kind);
            } else if mb[s] >= ma[s] + 2 {
                effects.push(format!("it closes {} for the {} on {}", line_of(s, p.kind), name(p.kind), sqname(s)));
                sqs.push(s);
                kinds.push(p.kind);
            }
        }
        if val(gone) >= 3 {
            let mat = |c: Color| -> i32 { pieces(&nb, c, None).iter().map(|&s| nb[s].map_or(0, |p| if p.kind == Kind::K { 0 } else { val(p.kind) })).sum() };
            let opp = if mover == Color::W { Color::B } else { Color::W };
            let side = if mover == Color::W { "White" } else { "Black" };
            let behind = if mat(mover) < mat(opp) { format!(", so {side} is now behind in material") } else { String::new() };
            effects.insert(0, format!("it removes its own {} from the board{behind}", name(gone)));
        }
        let (fb, fa) = (king_flight(b, mover), king_flight(&nb, mover));
        if fa > fb {
            effects.push("it gives the king more escape squares".into());
        } else if fa < fb {
            effects.push("it takes escape squares away from the king".into());
        }
        if ma[m.to as usize] >= mb[m.frm as usize] + 3 {
            effects.push(format!("the {} now reaches many more squares", name(moved.kind)));
            kinds.push(moved.kind);
        }
        let head = format!("{lab} captures its own {} on {}", name(gone), sqname(m.to as usize));
        let sentence = if effects.is_empty() { format!("{head}; it opens no line for another piece.") } else { format!("{head}: {}.", effects.join(", and ")) };
        out.push(fact("self-capture", "self_capture", sentence, an.make(&["self-capture", "own", "opens", "opened", "closes", "file", "diagonal", "escape", "material", "removes"], &sqs, &kinds)));
    }

    let g = gain(b, &best_line, mover);
    if g >= 1 && !best_line.steps.is_empty() {
        let piece = biggest_win(&best_line, mover).map(|k| format!("a {}", name(k))).unwrap_or_else(|| "material".into());
        let kinds: Vec<Kind> = biggest_win(&best_line, mover).into_iter().collect();
        out.push(fact(
            "material",
            "check_captures",
            format!("In the engine's line {} {} wins {}; at the end of the line {}.", best_line.text, side_word(mover), piece, ahead(bal(&best_line.end))),
            an.make(&["material", "ahead", "wins", "win", "winning"], &[], &kinds),
        ));
    }
    out
}

fn rank_of_home(s: usize, c: Color) -> bool {
    crate::insight::rank_of(s, c) == 1
}
