// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::{Game, Rules};
use crate::report::{game_report, SideStats};
use crate::sgf::Colour;
use iq_llm::{AnalysisRequest, Config, LlmError, Question, Transcript};
use serde_json::{json, Value};

pub const MISTAKE_MIN: f64 = 1.0;
pub const MAX_MISTAKES: usize = 5;
pub const SCORE_CURVE: &str = "SCORE CURVE (engine; Black's score lead after each move, by move number):";

const ROLE: &str = "You are a friendly Go teacher writing a short review of one game for a club player (roughly 10 kyu \
to 1 dan). Use ONLY the numbered move list and the engine facts given: the moves, the points each move lost, the \
score curve (Black's score lead after each move), the accuracy statistics and the list of biggest mistakes. Never invent moves, variations, joseki names or numbers that \
are not in the facts. Points lost are the engine's estimate of what a move cost the player who played it. Refer to \
moves by number and coordinate. If a fact is missing (a game that was not analysed) say so briefly instead of \
guessing. Be brief and to the point: short sentences in the words Go players use (territory, influence, thickness, a \
weak group, sente and gote, life and death, the endgame) where the facts support them, no repeating the facts back. \
Answer each question with the exact JSON shape requested.";

#[derive(Debug, Clone, PartialEq)]
pub struct Mistake {
    pub number: usize,
    pub colour: Colour,
    pub coord: String,
    pub points_lost: f64,
}

#[derive(Debug, Clone)]
pub struct Built {
    pub request: AnalysisRequest,
    pub mistakes: Vec<Mistake>,
    pub moves: usize,
    pub analysed: usize,
    pub cache_key: String,
    pub books: Option<iq_books::Background>,
}

fn colour_name(c: Colour) -> &'static str {
    if c == Colour::B { "Black" } else { "White" }
}

fn stats_line(name: &str, who: &str, s: &Option<SideStats>, n: usize) -> String {
    match s {
        None => format!("{who} ({name}): no analysed moves."),
        Some(s) => format!(
            "{who} ({name}): accuracy {:.1}, mean points lost per move {:.2}, weighted points lost {:.2}, played the engine's top move {:.0}% of the time (top five {:.0}%), {n} analysed moves.",
            s.accuracy, s.mean_ptloss, s.weighted_ptloss, s.ai_top_move * 100.0, s.ai_top5_move * 100.0
        ),
    }
}

pub fn build(game: &Game, names: (&str, &str), result: Option<&str>, thresholds: &[f64]) -> Option<Built> {
    let tree = &game.tree;
    let mut nodes = tree.nodes_from_root(game.current);
    let mut cn = game.current;
    while let Some(&first) = tree.ordered_children(cn).first() {
        cn = first;
        nodes.push(cn);
    }
    let (bx, by) = tree.board_size().ok()?;
    let rules = match game.rules() {
        Rules::Name(n) => n,
        _ => "unspecified".into(),
    };
    let size = if bx == by { format!("{bx}x{by}") } else { format!("{bx}x{by} (not square)") };
    let mut t = Transcript::new("Go", format!("{size} board, {rules} rules, komi {}", game.komi()))
        .player("Black", names.0)
        .player("White", names.1);
    let handicap = tree.handicap();
    if handicap > 0 {
        t = t.note(format!("Handicap: {handicap} stones."));
    }
    t = t.note(match result {
        Some(r) => format!("Result: {}", r.replace('\n', " ")),
        None => "Result: the game is not finished.".to_string(),
    });

    let mut moves: Vec<(Colour, String, Option<f64>)> = vec![];
    let mut curve: Vec<String> = vec![];
    for n in nodes {
        if tree.is_root(n) {
            continue;
        }
        let Ok(Some(m)) = tree.single_move(n) else { continue };
        moves.push((tree.player(n), m.gtp(), tree.points_lost(n).ok().flatten()));
        if let Some(l) = tree.score(n) {
            curve.push(format!("{} {}", moves.len(), crate::line_purpose::lead_text(l)));
        }
    }
    if moves.is_empty() {
        return None;
    }
    let analysed = moves.iter().filter(|m| m.2.is_some()).count();
    let mut mistakes: Vec<Mistake> = vec![];
    for (i, (colour, coord, lost)) in moves.iter().enumerate() {
        if let Some(l) = lost.filter(|l| *l >= MISTAKE_MIN) {
            mistakes.push(Mistake { number: i + 1, colour: *colour, coord: coord.clone(), points_lost: l });
        }
    }
    mistakes.sort_by(|a, b| b.points_lost.total_cmp(&a.points_lost).then(a.number.cmp(&b.number)));
    mistakes.truncate(MAX_MISTAKES);

    match game_report(game, thresholds, None) {
        Ok(rep) if analysed > 0 => {
            t = t.note("GAME REPORT (computed by the engine):");
            t = t.note(stats_line(names.0, "Black", &rep.stats[0], rep.player_ptloss[0].len()));
            t = t.note(stats_line(names.1, "White", &rep.stats[1], rep.player_ptloss[1].len()));
        }
        _ => t = t.note("GAME REPORT: the engine has not analysed this game, so there are no statistics and no points-lost figures."),
    }
    if !curve.is_empty() {
        t = t.note(format!("{SCORE_CURVE} {}", curve.join(", ")));
    }
    if mistakes.is_empty() {
        if analysed > 0 {
            t = t.note(format!("BIGGEST MISTAKES: none; no move lost {MISTAKE_MIN} points or more."));
        }
    } else {
        t = t.note("BIGGEST MISTAKES (engine, most points lost first):");
        for m in &mistakes {
            t = t.note(format!("- move {}: {} {} lost {:.1} points", m.number, colour_name(m.colour), m.coord, m.points_lost));
        }
    }

    for (i, (colour, coord, lost)) in moves.iter().enumerate() {
        let text = if coord == "pass" { format!("Move {}: {} passes", i + 1, colour_name(*colour)) } else { format!("Move {}: {} plays {coord}", i + 1, colour_name(*colour)) };
        match lost {
            Some(l) => {
                let l = format!("{:.1}", l.max(0.0));
                t.event(text, &[("points lost by this move", l.as_str())]);
            }
            None => {
                t.event(text, &[]);
            }
        }
    }

    let evs: Vec<usize> = mistakes.iter().map(|m| m.number).collect();
    let qs = vec![
        Question::new("summary", "Summarise the game in two short sentences: who was ahead when, and how it ended.", json!({"type":"string"})).about(&evs),
        Question::new(
            "turning_points",
            "List the turning points of the game, at most three, each one short sentence (at most 20 words) that names the move number and coordinate. Use the biggest mistakes and the points lost; do not invent others.",
            json!({"type":"array","items":{"type":"string"}}),
        )
        .about(&evs),
        Question::new("lessons", "Give the two main lessons the players can take from this game, each one short sentence (at most 20 words).", json!({"type":"array","items":{"type":"string"}})),
        Question::new("practice_point", "Give ONE concrete practice point for a club player, in one short sentence (at most 25 words), based on this game.", json!({"type":"string"})),
    ];
    let n = moves.len();
    Some(Built { request: AnalysisRequest::new(ROLE, t, qs), mistakes, moves: n, analysed, cache_key: String::new(), books: None })
}

pub const BOOK_TOPIC: &str = "go";
pub const CACHE_GAME: &str = "go";
pub const PROMPT_VERSION: &str = "go-brief-2";
pub const REFERENCE_CAP_TOKENS: usize = 3000;

const PRACTICE_CULTURE: &str = " If an entry of the CULTURE section truly fits this game, you may add one short clause that ties it to the game, following its rules of use.";

pub fn situation(b: &Built, game: &Game, result: Option<&str>) -> iq_books::Situation {
    let mut s = iq_books::Situation::default();
    let (bx, by) = game.tree.board_size().unwrap_or((19, 19));
    let area = (bx.max(2) * by.max(2)) as usize;
    let opening_end = area / 9;
    let endgame_from = (b.moves * 2 / 3).max(area / 3);
    if b.mistakes.iter().any(|m| m.number >= opening_end && m.number < endgame_from) {
        s = s.reference("5. Weak groups").tag("attack").tag("fighting");
    }
    if b.mistakes.iter().any(|m| m.points_lost >= 10.0) {
        s = s.reference("6. Life and death").reference("11. Reading discipline").tag("mistakes").tag("calm");
    }
    if b.mistakes.iter().any(|m| m.number < opening_end) {
        s = s.reference("3. Opening principles").tag("balance").tag("efficiency");
    }
    if b.mistakes.iter().any(|m| m.number >= endgame_from) {
        s = s.reference("9. Endgame values").tag("endgame").tag("counting");
    }
    let margin = result.and_then(|r| r.split('+').nth(1)).and_then(|x| x.trim().parse::<f64>().ok());
    if margin.is_some_and(|m| m <= 3.5) {
        s = s.reference("9. Endgame values").tag("counting").tag("patience");
    }
    if result.is_some_and(|r| r.ends_with("+R") || r.ends_with("+Resign")) {
        s = s.tag("etiquette");
    }
    if game.tree.handicap() > 0 {
        s = s.tag("teaching").tag("underdog");
    }
    if b.analysed > 0 {
        s = s.reference("12. Using engine evaluation").reference("13. Common club-level error").tag("engines");
    }
    s.reference("Rules of thumb used by strong players")
}

pub fn build_with_books(
    game: &Game,
    names: (&str, &str),
    result: Option<&str>,
    thresholds: &[f64],
    book: Option<&iq_books::Book>,
    recent: &[String],
    cfg: &Config,
) -> Option<Built> {
    let mut b = build(game, names, result, thresholds)?;
    b.cache_key = iq_books::cache::key(&b.request, &book.map(|x| x.hash()).unwrap_or_default(), PROMPT_VERSION, cfg);
    let sit = situation(&b, game, result);
    let cap = iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS);
    b.books = iq_books::attach(&mut b.request, "go", book, &sit, recent, cap, iq_books::max_background_chars(cfg));
    if b.books.as_ref().is_some_and(|x| !x.culture_used.is_empty()) {
        if let Some(q) = b.request.questions.iter_mut().find(|q| q.id == "practice_point") {
            q.text.push_str(PRACTICE_CULTURE);
        }
    }
    Some(b)
}

pub fn build_for(game: &Game, names: (&str, &str), result: Option<&str>, thresholds: &[f64], cfg: &Config) -> Option<Built> {
    build_with_books(game, names, result, thresholds, iq_books::Book::for_topic(BOOK_TOPIC).as_ref(), &iq_books::culture::recent(BOOK_TOPIC), cfg)
}

pub fn note_used(b: &Built) {
    if let Some(x) = &b.books {
        iq_books::culture::record(BOOK_TOPIC, &x.culture_used);
    }
}

pub fn cache() -> Option<iq_books::cache::Cache> {
    iq_books::cache::Cache::for_game(CACHE_GAME)
}

fn strings(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().filter_map(|x| x.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        Value::String(s) if !s.trim().is_empty() => vec![s.trim().to_string()],
        _ => vec![],
    }
}

pub const MAX_TURNING_POINTS: usize = 3;
pub const MAX_LESSONS: usize = 2;

pub fn render(b: &Built, answers: &Value) -> String {
    use iq_llm::brief::{clip, NOTE_CHARS, ONE_SENTENCE, SENTENCE_CHARS, TWO_SENTENCES};
    let one = |v: Vec<String>, n: usize| -> Vec<String> { v.iter().map(|s| clip(s, ONE_SENTENCE, SENTENCE_CHARS)).filter(|s| !s.is_empty()).take(n).collect() };
    let mut out = String::new();
    let summary = clip(answers["summary"].as_str().unwrap_or(""), TWO_SENTENCES, NOTE_CHARS);
    if !summary.is_empty() {
        out.push_str(&format!("{summary}\n\n"));
    }
    let tp = one(strings(&answers["turning_points"]), MAX_TURNING_POINTS);
    if !tp.is_empty() {
        out.push_str("Turning points\n");
        for p in tp {
            out.push_str(&format!("  - {p}\n"));
        }
        out.push('\n');
    }
    let ls = one(strings(&answers["lessons"]), MAX_LESSONS);
    if !ls.is_empty() {
        out.push_str("Lessons\n");
        for (i, l) in ls.iter().enumerate() {
            out.push_str(&format!("  {}. {l}\n", i + 1));
        }
        out.push('\n');
    }
    out.push_str(&format!("Practice point: {}\n", clip(answers["practice_point"].as_str().unwrap_or(""), ONE_SENTENCE, SENTENCE_CHARS)));
    if b.analysed == 0 {
        out.push_str("\nNote: the engine has not analysed this game, so this review has no points-lost figures.\n");
    }
    out
}

pub fn review(answers: &Value, writer: &str) -> crate::annotated::Review {
    use iq_llm::brief::{clip, NOTE_CHARS, ONE_SENTENCE, SENTENCE_CHARS, TWO_SENTENCES};
    let one = |v: Vec<String>, n: usize| -> Vec<String> { v.iter().map(|s| clip(s, ONE_SENTENCE, SENTENCE_CHARS)).filter(|s| !s.is_empty()).take(n).collect() };
    crate::annotated::Review {
        summary: clip(answers["summary"].as_str().unwrap_or(""), TWO_SENTENCES, NOTE_CHARS),
        turning_points: one(strings(&answers["turning_points"]), MAX_TURNING_POINTS),
        lessons: one(strings(&answers["lessons"]), MAX_LESSONS),
        practice: clip(answers["practice_point"].as_str().unwrap_or(""), ONE_SENTENCE, SENTENCE_CHARS),
        writer: writer.to_string(),
    }
}

pub fn error_text(e: &LlmError, cfg: &Config) -> String {
    match e {
        LlmError::Cancelled => "The commentary was cancelled.".to_string(),
        other => format!("The commentary is not available. {}", cfg.plain_error(other)),
    }
}

pub fn written_by(writer: &str) -> String {
    format!("\nwritten by: {writer}\n")
}
