// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::summary::{fmt_eval, Facts, MoveFacts};
use iq_llm::{AnalysisRequest, Config, LlmError, Question, Transcript};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BookRef {
    pub id: &'static str,
    pub concept: &'static str,
    pub book: &'static str,
    pub topic: &'static str,
}

const SILMAN: &str = "a book on judging a position by its imbalances";
const AMATEUR: &str = "a book on how club players misjudge positions";
const SEIRAWAN: &str = "a strategy course for club players";
const SOLTIS: &str = "a book on choosing a move";
const AAGAARD: &str = "a positional chess course";
const ENDINGS: &str = "an endgame reference";
const PLAY: &str = "a first course in chess principles";
const TACTICS: &str = "a tactics course";
const LOGICAL: &str = "a book of games explained move by move";
const ACADEMY: &str = "the Kramnik Academy (this app)";

macro_rules! b {
    ($id:expr, $concept:expr, $book:expr, $topic:expr) => {
        BookRef { id: $id, concept: $concept, book: $book, topic: $topic }
    };
}

pub const BOOKS: &[BookRef] = &[
    b!("development", "bring all the pieces into play early, minor pieces before the queen", PLAY, "developing the pieces"),
    b!("centre", "fight for the centre with pawns and pieces", SEIRAWAN, "the centre and space"),
    b!("king_safety", "keep the king safe and be careful when it is exposed", LOGICAL, "the safety of the king"),
    b!("pawn_structure", "pawn structure: weak, isolated, doubled and passed pawns", SILMAN, "pawn structure"),
    b!("piece_activity", "place the pieces on active squares and improve the worst piece", AAGAARD, "piece activity"),
    b!("forks_pins", "forks, pins, skewers and other short tactics", TACTICS, "forks and pins"),
    b!("check_captures", "before every move check each capture and each check, yours and the opponent's", SOLTIS, "checking captures and threats before moving"),
    b!("hanging_pieces", "do not leave a piece undefended or attacked more often than defended", LOGICAL, "keeping pieces protected"),
    b!("opponent_threats", "ask what the opponent wants to do after your move", AMATEUR, "the opponent's threats"),
    b!("candidate_moves", "list the candidate moves and compare them instead of playing the first idea", SOLTIS, "choosing a move"),
    b!("prophylaxis", "stop the opponent's plan before it starts", AAGAARD, "prophylaxis"),
    b!("weak_squares", "weak squares and outposts for the pieces", SILMAN, "weak squares and outposts"),
    b!("open_files", "rooks belong on open files and on the seventh rank", SEIRAWAN, "rooks and open files"),
    b!("minor_pieces", "the better minor piece and when to trade", SILMAN, "bishop against knight"),
    b!("space", "a space advantage and how to use it", SEIRAWAN, "space"),
    b!("back_rank", "back-rank weakness and escape squares for the king", TACTICS, "back-rank mates"),
    b!("attack", "the initiative and attacking while ahead in development", SILMAN, "the initiative"),
    b!("rook_endings", "rook endings: active rook, cut off the king, rook behind the passed pawn", ENDINGS, "rook endings"),
    b!("king_endgame", "in the endgame the king is a strong piece, bring it to the centre", ENDINGS, "king activity in the endgame"),
    b!("pawn_endings", "king and pawn endings: the opposition and the race of the passed pawns", ENDINGS, "king and pawn endings"),
    b!("converting", "convert an advantage: trade pieces, avoid counterplay, win step by step", SILMAN, "converting an advantage"),
    b!("pawn_breaks", "a pawn break strikes at an enemy pawn to open the position or undermine the centre", SILMAN, "pawn breaks"),
    b!("self_capture", "Kramnik chess: a piece may capture its own piece, which opens lines, escapes a check or sets a trap", ACADEMY, "the self-capture rule"),
];

pub fn lookup(id: &str) -> Option<&'static BookRef> {
    BOOKS.iter().find(|b| b.id == id)
}

pub fn reference_text(id: &str) -> Option<String> {
    lookup(id).map(|b| format!("{}: {}", b.book, b.topic))
}

pub fn concept_name(id: &str) -> String {
    if id == "self_capture" { "self-capture".to_string() } else { id.replace('_', " ") }
}

pub fn reference_sentence(id: &str) -> Option<String> {
    lookup(id).map(|b| format!("This is the {} principle: see {}, on {}.", concept_name(id), b.book, b.topic))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Beginner,
    Intermediate,
}

impl Level {
    pub fn of(rating: Option<i64>) -> Level {
        match rating {
            Some(r) if r >= 1400 => Level::Intermediate,
            _ => Level::Beginner,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Level::Beginner => "beginner",
            Level::Intermediate => "intermediate",
        }
    }
    pub fn a_name(self) -> &'static str {
        match self {
            Level::Beginner => "a beginner",
            Level::Intermediate => "an intermediate",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    pub human_side: Option<String>,
    pub white_rating: Option<i64>,
    pub black_rating: Option<i64>,
}

impl Context {
    pub fn human_rating(&self) -> Option<i64> {
        match self.human_side.as_deref() {
            Some("white") => self.white_rating,
            Some("black") => self.black_rating,
            _ => None,
        }
    }
    pub fn level(&self) -> Level {
        Level::of(self.human_rating())
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CoachNote {
    pub ply: usize,
    pub text: String,
    #[serde(rename = "ref", skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CoachSummary {
    pub text: String,
    pub refs: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CoachNotes {
    pub level: String,
    pub notes: Vec<CoachNote>,
    pub summary: Option<CoachSummary>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MomentInfo {
    pub ply: usize,
    pub sentences: Vec<String>,
    pub allowed: Vec<String>,
    pub anchors: Vec<String>,
}

pub struct Built {
    pub request: AnalysisRequest,
    pub key_plies: Vec<usize>,
    pub level: Level,
    pub moments: Vec<MomentInfo>,
    pub game_ids: Vec<String>,
    pub cache_key: String,
    pub books: Option<iq_books::Background>,
}

pub const MAX_KEY: usize = 8;

fn is_loss(c: &str) -> bool {
    matches!(c, "inaccuracy" | "mistake" | "blunder")
}

fn pawns(cp: i32) -> String {
    format!("{:.2} pawns", cp as f64 / 100.0)
}

pub fn key_moments(f: &Facts, human_side: Option<&str>) -> Vec<usize> {
    let mut score: Vec<(usize, i32)> = vec![];
    let mut add = |ply: usize, s: i32| {
        if let Some(e) = score.iter_mut().find(|e| e.0 == ply) {
            e.1 = e.1.max(s);
        } else {
            score.push((ply, s));
        }
    };
    for t in &f.turning_points {
        add(t.ply, t.loss);
    }
    for m in &f.moves {
        if matches!(m.class.as_str(), "blunder" | "mistake") && human_side.map_or(true, |s| s == m.side) {
            add(m.ply, m.loss);
        }
    }
    score.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    score.truncate(MAX_KEY);
    let mut plies: Vec<usize> = score.into_iter().map(|e| e.0).collect();
    plies.sort_unstable();
    plies
}

fn capitalised(s: &str) -> String {
    let mut c = s.to_string();
    if let Some(r) = c.get_mut(..1) {
        r.make_ascii_uppercase();
    }
    c
}

fn event_text(m: &MoveFacts, human_side: Option<&str>) -> String {
    let num = if m.side == "white" { format!("{}.", m.move_number) } else { format!("{}...", m.move_number) };
    let who = if human_side == Some(m.side.as_str()) { format!("{}, the human player", capitalised(&m.side)) } else { capitalised(&m.side) };
    format!("{num} {} ({who})", m.san)
}

fn transcript(f: &Facts, ctx: &Context, level: Level, moments: &[MomentInfo]) -> Transcript {
    let rating = |r: Option<i64>| r.map_or(String::new(), |r| format!(", rating {r}"));
    let human = |s: &str| if ctx.human_side.as_deref() == Some(s) { ", the human player" } else { "" };
    let mut t = Transcript::new("Kramnik chess", "standard chess without castling; any piece may capture its own pieces (a self-capture)")
        .player("White", format!("{}{}{}", f.white, rating(ctx.white_rating), human("white")))
        .player("Black", format!("{}{}{}", f.black, rating(ctx.black_rating), human("black")))
        .note(format!("Result: {}. Moves played: {}.", f.result, f.plies))
        .note(format!("The reader is {} player. Evaluations are in pawns from White's point of view (positive: White is better, +M3: White mates in 3 moves). They come from the engine {} at {} nodes per position.", level.a_name(), f.settings.engine, f.settings.nodes))
        .note("Each move has its class (best, good, inaccuracy, mistake, blunder), its phase and its themes, all computed by the engine program. Where value was lost the engine's better move and its line are given. Key moments also have \"explanation\" lines: facts about the board computed by the program, and the \"allowed references\" for that moment.");
    for m in &f.moves {
        let mut facts: Vec<(String, String)> = vec![
            ("evaluation before".into(), fmt_eval(m.eval_before)),
            ("evaluation after".into(), fmt_eval(m.eval_after)),
            ("class".into(), m.class.clone()),
            ("phase".into(), m.phase.clone()),
        ];
        if is_loss(&m.class) {
            facts.push(("value lost".into(), pawns(m.loss)));
        }
        if let Some(r) = &m.recommended {
            facts.push(("engine's better move".into(), r.san.clone()));
            facts.push(("engine's line".into(), r.line_san.join(" ")));
        }
        if !m.themes.is_empty() {
            facts.push(("themes".into(), m.themes.join(", ")));
        }
        for tp in f.turning_points.iter().filter(|t| t.ply == m.ply) {
            facts.push(("turning point".into(), tp.text.clone()));
        }
        if let Some(mi) = moments.iter().find(|x| x.ply == m.ply) {
            for s in &mi.sentences {
                facts.push(("explanation".into(), s.clone()));
            }
            facts.push(("allowed references".into(), mi.allowed.iter().map(|id| format!("{id} ({})", lookup(id).map_or("", |b| b.topic))).collect::<Vec<_>>().join("; ")));
        }
        let fr: Vec<(&str, &str)> = facts.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        t.event(event_text(m, ctx.human_side.as_deref()), &fr);
    }
    t
}

fn concept_words(id: &str) -> Vec<String> {
    id.split('_').filter(|w| w.len() >= 4 && !matches!(*w, "pieces" | "piece")).map(String::from).collect()
}

pub fn moment_infos(f: &Facts, key: &[usize]) -> Vec<MomentInfo> {
    let mut out = vec![];
    for &ply in key {
        let Some(m) = f.moves.get(ply.wrapping_sub(1)) else { continue };
        if m.explain.is_empty() {
            continue;
        }
        let (mut allowed, mut anchors) = (vec![], vec![]);
        for x in &m.explain {
            if !allowed.contains(&x.concept) {
                allowed.push(x.concept.clone());
            }
            for a in &x.anchors {
                if !anchors.contains(a) {
                    anchors.push(a.clone());
                }
            }
        }
        for id in &allowed {
            for w in concept_words(id) {
                if !anchors.contains(&w) {
                    anchors.push(w);
                }
            }
        }
        out.push(MomentInfo { ply, sentences: m.explain.iter().map(|x| x.text.clone()).collect(), allowed, anchors });
    }
    out
}

fn id_list_of(ids: &[String]) -> String {
    ids.iter().filter_map(|id| lookup(id)).map(|b| format!("{} = {} ({})", b.id, b.concept, b.topic)).collect::<Vec<_>>().join("; ")
}

pub fn id_list() -> String {
    BOOKS.iter().map(|b| format!("{} = {}", b.id, b.concept)).collect::<Vec<_>>().join("; ")
}

pub fn build_request(f: &Facts, ctx: &Context) -> Built {
    let level = ctx.level();
    let moments = moment_infos(f, &key_moments(f, ctx.human_side.as_deref()));
    let key: Vec<usize> = moments.iter().map(|m| m.ply).collect();
    let mut game_ids: Vec<String> = vec![];
    for m in &moments {
        for id in &m.allowed {
            if !game_ids.contains(id) {
                game_ids.push(id.clone());
            }
        }
    }
    let t = transcript(f, ctx, level, &moments);
    let key_list: Vec<String> = key.iter().map(|p| p.to_string()).collect();
    let reader = if ctx.human_side.is_some() { "the human player" } else { "the players" };
    let level_note = if ctx.human_rating().is_some() { String::new() } else { " (the rating is unknown, so use beginner wording)".to_string() };
    let q_notes = Question::new(
        "notes",
        format!(
            "Write one note for each of these key moments, given by event number (the ply): {}. Each of these events has \"explanation\" lines (facts about the board that the program computed) and its \"allowed references\". For each note: say in words what went wrong or what was right, using only that moment's explanation lines; then give the idea or principle behind it; write 1 or 2 short sentences (at most 40 words in all) in the voice of {} chess book for {} player{level_note}. Give the WHY and the move-specific idea, taken from the explanation lines: the plan, the pawn break or lever, the weak square or file, what the better move would have threatened, and what either side missed; when a self-capture opens a line, name the line it opens. Example of the style (for a different game, do not copy its facts): \"13.Na3 leaves the bishop on d4 guarded only by the pawn on e3, so ...Bxd4 and then ...Qe7+ wins material; keeping the c-pawn at home guarded everything.\" Do not copy the evaluation or the pawn counts: use at most one number in the whole note (move names such as 2.Qd2 do not count). Do not judge the position yourself and do not invent moves. \"ref\" is exactly one of that moment's allowed reference ids. Never name or quote a book and never give a page or chapter number.",
            key_list.join(", "),
            level.a_name(),
            level.a_name(),
        ),
        json!({"type": "array", "items": {"type": "object", "properties": {"ply": {"type": "integer"}, "text": {"type": "string"}, "ref": {"type": "string"}}, "required": ["ply", "text"]}}),
    )
    .about(&key);
    let q_summary = Question::new(
        "summary",
        format!(
            "Write a summary of 2 or 3 short sentences (at most 60 words in all) for {reader}, {} player{level_note}, in the voice of a chess book: the main theme of the game, drawn from the explanation lines of the key moments, and one thing to practise next. Use only the facts shown. \"refs\" lists up to 3 ids from this list: {}. Never name or quote a book and never give a page or chapter number.",
            level.a_name(),
            if game_ids.is_empty() { "none (leave refs empty)".to_string() } else { id_list_of(&game_ids) }
        ),
        json!({"type": "object", "properties": {"text": {"type": "string"}, "refs": {"type": "array", "items": {"type": "string"}}}, "required": ["text"]}),
    );
    let role = "You are a patient chess coach writing like a beginner and intermediate chess book. You explain WHY a move was good or bad, in plain international English, from the facts you are given. Be brief and to the point, in the words chess players use (development, the centre, king safety, a pawn break, a weak square, an open file, a fork, a pin, a hanging piece) where the facts support them. You are not a chess engine: never judge a position or suggest moves yourself, only explain the facts. Kramnik chess has no castling and a piece may capture its own pieces. Never quote books and never mention page or chapter numbers.";
    Built { request: AnalysisRequest::new(role, t, vec![q_notes, q_summary]), key_plies: key, level, moments, game_ids, cache_key: String::new(), books: None }
}

pub const BOOK_TOPIC: &str = "chess";
pub const CACHE_GAME: &str = "kramnik";
pub const PROMPT_VERSION: &str = "kc-brief-1";
pub const REFERENCE_CAP_TOKENS: usize = 3000;

const SUMMARY_NO_NAMES: &str = "Never name or quote a book and never give a page or chapter number.";
const SUMMARY_CULTURE: &str = "Never quote a book and never give a page or chapter number. If an entry of the CULTURE section truly fits this game, you may end with one short sentence that ties it to the facts, following its rules of use; name a person or a book only from that entry.";

pub fn situation(f: &Facts, ctx: &Context, moments: &[MomentInfo]) -> iq_books::Situation {
    let mut s = iq_books::Situation::default();
    let key_moves: Vec<&MoveFacts> = moments.iter().filter_map(|m| f.moves.get(m.ply.wrapping_sub(1))).collect();
    let self_capture = f.moves.iter().any(|m| m.themes.iter().any(|t| t == "self-capture")) || f.turning_points.iter().any(|t| t.kind.starts_with("self-capture"));
    if self_capture {
        s = s.reference("Self-capture variant").tag("variant").tag("sacrifice");
    }
    let kinds: Vec<&str> = key_moves.iter().flat_map(|m| m.explain.iter().map(|x| x.kind.as_str())).collect();
    let has = |k: &str| kinds.contains(&k);
    if has("hanging") || has("threat") || key_moves.iter().any(|m| m.class == "blunder") {
        s = s.reference("Tactics and blunder-check").tag("calculation").tag("accuracy");
    }
    if has("king") {
        s = s.reference("King safety").tag("attack").tag("defence");
    }
    if has("undeveloped") {
        s = s.reference("Development, tempo").tag("development");
    }
    if has("pawn-break") {
        s = s.reference("Pawn structure").tag("structure");
    }
    if has("blocked") {
        s = s.reference("Minor pieces");
    }
    if has("material") || key_moves.iter().any(|m| m.themes.iter().any(|t| t == "material-swing")) {
        s = s.reference("Material");
    }
    let phase = |p: &str| key_moves.iter().any(|m| m.phase == p);
    if phase("opening") {
        s = s.reference("Opening errors").tag("opening");
    }
    if phase("endgame") {
        s = s.reference("J1. Principles").reference("Why endgames go wrong").tag("endgame technique");
    }
    let thrown = key_moves.iter().any(|m| {
        let before = if m.side == "white" { m.eval_before } else { -m.eval_before };
        before >= 200 && m.loss >= 150
    });
    if thrown {
        s = s.reference("Conversion").tag("technique");
    }
    if let Some(side) = ctx.human_side.as_deref() {
        let worst = f.evals.iter().map(|&e| if side == "white" { e } else { -e }).min().unwrap_or(0);
        let saved = match f.result.as_str() {
            "1-0" => side == "white",
            "0-1" => side == "black",
            "1/2-1/2" => true,
            _ => false,
        };
        if worst <= -300 && saved {
            s = s.tag("comeback").tag("resilience");
        }
        let errors = f.moves.iter().filter(|m| m.side == side && matches!(m.class.as_str(), "blunder" | "mistake")).count();
        if errors >= 3 {
            s = s.reference("Psychology and time");
        }
    }
    if f.plies >= 120 {
        s = s.tag("endurance").tag("patience");
    }
    s.reference("Reading engine numbers").reference("Coaching tone patterns").reference("Quick checklists")
}

pub fn build_with_books(f: &Facts, ctx: &Context, book: Option<&iq_books::Book>, recent: &[String], cfg: &Config) -> Built {
    let mut b = build_request(f, ctx);
    b.cache_key = iq_books::cache::key(&b.request, &book.map(|x| x.hash()).unwrap_or_default(), PROMPT_VERSION, cfg);
    let sit = situation(f, ctx, &b.moments);
    let cap = iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS);
    b.books = iq_books::attach(&mut b.request, "chess", book, &sit, recent, cap, iq_books::max_background_chars(cfg));
    if b.books.as_ref().is_some_and(|x| !x.culture_used.is_empty()) {
        if let Some(q) = b.request.questions.iter_mut().find(|q| q.id == "summary") {
            q.text = q.text.replace(SUMMARY_NO_NAMES, SUMMARY_CULTURE);
        }
    }
    b
}

pub fn build_for(f: &Facts, ctx: &Context, cfg: &Config) -> Built {
    build_with_books(f, ctx, iq_books::Book::for_topic(BOOK_TOPIC).as_ref(), &iq_books::culture::recent(BOOK_TOPIC), cfg)
}

pub fn note_used(built: &Built) {
    if let Some(b) = &built.books {
        iq_books::culture::record(BOOK_TOPIC, &b.culture_used);
    }
}

pub fn cache() -> Option<iq_books::cache::Cache> {
    iq_books::cache::Cache::for_game(CACHE_GAME)
}

pub fn ask_cached(cfg: &Config, built: &Built, cache: Option<&iq_books::cache::Cache>) -> (Outcome, bool) {
    let (r, hit) = iq_books::cache::ask_cached(cache.filter(|_| !built.cache_key.is_empty()), &built.cache_key, || {
        let r = iq_llm::Client::new(cfg.clone()).analyze(&built.request);
        note_used(built);
        r
    });
    (finish(built, cfg, r), hit)
}

pub fn count_numbers(text: &str) -> usize {
    text.split_whitespace()
        .filter(|tok| {
            let t = tok.trim_matches(|c: char| "(),;:\"'\u{201c}\u{201d}\u{2018}\u{2019}[]!?".contains(c));
            if !t.chars().any(|c| c.is_ascii_digit()) {
                return false;
            }
            let digits = t.chars().take_while(char::is_ascii_digit).count();
            let rest = &t[digits..];
            if digits > 0 && rest.starts_with('.') {
                let after = rest.trim_start_matches('.');
                if rest.len() - after.len() <= 3 && (after.is_empty() || after.starts_with(|c: char| c.is_alphabetic())) {
                    return false;
                }
            }
            t.chars().all(|c| c.is_ascii_digit() || ".,+-%".contains(c))
        })
        .count()
}

pub fn uses_anchor(text: &str, anchors: &[String]) -> bool {
    let lower = text.to_lowercase();
    let toks: Vec<&str> = lower.split(|c: char| !(c.is_alphanumeric() || c == '-')).map(|w| w.trim_matches('-')).filter(|w| !w.is_empty()).collect();
    anchors.iter().any(|a| toks.contains(&a.as_str()))
}

pub fn looks_like_citation(text: &str) -> bool {
    for tok in text.split_whitespace() {
        let t = tok.trim_matches(|c: char| "(),;:\"'\u{201c}\u{201d}\u{2018}\u{2019}[]".contains(c)).to_lowercase();
        if matches!(t.as_str(), "p." | "pp." | "ch." | "chap." | "chs.") {
            return true;
        }
        for pre in ["p.", "pp.", "ch.", "chap."] {
            if t.strip_prefix(pre).map_or(false, |r| r.starts_with(|c: char| c.is_ascii_digit())) {
                return true;
            }
        }
        let w = t.trim_end_matches(|c: char| !c.is_alphanumeric());
        if matches!(w, "page" | "pages" | "chapter" | "chapters") {
            return true;
        }
    }
    let mut open: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if c == '"' || c == '\u{201c}' || c == '\u{201d}' {
            match open.take() {
                Some(s) => {
                    if text[s..i].split_whitespace().count() >= 4 {
                        return true;
                    }
                }
                None => open = Some(i + c.len_utf8()),
            }
        }
    }
    false
}

fn clean_text(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub const NOTE_SENTENCES: usize = 2;
pub const NOTE_CHARS: usize = 300;
pub const SUMMARY_SENTENCES: usize = 3;
pub const SUMMARY_CHARS: usize = 420;

fn move_number(before: &str, after: &str) -> bool {
    let last = before.rsplit(' ').next().unwrap_or("");
    let num = last.strip_suffix('.').is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    let w = after.split(' ').next().unwrap_or("").trim_start_matches('.');
    let san = w.starts_with("O-O") || (w.starts_with(|c: char| "KQRBNabcdefgh".contains(c)) && w.chars().any(|c| ('1'..='8').contains(&c)));
    num && san
}

fn clip(text: &str, n: usize, chars: usize) -> String {
    iq_llm::brief::clip_with(text, n, chars, &move_number)
}

pub fn validate(built: &Built, answer: &Value) -> (CoachNotes, Vec<String>) {
    let mut dropped = vec![];
    let mut notes: Vec<CoachNote> = vec![];
    for n in answer.get("notes").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
        let ply = n.get("ply").and_then(|p| p.as_u64().or_else(|| p.as_str().and_then(|s| s.trim().parse().ok()))).map(|p| p as usize);
        let raw = clean_text(n.get("text").and_then(Value::as_str).unwrap_or(""));
        let text = clip(&raw, NOTE_SENTENCES, NOTE_CHARS);
        let Some(ply) = ply.filter(|p| built.key_plies.contains(p)) else {
            dropped.push(format!("note dropped: ply {} is not a key moment", n.get("ply").map_or("?".to_string(), |p| p.to_string().trim_matches('"').to_string())));
            continue;
        };
        if text.is_empty() {
            dropped.push(format!("note dropped: ply {ply} has {}", if raw.is_empty() { "no text" } else { "no sentence short enough" }));
            continue;
        }
        if looks_like_citation(&text) {
            dropped.push(format!("note dropped: ply {ply} cites a page, a chapter or a quotation"));
            continue;
        }
        if notes.iter().any(|x| x.ply == ply) {
            dropped.push(format!("note dropped: second note for ply {ply}"));
            continue;
        }
        let info = built.moments.iter().find(|m| m.ply == ply);
        if count_numbers(&text) > 1 {
            dropped.push(format!("note dropped: ply {ply} has more than one number ({})", count_numbers(&text)));
            continue;
        }
        if let Some(mi) = info {
            if !uses_anchor(&text, &mi.anchors) {
                dropped.push(format!("note dropped: ply {ply} restates the numbers and uses no word of the explanation facts or the concept (needs one of: {})", mi.anchors.join(", ")));
                continue;
            }
        }
        let given = n.get("ref").and_then(Value::as_str).map(str::trim).filter(|r| !r.is_empty());
        let allowed: &[String] = info.map_or(&[], |m| m.allowed.as_slice());
        let reference = match (given, allowed.first()) {
            (Some(r), _) if allowed.iter().any(|a| a == r) => Some(r.to_string()),
            (Some(r), Some(first)) => {
                dropped.push(format!("reference replaced: ply {ply} gave \"{r}\", which is not allowed for this moment; used \"{first}\""));
                Some(first.clone())
            }
            (Some(r), None) => {
                dropped.push(format!("reference dropped: ply {ply} gave \"{r}\" but the moment has no allowed references"));
                None
            }
            (None, Some(first)) => {
                dropped.push(format!("reference added: ply {ply} gave none; used \"{first}\""));
                Some(first.clone())
            }
            (None, None) => None,
        };
        if text.len() < raw.len() {
            dropped.push(format!("note shortened: ply {ply} kept its first sentences ({} of {} characters)", text.chars().count(), raw.chars().count()));
        }
        notes.push(CoachNote { ply, text, reference });
    }
    notes.sort_by_key(|n| n.ply);
    let summary = answer.get("summary").and_then(|s| {
        let raw = clean_text(s.get("text").and_then(Value::as_str).unwrap_or(""));
        let text = clip(&raw, SUMMARY_SENTENCES, SUMMARY_CHARS);
        if text.is_empty() {
            dropped.push(if raw.is_empty() { "summary dropped: no text".into() } else { "summary dropped: no sentence short enough".to_string() });
            return None;
        }
        if text.len() < raw.len() {
            dropped.push(format!("summary shortened: kept its first sentences ({} of {} characters)", text.chars().count(), raw.chars().count()));
        }
        if looks_like_citation(&text) {
            dropped.push("summary dropped: it cites a page, a chapter or a quotation".into());
            return None;
        }
        let mut refs: Vec<String> = vec![];
        for r in s.get("refs").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
            let r = r.as_str().unwrap_or("").trim();
            if built.game_ids.iter().any(|g| g == r) {
                if !refs.iter().any(|x| x == r) {
                    refs.push(r.to_string());
                }
            } else {
                dropped.push(format!("reference dropped: summary ref \"{r}\" is not a concept of this game's key moments"));
            }
        }
        Some(CoachSummary { text, refs })
    });
    (CoachNotes { level: built.level.name().to_string(), notes, summary }, dropped)
}

impl CoachNotes {
    pub fn reading(&self) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        if let Some(s) = &self.summary {
            for id in &s.refs {
                if let Some(t) = reference_sentence(id) {
                    if !out.contains(&t) {
                        out.push(t);
                    }
                }
            }
        }
        out
    }

    pub fn window_text(&self, f: &Facts) -> String {
        let mut out: Vec<String> = vec![];
        for n in &self.notes {
            let Some(m) = f.moves.get(n.ply.wrapping_sub(1)) else { continue };
            let num = if m.side == "white" { format!("{}.", m.move_number) } else { format!("{}...", m.move_number) };
            let mut head = format!("{num} {}   {} ({} to {}", m.san, capitalised(&m.class), fmt_eval(m.eval_before), fmt_eval(m.eval_after));
            if is_loss(&m.class) {
                head.push_str(&format!(", it lost {}", pawns(m.loss)));
            }
            head.push(')');
            out.push(head);
            out.push(format!("      {}", n.text));
            if let Some(r) = n.reference.as_deref().and_then(reference_sentence) {
                out.push(format!("      {r}"));
            }
        }
        if let Some(s) = &self.summary {
            if !out.is_empty() {
                out.push(String::new());
            }
            out.push("Summary".into());
            out.push(s.text.clone());
            out.extend(self.reading());
        }
        if out.is_empty() {
            out.push("The coach gave no usable notes this time.".into());
        }
        out.join("\n")
    }

    pub fn pgn_summary(&self) -> Option<String> {
        let s = self.summary.as_ref()?;
        let mut t = format!("Coach: {}", s.text);
        for r in self.reading() {
            t.push(' ');
            t.push_str(&r);
        }
        Some(t)
    }

    pub fn pgn_note(&self, ply: usize) -> Option<String> {
        let n = self.notes.iter().find(|n| n.ply == ply)?;
        let mut t = format!("Coach: {}", n.text);
        if let Some(r) = n.reference.as_deref().and_then(reference_sentence) {
            t.push(' ');
            t.push_str(&r);
        }
        Some(t)
    }
}

pub fn error_text(e: &LlmError, cfg: &Config) -> String {
    match e {
        LlmError::Cancelled => "The coach was cancelled.".to_string(),
        other => format!("The coach is not available: {}", cfg.plain_error(other)),
    }
}

pub fn written_by(writer: &str) -> String {
    format!("written by: {writer}")
}

pub struct Outcome {
    pub notes: Option<CoachNotes>,
    pub error: Option<String>,
    pub transcript: String,
}

pub fn finish(built: &Built, cfg: &Config, result: Result<Value, LlmError>) -> Outcome {
    let mut t = String::new();
    t.push_str(&format!("Coach transcript: local language model at {}\n\n=== SYSTEM ===\n{}\n\n=== PROMPT ===\n{}\n", cfg.base_url, built.request.system_role, built.request.prompt(cfg)));
    match result {
        Ok(v) => {
            t.push_str(&format!("\n=== ANSWER (as received) ===\n{}\n", serde_json::to_string_pretty(&v).unwrap_or_default()));
            let (notes, dropped) = validate(built, &v);
            t.push_str("\n=== VALIDATION ===\n");
            if dropped.is_empty() {
                t.push_str("nothing dropped\n");
            }
            for d in &dropped {
                t.push_str(&format!("{d}\n"));
            }
            t.push_str(&format!("kept: {} notes, summary {}\n", notes.notes.len(), if notes.summary.is_some() { "yes" } else { "no" }));
            Outcome { notes: Some(notes), error: None, transcript: t }
        }
        Err(e) => {
            let msg = error_text(&e, cfg);
            t.push_str(&format!("\n=== NO ANSWER ===\n{e}\n{msg}\n"));
            Outcome { notes: None, error: Some(msg), transcript: t }
        }
    }
}

pub fn ask_blocking(cfg: &Config, f: &Facts, ctx: &Context) -> (Built, Outcome) {
    let built = build_request(f, ctx);
    let r = iq_llm::Client::new(cfg.clone()).analyze(&built.request);
    let out = finish(&built, cfg, r);
    (built, out)
}
