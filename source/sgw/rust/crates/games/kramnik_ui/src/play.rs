// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use kramnik::ai::SHORT_OF_TIME_MS;
use kramnik::personalities::{EngineKind, Personality, Roots, roster, tournament_pool};
use kramnik::rating::{self, Profile};
use kramnik::search::{MAX_DEPTH, THINK_S};
use kramnik::uci_engine::{EngineEnv, LeelaEngine, PersonalityEngine, UciClock};
use kramnik::{Color, Game, Mode, Move, Over, uci_of};
use serde_json::{Map, Value, json};

use crate::clock::{self, Clock};
use crate::{App, idx};

pub type Wake = Arc<dyn Fn() + Send + Sync>;

pub enum Engine {
    Fsf(PersonalityEngine),
    Leela(LeelaEngine),
}

impl Engine {
    pub fn new(p: &Personality, env: &EngineEnv, seed: Option<u64>) -> Result<Engine, String> {
        match p.engine {
            EngineKind::Leela => LeelaEngine::new(p, seed, env).map(Engine::Leela),
            EngineKind::Fsf => PersonalityEngine::new(p, seed, env).map(Engine::Fsf),
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Engine::Fsf(e) => &e.p.name,
            Engine::Leela(e) => &e.p.name,
        }
    }
    pub fn choose(&mut self, moves: &[String], movetime_ms: Option<i64>, clock: Option<UciClock>) -> Option<String> {
        match self {
            Engine::Fsf(e) => e.choose(moves, movetime_ms, clock),
            Engine::Leela(e) => e.choose(moves, movetime_ms, clock),
        }
    }
    pub fn stop(&mut self) {
        match self {
            Engine::Fsf(e) => e.stop(),
            Engine::Leela(e) => e.stop(),
        }
    }
    pub fn new_game(&mut self) -> Result<(), String> {
        match self {
            Engine::Fsf(e) => e.new_game(),
            Engine::Leela(e) => e.new_game(),
        }
    }
    pub fn close(&mut self) {
        match self {
            Engine::Fsf(e) => e.close(),
            Engine::Leela(e) => e.close(),
        }
    }
}

pub enum Thought {
    Move { m: Move, v: Option<i32>, resign_v: Option<i32> },
    NoMove,
    Failed,
}

pub enum Msg {
    Thought { token: u64, engine: Option<Engine>, ply: usize, t: Thought },
    Book { token: u64, ply: usize, m: Move, declines: bool },
    QuickGame { white: String, black: String, score: f64 },
    QuickDone,
    Ana(crate::analysis_engine::AnaMsg),
    Coach { ply: usize, word: Option<(String, String)> },
    PostEvals { id: u64, evals: Option<Vec<i32>> },
    PostMoments { id: u64, moments: Option<Vec<kramnik::kansas::Moment>> },
    PostProgress { id: u64, text: String },
    PostSummary { id: u64, facts: Box<kramnik::summary::Facts> },
    ViewerEngine { tok: u64, lines: Option<Vec<kramnik::uci_engine::AnalysisLine>> },
}

#[derive(Clone, Debug)]
pub struct Rated {
    pub opponent: String,
    pub rating: i64,
    pub colour: Color,
    pub recorded: bool,
    pub line: String,
}

#[derive(Clone, Debug)]
pub enum Confirm {
    RatedUnfinished,
    Resume(Value),
    Experience(usize),
    Resign,
    Blunder(String),
}

#[derive(Clone, Debug)]
pub struct Chooser {
    pub kind: usize,
    pub lo: i32,
    pub hi: i32,
    pub query: String,
    pub rows: Vec<usize>,
    pub sel: Option<usize>,
}

pub const CHOOSER_KINDS: [&str; 3] = ["All opponents", "Self-capture specialists", "Neural networks (Leela, Maia)"];

impl Chooser {
    pub fn new() -> Chooser {
        Chooser { kind: 0, lo: 0, hi: 3000, query: String::new(), rows: vec![], sel: None }
    }

    pub fn matches(&self, p: &Personality) -> bool {
        if show_kinds() && self.kind == 2 && p.engine != EngineKind::Leela {
            return false;
        }
        if show_kinds() && self.kind == 1 && p.kansas == 0 {
            return false;
        }
        if !(self.lo..=self.hi).contains(&p.rating) {
            return false;
        }
        let q = self.query.trim().to_lowercase();
        let by_style = !kramnik::fixes::on(kramnik::fixes::Fix::RatingOnlyOpponents) && p.style.to_lowercase().contains(&q);
        q.is_empty() || p.name.to_lowercase().contains(&q) || by_style
    }

    pub fn refill(&mut self, people: &[Personality], keep: Option<usize>) {
        let keep = keep.or(self.sel);
        self.rows = (0..people.len()).filter(|&i| self.matches(&people[i])).collect();
        self.sel = match keep {
            Some(k) if self.rows.contains(&k) => Some(k),
            _ => self.rows.first().copied(),
        };
    }
}

impl Default for Chooser {
    fn default() -> Self {
        Chooser::new()
    }
}

pub fn player_name() -> String {
    name_or_you(std::env::var("SGW_NAME").ok().as_deref())
}

pub fn name_or_you(typed: Option<&str>) -> String {
    match typed.map(str::trim).filter(|s| !s.is_empty()) {
        Some(n) => n.chars().take(24).collect(),
        None => "You".into(),
    }
}

pub fn think_time(clk: Option<UciClock>, turn: Color, ply: usize, u: f64) -> f64 {
    let Some(c) = clk else { return 0.8 + 2.2 * u };
    let (rem, inc) = if turn == Color::W { (c.wtime, c.winc) } else { (c.btime, c.binc) };
    let (rem, inc) = (rem as f64 / 1000.0, inc as f64 / 1000.0);
    let to_go = 30.max(50 - (ply / 4) as i64) as f64;
    (0.4f64).max(((rem / to_go + 0.6 * inc) * (0.4 + 1.2 * u)).min(0.08 * rem))
}

fn rnd01() -> f64 {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(7);
    let mut x = n.wrapping_mul(2654435761).wrapping_add(0x9e3779b9);
    x ^= x >> 15;
    x = x.wrapping_mul(2246822519);
    x ^= x >> 13;
    (x % 10000) as f64 / 10000.0
}

pub fn find_root() -> PathBuf {
    if let Some(v) = std::env::var_os("KRAMNIK_ROOT").filter(|v| !v.is_empty()) {
        return v.into();
    }
    let mut starts: Vec<PathBuf> = vec![];
    if let Ok(e) = std::env::current_exe() {
        starts.push(e);
    }
    if let Ok(c) = std::env::current_dir() {
        starts.push(c);
    }
    for s in starts {
        for dir in s.ancestors() {
            for sub in ["", "kramnikChess", "WED/kramnikChess"] {
                let c = if sub.is_empty() { dir.to_path_buf() } else { dir.join(sub) };
                if c.join("engine").join("kramnik.ini").exists() {
                    return c;
                }
            }
        }
    }
    PathBuf::from("kramnikChess")
}

impl App {
    pub fn configure_engines(&mut self, env: EngineEnv) {
        self.drop_engine();
        self.env = env;
        if self.env.available() {
            let roots = Roots { root: self.env.root.clone() };
            self.people = roster(&roots, &|| false);
            self.field_people = tournament_pool(&roots, &|| false);
        } else {
            self.people.clear();
            self.field_people.clear();
        }
        self.opp = self
            .people
            .iter()
            .enumerate()
            .min_by_key(|(_, p)| (p.rating - 1500).abs())
            .map_or(0, |(i, _)| i);
    }

    fn set_resign_policy(&mut self) {
        if !kramnik::fixes::on(kramnik::fixes::Fix::ResignLaterForClub) {
            return;
        }
        if let Some(r) = self.opponent().map(|p| p.rating) {
            (self.game.ai.resign_min_ply, self.game.ai.resign_turns) = kramnik::ai::resign_policy(r);
        }
    }

    pub fn opponent(&self) -> Option<&Personality> {
        self.people.get(self.opp)
    }

    pub fn set_opponent(&mut self, name: &str) -> bool {
        match self.people.iter().position(|p| p.name == name) {
            Some(i) => {
                self.opp = i;
                true
            }
            None => false,
        }
    }

    pub fn opp_name(&self) -> String {
        self.playing.clone().unwrap_or_else(|| "The computer".into())
    }

    pub fn who_labels(&self) -> Vec<String> {
        if self.people.is_empty() {
            return vec![if cfg!(windows) { "Kramnik Chess classic" } else { "Kramnik Chess classic (engine not built)" }.into()];
        }
        self.people
            .iter()
            .map(|p| format!("{} ({}){}", p.name, p.rating, if p.style.is_empty() || !show_styles() { String::new() } else { format!(" — {}", p.style) }))
            .collect()
    }

    pub fn blurb(&self) -> String {
        let Some(p) = self.opponent() else {
            return if cfg!(windows) {
                "Kramnik Chess's own engine at full strength. Opponents by rating and style need the chess engines, which are not in the Windows version yet."
            } else {
                "Kramnik Chess's own engine at full strength. Build the personality engine (engine/build_engine.sh) to choose opponents by rating and style."
            }
                .into();
        };
        let mut text = if show_styles() {
            format!("{}, rated {}. {}", p.name, p.rating, if p.style.is_empty() { String::new() } else { format!("{}.", upper_first(&p.style)) })
        } else {
            format!("{}, rated {}.", p.name, p.rating)
        };
        if self.rated_box {
            match &self.profile {
                None => text += "\nYour first rated game: you will be asked about your experience for a starting rating.",
                Some(pr) => {
                    let [loss, draw, win] = pr.preview(p.rating as i64);
                    text += &format!(
                        "\nYour rating {}{}. This game: loss {:+}, draw {:+}, win {:+}.",
                        pr.rating,
                        if pr.provisional() { format!(" (provisional, {} of {} games)", pr.games, rating::PROVISIONAL) } else { String::new() },
                        loss,
                        draw,
                        win
                    );
                }
            }
        }
        text
    }

    pub fn drop_engine(&mut self) {
        if let Some(mut e) = self.engine.take() {
            e.stop();
            e.close();
        }
    }

    pub fn start_engine(&mut self) {
        let Some(p) = self.opponent().cloned() else {
            self.drop_engine();
            self.playing = None;
            return;
        };
        if self.first_game && self.first == Some(None) {
            self.drop_engine();
            self.playing = None;
            return;
        }
        if self.engine.as_ref().is_some_and(|e| e.name() != p.name) {
            self.drop_engine();
        }
        if self.engine.is_none() {
            if self.engine_out {
                return;
            }
            self.engine = Engine::new(&p, &self.env, None).ok();
            if self.engine.is_none() && self.first_game {
                let cands: Vec<Personality> = kramnik::academy::first_candidates(&self.people).into_iter().filter(|c| c.name != p.name).cloned().collect();
                for c in cands {
                    if let Ok(e) = Engine::new(&c, &self.env, None) {
                        self.set_opponent(&c.name);
                        self.first = Some(Some((c.name.clone(), c.rating)));
                        self.engine = Some(e);
                        self.note = format!("{} could not be started on this computer; {} plays instead.", p.name, c.name);
                        self.pending_note = self.note.clone();
                        self.playing = Some(c.name.clone());
                        return;
                    }
                }
                self.note = format!("{} could not be started on this computer; the program's own engine plays instead.", p.name);
                self.pending_note = self.note.clone();
            }
        } else if let Some(e) = self.engine.as_mut() {
            e.stop();
            if e.new_game().is_err() {
                self.drop_engine();
                self.start_engine();
                return;
            }
        }
        self.playing = self.engine.as_ref().map(|_| p.name.clone());
    }

    fn uci_clock(&self) -> Option<UciClock> {
        if !self.clock.timed() {
            return None;
        }
        let now = self.now();
        Some(UciClock {
            wtime: self.clock.remaining(0, now)? as i64,
            btime: self.clock.remaining(1, now)? as i64,
            winc: self.clock.increment_ms_of(0),
            binc: self.clock.increment_ms_of(1),
        })
    }

    pub fn short_of_time(&self, colour: Color) -> bool {
        if !self.clock.timed() {
            return false;
        }
        self.clock.remaining(idx(colour), self.now()).is_some_and(|l| l < SHORT_OF_TIME_MS as f64)
    }

    pub(crate) fn bump_token(&mut self) {
        self.token.fetch_add(1, Ordering::SeqCst);
        self.thinking = false;
    }

    pub fn maybe_ai(&mut self) {
        if self.review.is_some() || !self.game.computer_to_move() || self.thinking {
            return;
        }
        let tok = self.token.load(Ordering::SeqCst);
        let ply = self.game.history.len();
        let wake = self.wake.clone();
        let tx = self.tx.clone();
        if let Some(m) = self.game.book_move() {
            let declines = self.game.ai.p_offer_pending;
            self.game.ai.p_offer_pending = false;
            self.thinking = true;
            let delay = 300 + (rnd01() * 400.0) as u64;
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(delay));
                let _ = tx.send(Msg::Book { token: tok, ply, m, declines });
                if let Some(w) = wake {
                    w();
                }
            });
            return;
        }
        let wants_engine = self.opponent().is_some();
        if wants_engine && self.engine.is_none() {
            if self.engine_out {
                self.wait_engine = true;
                self.thinking = true;
                return;
            }
            self.start_engine();
        }
        let eng = if wants_engine { self.engine.take() } else { None };
        if eng.is_some() {
            self.engine_out = true;
        }
        self.thinking = true;
        self.set_resign_policy();
        let clk = self.uci_clock();
        let game = self.game.clone();
        let turn = game.turn;
        let target = think_time(clk, turn, ply, rnd01());
        let token = self.token.clone();
        std::thread::spawn(move || {
            let mut eng = eng;
            let t0 = Instant::now();
            let t = match eng.as_mut() {
                Some(e) => {
                    let moves: Vec<String> = game.history.iter().map(|h| uci_of(&h.m)).collect();
                    let legal = game.legal();
                    let u = match clk {
                        Some(c) => e.choose(&moves, None, Some(c)),
                        None => e.choose(&moves, Some((THINK_S * 1000.0) as i64), None),
                    };
                    match u {
                        None if !legal.is_empty() => Thought::Failed,
                        u => match legal.iter().find(|m| Some(uci_of(m)) == u).copied() {
                            Some(m) => {
                                let resign_v = game.resign_value(0.3, MAX_DEPTH).map(|v| v as i32);
                                while t0.elapsed().as_secs_f64() < target && token.load(Ordering::SeqCst) == tok {
                                    std::thread::sleep(Duration::from_millis(50));
                                }
                                Thought::Move { m, v: None, resign_v }
                            }
                            None => Thought::NoMove,
                        },
                    }
                }
                None => {
                    let tk = token.clone();
                    match game.think(Some(Box::new(move || tk.load(Ordering::SeqCst) != tok)), THINK_S, MAX_DEPTH) {
                        Some(c) => {
                            let v = c.v.map(|v| v as i32);
                            Thought::Move { m: c.m, v, resign_v: v }
                        }
                        None => Thought::NoMove,
                    }
                }
            };
            let _ = tx.send(Msg::Thought { token: tok, engine: eng, ply, t });
            if let Some(w) = wake {
                w();
            }
        });
    }

    pub fn pump(&mut self) -> bool {
        let mut any = false;
        while let Ok(m) = self.rx.try_recv() {
            any = true;
            self.on_msg(m);
        }
        let net = self.net_pump();
        self.ana_update();
        self.check_postgame();
        let coach = self.pump_coach();
        let ideas = self.pump_pgn_ideas();
        let explain = self.pump_viewer_explain();
        let analog = self.pump_analog();
        any || net || coach || ideas || explain || analog
    }

    fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Book { token, ply, m, declines } => {
                if token != self.token.load(Ordering::SeqCst) || self.game.over.is_some() || self.game.history.len() != ply {
                    return;
                }
                self.thinking = false;
                self.book_moves += 1;
                self.play(m);
                if declines {
                    self.note = format!("{} declines your draw offer — far too early.", self.opp_name());
                }
            }
            Msg::Thought { token, engine, ply, t } => {
                self.engine_out = false;
                if let Some(mut e) = engine {
                    if self.opponent().is_some_and(|p| p.name == e.name()) && self.engine.is_none() {
                        self.engine = Some(e);
                    } else {
                        e.close();
                    }
                }
                if self.wait_engine {
                    self.wait_engine = false;
                    self.thinking = false;
                    self.start_engine();
                    self.maybe_ai();
                    return;
                }
                if token != self.token.load(Ordering::SeqCst) || self.game.over.is_some() || self.game.history.len() != ply {
                    return;
                }
                self.thinking = false;
                self.on_thought(t);
            }
            Msg::QuickGame { white, black, score } => self.quick_result(&white, &black, score),
            Msg::QuickDone => self.quick_done(),
            Msg::Ana(m) => self.on_ana(m),
            Msg::Coach { ply, word } => self.on_coach(ply, word),
            Msg::PostEvals { id, evals } => self.on_post_evals(id, evals),
            Msg::PostMoments { id, moments } => self.on_post_moments(id, moments),
            Msg::PostProgress { id, text } => self.on_post_progress(id, text),
            Msg::PostSummary { id, facts } => self.on_post_summary(id, *facts),
            Msg::ViewerEngine { tok, lines } => self.on_viewer_engine(tok, lines),
        }
    }

    fn on_thought(&mut self, t: Thought) {
        match t {
            Thought::Failed => {
                if self.restarts < 1 {
                    self.restarts += 1;
                    let name = self.opp_name();
                    self.drop_engine();
                    self.start_engine();
                    self.note = format!("{name}'s engine stopped and was restarted.");
                    self.maybe_ai();
                } else {
                    self.note = "The opponent's engine failed again. Save the game (Save PGN) and start a new one.".into();
                }
            }
            Thought::NoMove => {
                self.game.check_end();
                self.settle();
            }
            Thought::Move { m, v, resign_v } => {
                self.engine_moves += 1;
                if self.game.ai.p_offer_pending {
                    self.game.ai.p_offer_pending = false;
                    if self.game.ai_accepts_draw(v) {
                        self.game.over = Some(Over::Draw { reason: "by agreement" });
                        let now = self.now();
                        self.clock.stop(now);
                        self.settle();
                        return;
                    }
                    self.play(m);
                    if self.game.over.is_none() {
                        self.note = format!("{} declines your draw offer — play on.", self.opp_name());
                    }
                    return;
                }
                let short = self.short_of_time(self.game.turn.opp());
                self.set_resign_policy();
                if self.game.ai_resigns(resign_v, short) {
                    self.bump_token();
                    self.game.over = Some(Over::Resign { winner: self.game.turn.opp() });
                    let now = self.now();
                    self.clock.stop(now);
                    self.offer = None;
                    self.settle();
                    return;
                }
                let offer = self.game.ai_offers_draw(&m, v);
                self.play(m);
                if offer && self.game.over.is_none() {
                    self.game.ai.offers_count += 1;
                    self.game.ai.offers_last_ply = self.game.history.len() as i64;
                    self.offer = Some(format!("{} offers a draw.", self.opp_name()));
                }
            }
        }
    }

    pub fn new_game(&mut self) {
        if self.net.is_some() {
            return self.net_new_game();
        }
        if self.rated_in_progress() {
            self.confirm = Some(Confirm::RatedUnfinished);
            self.dialog = 4;
            return;
        }
        self.new_game_checked();
    }

    fn new_game_checked(&mut self) {
        if self.rated_box && self.mode_sel == 0 {
            if let Some(st) = rating::load_adjourned(&self.profile_path) {
                self.confirm = Some(Confirm::Resume(st));
                self.dialog = 4;
                return;
            }
        }
        self.start_fresh();
    }

    pub fn answer(&mut self, choice: usize) {
        let Some(c) = self.confirm.take() else { return };
        self.dialog = 0;
        match (c, choice) {
            (Confirm::RatedUnfinished, 0) => {
                self.adjourn();
                self.new_game_checked();
            }
            (Confirm::RatedUnfinished, 1) => {
                self.record_rated(0.0, "resigned");
                self.new_game_checked();
            }
            (Confirm::Resume(st), 0) => {
                self.bump_token();
                self.review = None;
                if self.resume_adjourned(&st) {
                    self.orient = self.game.human;
                    self.selected = None;
                    self.targets.clear();
                    self.note = format!("Resumed: rated game against {}.", st["opponent"].as_str().unwrap_or(""));
                    self.offer = None;
                    self.maybe_ai();
                } else {
                    self.start_fresh();
                }
            }
            (Confirm::Resume(_), _) => self.start_fresh(),
            (Confirm::Experience(sel), 0) => {
                let (_, r) = rating::LEVELS[sel.min(rating::LEVELS.len() - 1)];
                let pr = Profile::new(&player_name(), r, Some(self.profile_path.clone()));
                let _ = pr.save();
                self.profile = Some(pr);
                self.start_fresh();
            }
            (Confirm::Resign, 0) => self.resign(),
            (Confirm::Blunder(_), c) => self.blunder_answer(c),
            _ => {}
        }
    }

    pub fn start_fresh(&mut self) {
        self.bump_token();
        self.dlg.postgame_done = false;
        self.left_note = None;
        self.aids.coach_word = None;
        self.review = None;
        self.restarts = 0;
        self.tourney_game = None;
        self.wait_engine = false;
        self.pending_note = String::new();
        let mode = match self.mode_sel {
            0 => Mode::Ai,
            1 => Mode::Human,
            _ => Mode::SelfPlay,
        };
        if mode != Mode::Human {
            self.start_engine();
        }
        let human = if self.side_sel == 0 { Color::W } else { Color::B };
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1);
        let mem = self.book_mem_path.as_ref().map(|p| kramnik::ai::load_book_mem(p)).unwrap_or_default();
        self.keep_aids_record();
        self.game = Game::with_seed(mode, human, seed, mem, self.book_mem_path.clone());
        self.aid_board = crate::table_aids::chess_board();
        self.aid_moves.clear();
        self.aid_ply = 0;
        self.two_players = mode == Mode::Human;
        if self.shared_screen() {
            self.multiplayer_aids_off();
        } else {
            self.multiplayer_aids_back();
        }
        self.rated = None;
        let p = self.opponent().cloned();
        if self.rated_box && mode == Mode::Ai && p.is_some() {
            if self.profile.is_none() {
                self.confirm = Some(Confirm::Experience(2));
                self.dialog = 4;
                return;
            }
            let p = p.unwrap();
            self.rated = Some(Rated { opponent: p.name.clone(), rating: p.rating as i64, colour: human, recorded: false, line: String::new() });
        }
        let mut sides = self.table_sides();
        if self.rated.is_some() && sides[0] != sides[1] {
            sides = [clock::Control::Fischer(10, 3); 2];
            self.pending_note = "Rated games are played on equal time: 10 minutes each, plus 3 seconds a move.".into();
        }
        if self.rated.is_some() && sides[0] == clock::Control::Untimed {
            sides = [clock::Control::Fischer(10, 3); 2];
            self.pending_note = "Rated games are timed: 10 minutes each, plus 3 seconds a move.".into();
        }
        self.clock = Clock::with_sides(sides);
        let now = self.now();
        self.clock.start(0, now);
        self.orient = if mode == Mode::SelfPlay { Color::W } else { human };
        self.selected = None;
        self.targets.clear();
        self.pending.clear();
        self.note = std::mem::take(&mut self.pending_note);
        self.offer = None;
        self.maybe_ai();
    }

    pub fn rated_in_progress(&self) -> bool {
        self.rated.as_ref().is_some_and(|r| !r.recorded) && self.game.over.is_none() && !self.game.history.is_empty()
    }

    pub fn advice_off(&self) -> bool {
        (self.rated.as_ref().is_some_and(|r| !r.recorded) && self.game.over.is_none()) || self.aids_ruled_off()
    }

    pub fn record_rated(&mut self, score: f64, why: &str) {
        let Some(r) = self.rated.as_mut() else { return };
        if r.recorded || self.profile.is_none() {
            return;
        }
        r.recorded = true;
        let (me, them) = (player_name(), format!("{} ({})", r.opponent, r.rating));
        let (w, b) = if r.colour == Color::W { (me, them) } else { (them, me) };
        let pgn = self.game.pgn(&w, &b, "local", &crate::today_and_time().0);
        let (opp, orating, colour) = (r.opponent.clone(), r.rating, r.colour);
        let plies = self.game.history.len() as i64;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        let pr = self.profile.as_mut().unwrap();
        let d = pr.record_at(&opp, orating, score, if colour == Color::W { "w" } else { "b" }, plies, &pgn, now);
        let after = pr.rating;
        self.note = format!("Rated{}: your rating {:+} → {}.", if why.is_empty() { String::new() } else { format!(" ({why})") }, d, after);
        if let Some(r) = self.rated.as_mut() {
            r.line = format!("Your rating: {d:+} → {after}.");
        }
    }

    pub fn settle(&mut self) {
        let Some(o) = self.game.over.clone() else { return };
        let score = match o {
            Over::Mate { winner } | Over::Resign { winner } | Over::Time { winner } => Some(winner),
            _ => None,
        };
        let w = |c: Option<Color>| match c {
            None => 0.5,
            Some(Color::W) => 1.0,
            Some(Color::B) => 0.0,
        };
        if let Some(r) = &self.rated {
            if !r.recorded {
                let mine = r.colour;
                let s = match score {
                    None => 0.5,
                    Some(c) => {
                        if c == mine { 1.0 } else { 0.0 }
                    }
                };
                self.record_rated(s, "");
            }
        }
        if let Some(g) = self.tourney_game.take() {
            self.tourney_game_over(g, w(score));
        }
    }

    pub fn load_profile(&mut self) {
        self.profile = Profile::load(Some(&self.profile_path));
    }

    pub fn adjourn(&mut self) {
        let Some(r) = self.rated.as_mut() else { return };
        let now = self.t0.elapsed().as_secs_f64() * 1000.0;
        self.clock.stop(now);
        let (kind, args) = clock::kind_args(self.clock.control);
        let (left, moves) = self.clock.snapshot();
        let mut m = Map::new();
        m.insert("opponent".into(), json!(r.opponent));
        m.insert("rating".into(), json!(r.rating));
        m.insert("colour".into(), json!(if r.colour == Color::W { "w" } else { "b" }));
        m.insert("sans".into(), json!(self.game.history.iter().map(|h| h.san.clone()).collect::<Vec<_>>()));
        m.insert(
            "clock".into(),
            json!({"kind": kind, "args": args, "left": {"w": left[0], "b": left[1]}, "moves": {"w": moves[0], "b": moves[1]}}),
        );
        let _ = rating::save_adjourned(&self.profile_path, &m);
        r.recorded = true;
    }

    pub fn resume_adjourned(&mut self, st: &Value) -> bool {
        let name = st["opponent"].as_str().unwrap_or("").to_string();
        if !self.set_opponent(&name) {
            self.note = format!("{name} is no longer available; the game cannot be resumed.");
            rating::clear_adjourned(&self.profile_path);
            return false;
        }
        self.mode_sel = 0;
        let colour = if st["colour"].as_str() == Some("b") { Color::B } else { Color::W };
        self.side_sel = if colour == Color::W { 0 } else { 1 };
        self.start_engine();
        let mem = self.book_mem_path.as_ref().map(|p| kramnik::ai::load_book_mem(p)).unwrap_or_default();
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1);
        self.game = Game::with_seed(Mode::Ai, colour, seed, mem, self.book_mem_path.clone());
        self.two_players = false;
        self.multiplayer_aids_back();
        for san in st["sans"].as_array().cloned().unwrap_or_default() {
            match self.game.move_from_san(san.as_str().unwrap_or("")) {
                Some(m) => {
                    self.game.do_move(m);
                }
                None => break,
            }
        }
        let ck = &st["clock"];
        let args: Vec<i64> = ck["args"].as_array().map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
        let control = clock::from_kind_args(ck["kind"].as_str().unwrap_or("untimed"), &args);
        self.clock = Clock::new(control);
        let g = |k: &str, c: &str| ck[k][c].as_f64().unwrap_or(0.0);
        self.clock.restore(
            [g("left", "w"), g("left", "b")],
            [g("moves", "w") as u32, g("moves", "b") as u32],
        );
        let now = self.now();
        self.clock.start(idx(self.game.turn), now);
        self.rated = Some(Rated {
            opponent: name,
            rating: st["rating"].as_i64().unwrap_or(1500),
            colour,
            recorded: false,
            line: String::new(),
        });
        rating::clear_adjourned(&self.profile_path);
        true
    }

    pub fn close_down(&mut self) {
        self.bump_token();
        if self.rated_in_progress() {
            self.adjourn();
        }
        if let Some(n) = &self.net {
            n.link.close();
        }
        self.drop_engine();
        self.aids.close_all();
        self.close_dialogs();
    }

    pub fn set_mode(&mut self, sel: usize) {
        self.mode_sel = sel.min(2);
    }
}

pub fn spawn_quick(games: Vec<(Personality, Personality)>, env: EngineEnv, tx: Sender<Msg>, wake: Option<Wake>, cancel: Arc<AtomicU64>, token: u64) {
    std::thread::spawn(move || {
        for (w, b) in games {
            if cancel.load(Ordering::SeqCst) != token {
                break;
            }
            let (ew, eb) = (Engine::new(&w, &env, None), Engine::new(&b, &env, None));
            let score = match (ew, eb) {
                (Ok(mut ew), Ok(mut eb)) => {
                    let s = kramnik::tournament::play_out(
                        &mut |moves| ew.choose(moves, None, None),
                        &mut |moves| eb.choose(moves, None, None),
                        300,
                    );
                    ew.close();
                    eb.close();
                    s
                }
                _ => 0.5,
            };
            let _ = tx.send(Msg::QuickGame { white: w.name.clone(), black: b.name.clone(), score });
            if let Some(f) = &wake {
                f();
            }
        }
        let _ = tx.send(Msg::QuickDone);
        if let Some(f) = &wake {
            f();
        }
    });
}

pub fn show_styles() -> bool {
    !kramnik::fixes::on(kramnik::fixes::Fix::RatingOnlyOpponents)
}

pub fn show_kinds() -> bool {
    !kramnik::fixes::on(kramnik::fixes::Fix::NoOpponentCategories)
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}
