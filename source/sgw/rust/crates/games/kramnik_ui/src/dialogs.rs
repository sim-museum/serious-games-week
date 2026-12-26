// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kramnik::academy::{self, Academy, Practice, PuzzleSession, Tour};
use kramnik::kansas::{self, Moment, RuleSwitch};
use kramnik::lessons::Exercise;
use kramnik::postgame::{self, MomentRow};
use kramnik::uci_engine::EngineEnv;
use kramnik::rating::Profile;
use kramnik::{Color, Mode, uci_of};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::play::{Msg, Wake};
use crate::{AcademyWindow, App, Cell, MainWindow, MomentItem, TextRow, PostGameWindow, RatingRow, RatingWindow, ChartDot, piece_no, post, sq_of_cell, wrap_lines};

pub const ACADEMY: usize = 0;
pub const PUZZLES: usize = 1;
pub const PRACTICE: usize = 2;
pub const TOUR: usize = 3;
pub const POST_W: f32 = 560.0;
pub const POST_CHART_W: i32 = 542;
pub const POST_NODES: u32 = 50000;
pub const SUMMARY_W: f32 = 760.0;
pub const SUMMARY_H: f32 = 900.0;
pub const RATING_CHART_W: i32 = 622;

pub struct PostGame {
    pub id: u64,
    pub moves: Vec<String>,
    pub sans: Vec<String>,
    pub result: f64,
    pub white: String,
    pub black: String,
    pub human: Color,
    pub mode: Mode,
    pub current: String,
    pub my_rating: i64,
    pub rating_line: String,
    pub people: Vec<(String, i64)>,
    pub head: String,
    pub evals: Option<Vec<i32>>,
    pub shown: Option<postgame::Shown>,
    pub hover: Option<usize>,
    pub kansas: String,
    pub moments: Option<Vec<Moment>>,
    pub rows: Vec<MomentRow>,
    pub sel: Option<usize>,
    pub practice_text: String,
    pub facts: Option<kramnik::summary::Facts>,
    pub tab_summary: bool,
    pub save_status: String,
    pub coach: Coach,
    pub cancel: Arc<AtomicBool>,
    pub ideas: kramnik::pgn_ideas::Ideas,
    pub ideas_run: Option<IdeasRun>,
    pub saved_dir: String,
    pub opened: Option<String>,
}

pub struct IdeasRun {
    shared: Arc<std::sync::Mutex<IdeasShared>>,
    cancel: Arc<AtomicBool>,
    pgn: String,
    pdf: String,
    saved: String,
}

#[derive(Default)]
struct IdeasShared {
    done: usize,
    total: usize,
    ideas: kramnik::pgn_ideas::Ideas,
    finished: Option<kramnik::pgn_ideas::Outcome>,
}

pub struct CoachRun {
    ticket: iq_llm::Ticket,
    built: kramnik::coach_notes::Built,
    cfg: iq_llm::Config,
    started: std::time::Instant,
    last_secs: u64,
}

#[derive(Default)]
pub struct Coach {
    pub run: Option<CoachRun>,
    pub text: String,
    pub transcript: Option<String>,
}

impl Dialogs {
    pub(crate) fn queue_for(&mut self, cfg: &iq_llm::Config) -> &iq_llm::Queue {
        if self.queue_cfg.as_ref() != Some(cfg) {
            self.queue = None;
            self.queue_cfg = Some(cfg.clone());
        }
        self.queue.get_or_insert_with(|| iq_llm::Queue::new(iq_llm::Client::new(cfg.clone())))
    }
}

#[derive(Default)]
pub struct Dialogs {
    pub llm: Option<iq_llm::Config>,
    queue: Option<iq_llm::Queue>,
    queue_cfg: Option<iq_llm::Config>,
    pub academy: Option<Academy>,
    pub puzzles: Option<PuzzleSession>,
    pub practice: Option<Practice>,
    pub tour: Option<Tour>,
    pub post: Option<PostGame>,
    pub viewer: Option<crate::viewer::ViewerState>,
    pub show_viewer: bool,
    pub hide_viewer: bool,
    pub viewer_wanted: bool,
    pub rating_open: bool,
    pub show: [bool; 4],
    pub hide: [bool; 4],
    pub show_post: bool,
    pub show_rating: bool,
    pub hide_post: bool,
    pub next_id: u64,
    pub postgame_auto: bool,
    pub postgame_done: bool,
    pub pgn_describer: Option<Arc<dyn kramnik::pgn_ideas::Describer>>,
}

pub fn html_text(h: &str) -> String {
    let mut out = String::new();
    let mut ol = 0usize;
    let mut i = 0;
    let b = h.as_bytes();
    while i < b.len() {
        if b[i] == b'<' {
            let end = h[i..].find('>').map_or(h.len(), |e| i + e + 1);
            let tag = h[i + 1..end.saturating_sub(1)].trim().to_lowercase();
            let name = tag.trim_start_matches('/').split_whitespace().next().unwrap_or("");
            let closing = tag.starts_with('/');
            match (name, closing) {
                ("h2", true) | ("p", true) | ("ol", true) | ("ul", true) => {
                    if name == "ol" {
                        ol = 0;
                    }
                    while !out.ends_with("\n\n") && !out.is_empty() {
                        out.push('\n');
                    }
                }
                ("li", false) => {
                    if !out.ends_with('\n') && !out.is_empty() {
                        out.push('\n');
                    }
                    ol += 1;
                    out.push_str(&format!("{ol}. "));
                }
                ("br", _) => out.push('\n'),
                _ => {}
            }
            i = end;
        } else {
            let next = h[i..].find('<').map_or(h.len(), |e| i + e);
            out.push_str(&h[i..next]);
            i = next;
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&nbsp;", " ").replace("&#x27;", "'").trim().to_string()
}

fn md_escape(t: &str) -> String {
    let mut o = String::new();
    for c in t.chars() {
        if matches!(c, '*' | '_' | '`' | '[' | ']' | '\\' | '<' | '>') {
            o.push('\\');
        }
        o.push(c);
    }
    o
}

pub fn html_markdown(h: &str) -> String {
    let mut out = String::new();
    let (mut ol, mut in_ol) = (0usize, false);
    let mut i = 0;
    let blank = |out: &mut String| {
        while !out.ends_with("\n\n") && !out.is_empty() {
            out.push('\n');
        }
    };
    while i < h.len() {
        if h.as_bytes()[i] == b'<' {
            let end = h[i..].find('>').map_or(h.len(), |e| i + e + 1);
            let tag = h[i + 1..end.saturating_sub(1)].trim().to_lowercase();
            let name = tag.trim_start_matches('/').split_whitespace().next().unwrap_or("");
            let closing = tag.starts_with('/');
            match (name, closing) {
                ("b", _) | ("strong", _) => out.push_str("**"),
                ("i", _) | ("em", _) => out.push('*'),
                ("h1" | "h2" | "h3" | "h4", false) => {
                    blank(&mut out);
                    out.push_str("**");
                }
                ("h1" | "h2" | "h3" | "h4", true) => {
                    out.push_str("**");
                    out.push_str("\n\n");
                }
                ("p", true) | ("ul", true) => blank(&mut out),
                ("ol", false) => (ol, in_ol) = (0, true),
                ("ul", false) => in_ol = false,
                ("ol", true) => {
                    ol = 0;
                    blank(&mut out);
                }
                ("li", false) => {
                    if !out.ends_with('\n') && !out.is_empty() {
                        out.push('\n');
                    }
                    if in_ol {
                        ol += 1;
                        out.push_str(&format!("{ol}. "));
                    } else {
                        out.push_str("- ");
                    }
                }
                ("br", _) => out.push_str("\n\n"),
                _ => {}
            }
            i = end;
        } else {
            let next = h[i..].find('<').map_or(h.len(), |e| i + e);
            let seg = h[i..next].replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&nbsp;", " ").replace("&#x27;", "'");
            out.push_str(&md_escape(&seg));
            i = next;
        }
    }
    out.trim().to_string()
}

pub fn rich(h: &str) -> slint::StyledText {
    slint::StyledText::from_markdown(&html_markdown(h)).unwrap_or_else(|_| slint::StyledText::from_plain_text(&html_text(h)))
}

pub fn feedback_parts(h: &str) -> (String, u8, String, bool) {
    if h.is_empty() {
        return (String::new(), 2, String::new(), false);
    }
    if let Some(rest) = h.strip_prefix("<i>") {
        return (String::new(), 2, html_text(rest), true);
    }
    let (colour, body) = if let Some(r) = h.strip_prefix("<span style='color:#1a7f37'>") {
        (0, r)
    } else if let Some(r) = h.strip_prefix("<span style='color:#b35900'>") {
        (1, r)
    } else {
        (2, h)
    };
    if colour < 2 {
        let (lead, rest) = body.split_once("</span>").unwrap_or((body, ""));
        return (html_text(lead), colour, html_text(rest), false);
    }
    match body.strip_prefix("<b>").and_then(|r| r.split_once("</b>")) {
        Some((lead, rest)) => (html_text(lead), 2, html_text(rest), false),
        None => (String::new(), 2, html_text(body), false),
    }
}

pub fn blank_cell() -> Cell {
    Cell {
        piece: 0,
        light: true,
        last: false,
        sel: false,
        kind: 0,
        heat: 0.0,
        zone: 0,
        book: 0,
        bookto: 0,
        cand: 0,
        cand_color: slint::Color::from_argb_u8(0, 0, 0, 0),
        cand_label: "".into(),
        faded: false,
        pad: 0,
    }
}

fn exercise_cells(v: &academy::ExerciseView) -> Vec<Cell> {
    (0..64)
        .map(|i| {
            let sq = sq_of_cell(v.orient, i);
            let (r, c) = (sq >> 3, sq & 7);
            Cell {
                piece: v.board[sq].map_or(0, piece_no),
                light: (r + c) % 2 == 0,
                last: v.last.is_some_and(|m| m.frm as usize == sq || m.to as usize == sq),
                sel: v.selected == Some(sq),
                ..blank_cell()
            }
        })
        .collect()
}

fn sv(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

pub(crate) fn files_ranks(orient: Color) -> (ModelRc<SharedString>, ModelRc<SharedString>) {
    let f: Vec<String> = (0..8).map(|k| (if orient == Color::W { b"ABCDEFGH"[k] } else { b"HGFEDCBA"[k] } as char).to_string()).collect();
    let r: Vec<String> = (0..8).map(|k| (if orient == Color::W { 8 - k } else { k + 1 }).to_string()).collect();
    (sv(f), sv(r))
}

impl App {
    pub fn open_academy(&mut self) {
        if self.dlg.academy.is_none() {
            let mut ac = Academy::new();
            if kramnik::fixes::on(kramnik::fixes::Fix::FirstOpponentChecked) {
                ac.first = self.first_opponent();
                ac.open_lesson(0);
            }
            self.dlg.academy = Some(ac);
        }
        self.dlg.show[ACADEMY] = true;
    }

    pub fn first_opponent(&mut self) -> Option<(String, i32)> {
        if !kramnik::fixes::on(kramnik::fixes::Fix::FirstOpponentChecked) {
            return None;
        }
        if self.first.is_none() {
            let env = self.env.clone();
            let pick = academy::first_opponent(&self.people, &mut |c| {
                let secs = if c.engine == kramnik::personalities::EngineKind::Leela { kramnik::uci_engine::START_CHECK_SECONDS } else { kramnik::uci_engine::FSF_CHECK_SECONDS };
                kramnik::uci_engine::engine_starts(c, &env, secs)
            });
            self.first = Some(pick.map(|p| (p.name.clone(), p.rating)));
        }
        self.first.clone().flatten()
    }

    pub fn pick_first_opponent(&mut self) {
        match self.first_opponent() {
            Some((name, _)) => {
                if self.set_opponent(&name) {
                    self.first_game = true;
                }
            }
            None => self.first_game = self.first.is_some(),
        }
    }

    pub fn open_puzzles(&mut self) {
        if self.dlg.puzzles.is_none() {
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1);
            self.dlg.puzzles = Some(PuzzleSession::new(seed));
        }
        self.dlg.show[PUZZLES] = true;
    }

    pub fn open_tour(&mut self) {
        self.first_opponent();
        if self.dlg.tour.is_none() {
            self.dlg.tour = Some(Tour::new(&academy::load_puzzles()));
        }
        self.dlg.show[TOUR] = true;
    }

    pub fn open_practice(&mut self, exs: Vec<Exercise>) {
        if exs.is_empty() {
            return;
        }
        self.dlg.practice = Some(Practice::new(exs));
        self.dlg.show[PRACTICE] = true;
    }

    pub fn open_rating(&mut self) {
        if self.profile.is_none() {
            self.note = "No rated games yet: tick \"Rated game\" to start a rating.".into();
            return;
        }
        self.dlg.rating_open = true;
        self.dlg.show_rating = true;
    }

    pub fn welcome(&mut self) {
        if self.profile.is_none() && academy::load_state().is_empty() {
            self.note = "New to Kramnik chess? It looks like ordinary chess, but it isn't. Academy → Getting started shows the difference in five minutes.".into();
            if std::env::var("KRAMNIK_TOUR").map_or(true, |v| v != "0") {
                self.open_tour();
            }
        }
    }

    pub fn play_first(&mut self, name: &str) {
        if name.is_empty() || !self.set_opponent(name) {
            return;
        }
        self.first_game = true;
        self.mode_sel = 0;
        self.rated_box = false;
        self.new_game();
    }

    pub fn play_against(&mut self, name: &str) {
        if name.is_empty() || !self.set_opponent(name) {
            return;
        }
        self.first_game = false;
        self.mode_sel = 0;
        self.rated_box = false;
        self.new_game();
    }

    pub fn dlg_board(&mut self, kind: usize, cell: usize) {
        let orient = match kind {
            ACADEMY => self.dlg.academy.as_ref().map(|a| a.view.orient),
            PUZZLES => self.dlg.puzzles.as_ref().map(|a| a.view.orient),
            PRACTICE => self.dlg.practice.as_ref().map(|a| a.view.orient),
            _ => self.dlg.tour.as_ref().map(|a| a.view.orient),
        };
        let Some(orient) = orient else { return };
        let sq = sq_of_cell(orient, cell);
        match kind {
            ACADEMY => self.dlg.academy.as_mut().unwrap().on_square(sq),
            PUZZLES => self.dlg.puzzles.as_mut().unwrap().on_square(sq),
            PRACTICE => {
                let p = self.dlg.practice.as_mut().unwrap();
                p.view.on_square(sq);
            }
            _ => self.dlg.tour.as_mut().unwrap().on_square(sq),
        }
    }

    pub fn dlg_list(&mut self, row: usize) {
        if let Some(a) = self.dlg.academy.as_mut() {
            a.open_lesson(row);
        }
    }

    pub fn dlg_prev(&mut self, kind: usize) {
        if kind == ACADEMY {
            if let Some(a) = self.dlg.academy.as_mut() {
                a.go(a.index as i64 - 1);
            }
        }
    }

    pub fn dlg_show(&mut self, kind: usize) {
        match kind {
            ACADEMY => self.dlg.academy.as_mut().map(|a| a.reveal()),
            PUZZLES => self.dlg.puzzles.as_mut().map(|a| a.reveal()),
            PRACTICE => self.dlg.practice.as_mut().map(|p| {
                p.view.reveal();
            }),
            _ => self.dlg.tour.as_mut().map(|a| a.reveal()),
        };
    }

    pub fn dlg_next(&mut self, kind: usize) {
        match kind {
            ACADEMY => {
                if let Some(a) = self.dlg.academy.as_mut() {
                    a.go(a.index as i64 + 1);
                }
            }
            PUZZLES => {
                if let Some(a) = self.dlg.puzzles.as_mut() {
                    a.next_puzzle();
                }
            }
            PRACTICE => {
                if let Some(p) = self.dlg.practice.as_mut() {
                    p.go(p.index as i64 + 1);
                }
            }
            _ => {
                if let Some(t) = self.dlg.tour.as_mut() {
                    if t.next_enabled && t.step + 1 < t.steps.len() {
                        t.go(t.step + 1);
                    }
                }
            }
        }
    }

    pub fn dlg_play(&mut self, kind: usize) {
        match kind {
            ACADEMY => {
                let n = self.dlg.academy.as_ref().map(|a| a.opponent()).unwrap_or_default();
                let first = self.dlg.academy.as_ref().is_some_and(|a| a.lesson == Some(0)) && self.first.clone().flatten().is_some_and(|f| f.0 == n);
                if first {
                    self.play_first(&n);
                } else {
                    self.play_against(&n);
                }
            }
            PUZZLES => {
                let n = self.dlg.puzzles.as_ref().map(|a| a.specialist.clone()).unwrap_or_default();
                self.play_against(&n);
            }
            TOUR => {
                if let Some(t) = self.dlg.tour.as_ref() {
                    let name = t.play().to_string();
                    self.aids.coach = true;
                    self.dlg.hide[TOUR] = true;
                    match self.first_opponent() {
                        Some((first, _)) => self.play_first(&first),
                        None => self.play_against(&name),
                    }
                }
            }
            _ => {}
        }
    }

    pub fn dlg_later(&mut self) {
        self.dlg.hide[TOUR] = true;
    }

    pub fn start_postgame(&mut self) {
        if !self.env.available() || self.game.history.is_empty() {
            return;
        }
        let g = &self.game;
        let result = match &g.over {
            Some(kramnik::Over::Mate { winner }) | Some(kramnik::Over::Resign { winner }) | Some(kramnik::Over::Time { winner }) => {
                if *winner == Color::W { 1.0 } else { 0.0 }
            }
            _ => 0.5,
        };
        let opp = match &self.playing {
            Some(n) => n.clone(),
            None => self.opponent().map_or_else(|| self.opp_name(), |p| p.name.clone()),
        };
        let me = crate::play::player_name();
        let opp = match self.left_note.as_ref() {
            Some(n) => format!("{}, then {opp}", n.peer),
            None => opp,
        };
        let (white, black) = if g.human == Color::W { (me, opp.clone()) } else { (opp.clone(), me) };
        let moves: Vec<String> = g.history.iter().map(|h| uci_of(&h.m)).collect();
        let sans: Vec<String> = g.history.iter().map(|h| h.san.clone()).collect();
        let mine = self.profile.as_ref().map(|p| p.rating).or_else(|| self.opponent().map(|p| p.rating as i64)).unwrap_or(1400);
        let line = self.rated.as_ref().map(|r| r.line.clone()).unwrap_or_default();
        if let Some(old) = &self.dlg.post {
            old.cancel.store(true, Ordering::SeqCst);
        }
        self.dlg.next_id += 1;
        let id = self.dlg.next_id;
        let cancel = Arc::new(AtomicBool::new(false));
        let pg = PostGame {
            id,
            moves: moves.clone(),
            sans,
            result,
            white,
            black,
            human: g.human,
            mode: g.mode,
            current: opp,
            my_rating: mine,
            rating_line: line,
            people: self.people.iter().map(|p| (p.name.clone(), p.rating as i64)).collect(),
            head: "Analysing the game…".into(),
            evals: None,
            shown: None,
            hover: None,
            kansas: String::new(),
            moments: None,
            rows: vec![],
            sel: None,
            practice_text: String::new(),
            facts: None,
            tab_summary: false,
            save_status: String::new(),
            coach: Coach::default(),
            cancel: cancel.clone(),
            ideas: Default::default(),
            ideas_run: None,
            saved_dir: String::new(),
            opened: None,
        };
        let meta = kramnik::summary::Meta { white: pg.white.clone(), black: pg.black.clone(), result: g.result_str().to_string(), site: "local".into(), date: crate::today_and_time().0 };
        self.dlg.post = Some(pg);
        self.dlg.show_post = true;
        spawn_post(self.env.clone(), self.game.start_fen(), moves, meta, id, self.tx.clone(), self.wake.clone(), cancel);
    }

    pub fn check_postgame(&mut self) {
        if !self.dlg.postgame_auto || self.dlg.postgame_done {
            return;
        }
        let g = &self.game;
        if g.over.is_some() && g.mode == Mode::Ai && !g.history.is_empty() {
            self.dlg.postgame_done = true;
            if std::env::var("KRAMNIK_POSTGAME").map_or(true, |v| v != "0") {
                self.start_postgame();
            }
        }
    }

    pub fn on_post_evals(&mut self, id: u64, evals: Option<Vec<i32>>) {
        let Some(p) = self.dlg.post.as_mut().filter(|p| p.id == id) else { return };
        let Some(e) = evals else { return };
        let shown = postgame::show(&e, p.result, &p.sans, &p.white, &p.black, &p.people, &p.current, p.my_rating, p.human, &p.rating_line);
        p.head = html_text(&shown.head.replace("<br>", "\n"));
        p.shown = Some(shown);
        p.evals = Some(e);
    }

    pub fn on_post_moments(&mut self, id: u64, moments: Option<Vec<Moment>>) {
        let Some(p) = self.dlg.post.as_mut().filter(|p| p.id == id) else { return };
        let Some(ms) = moments else { return };
        p.kansas = html_text(&postgame::kansas_head(&ms));
        p.rows = postgame::moment_rows(&ms, Some(p.human), &p.white, &p.black);
        let n = postgame::practice_for(&ms, Some(p.human), p.mode).len();
        p.practice_text = postgame::practice_button(n).unwrap_or_default();
        p.moments = Some(ms);
    }

    pub fn on_post_progress(&mut self, id: u64, text: String) {
        let Some(p) = self.dlg.post.as_mut().filter(|p| p.id == id) else { return };
        if text.starts_with("<b>Self-capture moments") {
            p.kansas = html_text(&text);
        } else if p.evals.is_none() {
            p.head = text;
        }
    }

    pub fn on_post_summary(&mut self, id: u64, facts: kramnik::summary::Facts) {
        let mut facts = facts;
        self.left_into_facts(&mut facts);
        if let Some(l) = crate::clock::handicap_line(self.clock.sides) {
            facts.table.push(l);
            facts.tags = crate::clock::handicap_tags(self.clock.sides);
        }
        facts.aids = self.aids_used();
        let Some(p) = self.dlg.post.as_mut().filter(|p| p.id == id) else { return };
        p.facts = Some(facts);
        if self.dlg.viewer_wanted {
            self.open_viewer();
            self.dlg.viewer_wanted = false;
        }
        if self.dlg.postgame_auto && std::env::var("KRAMNIK_AUTOSAVE").map_or(true, |v| v != "0") {
            self.post_save_summary();
        }
    }

    pub fn post_tab(&mut self, summary: bool) {
        if let Some(p) = self.dlg.post.as_mut() {
            p.tab_summary = summary;
        }
    }

    pub fn post_save_summary(&mut self) {
        if self.dlg.post.as_ref().is_some_and(|p| p.ideas_run.is_some()) {
            self.cancel_pgn_ideas();
            return;
        }
        let Some(p) = self.dlg.post.as_mut() else { return };
        let Some(f) = p.facts.as_ref() else { return };
        let [y, mo, d, hh, mi, ss] = iq_common::localtime::local_now();
        let stem = format!("{}/kramnik_{y:04}{mo:02}{d:02}_{hh:02}{mi:02}{ss:02}", crate::pgn_dir());
        let mut base = stem.clone();
        let mut k = 2;
        while std::path::Path::new(&format!("{base}_annotated.pgn")).exists() || std::path::Path::new(&format!("{base}_annotated.pdf")).exists() {
            base = format!("{stem}_{k}");
            k += 1;
        }
        let (pgn, json, coach) = (format!("{base}_annotated.pgn"), format!("{base}_summary.json"), format!("{base}_coach.txt"));
        let (std_pgn, pdf) = (format!("{base}_standard.pgn"), format!("{base}_annotated.pdf"));
        let flipped = p.human == Color::B;
        let mut r = std::fs::write(&pgn, kramnik::export::native_pgn_with(f, &p.ideas))
            .and_then(|_| std::fs::write(&pdf, kramnik::report::game_pdf(f, &p.ideas, flipped)))
            .and_then(|_| std::fs::write(&std_pgn, kramnik::export::standard_pgn(f)))
            .and_then(|_| std::fs::write(&json, kramnik::summary::facts_json(f)));
        let mut names = format!("{} and .pdf, {} (for other chess programs), {}", file_name(&pgn), file_name(&std_pgn), file_name(&json));
        if let (Ok(()), Some(t)) = (&r, p.coach.transcript.as_ref()) {
            r = std::fs::write(&coach, t);
            names.push_str(&format!(", {}", file_name(&coach)));
        }
        let saved = format!("in {}: {names}", crate::pgn_dir());
        p.saved_dir = crate::pgn_dir();
        p.save_status = match r {
            Ok(()) => format!("Saved {saved}"),
            Err(e) => {
                p.save_status = format!("Could not save: {e}");
                return;
            }
        };
        self.start_pgn_ideas(pgn, pdf, saved);
    }

    pub fn post_open_folder(&mut self) {
        let Some(p) = self.dlg.post.as_mut().filter(|p| !p.saved_dir.is_empty()) else { return };
        p.opened = Some(p.saved_dir.clone());
        if std::env::var_os("KRAMNIK_NO_OPEN").is_none() && std::env::var_os("SGW_SMOKE").is_none() {
            let opener = if cfg!(windows) { "explorer" } else { "xdg-open" };
            if let Err(e) = std::process::Command::new(opener).arg(&p.saved_dir).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
                p.save_status = format!("Could not open {}: {e}", p.saved_dir);
            }
        }
    }

    fn start_pgn_ideas(&mut self, pgn: String, pdf: String, saved: String) {
        let cfg = self.dlg.llm.clone().unwrap_or_else(iq_llm::Config::load);
        let describer: Option<Arc<dyn kramnik::pgn_ideas::Describer>> =
            self.dlg.pgn_describer.clone().or_else(|| kramnik::pgn_ideas::describer_for(&cfg).map(Arc::from));
        let Some(d) = describer else { return };
        let Some(p) = self.dlg.post.as_mut() else { return };
        let Some(f) = p.facts.clone() else { return };
        let max = kramnik::pgn_ideas::max_moments();
        let key = kramnik::pgn_ideas::key_moments(&f, max);
        if key.is_empty() || key.iter().all(|k| p.ideas.get(*k).is_some()) {
            return;
        }
        let shared = Arc::new(std::sync::Mutex::new(IdeasShared { total: key.len(), ..IdeasShared::default() }));
        let cancel = Arc::new(AtomicBool::new(false));
        let (sh, stop, post_stop, wake) = (shared.clone(), cancel.clone(), p.cancel.clone(), self.wake.clone());
        std::thread::spawn(move || {
            let cancelled = || stop.load(Ordering::SeqCst) || post_stop.load(Ordering::SeqCst);
            let mut progress = |done: usize, total: usize, ideas: &kramnik::pgn_ideas::Ideas| {
                if let Ok(mut s) = sh.lock() {
                    (s.done, s.total, s.ideas) = (done, total, ideas.clone());
                }
                if let Some(w) = &wake {
                    w();
                }
            };
            let out = kramnik::pgn_ideas::explain_for_game(&f, &*d, max, &cancelled, &mut progress);
            if let Ok(mut s) = sh.lock() {
                s.finished = Some(out);
            }
            if let Some(w) = &wake {
                w();
            }
        });
        p.save_status = kramnik::pgn_ideas::progress_text(0, key.len());
        p.ideas_run = Some(IdeasRun { shared, cancel, pgn, pdf, saved });
    }

    pub fn pump_pgn_ideas(&mut self) -> bool {
        let Some(p) = self.dlg.post.as_mut() else { return false };
        let Some(r) = p.ideas_run.as_ref() else { return false };
        let (finished, done, total) = match r.shared.lock() {
            Ok(mut s) => (s.finished.take(), s.done, s.total),
            Err(_) => (None, 0, 0),
        };
        match finished {
            Some(out) => {
                let r = p.ideas_run.take().expect("a run");
                Self::finish_pgn_ideas(p, r, out.ideas, out.total, out.cancelled, (out.no_answer, out.unusable));
                true
            }
            None => {
                let t = kramnik::pgn_ideas::progress_text(done, total);
                let changed = t != p.save_status;
                p.save_status = t;
                changed
            }
        }
    }

    pub fn cancel_pgn_ideas(&mut self) {
        let Some(p) = self.dlg.post.as_mut() else { return };
        let Some(r) = p.ideas_run.take() else { return };
        r.cancel.store(true, Ordering::SeqCst);
        let (ideas, total) = r.shared.lock().map(|s| (s.ideas.clone(), s.total)).unwrap_or_default();
        Self::finish_pgn_ideas(p, r, ideas, total, true, (0, 0));
    }

    fn finish_pgn_ideas(p: &mut PostGame, r: IdeasRun, ideas: kramnik::pgn_ideas::Ideas, total: usize, cancelled: bool, (no_answer, unusable): (usize, usize)) {
        for (k, v) in ideas.by_ply {
            p.ideas.by_ply.insert(k, v);
        }
        if ideas.writer.is_some() {
            p.ideas.writer = ideas.writer;
        }
        let n = p.ideas.len();
        let written = match (n, p.facts.as_ref()) {
            (0, _) | (_, None) => Ok(()),
            (_, Some(f)) => std::fs::write(&r.pgn, kramnik::export::native_pgn_with(f, &p.ideas))
                .and_then(|_| std::fs::write(&r.pdf, kramnik::report::game_pdf(f, &p.ideas, p.human == Color::B))),
        };
        p.save_status = match (written, n, cancelled) {
            (Err(e), _, _) => format!("The explanations could not be added ({e}). Saved {}", r.saved),
            (Ok(()), _, true) => format!("Explanations stopped: {n} of {total} engine lines explained. Saved {}", r.saved),
            (Ok(()), _, false) => kramnik::pgn_ideas::done_text(n, total, no_answer, unusable, &r.saved),
        };
    }

    pub(crate) fn coach_context(p: &PostGame) -> kramnik::coach_notes::Context {
        let rating_of = |name: &str| p.people.iter().find(|(n, _)| n == name).map(|(_, r)| *r);
        let white_human = p.human == Color::W;
        let (w, b) = if white_human { (Some(p.my_rating), rating_of(&p.black)) } else { (rating_of(&p.white), Some(p.my_rating)) };
        kramnik::coach_notes::Context { human_side: Some(if white_human { "white" } else { "black" }.into()), white_rating: w, black_rating: b }
    }

    pub fn post_write_coach(&mut self) {
        let cfg = self.dlg.llm.clone().unwrap_or_else(iq_llm::Config::load);
        let Some(p) = self.dlg.post.as_ref() else { return };
        if p.coach.run.is_some() {
            return;
        }
        let Some(f) = p.facts.as_ref() else { return };
        let built = kramnik::coach_notes::build_for(f, &Self::coach_context(p), &cfg);
        if let Some(v) = kramnik::coach_notes::cache().and_then(|c| c.load(&built.cache_key)) {
            self.coach_done(&built, &cfg, Ok(v));
            return;
        }
        let queue = self.dlg.queue_for(&cfg);
        let ticket = queue.submit(built.request.clone());
        let Some(p) = self.dlg.post.as_mut() else { return };
        p.coach.text = format!("Asking the {} ...", who(&cfg));
        p.coach.run = Some(CoachRun { ticket, built, cfg, started: std::time::Instant::now(), last_secs: 0 });
    }

    pub fn pump_coach(&mut self) -> bool {
        let Some(p) = self.dlg.post.as_mut() else { return false };
        let Some(r) = p.coach.run.as_mut() else { return false };
        if !r.ticket.is_done() {
            let secs = r.started.elapsed().as_secs();
            if secs == r.last_secs {
                return false;
            }
            r.last_secs = secs;
            p.coach.text = format!("Asking the {} ... {secs} s", who(&r.cfg));
            return true;
        }
        let r = p.coach.run.take().unwrap();
        let result = r.ticket.wait();
        if let Ok(v) = &result {
            kramnik::coach_notes::note_used(&r.built);
            if let Some(c) = kramnik::coach_notes::cache().filter(|_| !r.built.cache_key.is_empty()) {
                let _ = c.store(&r.built.cache_key, v);
            }
        }
        self.coach_done(&r.built, &r.cfg, result);
        true
    }

    fn coach_done(&mut self, built: &kramnik::coach_notes::Built, cfg: &iq_llm::Config, result: Result<serde_json::Value, iq_llm::LlmError>) {
        let Some(p) = self.dlg.post.as_mut() else { return };
        let out = kramnik::coach_notes::finish(built, cfg, result);
        p.coach.transcript = Some(out.transcript);
        match (out.notes, p.facts.as_mut()) {
            (Some(n), Some(f)) => {
                p.coach.text = format!("{}\n{}", n.window_text(f).trim_end(), kramnik::coach_notes::written_by(cfg.current_backend().writer()));
                f.coach = Some(n);
                f.writer = Some(cfg.current_backend().writer().to_string());
            }
            _ => p.coach.text = out.error.unwrap_or_default(),
        }
    }

    pub fn post_hover(&mut self, x: f32) {
        if let Some(p) = self.dlg.post.as_mut() {
            if let Some(e) = &p.evals {
                p.hover = Some(postgame::chart_hover_index(x as f64, POST_CHART_W, e.len()));
            }
        }
    }

    pub fn post_chart_click(&mut self, x: f32) {
        let Some(n) = self.dlg.post.as_ref().and_then(|p| p.evals.as_ref().map(|e| e.len())) else { return };
        let ply = postgame::chart_hover_index(x as f64, POST_CHART_W, n);
        self.go_to(ply);
    }

    pub fn post_moment(&mut self, row: usize) {
        let Some(ply) = self.dlg.post.as_ref().and_then(|p| p.rows.get(row).map(|r| r.ply)) else { return };
        if let Some(p) = self.dlg.post.as_mut() {
            p.sel = Some(row);
        }
        self.go_to(ply + 1);
    }

    pub fn post_practise(&mut self) {
        let Some(p) = self.dlg.post.as_ref() else { return };
        let exs = postgame::practice_for(p.moments.as_deref().unwrap_or(&[]), Some(p.human), p.mode);
        self.open_practice(exs);
    }

    pub fn post_suggest(&mut self) {
        let Some(name) = self.dlg.post.as_ref().and_then(|p| p.shown.as_ref()?.suggested.map(|i| p.people[i].0.clone())) else { return };
        self.close_post();
        self.set_opponent(&name);
        self.new_game();
    }

    pub fn close_post(&mut self) {
        if let Some(p) = self.dlg.post.take() {
            p.cancel.store(true, Ordering::SeqCst);
            if let Some(r) = &p.ideas_run {
                r.cancel.store(true, Ordering::SeqCst);
            }
        }
        self.dlg.hide_post = true;
        self.close_viewer();
    }

    pub fn close_dialogs(&mut self) {
        if let Some(p) = &self.dlg.post {
            p.cancel.store(true, Ordering::SeqCst);
        }
    }
}

fn spawn_post(env: EngineEnv, start: Option<String>, moves: Vec<String>, meta: kramnik::summary::Meta, id: u64, tx: std::sync::mpsc::Sender<Msg>, wake: Option<Wake>, cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let send = |m: Msg| {
            let _ = tx.send(m);
            if let Some(w) = &wake {
                w();
            }
        };
        let cancelled = || cancel.load(Ordering::SeqCst);
        let mut prog = |i: usize, n: usize| send(Msg::PostProgress { id, text: postgame::analysing_text(i, n) });
        let mut canc = || cancelled();
        let searches = kramnik::summary::search_game_from(&env, start.as_deref(), &moves, POST_NODES, Some(&mut prog), Some(&mut canc));
        let searches = match searches {
            Ok(Some(s)) if !cancelled() => s,
            _ => return,
        };
        send(Msg::PostEvals { id, evals: Some(searches.iter().map(|s| s.eval).collect()) });
        let mut found: Vec<Moment> = vec![];
        if let Ok(mut rs) = RuleSwitch::new(&env.binary, &env.variants, postgame::KANSAS_NODES, &env.extra_env) {
            let mut kprog = |i: usize, n: usize| send(Msg::PostProgress { id, text: postgame::kansas_progress_text(i, n) });
            let mut kcanc = || cancelled();
            let ms = kansas::moments(&moves, &mut rs, start.as_deref().unwrap_or(kramnik::START_FEN), Some(&mut kcanc), Some(&mut kprog));
            rs.close();
            match ms {
                Ok(Some(ms)) if !cancelled() => {
                    found = ms.clone();
                    send(Msg::PostMoments { id, moments: Some(ms) });
                }
                _ => return,
            }
        }
        if let Ok(f) = kramnik::summary::build_facts_from(&meta, start.as_deref(), &moves, &searches, &found, POST_NODES) {
            send(Msg::PostSummary { id, facts: Box::new(f) });
        }
    });
}

thread_local! {
    static AW: RefCell<Vec<Option<AcademyWindow>>> = const { RefCell::new(Vec::new()) };
    static PW: RefCell<Option<PostGameWindow>> = const { RefCell::new(None) };
    static RW: RefCell<Option<RatingWindow>> = const { RefCell::new(None) };
}

pub fn with_academy_window<R>(kind: usize, f: impl FnOnce(&AcademyWindow) -> R) -> Option<R> {
    let w = AW.with(|w| w.borrow().get(kind).and_then(|o| o.as_ref().map(|x| x.as_weak())));
    w.and_then(|w| w.upgrade()).map(|w| f(&w))
}

pub fn with_post_window<R>(f: impl FnOnce(&PostGameWindow) -> R) -> Option<R> {
    let w = PW.with(|w| w.borrow().as_ref().map(|x| x.as_weak()));
    w.and_then(|w| w.upgrade()).map(|w| f(&w))
}

pub fn with_rating_window<R>(f: impl FnOnce(&RatingWindow) -> R) -> Option<R> {
    let w = RW.with(|w| w.borrow().as_ref().map(|x| x.as_weak()));
    w.and_then(|w| w.upgrade()).map(|w| f(&w))
}

pub fn top_window() -> Option<Top> {
    if crate::viewer::viewer_visible() {
        return Some(Top::Viewer);
    }
    if with_post_window(|w| w.window().is_visible()) == Some(true) {
        return Some(Top::Post);
    }
    if with_rating_window(|w| w.window().is_visible()) == Some(true) {
        return Some(Top::Rating);
    }
    (0..4).rev().find(|&k| with_academy_window(k, |w| w.window().is_visible()) == Some(true)).map(Top::Academy)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Top {
    Viewer,
    Post,
    Rating,
    Academy(usize),
}

pub fn hide_academy(kind: usize) {
    with_academy_window(kind, |w| {
        let _ = w.hide();
    });
}

pub fn hide_rating() {
    with_rating_window(|w| {
        let _ = w.hide();
    });
}

fn file_name(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

pub fn move_ref(line: &str) -> Option<usize> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let n: usize = line[start..i].parse().ok()?;
            let dots = b[i..].iter().take_while(|c| **c == b'.').count();
            if n > 0 && (dots == 1 || dots == 3) {
                let mut j = i + dots;
                while j < b.len() && b[j] == b' ' {
                    j += 1;
                }
                if j < b.len() && b"KQRBNOabcdefgh".contains(&b[j]) {
                    return Some(if dots == 1 { 2 * n - 1 } else { 2 * n });
                }
            }
            continue;
        }
        i += 1;
    }
    None
}

pub fn text_rows(text: &str) -> Vec<TextRow> {
    let mut last: Option<usize> = None;
    text.split('\n')
        .map(|l| {
            let ply = match move_ref(l) {
                Some(p) => {
                    last = Some(p);
                    Some(p)
                }
                None if l.starts_with(' ') && !l.trim().is_empty() => last,
                None => {
                    if l.trim().is_empty() {
                        last = None;
                    }
                    None
                }
            };
            TextRow { text: l.into(), ply: ply.map_or(-1, |p| p as i32) }
        })
        .collect()
}

fn lines_h(text: &str, width: f32) -> f32 {
    wrap_lines(text, width) as f32 * 22.0 + 2.0
}

fn fill_academy(win: &AcademyWindow, a: &App, kind: usize) {
    let (view, head, counter_extra) = match kind {
        ACADEMY => (a.dlg.academy.as_ref().map(|x| &x.view), String::new(), ()),
        PUZZLES => (a.dlg.puzzles.as_ref().map(|x| &x.view), a.dlg.puzzles.as_ref().map(|p| html_text(&p.head)).unwrap_or_default(), ()),
        PRACTICE => (a.dlg.practice.as_ref().map(|x| &x.view), String::new(), ()),
        _ => (a.dlg.tour.as_ref().map(|x| &x.view), String::new(), ()),
    };
    let _ = counter_extra;
    let Some(view) = view else { return };
    win.set_kind(kind as i32);
    win.set_win_title(match kind {
        ACADEMY => "Kramnik Academy",
        PUZZLES => "Self-capture puzzles",
        PRACTICE => "Practise your game's self-capture moments",
        _ => "Getting started",
    }
    .into());
    let (files, ranks) = files_ranks(view.orient);
    win.set_files(files);
    win.set_ranks(ranks);
    win.set_cells(ModelRc::new(VecModel::from(exercise_cells(view))));
    win.set_counter(view.counter.as_str().into());
    win.set_prompt(html_text(&view.prompt).into());
    let (lead, col, rest, italic) = feedback_parts(&view.feedback);
    win.set_fb_lead(lead.into());
    win.set_fb_color(match col {
        0 => slint::Color::from_rgb_u8(0x1a, 0x7f, 0x37),
        1 => slint::Color::from_rgb_u8(0xb3, 0x59, 0x00),
        _ => slint::Color::from_rgb_u8(0, 0, 0),
    });
    win.set_fb_rest(rest.into());
    win.set_fb_italic(italic);
    win.set_view_visible(true);
    win.set_text_visible(false);
    win.set_show_visible(true);
    win.set_next_visible(true);
    win.set_play_visible(false);
    win.set_later_visible(false);
    win.set_prev_visible(false);
    win.set_next_text("Next ▶".into());
    win.set_head(head.as_str().into());
    match kind {
        ACADEMY => {
            let ac = a.dlg.academy.as_ref().unwrap();
            win.set_list(sv(ac.list_items()));
            win.set_list_sel(ac.lesson.map_or(-1, |i| i as i32));
            win.set_text(html_text(&ac.html).into());
            win.set_rich(rich(&ac.html));
            win.set_text_visible(true);
            win.set_prev_visible(true);
            win.set_prev_enabled(ac.prev_enabled);
            win.set_next_enabled(ac.next_enabled);
            win.set_play_text(ac.play_button.as_str().into());
            win.set_play_visible(ac.play_visible);
        }
        PUZZLES => {
            let p = a.dlg.puzzles.as_ref().unwrap();
            win.set_next_text("Next puzzle ▶".into());
            win.set_next_enabled(true);
            win.set_play_text(p.play_button.as_str().into());
            win.set_play_visible(!p.play_button.is_empty());
        }
        PRACTICE => {
            let p = a.dlg.practice.as_ref().unwrap();
            win.set_next_enabled(p.next_enabled);
        }
        _ => {
            let t = a.dlg.tour.as_ref().unwrap();
            let step = &t.steps[t.step];
            let (is_ex, is_end) = (matches!(step, academy::TourStep::Ex(_)), matches!(step, academy::TourStep::End(_)));
            win.set_head(format!("Getting started · step {} of {}", t.step + 1, t.steps.len()).as_str().into());
            win.set_view_visible(is_ex);
            win.set_text_visible(!is_ex);
            if let academy::TourStep::Text(h) | academy::TourStep::End(h) = step {
                win.set_text(html_text(h).into());
                win.set_rich(rich(h));
            }
            win.set_show_visible(is_ex);
            win.set_next_visible(!is_end);
            win.set_next_enabled(t.next_enabled);
            win.set_play_visible(is_end);
            let play = match a.first.clone().flatten() {
                Some((n, r)) => format!("Play {n} ({r}) now"),
                None => format!("Play {} now", academy::TOUR_OPPONENT),
            };
            win.set_play_text(play.as_str().into());
            win.set_later_visible(true);
        }
    }
}

fn fill_post(win: &PostGameWindow, a: &App) {
    let Some(p) = a.dlg.post.as_ref() else { return };
    let w = POST_W - 18.0;
    win.set_head(p.head.as_str().into());
    win.set_head_h(lines_h(&p.head, w));
    if let Some(e) = &p.evals {
        let n = e.len();
        let pts: Vec<(f64, f64)> = e.iter().enumerate().map(|(i, v)| postgame::chart_pt(POST_CHART_W, 200, n, i, *v)).collect();
        let line = pts.iter().enumerate().map(|(i, (x, y))| format!("{} {x:.1} {y:.1}", if i == 0 { "M" } else { "L" })).collect::<Vec<_>>().join(" ");
        let (a0, a1) = (postgame::chart_pt(POST_CHART_W, 200, n, 0, 0), postgame::chart_pt(POST_CHART_W, 200, n, n - 1, 0));
        win.set_chart_line(line.into());
        win.set_chart_mid(format!("M {:.1} {:.1} L {:.1} {:.1}", a0.0, a0.1, a1.0, a1.1).into());
        win.set_chart_on(true);
        match p.hover {
            Some(i) if i < n => {
                win.set_hover_x(pts[i].0 as f32);
                win.set_hover_y(pts[i].1 as f32);
                win.set_readout(postgame::describe_eval(e, &p.sans, i).as_str().into());
            }
            _ => {
                win.set_hover_x(-100.0);
                win.set_readout("Point at the chart for the evaluation after each move (+ is good for White).".into());
            }
        }
    }
    win.set_kansas(p.kansas.as_str().into());
    win.set_kansas_h(if p.kansas.is_empty() { 0.0 } else { lines_h(&p.kansas, w) });
    let rows = ModelRc::new(VecModel::from(p.rows.iter().enumerate().map(|(i, r)| MomentItem { text: r.text.as_str().into(), sel: p.sel == Some(i) }).collect::<Vec<_>>()));
    let kept = crate::keep_rows(&win.get_moments(), rows);
    if kept != win.get_moments() {
        win.set_moments(kept);
    }
    win.set_practice_text(p.practice_text.as_str().into());
    match p.shown.as_ref().and_then(|s| s.suggest_button.clone()) {
        Some(t) => {
            win.set_suggest_text(t.as_str().into());
            win.set_suggest_enabled(true);
        }
        None => {
            win.set_suggest_text("Play suggested opponent".into());
            win.set_suggest_enabled(false);
        }
    }
    let sw = SUMMARY_W - 18.0;
    let (head, text) = match &p.facts {
        Some(f) => (kramnik::summary::head_text(f), kramnik::summary::readable_text(f)),
        None => ("The engine is still working on the summary\u{2026}".to_string(), String::new()),
    };
    win.set_summary_ready(p.facts.is_some());
    win.set_sum_head(head.as_str().into());
    win.set_sum_head_h(lines_h(&head, sw - 14.0));
    win.set_sum_text(text.as_str().into());
    win.set_sum_text_h(lines_h(&text, sw - 26.0));
    win.set_save_status(p.save_status.as_str().into());
    win.set_save_label(if p.ideas_run.is_some() { "Cancel explanations" } else { "Save annotated PGN and PDF" }.into());
    win.set_saved_folder(p.saved_dir.as_str().into());
    win.set_coach_text(p.coach.text.as_str().into());
    win.set_coach_text_h(lines_h(&p.coach.text, sw - 40.0));
    let sum_rows = crate::keep_rows(&win.get_sum_rows(), ModelRc::new(VecModel::from(text_rows(&text))));
    if sum_rows != win.get_sum_rows() {
        win.set_sum_rows(sum_rows);
    }
    let coach_rows = crate::keep_rows(&win.get_coach_rows(), ModelRc::new(VecModel::from(text_rows(&p.coach.text))));
    if coach_rows != win.get_coach_rows() {
        win.set_coach_rows(coach_rows);
    }
    win.set_coach_can_ask(p.facts.is_some() && p.coach.run.is_none());
    win.set_summary_on(p.tab_summary);
    if p.tab_summary {
        iq_ui::textzoom::set_logical_size(win.window(), SUMMARY_W, SUMMARY_H);
    } else {
        iq_ui::textzoom::set_logical_size(win.window(), POST_W, win.get_content_h());
    }
}

fn fill_rating(win: &RatingWindow, a: &App) {
    let Some(pr) = a.profile.as_ref() else { return };
    let pts = postgame::rating_points(pr);
    let (w, h) = (RATING_CHART_W, 200);
    let xy: Vec<(f64, f64)> = pts.iter().enumerate().map(|(i, v)| postgame::rating_chart_pt(&pts, w, h, i, *v)).collect();
    let line = if pts.len() >= 2 { xy.iter().enumerate().map(|(i, (x, y))| format!("{} {x:.1} {y:.1}", if i == 0 { "M" } else { "L" })).collect::<Vec<_>>().join(" ") } else { String::new() };
    win.set_head(html_text(&postgame::rating_header(pr)).as_str().into());
    win.set_chart_line(line.into());
    win.set_dots(ModelRc::new(VecModel::from(
        xy.iter().enumerate().map(|(i, (x, y))| ChartDot { x: *x as f32, y: *y as f32, hollow: postgame::rating_point_hollow(i, kramnik::rating::PROVISIONAL as usize) }).collect::<Vec<_>>(),
    )));
    let (lo, hi) = (*pts.iter().min().unwrap(), *pts.iter().max().unwrap());
    win.set_lo_text(lo.to_string().into());
    win.set_hi_text(hi.to_string().into());
    win.set_lo_y(postgame::rating_chart_pt(&pts, w, h, 0, lo).1 as f32);
    win.set_hi_y(postgame::rating_chart_pt(&pts, w, h, 0, hi).1 as f32);
    win.set_rows(ModelRc::new(VecModel::from(
        postgame::rating_rows(&pr.history).into_iter().map(|r| RatingRow { c0: r[0].as_str().into(), c1: r[1].as_str().into(), c2: r[2].as_str().into(), c3: r[3].as_str().into(), c4: r[4].as_str().into() }).collect::<Vec<_>>(),
    )));
}

macro_rules! act {
    ($main:expr, $st:expr, |$a:ident| $body:block) => {{
        {
            let mut $a = $st.borrow_mut();
            $body
        }
        if let Some(m) = $main.upgrade() {
            post(&m, &$st);
        }
    }};
}

pub(crate) fn size_keys<W: ComponentHandle + 'static>(own: &W, main: &MainWindow, st: &Rc<RefCell<App>>, at: crate::help::HelpWin) -> impl FnMut(SharedString, bool, bool) -> bool + 'static {
    let (o, m, s) = (own.as_weak(), main.as_weak(), st.clone());
    move |t, ctrl, alt| {
        let (Some(o), Some(m)) = (o.upgrade(), m.upgrade()) else { return false };
        if !ctrl && !alt && crate::help::window_f1(&s, at, t.as_str()) {
            post(&m, &s);
            return true;
        }
        let used = {
            let mut a = s.borrow_mut();
            let used = iq_ui::winmode::secondary_key(&mut a.text_zoom, m.window(), o.window(), t.as_str(), ctrl, alt);
            if used && !a.text_zoom.note.is_empty() {
                a.note = a.text_zoom.note.clone();
            }
            used
        };
        if used {
            post(&m, &s);
        }
        used
    }
}

pub(crate) fn follow_zoom(st: &Rc<RefCell<App>>, w: &slint::Window) {
    st.borrow_mut().text_zoom.follow(w);
}

fn make_academy(kind: usize, main: &MainWindow, st: &Rc<RefCell<App>>) -> AcademyWindow {
    let win = AcademyWindow::new().expect("academy window");
    win.on_size_key(size_keys(&win, main, st, crate::help::HelpWin::Academy(kind)));
    win.on_help_key(crate::help::key_cb(main, st));
    crate::help::academy_view::help_clicks(&win, crate::help::click_cb(main, st));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_board_pressed(move |c, r| {
        if (0..8).contains(&c) && (0..8).contains(&r) {
            act!(m, s, |a| { a.dlg_board(kind, (r * 8 + c) as usize); });
        }
    });
    let (m, s) = (main.as_weak(), st.clone());
    win.on_list_picked(move |i| act!(m, s, |a| { a.dlg_list(i as usize); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_prev(move || act!(m, s, |a| { a.dlg_prev(kind); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_show_solution(move || act!(m, s, |a| { a.dlg_show(kind); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_next(move || act!(m, s, |a| { a.dlg_next(kind); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_play(move || act!(m, s, |a| { a.dlg_play(kind); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_later(move || act!(m, s, |a| { a.dlg_later(); }));
    win
}

fn make_post(main: &MainWindow, st: &Rc<RefCell<App>>) -> PostGameWindow {
    let win = PostGameWindow::new().expect("post-game window");
    win.on_size_key(size_keys(&win, main, st, crate::help::HelpWin::Post));
    win.on_help_key(crate::help::key_cb(main, st));
    crate::help::post_view::help_clicks(&win, crate::help::click_cb(main, st));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_chart_hover(move |x| act!(m, s, |a| { a.post_hover(x); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_moment_picked(move |i| act!(m, s, |a| { a.post_moment(i as usize); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_chart_clicked(move |x| act!(m, s, |a| { a.post_chart_click(x); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_text_move(move |ply| act!(m, s, |a| { a.go_to(ply.max(0) as usize); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_practise(move || act!(m, s, |a| { a.post_practise(); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_suggest(move || act!(m, s, |a| { a.post_suggest(); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_close(move || act!(m, s, |a| { a.close_post(); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_show_summary(move || act!(m, s, |a| { a.post_tab(true); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_show_analysis(move || act!(m, s, |a| { a.post_tab(false); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_save_summary(move || act!(m, s, |a| { a.post_save_summary(); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_open_folder(move || act!(m, s, |a| { a.post_open_folder(); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_open_viewer(move || act!(m, s, |a| { a.open_viewer(); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.on_write_coach(move || act!(m, s, |a| { a.post_write_coach(); }));
    let (m, s) = (main.as_weak(), st.clone());
    win.window().on_close_requested(move || {
        if let Some(_main) = m.upgrade() {
            s.borrow_mut().close_post();
        }
        slint::CloseRequestResponse::HideWindow
    });
    win
}

pub fn sync_dialogs(main: &MainWindow, st: &Rc<RefCell<App>>) {
    let (show, hide, show_post, hide_post, show_rating) = {
        let mut a = st.borrow_mut();
        (std::mem::take(&mut a.dlg.show), std::mem::take(&mut a.dlg.hide), std::mem::take(&mut a.dlg.show_post), std::mem::take(&mut a.dlg.hide_post), std::mem::take(&mut a.dlg.show_rating))
    };
    AW.with(|w| {
        let mut w = w.borrow_mut();
        while w.len() < 4 {
            w.push(None);
        }
        for kind in 0..4 {
            let exists = {
                let a = st.borrow();
                match kind {
                    ACADEMY => a.dlg.academy.is_some(),
                    PUZZLES => a.dlg.puzzles.is_some(),
                    PRACTICE => a.dlg.practice.is_some(),
                    _ => a.dlg.tour.is_some(),
                }
            };
            if show[kind] && exists && w[kind].is_none() {
                w[kind] = Some(make_academy(kind, main, st));
            }
            if let Some(win) = &w[kind] {
                if exists {
                    fill_academy(win, &st.borrow(), kind);
                }
                if show[kind] && exists {
                    let _ = win.show();
                }
                if hide[kind] {
                    let _ = win.hide();
                }
                follow_zoom(st, win.window());
            }
        }
    });
    PW.with(|w| {
        let mut w = w.borrow_mut();
        if show_post && w.is_none() {
            *w = Some(make_post(main, st));
        }
        if let Some(win) = w.as_ref() {
            follow_zoom(st, win.window());
            fill_post(win, &st.borrow());
            if show_post {
                let _ = win.show();
            }
            if hide_post {
                let _ = win.hide();
            }
            follow_zoom(st, win.window());
        }
    });
    crate::viewer::sync_viewer(main, st);
    RW.with(|w| {
        let mut w = w.borrow_mut();
        if show_rating && w.is_none() {
            let win = RatingWindow::new().expect("rating window");
            win.on_size_key(size_keys(&win, main, st, crate::help::HelpWin::Rating));
            win.on_help_key(crate::help::key_cb(main, st));
            crate::help::rating_view::help_clicks(&win, crate::help::click_cb(main, st));
            let (m, s) = (main.as_weak(), st.clone());
            win.on_close(move || {
                if let Some(m) = m.upgrade() {
                    with_rating_window(|r| {
                        let _ = r.hide();
                    });
                    post(&m, &s);
                }
            });
            *w = Some(win);
        }
        if let Some(win) = w.as_ref() {
            fill_rating(win, &st.borrow());
            if show_rating {
                let _ = win.show();
            }
            follow_zoom(st, win.window());
        }
    });
}

fn shot_zoom() -> Option<f32> {
    std::env::var("KRAMNIK_SHOT_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()).filter(|z| iq_ui::textzoom::STEPS.contains(z))
}

fn shot_screen_cap(w: &slint::Window) -> (u32, u32) {
    let s = w.size();
    let cap = std::env::var("KRAMNIK_SHOT_SCREEN").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?))));
    let (pw, ph) = cap.map_or((s.width, s.height), |(mw, mh)| (s.width.min(mw), s.height.min(mh * 92 / 100)));
    if (pw, ph) != (s.width, s.height) {
        w.set_size(slint::PhysicalSize::new(pw, ph));
        w.dispatch_event(slint::platform::WindowEvent::Resized { size: slint::PhysicalSize::new(pw, ph).to_logical(w.scale_factor()) });
    }
    (pw, ph)
}

pub fn run_shot_window(path: &str, which: &str) -> i32 {
    let (w, h) = match which {
        "academy" => (1000, 640),
        "puzzles" | "tour" => (880, 560),
        "practice" => (820, 520),
        "postgame" => (560, 700),
        "postgame_summary" | "postgame_coach" | "postgame_coach_live" => (760, 900),
        "rating" => (640, 520),
        "viewer" => std::env::var("KRAMNIK_SHOT_SIZE")
            .ok()
            .and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))))
            .unwrap_or((1280, 720)),
        _ => {
            eprintln!("kramnik: unknown KRAMNIK_SHOT_WINDOW {which}");
            return 1;
        }
    };
    let sw = crate::shot::install(w, h);
    let dir = std::env::temp_dir().join(format!("kramnik_shot_{}", std::process::id()));
    let mut a = App::new();
    a.set_data_dir(&dir);
    a.configure_engines(EngineEnv::new(crate::play::find_root()));
    let (mut out_w, mut out_h) = (w, h);
    let keep: Box<dyn std::any::Any>;
    match which {
        "academy" | "puzzles" | "practice" | "tour" => {
            let kind = match which {
                "academy" => ACADEMY,
                "puzzles" => PUZZLES,
                "practice" => PRACTICE,
                _ => TOUR,
            };
            match kind {
                ACADEMY => {
                    a.open_academy();
                    if let Some(n) = std::env::var("KRAMNIK_SHOT_LESSON").ok().and_then(|n| n.parse::<usize>().ok()) {
                        a.dlg_list(n);
                    }
                }
                PUZZLES => a.open_puzzles(),
                PRACTICE => {
                    let ex = Exercise::new("6k1/8/8/8/8/8/5PPP/4r1K1 w - - 0 1", "White is in check on the back rank. Find a way out.", vec!["g1g2".into()], "The king takes its own pawn.");
                    a.open_practice(vec![ex.clone(), ex]);
                }
                _ => a.open_tour(),
            }
            if let Ok(u) = std::env::var("KRAMNIK_SHOT_PLAY") {
                for t in u.split_whitespace() {
                    if t.len() >= 4 {
                        let orient = match kind {
                            ACADEMY => a.dlg.academy.as_ref().map(|x| x.view.orient),
                            PUZZLES => a.dlg.puzzles.as_ref().map(|x| x.view.orient),
                            PRACTICE => a.dlg.practice.as_ref().map(|x| x.view.orient),
                            _ => a.dlg.tour.as_ref().map(|x| x.view.orient),
                        }
                        .unwrap_or(Color::W);
                        for sq in [academy::square_of(&t[0..2]), academy::square_of(&t[2..4])] {
                            a.dlg_board(kind, if orient == Color::W { sq } else { 63 - sq });
                        }
                    }
                }
            }
            let win = AcademyWindow::new().expect("window");
            fill_academy(&win, &a, kind);
            win.window().set_size(slint::PhysicalSize::new(w, h));
            win.show().expect("show");
            keep = Box::new(win);
        }
        "postgame" | "postgame_summary" | "postgame_coach" | "postgame_coach_live" | "viewer" => {
            let moves = std::env::var("KRAMNIK_SHOT_MOVES").unwrap_or_else(|_| "e2e4 e7e5 d1d2 g8f6 d2d3 f8c5".into());
            for t in moves.split_whitespace() {
                if !a.play_token(t) {
                    eprintln!("kramnik: cannot play {t}");
                    return 1;
                }
            }
            a.game.mode = Mode::Ai;
            a.game.human = Color::W;
            if let Some(p) = a.people.iter().position(|p| p.name == "Daniel Park") {
                a.opp = p;
            }
            a.game.over = Some(kramnik::Over::Resign { winner: Color::B });
            a.start_postgame();
            let end = std::time::Instant::now() + std::time::Duration::from_secs(150);
            let summary = which != "postgame";
            let viewer = which == "viewer";
            while a.dlg.post.as_ref().is_some_and(|p| if summary { p.facts.is_none() } else { p.moments.is_none() }) && std::time::Instant::now() < end {
                a.pump();
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            if which == "postgame_coach_live" {
                a.dlg.llm = Some(iq_llm::Config::load());
                a.post_write_coach();
                let end = std::time::Instant::now() + std::time::Duration::from_secs(1200);
                while a.dlg.post.as_ref().is_some_and(|p| p.coach.run.is_some()) && std::time::Instant::now() < end {
                    a.pump();
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            }
            if which == "postgame_coach" {
                let Some(p) = a.dlg.post.as_ref() else { return 1 };
                let Some(f) = p.facts.as_ref() else {
                    eprintln!("kramnik: the engine summary did not come");
                    return 1;
                };
                let built = kramnik::coach_notes::build_request(f, &App::coach_context(p));
                let canned = |kind: &str, san: &str| -> String {
                    match kind {
                        "hanging" => format!("{san} left a piece hanging: nothing protected it and a cheaper enemy piece could take it. A piece that is attacked and undefended is lost, so look at the protection of every piece before you move."),
                        "threat" => format!("{san} allowed a strong reply. Before each move ask what the opponent wants to do next, and the threat will not surprise you."),
                        "blocked" => format!("{san} blocks a bishop that is still on its first rank. A piece that cannot move does nothing for you, so keep the lines of your own pieces open."),
                        "undeveloped" => format!("{san} moved a strong piece early while the knights and bishops are undeveloped. Bring the minor pieces out first and the queen later."),
                        "pawn-break" => format!("The better move prepares a pawn break that strikes at the centre. A pawn break opens the position for your pieces."),
                        "king" => format!("{san} leaves the king exposed on an open file. Keep the shelter of pawns in front of the king while the queens are on."),
                        "self-capture" => format!("{san} takes its own piece, a rule of this variant. It opens a line for another piece or gives the king room, so ask what the capture opens."),
                        _ => format!("{san} wins material in the engine's line. Check every capture before you play."),
                    }
                };
                let mut notes: Vec<serde_json::Value> = built
                    .moments
                    .iter()
                    .enumerate()
                    .map(|(i, mi)| {
                        let m = &f.moves[mi.ply - 1];
                        let kind = m.explain.first().map_or("", |x| x.kind.as_str());
                        let r = if i == 0 { "made_up_book".to_string() } else { mi.allowed[0].clone() };
                        serde_json::json!({"ply": mi.ply, "text": canned(kind, &m.san), "ref": r})
                    })
                    .collect();
                notes.push(serde_json::json!({"ply": 9999, "text": "A note for a move that is not a key moment.", "ref": "check_captures"}));
                if let Some(first) = built.moments.first() {
                    notes.insert(0, serde_json::json!({"ply": first.ply, "text": "The engine rates this move clearly below its best move.", "ref": first.allowed[0]}));
                }
                let refs: Vec<String> = built.game_ids.iter().take(2).cloned().chain(["not_a_real_id".to_string()]).collect();
                let answer = serde_json::json!({"notes": notes, "summary": {"text": "This game turned on a few moments. Pieces were left without protection, the minor pieces stayed at home while a stronger piece went out early, and a self-capture was used to open a line. Before every move, look at what is attacked and what is defended, and get the knights and bishops out first. Practise that habit and the same mistakes will stop costing you the game.", "refs": refs}});
                let url = crate::fake_llm::serve(answer.to_string());
                a.dlg.llm = Some(iq_llm::Config { base_url: url, ..iq_llm::Config::default() });
                a.post_write_coach();
                let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
                while a.dlg.post.as_ref().is_some_and(|p| p.coach.run.is_some()) && std::time::Instant::now() < end {
                    a.pump();
                    std::thread::sleep(std::time::Duration::from_millis(30));
                }
            }
            if summary {
                a.post_tab(true);
                if std::env::var("KRAMNIK_SHOT_SAVE").is_ok() {
                    a.post_save_summary();
                }
            }
            if viewer {
                a.open_viewer();
                let v = std::env::var("KRAMNIK_SHOT_VIEW").unwrap_or_default();
                if let Some(s) = a.dlg.viewer.as_mut() {
                    let n: Vec<usize> = v.trim_start_matches("var:").split(':').filter_map(|x| x.parse().ok()).collect();
                    s.cur = match (v.starts_with("var:"), n.as_slice()) {
                        (true, [p, k]) => kramnik::viewer::Cursor::Var(*p, *k),
                        (false, [p]) => kramnik::viewer::Cursor::Main(*p),
                        _ => s.cur,
                    };
                    if !s.v.valid(s.cur) {
                        eprintln!("kramnik: KRAMNIK_SHOT_VIEW {v} is not a place in this game");
                        return 1;
                    }
                    for u in std::env::var("KRAMNIK_SHOT_OWN").unwrap_or_default().split_whitespace() {
                        match s.v.play(s.cur, u) {
                            Some(c) => s.cur = c,
                            None => {
                                eprintln!("kramnik: KRAMNIK_SHOT_OWN {u} is not legal there");
                                return 1;
                            }
                        }
                    }
                    if let Ok(q) = std::env::var("KRAMNIK_SHOT_SEL") {
                        s.sel = Some(academy::square_of(&q));
                    }
                }
                let win = crate::GameViewerWindow::new().expect("window");
                crate::viewer::fill_viewer(&win, &a);
                win.window().set_size(slint::PhysicalSize::new(out_w, out_h));
                win.show().expect("show");
                win.window().set_size(slint::PhysicalSize::new(out_w, out_h));
                let res = crate::shot::render_png(&sw, out_w, out_h, path);
                a.close_down();
                return match res {
                    Ok(()) => {
                        println!("kramnik: wrote {path} ({out_w}x{out_h})");
                        0
                    }
                    Err(e) => {
                        eprintln!("kramnik: {e}");
                        1
                    }
                };
            }
            let win = PostGameWindow::new().expect("window");
            fill_post(&win, &a);
            out_h = if summary { SUMMARY_H as u32 } else { win.get_content_h().ceil() as u32 };
            sw.set_size(slint::PhysicalSize::new(out_w, out_h));
            win.show().expect("show");
            win.window().set_size(slint::PhysicalSize::new(out_w, out_h));
            if let Some(z) = shot_zoom() {
                a.text_zoom.zoom = z;
                a.text_zoom.follow(win.window());
                fill_post(&win, &a);
                (out_w, out_h) = shot_screen_cap(win.window());
            }
            keep = Box::new(win);
        }
        _ => {
            let mut pr = Profile::new("Player", 1500, Some(dir.join("profile.json")));
            pr.record_at("Daniel Park", 1500, 1.0, "w", 40, "", 1_700_049_600);
            pr.record_at("Grace Liu", 1700, 0.0, "b", 30, "", 1_700_308_800);
            pr.record_at("Arjun Sandhu", 1300, 1.0, "w", 52, "", 1_700_568_000);
            a.profile = Some(pr);
            let win = RatingWindow::new().expect("window");
            fill_rating(&win, &a);
            win.window().set_size(slint::PhysicalSize::new(w, h));
            win.show().expect("show");
            if let Some(z) = shot_zoom() {
                a.text_zoom.zoom = z;
                a.text_zoom.follow(win.window());
                (out_w, out_h) = shot_screen_cap(win.window());
            }
            keep = Box::new(win);
        }
    }
    let res = crate::shot::render_png(&sw, out_w, out_h, path);
    a.close_down();
    drop(keep);
    match res {
        Ok(()) => {
            println!("kramnik: wrote {path} ({out_w}x{out_h})");
            0
        }
        Err(e) => {
            eprintln!("kramnik: {e}");
            1
        }
    }
}

fn who(cfg: &iq_llm::Config) -> String {
    match cfg.current_backend() {
        iq_llm::Backend::Local => format!("local language model ({})", cfg.base_url),
        iq_llm::Backend::Online => "online model".into(),
        iq_llm::Backend::None => "no language model".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_analysis_setting_makes_a_new_queue() {
        let mut d = Dialogs::default();
        let online = iq_llm::Config { backend: iq_llm::Backend::Online, ..iq_llm::Config::default() };
        let local = iq_llm::Config { backend: iq_llm::Backend::Local, ..iq_llm::Config::default() };
        d.queue_for(&online);
        assert_eq!(d.queue_cfg.as_ref().map(|c| c.backend), Some(iq_llm::Backend::Online));
        d.queue_for(&local);
        assert_eq!(d.queue_cfg.as_ref().map(|c| c.backend), Some(iq_llm::Backend::Local), "the setting is read again at each request");
        d.queue_for(&online);
        assert_eq!(d.queue_cfg.as_ref().map(|c| c.backend), Some(iq_llm::Backend::Online));
    }
}
