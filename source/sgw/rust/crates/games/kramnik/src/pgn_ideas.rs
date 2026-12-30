// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::Duration;

use iq_books::cache::{hash_parts, Cache};
use iq_books::Book;
use iq_llm::purpose::{self, LineBrief};
use iq_llm::{Backend, Config, Request};
use serde_json::{json, Value};

use crate::fen::from_fen;
use crate::line_purpose::{self, looks_like_move};
use crate::rules::{sqname, Color, Kind};
use crate::summary::{fmt_eval, Facts, MoveFacts};

pub const DEFAULT_MAX: usize = 8;
pub const MAX_ENV: &str = "KRAMNIK_PGN_IDEAS";
pub const DEFAULT_TIMEOUT_SECS: u64 = 45;
pub const TIMEOUT_ENV: &str = "KRAMNIK_PGN_IDEAS_TIMEOUT";
pub const PROMPT_VERSION: &str = "kc-pgn-ideas-2";
pub const REFERENCE_CHARS: usize = 4500;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ideas {
    pub by_ply: BTreeMap<usize, String>,
    pub writer: Option<String>,
}

impl Ideas {
    pub fn get(&self, ply: usize) -> Option<&str> {
        self.by_ply.get(&ply).map(String::as_str)
    }
    pub fn len(&self) -> usize {
        self.by_ply.len()
    }
    pub fn is_empty(&self) -> bool {
        self.by_ply.is_empty()
    }
}

pub fn max_moments() -> usize {
    std::env::var(MAX_ENV).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(DEFAULT_MAX)
}

pub fn timeout() -> Duration {
    Duration::from_secs(std::env::var(TIMEOUT_ENV).ok().and_then(|v| v.trim().parse().ok()).filter(|&s: &u64| s > 0).unwrap_or(DEFAULT_TIMEOUT_SECS))
}

pub fn key_moments(f: &Facts, max: usize) -> Vec<usize> {
    let mut c: Vec<&MoveFacts> = f.moves.iter().filter(|m| m.recommended.is_some() && !m.pv_uci.is_empty()).collect();
    c.sort_by(|a, b| b.loss.cmp(&a.loss).then(a.ply.cmp(&b.ply)));
    let mut v: Vec<usize> = c.iter().take(max).map(|m| m.ply).collect();
    v.sort_unstable();
    v
}

pub const SYSTEM: &str = "You describe one engine line for a club-level chess player. The engine already chose the \
moves of the line and judged them. You only describe the engine's line: you never choose, suggest or compare moves. \
Use only the facts given, and the background only for general ideas and terms. Write one or two plain sentences on \
the idea behind the line: what it accomplishes (a plan, a threat, piece placement, king safety, pawn structure, a \
tactic, or in this variant a self-capture idea when the facts show one). Do not name any move or square that is not \
in the line or in the move played, do not give scores or numbers, do not say whether a move is good or bad, and do \
not name any person or book.";

#[derive(Clone, Debug)]
pub struct Moment {
    pub ply: usize,
    pub line: line_purpose::Line,
    pub brief: LineBrief,
    pub request: Request,
    pub bare_prompt: String,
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

fn numbered(m: &MoveFacts) -> String {
    format!("{}{} {}", m.move_number, if m.side == "white" { "." } else { "..." }, m.san)
}

fn reference_keys(m: &MoveFacts, line_selfcap: bool) -> Vec<String> {
    let mut k: Vec<&str> = vec![];
    if line_selfcap || m.themes.iter().any(|t| t == "self-capture") {
        k.push("Self-capture variant");
    }
    let has = |x: &str| m.explain.iter().any(|e| e.kind == x);
    if has("hanging") || has("threat") || m.class == "blunder" {
        k.push("Tactics and blunder-check");
    }
    if has("king") {
        k.push("King safety");
    }
    if has("undeveloped") {
        k.push("Development, tempo");
    }
    if has("pawn-break") {
        k.push("Pawn structure");
    }
    if has("blocked") {
        k.push("Minor pieces");
    }
    match m.phase.as_str() {
        "opening" => k.push("Opening errors"),
        "endgame" => k.extend(["J1. Principles", "King and pawn"]),
        _ => {}
    }
    k.extend(["Plans and planning", "Centre and space"]);
    k.into_iter().map(String::from).collect()
}

pub fn background(book: &Book, m: &MoveFacts, line_selfcap: bool) -> String {
    let sections = iq_books::reference::parse(&book.reference);
    let picked = iq_books::reference::pick(&sections, &reference_keys(m, line_selfcap), REFERENCE_CHARS);
    let mut parts: Vec<String> = iq_books::reference::in_document_order(&picked).iter().map(|s| s.text.trim().to_string()).collect();
    if line_selfcap || m.themes.iter().any(|t| t == "self-capture") {
        let fw = iq_books::reference::parse(&book.framework);
        if let Some(s) = fw.iter().find(|s| s.heading.to_lowercase().contains("self-capture")) {
            parts.push(s.text.trim().to_string());
        }
    }
    if parts.is_empty() {
        return String::new();
    }
    format!(
        "BACKGROUND FROM CHESS BOOKS (general knowledge, not facts about this game: use its ideas and terms to say WHY the line \
works; never take moves or numbers from it; do not name any person or book):\n\n{}",
        parts.join("\n\n")
    )
}

pub fn moment(f: &Facts, ply: usize, book: Option<&Book>) -> Option<Moment> {
    let m = f.moves.get(ply.checked_sub(1)?)?;
    let (b, turn, ep, _, _) = from_fen(&m.fen_before).ok()?;
    let side_cp = if turn == Color::W { m.eval_before } else { -m.eval_before };
    let lines = line_purpose::lines(&b, turn, ep, ply, &[(m.pv_uci.clone(), side_cp, None)]);
    let line = lines.into_iter().next()?;
    let line_selfcap = crate::export::line_has_selfcap(&m.fen_before, &line.ucis);
    let mut brief = line.brief.clone();
    brief.allowed.push(m.san.clone());
    let (from, to) = (m.uci.get(0..2).unwrap_or(""), m.uci.get(2..4).unwrap_or(""));
    brief.allowed.extend([from.to_string(), to.to_string()]);
    brief.allowed.extend((0..64).filter(|&i| b[i].is_some()).map(sqname));
    let mover = sq_index(from).and_then(|i| b[i]).map_or("piece", |p| piece_word(p.kind));
    let side = if m.side == "white" { "White" } else { "Black" };
    let mut p = String::new();
    p.push_str("Game: Kramnik Chess (chess in which a piece may also capture a piece of its own side, a self-capture; there is no castling).\n");
    p.push_str(&format!("Position before the move (FEN): {}\n", m.fen_before));
    p.push_str(&format!("{}\n", line_purpose::position_text(&b, turn, ply)));
    p.push_str(&format!(
        "Move played in the game: {} ({side}'s {mover} from {from} to {to}{}). The engine's score went from {} to {} (White's point of view: plus is good for White).\n",
        numbered(m),
        if m.themes.iter().any(|t| t == "self-capture") { ", a self-capture" } else { "" },
        fmt_eval(m.eval_before),
        fmt_eval(m.eval_after)
    ));
    if !m.explain.is_empty() {
        p.push_str("What the program found about the move played:\n");
        for e in &m.explain {
            p.push_str(&format!("- {}\n", e.text));
        }
    }
    p.push_str(&format!("\nThe engine's line from the same position: {} (engine score {}).\n", line.texts.join(" "), line.score));
    p.push_str("Facts of the engine's line, computed by the program:\n");
    for x in &line.brief.facts {
        p.push_str(&format!("- {x}\n"));
    }
    p.push_str(&format!(
        "\nIn {}, say what the engine's line accomplishes and why it works: its plan, threat, piece placement, king \
safety, pawn structure or tactic; the main point only. You only describe the engine's line; do not choose or suggest \
moves. Name only moves of the engine's line and the move played, and squares of those moves or of pieces on the \
board. Plain international English for a club player, no idioms, no numbers, no names of people or books.",
        purpose::ASK_LENGTH
    ));
    let bare_prompt = p.clone();
    if let Some(bg) = book.map(|bk| background(bk, m, line_selfcap)).filter(|t| !t.is_empty()) {
        p = format!("{bg}\n\n=== THE MOMENT ===\n{p}");
    }
    let schema = json!({"type": "object", "properties": {"idea": {"type": "string"}}, "required": ["idea"]});
    let mut request = Request::new(p, schema).with_system(SYSTEM);
    request.max_retries = 1;
    Some(Moment { ply, line, brief, request, bare_prompt })
}

fn sq_index(s: &str) -> Option<usize> {
    (0..64).find(|&i| sqname(i) == s)
}

pub fn accept(answer: &Value, m: &Moment) -> Option<String> {
    let text = answer["idea"].as_str()?;
    let t = purpose::check(text, &m.brief, &looks_like_move)?;
    Some(t.replace(['{', '}'], ""))
}

pub fn cache_key(m: &Moment, book: Option<&Book>, model_id: &str) -> String {
    hash_parts(&[SYSTEM, &m.bare_prompt, &book.map(|b| b.hash()).unwrap_or_default(), PROMPT_VERSION, model_id])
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
    f: &Facts,
    describer: &dyn Describer,
    book: Option<&Book>,
    cache: Option<&Cache>,
    max: usize,
    cancel: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(usize, usize, &Ideas),
) -> Outcome {
    let plies = key_moments(f, max);
    let mut out = Outcome { total: plies.len(), ideas: Ideas { by_ply: BTreeMap::new(), writer: Some(describer.writer()) }, ..Outcome::default() };
    let model = describer.model_id();
    for (i, &ply) in plies.iter().enumerate() {
        if cancel() {
            out.cancelled = true;
            break;
        }
        match moment(f, ply, book) {
            Some(m) => {
                let key = cache_key(&m, book, &model);
                let answer = match cache.and_then(|c| c.load(&key)) {
                    Some(v) => {
                        out.from_cache += 1;
                        Some(v)
                    }
                    None => {
                        out.asked += 1;
                        let r = describer.ask(&m.request);
                        if let (Some(c), Ok(v)) = (cache, &r) {
                            let _ = c.store(&key, v);
                        }
                        r.ok()
                    }
                };
                match (answer.is_some(), answer.as_ref().and_then(|v| accept(v, &m))) {
                    (_, Some(t)) => {
                        out.ideas.by_ply.insert(ply, t);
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
        progress(i + 1, plies.len(), &out.ideas);
    }
    if out.ideas.is_empty() {
        out.ideas.writer = None;
    }
    out
}

pub fn explain_for_game(
    f: &Facts,
    describer: &dyn Describer,
    max: usize,
    cancel: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(usize, usize, &Ideas),
) -> Outcome {
    let book = Book::for_topic(crate::coach_notes::BOOK_TOPIC);
    let cache = crate::coach_notes::cache();
    explain(f, describer, book.as_ref(), cache.as_ref(), max, cancel, progress)
}

pub fn done_text(explained: usize, total: usize, no_answer: usize, unusable: usize, saved: &str) -> String {
    let answered = total.saturating_sub(no_answer);
    if explained == 0 {
        return match (no_answer, unusable) {
            (0, 0) => format!("No explanations were added. Saved {saved}"),
            (_, 0) => format!("No explanations were added: the language model did not answer ({no_answer} of {total} engine lines). Saved {saved}"),
            _ => format!(
                "No explanations were added: the language model answered {answered} of {total} engine lines, but none of the answers could be used (they named moves outside the line, gave numbers or judged). Saved {saved}"
            ),
        };
    }
    let mut t = format!("{explained} of {total} engine lines explained");
    if no_answer > 0 {
        t += &format!("; {no_answer} without an answer from the language model");
    }
    if unusable > 0 {
        t += &format!("; {unusable} answer{} could not be used", if unusable == 1 { "" } else { "s" });
    }
    format!("{t}. Saved {saved}")
}

pub fn progress_text(done: usize, total: usize) -> String {
    format!("Adding explanations to the PGN... {done} of {total}. Click \"Cancel explanations\" to stop.")
}
