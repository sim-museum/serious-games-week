// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use kramnik::uci_engine::{AnalysisEngine, AnalysisLine, EngineEnv};

use kramnik::viewer::{self as model, Cursor, ListRow, Viewer};
use kramnik::{uci_of, Color, Kind, MoveKind};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::aids::{self, WALK_ENGINE, WALK_PLAYED};
use crate::dialogs::{blank_cell, files_ranks};
use crate::play::{Msg, Wake};
use crate::{piece_no, post, sq_of_cell, App, ArrowShape, Cell, GameViewerWindow, MainWindow, VCell, VChip, VChipRow, VRow};

pub const ENGINE_NODES: u32 = 300_000;
pub const STRENGTHS: [(&str, u32); 4] = [("Quick", 50_000), ("Normal", ENGINE_NODES), ("Deep", 1_000_000), ("Maximum", 3_000_000)];

pub fn strength_index(nodes: u32) -> usize {
    STRENGTHS.iter().enumerate().min_by_key(|(_, s)| (s.1 as i64 - nodes as i64).abs()).map_or(1, |(i, _)| i)
}
pub const AUTO_PAUSE_MS: u64 = 700;

struct VJob {
    tok: u64,
    fen: String,
    multipv: u32,
    nodes: u32,
    min_ms: u64,
}

pub struct ViewerEngine {
    token: Arc<AtomicU64>,
    jobs: Option<Sender<VJob>>,
    thread: Option<JoinHandle<()>>,
}

impl ViewerEngine {
    fn start(env: EngineEnv, tx: Sender<Msg>, wake: Option<Wake>) -> ViewerEngine {
        let token = Arc::new(AtomicU64::new(0));
        let (jtx, jrx) = std::sync::mpsc::channel::<VJob>();
        let t = token.clone();
        let thread = std::thread::spawn(move || {
            let send = |tok: u64, lines: Option<Vec<AnalysisLine>>| {
                let _ = tx.send(Msg::ViewerEngine { tok, lines });
                if let Some(w) = &wake {
                    w();
                }
            };
            let mut eng = match AnalysisEngine::new(&env.binary, &env.variants, &env.extra_env) {
                Ok(e) => e,
                Err(_) => {
                    while let Ok(j) = jrx.recv() {
                        send(j.tok, None);
                    }
                    return;
                }
            };
            while let Ok(j) = jrx.recv() {
                if t.load(Ordering::SeqCst) != j.tok {
                    continue;
                }
                let start = Instant::now();
                let lines = match eng.search(&j.fen, j.nodes, j.multipv, &mut || t.load(Ordering::SeqCst) != j.tok) {
                    Ok((_, _, true)) => continue,
                    Ok((v, _, false)) => Some(v),
                    Err(_) => None,
                };
                while start.elapsed() < Duration::from_millis(j.min_ms) && t.load(Ordering::SeqCst) == j.tok {
                    std::thread::sleep(Duration::from_millis(20));
                }
                if t.load(Ordering::SeqCst) != j.tok {
                    continue;
                }
                let failed = lines.is_none();
                send(j.tok, lines);
                if failed {
                    break;
                }
            }
            eng.close();
        });
        ViewerEngine { token, jobs: Some(jtx), thread: Some(thread) }
    }

    fn ask(&self, fen: String, multipv: u32, nodes: u32, min_ms: u64) -> u64 {
        let tok = self.token.fetch_add(1, Ordering::SeqCst) + 1;
        if let Some(j) = &self.jobs {
            let _ = j.send(VJob { tok, fen, multipv, nodes, min_ms });
        }
        tok
    }

    fn cancel(&self) {
        self.token.fetch_add(1, Ordering::SeqCst);
    }
}

impl Drop for ViewerEngine {
    fn drop(&mut self) {
        self.cancel();
        self.jobs = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Move(Cursor),
    Lines(Cursor),
}

pub struct Explain {
    pub at: Cursor,
    pub lines: Vec<kramnik::line_purpose::Line>,
    pub purposes: Vec<Option<String>>,
    pub note: String,
    run: Option<(iq_llm::Ticket, iq_llm::Config, Instant)>,
}

impl Explain {
    pub fn waiting(&self) -> bool {
        self.run.is_some()
    }

    pub fn text(&self) -> String {
        if self.lines.is_empty() {
            return self.note.clone();
        }
        format!("The engine's lines here, and what each is trying to do:\n\n{}\n\n{}", kramnik::line_purpose::render(&self.lines, &self.purposes), self.note)
    }
}

pub struct ViewerState {
    pub v: Viewer,
    pub cur: Cursor,
    pub sel: Option<usize>,
    pub cursor: Option<usize>,
    pub engine: Option<ViewerEngine>,
    pub want: Option<(u64, Want)>,
    pub auto: bool,
    pub status: String,
    pub nodes: u32,
    pub pause_ms: u64,
    pub explain: Option<Explain>,
}

impl ViewerState {
    pub fn new(v: Viewer) -> ViewerState {
        ViewerState { cur: v.first(), v, sel: None, cursor: None, engine: None, want: None, auto: false, status: String::new(), nodes: ENGINE_NODES, pause_ms: AUTO_PAUSE_MS, explain: None }
    }

    pub fn stop_engine(&mut self) {
        if let Some(e) = &self.engine {
            e.cancel();
        }
        if self.want.take().is_some() || self.auto {
            self.status.clear();
        }
        self.auto = false;
    }

    pub fn engine_busy(&self) -> bool {
        self.want.is_some()
    }
}

pub(crate) fn facts_fit(f: &kramnik::summary::Facts, g: &kramnik::Game) -> bool {
    !f.moves.is_empty() && f.moves.len() == g.history.len() && f.moves.iter().zip(&g.history).all(|(m, h)| m.uci == uci_of(&h.m))
}

thread_local! {
    static VW: RefCell<Option<GameViewerWindow>> = const { RefCell::new(None) };
}

pub fn with_viewer_window<R>(f: impl FnOnce(&GameViewerWindow) -> R) -> Option<R> {
    let w = VW.with(|w| w.borrow().as_ref().map(|x| x.as_weak()));
    w.and_then(|w| w.upgrade()).map(|w| f(&w))
}

pub fn viewer_visible() -> bool {
    with_viewer_window(|w| w.window().is_visible()) == Some(true)
}

impl App {
    pub fn open_viewer(&mut self) {
        let Some(f) = self.dlg.post.as_ref().and_then(|p| p.facts.as_ref()) else { return };
        if !facts_fit(f, &self.game) {
            return;
        }
        let mut v = model::build(f);
        if let Some(l) = self.kept_line_fits().cloned() {
            v.restore_line(&l);
        }
        self.show_viewer_model(v);
    }

    fn show_viewer_model(&mut self, v: Viewer) {
        let mut s = ViewerState::new(v);
        s.nodes = self.viewer_nodes;
        self.dlg.viewer = Some(s);
        self.dlg.show_viewer = true;
        self.dlg.viewer_wanted = false;
        self.viewer_sync_board();
    }

    fn open_viewer_from_notes(&mut self) -> bool {
        let Some(n) = self.loaded_notes_fit() else { return false };
        let mut v = model::from_notes(&self.game, n);
        if let Some(l) = self.kept_line_fits().cloned() {
            v.restore_line(&l);
        }
        self.show_viewer_model(v);
        true
    }

    pub fn viewer_save(&mut self) {
        if self.dlg.viewer.is_none() {
            return;
        }
        if let Some(s) = self.dlg.viewer.as_mut() {
            s.stop_engine();
        }
        self.fb_in_viewer = true;
        crate::open_dialog(self, 1);
    }

    pub fn set_viewer_strength(&mut self, i: usize) {
        let nodes = STRENGTHS[i.min(STRENGTHS.len() - 1)].1;
        self.viewer_nodes = nodes;
        if let Some(s) = self.dlg.viewer.as_mut() {
            s.nodes = nodes;
        }
        self.settings.set_int("viewer_nodes", nodes as i64);
        self.save_settings();
    }

    pub fn open_viewer_any(&mut self) {
        if self.game.history.is_empty() {
            self.note = "The game viewer needs a game with moves: play one or load a saved game (Load PGN).".into();
            return;
        }
        if self.dlg.post.as_ref().and_then(|p| p.facts.as_ref()).is_some_and(|f| facts_fit(f, &self.game)) {
            self.open_viewer();
            return;
        }
        if self.open_viewer_from_notes() {
            return;
        }
        if !self.env.available() {
            self.note = if cfg!(windows) {
                "The game viewer needs the analysis engine, which is not in the Windows version yet."
            } else {
                "The game viewer needs the analysis engine, which is not installed on this PC."
            }
            .into();
            return;
        }
        self.start_postgame();
        self.dlg.viewer_wanted = true;
        self.note = "Analysing the game; the game viewer opens when the analysis is ready.".into();
    }

    pub fn close_viewer(&mut self) {
        self.viewer_fb_away();
        if let Some(s) = self.dlg.viewer.take() {
            let fits = s.v.moves.len() == self.game.history.len() && s.v.moves.iter().zip(&self.game.history).all(|(m, h)| m.uci == uci_of(&h.m));
            self.keep_line(if fits { s.v.side_line() } else { None });
            self.dlg.hide_viewer = true;
        }
    }

    fn viewer_fb_away(&mut self) {
        if self.fb_in_viewer {
            self.dialog = 0;
            self.fb_close();
        }
    }

    pub fn viewer_active(&self) -> bool {
        self.dlg.viewer.is_some()
    }

    fn viewer_move(&mut self, f: impl FnOnce(&Viewer, Cursor) -> Cursor) {
        let Some(s) = self.dlg.viewer.as_mut() else { return };
        s.stop_engine();
        let to = f(&s.v, s.cur);
        if s.v.valid(to) {
            if to != s.cur {
                s.sel = None;
            }
            s.cur = to;
        }
        self.viewer_sync_board();
    }

    pub fn viewer_prev_marked(&mut self) {
        self.viewer_move(|v, c| v.prev_marked(c));
    }
    pub fn viewer_next_marked(&mut self) {
        self.viewer_move(|v, c| v.next_marked(c));
    }
    pub fn viewer_graph(&mut self, x: f32, width: f32) {
        if width <= 0.0 {
            return;
        }
        self.viewer_move(|v, _| Cursor::Main(model::graph_ply(x / width, v.len())));
    }
    pub fn viewer_pick_line(&mut self, ply: usize) {
        self.viewer_move(|_, _| Cursor::Var(ply, 1));
    }
    pub fn viewer_pick_own(&mut self) {
        self.viewer_move(|_, _| Cursor::Own(1));
    }

    pub fn viewer_square(&mut self, cell: usize) {
        let orient = self.orient;
        let Some(s) = self.dlg.viewer.as_mut() else { return };
        let sq = crate::sq_of_cell(orient, cell);
        if let Some(from) = s.sel {
            let hits: Vec<kramnik::Move> = s.v.moves_from(s.cur, from).into_iter().filter(|m| m.to as usize == sq).collect();
            if let Some(m) = hits.iter().find(|m| matches!(m.promo, None | Some(Kind::Q))).or(hits.first()) {
                s.sel = None;
                s.stop_engine();
                if let Some(c) = s.v.play(s.cur, &uci_of(m)) {
                    s.cur = c;
                }
                self.viewer_sync_board();
                return;
            }
        }
        s.sel = (s.sel != Some(sq) && !s.v.moves_from(s.cur, sq).is_empty()).then_some(sq);
    }

    pub fn viewer_cursor_toggle(&mut self) {
        let Some(s) = self.dlg.viewer.as_mut() else { return };
        if s.cursor.take().is_some() {
            s.sel = None;
            return;
        }
        let pos = s.v.position(s.cur);
        let start = pos.and_then(|p| {
            let ours = |q: usize| p.board[q].is_some_and(|x| x.color == p.turn) && !s.v.moves_from(s.cur, q).is_empty();
            p.last.map(|(_, t)| t).filter(|&t| ours(t)).or_else(|| (0..64).find(|&q| ours(q)))
        });
        s.cursor = Some(start.unwrap_or(if self.orient == Color::W { 52 } else { 12 }));
    }

    pub fn viewer_cursor_step(&mut self, dc: i32, dr: i32) {
        let orient = self.orient;
        let Some(s) = self.dlg.viewer.as_mut() else { return };
        let Some(sq) = s.cursor else { return };
        let cell = crate::sq_of_cell(orient, sq) as i32;
        let (r, c) = ((cell / 8 + dr).clamp(0, 7), (cell % 8 + dc).clamp(0, 7));
        s.cursor = Some(crate::sq_of_cell(orient, (r * 8 + c) as usize));
    }

    pub fn viewer_cursor_pick(&mut self) {
        let orient = self.orient;
        let Some(sq) = self.dlg.viewer.as_ref().and_then(|s| s.cursor) else { return };
        self.viewer_square(crate::sq_of_cell(orient, sq));
    }

    pub fn viewer_cursor_on(&self) -> bool {
        self.dlg.viewer.as_ref().is_some_and(|s| s.cursor.is_some())
    }

    pub fn viewer_first(&mut self) {
        self.viewer_move(|v, _| v.first());
    }
    pub fn viewer_back(&mut self) {
        self.viewer_move(|v, c| v.prev(c));
    }
    pub fn viewer_next(&mut self) {
        self.viewer_move(|v, c| v.next(c));
    }
    pub fn viewer_last(&mut self) {
        self.viewer_move(|v, _| v.last());
    }
    pub fn viewer_enter(&mut self) {
        self.viewer_move(|v, c| v.enter(c));
    }
    pub fn viewer_leave(&mut self) {
        self.viewer_move(|v, c| v.leave(c));
    }
    pub fn viewer_pick(&mut self, ply: usize) {
        self.viewer_move(|_, _| Cursor::Main(ply));
    }
    pub fn viewer_pick_var(&mut self, k: usize) {
        self.viewer_move(|v, c| match c {
            Cursor::Var(p, _) => Cursor::Var(p, k),
            Cursor::Own(_) => Cursor::Own(k),
            Cursor::Main(p) if v.moves.get(p).is_some_and(|m| m.var.is_some()) => Cursor::Var(p + 1, k),
            _ => c,
        });
    }

    pub fn viewer_engine_move(&mut self) {
        if let Some(s) = self.dlg.viewer.as_mut() {
            s.auto = false;
        }
        self.viewer_ask();
    }

    pub fn viewer_auto_toggle(&mut self) {
        let Some(s) = self.dlg.viewer.as_mut() else { return };
        if s.auto {
            s.stop_engine();
            s.status = "Auto-play stopped.".into();
            return;
        }
        s.auto = true;
        self.viewer_ask();
    }

    pub fn viewer_explain(&mut self) {
        if let Some(s) = self.dlg.viewer.as_mut() {
            s.stop_engine();
        }
        self.viewer_request(true);
    }

    pub fn viewer_auto_on(&self) -> bool {
        self.dlg.viewer.as_ref().is_some_and(|s| s.auto)
    }

    fn viewer_ask(&mut self) {
        self.viewer_request(false);
    }

    fn viewer_request(&mut self, lines: bool) {
        let (env, tx, wake) = (self.env.clone(), self.tx.clone(), self.wake.clone());
        let Some(s) = self.dlg.viewer.as_mut() else { return };
        if s.v.line_over(s.cur) {
            s.auto = false;
            s.status = "There is no legal move here: the line has ended.".into();
            return;
        }
        let Some(fen) = s.v.fen_at(s.cur) else { return };
        if s.engine.is_none() {
            if !env.available() {
                s.auto = false;
                s.status = if cfg!(windows) { "Engine analysis is not available in the Windows version yet." } else { "The engine is not installed on this PC." }.into();
                return;
            }
            s.engine = Some(ViewerEngine::start(env, tx, wake));
        }
        let min_ms = if s.auto { s.pause_ms } else { 0 };
        if lines {
            let tok = s.engine.as_ref().expect("engine").ask(fen, kramnik::line_purpose::LINES as u32, s.nodes, 0);
            s.want = Some((tok, Want::Lines(s.cur)));
            s.status = "The engine is looking for its best lines here...".into();
            return;
        }
        let tok = s.engine.as_ref().expect("engine").ask(fen, 1, s.nodes, min_ms);
        s.want = Some((tok, Want::Move(s.cur)));
        s.status = if s.auto { "Auto-play: the engine is thinking... (A or Esc stops)" } else { "The engine is thinking..." }.into();
    }

    pub(crate) fn on_viewer_engine(&mut self, tok: u64, lines: Option<Vec<AnalysisLine>>) {
        let Some(s) = self.dlg.viewer.as_mut() else { return };
        let Some((t, want)) = s.want else { return };
        if t != tok {
            return;
        }
        s.want = None;
        let Some(lines) = lines else {
            s.engine = None;
            s.auto = false;
            s.status = "The engine stopped. Press E to start it again.".into();
            return;
        };
        let at = match want {
            Want::Move(at) => at,
            Want::Lines(at) => {
                self.viewer_lines_found(at, &lines);
                return;
            }
        };
        let Some(pos) = s.v.position(at) else { return };
        let best = lines.first().and_then(|l| Some((l.0.first()?.clone(), l.1)));
        let Some((uci, cp)) = best else {
            s.auto = false;
            s.status = "The engine has no move here.".into();
            return;
        };
        let score = kramnik::summary::fmt_eval(if pos.turn == Color::W { cp } else { -cp });
        let san = kramnik::kansas_core::find(&pos.board, pos.turn, pos.ep, &uci).map(|m| kramnik::san_of(&pos.board, &m, pos.ep));
        match (san, s.v.play_engine(at, &uci, &score)) {
            (Some(san), Some(c)) => {
                s.cur = c;
                s.sel = None;
                s.status = format!("The engine played {san} (score {score}).");
            }
            _ => {
                s.auto = false;
                s.status = "The engine's move does not fit this position.".into();
                return;
            }
        }
        let (auto, over) = (s.auto, s.v.line_over(s.cur));
        self.viewer_sync_board();
        if auto && over {
            if let Some(s) = self.dlg.viewer.as_mut() {
                s.auto = false;
                s.status.push_str(" The line has ended: no legal move.");
            }
        } else if auto {
            let keep = self.dlg.viewer.as_ref().map(|s| s.status.clone()).unwrap_or_default();
            self.viewer_ask();
            if let Some(s) = self.dlg.viewer.as_mut() {
                s.status = format!("{keep} Auto-play goes on (A or Esc stops).");
            }
        }
    }

    fn viewer_lines_found(&mut self, at: Cursor, found: &[AnalysisLine]) {
        let cfg = self.dlg.llm.clone().unwrap_or_else(iq_llm::Config::load);
        let Some(s) = self.dlg.viewer.as_ref() else { return };
        let Some(pos) = s.v.position(at) else { return };
        let ply = s.v.ply_at(at) + 1;
        let lines = kramnik::line_purpose::lines(&pos.board, pos.turn, pos.ep, ply, found);
        let n = lines.len();
        let mut ex = Explain { at, purposes: vec![None; n], note: String::new(), run: None, lines };
        if n == 0 {
            ex.note = "The engine found no line here.".into();
        } else {
            let req = kramnik::line_purpose::request(&kramnik::line_purpose::position_text(&pos.board, pos.turn, ply), &ex.lines);
            let ticket = self.dlg.queue_for(&cfg).submit(req);
            ex.note = format!("Asking the {} what each line is trying to do...", who(&cfg));
            ex.run = Some((ticket, cfg, Instant::now()));
        }
        if let Some(s) = self.dlg.viewer.as_mut() {
            s.status = "The engine's lines are in the comment pane.".into();
            s.explain = Some(ex);
        }
    }

    pub fn pump_viewer_explain(&mut self) -> bool {
        let Some(ex) = self.dlg.viewer.as_mut().and_then(|s| s.explain.as_mut()) else { return false };
        let Some((ticket, cfg, _)) = ex.run.as_ref() else { return false };
        if !ticket.is_done() {
            return false;
        }
        let (ticket, cfg) = (ticket.clone(), cfg.clone());
        ex.run = None;
        match ticket.wait() {
            Ok(v) => {
                ex.purposes = kramnik::line_purpose::accept(&v, &ex.lines);
                let kept = ex.purposes.iter().filter(|p| p.is_some()).count();
                ex.note = match kept {
                    0 => "The language model's descriptions did not keep to the lines, so the descriptions are computed from the moves.".into(),
                    k if k == ex.lines.len() => format!("The moves and scores are the engine's; the descriptions were written by the {}.", cfg.current_backend().writer()),
                    _ => format!("The moves and scores are the engine's; the descriptions were written by the {}, except those marked \"computed\".", cfg.current_backend().writer()),
                };
            }
            Err(e) => ex.note = format!("{} The descriptions are computed from the moves.", cfg.plain_error(&e)),
        }
        true
    }

    fn viewer_sync_board(&mut self) {
        let Some(s) = self.dlg.viewer.as_ref() else { return };
        let ply = match s.cur {
            Cursor::Main(p) => p,
            Cursor::Var(p, _) => p - 1,
            Cursor::Own(_) => match s.v.own.as_ref().map(|o| o.from) {
                Some(Cursor::Var(p, _)) => p - 1,
                Some(Cursor::Main(p)) => p,
                _ => 0,
            },
        };
        self.go_to(ply);
    }
}

fn cell_of(a: &App, v: &Viewer, cur: Cursor, ply: usize) -> VCell {
    let Some(m) = v.moves.get(ply.wrapping_sub(1)) else {
        return VCell { text: "".into(), mark: "".into(), ply: 0, color: slint::Color::from_rgb_u8(0, 0, 0), sel: false, has_var: false };
    };
    let _ = a;
    let (r, g, b) = match m.mark.as_str() {
        "??" => (0xc9, 0x2a, 0x2a),
        "?" => (0xd9, 0x48, 0x0f),
        "?!" => (0xb0, 0x70, 0x00),
        "!" => (0x2b, 0x8a, 0x3e),
        _ => (0x22, 0x22, 0x22),
    };
    let sel = match cur {
        Cursor::Main(p) => p == ply,
        _ => false,
    };
    VCell { text: m.san.as_str().into(), mark: m.mark.as_str().into(), ply: ply as i32, color: slint::Color::from_rgb_u8(r, g, b), sel, has_var: m.var.is_some() }
}

#[allow(clippy::type_complexity)]
fn position(a: &App, s: &ViewerState) -> (kramnik::Board, Option<(usize, usize)>, Vec<((usize, usize), (u8, u8, u8, u8), bool)>) {
    let facts = a.dlg.post.as_ref().and_then(|p| p.facts.as_ref());
    match s.cur {
        Cursor::Main(p) => {
            let last = (p > 0).then(|| a.game.history[p - 1].m).map(|m| (m.frm as usize, m.to as usize));
            let mut arrows = vec![];
            if let Some((played, best)) = facts.and_then(|f| s.v.arrows(f, s.cur)) {
                arrows.push((played, WALK_PLAYED, false));
                if let Some(b) = best {
                    arrows.push((b, WALK_ENGINE, true));
                }
            }
            (*a.game.board_at(p), last, arrows)
        }
        Cursor::Var(p, k) => {
            let var = s.v.moves[p - 1].var.as_ref().expect("variation");
            let (b, last) = model::var_position(var, k).unwrap_or((*a.game.board_at(p - 1), None));
            let mut arrows = vec![];
            if let Some(next) = var.ucis.get(k).and_then(|u| model::uci_squares(u)) {
                arrows.push((next, WALK_ENGINE, false));
            }
            (b, last, arrows)
        }
        Cursor::Own(k) => {
            let p = s.v.position(s.cur);
            let mut arrows = vec![];
            if let Some(next) = s.v.own.as_ref().and_then(|o| o.ucis.get(k)).and_then(|u| model::uci_squares(u)) {
                arrows.push((next, WALK_PLAYED, false));
            }
            (p.map_or(*a.game.board_at(0), |p| p.board), p.and_then(|p| p.last), arrows)
        }
    }
}

pub(crate) fn fill_viewer(win: &GameViewerWindow, a: &App) {
    let Some(s) = a.dlg.viewer.as_ref() else { return };
    let (board, last, arrows) = position(a, s);
    let orient = a.orient;
    let targets: Vec<(usize, i32)> = s
        .sel
        .map(|f| s.v.moves_from(s.cur, f))
        .unwrap_or_default()
        .iter()
        .map(|m| (m.to as usize, if m.kind == MoveKind::SelfCap { 3 } else if m.kind == MoveKind::Move { 1 } else { 2 }))
        .collect();
    let cells: Vec<Cell> = (0..64)
        .map(|i| {
            let sq = sq_of_cell(orient, i);
            let (r, c) = (sq >> 3, sq & 7);
            Cell {
                piece: board[sq].map_or(0, piece_no),
                light: (r + c) % 2 == 0,
                last: last.is_some_and(|(f, t)| f == sq || t == sq),
                sel: s.sel == Some(sq),
                kind: targets.iter().find(|t| t.0 == sq).map_or(0, |t| t.1),
                pad: if s.cursor == Some(sq) { 2 } else { 0 },
                ..blank_cell()
            }
        })
        .collect();
    win.set_cells(ModelRc::new(VecModel::from(cells)));
    let centre = |sq: usize| -> (f32, f32) {
        let (c, r) = ((sq & 7) as f32, (sq >> 3) as f32);
        if orient == Color::W { (c + 0.5, r + 0.5) } else { (7.0 - c + 0.5, 7.0 - r + 0.5) }
    };
    let shapes: Vec<ArrowShape> = arrows.iter().map(|((f, t), rgba, fat)| aids::arrow_shape(centre(*f), centre(*t), *rgba, *fat, "")).collect();
    win.set_arrows(ModelRc::new(VecModel::from(shapes)));
    let (files, ranks) = files_ranks(orient);
    win.set_files(files);
    win.set_ranks(ranks);

    let v = &s.v;
    let n = v.len();
    let none = |a: &App| cell_of(a, v, s.cur, 0);
    let (mut y, mut sel_y, mut sel_h) = (0.0f32, -1.0f32, 0.0f32);
    let rows: Vec<VRow> = v
        .list_rows()
        .iter()
        .map(|r| {
            let (kind, num, white, black, text, ply, sel, h) = match r {
                ListRow::Moves { number, white, black } => {
                    let wc = white.map_or_else(|| none(a), |p| cell_of(a, v, s.cur, p));
                    let bc = black.map_or_else(|| none(a), |p| cell_of(a, v, s.cur, p));
                    let num = if white.is_some() { format!("{number}.") } else { format!("{number}...") };
                    let sel = wc.sel || bc.sel;
                    (0, num, wc, bc, String::new(), 0, sel, 28.0)
                }
                ListRow::Comment { ply, text } => (1, String::new(), none(a), none(a), text.clone(), *ply, false, if text.chars().count() <= 34 { 22.0 } else { 40.0 }),
                ListRow::Better { ply, text } => (2, String::new(), none(a), none(a), text.clone(), *ply, matches!(s.cur, Cursor::Var(p, _) if p == *ply), 24.0),
                ListRow::Own { ply, text } => (3, String::new(), none(a), none(a), text.clone(), *ply, matches!(s.cur, Cursor::Own(_)), 24.0),
            };
            if sel {
                (sel_y, sel_h) = (y, h);
            }
            let row = VRow { kind, num: num.into(), white, black, text: text.into(), ply: ply as i32, sel, y: y.into(), h: h.into() };
            y += h;
            row
        })
        .collect();
    if s.cur == Cursor::Main(0) {
        (sel_y, sel_h) = (0.0, 28.0);
    }
    win.set_list_h(y);
    win.set_sel_y(sel_y);
    win.set_sel_h(sel_h);
    let rows = crate::keep_rows(&win.get_rows(), ModelRc::new(VecModel::from(rows)));
    if rows != win.get_rows() {
        win.set_rows(rows);
    }

    win.set_graph_path(v.graph_path().as_str().into());
    win.set_graph_cur(if n > 0 { v.list_ply(s.cur).min(n) as f32 / n as f32 } else { 0.0 });

    let head = match s.cur {
        Cursor::Main(0) => "Start of the game".to_string(),
        Cursor::Main(p) => {
            let m = &v.moves[p - 1];
            format!("After {}{}{}   {}", model::fnum(m), m.san, m.mark, m.eval)
        }
        Cursor::Var(p, k) => {
            let m = &v.moves[p - 1];
            format!("Better line instead of {}{}{}, move {k}", model::fnum(m), m.san, m.mark)
        }
        Cursor::Own(k) => match v.own.as_ref() {
            Some(o) => format!("Your own line, move {k}: {}", o.texts[k - 1]),
            None => String::new(),
        },
    };
    win.set_head(head.as_str().into());
    let pad = a.pad_prompts();
    win.set_hint(
        if s.cursor.is_some() {
            if pad { "Square cursor: the D-pad moves it, A picks; X or B ends" } else { "Square cursor: arrows move it, Enter picks; M or Esc ends" }
        } else if s.sel.is_some() {
            if pad { "Move the square cursor to a marked square and press A to play there" } else { "Click a marked square to play there" }
        } else if !s.status.is_empty() {
            s.status.as_str()
        } else if pad {
            "X: the square cursor for your own move. Y: engine move, left stick press: auto-play. D-pad left / right: step"
        } else {
            "Click a piece to try your own move. E: engine move, A: auto-play, L: explain the engine's lines"
        }
        .into(),
    );
    win.set_auto_on(s.auto);
    win.set_strength(strength_index(s.nodes) as i32);
    win.set_engine_busy(s.engine_busy());
    win.set_cursor_on(s.cursor.is_some());
    match s.explain.as_ref().filter(|e| e.at == s.cur) {
        Some(e) => win.set_comment(e.text().as_str().into()),
        None => win.set_comment(v.comment(s.cur).as_str().into()),
    }
    win.set_at_start(s.cur == v.first());
    win.set_at_end(s.cur == v.last());
    win.set_can_enter(v.enter(s.cur) != s.cur);
    win.set_in_var(!matches!(s.cur, Cursor::Main(_)));

    let chip_rows = |texts: &[String], active: usize, click: bool| -> Vec<VChipRow> {
        texts
            .chunks(3)
            .enumerate()
            .map(|(r, ch)| VChipRow {
                chips: ModelRc::new(VecModel::from(
                    ch.iter()
                        .enumerate()
                        .map(|(j, t)| VChip { text: t.as_str().into(), k: if click { (r * 3 + j + 1) as i32 } else { 0 }, active: active == r * 3 + j + 1 })
                        .collect::<Vec<_>>(),
                )),
            })
            .collect()
    };
    if let (Cursor::Own(k), Some(o)) = (s.cur, v.own.as_ref()) {
        let from = match o.from {
            Cursor::Main(0) => "the start".to_string(),
            Cursor::Main(p) => format!("after {}{}", model::fnum(&v.moves[p - 1]), v.moves[p - 1].san),
            Cursor::Var(p, _) => format!("inside the better line instead of {}{}", model::fnum(&v.moves[p - 1]), v.moves[p - 1].san),
            Cursor::Own(_) => String::new(),
        };
        win.set_var_head(format!("Your own line from {from}").as_str().into());
        win.set_var_rows(ModelRc::new(VecModel::from(chip_rows(&o.texts, k, true))));
        return;
    }

    let (idx, active) = match s.cur {
        Cursor::Main(p) => (p, 0),
        Cursor::Var(p, k) => (p - 1, k),
        Cursor::Own(_) => (usize::MAX, 0),
    };
    let var = v.moves.get(idx).and_then(|m| m.var.as_ref().map(|x| (m, x)));
    match var {
        Some((m, x)) => {
            let extra = if x.selfcap { " (it holds a self-capture)" } else { "" };
            win.set_var_head(format!("Better line instead of {}{}{}{extra}", model::fnum(m), m.san, m.mark).as_str().into());
            let chips: Vec<VChipRow> = x
                .texts
                .chunks(3)
                .enumerate()
                .map(|(r, ch)| VChipRow {
                    chips: ModelRc::new(VecModel::from(
                        ch.iter().enumerate().map(|(j, t)| VChip { text: t.as_str().into(), k: (r * 3 + j + 1) as i32, active: active == r * 3 + j + 1 }).collect::<Vec<_>>(),
                    )),
                })
                .collect();
            win.set_var_rows(ModelRc::new(VecModel::from(chips)));
        }
        None => match v.engine_at(s.cur) {
            Some((line, eval)) => {
                win.set_var_head(format!("The engine's line here ({eval})").as_str().into());
                win.set_var_rows(ModelRc::new(VecModel::from(chip_rows(&line.texts, 0, false))));
            }
            None => {
                win.set_var_head("No better line here: the next move was the engine's choice or close to it.".into());
                win.set_var_rows(ModelRc::new(VecModel::from(Vec::<VChipRow>::new())));
            }
        },
    }
}

fn make_viewer(main: &MainWindow, st: &Rc<RefCell<App>>) -> GameViewerWindow {
    let win = GameViewerWindow::new().expect("game viewer window");
    win.on_size_key(crate::dialogs::size_keys(&win, main, st, crate::help::HelpWin::Viewer));
    win.on_help_key(crate::help::key_cb(main, st));
    crate::help::viewer_view::help_clicks(&win, crate::help::click_cb(main, st));
    macro_rules! hook {
        ($on:ident, |$a:ident $(, $arg:ident)*| $body:expr) => {{
            let (m, s) = (main.as_weak(), st.clone());
            win.$on(move |$($arg),*| {
                {
                    let mut $a = s.borrow_mut();
                    $body;
                }
                if let Some(m) = m.upgrade() {
                    post(&m, &s);
                }
            });
        }};
    }
    hook!(on_pick, |a, p| a.viewer_pick(p.max(0) as usize));
    hook!(on_pick_var, |a, k| a.viewer_pick_var(k.max(1) as usize));
    hook!(on_first, |a| a.viewer_first());
    hook!(on_back, |a| a.viewer_back());
    hook!(on_next, |a| a.viewer_next());
    hook!(on_last, |a| a.viewer_last());
    hook!(on_enter, |a| a.viewer_enter());
    hook!(on_leave, |a| a.viewer_leave());
    hook!(on_flip, |a| a.flip());
    hook!(on_prev_marked, |a| a.viewer_prev_marked());
    hook!(on_next_marked, |a| a.viewer_next_marked());
    hook!(on_graph_clicked, |a, x, w| a.viewer_graph(x, w));
    hook!(on_pick_line, |a, p| a.viewer_pick_line(p.max(1) as usize));
    hook!(on_pick_own, |a| a.viewer_pick_own());
    hook!(on_square, |a, c| a.viewer_square(c.clamp(0, 63) as usize));
    hook!(on_cursor_toggle, |a| a.viewer_cursor_toggle());
    hook!(on_cursor_step, |a, dc, dr| a.viewer_cursor_step(dc, dr));
    hook!(on_cursor_pick, |a| a.viewer_cursor_pick());
    hook!(on_close, |a| a.close_viewer());
    hook!(on_engine_move, |a| a.viewer_engine_move());
    hook!(on_auto_toggle, |a| a.viewer_auto_toggle());
    hook!(on_explain, |a| a.viewer_explain());
    hook!(on_save_lines, |a| a.viewer_save());
    hook!(on_strength_picked, |a, i| a.set_viewer_strength(i.max(0) as usize));
    {
        use iq_common::files::Event;
        use iq_ui::filebrowser::event_for;
        hook!(on_fb_select, |a, i| a.fb_event(event_for("select", i)));
        hook!(on_fb_open_row, |a, i| a.fb_event(event_for("open", i)));
        hook!(on_fb_place, |a, i| a.fb_event(event_for("place", i)));
        hook!(on_fb_up, |a| a.fb_event(Event::Up));
        hook!(on_fb_navigate, |a, n| a.fb_event(Event::Navigate(n)));
        hook!(on_fb_activate, |a| a.fb_event(Event::Activate));
        hook!(on_fb_choose, |a| a.fb_event(Event::Accept));
        hook!(on_fb_name_edited, |a, t| a.fb_event(Event::NameEdited(t.to_string())));
        hook!(on_fb_confirm_yes, |a| a.fb_event(Event::ConfirmYes));
        hook!(on_fb_confirm_no, |a| a.fb_event(Event::ConfirmNo));
        hook!(on_fb_cancel, |a| {
            a.dialog = 0;
            a.fb_close()
        });
        hook!(on_fb_lines_toggled, |a| {
            a.save_lines = !a.save_lines;
            a.fb_dirty = true
        });
    }
    let (m, s) = (main.as_weak(), st.clone());
    win.window().on_close_requested(move || {
        if m.upgrade().is_some() {
            s.borrow_mut().close_viewer();
        }
        slint::CloseRequestResponse::HideWindow
    });
    win
}

pub fn sync_viewer(main: &MainWindow, st: &Rc<RefCell<App>>) {
    let (show, hide) = {
        let mut a = st.borrow_mut();
        let changed = a.dlg.viewer.as_ref().is_some_and(|s| s.v.len() != a.game.history.len() || s.v.moves.iter().zip(&a.game.history).any(|(m, h)| m.uci != uci_of(&h.m)));
        if changed {
            a.dlg.viewer = None;
            a.dlg.hide_viewer = true;
            a.viewer_fb_away();
        }
        (std::mem::take(&mut a.dlg.show_viewer), std::mem::take(&mut a.dlg.hide_viewer))
    };
    VW.with(|w| {
        let mut w = w.borrow_mut();
        if show && w.is_none() {
            *w = Some(make_viewer(main, st));
        }
        if let Some(win) = w.as_ref() {
            fill_viewer(win, &st.borrow());
            if show {
                let _ = win.show();
            }
            if hide {
                let _ = win.hide();
            }
            crate::dialogs::follow_zoom(st, win.window());
        }
    });
}

fn who(cfg: &iq_llm::Config) -> String {
    match cfg.current_backend() {
        iq_llm::Backend::Local => format!("local language model ({})", cfg.base_url),
        iq_llm::Backend::Online => "online model".into(),
        iq_llm::Backend::None => "no language model".into(),
    }
}
