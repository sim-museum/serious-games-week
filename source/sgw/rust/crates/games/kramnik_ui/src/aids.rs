// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};

use kramnik::coach::{self, Prober};
use kramnik::insight::{self, Arrow, Features, Idea, Row, Zones};
use kramnik::kansas::{self, RuleSwitch};
use kramnik::openings;
use kramnik::{Board, Color, Mode, Move, MoveKind, apply_move, in_check, san_of, uci_of};
use kramnik::rules::ep_after;
use slint::{Color as SColor, ModelRc, SharedString, VecModel};

use crate::analysis_engine::{AnaMsg, AnalysisEngine, Nodes};
use crate::play::{Confirm, Msg};
use crate::{AnaState, App, ArrowShape, BookRow, CandRow, DotPt, IdeaRow, ImbRow, wrap_lines};

pub const TICKS: [(&str, &str); 8] = [
    ("moves", "Suggested moves"),
    ("book", "Opening book"),
    ("bookboard", "Book on board"),
    ("eval", "Evaluation"),
    ("threat", "Threat"),
    ("advice", "General advice"),
    ("rows", "Imbalances"),
    ("heat", "Control map"),
];

pub const OVERLAYS: [(&str, &str); 5] = [
    ("Off", ""),
    ("Danger zones", "danger"),
    ("Safe zones", "safe"),
    ("Danger and safe zones", "both"),
    ("Coverage (yours green, theirs red, both amber)", "coverage"),
];

pub const BOOK_PREVIEW_PAD: &str = "The moves the grandmasters played most here. (Tick Book on board to see the book's moves and lines on the board.)";
pub const BOOK_PREVIEW: &str = "Point at a move in the table to see the line the grandmasters usually played. Click a move to play it. (Tick Book on board to see the book's moves and lines on the board as well.)";
pub const MOVES_TEXT: &str = "Suggested moves (dots on the board: blue best, then green → purple as a move gives more away; point at a row for its line, click to play)";
pub const MOVES_NOT_YOURS: &str = "Suggested moves: for your own moves only, not the computer's.";
pub const NO_ANALYSIS: &str = "No analysis during a rated game.";
pub const NO_ENGINE: &str = if cfg!(windows) {
    "Engine analysis is not available in the Windows version yet; the imbalances and ideas below still apply."
} else {
    "The analysis engine is not built (engine/build_engine.sh); the imbalances and ideas below still apply."
};

pub fn tick_index(key: &str) -> Option<usize> {
    TICKS.iter().position(|t| t.0 == key)
}

#[derive(Clone, Debug)]
pub struct Line {
    pub m: Move,
    pub san: String,
    pub cp: i32,
    pub mate: Option<i32>,
    pub seq: Vec<(Move, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel {
    Row(usize),
    Idea(usize),
}

type PosKey = (Board, Color, Option<u8>);

pub type BookEntry = (usize, String, i64, f64, Vec<(Move, String)>);

pub struct Aids {
    pub on: [bool; 8],
    pub visible: bool,
    pub coach: bool,
    pub overlay: String,
    pub cues: Vec<String>,
    pub pawn_hints: bool,
    pub mentor_board: bool,
    pub mentor_comment: bool,
    pub cue_other: bool,
    pub blunder_alert: bool,
    pub threshold: i32,
    pub nodes: Nodes,
    pub engine: Option<AnalysisEngine>,
    pub engine_missing: bool,
    pub pos: Option<(PosKey, usize)>,
    pub fs: Option<Features>,
    pub rows: Vec<Row>,
    pub ideas: Vec<Idea>,
    pub lines: Vec<Line>,
    pub threat_move: Option<Move>,
    pub threat_text: (String, String, bool),
    pub evals: BTreeMap<usize, (String, i32)>,
    pub selected: Option<Sel>,
    pub hover_line: Option<usize>,
    pub hover_book: Option<usize>,
    pub allowed: bool,
    pub for_human: bool,
    pub book_rows: Vec<BookEntry>,
    pub prober: Option<Prober>,
    pub rs: Arc<Mutex<Option<RuleSwitch>>>,
    pub coach_word: Option<(String, String)>,
    pub coach_answers: u32,
    pub alert_move: Option<Move>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AidChoices {
    pub on: [bool; 8],
    pub coach: bool,
    pub overlay: String,
    pub cues: Vec<String>,
    pub pawn_hints: bool,
    pub mentor_board: bool,
    pub mentor_comment: bool,
    pub cue_other: bool,
    pub blunder_alert: bool,
}

impl AidChoices {
    pub fn multiplayer() -> AidChoices {
        let mut c = AidChoices::default();
        if let Some(i) = tick_index("book") {
            c.on[i] = true;
        }
        c
    }
}

impl Default for Aids {
    fn default() -> Aids {
        Aids::new()
    }
}

impl Aids {
    pub fn new() -> Aids {
        Aids {
            on: [false, true, false, false, false, true, false, false],
            visible: true,
            coach: true,
            overlay: String::new(),
            cues: vec![],
            pawn_hints: false,
            mentor_board: false,
            mentor_comment: true,
            cue_other: false,
            blunder_alert: false,
            threshold: coach::THRESHOLD,
            nodes: Nodes::default(),
            engine: None,
            engine_missing: false,
            pos: None,
            fs: None,
            rows: vec![],
            ideas: vec![],
            lines: vec![],
            threat_move: None,
            threat_text: (String::new(), String::new(), false),
            evals: BTreeMap::new(),
            selected: None,
            hover_line: None,
            hover_book: None,
            allowed: true,
            for_human: true,
            book_rows: vec![],
            prober: None,
            rs: Arc::new(Mutex::new(None)),
            coach_word: None,
            coach_answers: 0,
            alert_move: None,
        }
    }

    pub fn choices(&self) -> AidChoices {
        AidChoices {
            on: self.on,
            coach: self.coach,
            overlay: self.overlay.clone(),
            cues: self.cues.clone(),
            pawn_hints: self.pawn_hints,
            mentor_board: self.mentor_board,
            mentor_comment: self.mentor_comment,
            cue_other: self.cue_other,
            blunder_alert: self.blunder_alert,
        }
    }

    pub fn set_choices(&mut self, c: &AidChoices) {
        self.on = c.on;
        self.coach = c.coach;
        self.overlay = c.overlay.clone();
        self.cues = c.cues.clone();
        self.pawn_hints = c.pawn_hints;
        self.mentor_board = c.mentor_board;
        self.mentor_comment = c.mentor_comment;
        self.cue_other = c.cue_other;
        self.blunder_alert = c.blunder_alert;
    }

    pub fn on(&self, key: &str) -> bool {
        tick_index(key).is_some_and(|i| self.on[i])
    }
    pub fn asked(&self) -> bool {
        self.on.iter().any(|b| *b)
    }
    pub fn needs_engine(&self) -> bool {
        self.on("moves") || self.on("eval") || self.on("threat")
    }
    pub fn moves_on(&self) -> bool {
        self.on("moves") && self.for_human
    }
    pub fn stop(&mut self) {
        if let Some(mut e) = self.engine.take() {
            e.close();
        }
    }
    pub fn close_all(&mut self) {
        self.stop();
        if let Some(mut p) = self.prober.take() {
            p.close();
        }
        if let Some(mut rs) = self.rs.lock().unwrap().take() {
            rs.close();
        }
    }
}

fn squash(cp: i32) -> f64 {
    (cp as f64 / 500.0).tanh()
}

pub fn loss_rgb(loss: i32, rank: usize) -> (u8, u8, u8) {
    if rank == 1 || loss <= 5 {
        return (0x2f, 0x7d, 0xe1);
    }
    for (lim, c) in [(30, (0x2e, 0xcc, 0x40)), (80, (0xa8, 0xc8, 0x00)), (150, (0xf0, 0xa0, 0x00)), (300, (0xef, 0x5a, 0x1f))] {
        if loss <= lim {
            return c;
        }
    }
    (0xb0, 0x33, 0x9a)
}

pub fn opening_rgb(rank: usize) -> (u8, u8, u8) {
    match rank.clamp(1, 3) {
        1 => (0x3f, 0xbf, 0x4f),
        2 => (0xef, 0x8a, 0x1c),
        _ => (0xa6, 0x4f, 0xc4),
    }
}

fn scol(c: (u8, u8, u8), a: u8) -> SColor {
    SColor::from_argb_u8(a, c.0, c.1, c.2)
}

fn zone_no(kind: &str) -> i32 {
    match kind {
        "danger" => 1,
        "safe" => 2,
        "own" => 3,
        "opp" => 4,
        _ => 5,
    }
}

fn side_name(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

fn legal_match(g: &kramnik::Game, m: &Move) -> Option<Move> {
    g.legal().into_iter().find(|x| x.frm == m.frm && x.to == m.to && x.promo == m.promo)
}

pub const MENTOR_ZONE: i32 = 9;

#[derive(Default)]
pub struct Decor {
    pub heat: HashMap<usize, f32>,
    pub zones: HashMap<usize, i32>,
    pub cands: Vec<(usize, usize, i32, usize)>,
    pub book: HashMap<usize, usize>,
    pub book_to: HashMap<usize, usize>,
    pub faded: HashSet<usize>,
    pub arrows: Vec<ArrowSpec>,
}

pub struct ArrowSpec {
    pub from: usize,
    pub to: usize,
    pub rgba: (u8, u8, u8, u8),
    pub fat: bool,
    pub label: String,
}

pub const WALK_PLAYED: (u8, u8, u8, u8) = (40, 100, 230, 215);
pub const WALK_ENGINE: (u8, u8, u8, u8) = (30, 170, 70, 215);

fn arrow_rgba(kind: &str) -> (u8, u8, u8, u8) {
    match kind {
        "defend" => (40, 160, 70, 200),
        "check" => (170, 70, 200, 210),
        _ => (215, 40, 40, 200),
    }
}

pub fn arrow_shape(a: (f32, f32), b: (f32, f32), rgba: (u8, u8, u8, u8), fat: bool, label: &str) -> ArrowShape {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = (dx * dx + dy * dy).sqrt().max(1e-6);
    let (ux, uy) = (dx / n, dy / n);
    let head = if fat { 0.34 } else { 0.28 };
    let tip = (b.0 - ux * 0.16, b.1 - uy * 0.16);
    let base = (tip.0 - ux * head, tip.1 - uy * head);
    let w = head * 0.62;
    let (p1, p2) = ((base.0 - uy * w, base.1 + ux * w), (base.0 + uy * w, base.1 - ux * w));
    ArrowShape {
        line: format!("M {} {} L {} {}", a.0 + ux * 0.2, a.1 + uy * 0.2, base.0, base.1).into(),
        head: format!("M {} {} L {} {} L {} {} Z", tip.0, tip.1, p1.0, p1.1, p2.0, p2.1).into(),
        color: SColor::from_argb_u8(rgba.3, rgba.0, rgba.1, rgba.2),
        fat,
        label: label.into(),
        lx: a.0 + dx * 0.5,
        ly: a.1 + dy * 0.5,
    }
}

impl App {
    pub fn coach_on(&self) -> bool {
        ((matches!(self.game.mode, Mode::Ai | Mode::Human) && self.net.is_none()) || self.own_screen_aids()) && !self.advice_off()
    }

    pub fn own_screen_aids(&self) -> bool {
        self.net.is_some() && self.game.mode == Mode::Net
    }

    pub fn shared_screen(&self) -> bool {
        self.net.is_none() && self.game.mode == Mode::Human && (self.together.mouse_colour.is_some() || self.together.drivers.len() >= 2 || self.two_players)
    }

    pub fn multiplayer_aids_off(&mut self) {
        if self.aids_kept.is_none() {
            self.aids_kept = Some(self.aids.choices());
        }
        self.aids.set_choices(&AidChoices::multiplayer());
        if self.targets_kept.is_none() {
            self.targets_kept = Some(self.show_targets);
        }
        self.show_targets = false;
        self.aids.stop();
        self.aids.pos = None;
        self.aids.coach_word = None;
        self.aids.alert_move = None;
        self.aids.hover_line = None;
        self.aids_seen = self.my_aid_names();
    }

    pub fn multiplayer_aids_back(&mut self) {
        self.aids_rule_off = false;
        self.aids_rule_kept = None;
        self.aids_rule_known = false;
        self.aid_board.set_host_off(false);
        if let Some(c) = self.aids_kept.take() {
            self.aids.set_choices(&c);
            self.aids.pos = None;
        }
        if let Some(t) = self.targets_kept.take() {
            self.show_targets = t;
        }
    }

    pub fn kept_aid_choices(&self) -> AidChoices {
        self.aids_kept.clone().unwrap_or_else(|| self.aids.choices())
    }

    pub fn my_aid_names(&self) -> Vec<String> {
        let a = &self.aids;
        let mut v: Vec<String> = vec![];
        if self.advice_off() {
            return v;
        }
        if a.visible {
            for (k, label) in TICKS {
                if a.on(k) && (k != "bookboard" || a.on("book")) {
                    v.push(label.to_lowercase());
                }
            }
        }
        if a.coach {
            v.push("coach".into());
        }
        if !a.overlay.is_empty() {
            v.push("board zones".into());
        }
        if !a.cues.is_empty() {
            v.push("move hints".into());
        }
        if a.pawn_hints {
            v.push("pawn hints".into());
        }
        if a.mentor_board || !self.mentor_html(self.game.history.len()).is_empty() {
            v.push("Mentor".into());
        }
        v
    }

    pub fn aids_line(&self) -> String {
        let list = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.join(", ") };
        if self.own_screen_aids() && self.net.as_ref().is_some_and(|n| n.connected) {
            return format!("Your aids (only you see them): {}", list(&self.my_aid_names()));
        }
        if self.shared_screen() {
            return format!("Aids on, seen by both players (one screen): {}", list(&self.my_aid_names()));
        }
        String::new()
    }

    pub fn watch_aids(&mut self) {
        let now = self.my_aid_names();
        if self.shared_screen() {
            let new: Vec<&String> = now.iter().filter(|n| !self.aids_seen.contains(n)).collect();
            if !new.is_empty() {
                let names = new.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ");
                self.note = format!("You share one screen: both players see the {names}. Each player gets aids of their own on a monitor of their own.");
            }
        }
        self.aids_seen = now;
    }

    pub fn aids_line_clicked(&mut self) {
        self.aids.visible = true;
        self.note = if self.shared_screen() {
            "Tick aids under Analysis, on the right. You share one screen, so both players see them.".into()
        } else {
            "Tick aids under Analysis, on the right. They show on your screen only, and nobody is told during the game; after it, View > Aids used lists who had which on.".into()
        };
    }

    fn live(&self) -> bool {
        self.review.is_none()
    }

    fn view_ply(&self) -> usize {
        self.review.unwrap_or(self.game.history.len())
    }

    fn view_board(&self) -> Board {
        if self.live() { self.game.board } else { *self.game.board_at(self.view_ply()) }
    }

    fn view_turn(&self) -> Color {
        if self.live() {
            self.game.turn
        } else if self.view_ply() % 2 == 0 {
            Color::W
        } else {
            Color::B
        }
    }

    fn view_ep(&self) -> Option<u8> {
        if self.live() { self.game.ep } else { None }
    }

    pub fn set_aid(&mut self, key: &str, on: bool) {
        let Some(i) = tick_index(key) else { return };
        if (!self.aids.allowed || self.aids_ruled_off()) && on {
            return;
        }
        self.aids.on[i] = on;
        if self.aids.needs_engine() {
            self.aids.pos = None;
        } else {
            self.aids.stop();
        }
        if key == "moves" || key == "threat" {
            self.aids.hover_line = None;
        }
        self.ana_update();
        self.fill_ideas();
    }

    pub fn aid(&self, key: &str) -> bool {
        self.aids.on(key)
    }

    pub fn ana_update(&mut self) {
        let asked = self.aids.asked() && self.aids.visible;
        if !asked {
            self.aids.stop();
            self.aids.pos = None;
            return;
        }
        let g = &self.game;
        let allowed = !self.advice_off() && ((g.mode != Mode::Net && self.net.is_none()) || self.own_screen_aids());
        let (ply, board, turn, ep) = (self.view_ply(), self.view_board(), self.view_turn(), self.view_ep());
        let for_human = g.mode == Mode::Human || (matches!(g.mode, Mode::Ai | Mode::Net) && turn == g.human);
        if for_human != self.aids.for_human {
            self.aids.for_human = for_human;
            self.aids.hover_line = None;
            self.fill_ideas();
        }
        self.aids.allowed = allowed;
        if !allowed {
            self.aids.pos = None;
            self.aids.stop();
            return;
        }
        let key = (board, turn, ep);
        if self.aids.pos.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        self.aids.pos = Some((key, ply));
        self.aids.lines.clear();
        self.aids.threat_move = None;
        self.aids.selected = None;
        self.aids.hover_line = None;
        let fs = insight::features(&board, turn);
        self.aids.rows = insight::rows(&fs);
        self.aids.fs = Some(fs);
        self.fill_ideas();
        self.aids.threat_text = if self.aids.needs_engine() { (String::new(), "Looking for their threat…".into(), false) } else { Default::default() };
        let n = self.game.history.len();
        let fens: Vec<String> = (0..=n).map(|k| insight::fen(self.game.board_at(k), if k % 2 == 0 { Color::W } else { Color::B }, None)).collect();
        self.aids.evals.retain(|k, (f, _)| fens.get(*k).is_some_and(|x| x == f));
        let missing: Vec<(usize, String, bool)> = (0..=n).filter(|k| !self.aids.evals.contains_key(k) && *k != ply).map(|k| (k, fens[k].clone(), k % 2 == 0)).collect();
        let tail = missing.len().saturating_sub(60);
        let missing = missing[tail..].to_vec();
        self.aids.engine_missing = false;
        if !self.aids.needs_engine() {
            return;
        }
        if self.aids.engine.as_ref().is_some_and(|e| !e.alive()) {
            self.aids.stop();
        }
        if self.aids.engine.is_none() {
            match AnalysisEngine::new(&self.env, self.tx.clone(), self.wake.clone(), self.aids.nodes) {
                Ok(e) => self.aids.engine = Some(e),
                Err(_) => {
                    self.aids.engine_missing = true;
                    self.aids.threat_text = Default::default();
                    return;
                }
            }
        }
        let fen = insight::fen(&board, turn, ep);
        let threat_fen = insight::fen(&board, turn.opp(), None);
        if let Some(e) = &self.aids.engine {
            e.analyse(&fen, &threat_fen, missing);
        }
    }

    fn fill_ideas(&mut self) {
        let Some(((board, turn, _ep), _ply)) = self.aids.pos.clone() else { return };
        let Some(fs) = self.aids.fs.clone() else { return };
        let _ = turn;
        let best = if self.aids.moves_on() { self.aids.lines.first().map(|l| l.m) } else { None };
        let threat = if self.aids.on("threat") { self.aids.threat_move } else { None };
        self.aids.ideas = insight::ideas(&board, &fs, best.as_ref(), threat.as_ref());
        if let Some(Sel::Idea(i)) = self.aids.selected {
            if i >= self.aids.ideas.len() {
                self.aids.selected = None;
            }
        }
    }

    pub fn on_ana(&mut self, msg: AnaMsg) {
        let Some(tok_now) = self.aids.engine.as_ref().map(|e| e.token()) else { return };
        let Some(((b, turn, ep), ply)) = self.aids.pos.clone() else { return };
        match msg {
            AnaMsg::Lines { tok, res, .. } => {
                if tok != tok_now {
                    return;
                }
                let mut out: Vec<Line> = vec![];
                for (pv, cp, mate) in res {
                    let (mut bb, mut tt, mut ee) = (b, turn, ep);
                    let mut seq: Vec<(Move, String)> = vec![];
                    for u in pv.iter().take(8) {
                        let Some(m) = insight::move_of(&bb, tt, ee, u) else { break };
                        seq.push((m, san_of(&bb, &m, ee)));
                        bb = apply_move(&bb, &m);
                        ee = ep_after(&m);
                        tt = tt.opp();
                    }
                    if seq.is_empty() {
                        continue;
                    }
                    out.push(Line { m: seq[0].0, san: seq[0].1.clone(), cp, mate, seq });
                }
                if out.is_empty() {
                    return;
                }
                let best = out[0].cp;
                let fen = insight::fen(&b, turn, ep);
                self.aids.evals.insert(ply, (fen, if turn == Color::W { best } else { -best }));
                self.aids.lines = out;
                self.fill_ideas();
            }
            AnaMsg::Threat { tok, uci, cp } => {
                if tok != tok_now {
                    return;
                }
                let m = uci.as_deref().and_then(|u| insight::move_of(&b, turn.opp(), None, u));
                let (mut gain, mut real) = (0, false);
                let mut what = String::new();
                if let Some(m) = &m {
                    let them = turn.opp();
                    let won = if m.kind != MoveKind::SelfCap { coach::move_outcome(&b, them, None, m) } else { 0 };
                    let check = in_check(&apply_move(&b, m), turn);
                    let mate = cp >= 9000;
                    real = won >= 1 || check || mate;
                    gain = if won >= 1 { won * 100 } else { cp };
                    what = if mate {
                        "mate".into()
                    } else if check {
                        "check".into()
                    } else {
                        format!("winning about {} pawn{}", gain / 100, if gain / 100 == 1 { "" } else { "s" })
                    };
                }
                self.aids.threat_move = if real { m } else { None };
                self.aids.threat_text = if real {
                    let them = if turn == Color::B { "White" } else { "Black" };
                    ("Threat:".into(), format!("if it were {them}'s move: {} ({what})", san_of(&b, &m.unwrap(), None)), true)
                } else {
                    ("Threat:".into(), "nothing serious; a free move would not win them anything.".into(), false)
                };
                self.fill_ideas();
            }
            AnaMsg::Graph { ply: p, fen, cp } => {
                let n = self.game.history.len();
                if p <= n && insight::fen(self.game.board_at(p), if p % 2 == 0 { Color::W } else { Color::B }, None) == fen {
                    self.aids.evals.insert(p, (fen, cp));
                }
            }
        }
    }

    pub fn ana_title(&self) -> (String, String, String, bool) {
        if !self.aids.allowed && self.aids_ruled_off() {
            return (crate::table_aids::RULED_OFF.into(), String::new(), String::new(), true);
        }
        if !self.aids.allowed {
            return (NO_ANALYSIS.into(), String::new(), String::new(), true);
        }
        let Some(((_b, turn, _ep), _ply)) = self.aids.pos.as_ref() else { return (String::new(), String::new(), String::new(), false) };
        if self.aids.engine_missing {
            return (NO_ENGINE.into(), String::new(), String::new(), false);
        }
        let side = side_name(*turn);
        let t = if self.aids.on("advice") && self.aids.for_human { self.aids.ideas.first().map(|i| i.title.clone()).unwrap_or_default() } else { String::new() };
        let mut ev = String::new();
        if let (Some(l), true) = (self.aids.lines.first(), self.aids.on("eval")) {
            ev = if let Some(mate) = l.mate {
                format!("{} mates in {}", if mate > 0 { side } else if *turn == Color::W { "Black" } else { "White" }, mate.abs())
            } else {
                let s = l.cp as f64 / 100.0;
                if s.abs() < 0.4 {
                    "about level".into()
                } else if s > 0.0 {
                    format!("{side} is better ({s:+.1})")
                } else {
                    format!("{side} is worse ({s:+.1})")
                }
            };
        }
        if let (Some(l), true) = (self.aids.lines.first(), self.aids.moves_on()) {
            if !ev.is_empty() {
                ev.push_str(" · ");
            }
            ev.push_str(&format!("best: {}", l.san));
        }
        (format!("{side} to move."), t, ev, false)
    }

    fn book_ply(&self) -> usize {
        self.view_ply()
    }

    pub fn book_entries(&self) -> Vec<BookEntry> {
        if self.advice_off() {
            return vec![];
        }
        let ply = self.book_ply();
        let stats = self.game.book_stats(Some(ply));
        if stats.is_empty() {
            return vec![];
        }
        let g = &self.game;
        let board = self.view_board();
        let turn = self.view_turn();
        let ep = self.view_ep();
        let key = g.history[..ply.min(g.history.len())].iter().map(|h| kramnik::ai::strip_checks(&h.san)).collect::<Vec<_>>().join(" ");
        openings::ranked(&stats)
            .into_iter()
            .take(12)
            .map(|(rank, san, n, pct)| {
                let ln = openings::line(&board, turn, ep, &key, &san, 5);
                (rank, san, n, pct, ln)
            })
            .collect()
    }

    pub fn book_head(&self) -> (String, bool) {
        let ply = self.book_ply();
        if self.advice_off() {
            return ("No advice during a rated game.".into(), true);
        }
        let stats = self.game.book_stats(Some(ply));
        if !stats.is_empty() {
            let total: i64 = stats.iter().map(|s| s.1).sum();
            (format!("Grandmasters here ({total} game{}), most played first:", if total != 1 { "s" } else { "" }), false)
        } else if ply > 0 {
            ("Out of the grandmaster book.".into(), true)
        } else {
            (String::new(), false)
        }
    }

    pub fn book_preview_text(&self, entries: &[BookEntry]) -> String {
        match self.aids.hover_book.and_then(|i| entries.get(i)) {
            Some((_rank, san, n, pct, ln)) => format!(
                "{san} — played in {n} game{} ({pct:.1}%)\nUsual line: {}",
                if *n != 1 { "s" } else { "" },
                openings::line_text(ln, self.book_ply())
            ),
            None if self.pad_prompts() => BOOK_PREVIEW_PAD.into(),
            None => BOOK_PREVIEW.into(),
        }
    }

    pub fn book_play(&mut self, row: usize) {
        let g = &self.game;
        if self.review.is_some() || g.over.is_some() || !g.local_to_move() {
            return;
        }
        let entries = self.book_entries();
        let Some(ln) = entries.get(row).map(|e| &e.4) else { return };
        let Some(m) = ln.first().map(|x| x.0) else { return };
        if let Some(m) = legal_match(&self.game, &m) {
            self.selected = None;
            self.targets.clear();
            self.aids.hover_book = None;
            self.play(m);
        }
    }

    pub fn cand_play(&mut self, row: usize) {
        let g = &self.game;
        if row >= self.aids.lines.len() || self.review.is_some() || g.over.is_some() || !g.local_to_move() {
            return;
        }
        let m = self.aids.lines[row].m;
        if let Some(m) = legal_match(&self.game, &m) {
            self.aids.hover_line = None;
            self.play(m);
        }
    }

    pub fn cand_hover(&mut self, row: i32) {
        self.aids.hover_line = if row >= 0 && (row as usize) < self.aids.lines.len() { Some(row as usize) } else { None };
    }

    pub fn book_hover(&mut self, row: i32) {
        self.aids.hover_book = if row >= 0 { Some(row as usize) } else { None };
    }

    pub fn pick(&mut self, what: Sel) {
        self.aids.selected = if self.aids.selected == Some(what) { None } else { Some(what) };
    }

    pub fn graph_click(&mut self, x: f32, width: f32) {
        let plies = self.game.history.len();
        if plies == 0 || x < 30.0 {
            return;
        }
        let w = (width - 34.0).max(1.0);
        let ply = (((x - 30.0) / w) * plies as f32).round().clamp(0.0, plies as f32) as usize;
        if self.viewer_active() {
            self.viewer_pick(ply);
            return;
        }
        self.go_to(ply);
    }

    pub fn decor(&self) -> Decor {
        let mut d = Decor::default();
        let g = &self.game;
        let live = self.live();
        let board = self.view_board();
        let (turn, ep) = (self.view_turn(), self.view_ep());
        let analysis_on = self.aids.visible && self.aids.asked();
        if live && g.local_to_move() && (g.mode != Mode::Net || self.own_screen_aids()) && !self.advice_off() && analysis_on && self.aids.on("book") && self.aids.on("bookboard") {
            for (rank, _san, _n, _p, ln) in self.book_entries() {
                if let Some((m, _)) = ln.first() {
                    let e = d.book.entry(m.frm as usize).or_insert(9);
                    *e = (*e).min(rank);
                    let e = d.book_to.entry(m.to as usize).or_insert(9);
                    *e = (*e).min(rank);
                }
            }
        }
        let mut arrows: Vec<(usize, usize, String, bool, String)> = vec![];
        if self.coach_overlay_ok() {
            let z = if self.aids.overlay == "coverage" {
                coach::coverage(&board, turn)
            } else {
                let moves: Vec<Move> = if self.selected.is_some() { self.targets.clone() } else { g.legal() };
                let z = coach::zones(&board, turn, ep, &moves);
                if self.aids.overlay == "both" { z } else { z.into_iter().filter(|(_, v)| *v == self.aids.overlay).collect() }
            };
            for (s, k) in z {
                d.zones.insert(s, zone_no(k));
            }
        }
        if let Some(kinds) = self.cue_kinds() {
            let (b, t, e) = if self.aids.cue_other { (board, turn.opp(), None) } else { (board, turn, ep) };
            for (f, to, kind, weight) in coach::cues(&b, t, e, &kinds) {
                arrows.push((f, to, kind.to_string(), weight == "fat", String::new()));
            }
        }
        if self.aids.pawn_hints && self.coach_on() {
            d.faded = coach::pawn_hints(&board).keys().copied().collect();
        }
        let a = &self.aids;
        if analysis_on && a.allowed {
            if let Some(((pb, pt, _), _)) = &a.pos {
                if *pb == board {
                    if a.moves_on() && !a.lines.is_empty() {
                        let best = a.lines[0].cp;
                        d.cands = a.lines.iter().enumerate().map(|(k, l)| (l.m.frm as usize, l.m.to as usize, (best - l.cp).max(0), k + 1)).collect();
                    }
                    let (mut zones, mut sel_arrows): (Zones, Vec<Arrow>) = (Zones::new(), vec![]);
                    match a.selected {
                        Some(Sel::Row(i)) if a.fs.is_some() && i < a.rows.len() => {
                            (zones, sel_arrows) = insight::overlay(a.fs.as_ref().unwrap(), a.rows[i].key);
                        }
                        Some(Sel::Idea(i)) if i < a.ideas.len() => {
                            zones = a.ideas[i].zones.clone();
                            sel_arrows = a.ideas[i].arrows.clone();
                        }
                        _ => {}
                    }
                    arrows = sel_arrows.into_iter().map(|(f, t, k, w)| (f, t, k.to_string(), w == "fat", String::new())).collect();
                    if a.on("threat") {
                        if let Some(m) = &a.threat_move {
                            arrows.push((m.frm as usize, m.to as usize, "capture".into(), true, String::new()));
                        }
                    }
                    if a.on("heat") {
                        for s in 0..64 {
                            let n = insight::attackers(&board, s, *pt).len() as i32 - insight::attackers(&board, s, pt.opp()).len() as i32;
                            if n != 0 {
                                d.heat.insert(s, (n as f32 / 3.0).clamp(-1.0, 1.0));
                            }
                        }
                    }
                    if !zones.is_empty() {
                        d.zones = zones.iter().map(|(s, k)| (*s, zone_no(k))).collect();
                    }
                }
            }
        }
        for (f, t, kind, fat, label) in arrows {
            d.arrows.push(ArrowSpec { from: f, to: t, rgba: arrow_rgba(&kind), fat, label });
        }
        let preview: Vec<(usize, usize, usize, String)> = if let Some(l) = self.aids.hover_line.and_then(|i| self.aids.lines.get(i)).filter(|_| analysis_on) {
            l.seq.iter().take(6).enumerate().map(|(j, (m, _))| (m.frm as usize, m.to as usize, if j % 2 == 0 { 1 } else { 3 }, (j + 1).to_string())).collect()
        } else if self.aids.on("bookboard") && analysis_on {
            let entries = self.book_entries();
            match self.aids.hover_book.and_then(|i| entries.get(i)) {
                Some((rank, _, _, _, ln)) => ln.iter().enumerate().map(|(j, (m, _))| (m.frm as usize, m.to as usize, if j == 0 { *rank } else { 3 }, (j + 1).to_string())).collect(),
                None => vec![],
            }
        } else {
            vec![]
        };
        for (f, t, rank, label) in preview {
            let c = opening_rgb(rank);
            d.arrows.push(ArrowSpec { from: f, to: t, rgba: (c.0, c.1, c.2, 215), fat: false, label });
        }
        let (squares, arrows) = if self.aids.mentor_board { self.mentor_marks(self.view_ply()) } else { (vec![], vec![]) };
        for s in squares {
            d.zones.entry(s).or_insert(MENTOR_ZONE);
        }
        for (f, t) in arrows {
            d.arrows.push(ArrowSpec { from: f, to: t, rgba: (50, 110, 220, 205), fat: false, label: String::new() });
        }
        if let Some((played, best)) = self.walkthrough_arrows() {
            d.arrows.push(ArrowSpec { from: played.0, to: played.1, rgba: WALK_PLAYED, fat: false, label: String::new() });
            if let Some(b) = best {
                d.arrows.push(ArrowSpec { from: b.0, to: b.1, rgba: WALK_ENGINE, fat: true, label: String::new() });
            }
        }
        d
    }

    pub fn walkthrough_arrows(&self) -> Option<((usize, usize), Option<(usize, usize)>)> {
        let f = self.dlg.post.as_ref()?.facts.as_ref()?;
        if self.game.over.is_none() || f.moves.len() != self.game.history.len() {
            return None;
        }
        let mv = f.moves.get(self.view_ply())?;
        let sq = |u: &str| -> Option<(usize, usize)> {
            let b = u.as_bytes();
            let one = |f: u8, r: u8| (f.checked_sub(b'a')? < 8 && r.checked_sub(b'1')? < 8).then(|| (8 - (r - b'0') as usize) * 8 + (f - b'a') as usize);
            (b.len() >= 4).then(|| Some((one(b[0], b[1])?, one(b[2], b[3])?)))?
        };
        let played = sq(&mv.uci)?;
        let best = mv.best_move_uci.as_deref().filter(|u| *u != mv.uci).and_then(sq);
        Some((played, best))
    }

    fn coach_overlay_ok(&self) -> bool {
        !self.aids.overlay.is_empty() && self.coach_on() && self.review.is_none() && self.game.local_to_move() && self.game.over.is_none()
    }

    fn cue_kinds(&self) -> Option<Vec<&'static str>> {
        let kinds: Vec<&'static str> = coach::CUES.iter().copied().filter(|k| self.aids.cues.iter().any(|c| c == k)).collect();
        if kinds.is_empty() || !self.coach_on() || self.review.is_some() || !self.game.local_to_move() || self.game.over.is_some() {
            return None;
        }
        Some(kinds)
    }

    pub fn set_coach(&mut self, on: bool) {
        if on && self.aids_ruled_off() {
            return;
        }
        self.aids.coach = on;
        self.maybe_coach();
    }

    pub fn maybe_coach(&mut self) {
        self.aids.coach_word = None;
        let g = &self.game;
        if !self.aids.coach || self.rated.is_some() || !(g.mode == Mode::Ai || self.own_screen_aids()) || g.over.is_some() || !g.local_to_move() || self.review.is_some() || !self.env.available() {
            return;
        }
        let fen = kramnik::to_fen(&g.board, g.turn, g.ep, g.half, (g.history.len() / 2 + 1) as u32);
        let ply = g.history.len();
        let (binary, variants, extra) = (self.env.binary.clone(), self.env.variants.clone(), self.env.extra_env.clone());
        let rs = self.aids.rs.clone();
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let word = {
                let mut guard = rs.lock().unwrap();
                if guard.is_none() {
                    *guard = RuleSwitch::new(&binary, &variants, 30000, &extra).ok();
                }
                match guard.as_mut() {
                    Some(r) => kansas::coach(&fen, r).ok().flatten().map(|(k, t)| (k.to_string(), t)),
                    None => None,
                }
            };
            let _ = tx.send(Msg::Coach { ply, word });
            if let Some(w) = wake {
                w();
            }
        });
    }

    pub fn on_coach(&mut self, ply: usize, word: Option<(String, String)>) {
        self.aids.coach_answers += 1;
        let g = &self.game;
        if word.is_none() || ply != g.history.len() || g.over.is_some() || !g.local_to_move() || self.rated.is_some() {
            return;
        }
        self.aids.coach_word = word;
    }

    pub fn try_move(&mut self, m: Move) {
        if !self.blunder_check(m) {
            self.play(m);
        }
    }

    fn blunder_check(&mut self, m: Move) -> bool {
        let g = &self.game;
        if !self.aids.blunder_alert || g.mode != Mode::Ai || !self.coach_on() {
            return false;
        }
        if self.aids.prober.is_none() {
            self.aids.prober = Prober::open(&self.env);
            if self.aids.prober.is_none() {
                return false;
            }
        }
        let moves: Vec<String> = g.history.iter().map(|h| uci_of(&h.m)).collect();
        let forced = g.legal().len() == 1;
        let played = uci_of(&m);
        let mut next = moves.clone();
        next.push(played.clone());
        let p = self.aids.prober.as_mut().unwrap();
        let r = p.probe(&moves).and_then(|(best, before)| p.probe(&next).map(|(_, reply)| (best, before, reply)));
        let Ok((best, before, reply)) = r else {
            self.aids.prober = None;
            return false;
        };
        let loss = coach::alert(&best, &played, before, -reply, self.aids.threshold, forced);
        if loss == 0 {
            return false;
        }
        let now = self.now();
        self.clock.stop(now);
        let text = format!(
            "{} loses about {:.1} pawns: the evaluation goes from {:+.1} to {:+.1} for you. Take it back?",
            san_of(&self.game.board, &m, self.game.ep),
            loss as f64 / 100.0,
            before as f64 / 100.0,
            -reply as f64 / 100.0
        );
        self.aids.alert_move = Some(m);
        self.confirm = Some(Confirm::Blunder(text));
        self.dialog = 4;
        true
    }

    pub fn blunder_answer(&mut self, choice: usize) {
        let Some(m) = self.aids.alert_move.take() else { return };
        let now = self.now();
        let i = if self.game.turn == Color::W { 0 } else { 1 };
        self.clock.start(i, now);
        if choice == 0 {
            self.selected = None;
            self.targets.clear();
            self.note = "Move taken back after the blunder alert.".into();
        } else {
            self.play(m);
        }
    }

    pub fn ana_state(&self, panel_w: f32) -> AnaState {
        let a = &self.aids;
        let ss = |s: &str| SharedString::from(s);
        let ruled = self.aids_ruled_off();
        let (tb, tt, te, tgray) = if ruled { (crate::table_aids::RULED_OFF.to_string(), String::new(), String::new(), true) } else if a.asked() { self.ana_title() } else { Default::default() };
        let entries = if a.on("book") { self.book_entries() } else { vec![] };
        let (bhead, bgray) = if a.on("book") { self.book_head() } else { Default::default() };
        let live_analysis = a.asked() && a.allowed && a.pos.is_some();
        let n = self.game.history.len();
        let now_cp = a.pos.as_ref().and_then(|(_, p)| a.evals.get(p)).map(|e| e.1);
        let v = now_cp.map_or(0.0, squash);
        let split = 120.0 * (1.0 - (v + 1.0) / 2.0);
        let ytop = |cp: i32| 60.0 - 54.0 * squash(cp);
        let mut path = String::new();
        let mut dots: Vec<DotPt> = vec![];
        if n > 0 {
            for (j, (k, (_, cp))) in a.evals.iter().filter(|(k, _)| **k <= n).enumerate() {
                let x = 1000.0 * *k as f64 / n as f64;
                path.push_str(&format!("{} {x:.1} {:.1} ", if j == 0 { "M" } else { "L" }, ytop(*cp)));
                if *k > 0 {
                    if let Some(prev) = a.evals.get(&(*k - 1)) {
                        let swing = (*cp - prev.1) * if k % 2 == 1 { 1 } else { -1 };
                        if swing < -150 {
                            dots.push(DotPt { x: *k as f32 / n as f32, y: ytop(*cp) as f32 });
                        }
                    }
                }
            }
        }
        let cur = self.view_ply();
        let best = a.lines.first().map_or(0, |l| l.cp);
        let turn = a.pos.as_ref().map_or(Color::W, |(k, _)| k.1);
        let ply = self.view_ply();
        let cands: Vec<CandRow> = a
            .lines
            .iter()
            .enumerate()
            .map(|(r, l)| {
                let loss = (best - l.cp).max(0);
                let ev = match l.mate {
                    Some(m) => format!("mate in {}", m.abs()),
                    None => format!("{:+.2}", (if turn == Color::W { l.cp } else { -l.cp }) as f64 / 100.0),
                };
                let c = loss_rgb(loss, if r == 0 { 1 } else { 0 });
                CandRow {
                    san: ss(&l.san),
                    ev: ss(&ev),
                    loss: ss(&if r == 0 { "best".to_string() } else { format!("-{:.2}", loss as f64 / 100.0) }),
                    line: ss(&openings::line_text(&l.seq[1..], ply + 1)),
                    color: scol(c, 255),
                }
            })
            .collect();
        let cw = panel_w - 8.0 - 14.0 - 12.0;
        let ideas: Vec<IdeaRow> = a
            .ideas
            .iter()
            .enumerate()
            .map(|(i, idea)| {
                let t = format!("{} — {}", idea.title, idea.text);
                IdeaRow { h: wrap_lines(&t, cw * 7.8 / 7.0) as f32 * 20.0 + 8.0, text: ss(&t), sel: a.selected == Some(Sel::Idea(i)) }
            })
            .collect();
        let ideas_h: f32 = ideas.iter().map(|r| r.h).sum();
        let srcs: std::collections::BTreeSet<&str> = a.ideas.iter().filter_map(|i| insight::SOURCES.iter().find(|s| s.0 == i.source).map(|s| s.1)).collect();
        let reading = if srcs.is_empty() { String::new() } else { format!("Further reading: {}", srcs.into_iter().collect::<Vec<_>>().join("; ")) };
        let colw = (panel_w - 8.0 - 14.0 - 100.0) / 2.0 - 8.0;
        let imb: Vec<ImbRow> = a
            .rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let ch = 7.8 * 14.0 / 16.7;
                let n = wrap_lines(&r.white, colw * 7.8 / ch).max(wrap_lines(&r.black, colw * 7.8 / ch)).max(wrap_lines(r.label, 92.0 * 7.8 / ch));
                ImbRow {
                    label: ss(r.label),
                    white: ss(&r.white),
                    black: ss(&r.black),
                    edge: match r.edge {
                        "w" => 1,
                        "b" => 2,
                        _ => 0,
                    },
                    sel: a.selected == Some(Sel::Row(i)),
                    h: n as f32 * 18.0 + 8.0,
                }
            })
            .collect();
        let imb_h: f32 = imb.iter().map(|r| r.h).sum();
        let show = |k: &str| live_analysis && a.on(k);
        AnaState {
            ticks: ModelRc::new(VecModel::from(a.on.to_vec())),
            allowed: a.allowed && !ruled,
            asked: a.asked() || ruled,
            title_bold: ss(&tb),
            title_text: ss(&tt),
            title_ev: ss(&te),
            title_gray: tgray,
            title_h: {
                let w = (panel_w - 8.0 - 14.0 - 12.0) * 7.8 / 7.94;
                let first = if tgray { tb.clone() } else { format!("{tb} {tt}") };
                let n = wrap_lines(&first, if tgray { w * 17.0 / 16.0 } else { w }) + if te.is_empty() { 0 } else { wrap_lines(&te, w) };
                n as f32 * 22.0 + 12.0
            },
            book_on: a.on("book") && a.allowed,
            book_head: ss(&bhead),
            book_head_gray: bgray,
            book_rows: ModelRc::new(VecModel::from(
                entries
                    .iter()
                    .map(|(rank, san, n, pct, ln)| BookRow {
                        rank: *rank as i32,
                        san: ss(san),
                        games: ss(&n.to_string()),
                        pct: ss(&format!("{pct:.1}%")),
                        line: ss(&if ln.len() > 1 { openings::line_text(&ln[1..], ply + 1) } else { String::new() }),
                    })
                    .collect::<Vec<_>>(),
            )),
            book_prev: ss(&self.book_preview_text(&entries)),
            book_sel: a.hover_book.map_or(-1, |i| i as i32),
            eval_on: show("eval"),
            eval_split: split as f32,
            eval_text: ss(&match now_cp {
                Some(cp) if cp.abs() >= 9000 => "M".to_string(),
                Some(cp) => format!("{:+.1}", cp as f64 / 100.0),
                None => String::new(),
            }),
            graph_path: ss(&path),
            dots: ModelRc::new(VecModel::from(dots)),
            graph_cur: if n > 0 { cur as f32 / n as f32 } else { 0.0 },
            moves_on: a.allowed && a.on("moves"),
            moves_label: ss(if a.for_human { MOVES_TEXT } else { MOVES_NOT_YOURS }),
            cands_on: show("moves") && a.for_human,
            cands: ModelRc::new(VecModel::from(cands)),
            cand_sel: a.hover_line.map_or(-1, |i| i as i32),
            threat_on: show("threat"),
            threat_bold: ss(&a.threat_text.0),
            threat_text: ss(&a.threat_text.1),
            threat_red: a.threat_text.2,
            advice_on: show("advice") && a.for_human,
            ideas: ModelRc::new(VecModel::from(ideas)),
            ideas_h,
            reading: ss(&reading),
            rows_on: show("rows"),
            imb: ModelRc::new(VecModel::from(imb)),
            imb_h,
        }
    }

    pub fn coach_label(&self) -> (String, bool) {
        match &self.aids.coach_word {
            Some((kind, text)) => (format!("Coach: {text}"), kind == "chance"),
            None => (String::new(), true),
        }
    }
}
