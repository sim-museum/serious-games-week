// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::{from_fen, uci_of};
use crate::kansas::{Moment, describe};
use crate::kansas_core::find;
use crate::lessons::{Exercise, Lesson, lessons};
use crate::personalities::{EngineKind, Personality, py_round, roster_own, specialists};
use crate::pyjson::dumps;
use crate::pyrandom::PyRandom;
use crate::rating::{Profile, profile_path};
use crate::rules::*;
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use std::path::PathBuf;

pub const PUZZLE_K: f64 = 32.0;

pub fn puzzle_text(kind: &str) -> &'static str {
    match kind {
        "self-capture" => "Find the self-capture.",
        "quiet" => "The natural move of ordinary chess is a mistake here. Find the best move.",
        "mate" => "Mate in one. In Kramnik chess you may take your own pieces.",
        "escape" => "You are in check. The best way out would be illegal in ordinary chess.",
        _ => panic!("unknown puzzle kind {kind}"),
    }
}

pub fn specialist_for(motif: &str) -> Option<&'static str> {
    Some(match motif {
        "promotion" | "king-walk" | "reposition" => "Simran Dhillon",
        "escape" | "king-other" => "Grace Liu",
        "check" => "Owen MacLeod",
        "attack" => "Priya Gill",
        "activation" => "Daniel Park",
        _ => return None,
    })
}

pub fn progress_path() -> PathBuf {
    profile_path().parent().map(PathBuf::from).unwrap_or_default().join("academy.json")
}

pub fn ratings_path() -> PathBuf {
    profile_path().parent().map(PathBuf::from).unwrap_or_default().join("puzzle_ratings.json")
}

fn load_map(p: &PathBuf) -> Map<String, Value> {
    match std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        Some(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

fn save_map(p: &PathBuf, m: &Map<String, Value>) {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, dumps(&Value::Object(m.clone()), None));
}

pub fn load_state() -> Map<String, Value> {
    load_map(&progress_path())
}

pub fn save_state(st: &Map<String, Value>) {
    save_map(&progress_path(), st)
}

pub fn load_progress() -> BTreeSet<String> {
    load_state().get("done").and_then(Value::as_array).map(|a| a.iter().filter_map(|k| k.as_str().map(String::from)).collect()).unwrap_or_default()
}

pub fn load_ratings() -> Map<String, Value> {
    load_map(&ratings_path())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Puzzle {
    pub id: i64,
    pub fen: String,
    pub solution: Vec<String>,
    pub kind: String,
    pub motif: Option<String>,
    pub explain: String,
    pub rating: i64,
}

fn parse_puzzles(text: &str) -> Vec<Puzzle> {
    let rows: Vec<Value> = serde_json::from_str(text).unwrap_or_default();
    rows.iter()
        .map(|p| Puzzle {
            id: p["id"].as_i64().unwrap_or(0),
            fen: p["fen"].as_str().unwrap_or_default().into(),
            solution: p["solution"].as_array().map(|a| a.iter().filter_map(|u| u.as_str().map(String::from)).collect()).unwrap_or_default(),
            kind: p["kind"].as_str().unwrap_or_default().into(),
            motif: p["motif"].as_str().map(String::from),
            explain: p["explain"].as_str().unwrap_or_default().into(),
            rating: p["rating"].as_i64().unwrap_or(0),
        })
        .collect()
}

pub fn load_puzzles() -> Vec<Puzzle> {
    parse_puzzles(include_str!("../data/puzzles.json"))
}

pub fn load_puzzles_from(path: &std::path::Path) -> Vec<Puzzle> {
    std::fs::read_to_string(path).map(|t| parse_puzzles(&t)).unwrap_or_default()
}

pub fn record<'a>(p: &Puzzle, adj: &'a Map<String, Value>) -> Option<&'a Value> {
    let a = adj.get(&p.id.to_string())?;
    if a["base"].as_i64() == Some(p.rating) && a["fen"].as_str() == Some(p.fen.as_str()) { Some(a) } else { None }
}

pub fn puzzle_rating(p: &Puzzle, adj: &Map<String, Value>) -> i64 {
    record(p, adj).and_then(|a| a["r"].as_i64()).unwrap_or(p.rating)
}

pub fn puzzle_k(n: i64) -> i64 {
    py_round(40.0 / (1.0 + n as f64 / 10.0)).max(8)
}

#[derive(Clone, Debug)]
pub struct ExerciseView {
    pub ex: Option<Exercise>,
    pub board: Board,
    pub orient: Color,
    pub ep: Option<u8>,
    pub selected: Option<usize>,
    pub targets: Vec<Move>,
    pub last: Option<Move>,
    pub counter: String,
    pub prompt: String,
    pub feedback: String,
    pub solved: bool,
    pub tries: i32,
    pos: Option<(Board, Color, Option<u8>)>,
}

impl Default for ExerciseView {
    fn default() -> Self {
        ExerciseView {
            ex: None,
            board: [None; 64],
            orient: Color::W,
            ep: None,
            selected: None,
            targets: vec![],
            last: None,
            counter: String::new(),
            prompt: String::new(),
            feedback: String::new(),
            solved: false,
            tries: 0,
            pos: None,
        }
    }
}

impl ExerciseView {
    pub fn new() -> ExerciseView {
        ExerciseView::default()
    }

    pub fn load(&mut self, ex: &Exercise, counter: &str) {
        let (b, turn, ep, ..) = from_fen(&ex.fen).expect("exercise FEN");
        self.ex = Some(ex.clone());
        self.solved = false;
        self.tries = 0;
        self.pos = Some((b, turn, ep));
        self.board = b;
        self.orient = turn;
        self.ep = ep;
        self.selected = None;
        self.targets = vec![];
        self.last = None;
        self.counter = format!("{counter}{} \u{b7} {} to move", if ex.quiz { "Find the move" } else { "Find the idea" }, if turn == Color::W { "White" } else { "Black" });
        self.prompt = format!("<b>{}</b>", ex.prompt);
        self.feedback = if ex.quiz { String::new() } else { "<i>A demonstration: try a move, then see the idea.</i>".to_string() };
    }

    pub fn on_square(&mut self, i: usize) -> Option<bool> {
        if self.solved || self.ex.is_none() {
            return None;
        }
        let (b, turn, ep) = self.pos.unwrap();
        if self.selected.is_some() {
            let hits: Vec<Move> = self.targets.iter().filter(|m| m.to as usize == i).copied().collect();
            if !hits.is_empty() {
                let sols = &self.ex.as_ref().unwrap().solutions;
                let m = hits
                    .iter()
                    .find(|h| sols.contains(&uci_of(h)))
                    .or_else(|| hits.iter().find(|h| matches!(h.promo, None | Some(Kind::Q))))
                    .unwrap_or(&hits[0]);
                return self.attempt(*m);
            }
        }
        match b[i] {
            Some(p) if p.color == turn => {
                self.selected = Some(i);
                self.targets = legal_moves(&b, turn, ep).into_iter().filter(|m| m.frm as usize == i).collect();
            }
            _ => {
                self.selected = None;
                self.targets = vec![];
            }
        }
        None
    }

    fn attempt(&mut self, m: Move) -> Option<bool> {
        let ex = self.ex.clone().unwrap();
        let (b, turn, ep) = self.pos.unwrap();
        let (u, san) = (uci_of(&m), san_of(&b, &m, ep));
        self.selected = None;
        self.targets = vec![];
        self.tries += 1;
        if ex.solutions.contains(&u) {
            self.finish(&m, format!("<span style='color:#1a7f37'><b>{san} \u{2014} yes!</b></span> {}", ex.explain), self.tries == 1);
            Some(self.tries == 1)
        } else if ex.quiz {
            self.feedback = format!("<span style='color:#b35900'><b>{san}</b> is not it.</span> Try again, or press Show.");
            None
        } else {
            let best = find(&b, turn, ep, &ex.solutions[0]).expect("solution is legal");
            self.finish(&best, format!("<b>{san}</b> is a move a strong player might consider. The idea here is <b>{}</b>: {}", san_of(&b, &best, ep), ex.explain), true);
            Some(true)
        }
    }

    pub fn reveal(&mut self) -> Option<bool> {
        if self.ex.is_none() || self.solved {
            return None;
        }
        let (b, turn, ep) = self.pos.unwrap();
        let ex = self.ex.clone().unwrap();
        let m = find(&b, turn, ep, &ex.solutions[0]).expect("solution is legal");
        self.tries += 1;
        self.finish(&m, format!("<b>{}.</b> {}", san_of(&b, &m, ep), ex.explain), false);
        Some(false)
    }

    fn finish(&mut self, m: &Move, html: String, _first_try: bool) {
        self.solved = true;
        self.board = apply_move(&self.pos.unwrap().0, m);
        self.last = Some(*m);
        self.feedback = html;
    }
}

pub struct Academy {
    pub done: BTreeSet<String>,
    pub first: Option<(String, i32)>,
    pub finished: BTreeSet<usize>,
    pub lesson: Option<usize>,
    pub index: usize,
    pub view: ExerciseView,
    pub prev_enabled: bool,
    pub next_enabled: bool,
    pub html: String,
    pub play_button: String,
    pub play_visible: bool,
}

impl Academy {
    pub fn new() -> Academy {
        let mut a = Academy { done: load_progress(), first: None, finished: BTreeSet::new(), lesson: None, index: 0, view: ExerciseView::new(), prev_enabled: false, next_enabled: false, html: String::new(), play_button: String::new(), play_visible: false };
        a.open_lesson(0);
        a
    }

    pub fn lessons(&self) -> &'static [Lesson] {
        lessons()
    }

    pub fn list_items(&self) -> Vec<String> {
        lessons().iter().map(|l| format!("{} {} \u{2014} {}", if self.done.contains(&l.key) { "\u{2713}" } else { "  " }, l.level, l.title)).collect()
    }

    pub fn open_lesson(&mut self, row: usize) -> Option<(String, String)> {
        let l = lessons().get(row)?;
        self.lesson = Some(row);
        self.finished.clear();
        let html = format!("<h2>{}</h2><p><i>{}</i></p>{}", l.title, l.level, l.text);
        let opp = self.lesson_opponent(row);
        let play = if opp.is_empty() {
            String::new()
        } else if crate::fixes::on(crate::fixes::Fix::RatingOnlyOpponents) {
            play_label(&opp, self.first.as_ref().filter(|f| f.0 == opp).map(|f| f.1))
        } else {
            format!("Play {}, who specialises in this", opp)
        };
        self.html = html.clone();
        self.play_button = play.clone();
        self.play_visible = !opp.is_empty();
        self.go(0);
        Some((html, play))
    }

    pub fn go(&mut self, i: i64) {
        let l = &lessons()[self.lesson.unwrap()];
        let exs = &l.exercises;
        self.index = i.clamp(0, exs.len() as i64 - 1) as usize;
        let counter = format!("Position {} of {} \u{b7} ", self.index + 1, exs.len());
        self.view.load(&exs[self.index], &counter);
        self.prev_enabled = self.index > 0;
        self.next_enabled = self.index < exs.len() - 1;
    }

    pub fn on_square(&mut self, i: usize) {
        if let Some(first) = self.view.on_square(i) {
            self.on_finished(first);
        }
    }

    pub fn reveal(&mut self) {
        if let Some(first) = self.view.reveal() {
            self.on_finished(first);
        }
    }

    pub fn on_finished(&mut self, _first_try: bool) {
        let l = &lessons()[self.lesson.unwrap()];
        self.finished.insert(self.index);
        let fixed = crate::fixes::on(crate::fixes::Fix::LessonDoneNeedsAll);
        let complete = if fixed { self.finished.len() == l.exercises.len() } else { self.index == l.exercises.len() - 1 };
        if complete && !self.done.contains(&l.key) {
            self.done.insert(l.key.clone());
            let mut st = load_state();
            st.insert("done".into(), json!(self.done.iter().collect::<Vec<_>>()));
            save_state(&st);
        }
    }

    pub fn opponent(&self) -> String {
        self.lesson.map(|i| self.lesson_opponent(i)).unwrap_or_default()
    }

    fn lesson_opponent(&self, row: usize) -> String {
        let l = &lessons()[row];
        match &self.first {
            Some((name, _)) if row == 0 && crate::fixes::on(crate::fixes::Fix::FirstOpponentChecked) => name.clone(),
            _ => l.opponent.clone(),
        }
    }
}

impl Default for Academy {
    fn default() -> Self {
        Academy::new()
    }
}

pub struct PuzzleSession {
    pub puzzles: Vec<Puzzle>,
    pub rating: i64,
    pub seen: BTreeSet<i64>,
    pub solved_ids: BTreeSet<i64>,
    pub adj: Map<String, Value>,
    pub view: ExerciseView,
    pub current: Option<Puzzle>,
    pub specialist: String,
    pub play_button: String,
    pub head: String,
    rand: PyRandom,
}

impl PuzzleSession {
    pub fn new(seed: u128) -> PuzzleSession {
        PuzzleSession::with_puzzles(load_puzzles(), seed)
    }

    pub fn with_puzzles(puzzles: Vec<Puzzle>, seed: u128) -> PuzzleSession {
        let st = load_state();
        let prof = Profile::load(None);
        let rating = st.get("puzzle_rating").and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64))).unwrap_or_else(|| prof.map(|p| p.rating).unwrap_or(1500));
        let ids = |k: &str| -> BTreeSet<i64> { st.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default() };
        let mut s = PuzzleSession {
            puzzles,
            rating,
            seen: ids("puzzles_seen"),
            solved_ids: ids("puzzles_solved"),
            adj: load_ratings(),
            view: ExerciseView::new(),
            current: None,
            specialist: String::new(),
            play_button: String::new(),
            head: String::new(),
            rand: PyRandom::new(seed),
        };
        s.next_puzzle();
        s
    }

    pub fn pick(&mut self) -> Option<Puzzle> {
        let mut pool: Vec<Puzzle> = self.puzzles.iter().filter(|p| !self.seen.contains(&p.id)).cloned().collect();
        if pool.is_empty() {
            pool = self.puzzles.clone();
        }
        if pool.is_empty() {
            return None;
        }
        let (adj, rating) = (&self.adj, self.rating);
        pool.sort_by_key(|p| (puzzle_rating(p, adj) - rating).abs());
        let top = &pool[..pool.len().min(5)];
        Some(self.rand.choice(top).clone())
    }

    pub fn next_puzzle(&mut self) {
        self.current = self.pick();
        let Some(p) = self.current.clone() else {
            self.head = "No puzzles are installed (kramnikchess/puzzles.json).".to_string();
            return;
        };
        let ex = Exercise::new(&p.fen, puzzle_text(&p.kind), p.solution.clone(), &p.explain);
        self.view.load(&ex, &format!("Puzzle {} \u{b7} rated {} \u{b7} ", p.id, puzzle_rating(&p, &self.adj)));
        self.specialist = if p.kind == "mate" || p.kind == "escape" { "Arjun Sandhu".to_string() } else { specialist_for(p.motif.as_deref().unwrap_or("")).unwrap_or("Kevin Zhang").to_string() };
        self.play_button = if crate::fixes::on(crate::fixes::Fix::RatingOnlyOpponents) {
            play_label(&self.specialist, None)
        } else {
            format!("Play {}, who plays for this", self.specialist)
        };
        self.update_head();
    }

    pub fn update_head(&mut self) {
        self.head = format!(
            "<b>Your puzzle rating: {}</b> \u{b7} solved at the first try: {} of {} \u{b7} {} puzzles in all",
            self.rating,
            self.solved_ids.len(),
            self.seen.len(),
            self.puzzles.len()
        );
    }

    pub fn on_square(&mut self, i: usize) {
        if let Some(first) = self.view.on_square(i) {
            self.on_finished(first);
        }
    }

    pub fn reveal(&mut self) {
        if let Some(first) = self.view.reveal() {
            self.on_finished(first);
        }
    }

    pub fn on_finished(&mut self, first_try: bool) {
        let p = self.current.clone().expect("a puzzle is showing");
        if !self.seen.contains(&p.id) {
            self.adj = load_ratings();
            let pr = puzzle_rating(&p, &self.adj);
            let expected = 1.0 / (1.0 + 10f64.powf((pr - self.rating) as f64 / 400.0));
            let score = if first_try { 1.0 } else { 0.0 };
            self.rating = py_round(self.rating as f64 + PUZZLE_K * (score - expected));
            let n = record(&p, &self.adj).and_then(|a| a["n"].as_i64()).unwrap_or(0);
            let r = py_round(pr as f64 - puzzle_k(n) as f64 * (score - expected));
            self.adj.insert(p.id.to_string(), json!({"r": r, "n": n + 1, "base": p.rating, "fen": p.fen}));
            save_map(&ratings_path(), &self.adj);
            self.seen.insert(p.id);
            if first_try {
                self.solved_ids.insert(p.id);
            }
            let mut st = load_state();
            st.insert("puzzle_rating".into(), json!(self.rating));
            st.insert("puzzles_seen".into(), json!(self.seen.iter().collect::<Vec<_>>()));
            st.insert("puzzles_solved".into(), json!(self.solved_ids.iter().collect::<Vec<_>>()));
            save_state(&st);
        }
        self.update_head();
    }
}

pub fn practice_exercises(moments: &[Moment], side: Option<Color>) -> Vec<Exercise> {
    let mut out = vec![];
    for m in moments {
        if !(m.kind == "missed" || m.kind == "trap") || side.map_or(false, |s| m.side != s) {
            continue;
        }
        let num = format!("{}{}", m.ply / 2 + 1, if m.side == Color::W { "." } else { "..." });
        let prompt = if m.kind == "missed" {
            format!("In the game, {num}{} was played here. A self-capture was much stronger. Find it.", m.san)
        } else {
            format!("In the game, {num}{} was played here: the best move in ordinary chess, but not in Kramnik chess. Find the better move.", m.san)
        };
        out.push(Exercise::new(&m.fen, &prompt, vec![m.best_uci.clone()], &describe(m)));
    }
    out
}

pub struct Practice {
    pub exs: Vec<Exercise>,
    pub index: usize,
    pub view: ExerciseView,
    pub next_enabled: bool,
}

impl Practice {
    pub fn new(exs: Vec<Exercise>) -> Practice {
        let mut p = Practice { exs, index: 0, view: ExerciseView::new(), next_enabled: false };
        p.go(0);
        p
    }

    pub fn go(&mut self, i: i64) {
        self.index = i.clamp(0, self.exs.len() as i64 - 1) as usize;
        let counter = format!("Position {} of {} \u{b7} ", self.index + 1, self.exs.len());
        self.view.load(&self.exs[self.index].clone(), &counter);
        self.next_enabled = self.index < self.exs.len() - 1;
    }
}

pub const TOUR_INTRO: &str = "<h2>Chess, with two new rules</h2><p>This is chess: the same board, the same pieces, the same moves. Two rules are different.</p><ol><li><b>No castling.</b></li><li><b>You may capture your own pieces</b>, anything except your own king. The king may take its own pieces too. The captured piece is simply gone.</li></ol><p>Most moves in most games are ordinary moves, so it all looks familiar. That is the trap: every so often a self-capture turns a mate into no mate, a blocked pawn into a queen, a hopeless defence into a win.</p><p>The next few boards take a minute each. Click a piece, then the square it goes to.</p>";
pub const TOUR_WATCH: &str = "<h2>Seeing it in your games</h2><p>When you select a piece, a <b>ring</b> marks each of your own pieces it could take.</p><p>In unrated games the <b>coach</b> speaks up on your turn: when a strong self-capture is there, and, more often, when the natural move of ordinary chess fails to one. It never names the move.</p><p>After every game, <b>Post-Game Analysis</b> lists its self-capture moments: the self-captures played and missed, and turns the ones you missed into positions to practise.</p>";
pub const TOUR_END: &str = "<h2>Your first opponent: Daniel</h2><p>Daniel (1500) plays sound club chess, with one habit: a bishop blocked by its own pawns, or a rook with no open file, takes one of his own pawns to get into play. The game is unrated and the coach is on.</p><p>Afterwards, the <b>Academy</b> menu has eight lessons, from these rules to master ideas, and self-capture puzzles at your level. Eight specialists, from Arjun (950) to Vivian (2600), each play for one idea; the <b>Choose\u{2026}</b> button beside the opponent, then <b>Self-capture specialists</b>, shows them.</p>";
pub const TOUR_OPPONENT: &str = "Daniel Park";
pub const TOUR_END_PLAIN: &str = "<h2>Your first game</h2><p>The first game is unrated, against an opponent at club level, and the coach is on.</p><p>Afterwards, the <b>Academy</b> menu has seven lessons, from these rules to master ideas, and self-capture puzzles at your level. The <b>Choose\u{2026}</b> button beside the opponent lists every opponent with their rating.</p>";

pub const FIRST_OPPONENT: &str = "Daniel Park";
pub const FIRST_FALLBACK_MAX: i32 = 1500;

pub fn first_candidates(people: &[Personality]) -> Vec<&Personality> {
    let mut out: Vec<&Personality> = people.iter().filter(|p| p.name == FIRST_OPPONENT).collect();
    let mut rest: Vec<&Personality> =
        people.iter().filter(|p| p.name != FIRST_OPPONENT && p.engine == EngineKind::Fsf && p.rating <= FIRST_FALLBACK_MAX).collect();
    rest.sort_by_key(|p| std::cmp::Reverse(p.rating));
    out.extend(rest);
    out
}

pub fn first_opponent<'a>(people: &'a [Personality], works: &mut dyn FnMut(&Personality) -> bool) -> Option<&'a Personality> {
    first_candidates(people).into_iter().find(|p| works(p))
}

pub fn play_label(name: &str, rating: Option<i32>) -> String {
    let r = rating.or_else(|| roster_own().into_iter().chain(specialists()).find(|p| p.name == name).map(|p| p.rating));
    match r {
        Some(r) => format!("Play {name} ({r})"),
        None => format!("Play {name}"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TourStep {
    Text(String),
    Ex(Exercise),
    End(String),
}

pub fn tour_steps(puzzles: &[Puzzle]) -> Vec<TourStep> {
    let mut steps = vec![TourStep::Text(TOUR_INTRO.to_string())];
    let rules = lessons().iter().find(|l| l.key == "rules").unwrap();
    steps.extend(rules.exercises.iter().filter(|e| e.quiz).take(1).cloned().map(TourStep::Ex));
    let mut ps = puzzles.to_vec();
    ps.sort_by_key(|p| (p.rating, p.id));
    let mut picks: Vec<&Puzzle> = ps.iter().filter(|p| p.kind == "escape").take(1).collect();
    let mates = if crate::fixes::on(crate::fixes::Fix::NoDuplicateTourBoard) { 1 } else { 2 };
    picks.extend(ps.iter().filter(|p| p.kind == "mate").take(mates));
    steps.extend(picks.into_iter().map(|p| TourStep::Ex(Exercise::new(&p.fen, puzzle_text(&p.kind), p.solution.clone(), &p.explain))));
    steps.push(TourStep::Text(TOUR_WATCH.to_string()));
    let plain = crate::fixes::on(crate::fixes::Fix::FirstOpponentChecked) || crate::fixes::on(crate::fixes::Fix::RatingOnlyOpponents);
    steps.push(TourStep::End(if plain { TOUR_END_PLAIN } else { TOUR_END }.to_string()));
    steps
}

pub const OLD_TOUR_DROPPED_STEP: usize = 4;

pub fn tour_step_now(saved: usize, saved_len: Option<usize>, len: usize) -> usize {
    let old_len = saved_len.unwrap_or(len + 1);
    if crate::fixes::on(crate::fixes::Fix::NoDuplicateTourBoard) && old_len == len + 1 && saved > OLD_TOUR_DROPPED_STEP {
        saved - 1
    } else {
        saved
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TourPage {
    pub head: String,
    pub text_visible: bool,
    pub view_visible: bool,
    pub show_visible: bool,
    pub next_visible: bool,
    pub play_visible: bool,
    pub next_enabled: bool,
    pub html: Option<String>,
}

pub struct Tour {
    pub steps: Vec<TourStep>,
    pub step: usize,
    pub view: ExerciseView,
    pub next_enabled: bool,
}

impl Tour {
    pub fn new(puzzles: &[Puzzle]) -> Tour {
        let mut t = Tour { steps: tour_steps(puzzles), step: 0, view: ExerciseView::new(), next_enabled: false };
        let st = load_state();
        let done = st.get("tour_done").map_or(false, |v| v.as_bool().unwrap_or(false) || v.as_i64().map_or(false, |i| i != 0));
        let saved = st.get("tour_step").and_then(Value::as_i64).unwrap_or(0).max(0) as usize;
        let saved = tour_step_now(saved, st.get("tour_len").and_then(Value::as_u64).map(|n| n as usize), t.steps.len());
        t.go(if done { 0 } else { saved.min(t.steps.len() - 1) });
        t
    }

    pub fn go(&mut self, i: usize) -> TourPage {
        self.step = i;
        let step = self.steps[i].clone();
        let (is_ex, is_end) = (matches!(step, TourStep::Ex(_)), matches!(step, TourStep::End(_)));
        let mut html = None;
        match &step {
            TourStep::Ex(e) => {
                self.view.load(e, "");
                self.next_enabled = false;
            }
            TourStep::Text(h) | TourStep::End(h) => {
                html = Some(h.clone());
                self.next_enabled = true;
            }
        }
        let mut st = load_state();
        st.insert("tour_step".into(), json!(i));
        if crate::fixes::on(crate::fixes::Fix::NoDuplicateTourBoard) {
            st.insert("tour_len".into(), json!(self.steps.len()));
        }
        save_state(&st);
        TourPage {
            head: format!("<b>Getting started</b> \u{b7} step {} of {}", i + 1, self.steps.len()),
            text_visible: !is_ex,
            view_visible: is_ex,
            show_visible: is_ex,
            next_visible: !is_end,
            play_visible: is_end,
            next_enabled: self.next_enabled,
            html,
        }
    }

    pub fn on_square(&mut self, i: usize) {
        if self.view.on_square(i).is_some() {
            self.next_enabled = true;
        }
    }

    pub fn reveal(&mut self) {
        if self.view.reveal().is_some() {
            self.next_enabled = true;
        }
    }

    fn done(&self) {
        let mut st = load_state();
        st.insert("tour_done".into(), json!(true));
        st.insert("tour_step".into(), json!(0));
        save_state(&st);
    }

    pub fn play(&self) -> &'static str {
        self.done();
        TOUR_OPPONENT
    }
}

pub fn square_of(name: &str) -> usize {
    let b = name.as_bytes();
    (8 - (b[1] - b'0') as usize) * 8 + (b[0] - b'a') as usize
}
