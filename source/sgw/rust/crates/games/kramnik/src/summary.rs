// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::{self, BLUNDER, DECIDED, MATE};
use crate::fen::to_fen;
use crate::kansas::Moment;
use crate::kansas_core::find;
use crate::rules::*;
use crate::uci_engine::EngineEnv;
use iq_engine::UciProc;
use serde::Serialize;

pub const DEFAULT_NODES: u32 = 200_000;
pub const HASH_MB: u32 = 32;
pub const MISTAKE: i32 = 100;
pub const INACCURACY: i32 = 50;
pub const PV_PLIES: usize = 6;
pub const SWING: i32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct PosSearch {
    pub eval: i32,
    pub best: Option<String>,
    pub pv: Vec<String>,
}

fn setup(p: &mut UciProc, env: &EngineEnv) -> Result<(), String> {
    let e = |x: std::io::Error| x.to_string();
    for c in [
        "uci".to_string(),
        format!("setoption name VariantPath value {}", env.variants),
        "setoption name UCI_Variant value kramnik".to_string(),
        "setoption name Threads value 1".to_string(),
        format!("setoption name Hash value {HASH_MB}"),
        "isready".to_string(),
    ] {
        p.send(&c).map_err(e)?;
    }
    p.wait("readyok").map_err(|_| "engine ended".to_string())?;
    Ok(())
}

pub fn search_game(
    env: &EngineEnv,
    uci_moves: &[String],
    nodes: u32,
    progress: Option<&mut dyn FnMut(usize, usize)>,
    cancel: Option<&mut dyn FnMut() -> bool>,
) -> Result<Option<Vec<PosSearch>>, String> {
    search_game_from(env, None, uci_moves, nodes, progress, cancel)
}

fn start_of(start: Option<&str>) -> Result<(Board, Color, Option<u8>, u32, u32), String> {
    match start {
        Some(f) => crate::fen::from_fen(f),
        None => Ok((init_board(), Color::W, None, 0, 1)),
    }
}

pub fn search_game_from(
    env: &EngineEnv,
    start: Option<&str>,
    uci_moves: &[String],
    nodes: u32,
    mut progress: Option<&mut dyn FnMut(usize, usize)>,
    mut cancel: Option<&mut dyn FnMut() -> bool>,
) -> Result<Option<Vec<PosSearch>>, String> {
    let (b0, turn0, ep0, _, _) = start_of(start)?;
    let base = match start {
        Some(f) => format!("position fen {f}"),
        None => "position startpos".to_string(),
    };
    let mut p = UciProc::spawn(&env.binary, &[], &env.extra_env).map_err(|e| e.to_string())?;
    let r = (|| -> Result<Option<Vec<PosSearch>>, String> {
        let e = |x: std::io::Error| x.to_string();
        setup(&mut p, env)?;
        let (mut b, mut turn, mut ep, mut out) = (b0, turn0, ep0, vec![]);
        for i in 0..=uci_moves.len() {
            if let Some(c) = cancel.as_mut() {
                if c() {
                    return Ok(None);
                }
            }
            let s = if legal_moves(&b, turn, ep).is_empty() {
                let eval = if in_check(&b, turn) { if turn == Color::W { -MATE } else { MATE } } else { 0 };
                PosSearch { eval, best: None, pv: vec![] }
            } else {
                p.send("ucinewgame").map_err(e)?;
                p.send("isready").map_err(e)?;
                p.wait("readyok").map_err(|_| "engine ended".to_string())?;
                let pos = if i > 0 { format!("{base} moves {}", uci_moves[..i].join(" ")) } else { base.clone() };
                p.send(&pos).map_err(e)?;
                p.send(&format!("go nodes {nodes}")).map_err(e)?;
                let (mut score, mut pv, mut best) = (0, vec![], None);
                loop {
                    let Some(line) = p.read_line() else { return Err("engine ended".into()) };
                    if line.starts_with("info") && line.contains(" score ") && !line.contains("bound") {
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
                        if let Some(j) = t.iter().position(|x| *x == "pv") {
                            pv = t[j + 1..].iter().take(PV_PLIES).map(|s| s.to_string()).collect();
                        }
                    } else if let Some(rest) = line.strip_prefix("bestmove") {
                        let bm = rest.split_whitespace().next().unwrap_or("");
                        if bm != "(none)" && bm != "0000" && !bm.is_empty() {
                            best = Some(bm.to_string());
                        }
                        break;
                    }
                }
                PosSearch { eval: if turn == Color::W { score } else { -score }, best, pv }
            };
            out.push(s);
            if let Some(pr) = progress.as_mut() {
                pr(i, uci_moves.len());
            }
            if i < uci_moves.len() {
                let m = find(&b, turn, ep, &uci_moves[i]).ok_or("illegal move in the game")?;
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

pub fn classify_move(before: i32, after: i32, mover_white: bool, played_best: bool) -> (i32, &'static str, bool) {
    let (b, a) = (before.clamp(-DECIDED, DECIDED), after.clamp(-DECIDED, DECIDED));
    let decided = before.abs() >= DECIDED && after.abs() >= DECIDED && (before > 0) == (after > 0);
    let raw = if mover_white { b - a } else { a - b };
    let loss = if decided { 0 } else { raw.max(0) };
    let class = if played_best {
        "best"
    } else if loss >= BLUNDER {
        "blunder"
    } else if loss >= MISTAKE {
        "mistake"
    } else if loss >= INACCURACY {
        "inaccuracy"
    } else {
        "good"
    };
    (loss, class, decided)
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

pub fn material_balance(b: &Board) -> i32 {
    b.iter().flatten().map(|p| if p.color == Color::W { value(p.kind) } else { -value(p.kind) }).sum()
}

pub fn piece_material(b: &Board) -> i32 {
    b.iter().flatten().filter(|p| p.kind != Kind::P).map(|p| value(p.kind)).sum()
}

pub fn phase(piece_material: i32, move_number: usize) -> &'static str {
    if piece_material <= 26 {
        "endgame"
    } else if move_number <= 10 && piece_material >= 50 {
        "opening"
    } else {
        "middlegame"
    }
}

pub fn is_mate_score(cp: i32) -> bool {
    cp.abs() > MATE - 1000
}

pub fn fmt_eval(cp: i32) -> String {
    if is_mate_score(cp) {
        format!("{}M{}", if cp > 0 { "+" } else { "-" }, MATE - cp.abs())
    } else {
        format!("{:+.2}", cp as f64 / 100.0)
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Recommended {
    pub san: String,
    pub line_san: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct MoveFacts {
    pub ply: usize,
    pub move_number: usize,
    pub side: String,
    pub san: String,
    pub uci: String,
    pub fen_before: String,
    pub eval_before: i32,
    pub eval_after: i32,
    pub loss: i32,
    pub class: String,
    pub decided: bool,
    pub phase: String,
    pub themes: Vec<String>,
    pub material_before: i32,
    pub material_after: i32,
    pub material_swing: i32,
    pub best_move_uci: Option<String>,
    pub best_move_san: Option<String>,
    pub pv_uci: Vec<String>,
    pub pv_san: Vec<String>,
    pub recommended: Option<Recommended>,
    pub turning_point: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub explain: Vec<crate::explain::Fact>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Default)]
pub struct SideCounts {
    pub moves: usize,
    pub best: usize,
    pub good: usize,
    pub inaccuracies: usize,
    pub mistakes: usize,
    pub blunders: usize,
    pub average_loss: i32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TurningPoint {
    pub ply: usize,
    pub side: String,
    pub san: String,
    pub kind: String,
    pub loss: i32,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Settings {
    pub engine: String,
    pub variant: String,
    pub threads: u32,
    pub hash_mb: u32,
    pub nodes: u32,
    pub pv_plies: usize,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct AidsUsed {
    pub summary: Vec<String>,
    pub timeline: Vec<String>,
    pub moves: Vec<(usize, String)>,
}

impl AidsUsed {
    pub fn text(&self) -> String {
        let mut s = format!("Aids used: {}.", self.summary.join("; "));
        if !self.timeline.is_empty() {
            s.push_str(&format!(" When: {}.", self.timeline.join("; ")));
        }
        s
    }

    pub fn mark(&self, ply: usize) -> Option<String> {
        self.moves.iter().find(|(p, _)| *p == ply).map(|(_, a)| format!("Played with {a} on."))
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Facts {
    pub version: u32,
    pub settings: Settings,
    pub event: String,
    pub site: String,
    pub date: String,
    pub white: String,
    pub black: String,
    pub result: String,
    pub plies: usize,
    pub evals: Vec<i32>,
    pub moves: Vec<MoveFacts>,
    pub white_counts: SideCounts,
    pub black_counts: SideCounts,
    pub turning_points: Vec<TurningPoint>,
    pub self_capture_moments: Vec<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coach: Option<crate::coach_notes::CoachNotes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writer: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<(usize, String)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aids: Option<AidsUsed>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<(String, String)>,
}

pub fn table_notes(f: &Facts, ply: usize) -> Vec<String> {
    f.notes.iter().filter(|(p, _)| *p == ply).map(|(_, t)| t.clone()).collect()
}

#[derive(Clone, Debug)]
pub struct Meta {
    pub white: String,
    pub black: String,
    pub result: String,
    pub site: String,
    pub date: String,
}

fn pv_san(b: &Board, turn: Color, ep: Option<u8>, pv: &[String]) -> Vec<String> {
    let (mut b, mut turn, mut ep) = (*b, turn, ep);
    let mut out = vec![];
    for u in pv.iter().take(PV_PLIES) {
        let Some(m) = find(&b, turn, ep, u) else { break };
        out.push(san_of(&b, &m, ep));
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
    }
    out
}

fn side_name(c: Color) -> &'static str {
    if c == Color::W { "white" } else { "black" }
}

fn fnum(ply: usize, white: bool) -> String {
    format!("{}{}", (ply + 1) / 2, if white { "." } else { "..." })
}

fn is_loss_class(c: &str) -> bool {
    matches!(c, "inaccuracy" | "mistake" | "blunder")
}

pub fn build_facts(meta: &Meta, uci_moves: &[String], searches: &[PosSearch], moments: &[Moment], nodes: u32) -> Result<Facts, String> {
    build_facts_from(meta, None, uci_moves, searches, moments, nodes)
}

pub fn build_facts_from(meta: &Meta, start: Option<&str>, uci_moves: &[String], searches: &[PosSearch], moments: &[Moment], nodes: u32) -> Result<Facts, String> {
    if searches.len() != uci_moves.len() + 1 {
        return Err("one search per position is needed".into());
    }
    let evals: Vec<i32> = searches.iter().map(|s| s.eval).collect();
    let blunder_plies: Vec<(usize, i32)> = analysis::blunders(&evals);
    let (mut b, mut turn, mut ep, mut half, mut full) = start_of(start)?;
    let mut moves = vec![];
    for (i, u) in uci_moves.iter().enumerate() {
        let m = find(&b, turn, ep, u).ok_or_else(|| format!("illegal move {u}"))?;
        let san = san_of(&b, &m, ep);
        let (before, after) = (&searches[i], &searches[i + 1]);
        let mover_white = turn == Color::W;
        let played_best = before.best.as_deref() == Some(u.as_str());
        let (loss, class, decided) = classify_move(before.eval, after.eval, mover_white, played_best);
        let nb = apply_move(&b, &m);
        let (mb, ma) = (material_balance(&b), material_balance(&nb));
        let swing = if mover_white { ma - mb } else { mb - ma };
        let mut themes = vec![];
        if m.kind == MoveKind::Enemy || m.kind == MoveKind::Ep {
            themes.push("capture".to_string());
        }
        if m.kind == MoveKind::SelfCap {
            themes.push("self-capture".to_string());
        }
        if in_check(&nb, turn.opp()) {
            themes.push("check".to_string());
        }
        if m.promo.is_some() {
            themes.push("promotion".to_string());
        }
        if swing.abs() >= SWING {
            themes.push("material-swing".to_string());
        }
        let best_move_san = before.best.as_ref().and_then(|bu| find(&b, turn, ep, bu)).map(|bm| san_of(&b, &bm, ep));
        let line = pv_san(&b, turn, ep, &before.pv);
        let recommended = if is_loss_class(class) {
            best_move_san.as_ref().map(|s| Recommended { san: s.clone(), line_san: if line.is_empty() { vec![s.clone()] } else { line.clone() } })
        } else {
            None
        };
        let key = is_loss_class(class) || m.kind == MoveKind::SelfCap || moments.iter().any(|mo| mo.ply == i) || blunder_plies.iter().any(|&(p, _)| p == i + 1);
        let explain = if key { crate::explain::explain(&b, turn, ep, &m, full, &before.pv, &after.pv) } else { vec![] };
        moves.push(MoveFacts {
            ply: i + 1,
            move_number: full as usize,
            side: side_name(turn).into(),
            san,
            uci: u.clone(),
            fen_before: to_fen(&b, turn, ep, half, full),
            eval_before: before.eval,
            eval_after: after.eval,
            loss,
            class: class.into(),
            decided,
            phase: phase(piece_material(&b), full as usize).into(),
            themes,
            material_before: mb,
            material_after: ma,
            material_swing: swing,
            best_move_uci: before.best.clone(),
            best_move_san,
            pv_uci: before.pv.clone(),
            pv_san: line,
            recommended,
            turning_point: false,
            explain,
        });
        let pawn = b[m.frm as usize].map_or(false, |p| p.kind == Kind::P);
        half = if pawn || m.kind != MoveKind::Move { 0 } else { half + 1 };
        full += (turn == Color::B) as u32;
        b = nb;
        ep = ep_after(&m);
        turn = turn.opp();
    }
    let mut tps: Vec<TurningPoint> = vec![];
    for &(ply, loss) in &blunder_plies {
        let mv = &moves[ply - 1];
        tps.push(TurningPoint {
            ply,
            side: mv.side.clone(),
            san: mv.san.clone(),
            kind: "blunder".into(),
            loss,
            text: format!("{} {}: a blunder, it lost {:.1} pawns.", fnum(ply, mv.side == "white"), mv.san, loss as f64 / 100.0),
        });
    }
    for mo in moments {
        let ply = mo.ply + 1;
        tps.push(TurningPoint { ply, side: side_name(mo.side).into(), san: mo.san.clone(), kind: format!("self-capture-{}", mo.kind), loss: mo.loss, text: crate::kansas::describe_with_unit(mo, " pawns") });
    }
    tps.sort_by(|a, c| (a.ply, &a.kind).cmp(&(c.ply, &c.kind)));
    for tp in &tps {
        if let Some(mv) = moves.get_mut(tp.ply - 1) {
            mv.turning_point = true;
        }
    }
    let counts = |side: &str| {
        let mut c = SideCounts::default();
        let mut sum = 0;
        for mv in moves.iter().filter(|m| m.side == side) {
            c.moves += 1;
            sum += mv.loss;
            match mv.class.as_str() {
                "best" => c.best += 1,
                "good" => c.good += 1,
                "inaccuracy" => c.inaccuracies += 1,
                "mistake" => c.mistakes += 1,
                _ => c.blunders += 1,
            }
        }
        c.average_loss = if c.moves > 0 { sum / c.moves as i32 } else { 0 };
        c
    };
    Ok(Facts {
        version: 1,
        settings: Settings { engine: "Fairy-Stockfish".into(), variant: "kramnik".into(), threads: 1, hash_mb: HASH_MB, nodes, pv_plies: PV_PLIES },
        event: "Kramnik Chess Variant".into(),
        site: meta.site.clone(),
        date: meta.date.clone(),
        white: meta.white.clone(),
        black: meta.black.clone(),
        result: meta.result.clone(),
        plies: uci_moves.len(),
        evals,
        white_counts: counts("white"),
        black_counts: counts("black"),
        moves,
        turning_points: tps,
        table: vec![],
        notes: vec![],
        self_capture_moments: moments.iter().map(Moment::to_json).collect(),
        coach: None,
        writer: None,
        aids: None,
        tags: vec![],
    })
}

pub fn facts_json(f: &Facts) -> String {
    let mut s = serde_json::to_string_pretty(f).expect("facts serialize");
    s.push('\n');
    s
}

pub fn nag(class: &str) -> &'static str {
    match class {
        "blunder" => "??",
        "mistake" => "?",
        "inaccuracy" => "?!",
        _ => "",
    }
}

fn counts_text(c: &SideCounts) -> String {
    let n = |k: usize, one: &str, many: &str| format!("{k} {}", if k == 1 { one } else { many });
    format!("{}, {}, {}, {} best of {} moves", n(c.blunders, "blunder", "blunders"), n(c.mistakes, "mistake", "mistakes"), n(c.inaccuracies, "inaccuracy", "inaccuracies"), c.best, c.moves)
}

fn clean(s: &str) -> String {
    s.replace(['{', '}'], "")
}

pub fn summary_comment(f: &Facts) -> String {
    let mut s = format!(
        "Engine summary ({}, {} nodes per position). White: {}. Black: {}.",
        crate::export::PLAIN_ENGINE,
        f.settings.nodes,
        counts_text(&f.white_counts),
        counts_text(&f.black_counts)
    );
    if f.turning_points.is_empty() {
        s.push_str(" No turning points.");
    } else {
        s.push_str(" Turning points: ");
        let parts: Vec<String> = f.turning_points.iter().map(|t| format!("{} {} ({})", fnum(t.ply, t.side == "white"), t.san, t.kind)).collect();
        s.push_str(&parts.join("; "));
        s.push('.');
    }
    if let Some(a) = &f.aids {
        s.push(' ');
        s.push_str(&a.text());
    }
    clean(&s)
}

pub fn move_comment(mv: &MoveFacts, turning: &[&TurningPoint]) -> Option<String> {
    let lost = is_loss_class(&mv.class);
    let selfcap = mv.themes.iter().any(|t| t == "self-capture");
    if !lost && !selfcap && turning.is_empty() {
        return None;
    }
    let mut parts = vec![format!("{} to {}.", fmt_eval(mv.eval_before), fmt_eval(mv.eval_after))];
    if lost {
        let mut c = mv.class.clone();
        c[..1].make_ascii_uppercase();
        parts.push(format!("{c}, it lost {:.2} pawns.", mv.loss as f64 / 100.0));
        if let Some(r) = &mv.recommended {
            parts.push(format!("Better was {}.", r.san));
        }
    }
    if selfcap {
        parts.push("Self-capture.".into());
    }
    for t in turning {
        if t.kind != "blunder" {
            parts.push(t.text.clone());
        }
    }
    Some(clean(&parts.join(" ")))
}

pub fn variation_text(mv: &MoveFacts) -> Option<String> {
    let r = mv.recommended.as_ref()?;
    let white = mv.side == "white";
    let mut out = vec![];
    for (k, san) in r.line_san.iter().enumerate() {
        let ply = mv.ply + k;
        let w = (k % 2 == 0) == white;
        if w {
            out.push(format!("{}. {san}", (ply + 1) / 2));
        } else if k == 0 {
            out.push(format!("{}... {san}", (ply + 1) / 2));
        } else {
            out.push(san.clone());
        }
    }
    Some(format!("({})", out.join(" ")))
}

pub fn annotated_pgn(f: &Facts) -> String {
    annotated_pgn_with(f, &crate::pgn_ideas::Ideas::default())
}

fn annotated_note(f: &Facts, mv: &MoveFacts) -> String {
    let mut parts: Vec<String> = vec![];
    for t in f.turning_points.iter().filter(|t| t.ply == mv.ply && t.kind != "blunder") {
        parts.push(t.text.clone());
    }
    if let Some(k) = f.coach.as_ref().and_then(|c| c.pgn_note(mv.ply)) {
        parts.push(k);
    }
    parts.extend(table_notes(f, mv.ply));
    if let Some(k) = f.aids.as_ref().and_then(|a| a.mark(mv.ply)) {
        parts.push(k);
    }
    clean(&parts.join(" "))
}

fn engine_line(mv: &MoveFacts, idea: Option<&str>) -> Option<String> {
    let r = mv.recommended.as_ref()?;
    let white = mv.side == "white";
    let mut toks: Vec<String> = vec![];
    let mut need = true;
    for (k, san) in r.line_san.iter().enumerate() {
        let n = (mv.ply + k + 1) / 2;
        if (k % 2 == 0) == white {
            toks.push(format!("{n}. {san}"));
        } else if need {
            toks.push(format!("{n}... {san}"));
        } else {
            toks.push(san.clone());
        }
        need = false;
        if k == 0 {
            if let Some(t) = idea {
                toks.push(format!("{{ {} }}", clean(t)));
                need = true;
            }
        }
    }
    let tag = crate::export::eval_tag(mv.eval_before);
    if crate::export::line_has_selfcap(&mv.fen_before, &mv.pv_uci) {
        let moves: Vec<String> = toks.iter().filter(|t| !t.starts_with('{')).cloned().collect();
        let mut t = format!("Engine line, as text because it holds a self-capture (legal only in Kramnik Chess), score {tag}: {}.", moves.join(" "));
        if let Some(i) = idea {
            t.push(' ');
            t.push_str(&clean(i));
        }
        return Some(format!("{{ {t} }}"));
    }
    toks.push(format!("{{ [%eval {tag}] }}"));
    Some(format!("({})", toks.join(" ")))
}

fn engine_line_words(mv: &MoveFacts, idea: Option<&str>) -> Option<String> {
    let v = variation_text(mv)?;
    let mut t = format!("The engine's line instead of it (score {}): {}.", crate::export::eval_tag(mv.eval_before), v.trim_start_matches('(').trim_end_matches(')'));
    if let Some(i) = idea {
        t.push(' ');
        t.push_str(&clean(i));
    }
    Some(t)
}

pub fn annotated_pgn_with(f: &Facts, ideas: &crate::pgn_ideas::Ideas) -> String {
    let mut annotator = crate::export::annotator(f);
    if let Some(w) = ideas.writer.as_ref().filter(|_| !ideas.is_empty()) {
        annotator.push_str(&format!("; explanations of the engine's lines written by the {w}"));
    }
    let parts = crate::export::parts(f);
    let n = parts.len();
    let mut out: Vec<String> = vec![];
    for (i, part) in parts.iter().enumerate() {
        let last = i + 1 == n;
        let result = if last { f.result.as_str() } else { "*" };
        let mut hdr = vec![
            ("Event", f.event.clone()),
            ("Site", f.site.clone()),
            ("Date", f.date.clone()),
            ("Round", crate::export::round(i + 1, n)),
            ("White", f.white.clone()),
            ("Black", f.black.clone()),
            ("Result", result.to_string()),
            ("Annotator", annotator.clone()),
            ("PlyCount", part.moves.len().to_string()),
        ];
        if let Some(fen) = &part.start_fen {
            hdr.push(("SetUp", "1".into()));
            hdr.push(("FEN", fen.clone()));
        }
        hdr.extend(f.tags.iter().map(|(k, v)| (k.as_str(), v.clone())));
        let hdr: Vec<String> = hdr.iter().map(|(k, v)| format!("[{k} \"{}\"]", v.replace('"', "'"))).collect();
        let mut toks: Vec<String> = vec![];
        if i == 0 {
            let mut t = summary_comment(f);
            for l in &f.table {
                t.push(' ');
                t.push_str(&clean(l));
            }
            if n > 1 {
                t.push_str(&format!(" Because of self-captures the game is split into {n} parts; each later part starts from the position after the self-capture."));
            }
            toks.push(format!("{{ {t} }}"));
            if let Some(c) = f.coach.as_ref().and_then(|c| c.pgn_summary()) {
                toks.push(format!("{{ {} }}", clean(&c)));
            }
        }
        if let Some(sc) = part.started_by {
            toks.push(format!("{{ {} }}", clean(&crate::export::part_start_comment(sc, i + 1, n))));
        }
        for mv in &part.moves {
            let num = if mv.side == "white" { format!("{}.", mv.move_number) } else { format!("{}...", mv.move_number) };
            toks.push(format!("{num} {}{}", mv.san, nag(&mv.class)));
            let note = annotated_note(f, mv);
            toks.push(format!("{{ [%eval {}]{}{note} }}", crate::export::eval_tag(mv.eval_after), if note.is_empty() { "" } else { " " }));
            if let Some(v) = engine_line(mv, ideas.get(mv.ply)) {
                toks.push(v);
            }
        }
        if let Some(sc) = part.ended_by {
            let mut c = crate::export::part_end_comment(sc, i + 1, n);
            let note = annotated_note(f, sc);
            if !note.is_empty() {
                c.push(' ');
                c.push_str(&note);
            }
            if let Some(t) = engine_line_words(sc, ideas.get(sc.ply)) {
                c.push(' ');
                c.push_str(&t);
            }
            toks.push(format!("{{ {} }}", clean(&c)));
        }
        if last && part.moves.is_empty() && part.started_by.is_some() {
            toks.push(format!("{{ The game ended in this position: {}. }}", f.result));
        }
        toks.push(result.to_string());
        out.push(format!("{}\n\n{}\n", hdr.join("\n"), crate::export::wrap(&toks)));
    }
    out.join("\n")
}

pub fn head_text(f: &Facts) -> String {
    let mut lines = vec![
        format!("{} (White): {}.", f.white, counts_text(&f.white_counts)),
        format!("{} (Black): {}.", f.black, counts_text(&f.black_counts)),
    ];
    if f.turning_points.is_empty() {
        lines.push("Turning points: none.".into());
    } else {
        lines.push("Turning points:".into());
        let mut seen: Vec<(usize, usize)> = vec![];
        for t in &f.turning_points {
            if let Some(&(_, at)) = seen.iter().find(|(p, _)| *p == t.ply) {
                let more = t.text.split_once(": ").map_or(t.text.as_str(), |(_, r)| r);
                let more = more.split(" It cost ").next().unwrap_or(more).trim_end();
                let line: &mut String = &mut lines[at];
                line.push(' ');
                line.push_str(more);
            } else {
                seen.push((t.ply, lines.len()));
                lines.push(format!("  {}", t.text));
            }
        }
    }
    lines.join("\n")
}

pub fn readable_text(f: &Facts) -> String {
    let mut out = vec![];
    for mv in &f.moves {
        let white = mv.side == "white";
        let mut line = format!("{} {}{}", fnum(mv.ply, white), mv.san, nag(&mv.class));
        let tps: Vec<&TurningPoint> = f.turning_points.iter().filter(|t| t.ply == mv.ply).collect();
        let noted = move_comment(mv, &tps).is_some();
        if noted {
            line.push_str(&format!("   ({} to {})", fmt_eval(mv.eval_before), fmt_eval(mv.eval_after)));
        }
        out.push(line);
        if noted {
            if is_loss_class(&mv.class) {
                let mut c = mv.class.clone();
                c[..1].make_ascii_uppercase();
                out.push(format!("      {c}: it lost {:.2} pawns.", mv.loss as f64 / 100.0));
            }
            if mv.themes.iter().any(|t| t == "self-capture") {
                out.push("      Self-capture.".into());
            }
            for t in tps.iter().filter(|t| t.kind != "blunder") {
                out.push(format!("      {}", t.text));
            }
            if let Some(v) = variation_text(mv) {
                out.push(format!("      Better: {v}"));
            }
        }
    }
    out.join("\n")
}

pub fn summarize(env: &EngineEnv, meta: &Meta, uci_moves: &[String], moments: &[Moment], nodes: u32) -> Result<Facts, String> {
    let s = search_game(env, uci_moves, nodes, None, None)?.ok_or("cancelled")?;
    build_facts(meta, uci_moves, &s, moments, nodes)
}
