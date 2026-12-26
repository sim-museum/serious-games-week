// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod aids;
pub mod table_aids;
pub mod dialogs;
pub mod viewer;
mod fake_llm;
pub mod analysis_engine;
pub mod clock;
pub mod netplay;
pub mod left;
pub mod settings;
pub mod play;
pub mod tourney;
pub mod shot;
pub mod board3d;
pub mod together_ui;
pub mod watch;
pub mod host_watch;
pub mod legacy;
pub mod mentor;
pub mod padnav;
pub mod help;
pub mod padlayer;
pub mod colscroll;
pub mod analog;
pub mod analog_live;

slint::include_modules!();

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use clock::{Clock, PRESETS};
use iq_common::palette::{self, Command, MenuNode, Palette, PaletteEvent, PaletteKey};
use iq_sgwplay::controls::Controls;
use iq_common::zoom::{Effect, NumpadZoom, Pane, Screen};
use iq_ui::{KeyOptions, key_input, palette_rows, palette_selected};
use kramnik::personalities::Personality;
use kramnik::rating::Profile;
use kramnik::uci_engine::EngineEnv;
use kramnik::{Color, Game, Kind, Mode, Move, Over, load_pgn, sqname};
use netplay::Net;
use play::{Chooser, Confirm, Engine, Msg, Rated, Wake};
use tourney::{NewTourney, Tourney};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

const C_NEW: usize = 1;
const C_UNDO: usize = 2;
const C_FLIP: usize = 3;
const C_SAVE: usize = 4;
const C_LOAD: usize = 5;
const C_OFFER: usize = 6;
const C_RESIGN: usize = 7;
const C_FIRST: usize = 8;
const C_PREV: usize = 9;
const C_NEXT: usize = 10;
const C_LAST: usize = 11;
const C_CARD: usize = 12;
const C_ACCEPT: usize = 13;
const C_LEAVE: usize = 14;
const M_ANALYSIS: usize = 160;
const M_TARGETS: usize = 161;
const M_COACH: usize = 120;
const M_OVERLAY: [usize; 5] = [121, 122, 123, 150, 151];
const M_CUES: [usize; 3] = [124, 125, 126];
const M_ALERT: usize = 127;
const M_THRESHOLD: usize = 128;
const M_PAWNS: usize = 152;
const M_OTHER: usize = 153;
const M_ABOUT: usize = 170;
const M_HELP: usize = 173;
const M_MENTOR: usize = 171;
const M_MENTOR_COMMENT: usize = 172;
const M_2D: usize = 162;
const M_3D: usize = 163;
const M_TEXT_LARGER: usize = 164;
const M_TEXT_SMALLER: usize = 165;
const M_TEXT_NORMAL: usize = 166;
const M_FULL_SCREEN: usize = 167;
const M_WINDOW_SIZE: usize = 168;
const M_VIEWER: usize = 169;
const M_AIDS_RULE: usize = 190;
const M_WATCHER_CHAT: usize = 191;
pub const M_AIDS_USED: usize = 174;
pub const AIDS_USED_MENU: &str = "Aids &used (after the game)...";
const M_CONTROLS: [usize; 3] = [106, 107, 108];

pub struct App {
    pub game: Game,
    pub orient: Color,
    pub review: Option<usize>,
    pub kept_line: Option<(Option<String>, Vec<String>, kramnik::SideLine)>,
    pub loaded_notes: Option<(Option<String>, Vec<String>, kramnik::ViewerNotes)>,
    pub save_lines: bool,
    pub save_lines_offer: bool,
    pub fb_in_viewer: bool,
    pub viewer_nodes: u32,
    pub selected: Option<usize>,
    pub targets: Vec<Move>,
    pub show_targets: bool,
    pub text_zoom: iq_ui::textzoom::TextZoom,
    pub pane_font: f32,
    pub win_mode: iq_ui::winmode::WinMode,
    pub note: String,
    pub clock: Clock,
    pub preset: usize,
    pub handicap: [u32; 4],
    pub preset_before: usize,
    pub offer: Option<String>,
    pub pending: Vec<Move>,
    pub mode_sel: usize,
    pub side_sel: usize,
    pub env: EngineEnv,
    pub people: Vec<Personality>,
    pub field_people: Vec<Personality>,
    pub opp: usize,
    pub rated_box: bool,
    pub profile: Option<Profile>,
    pub profile_path: PathBuf,
    pub book_mem_path: Option<PathBuf>,
    pub rated: Option<Rated>,
    pub confirm: Option<Confirm>,
    pub chooser: Chooser,
    pub engine: Option<Engine>,
    pub engine_out: bool,
    pub wait_engine: bool,
    pub playing: Option<String>,
    pub token: Arc<AtomicU64>,
    pub thinking: bool,
    pub restarts: u32,
    pub first: Option<Option<(String, i32)>>,
    pub first_game: bool,
    pub engine_moves: u32,
    pub book_moves: u32,
    pub pending_note: String,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    pub wake: Option<Wake>,
    pub net: Option<Net>,
    pub left: Option<iq_lobby::left::Leaving>,
    pub left_note: Option<left::LeftNote>,
    pub tourney: Option<Tourney>,
    pub tourney_open: bool,
    pub aids: aids::Aids,
    pub dlg: dialogs::Dialogs,
    pub settings: settings::Settings,
    pub settings_path: Option<PathBuf>,
    pub settings_saved: String,
    pub tourney_game: Option<(String, String)>,
    pub ntour: NewTourney,
    pub net_form: NetForm,
    pub scene: board3d::Scene,
    pub mentor: mentor::Mentor,
    zoom: NumpadZoom,
    palette: Option<Palette>,
    press: Option<usize>,
    pub together: kramnik::together::Together,
    pub pad_source: Box<dyn iq_sgwplay::pads::PadSource>,
    pub pad_list: Vec<iq_sgwplay::pads::PadInfo>,
    pub pad_key_shown: bool,
    pub controls: iq_sgwplay::controls::Controls,
    pub follow: iq_pad::hints::Follow,
    pub controls_strict: bool,
    pub controls_saved: iq_sgwplay::controls::Controls,
    pub pad_grid_hint: String,
    pub pad_key_last: String,
    pub children: Vec<std::process::Child>,
    pub spawn_children: bool,
    pub child: bool,
    pub add_target: Option<(String, i64, String)>,
    pub added_devices: Vec<String>,
    pub added_envs: Vec<Vec<(String, String)>>,
    pub seat_menu: Option<String>,
    pub old_net_dialogs: bool,
    pub started_players: Vec<(iq_sgwplay::seats::Seat, String, i64, String)>,
    pub screen_wanted: Option<i64>,
    pub pad_owners: iq_pad::seat::PadOwners,
    pub keys_off: bool,
    pub seat_title: String,
    pub seat_colour: String,
    pub peer_colour: String,
    pub board_names: String,
    pub aids_seen: Vec<String>,
    pub aid_board: iq_common::aids::AidBoard,
    pub aid_ply: usize,
    pub aid_moves: Vec<(usize, String)>,
    pub aids_last: Option<Vec<String>>,
    pub aids_rule_off: bool,
    pub aids_rule_known: bool,
    pub aids_rule_kept: Option<(aids::AidChoices, bool)>,
    pub aids_kept: Option<crate::aids::AidChoices>,
    pub targets_kept: Option<bool>,
    pub two_players: bool,
    pub typed_names: Vec<(i64, String)>,
    pub lobby: Option<iq_sgwplay::lobby::LobbyModel>,
    pub lobby_browser: Option<iq_sgwplay::browser::Browser>,
    pub lan_browser: bool,
    pub announce: bool,
    pub announcer: kramnik::together::LanAnnouncer,
    pb: (bool, bool),
    last_right: Option<Instant>,
    pub pad_cursor: Option<(usize, bool)>,
    pub pad_queue: Vec<(String, String, bool)>,
    pub pads: Vec<(String, iq_pad::screen::Dispatcher)>,
    pub pad_rings: Vec<iq_ui::pad::RingView>,
    pub confirm_btn: usize,
    pub card_open: bool,
    pub help: iq_help::Help,
    pub help_win: help::HelpWin,
    pub who_held: bool,
    pub who_until: Option<Instant>,
    pub about_open: bool,
    pub lbrb: (Option<Instant>, Option<Instant>),
    pub dialog: u8,
    dialog_error: String,
    dialog_path: String,
    fb: Option<iq_common::files::FileBrowser>,
    fb_dirty: bool,
    recent_dirs: Vec<PathBuf>,
    pub analog: Option<analog_live::AnalogChess>,
    t0: Instant,
}

#[derive(Clone, Debug)]
pub struct NetForm {
    pub name: String,
    pub address: String,
    pub port: String,
    pub password: String,
    pub colour: usize,
}

fn idx(c: Color) -> usize {
    if c == Color::W { 0 } else { 1 }
}

fn side_name(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

fn piece_no(p: kramnik::Piece) -> i32 {
    let k = match p.kind {
        Kind::P => 0,
        Kind::N => 1,
        Kind::B => 2,
        Kind::R => 3,
        Kind::Q => 4,
        Kind::K => 5,
    };
    1 + k + if p.color == Color::B { 6 } else { 0 }
}

fn sq_of_cell(orient: Color, i: usize) -> usize {
    if orient == Color::W { i } else { 63 - i }
}

fn today_and_time() -> (String, String) {
    let [y, m, d, hh, mm, _] = iq_common::localtime::local_now();
    (format!("{y:04}.{m:02}.{d:02}"), format!("{y:04}{m:02}{d:02}_{hh:02}{mm:02}"))
}

fn pgn_dir() -> String {
    match std::env::var("KRAMNIK_PGN_DIR") {
        Ok(d) if !d.is_empty() => d,
        _ => iq_common::files::ensure_player_dir("Kramnik Chess").display().to_string(),
    }
}

impl App {
    pub fn new() -> App {
        let (tx, rx) = channel();
        let mut a = App {
            game: Game::new(Mode::Human, Color::W),
            orient: Color::W,
            review: None,
            kept_line: None,
            loaded_notes: None,
            save_lines: false,
            save_lines_offer: false,
            fb_in_viewer: false,
            viewer_nodes: viewer::ENGINE_NODES,
            selected: None,
            targets: vec![],
            show_targets: false,
            text_zoom: iq_ui::textzoom::TextZoom::load("kramnik", (840.0, 420.0)),
            pane_font: iq_ui::textzoom::load_view(PANE_TEXT_VIEW, PANE_TEXT_MIN, PANE_TEXT_MAX).unwrap_or(1.0),
            win_mode: iq_ui::winmode::WinMode::load("kramnik"),
            note: String::new(),
            clock: Clock::new(clock::Control::Untimed),
            preset: clock::DEFAULT_PRESET,
            handicap: [10, 3, 5, 3],
            preset_before: clock::DEFAULT_PRESET,
            offer: None,
            pending: vec![],
            mode_sel: 1,
            side_sel: 0,
            env: EngineEnv::new(PathBuf::from("kramnikChess-not-configured")),
            people: vec![],
            field_people: vec![],
            opp: 0,
            rated_box: false,
            profile: None,
            profile_path: std::env::temp_dir().join("kramnik_ui_unconfigured").join("profile.json"),
            book_mem_path: None,
            rated: None,
            confirm: None,
            chooser: Chooser::new(),
            engine: None,
            engine_out: false,
            wait_engine: false,
            playing: None,
            token: Arc::new(AtomicU64::new(1)),
            thinking: false,
            restarts: 0,
            first: None,
            first_game: false,
            engine_moves: 0,
            book_moves: 0,
            pending_note: String::new(),
            tx,
            rx,
            wake: None,
            net: None,
            left: None,
            left_note: None,
            tourney: None,
            tourney_open: false,
            aids: aids::Aids::new(),
            dlg: dialogs::Dialogs::default(),
            settings: settings::Settings::new(),
            settings_path: None,
            settings_saved: String::new(),
            tourney_game: None,
            ntour: NewTourney::new(1400),
            net_form: NetForm { name: play::player_name(), address: "127.0.0.1".into(), port: kramnik::net::DEFAULT_PORT.to_string(), password: String::new(), colour: 0 },
            scene: board3d::Scene::new(),
            mentor: mentor::Mentor::default(),
            zoom: NumpadZoom::new(true),
            palette: None,
            press: None,
            together: kramnik::together::Together::new(),
            pad_source: Box::new(iq_sgwplay::pads::InjectedPads::new()),
            pad_list: vec![],
            pad_key_shown: false,
            controls: iq_sgwplay::controls::Controls::Auto,
            follow: iq_pad::hints::Follow::last_used(iq_pad::InputKind::KeyboardMouse),
            controls_strict: false,
            controls_saved: iq_sgwplay::controls::Controls::Auto,
            pad_grid_hint: String::new(),
            pad_key_last: String::new(),
            children: vec![],
            spawn_children: false,
            child: false,
            add_target: None,
            added_devices: vec![],
            added_envs: vec![],
            seat_menu: None,
            old_net_dialogs: false,
            started_players: vec![],
            screen_wanted: None,
            pad_owners: Default::default(),
            keys_off: false,
            seat_title: String::new(),
            seat_colour: String::new(),
            peer_colour: String::new(),
            board_names: String::new(),
            aids_seen: vec![],
            aid_board: iq_common::aids::AidBoard::new(&table_aids::CHESS_AIDS),
            aid_ply: 0,
            aid_moves: vec![],
            aids_last: None,
            aids_rule_off: false,
            aids_rule_known: false,
            aids_rule_kept: None,
            aids_kept: None,
            targets_kept: None,
            two_players: false,
            typed_names: vec![],
            lobby: None,
            lobby_browser: None,
            lan_browser: false,
            announce: false,
            announcer: kramnik::together::LanAnnouncer::new(),
            pb: (false, false),
            last_right: None,
            pad_cursor: None,
            pad_queue: vec![],
            pads: vec![],
            pad_rings: vec![],
            confirm_btn: 0,
            card_open: false,
            help: help::new_help(),
            help_win: help::HelpWin::Main,
            who_held: false,
            who_until: None,
            about_open: false,
            lbrb: (None, None),
            dialog: 0,
            dialog_error: String::new(),
            dialog_path: String::new(),
            fb: None,
            fb_dirty: false,
            recent_dirs: Vec::new(),
            analog: None,
            t0: Instant::now(),
        };
        a.start_fresh();
        a.two_players = false;
        a.multiplayer_aids_back();
        a
    }

    pub fn set_data_dir(&mut self, dir: &std::path::Path) {
        self.profile_path = dir.join("profile.json");
        self.load_profile();
    }

    pub fn use_real_paths(&mut self) {
        self.profile_path = kramnik::rating::profile_path();
        self.book_mem_path = Some(kramnik::ai::mem_path());
        self.load_profile();
    }

    pub fn now_ms(&self) -> f64 {
        self.now()
    }

    fn now(&self) -> f64 {
        self.t0.elapsed().as_secs_f64() * 1000.0
    }

    fn study_board(&mut self) {
        self.two_players = false;
        if self.net.is_none() && !self.shared_screen() {
            self.multiplayer_aids_back();
        }
    }

    pub fn set_fen(&mut self, fen: &str) -> Result<(), String> {
        let (board, turn, ep, _, _) = kramnik::from_fen(fen)?;
        self.start_fresh();
        self.game = Game::from_position(Mode::Human, Color::W, board, turn, ep);
        self.study_board();
        Ok(())
    }

    pub fn play(&mut self, m: Move) {
        self.play_inner(m, false);
    }

    pub(crate) fn play_inner(&mut self, m: Move, remote: bool) {
        if !remote && self.left.is_some() && self.game.mode == Mode::Net {
            return;
        }
        if !remote && self.watching() {
            self.note = crate::watch::NO_MOVE.into();
            return;
        }
        self.offer = None;
        self.note.clear();
        self.pending.clear();
        let mover = idx(self.game.turn);
        let san = self.game.do_move(m);
        let now = self.now();
        if self.game.over.is_some() {
            self.clock.stop(now);
        } else {
            self.clock.moved(mover, now);
        }
        self.selected = None;
        self.targets.clear();
        if let (Some(n), false) = (&self.net, remote) {
            let left = self.clock.remaining(mover, now);
            n.link.send_move_clocked(self.game.history.len() as i64 - 1, &san, left);
        }
        self.settle();
        self.maybe_ai();
    }

    pub fn set_board_style(&mut self, three_d: bool) {
        self.scene.on = three_d;
        self.scene.dirty = true;
    }

    pub fn pad_cursor_cell(&self) -> Option<(usize, bool)> {
        self.pad_cursor.map(|(sq, live)| (if self.orient == Color::W { sq } else { 63 - sq }, live))
    }

    pub fn pointer3d(&mut self, kind: i32, button: i32, x: f32, y: f32, w: f32, h: f32) {
        if self.keys_off && button == 0 && kind != 2 {
            return;
        }
        match (kind, button) {
            (0, 0) => {
                self.pb.0 = true;
                if let Some(sq) = self.scene.press(x, y, w, h) {
                    self.click_square_by(sq, None);
                    let sel = self.selected == Some(sq);
                    self.scene.keep_carry(sel);
                } else {
                    self.scene.keep_carry(false);
                }
            }
            (0, 1) => {
                self.pb.1 = true;
                let now = Instant::now();
                if self.last_right.is_some_and(|t| now.duration_since(t).as_millis() < 400) {
                    self.scene.reset_view();
                    self.last_right = None;
                } else {
                    self.last_right = Some(now);
                }
                self.scene.right_press(x, y);
            }
            (1, 0) => {
                self.pb.0 = false;
                if let Some((from, to)) = self.scene.release(x, y, w, h) {
                    if self.selected == Some(from) && self.targets.iter().any(|m| m.to as usize == to) {
                        self.click_square_by(to, None);
                    } else {
                        self.scene.cancel_drop();
                    }
                }
            }
            (1, 1) => {
                self.pb.1 = false;
                self.scene.right_release();
            }
            (2, _) => self.scene.mouse_move(x, y, w, h, self.pb.0, self.pb.1),
            _ => {}
        }
    }

    pub fn click_square(&mut self, i: usize) {
        if self.watching() {
            self.note = crate::watch::NO_MOVE.into();
            return;
        }
        let g = &self.game;
        if self.review.is_some() || !g.local_to_move() || !self.pending.is_empty() {
            return;
        }
        if self.selected.is_some() {
            let mut hits: Vec<Move> = self.targets.iter().copied().filter(|m| m.to as usize == i).collect();
            if !hits.is_empty() {
                if hits.len() > 1 && hits[0].promo.is_some() {
                    let order = |m: &Move| match m.promo {
                        Some(Kind::Q) => 0,
                        Some(Kind::R) => 1,
                        Some(Kind::B) => 2,
                        _ => 3,
                    };
                    hits.sort_by_key(order);
                    self.pending = hits;
                } else {
                    self.try_move(hits[0]);
                }
                return;
            }
        }
        match g.board[i] {
            Some(p) if p.color == g.turn => {
                self.selected = Some(i);
                self.targets = g.legal().into_iter().filter(|m| m.frm as usize == i).collect();
            }
            _ => {
                self.selected = None;
                self.targets.clear();
            }
        }
    }

    pub fn undo(&mut self) {
        if self.net.is_some() || self.game.history.is_empty() {
            return;
        }
        if self.rated_in_progress() {
            self.note = "No take-backs in a rated game.".into();
            return;
        }
        self.bump_token();
        if self.game.undo() {
            self.review = None;
            self.selected = None;
            self.targets.clear();
            self.offer = None;
            self.pending.clear();
            if self.game.mode == Mode::SelfPlay {
                self.note = "Self-play paused — press ⏭ to resume.".into();
            }
        }
    }

    pub fn flip(&mut self) {
        self.orient = self.orient.opp();
    }

    pub fn go_to(&mut self, ply: usize) {
        self.review = if ply >= self.game.history.len() { None } else { Some(ply) };
        self.selected = None;
        self.targets.clear();
        self.pending.clear();
        if self.review.is_none() {
            self.maybe_ai();
        }
    }

    pub fn nav(&mut self, d: i32) {
        let n = self.game.history.len();
        let cur = self.review.unwrap_or(n);
        let to = match d {
            -2 => 0,
            2 => n,
            _ => (cur as i32 + d).clamp(0, n as i32) as usize,
        };
        self.go_to(to);
    }

    pub fn offer_draw(&mut self) {
        if self.game.over.is_some() || self.review.is_some() {
            return;
        }
        if self.watching() {
            self.note = crate::watch::NO_MOVE.into();
            return;
        }
        match self.game.mode {
            Mode::SelfPlay => self.note = "You are only watching — they decide.".into(),
            Mode::Human => self.offer = Some(format!("{} offers a draw.", side_name(self.game.turn))),
            Mode::Net => {
                if let Some(n) = &self.net {
                    if n.connected {
                        n.link.send_simple("draw_offer");
                        self.note = format!("Draw offered — waiting for {}.", self.peer_name());
                    }
                }
            }
            Mode::Ai => {
                let ply = self.game.history.len() as i64;
                if self.game.turn != self.game.human || self.game.ai.p_offer_pending {
                } else if ply - self.game.ai.p_offer_last_ply < 12 {
                    self.note = "Too soon to offer again.".into();
                } else {
                    self.game.ai.p_offer_pending = true;
                    self.game.ai.p_offer_last_ply = ply;
                    self.note = format!("Draw offered — make your move; {} will answer with theirs.", self.opp_name());
                }
            }
        }
    }

    pub fn accept_draw(&mut self) {
        if self.game.over.is_some() || self.offer.is_none() {
            self.offer = None;
            return;
        }
        self.bump_token();
        if let (Some(n), Mode::Net) = (&self.net, self.game.mode) {
            n.link.send_simple("draw_accept");
        }
        self.game.over = Some(Over::Draw { reason: "by agreement" });
        let now = self.now();
        self.clock.stop(now);
        self.offer = None;
        self.settle();
    }

    pub fn decline_draw(&mut self) {
        if let (Some(n), Mode::Net) = (&self.net, self.game.mode) {
            n.link.send_simple("draw_decline");
        }
        self.offer = None;
    }

    pub fn request_resign(&mut self) {
        if self.game.over.is_some() || self.review.is_some() {
            return;
        }
        if self.game.mode == Mode::SelfPlay {
            self.note = "You are only watching — they decide.".into();
            return;
        }
        self.confirm = Some(Confirm::Resign);
        self.dialog = 4;
    }

    pub fn resign(&mut self) {
        if self.game.over.is_some() || self.review.is_some() {
            return;
        }
        if self.watching() {
            self.note = crate::watch::NO_MOVE.into();
            return;
        }
        if self.game.mode == Mode::SelfPlay {
            self.note = "You are only watching — they decide.".into();
            return;
        }
        let loser = if self.game.mode == Mode::Human { self.game.turn } else { self.game.human };
        self.bump_token();
        if let (Some(n), Mode::Net) = (&self.net, self.game.mode) {
            n.link.send_simple("resign");
        }
        self.game.over = Some(Over::Resign { winner: loser.opp() });
        self.game.ai.p_offer_pending = false;
        self.offer = None;
        let now = self.now();
        self.clock.stop(now);
        self.settle();
    }

    pub fn tick(&mut self) {
        thread_local! {
            static AWAKE: std::cell::RefCell<iq_common::awake::AwakeWhile> = std::cell::RefCell::new(Default::default());
        }
        let on = self.net_game_on();
        AWAKE.with(|w| w.borrow_mut().set(on, "A game of Kramnik Chess is being played"));
        let now = self.now();
        if !self.clock.timed() {
            return;
        }
        if self.game.over.is_none() && self.game.mode == Mode::Ai {
            if self.dialog != 0 {
                self.clock.pause(now);
            } else {
                self.clock.resume(now);
            }
        }
        let net_game = self.game.mode == Mode::Net && self.net.is_some();
        if net_game && (self.watching() || self.clock.running() != Some(idx(self.game.human))) {
            return;
        }
        if let Some(c) = self.clock.check_flag(now) {
            if self.game.over.is_none() {
                if net_game {
                    if let Some(n) = &self.net {
                        n.link.send_simple("timeout");
                    }
                }
                self.flag_fell(c, now);
            }
        }
    }

    pub fn flag_fell(&mut self, c: usize, now: f64) {
        let winner = if c == 0 { Color::B } else { Color::W };
        let pieces: Vec<Kind> = self.game.board.iter().flatten().filter(|p| p.color == winner && p.kind != Kind::K).map(|p| p.kind).collect();
        let cannot_mate = pieces.is_empty() || (pieces.len() == 1 && matches!(pieces[0], Kind::N | Kind::B));
        self.game.over = Some(if cannot_mate { Over::Draw { reason: flag_fall_draw(winner, pieces.first().copied()) } } else { Over::Time { winner } });
        self.clock.stop(now);
        self.bump_token();
        self.settle();
    }

    pub fn play_token(&mut self, tok: &str) -> bool {
        let legal = self.game.legal();
        let by_coords = (tok.len() >= 4 && tok.is_char_boundary(4))
            .then(|| {
                let promo = tok[4..].chars().next().map(|c| c.to_ascii_lowercase());
                legal.iter().copied().find(|m| {
                    format!("{}{}", sqname(m.frm as usize), sqname(m.to as usize)) == tok[..4]
                        && match (m.promo, promo) {
                            (None, _) => true,
                            (Some(k), Some(c)) => k.ch().to_ascii_lowercase() == c,
                            (Some(k), None) => k == Kind::Q,
                        }
                })
            })
            .flatten();
        match by_coords.or_else(|| self.game.move_from_san(tok)) {
            Some(m) => {
                self.play(m);
                true
            }
            None => false,
        }
    }

    pub fn save_pgn_text(&self) -> String {
        self.pgn_out(None)
    }

    pub fn save_pgn_lines_text(&self) -> Option<String> {
        let v = self.lines_viewer()?;
        Some(self.pgn_out(Some(&v.notes())))
    }

    pub fn lines_viewer(&self) -> Option<kramnik::viewer::Viewer> {
        let fits = |v: &kramnik::viewer::Viewer| v.moves.len() == self.game.history.len() && v.moves.iter().zip(&self.game.history).all(|(m, h)| m.uci == kramnik::uci_of(&h.m));
        if let Some(s) = self.dlg.viewer.as_ref().filter(|s| fits(&s.v)) {
            return Some(s.v.clone());
        }
        let mut v = match self.dlg.post.as_ref().and_then(|p| p.facts.as_ref()).filter(|f| viewer::facts_fit(f, &self.game)) {
            Some(f) => kramnik::viewer::build(f),
            None => kramnik::viewer::from_notes(&self.game, self.loaded_notes_fit()?),
        };
        if !fits(&v) {
            return None;
        }
        if let Some(l) = self.kept_line_fits() {
            v.restore_line(l);
        }
        Some(v)
    }

    pub fn loaded_notes_fit(&self) -> Option<&kramnik::ViewerNotes> {
        let (start, main, n) = self.loaded_notes.as_ref()?;
        let now: Vec<String> = self.game.history.iter().map(|h| kramnik::uci_of(&h.m)).collect();
        (*start == self.game.start_fen() && *main == now).then_some(n)
    }

    fn pgn_out(&self, lines: Option<&kramnik::ViewerNotes>) -> String {
        let live = self.dlg.viewer.as_ref().map(|s| s.v.side_line());
        let line = match live {
            Some(l) => l,
            None => self.kept_line_fits().cloned(),
        };
        let date = today_and_time().0;
        if let Some(n) = lines {
            let hc = clock::handicap_line(self.clock.sides);
            let (mut head, notes) = match self.aids_used() {
                Some(u) => (vec![u.text()], u.moves.iter().filter_map(|(p, _)| u.mark(*p).map(|m| (*p, m))).collect::<Vec<_>>()),
                None => (vec![], vec![]),
            };
            head.extend(hc);
            head.retain(|t| !t.is_empty());
            let pgn = self.game.pgn_with_notes("White", "Black", "local", &date, n, &head, &notes);
            return with_pgn_tags(&pgn, &clock::handicap_tags(self.clock.sides));
        }
        let hc = clock::handicap_line(self.clock.sides);
        let pgn = match self.aids_used() {
            Some(u) => {
                let mut head = vec![u.text()];
                head.extend(hc.clone());
                head.retain(|t| !t.is_empty());
                let notes: Vec<(usize, String)> = u.moves.iter().filter_map(|(p, _)| u.mark(*p).map(|m| (*p, m))).collect();
                self.game.pgn_noted("White", "Black", "local", &date, line.as_ref(), &head, &notes)
            }
            None if hc.is_some() => {
                let head: Vec<String> = hc.clone().into_iter().collect();
                self.game.pgn_noted("White", "Black", "local", &date, line.as_ref(), &head, &[])
            }
            None => self.game.pgn_with_line("White", "Black", "local", &date, line.as_ref()),
        };
        with_pgn_tags(&pgn, &clock::handicap_tags(self.clock.sides))
    }

    pub fn kept_line_fits(&self) -> Option<&kramnik::SideLine> {
        let (start, main, l) = self.kept_line.as_ref()?;
        let now: Vec<String> = self.game.history.iter().map(|h| kramnik::uci_of(&h.m)).collect();
        (*start == self.game.start_fen() && l.ply <= now.len() && main.len() >= l.ply && now[..l.ply] == main[..l.ply]).then_some(l)
    }

    pub(crate) fn keep_line(&mut self, l: Option<kramnik::SideLine>) {
        let main = self.game.history.iter().map(|h| kramnik::uci_of(&h.m)).collect();
        self.kept_line = l.map(|l| (self.game.start_fen(), main, l));
    }

    pub fn load_pgn_text(&mut self, text: &str) -> Option<String> {
        let (mut g, bad) = load_pgn(text, None);
        g.mode = Mode::Human;
        self.bump_token();
        let line = kramnik::pgn_side_line(text, &g);
        let notes = kramnik::pgn_viewer_notes(text, &g);
        self.loaded_notes = notes.has_work().then(|| (g.start_fen(), g.history.iter().map(|h| kramnik::uci_of(&h.m)).collect(), notes));
        self.game = g;
        self.keep_line(line);
        self.study_board();
        self.review = None;
        self.orient = Color::W;
        self.selected = None;
        self.targets.clear();
        self.offer = None;
        self.pending.clear();
        let now = self.now();
        self.clock.stop(now);
        bad
    }

    pub fn menu_bar(&self) -> Vec<MenuNode> {
        fn off(id: usize, text: &str, key: &str) -> MenuNode {
            MenuNode { enabled: false, ..MenuNode::item(id, text, key) }
        }
        let mut targets = MenuNode::item(M_TARGETS, "Show where a &piece can go", "");
        targets.checked = Some(self.show_targets);
        let mut analysis = MenuNode::item(M_ANALYSIS, "&Analysis (the right-hand column)", "F4");
        analysis.checked = Some(self.aids.visible);
        let mut d2 = MenuNode::item(M_2D, "&2D board", "");
        d2.checked = Some(!self.scene.on);
        let mut d3 = MenuNode::item(M_3D, "&3D board (wooden set)", "");
        d3.checked = Some(self.scene.on);
        vec![
            MenuNode::menu(
                "&Players",
                vec![
                    MenuNode { enabled: self.net.is_none(), ..MenuNode::item(101, "&Who is playing (pads, monitors)...", "Ctrl+L") },
                    MenuNode { enabled: self.net.is_none(), ..MenuNode::item(102, "&Host a game...", "") },
                    MenuNode { enabled: self.net.is_none(), ..MenuNode::item(103, "&Join a game...", "") },
                    MenuNode { enabled: self.net.is_some(), ..MenuNode::item(104, "&Leave the network game", "") },
                    MenuNode {
                        enabled: self.net.as_ref().is_some_and(|n| n.is_host),
                        checked: Some(self.watcher_chat_on()),
                        ..MenuNode::item(M_WATCHER_CHAT, "Watchers may &chat", "")
                    },
                    MenuNode::sep(),
                    MenuNode { enabled: self.net.is_none(), ..MenuNode::item(105, "Real board with the t&able camera...", "") },
                    MenuNode::sep(),
                    MenuNode { checked: Some(self.controls == Controls::Keyboard), ..MenuNode::item(M_CONTROLS[0], "Play with the &keyboard and mouse (no gamepad hints)", "") },
                    MenuNode { checked: Some(self.controls == Controls::Pad), ..MenuNode::item(M_CONTROLS[1], "Play with a &gamepad", "") },
                    MenuNode { checked: Some(self.controls == Controls::Auto), ..MenuNode::item(M_CONTROLS[2], "Play with: a&utomatic (a gamepad while one is plugged in)", "") },
                ],
            ),
            MenuNode::menu("&Rating", vec![MenuNode::item(110, "Rating &history...", "")]),
            MenuNode::menu("&Coach", self.coach_menu()),
            MenuNode::menu(
                "&Tournament",
                vec![
                    MenuNode { enabled: !self.people.is_empty(), ..MenuNode::item(130, "&New tournament...", "") },
                    MenuNode::item(131, "&Resume the saved tournament", ""),
                    MenuNode { enabled: self.tourney.is_some(), ..MenuNode::item(132, "&Show the tournament window", "") },
                ],
            ),
            MenuNode::menu(
                "&Academy",
                vec![
                    MenuNode::item(140, "&Getting started: Kramnik Chess in five minutes...", ""),
                    MenuNode::item(141, "Kramnik &Academy: lessons on self-capture...", ""),
                    MenuNode::item(142, "Self-capture &puzzles...", ""),
                ],
            ),
            MenuNode::menu(
                "&View",
                vec![
                    analysis,
                    targets,
                    MenuNode { enabled: !self.game.history.is_empty(), ..MenuNode::item(M_VIEWER, "&Game viewer: step through this game with the engine...", "") },
                    MenuNode { enabled: self.aids_used_ready(), ..MenuNode::item(M_AIDS_USED, AIDS_USED_MENU, "") },
                    MenuNode::sep(),
                    d2,
                    d3,
                    MenuNode::sep(),
                    MenuNode::item(M_TEXT_LARGER, "&Larger text", "Ctrl++"),
                    MenuNode::item(M_TEXT_SMALLER, "&Smaller text", "Ctrl+-"),
                    MenuNode::item(M_TEXT_NORMAL, &format!("&Normal text size (now {:.0}%)", self.text_zoom.zoom * 100.0), "Ctrl+0"),
                    MenuNode::sep(),
                    MenuNode { checked: Some(self.win_mode.is_full), ..MenuNode::item(M_FULL_SCREEN, "&Full screen", "F11") },
                    MenuNode::item(M_WINDOW_SIZE, &format!("&Window size: {}", self.win_mode.size_text()), ""),
                ],
            ),
            MenuNode::menu("&Help", vec![MenuNode::item(M_HELP, "&Help: this screen", "F1"), MenuNode::item(M_ABOUT, "&About", "")]),
        ]
    }

    fn coach_menu(&self) -> Vec<MenuNode> {
        let chk = |id: usize, text: &str, key: &str, on: bool| {
            let mut n = MenuNode::item(id, text, key);
            n.checked = Some(on);
            n
        };
        let mut v = vec![chk(M_COACH, "&Self-capture chances and traps (KS-6)", "", self.aids.coach), MenuNode::sep()];
        for (i, (label, key)) in aids::OVERLAYS.iter().enumerate() {
            let _ = (label, key);
            let text = ["Board overlay o&ff", "Board: &danger zones", "Board: safe &zones", "Board: d&anger and safe zones", "Board: co&verage (yours green, theirs red, both amber)"][i].to_string();
            v.push(chk(M_OVERLAY[i], &text, "", self.aids.overlay == *key));
        }
        v.push(MenuNode::sep());
        let cue_text = ["Moves: &capture moves (and the defenders of attacked pieces)", "Moves: &pin and skewer moves", "Moves: chec&k and checkmate moves"];
        for (i, k) in kramnik::coach::CUES.iter().enumerate() {
            v.push(chk(M_CUES[i], cue_text[i], "", self.aids.cues.iter().any(|c| c == k)));
        }
        v.push(chk(M_PAWNS, "Pieces: &isolated and passed pawns (drawn faint)", "", self.aids.pawn_hints));
        v.push(chk(M_OTHER, "Show the move hints for the &other side", "Ctrl+Tab", self.aids.cue_other));
        v.push(chk(M_MENTOR, "The &Mentor's squares and arrows on the board", "", self.aids.mentor_board));
        v.push(chk(M_MENTOR_COMMENT, "The Mentor's opening comm&ent", "", self.aids.mentor_comment));
        v.push(MenuNode::sep());
        v.push(chk(M_ALERT, "&Blunder alert (offers a take-back)", "", self.aids.blunder_alert));
        if self.net.as_ref().is_some_and(|n| n.is_host) {
            v.push(MenuNode::sep());
            v.push(chk(M_AIDS_RULE, "Aids &allowed at this network table (untick: none for both players)", "", !self.aids_rule_off));
        }
        v.push(MenuNode::item(M_THRESHOLD, "Blunder alert &threshold...", ""));
        v
    }

    fn own_commands(&self) -> Vec<Command> {
        let mut v = vec![
            Command::new(C_NEW, "New game"),
            Command::new(C_UNDO, "Undo (take back a move)"),
            Command::new(C_FLIP, "Flip board"),
            Command::new(C_SAVE, "Save PGN"),
            Command::new(C_LOAD, "Load PGN"),
            Command::new(C_OFFER, "Offer draw"),
            Command::new(C_RESIGN, "Resign"),
            Command::new(C_FIRST, "First move"),
            Command::new(C_PREV, "Previous move"),
            Command::new(C_NEXT, "Next move"),
            Command::new(C_LAST, "Last move (back to the game)"),
        ];
        for c in &mut v {
            c.where_ = "Game".into();
        }
        v
    }

    pub fn menu_of_letter(&self, letter: &str) -> Option<usize> {
        let l = letter.to_lowercase();
        self.menu_bar().iter().filter(|t| t.submenu.is_some()).position(|t| palette::mnemonic_parts(&t.text).1.to_lowercase() == l)
    }

    pub fn menu_item_of_letter(&self, menu: usize, letter: &str) -> Option<usize> {
        let l = letter.to_lowercase();
        let bar = self.menu_bar();
        let top = bar.iter().filter(|t| t.submenu.is_some()).nth(menu)?;
        top.submenu.as_ref()?.iter().find(|n| !n.separator && n.enabled && palette::mnemonic_parts(&n.text).1.to_lowercase() == l).map(|n| n.id)
    }

    fn menu_defs(&self) -> Vec<MenuDef> {
        self.menu_bar()
            .iter()
            .filter_map(|top| {
                let items = top.submenu.as_ref()?;
                let mut y = 0.0f32;
                let rows: Vec<MenuEntry> = items
                    .iter()
                    .map(|n| {
                        let (h, step) = if n.separator { (1.0, 9.0) } else { (26.0, 26.0) };
                        let (pre, mn, post) = palette::mnemonic_parts(&n.text);
                        let e = MenuEntry {
                            id: n.id as i32,
                            text: palette::clean(&n.text).into(),
                            pre: pre.into(),
                            mn: mn.into(),
                            post: post.into(),
                            key: n.key.as_str().into(),
                            enabled: n.enabled,
                            checked: n.checked == Some(true),
                            separator: n.separator,
                            y: if n.separator { y + 4.0 } else { y },
                            h,
                        };
                        y += step;
                        e
                    })
                    .collect();
                let (pre, mn, post) = palette::mnemonic_parts(&top.text);
                Some(MenuDef {
                    title: palette::clean(&top.text).into(),
                    pre: pre.into(),
                    mn: mn.into(),
                    post: post.into(),
                    items: ModelRc::new(VecModel::from(rows)),
                    height: y + 8.0,
                })
            })
            .collect()
    }

    pub fn seat_entries(&self) -> Vec<Command> {
        let mut v = vec![Command::new(C_CARD, "Help (F1)")];
        let mut resign = Command::new(C_RESIGN, "Resign");
        let mut draw = Command::new(C_OFFER, "Offer draw");
        resign.enabled = self.game.over.is_none();
        draw.enabled = self.game.over.is_none();
        v.push(resign);
        v.push(draw);
        if self.offer.is_some() {
            v.push(Command::new(C_ACCEPT, "Accept the draw"));
        }
        if self.net.is_none() && !self.rated_in_progress() {
            v.push(Command::new(C_UNDO, "Take back a move"));
        }
        v.push(Command::new(C_FLIP, "Flip board"));
        v.push(Command::new(M_TEXT_LARGER, "Larger text"));
        v.push(Command::new(M_TEXT_SMALLER, "Smaller text"));
        v.push(Command::new(M_FULL_SCREEN, "Full screen or a window (F11)"));
        v.push(Command::new(C_LEAVE, "Leave this game"));
        for c in &mut v {
            c.where_ = "Your seat".into();
            c.own = true;
        }
        v
    }

    fn palette_entries(&self) -> Vec<Command> {
        if self.seat_menu.is_some() {
            return self.seat_entries();
        }
        palette::entries(self.own_commands(), palette::menu_commands(&self.menu_bar()))
    }

    fn status(&self) -> (String, String, bool, String, String) {
        let g = &self.game;
        if let Some(r) = self.review {
            return (
                "Reviewing".into(),
                String::new(),
                false,
                format!("after {r} of {} plies — step with the arrows, click a move, the last arrow returns to the game", g.history.len()),
                String::new(),
            );
        }
        if let Some(o) = &g.over {
            let (head, bold) = match o {
                Over::Mate { winner } => ("Checkmate — ".to_string(), format!("{} wins!", side_name(*winner))),
                Over::Time { winner } => {
                    (format!("{} ran out of time — ", side_name(winner.opp())), format!("{} wins!", side_name(*winner)))
                }
                Over::Resign { winner } => {
                    (format!("{} resigns — ", side_name(winner.opp())), format!("{} wins!", side_name(*winner)))
                }
                Over::Stalemate => ("Stalemate — ".to_string(), "draw.".to_string()),
                Over::Draw { reason } if reason.ends_with('.') => ("Draw: ".to_string(), reason.to_string()),
                Over::Draw { reason } => ("Draw — ".to_string(), format!("{reason}.")),
            };
            return (head, bold, false, String::new(), String::new());
        }
        let who = match g.mode {
            Mode::Ai if g.turn == g.human => " — your move".to_string(),
            Mode::Ai if self.thinking => " — thinking…".to_string(),
            Mode::Ai => format!(" — {} to move", self.opp_name()),
            Mode::SelfPlay if self.thinking => " — thinking…".to_string(),
            Mode::Net if self.watching() => format!(" — {} to move", self.net.as_ref().map(|n| n.watch.players[if g.turn == Color::W { 0 } else { 1 }].0.clone()).unwrap_or_default()),
            Mode::Net if g.turn == g.human => " — your move".to_string(),
            Mode::Net => format!(" — {} to move", self.peer_name()),
            _ => String::new(),
        };
        (
            format!("{} to move", side_name(g.turn)),
            String::new(),
            g.in_check(),
            "No castling · capturing your own pieces is allowed".into(),
            who,
        )
    }
}

impl App {
    pub fn open_chooser(&mut self) {
        if self.people.is_empty() {
            return;
        }
        self.chooser = Chooser::new();
        let keep = self.opp;
        self.chooser_refill(Some(keep));
        self.dialog = 3;
    }

    pub fn chooser_refill(&mut self, keep: Option<usize>) {
        let people = std::mem::take(&mut self.people);
        self.chooser.refill(&people, keep);
        self.people = people;
    }

    pub fn chooser_ok(&mut self) {
        if let Some(i) = self.chooser.sel {
            self.opp = i;
            self.first_game = false;
        }
        self.dialog = 0;
    }
}

impl Default for App {
    fn default() -> Self {
        App::new()
    }
}

pub(crate) fn keep_rows<T: Clone + PartialEq + 'static>(old: &ModelRc<T>, new: ModelRc<T>) -> ModelRc<T> {
    use slint::Model;
    if old.row_count() != new.row_count() {
        return new;
    }
    for i in 0..new.row_count() {
        let (o, n) = (old.row_data(i), new.row_data(i));
        if o != n {
            if let Some(n) = n {
                old.set_row_data(i, n);
            }
        }
    }
    old.clone()
}

fn set_ana_kept(win: &MainWindow, mut new: AnaState) {
    let old = win.get_ana();
    new.ticks = keep_rows(&old.ticks, new.ticks);
    new.book_rows = keep_rows(&old.book_rows, new.book_rows);
    new.dots = keep_rows(&old.dots, new.dots);
    new.cands = keep_rows(&old.cands, new.cands);
    new.ideas = keep_rows(&old.ideas, new.ideas);
    new.imb = keep_rows(&old.imb, new.imb);
    if new != old {
        win.set_ana(new);
    }
}

fn set_menus_if_changed(win: &MainWindow, defs: Vec<MenuDef>) {
    use slint::Model;
    thread_local! {
        static LAST: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    }
    let mut key = String::new();
    for d in &defs {
        key.push_str(&format!("[{}|{}]", d.title, d.height));
        for it in d.items.iter() {
            key.push_str(&format!("{}|{}|{}|{}|{}|{};", it.id, it.text, it.key, it.enabled, it.checked, it.separator));
        }
    }
    let same = LAST.with(|l| *l.borrow() == key) && win.get_menus().row_count() == defs.len();
    if !same {
        LAST.with(|l| *l.borrow_mut() = key);
        win.set_menus(ModelRc::new(VecModel::from(defs)));
    }
}

fn sync(win: &MainWindow, st: &Rc<RefCell<App>>) {
    st.borrow_mut().refresh_pad_cursor();
    help::sync_help(win, st);
    let a = st.borrow();
    let g = &a.game;
    let ply = a.review.unwrap_or(g.history.len());
    let board = if a.review.is_none() { &g.board } else { g.board_at(ply) };
    let last = if ply > 0 { Some(g.history[ply - 1].m) } else { None };
    let mut kinds = [0i32; 64];
    if a.show_targets {
        for m in &a.targets {
            let k = match m.kind {
                kramnik::MoveKind::SelfCap => 3,
                kramnik::MoveKind::Move => 1,
                _ => 2,
            };
            if kinds[m.to as usize] == 0 {
                kinds[m.to as usize] = k;
            }
        }
    }
    let decor = a.decor();
    let cells: Vec<Cell> = (0..64)
        .map(|i| {
            let sq = sq_of_cell(a.orient, i);
            let (r, c) = (sq >> 3, sq & 7);
            let cand = decor.cands.iter().filter(|c| c.1 == sq).min_by_key(|c| c.2);
            let (cand_no, cand_color, cand_label) = match cand {
                Some(&(_, _, loss, rank)) => {
                    let (cr, cg, cb) = aids::loss_rgb(loss, rank);
                    let label = if rank == 1 { "1".to_string() } else { format!("{:.1}", loss as f64 / 100.0).replace("0.", ".") };
                    (rank as i32, slint::Color::from_rgb_u8(cr, cg, cb), label)
                }
                None => (0, slint::Color::from_argb_u8(0, 0, 0, 0), String::new()),
            };
            Cell {
                heat: decor.heat.get(&sq).copied().unwrap_or(0.0),
                zone: decor.zones.get(&sq).copied().unwrap_or(0),
                book: decor.book.get(&sq).map_or(0, |r| *r as i32),
                bookto: decor.book_to.get(&sq).map_or(0, |r| *r as i32),
                cand: cand_no,
                cand_color,
                cand_label: cand_label.into(),
                faded: decor.faded.contains(&sq),
                pad: match a.pad_cursor_cell() {
                    Some((c, live)) if c == i => 1 + live as i32,
                    _ => 0,
                },
                piece: board[sq].map_or(0, piece_no),
                light: (r + c) % 2 == 0,
                last: last.is_some_and(|m| m.frm as usize == sq || m.to as usize == sq),
                sel: a.selected == Some(sq),
                kind: kinds[sq],
            }
        })
        .collect();
    let marks_cells: Vec<board3d::CellMark> = cells
        .iter()
        .map(|c| board3d::CellMark {
            last: c.last,
            sel: c.sel,
            heat: c.heat,
            zone: c.zone,
            kind: c.kind,
            book: c.book,
            bookto: c.bookto,
            cand: c.cand,
            cand_rgb: [c.cand_color.red(), c.cand_color.green(), c.cand_color.blue()],
            has_piece: c.piece > 0,
            pad: c.pad as u8,
        })
        .collect();
    win.set_cells(ModelRc::new(VecModel::from(cells)));
    let centre = |sq: usize| -> (f32, f32) {
        let (c, r) = ((sq & 7) as f32, (sq >> 3) as f32);
        if a.orient == Color::W { (c + 0.5, r + 0.5) } else { (7.0 - c + 0.5, 7.0 - r + 0.5) }
    };
    let arrows: Vec<ArrowShape> = decor.arrows.iter().map(|ar| aids::arrow_shape(centre(ar.from), centre(ar.to), ar.rgba, ar.fat, &ar.label)).collect();
    win.set_arrows(ModelRc::new(VecModel::from(arrows)));
    let marks_arrows: Vec<board3d::ArrowMark> = decor
        .arrows
        .iter()
        .map(|ar| board3d::ArrowMark { from: centre(ar.from), to: centre(ar.to), rgba: [ar.rgba.0, ar.rgba.1, ar.rgba.2, ar.rgba.3], fat: ar.fat })
        .collect();
    let mut scene_board = [0u8; 64];
    for (sq, p) in scene_board.iter_mut().enumerate() {
        *p = board[sq].map_or(0, piece_no) as u8;
    }
    let scene_in = (scene_board, last.map(|m| (m.frm as usize, m.to as usize)), a.orient == Color::W, marks_cells, marks_arrows);
    set_ana_kept(win, a.ana_state(win.get_wb_w()));
    win.set_ana_visible(a.aids.visible);
    win.set_coach(a.aids.coach);
    let (ctext, cgreen) = a.coach_label();
    win.set_coach_text(ctext.as_str().into());
    win.set_coach_color(if cgreen { slint::Color::from_rgb_u8(0x1a, 0x7f, 0x37) } else { slint::Color::from_rgb_u8(0xb3, 0x59, 0x00) });
    let (files, ranks): (Vec<SharedString>, Vec<SharedString>) = (0..8)
        .map(|k| {
            let f = if a.orient == Color::W { b"ABCDEFGH"[k] } else { b"HGFEDCBA"[k] } as char;
            let r = if a.orient == Color::W { 8 - k } else { k + 1 };
            (f.to_string().into(), r.to_string().into())
        })
        .unzip();
    win.set_files(ModelRc::new(VecModel::from(files)));
    win.set_ranks(ModelRc::new(VecModel::from(ranks)));

    let rows: Vec<MoveRow> = (0..g.history.len())
        .step_by(2)
        .map(|i| {
            let w = &g.history[i];
            let b = g.history.get(i + 1);
            MoveRow {
                num: format!("{}.", i / 2 + 1).into(),
                white: w.san.as_str().into(),
                black: b.map_or("", |h| h.san.as_str()).into(),
                wself: w.self_cap,
                bself: b.is_some_and(|h| h.self_cap),
                wcur: ply == i + 1,
                bcur: ply == i + 2,
                wply: i as i32 + 1,
                bply: i as i32 + 2,
            }
        })
        .collect();
    win.set_moves(ModelRc::new(VecModel::from(rows)));
    set_menus_if_changed(win, a.menu_defs());

    let (head, bold, check, small, who) = a.status();
    win.set_status_who(who.into());
    win.set_status_head(head.into());
    win.set_status_bold(bold.into());
    win.set_status_check(check);
    win.set_status_small(small.into());
    let host_note = "The colours and the time are set by the host.";
    let shown_note = if a.net.as_ref().is_some_and(|n| !n.is_host) { if a.note.is_empty() { host_note.to_string() } else { format!("{} {host_note}", a.note) } } else { a.note.clone() };
    win.set_status_note(shown_note.as_str().into());
    let watching = a.watching();
    win.set_watcher(watching);
    win.set_can_end(g.over.is_none() && !watching);
    win.set_can_undo(a.net.is_none() && !a.rated_in_progress());
    win.set_who_list(ModelRc::new(VecModel::from(a.who_labels().into_iter().map(SharedString::from).collect::<Vec<_>>())));
    win.set_who_index(if a.people.is_empty() { 0 } else { a.opp as i32 });
    if (slint::Model::row_count(&win.get_modes()) == 1) != a.net.is_some() {
        let modes: &[&str] = if a.net.is_some() { &["Network game"] } else { &["Vs Computer", "Two Players (hotseat)", "Computer vs Computer (watch)"] };
        win.set_modes(ModelRc::new(VecModel::from(modes.iter().map(|m| SharedString::from(*m)).collect::<Vec<_>>())));
    }
    win.set_mode_index(if a.net.is_some() { 0 } else { a.mode_sel as i32 });
    let net_side = a.net.as_ref().map(|n| if (n.host_colour == Color::W) == n.is_host { 0 } else { 1 });
    win.set_side_index(net_side.unwrap_or(a.side_sel as i32));
    win.set_rated(a.rated_box);
    win.set_can_choose(!a.people.is_empty());
    let blurb = if a.net.is_some() { String::new() } else { a.blurb() };
    win.set_blurb(blurb.as_str().into());
    let wa = win.get_wa_w();
    win.set_note_shift(if shown_note.is_empty() { 0.0 } else { wrap_lines(&shown_note, wa) as f32 * 16.0 });
    win.set_setup_locked(a.net.is_some());
    win.set_chat_open(a.net.is_some());
    win.set_chat_text(a.chat_text().into());
    win.set_chat_can_write(a.chat_can_write());
    win.set_chat_placeholder(a.chat_placeholder().into());
    win.set_chat_send_label(if a.pad_prompts() { "Send" } else { "Send (Enter)" }.into());
    let (items, fh) = flow_layout(g, ply, win.get_wa_w() - 16.0, a.pane_font);
    win.set_pane_font(a.pane_font);
    win.set_flow(ModelRc::new(VecModel::from(items)));
    win.set_flow_h(fh);
    let guest = a.net.as_ref().filter(|n| !n.is_host);
    let hc_sides = guest.filter(|n| n.control_b.is_some()).map_or_else(|| clock::handicap_sides(a.handicap), |n| n.sides());
    let mut presets: Vec<SharedString> = PRESETS.iter().map(|p| p.0.into()).collect();
    presets.push(clock::handicap_label(hc_sides).into());
    win.set_presets(ModelRc::new(VecModel::from(presets)));
    win.set_opponent_kinds(play::show_kinds());
    win.set_time_locked(guest.is_some());
    win.set_preset(
        guest.map_or(a.preset, |n| if n.control_b.is_some() { clock::HANDICAP } else { PRESETS.iter().position(|p| p.1 == n.control).unwrap_or(a.preset) })
            as i32,
    );
    let now = a.now();
    win.set_timed(a.clock.timed());
    win.set_clock_hc(a.clock.handicap());
    win.set_clock_note_w(if a.clock.handicap() { format!("White: {}", clock::short(a.clock.sides[0])) } else { String::new() }.into());
    win.set_clock_note_b(if a.clock.handicap() { format!("Black: {}", clock::short(a.clock.sides[1])) } else { String::new() }.into());
    win.set_clock_w(clock::fmt(a.clock.remaining(0, now)).into());
    win.set_clock_b(clock::fmt(a.clock.remaining(1, now)).into());
    win.set_clock_low_w(a.clock.low(0, now) as i32);
    win.set_clock_low_b(a.clock.low(1, now) as i32);
    win.set_running(if g.over.is_some() { -1 } else { a.clock.running().map_or(-1, |c| c as i32) });
    win.set_offer_open(a.offer.is_some());
    win.set_offer_text(a.offer.clone().unwrap_or_default().into());
    win.set_promo_open(!a.pending.is_empty());
    let turn_off = if g.turn == Color::B { 6 } else { 0 };
    let promo: Vec<i32> = a
        .pending
        .iter()
        .map(|m| {
            1 + turn_off
                + match m.promo {
                    Some(Kind::N) => 1,
                    Some(Kind::B) => 2,
                    Some(Kind::R) => 3,
                    _ => 4,
                }
        })
        .collect();
    win.set_promo_pieces(ModelRc::new(VecModel::from(promo)));
    win.set_dialog(a.dialog as i32);
    win.set_dialog_error(a.dialog_error.as_str().into());
    if a.dialog == 3 {
        push_chooser(win, &a);
    }
    push_confirm(win, &a);
    win.set_pad_key(a.pad_key_text().into());
    win.set_seat_label(a.seat_label().into());
    let rgb = iq_sgwplay::seats::colour_rgb(&a.seat_colour);
    win.set_seat_has_colour(rgb.is_some());
    let (r, g, b) = rgb.unwrap_or((0, 0, 0));
    win.set_seat_colour(slint::Color::from_rgb_u8(r, g, b));
    win.set_aids_line(a.aids_line().into());
    win.set_aids_ruled_off(a.aids_ruled_off());
    if a.aid_table() {
        let board = a.shown_aid_board();
        win.set_aid_badges(keep_rows(&win.get_aid_badges(), iq_ui::aid_badges!(&board, a.shown_aid_viewer(), AidBadge)));
        win.set_aid_rows(keep_rows(&win.get_aid_rows(), iq_ui::aid_strip!(&board, a.shown_aid_viewer(), AidStripRow)));
    } else {
        win.set_aid_badges(ModelRc::default());
        win.set_aid_rows(ModelRc::default());
    }
    win.set_window_title(a.window_title().into());
    win.set_card_open(a.card_open && a.help_win == help::HelpWin::Main);
    if a.card_open {
        win.set_card_text(a.card_text().into());
    }
    let who_open = a.who_held || a.who_until.is_some_and(|t| t > Instant::now());
    win.set_who_open(who_open);
    if who_open {
        win.set_who_text(a.who_text().into());
    }
    push_room(win, a.room_view());
    push_left(win, a.left_view());
    push_aid_rule(win, &a);
    win.set_confirm_focus(a.confirm_btn as i32);
    let mentor_html = a.mentor_html(ply);
    win.set_mentor_on(!mentor_html.is_empty());
    win.set_mentor(dialogs::rich(&mentor_html));
    let lobby = a.lobby_view();
    drop(a);
    push_lobby(win, lobby);
    let mut a = st.borrow_mut();
    a.scene.set_marks(board3d::Marks { cells: scene_in.3, arrows: scene_in.4 });
    a.scene.set_position(scene_in.0, scene_in.1, scene_in.2);
    win.set_three_d(a.scene.on);
    drop(a);
    colscroll::reclamp(win);
}

fn push_lobby(win: &MainWindow, v: Option<iq_sgwplay::lobby::LobbyView>) {
    let Some(v) = v else {
        win.set_lobby_open(false);
        return;
    };
    let row = |r: &iq_sgwplay::lobby::RowView| LobbyRow {
        seat: r.seat.as_str().into(),
        who: r.who.as_str().into(),
        name: r.name.as_str().into(),
        screen: r.screen.as_str().into(),
        colour: slint::Color::from_rgb_u8(r.colour.0, r.colour.1, r.colour.2),
        focus: r.focus,
        pad: r.pad,
    };
    let strings = |v: &[String]| ModelRc::new(VecModel::from(v.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>()));
    let ints = |v: Vec<i32>| ModelRc::new(VecModel::from(v));
    win.set_lobby_pcolours(ints(iq_sgwplay::lobby::pcolour_states(&v.rows)));
    win.set_lobby_name_states(slint::ModelRc::new(slint::VecModel::from(v.name_states.clone())));
    win.set_lobby_extra_name_states(slint::ModelRc::new(slint::VecModel::from(v.extra_name_states.clone())));
    win.set_lobby_name_typing(slint::ModelRc::new(slint::VecModel::from(v.name_typing.iter().map(|s| slint::SharedString::from(s.as_str())).collect::<Vec<_>>())));
    win.set_lobby_extra_name_typing(slint::ModelRc::new(slint::VecModel::from(v.extra_name_typing.iter().map(|s| slint::SharedString::from(s.as_str())).collect::<Vec<_>>())));
    win.set_lobby_join_name_need(v.join_name_need);
    win.set_lobby_ok_why(v.ok_why.as_str().into());
    win.set_lobby_board(LetterBoardData {
        open: v.board.open,
        title: v.board.title.as_str().into(),
        text: v.board.text.as_str().into(),
        sel: v.board.sel,
        labels: slint::ModelRc::new(slint::VecModel::from(v.board.labels.iter().map(|s| slint::SharedString::from(s.as_str())).collect::<Vec<_>>())),
        hint: v.board.hint.as_str().into(),
    });
    win.set_lobby_extra_pcolours(ints(iq_sgwplay::lobby::pcolour_states(&v.extras)));
    win.set_lobby_join_pcolours(ints(iq_sgwplay::lobby::pcolour_ints(&v.join_pcolours)));
    win.set_lobby_layout_text(v.layout_text.as_str().into());
    win.set_lobby_mode_words(v.mode_words.as_str().into());
    win.set_lobby_tell(v.tell.as_str().into());
    win.set_lobby_setup(iq_ui::lobby_setup_data!(&v.setup, win.get_lobby_setup().rows, SetupData, SetupRowData));
    win.set_lobby_layout_focus(v.layout_focus);
    win.set_lobby(LobbyData {
        title: v.title.as_str().into(),
        head: v.head.as_str().into(),
        mode: v.mode as i32,
        modes: strings(&v.modes),
        rows: iq_ui::update_rows(win.get_lobby().rows, v.rows.iter().map(row).collect::<Vec<_>>()),
        extras: iq_ui::update_rows(win.get_lobby().extras, v.extras.iter().map(row).collect::<Vec<_>>()),
        join: v.join,
        host: v.host,
        addresses: v.addresses.as_str().into(),
        found: strings(&v.found),
        found_sel: v.found_sel,
        found_focus: v.found_focus,
        seek_note: v.seek_note.as_str().into(),
        trouble: v.trouble.as_str().into(),
        hint: v.hint.as_str().into(),
        pad_seen: v.pad_seen.as_str().into(),
        ok_text: v.ok_text.as_str().into(),
        ok_enabled: v.ok_enabled,
        mode_focus: v.mode_focus,
        buttons_focus: v.buttons_focus,
        ok_focus: v.ok_focus,
    });
    if !win.get_lobby_open() {
        win.set_lobby_port(v.port.as_str().into());
        win.set_lobby_password(v.password.as_str().into());
        win.set_lobby_address(v.address.as_str().into());
        win.set_lobby_join_name(v.join_name.as_str().into());
        win.set_lobby_join_password(v.join_password.as_str().into());
    }
    win.set_lobby_open(true);
}

pub fn flag_fall_draw(winner: Color, minor: Option<Kind>) -> &'static str {
    match (winner, minor) {
        (Color::B, Some(Kind::N)) => "White's time ran out, but Black cannot checkmate with only a king and a knight.",
        (Color::B, Some(Kind::B)) => "White's time ran out, but Black cannot checkmate with only a king and a bishop.",
        (Color::B, _) => "White's time ran out, but Black cannot checkmate with only a king.",
        (Color::W, Some(Kind::N)) => "Black's time ran out, but White cannot checkmate with only a king and a knight.",
        (Color::W, Some(Kind::B)) => "Black's time ran out, but White cannot checkmate with only a king and a bishop.",
        (Color::W, _) => "Black's time ran out, but White cannot checkmate with only a king.",
    }
}

fn wrap_lines(text: &str, width: f32) -> usize {
    const CH: f32 = 7.8;
    let mut lines = 0;
    for para in text.split('\n') {
        let mut x = 0.0f32;
        let mut n = 1;
        for w in para.split_whitespace() {
            let ww = w.chars().count() as f32 * CH;
            if x > 0.0 && x + CH + ww > width {
                n += 1;
                x = ww;
            } else {
                x += if x > 0.0 { CH + ww } else { ww };
            }
        }
        lines += n;
    }
    lines.max(1)
}

fn text_w(s: &str) -> f32 {
    s.chars()
        .map(|c| match c {
            'N' => 12.8,
            'Q' => 13.8,
            'R' => 12.3,
            'B' => 11.8,
            'K' => 12.1,
            'O' => 13.0,
            '0'..='9' => 9.4,
            'f' => 5.8,
            'c' | 'x' => 8.6,
            'a'..='h' => 9.4,
            '+' | '=' => 10.2,
            '#' => 11.4,
            '-' => 6.0,
            '.' => 4.8,
            _ => 9.0,
        })
        .sum()
}

pub const PANE_TEXT_VIEW: &str = "kramnik_analysis";
pub const PANE_TEXT_MIN: f32 = 0.85;
pub const PANE_TEXT_MAX: f32 = 1.75;
pub const PANE_TEXT_STEP: f32 = 0.15;

impl App {
    pub fn pane_text_step(&mut self, step: i32) -> bool {
        let f = ((self.pane_font + PANE_TEXT_STEP * step as f32).clamp(PANE_TEXT_MIN, PANE_TEXT_MAX) * 100.0).round() / 100.0;
        if (f - self.pane_font).abs() < 1e-4 {
            return false;
        }
        self.pane_font = f;
        iq_ui::textzoom::save_view(PANE_TEXT_VIEW, f);
        true
    }
}

fn flow_layout(g: &Game, ply: usize, width: f32, f: f32) -> (Vec<FlowItem>, f32) {
    let gap: f32 = 4.6 * f;
    let lh: f32 = 24.0 * f;
    const PAD: f32 = 6.0;
    let text_w = |s: &str| text_w(s) * f;
    let (mut x, mut y) = (PAD, PAD);
    let mut items = vec![];
    for (i, h) in g.history.iter().enumerate() {
        let wm = text_w(&h.san) + if h.self_cap { 31.0 * f } else { 0.0 };
        if i % 2 == 0 {
            let num = format!("{}.", i / 2 + 1);
            let wn = text_w(&num);
            if x + wn + wm > width && x > PAD {
                x = PAD;
                y += lh;
            }
            items.push(FlowItem { text: num.into(), x: x, y: y, w: wn, num: true, selfcap: false, cur: false, ply: 0 });
            x += wn + gap;
        } else if x + wm > width && x > PAD {
            x = PAD;
            y += lh;
        }
        items.push(FlowItem { text: h.san.as_str().into(), x, y, w: wm, num: false, selfcap: h.self_cap, cur: ply == i + 1, ply: i as i32 + 1 });
        x += wm + gap;
    }
    (items, y + lh)
}

fn push_chooser(win: &MainWindow, a: &App) {
    let rows: Vec<OppRow> = a
        .chooser
        .rows
        .iter()
        .map(|&i| {
            let p = &a.people[i];
            OppRow {
                name: p.name.as_str().into(),
                rating: p.rating.to_string().into(),
                style: if play::show_styles() { p.style.chars().take(40).collect::<String>().into() } else { SharedString::new() },
                sel: a.chooser.sel == Some(i),
            }
        })
        .collect();
    win.set_chooser_rows(ModelRc::new(VecModel::from(rows)));
    match a.chooser.sel.and_then(|i| a.people.get(i)) {
        Some(p) => {
            win.set_bio_name(p.name.as_str().into());
            win.set_bio_rating(format!("Rated {}", p.rating).into());
            let show = play::show_styles();
            win.set_bio_style(if show { p.style.as_str().into() } else { SharedString::new() });
            win.set_bio_text(if show { p.bio.as_str().into() } else { SharedString::new() });
        }
        None => {
            win.set_bio_name("".into());
            win.set_bio_rating("".into());
            win.set_bio_style("".into());
            win.set_bio_text("".into());
        }
    }
}

fn push_confirm(win: &MainWindow, a: &App) {
    let sv = |v: &[&str]| ModelRc::new(VecModel::from(v.iter().map(|s| SharedString::from(*s)).collect::<Vec<_>>()));
    let (title, text, buttons, items, sel): (String, String, ModelRc<SharedString>, ModelRc<SharedString>, i32) = match &a.confirm {
        None => (String::new(), String::new(), sv(&[]), sv(&[]), 0),
        Some(Confirm::RatedUnfinished) => (
            "The rated game is not finished".into(),
            "Adjourn it to finish later, or resign it (a loss)?".into(),
            sv(&["Adjourn", "Resign", "Cancel"]),
            sv(&[]),
            0,
        ),
        Some(Confirm::Resume(st)) => (
            "Adjourned game".into(),
            format!(
                "Resume your adjourned rated game against {} (after {} moves)?",
                st["opponent"].as_str().unwrap_or(""),
                st["sans"].as_array().map_or(0, |v| v.len())
            ),
            sv(&["Yes", "No"]),
            sv(&[]),
            0,
        ),
        Some(Confirm::Experience(i)) => {
            let labels: Vec<&str> = kramnik::rating::LEVELS.iter().map(|l| l.0).collect();
            (
                "Your first rated game".into(),
                "Ratings start from an estimate. How much chess do you play?".into(),
                sv(&["OK", "Cancel"]),
                sv(&labels),
                *i as i32,
            )
        }
        Some(Confirm::Blunder(text)) => ("Blunder alert".into(), text.clone(), sv(&["Take it back", "Play it"]), sv(&[]), 0),
        Some(Confirm::Resign) => (
            "Resign".into(),
            format!("{} resigns — are you sure?", side_name(if a.game.mode == Mode::Human { a.game.turn } else { a.game.human })),
            sv(&["Yes", "No"]),
            sv(&[]),
            0,
        ),
    };
    win.set_confirm_title(title.into());
    win.set_confirm_text(text.into());
    win.set_confirm_buttons(buttons);
    win.set_confirm_items(items);
    win.set_confirm_sel(sel);
}

pub fn screen(win: &MainWindow, typing: bool) -> Screen {
    let sz = win.window().size().to_logical(win.window().scale_factor());
    let p = |id: &str, x: f32, y: f32, w: f32, h: f32| Pane::new(id, x as i32, y as i32, w as i32, h as i32);
    let mut s = Screen::new(sz.width as i32, win.get_hh() as i32)
        .pane(p("board", win.get_board_x(), win.get_board_y(), win.get_board_w(), win.get_board_h()))
        .pane(p("side", win.get_sw_x(), win.get_col_top(), win.get_wa_w(), win.get_side_h()))
        .pane(p("moves", win.get_sw_x(), win.get_moves_y(), win.get_wa_w(), win.get_moves_h()))
        .pane(p("analysis", win.get_wb_x(), win.get_col_top(), win.get_wb_w(), win.get_col_h()));
    s.typing = typing;
    s
}

pub(crate) fn open_palette(win: &MainWindow, a: &mut App) {
    a.seat_menu = None;
    let p = Palette::new(a.palette_entries());
    show_palette(win, &p);
    a.palette = Some(p);
    win.set_palette_open(true);
}

pub(crate) fn open_seat_menu(win: &MainWindow, a: &mut App, pad: &str) {
    a.seat_menu = Some(pad.to_string());
    let p = Palette::new(a.palette_entries());
    show_palette(win, &p);
    a.palette = Some(p);
    win.set_palette_open(true);
}

fn show_palette(win: &MainWindow, p: &Palette) {
    win.set_palette_rows(palette_rows(p, |label, menu, key, enabled| PaletteRow { label, menu, key, enabled }));
    win.set_palette_selected(palette_selected(p));
}

fn apply_zoom(win: &MainWindow, a: &App, e: Effect) {
    match e {
        Effect::Show(v) => {
            let r = v.source.rect;
            win.set_src_x(r.x as f32);
            win.set_src_y(r.y as f32);
            win.set_src_w(r.w as f32);
            win.set_src_h(r.h as f32);
            win.set_caption(a.zoom.caption(&screen(win, false)).into());
            win.set_zoomed(true);
        }
        Effect::Restore | Effect::Flip { .. } => win.set_zoomed(false),
        Effect::None => {}
    }
}

pub(crate) fn open_dialog(a: &mut App, which: u8) {
    use iq_common::files::{FileBrowser, Mode as FbMode, home_dir, places_with_earlier};
    let (_, stamp) = today_and_time();
    a.dialog = which;
    a.dialog_error.clear();
    let dir = PathBuf::from(pgn_dir());
    let earlier: Vec<_> = home_dir().into_iter().collect();
    let pl = places_with_earlier(home_dir().as_deref(), Some(("Kramnik games", &dir)), &earlier, &a.recent_dirs);
    a.save_lines_offer = which == 1 && a.lines_viewer().is_some();
    a.save_lines = a.save_lines_offer;
    a.fb = Some(if which == 1 {
        let title = if a.fb_in_viewer { "Save game with lines (PGN)" } else { "Save PGN" };
        let name = if a.save_lines_offer { format!("kramnik_{stamp}_lines.pgn") } else { format!("kramnik_{stamp}.pgn") };
        FileBrowser::new(FbMode::Save, title, &dir.join(name), &["pgn"], pl)
    } else {
        FileBrowser::new(FbMode::Open, "Load PGN", &dir, &["pgn", "txt"], pl)
    });
    a.fb_dirty = true;
}

fn about_text() -> String {
    format!(
        "Kramnik Chess. {}.\n\nChess with the self-capture rule, from Serious Games Week: play the computer, a friend or \
         the network, with a coach, an academy and tournaments.\n\nEngines: Fairy-Stockfish for the analysis column and the \
         engine opponents; Leela Chess Zero and Maia networks for the neural opponents (separate programs).\n\nBuilt in Rust; \
         the window is built with Slint, used under the Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0.",
        iq_common::about::version_line(env!("CARGO_PKG_VERSION"))
    )
}

fn run_command(win: &MainWindow, a: &mut App, id: usize) {
    if let Some(pad) = a.seat_menu.take() {
        match id {
            C_CARD => a.toggle_help(help::HelpWin::Main),
            C_ACCEPT => a.accept_draw(),
            C_LEAVE => a.leave_seat(&pad),
            C_RESIGN | C_OFFER | C_UNDO | C_FLIP | M_TEXT_LARGER | M_TEXT_SMALLER | M_FULL_SCREEN => {}
            _ => return,
        }
        if matches!(id, C_CARD | C_ACCEPT | C_LEAVE) {
            return;
        }
    }
    match id {
        C_NEW => a.new_game(),
        C_UNDO => a.undo(),
        C_FLIP => a.flip(),
        C_SAVE => open_dialog(a, 1),
        C_LOAD if a.net.is_some() => a.note = "Leave the network game (Players menu) before loading a game.".into(),
        C_LOAD => open_dialog(a, 2),
        C_OFFER => a.offer_draw(),
        C_RESIGN => a.request_resign(),
        C_FIRST => a.nav(-2),
        C_PREV => a.nav(-1),
        C_NEXT => a.nav(1),
        C_LAST => a.nav(2),
        M_TARGETS => a.show_targets = !a.show_targets,
        M_ANALYSIS => a.aids.visible = !a.aids.visible,
        M_2D => a.set_board_style(false),
        M_3D => a.set_board_style(true),
        M_TEXT_LARGER | M_TEXT_SMALLER => {
            a.text_zoom.step(if id == M_TEXT_LARGER { 1 } else { -1 }, win.window());
            a.note = a.text_zoom.note.clone();
        }
        M_TEXT_NORMAL => {
            a.text_zoom.reset(win.window());
        }
        M_FULL_SCREEN => {
            a.win_mode.toggle(win.window());
            a.note = a.win_mode.note().into();
        }
        M_WINDOW_SIZE => {
            a.win_mode.step_size(1, win.window());
            a.note = format!("Window size: {} (kept for the next start).", a.win_mode.size_text());
        }
        C_CARD | M_HELP => a.toggle_help(help::HelpWin::Main),
        M_ABOUT => {
            win.set_about_text(about_text().into());
            win.set_about_open(true);
            a.about_open = true;
        }
        M_VIEWER => a.open_viewer_any(),
        M_AIDS_USED => {
            win.set_aids_used_text(a.aids_used_rows().join("\n\n").into());
            win.set_aids_used_open(true);
            a.about_open = true;
        }
        M_AIDS_RULE => {
            let off = !a.aids_rule_off;
            a.set_aids_rule(off);
        }
        110 => a.open_rating(),
        140 => a.open_tour(),
        141 => a.open_academy(),
        142 => a.open_puzzles(),
        M_COACH => {
            let on = !a.aids.coach;
            a.set_coach(on);
        }
        M_ALERT => a.aids.blunder_alert = !a.aids.blunder_alert,
        M_PAWNS => a.aids.pawn_hints = !a.aids.pawn_hints,
        M_MENTOR => a.aids.mentor_board = !a.aids.mentor_board,
        M_MENTOR_COMMENT => a.aids.mentor_comment = !a.aids.mentor_comment,
        M_OTHER => a.aids.cue_other = !a.aids.cue_other,
        M_THRESHOLD => {
            a.dialog = 8;
            a.dialog_error.clear();
            win.set_dialog_path(format!("{:.1}", a.aids.threshold as f64 / 100.0).as_str().into());
        }
        id if M_OVERLAY.contains(&id) => {
            let i = M_OVERLAY.iter().position(|x| *x == id).unwrap();
            a.aids.overlay = aids::OVERLAYS[i].1.to_string();
        }
        id if M_CUES.contains(&id) => {
            let k = kramnik::coach::CUES[M_CUES.iter().position(|x| *x == id).unwrap()].to_string();
            if let Some(p) = a.aids.cues.iter().position(|c| *c == k) {
                a.aids.cues.remove(p);
            } else {
                a.aids.cues.push(k);
            }
        }
        102 | 103 if a.net.is_none() && !a.old_net_dialogs => a.open_lobby(Some(if id == 102 { "host" } else { "join" })),
        101 => a.open_lobby(Some("local")),
        102 | 103 => {
            if a.net.is_none() {
                a.dialog = if id == 102 { 5 } else { 6 };
                a.dialog_error.clear();
                win.set_form_name(a.net_form.name.as_str().into());
                win.set_form_address(a.net_form.address.as_str().into());
                win.set_form_port(a.net_form.port.as_str().into());
                win.set_form_password(a.net_form.password.as_str().into());
                win.set_form_colour(a.net_form.colour as i32);
            }
        }
        104 => a.leave_network(),
        M_WATCHER_CHAT => {
            let on = !a.watcher_chat_on();
            a.set_watcher_chat(on);
        }
        105 => a.open_analog(),
        106..=108 => a.choose_controls([Controls::Keyboard, Controls::Pad, Controls::Auto][id - 106]),
        130 => {
            a.open_new_tournament();
            if a.dialog == 7 {
                push_nt(win, a);
            }
        }
        131 => {
            a.tournament_resume();
        }
        132 => {
            if a.tourney.is_some() {
                a.tourney_open = true;
            }
        }
        _ => {}
    }
}

fn push_nt(win: &MainWindow, a: &App) {
    let passed = a.series_passed();
    let open = tourney::series_open(&passed);
    let mut events: Vec<SharedString> = vec!["Your own event".into()];
    for (i, e) in tourney::SERIES.iter().enumerate() {
        if open.contains(&e.0) {
            events.push(e.1.into());
        } else {
            events.push(format!("{} (finish in the top half of the {})", e.1, tourney::SERIES[i - 1].1).into());
        }
    }
    win.set_nt_events(ModelRc::new(VecModel::from(events)));
    let n = &a.ntour;
    win.set_nt_event(n.event as i32);
    win.set_nt_kind(n.kind as i32);
    win.set_nt_size(n.size);
    win.set_nt_rounds(n.rounds);
    win.set_nt_lo(n.lo);
    win.set_nt_hi(n.hi);
    win.set_nt_tc(n.tc as i32);
    win.set_nt_rated(n.rated);
    win.set_nt_kansas(n.kansas);
    win.set_nt_locked(n.event > 0);
}

pub fn with_pgn_tags(pgn: &str, tags: &[(String, String)]) -> String {
    if tags.is_empty() {
        return pgn.to_string();
    }
    let lines: Vec<&str> = pgn.lines().collect();
    let at = lines.iter().rposition(|l| l.starts_with('[') && l.ends_with(']')).map_or(0, |i| i + 1);
    let mut out: Vec<String> = lines[..at].iter().map(|l| l.to_string()).collect();
    out.extend(tags.iter().map(|(k, v)| format!("[{k} \"{}\"]", v.replace('"', "'"))));
    out.extend(lines[at..].iter().map(|l| l.to_string()));
    let mut s = out.join("\n");
    if pgn.ends_with('\n') {
        s.push('\n');
    }
    s
}

pub(crate) fn open_handicap(win: &MainWindow, a: &mut App) {
    if a.preset != clock::HANDICAP {
        let (b, i) = clock::handicap_start(PRESETS[a.preset.min(PRESETS.len() - 1)].1);
        if a.handicap == [10, 3, 5, 3] && (b, i) != (10, 3) {
            a.handicap = [b, i, b, i];
        }
    }
    let h = a.handicap;
    win.set_hc_w_min(h[0] as i32);
    win.set_hc_w_inc(h[1] as i32);
    win.set_hc_b_min(h[2] as i32);
    win.set_hc_b_inc(h[3] as i32);
    a.dialog = 9;
    a.dialog_error.clear();
}

pub fn table_sides_of(preset: usize, handicap: [u32; 4]) -> clock::Sides {
    if preset == clock::HANDICAP { clock::handicap_sides(handicap) } else { [PRESETS[preset.min(PRESETS.len() - 1)].1; 2] }
}

impl App {
    pub fn table_sides(&self) -> clock::Sides {
        table_sides_of(self.preset, self.handicap)
    }
}

pub(crate) fn dialog_ok(win: &MainWindow, a: &mut App) {
    match a.dialog {
        3 => return a.chooser_ok(),
        5 | 6 => return net_dialog_ok(win, a),
        9 => {
            let v = [win.get_hc_w_min(), win.get_hc_w_inc(), win.get_hc_b_min(), win.get_hc_b_inc()];
            a.handicap = clock::clamp_handicap(v.map(|x| x.max(0) as u32));
            a.preset = clock::HANDICAP;
            a.dialog = 0;
            a.dialog_error.clear();
            return;
        }
        8 => {
            let t = win.get_dialog_path().to_string();
            return match t.trim().parse::<f64>() {
                Ok(v) if (0.5..=9.0).contains(&v) => {
                    a.aids.threshold = (v * 100.0).round() as i32;
                    a.dialog = 0;
                    a.dialog_error.clear();
                }
                _ => a.dialog_error = "Type a number of pawns from 0.5 to 9.".into(),
            };
        }
        7 => {
            let n = NewTourney {
                event: win.get_nt_event() as usize,
                kind: win.get_nt_kind() as usize,
                size: win.get_nt_size(),
                rounds: win.get_nt_rounds(),
                lo: win.get_nt_lo(),
                hi: win.get_nt_hi(),
                tc: win.get_nt_tc() as usize,
                rated: win.get_nt_rated(),
                kansas: win.get_nt_kansas(),
            };
            return a.start_tournament(&n, None);
        }
        _ => {}
    }
    a.fb_event(iq_common::files::Event::Accept);
}

impl App {
    pub fn fb_event(&mut self, ev: iq_common::files::Event) {
        use iq_common::files::Outcome;
        let Some(b) = self.fb.as_mut() else { return };
        self.fb_dirty = true;
        if let Outcome::Chosen(path) = b.handle(ev) {
            self.fb_finish(&path);
        }
    }

    pub fn open_save_pgn(&mut self) {
        open_dialog(self, 1);
    }

    pub fn fb_close(&mut self) {
        self.fb = None;
        self.fb_dirty = true;
        self.fb_in_viewer = false;
        if self.dialog == 1 || self.dialog == 2 {
            self.dialog = 0;
        }
        self.dialog_error.clear();
    }

    fn fb_finish(&mut self, path: &std::path::Path) {
        let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let result: Result<(), String> = if self.dialog == 1 {
            let text = if self.save_lines && self.save_lines_offer { self.save_pgn_lines_text().unwrap_or_else(|| self.save_pgn_text()) } else { self.save_pgn_text() };
            std::fs::write(path, text).map_err(|e| format!("Could not save {name}: {e}")).map(|_| {
                if self.fb_in_viewer {
                    if let Some(s) = self.dlg.viewer.as_mut() {
                        s.status = format!("Saved with the lines: {name}");
                    }
                }
            })
        } else {
            match std::fs::read(path) {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    let (g, bad) = load_pgn(&text, None);
                    if self.net.is_some() {
                        Err("Leave the network game (Players menu) before loading a game.".to_string())
                    } else if g.history.is_empty() && (bad.is_some() || !text.contains('[')) {
                        Err(format!("Could not read {name} as a game."))
                    } else {
                        if let Some(b) = self.load_pgn_text(&text) {
                            self.note = format!("Loaded {} move(s); could not read \"{b}\". The rest was skipped.", self.game.history.len());
                        }
                        Ok(())
                    }
                }
                Err(e) => Err(format!("Could not open {name}: {e}")),
            }
        };
        match result {
            Ok(()) => {
                if let Some(d) = path.parent() {
                    iq_common::files::remember_recent(&mut self.recent_dirs, d, 6);
                }
                self.fb_close();
            }
            Err(e) => {
                if let Some(b) = self.fb.as_mut() {
                    b.fail(&e);
                }
            }
        }
    }
}

fn push_left(win: &MainWindow, v: Option<(String, String, String, usize)>) {
    match v {
        Some((title, text, keys, sel)) => {
            win.set_lp_title(title.into());
            win.set_lp_text(text.into());
            win.set_lp_keys(keys.into());
            win.set_lp_sel(sel as i32);
            win.set_lp_open(true);
        }
        None => win.set_lp_open(false),
    }
}

fn push_room(win: &MainWindow, v: Option<netplay::RoomView>) {
    win.set_room_task(v.as_ref().map(|v| v.task.clone()).unwrap_or_default().into());
    if let Some(v) = v.as_ref() {
        iq_lobby::push_room_add!(win, v);
    }
    iq_lobby::push_room!(win, RoomRow, v);
}

fn push_aid_rule(win: &MainWindow, a: &App) {
    let shown = a.net.as_ref().is_some_and(|n| n.is_host) || a.aids_rule_known;
    win.set_room_aids_rule(if a.net.is_none() || !shown { 0 } else if a.aids_rule_off { 2 } else { 1 });
}

fn net_dialog_ok(win: &MainWindow, a: &mut App) {
    let name = win.get_form_name().trim().to_string();
    let name = if name.is_empty() { play::player_name() } else { name };
    let mut port_text = win.get_form_port().trim().to_string();
    let mut address = win.get_form_address().trim().to_string();
    if a.dialog == 6 {
        if let Some((h, p)) = address.rsplit_once(':') {
            if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() && !h.contains(':') {
                port_text = p.to_string();
                address = h.to_string();
            }
        }
    }
    let Ok(port) = port_text.parse::<u16>() else {
        a.dialog_error = "The port is a number from 0 to 65535.".into();
        return;
    };
    let password = win.get_form_password().to_string();
    a.net_form = NetForm { name: name.clone(), address: address.clone(), port: port_text, password: password.clone(), colour: win.get_form_colour() as usize };
    if a.dialog == 5 {
        let colour = if a.net_form.colour == 0 { Color::W } else { Color::B };
        if a.start_hosting(&name, port, colour, &password, None) {
            a.dialog = 0;
            a.dialog_error.clear();
        } else {
            a.dialog_error = a.note.clone();
        }
    } else {
        if address.is_empty() {
            a.dialog_error = "Type the host's address.".into();
            return;
        }
        a.start_joining(&name, &address, port, &password);
        a.dialog = 0;
        a.dialog_error.clear();
    }
}

thread_local! {
    static UI: RefCell<Vec<(slint::Weak<MainWindow>, Rc<RefCell<App>>)>> = const { RefCell::new(Vec::new()) };
    static TW: RefCell<Option<TourneyWindow>> = const { RefCell::new(None) };
}

pub fn pump_ui(win: &MainWindow, st: &Rc<RefCell<App>>) {
    let changed = st.borrow_mut().pump();
    if changed {
        post(win, st);
    }
}

fn pump_all() {
    let all: Vec<_> = UI.with(|u| u.borrow().iter().filter_map(|(w, s)| w.upgrade().map(|w| (w, s.clone()))).collect());
    for (w, s) in all {
        pump_ui(&w, &s);
    }
}

pub(crate) fn post(win: &MainWindow, st: &Rc<RefCell<App>>) {
    let open = std::mem::take(&mut st.borrow_mut().tourney_open);
    if open && st.borrow().tourney.is_some() {
        show_tourney(win, st);
    }
    st.borrow_mut().ana_update();
    st.borrow_mut().watch_aids();
    win.global::<InputHints>().set_pad(st.borrow().pad_prompts());
    sync(win, st);
    sync_fb(win, st);
    sync_tourney(st);
    dialogs::sync_dialogs(win, st);
    st.borrow_mut().save_settings();
}

fn tourney_texts(win: &TourneyWindow, a: &App) {
    let (bold, rest) = a.tourney_title();
    win.set_title_bold(bold.into());
    win.set_title_rest(rest.into());
    let games: Vec<TGame> = a.tourney_games().into_iter().map(|g| TGame { w: g[0].as_str().into(), b: g[1].as_str().into(), res: g[2].as_str().into() }).collect();
    win.set_games(ModelRc::new(VecModel::from(games)));
    let (cols, rows) = a.tourney_standings();
    win.set_cols(ModelRc::new(VecModel::from(cols.into_iter().map(SharedString::from).collect::<Vec<_>>())));
    let rows: Vec<TRow> = rows
        .into_iter()
        .map(|(cells, me)| TRow { cells: ModelRc::new(VecModel::from(cells.into_iter().map(SharedString::from).collect::<Vec<_>>())), me })
        .collect();
    win.set_rows(ModelRc::new(VecModel::from(rows)));
    let (play, quick, next, qt) = a.tourney_buttons();
    win.set_can_play(play);
    win.set_can_quick(quick);
    win.set_can_next(next);
    win.set_quick_text(qt.into());
}

pub(crate) fn with_tourney_window<R>(f: impl FnOnce(&TourneyWindow) -> R) -> Option<R> {
    TW.with(|t| t.borrow().as_ref().map(f))
}

fn sync_tourney(st: &Rc<RefCell<App>>) {
    TW.with(|t| {
        if let Some(w) = t.borrow().as_ref() {
            tourney_texts(w, &st.borrow());
            dialogs::follow_zoom(st, w.window());
        }
    });
}

fn show_tourney(main: &MainWindow, st: &Rc<RefCell<App>>) {
    let existing = TW.with(|t| t.borrow().is_some());
    if !existing {
        let tw = TourneyWindow::new().expect("tournament window");
        tw.on_size_key(dialogs::size_keys(&tw, main, st, help::HelpWin::Tourney));
        tw.on_help_key(help::key_cb(main, st));
        help::tourney_view::help_clicks(&tw, help::click_cb(main, st));
        let (m, s) = (main.as_weak(), st.clone());
        tw.on_play_mine(move || {
            s.borrow_mut().tourney_play_mine();
            if let Some(m) = m.upgrade() {
                post(&m, &s);
            }
        });
        let (m, s) = (main.as_weak(), st.clone());
        tw.on_quick(move || {
            s.borrow_mut().tourney_quick();
            if let Some(m) = m.upgrade() {
                post(&m, &s);
            }
        });
        let (m, s) = (main.as_weak(), st.clone());
        tw.on_next_round(move || {
            s.borrow_mut().tourney_next_round();
            if let Some(m) = m.upgrade() {
                post(&m, &s);
            }
        });
        TW.with(|t| *t.borrow_mut() = Some(tw));
    }
    TW.with(|t| {
        if let Some(w) = t.borrow().as_ref() {
            tourney_texts(w, &st.borrow());
            let _ = w.show();
            dialogs::follow_zoom(st, w.window());
        }
    });
}

pub fn build() -> (MainWindow, Rc<RefCell<App>>) {
    let win = MainWindow::new().expect("window");
    let st = Rc::new(RefCell::new(App::new()));
    st.borrow_mut().wake = Some(Arc::new(|| {
        let _ = slint::invoke_from_event_loop(pump_all);
    }));
    UI.with(|u| u.borrow_mut().push((win.as_weak(), st.clone())));
    wire(&win, &st);
    sync(&win, &st);
    (win, st)
}

macro_rules! hook {
    ($win:ident, $st:ident, $on:ident, |$wv:ident, $a:ident $(, $arg:ident)*| $body:block) => {{
        let (w, s) = ($win.as_weak(), $st.clone());
        $win.$on(move |$($arg),*| {
            let $wv = w.unwrap();
            {
                let mut $a = s.borrow_mut();
                $body
            }
            post(&$wv, &s);
        });
    }};
}

fn wire_file_browser(win: &MainWindow, st: &Rc<RefCell<App>>) {
    use iq_common::files::Event;
    use iq_ui::filebrowser::event_for;
    hook!(win, st, on_fb_select, |_w, a, i| { a.fb_event(event_for("select", i)); });
    hook!(win, st, on_fb_open_row, |_w, a, i| { a.fb_event(event_for("open", i)); });
    hook!(win, st, on_fb_place, |_w, a, i| { a.fb_event(event_for("place", i)); });
    hook!(win, st, on_fb_up, |_w, a| { a.fb_event(Event::Up); });
    hook!(win, st, on_fb_navigate, |_w, a, n| { a.fb_event(Event::Navigate(n)); });
    hook!(win, st, on_fb_activate, |_w, a| { a.fb_event(Event::Activate); });
    hook!(win, st, on_fb_choose, |_w, a| { a.fb_event(Event::Accept); });
    hook!(win, st, on_fb_name_edited, |_w, a, t| { a.fb_event(Event::NameEdited(t.to_string())); });
    hook!(win, st, on_fb_confirm_yes, |_w, a| { a.fb_event(Event::ConfirmYes); });
    hook!(win, st, on_fb_confirm_no, |_w, a| { a.fb_event(Event::ConfirmNo); });
    hook!(win, st, on_fb_cancel, |_w, a| { a.dialog = 0; a.fb_close(); });
    hook!(win, st, on_fb_lines_toggled, |_w, a| { a.save_lines = !a.save_lines; a.fb_dirty = true; });
}

fn sync_fb(win: &MainWindow, st: &Rc<RefCell<App>>) {
    let mut a = st.borrow_mut();
    if !std::mem::take(&mut a.fb_dirty) {
        return;
    }
    win.set_fb_lines_offer(a.save_lines_offer && a.fb.is_some());
    win.set_fb_lines(a.save_lines);
    let in_viewer = a.fb_in_viewer;
    viewer::with_viewer_window(|vw| match a.fb.as_ref().filter(|_| in_viewer) {
        Some(b) => {
            vw.set_fb_data(iq_ui::file_browser_data!(b, FileBrowserData, FbRow, FbPlace));
            vw.set_fb_lines(a.save_lines);
            vw.set_fb_open(true);
        }
        None => vw.set_fb_open(false),
    });
    match a.fb.as_ref().filter(|_| !in_viewer) {
        Some(b) => {
            win.set_fb_data(iq_ui::file_browser_data!(b, FileBrowserData, FbRow, FbPlace));
            win.set_fb_open(true);
        }
        None => {
            if win.get_fb_open() {
                win.set_fb_open(false);
                win.invoke_focus_host();
            }
        }
    }
}

fn wire(win: &MainWindow, st: &Rc<RefCell<App>>) {
    hook!(win, st, on_new_game, |win, a| { a.new_game(); win.invoke_focus_host(); });
    hook!(win, st, on_mode_picked, |_w, a, i| { a.mode_sel = i as usize; });
    hook!(win, st, on_side_picked, |_w, a, i| { a.side_sel = i as usize; });
    hook!(win, st, on_who_picked, |_w, a, i| { if !a.people.is_empty() { a.opp = i as usize; a.first_game = false; } });
    hook!(win, st, on_rated_toggled, |_w, a, on| { a.rated_box = on; });
    hook!(win, st, on_choose_opponent, |win, a| {
        a.open_chooser();
        win.set_chooser_kind(0);
        win.set_chooser_vy(0.0);
        win.set_chooser_lo(0);
        win.set_chooser_hi(3000);
        win.set_chooser_query("".into());
    });
    hook!(win, st, on_chooser_changed, |win, a| {
        a.chooser.kind = win.get_chooser_kind().max(0) as usize;
        a.chooser.lo = win.get_chooser_lo();
        a.chooser.hi = win.get_chooser_hi();
        a.chooser.query = win.get_chooser_query().to_string();
        a.chooser_refill(None);
    });
    hook!(win, st, on_chooser_pick, |_w, a, row| {
        if let Some(&i) = a.chooser.rows.get(row as usize) {
            a.chooser.sel = Some(i);
        }
    });
    hook!(win, st, on_confirm_picked, |_w, a, i| { a.answer(i as usize); });
    hook!(win, st, on_confirm_select, |_w, a, i| {
        if let Some(Confirm::Experience(_)) = a.confirm {
            a.confirm = Some(Confirm::Experience(i as usize));
        }
    });
    hook!(win, st, on_chat_send, |win, a, t| {
        if a.send_chat(&t) {
            win.set_chat_input("".into());
        }
    });
    hook!(win, st, on_nt_event_picked, |win, a, i| {
        let locked = (1..=tourney::SERIES.len()).contains(&(i as usize)) && !tourney::series_open(&a.series_passed()).contains(&tourney::SERIES[i as usize - 1].0);
        a.ntour.event = if locked { 0 } else { i as usize };
        a.ntour.fill();
        push_nt(&win, &a);
    });
    hook!(win, st, on_ana_toggled, |_w, a, i, on| {
        if let Some((k, _)) = aids::TICKS.get(i as usize) {
            a.set_aid(k, on);
        }
    });
    hook!(win, st, on_ana_pick_idea, |_w, a, i| { a.pick(aids::Sel::Idea(i as usize)); });
    hook!(win, st, on_pane_text, |_w, a, d| { a.pane_text_step(d); });
    hook!(win, st, on_ana_pick_row, |_w, a, i| { a.pick(aids::Sel::Row(i as usize)); });
    hook!(win, st, on_ana_cand_hover, |_w, a, i| { a.cand_hover(i); });
    hook!(win, st, on_ana_cand_play, |_w, a, i| { a.cand_play(i as usize); });
    hook!(win, st, on_ana_book_hover, |_w, a, i| { a.book_hover(i); });
    hook!(win, st, on_ana_book_play, |_w, a, i| { a.book_play(i as usize); });
    hook!(win, st, on_ana_graph_clicked, |_w, a, x, w| { a.graph_click(x, w); });
    hook!(win, st, on_coach_toggled, |_w, a, on| { a.set_coach(on); });
    hook!(win, st, on_undo, |_w, a| { a.undo(); });
    hook!(win, st, on_flip, |_w, a| { a.flip(); });
    hook!(win, st, on_stop_watching, |win, a| { a.leave_network(); win.invoke_focus_host(); });
    colscroll::wire(win);
    hook!(win, st, on_aids_line_clicked, |_w, a| { a.aids_line_clicked(); });
    hook!(win, st, on_offer_draw, |_w, a| { a.offer_draw(); });
    hook!(win, st, on_resign, |_w, a| { a.request_resign(); });
    hook!(win, st, on_accept_draw, |_w, a| { a.accept_draw(); });
    hook!(win, st, on_decline_draw, |_w, a| { a.decline_draw(); });
    hook!(win, st, on_nav, |_w, a, d| { a.nav(d); });
    hook!(win, st, on_move_clicked, |_w, a, ply| { a.go_to(ply as usize); });
    hook!(win, st, on_preset_picked, |w, a, i| {
        if i as usize == clock::HANDICAP {
            a.preset_before = a.preset;
            open_handicap(&w, &mut a);
        }
        a.preset = i as usize;
    });
    hook!(win, st, on_save_pgn, |_w, a| { open_dialog(&mut a, 1); });
    hook!(win, st, on_load_pgn, |_w, a| { open_dialog(&mut a, 2); });
    wire_file_browser(win, st);
    hook!(win, st, on_dialog_ok, |win, a| { dialog_ok(&win, &mut a); });
    hook!(win, st, on_dialog_cancel, |_w, a| {
        if a.dialog == 9 {
            a.preset = a.preset_before;
        }
        a.dialog = 0;
        a.dialog_error.clear();
        a.fb_close();
    });
    hook!(win, st, on_handicap_edit, |w, a| {
        a.preset_before = a.preset;
        open_handicap(&w, &mut a);
    });
    hook!(win, st, on_room_start, |_w, a| { a.room_ready(); });
    hook!(win, st, on_lp_choose, |_w, a, i| { a.left_choose(i.max(0) as usize); });
    hook!(win, st, on_room_leave, |_w, a| { a.room_leave(); });
    hook!(win, st, on_room_password_retry, |_w, a, pw| { a.room_password_retry(pw.as_str()); });
    hook!(win, st, on_room_add_toggle, |_w, a| { a.room_add_toggle(); });
    hook!(win, st, on_room_add_step, |_w, a, which, d| { a.room_add_step(which, d); });
    hook!(win, st, on_room_add_name_edited, |_w, a, t| { a.room_add_name(t.as_str()); });
    hook!(win, st, on_room_add_confirm, |_w, a| { a.room_add_confirm(); });
    hook!(win, st, on_room_kick, |_w, a, i| { a.room_kick(i.max(0) as usize); });
    hook!(win, st, on_room_aids_toggled, |_w, a, off| { a.set_aids_rule(off); });
    hook!(win, st, on_promo_chosen, |_w, a, i| {
        if let Some(m) = a.pending.get(i as usize).copied() {
            a.try_move(m);
        }
    });
    hook!(win, st, on_menu_activated, |win, a, id| { run_command(&win, &mut a, id as usize); });
    {
        let (w, s) = (win.as_weak(), st.clone());
        win.on_menu_heading(move |text| {
            let (Some(win), Some(i)) = (w.upgrade(), s.borrow().menu_of_letter(text.as_str())) else { return false };
            win.set_menu_open_which(i as i32);
            win.set_menu_open_seq(win.get_menu_open_seq() + 1);
            true
        });
    }
    {
        let (w, s) = (win.as_weak(), st.clone());
        win.on_menu_letter(move |menu, text| {
            let id = s.borrow().menu_item_of_letter(menu as usize, text.as_str());
            match (id, w.upgrade()) {
                (Some(id), Some(win)) => {
                    run_command(&win, &mut s.borrow_mut(), id);
                    post(&win, &s);
                    true
                }
                _ => false,
            }
        });
    }

    hook!(win, st, on_board_pressed, |win, a, c, r| {
        a.press = None;
        win.set_drag_piece(0);
        if a.keys_off {
            return;
        }
        if (0..8).contains(&c) && (0..8).contains(&r) {
            let cell = (r * 8 + c) as usize;
            let sq = sq_of_cell(a.orient, cell);
            a.click_square_by(sq, None);
            if a.selected == Some(sq) {
                a.press = Some(sq);
                win.set_drag_piece(a.game.board[sq].map_or(0, piece_no));
                win.set_drag_from(cell as i32);
            }
        }
    });
    hook!(win, st, on_board_released, |win, a, c, r| {
        win.set_drag_piece(0);
        let from = a.press.take();
        if let (Some(from), true) = (from, (0..8).contains(&c) && (0..8).contains(&r)) {
            let sq = sq_of_cell(a.orient, (r * 8 + c) as usize);
            if sq != from && a.selected == Some(from) && a.targets.iter().any(|m| m.to as usize == sq) {
                a.click_square_by(sq, None);
            }
        }
    });

    hook!(win, st, on_lobby_mode, |_w, a, i| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_mode(i as usize);
        }
    });
    hook!(win, st, on_lobby_who, |_w, a, r, d| {
        if let Some(l) = a.lobby.as_mut() {
            l.step_who(r as usize, d as i64);
        }
    });
    hook!(win, st, on_lobby_layout, |_w, a, d| {
        if let Some(l) = a.lobby.as_mut() {
            l.step_layout(d as i64);
        }
    });
    hook!(win, st, on_lobby_name, |_w, a, r, t| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_name(r as usize, &t);
        }
    });
    hook!(win, st, on_lobby_colour, |_w, a, r, k| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_colour(r as usize, k as usize);
        }
    });
    hook!(win, st, on_lobby_extra_colour, |_w, a, r, k| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_extra_colour(r as usize, k as usize);
        }
    });
    hook!(win, st, on_lobby_join_colour, |_w, a, k| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_join_colour(k as usize);
        }
    });
    hook!(win, st, on_lobby_extra_name, |_w, a, r, t| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_extra_name(r as usize, &t);
        }
    });
    hook!(win, st, on_lobby_board_pick, |_w, a, i| {
        if let Some(l) = a.lobby.as_mut() {
            l.board_click(i.max(0) as usize);
        }
    });
    hook!(win, st, on_lobby_extra, |_w, a, r, d| {
        if let Some(l) = a.lobby.as_mut() {
            l.step_extra(r as usize, d as i64);
        }
    });
    hook!(win, st, on_lobby_found, |win, a, i| {
        if let Some(l) = a.lobby.as_mut() {
            l.pick_found(i as usize);
            if let Some(addr) = l.take_address_fill() {
                win.set_lobby_address(addr.as_str().into());
            }
        }
    });
    hook!(win, st, on_lobby_fields, |win, a| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_port(win.get_lobby_port().as_str());
            l.set_host_password(win.get_lobby_password().as_str());
            l.set_address(win.get_lobby_address().as_str());
            l.set_join_name(win.get_lobby_join_name().as_str());
            l.set_join_password(win.get_lobby_join_password().as_str());
        }
    });
    hook!(win, st, on_lobby_ok, |win, a| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_port(win.get_lobby_port().as_str());
            l.set_host_password(win.get_lobby_password().as_str());
            l.set_address(win.get_lobby_address().as_str());
            l.set_join_name(win.get_lobby_join_name().as_str());
            l.set_join_password(win.get_lobby_join_password().as_str());
        }
        a.lobby_finish();
    });
    hook!(win, st, on_lobby_cancel, |_w, a| { a.close_lobby(); });
    hook!(win, st, on_lobby_setup_act, |_w, a, act, r, v, t| {
        if let Some(l) = a.lobby.as_mut() {
            iq_ui::lobby_setup_act(l, act.as_str(), r, v, t.as_str());
        }
    });

    {
        let (w, s) = (win.as_weak(), st.clone());
        win.on_ptr3d(move |kind, button, x, y| {
            let win = w.unwrap();
            let (bw, bh) = (win.get_board_w(), win.get_board_h());
            s.borrow_mut().pointer3d(kind, button, x, y, bw, bh);
            if kind != 2 {
                post(&win, &s);
            }
        });
        let (w, s) = (win.as_weak(), st.clone());
        win.on_wheel3d(move |d| {
            let win = w.unwrap();
            s.borrow_mut().scene.wheel(d);
            render3d(&win, &s, None);
        });
        let (w, s) = (win.as_weak(), st.clone());
        let last_size = std::cell::Cell::new((0.0f32, 0.0f32));
        let last_draw = std::cell::Cell::new(Instant::now() - std::time::Duration::from_secs(10));
        let sharp = std::cell::Cell::new(true);
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(16), move || {
            let Some(win) = w.upgrade() else { return };
            let size = (win.get_board_w(), win.get_board_h());
            if s.borrow_mut().pump_pads(Instant::now()) {
                post(&win, &s);
            }
            if padnav::run(&win, &s) {
                post(&win, &s);
            }
            let redraw = {
                let mut a = s.borrow_mut();
                let moving = a.scene.on && a.scene.animating();
                if size != last_size.get() {
                    last_size.set(size);
                    a.scene.dirty = true;
                }
                a.scene.on && (a.scene.dirty || moving)
            };
            let quiet = last_draw.get().elapsed() >= std::time::Duration::from_millis(400);
            if redraw {
                let ss = if quiet { None } else { Some(1) };
                render3d(&win, &s, ss);
                sharp.set(quiet && !s.borrow_mut().scene.busy());
                last_draw.set(Instant::now());
            } else if !sharp.get() && quiet && s.borrow().scene.on {
                render3d(&win, &s, Some(2));
                sharp.set(true);
                last_draw.set(Instant::now());
            }
        });
        std::mem::forget(timer);
    }

    {
        let (w, s) = (win.as_weak(), st.clone());
        win.on_key(move |text, ctrl, alt, shift, meta, repeat, typing| {
            let win = w.unwrap();
            let mut a = s.borrow_mut();
            if a.keys_off {
                return true;
            }
            if !repeat {
                a.follow.used(iq_pad::InputKind::KeyboardMouse, std::time::Instant::now());
                if a.controls == iq_sgwplay::controls::Controls::Pad && a.one_human() && !a.controls_strict && a.lobby.is_none() {
                    a.choose_controls(iq_sgwplay::controls::Controls::Keyboard);
                }
            }
            if a.help_key(text.as_str(), ctrl, shift) {
                drop(a);
                post(&win, &s);
                return true;
            }
            let act = help::main_key_raw(text.as_str(), ctrl, alt, shift, a.net.is_some());
            if act == Some(help::MainAct::Help) {
                a.toggle_help(help::HelpWin::Main);
                drop(a);
                post(&win, &s);
                return true;
            }
            if a.left_prompt_up() {
                if !repeat && !ctrl && !alt && !meta {
                    a.left_key(text.as_str());
                }
                drop(a);
                post(&win, &s);
                return true;
            }
            let t = text.to_lowercase();
            if !meta && a.win_mode.key(text.as_str(), ctrl, alt, win.window()) {
                a.note = a.win_mode.note().into();
                drop(a);
                post(&win, &s);
                return true;
            }
            if a.text_zoom.key(text.as_str(), ctrl, alt, win.window()) {
                a.note = a.text_zoom.note.clone();
                drop(a);
                post(&win, &s);
                return true;
            }
            if alt && !ctrl && !meta && !typing {
                let i = a.menu_of_letter(&t);
                if let Some(i) = i {
                    win.set_menu_open_which(i as i32);
                    win.set_menu_open_seq(win.get_menu_open_seq() + 1);
                    return true;
                }
            }
            if act == Some(help::MainAct::Search) {
                open_palette(&win, &mut a);
                return true;
            }
            let named = |k: slint::platform::Key| text.as_str() == String::from(char::from(k));
            if a.in_room() && a.lobby.is_none() && a.dialog == 0 && a.palette.is_none() && !ctrl && !alt {
                if text.as_str() == "\n" || text.as_str() == "\r" {
                    if !repeat {
                        a.room_ready();
                    }
                    drop(a);
                    post(&win, &s);
                    return true;
                }
                if named(slint::platform::Key::Escape) {
                    a.room_leave();
                    drop(a);
                    post(&win, &s);
                    return true;
                }
            }
            if act == Some(help::MainAct::Who) && !typing {
                a.who_held = true;
                drop(a);
                post(&win, &s);
                return true;
            }
            if named(slint::platform::Key::Escape) && a.lobby.is_some() {
                a.close_lobby();
                drop(a);
                post(&win, &s);
                return true;
            }
            if act == Some(help::MainAct::Menu) && a.palette.is_some() {
                a.palette = None;
                win.set_palette_open(false);
                drop(a);
                win.invoke_focus_host();
                post(&win, &s);
                return true;
            }
            if act == Some(help::MainAct::Menu) && !win.get_zoomed() {
                if typing {
                    if a.dialog > 0 {
                        padnav::cancel_dialog(&mut a);
                        drop(a);
                        post(&win, &s);
                        return true;
                    }
                } else {
                    open_palette(&win, &mut a);
                    return true;
                }
            }
            if typing && win.get_chat_focused() && a.dialog == 0 && named(slint::platform::Key::Escape) {
                drop(a);
                win.invoke_focus_host();
                return true;
            }
            if act == Some(help::MainAct::Chat) && !typing {
                drop(a);
                win.invoke_focus_chat();
                return true;
            }
            if act == Some(help::MainAct::Lobby) {
                a.open_lobby(Some("local"));
                drop(a);
                post(&win, &s);
                return true;
            }
            if let Some(help::MainAct::PaneText(d)) = act.filter(|_| !typing && !meta && a.palette.is_none() && a.dialog == 0 && a.lobby.is_none()) {
                a.pane_text_step(d);
                drop(a);
                post(&win, &s);
                return true;
            }
            if act == Some(help::MainAct::Analysis) && !typing {
                a.aids.visible = !a.aids.visible;
                drop(a);
                post(&win, &s);
                return true;
            }
            if act == Some(help::MainAct::Column) && !typing && !win.get_zoomed() && a.dialog == 0 && a.palette.is_none() && a.lobby.is_none() {
                drop(a);
                if let Some(c) = iq_ui::scroll::key_cmd(text.as_str(), false) {
                    colscroll::apply(&win, c);
                }
                return true;
            }
            let k = key_input(&text, ctrl, alt, shift, meta, repeat, KeyOptions::default());
            let scr = screen(&win, typing);
            let out = a.zoom.handle_key(&scr, k);
            apply_zoom(&win, &a, out.effect);
            out.consumed
        });
    }
    let (w, s) = (win.as_weak(), st.clone());
    win.on_key_released(move |text| {
        if text.as_str() == "\t" && s.borrow().who_held {
            s.borrow_mut().who_held = false;
            if let Some(win) = w.upgrade() {
                post(&win, &s);
            }
        }
    });
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_edited(move |q| {
        if let Some(p) = s.borrow_mut().palette.as_mut() {
            p.set_query(&q);
            show_palette(&w.unwrap(), p);
        }
    });
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_navigate(move |step| {
        if let Some(p) = s.borrow_mut().palette.as_mut() {
            p.move_by(step);
            show_palette(&w.unwrap(), p);
        }
    });
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_activate(move |row| {
        let win = w.unwrap();
        let ev = {
            let mut a = s.borrow_mut();
            let Some(p) = a.palette.as_mut() else { return };
            if row >= 0 {
                p.select(row as usize);
            }
            p.handle_key(PaletteKey::Enter)
        };
        if let PaletteEvent::Run(id) = ev {
            {
                let mut a = s.borrow_mut();
                a.palette = None;
                win.set_palette_open(false);
                run_command(&win, &mut a, id);
            }
            win.invoke_focus_host();
            post(&win, &s);
        }
    });
    {
        let (w, s) = (win.as_weak(), st.clone());
        help::help_clicks(win, move |c| {
            s.borrow_mut().help_click(c);
            if let Some(w) = w.upgrade() {
                post(&w, &s);
            }
        });
    }
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_close(move || {
        let win = w.unwrap();
        s.borrow_mut().palette = None;
        win.set_palette_open(false);
        win.invoke_focus_host();
    });
}

fn run_shot(path: &str) -> i32 {
    if let Ok(which) = std::env::var("KRAMNIK_SHOT_WINDOW") {
        return dialogs::run_shot_window(path, &which);
    }
    let (w, h) = std::env::var("KRAMNIK_SHOT_SIZE")
        .ok()
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((1600u32, 960u32));
    let sw = shot::install(w, h);
    let (win, st) = build();
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().expect("show");
    if let Some(z) = std::env::var("KRAMNIK_SHOT_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) {
        let mut a = st.borrow_mut();
        a.text_zoom.zoom = z;
        a.text_zoom.apply(win.window());
        win.window().set_size(slint::PhysicalSize::new(w, h));
    }
    {
        let mut a = st.borrow_mut();
        let dir = std::env::temp_dir().join(format!("kramnik_shot_{}", std::process::id()));
        a.set_data_dir(&dir);
        a.configure_engines(EngineEnv::new(play::find_root()));
        a.mode_sel = match std::env::var("KRAMNIK_SHOT_MODE").as_deref() {
            Ok("ai") => 0,
            Ok("self") => 2,
            _ => 1,
        };
        if let Ok(n) = std::env::var("KRAMNIK_SHOT_OPPONENT") {
            a.set_opponent(&n);
        }
        a.rated_box = std::env::var("KRAMNIK_SHOT_RATED").is_ok_and(|v| v == "1");
        if a.rated_box && a.profile.is_none() {
            let pr = Profile::new("Player", 1500, Some(a.profile_path.clone()));
            let _ = pr.save();
            a.profile = Some(pr);
        }
        if std::env::var("KRAMNIK_SHOT_STYLE").is_ok_and(|v| v == "3d") {
            a.set_board_style(true);
        }
        if std::env::var("KRAMNIK_SHOT_SIDE").is_ok_and(|v| v == "b") {
            a.side_sel = 1;
        }
        if a.mode_sel != 1 {
            a.start_fresh();
        }
        if let Ok(mode) = std::env::var("KRAMNIK_SHOT_LOBBY") {
            a.open_lobby(Some(&mode));
        }
        match std::env::var("KRAMNIK_SHOT_DIALOG").as_deref() {
            Ok("chooser") => a.open_chooser(),
            Ok("save") => open_dialog(&mut a, 1),
            Ok("load") => open_dialog(&mut a, 2),
            Ok("about") => {
                win.set_about_text(about_text().into());
                win.set_about_open(true);
            }
            _ => {}
        }
    }
    sync(&win, &st);
    sync_fb(&win, &st);
    let fade: Option<f32> = std::env::var("KRAMNIK_SHOT_FADE").ok().and_then(|v| v.parse().ok());
    if let Ok(moves) = std::env::var("KRAMNIK_SHOT_MOVES") {
        for tok in moves.split_whitespace() {
            if !st.borrow_mut().play_token(tok) {
                eprintln!("kramnik: KRAMNIK_SHOT_MOVES: cannot play {tok}");
                return 1;
            }
            if fade.is_some() {
                sync(&win, &st);
            }
        }
        sync(&win, &st);
    }
    if let Some(ply) = std::env::var("KRAMNIK_SHOT_WALK").ok().and_then(|v| v.parse::<usize>().ok()) {
        let mut a = st.borrow_mut();
        a.game.mode = Mode::Ai;
        a.game.human = Color::W;
        a.game.over = Some(kramnik::Over::Resign { winner: Color::B });
        a.start_postgame();
        let end = Instant::now() + std::time::Duration::from_secs(150);
        while a.dlg.post.as_ref().is_some_and(|p| p.facts.is_none()) && Instant::now() < end {
            a.pump();
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        a.go_to(ply);
        drop(a);
        sync(&win, &st);
    }
    if let Ok(clicks) = std::env::var("KRAMNIK_SHOT_CLICK") {
        for tok in clicks.split_whitespace() {
            let b = tok.as_bytes();
            if b.len() == 2 {
                st.borrow_mut().click_square((7 - (b[1] - b'1') as usize) * 8 + (b[0] - b'a') as usize);
            }
        }
        sync(&win, &st);
    }
    if let Ok(pad) = std::env::var("KRAMNIK_SHOT_PAD") {
        st.borrow_mut().pad_key_shown = true;
        for t in pad.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let q: Vec<(String, String, bool)> = t.split('+').map(|b| ("shot".to_string(), b.to_string(), false)).collect();
            padlayer::run(&win, &st, q);
            sync(&win, &st);
        }
    }
    if let Ok(csv) = std::env::var("KRAMNIK_SHOT_AIDS") {
        {
            let mut a = st.borrow_mut();
            for k in csv.split(',').filter(|k| !k.is_empty()) {
                a.set_aid(k.trim(), true);
            }
        }
        let end = Instant::now() + std::time::Duration::from_secs(90);
        loop {
            let mut a = st.borrow_mut();
            a.pump();
            let n = a.game.history.len();
            let ready = !a.aids.needs_engine()
                || (!a.aids.lines.is_empty()
                    && (!a.aids.on("threat") || a.aids.threat_text.1 != "Looking for their threat…")
                    && (!a.aids.on("eval") || a.aids.evals.len() > n));
            if ready || Instant::now() > end {
                break;
            }
            drop(a);
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        if let Ok(sel) = std::env::var("KRAMNIK_SHOT_SELECT") {
            let mut a = st.borrow_mut();
            if let Some((k, n)) = sel.split_once(':') {
                let n: usize = n.parse().unwrap_or(0);
                a.aids.selected = Some(if k == "row" { aids::Sel::Row(n) } else { aids::Sel::Idea(n) });
            }
        }
        sync(&win, &st);
    }
    let crop = std::env::var("KRAMNIK_SHOT_CROP").ok().and_then(|c| {
        let v: Vec<u32> = c.split(',').filter_map(|n| n.trim().parse().ok()).collect();
        (v.len() == 4).then(|| (v[0], v[1], v[2], v[3]))
    });
    match fade {
        Some(t) => st.borrow_mut().scene.hold_flight(t),
        None => st.borrow_mut().scene.skip_anim(),
    }
    render3d(&win, &st, Some(2));
    let rendered = shot::render_png_crop(&sw, w, h, path, crop);
    st.borrow_mut().close_down();
    match rendered {
        Ok(()) => {
            println!("kramnik: wrote {path} ({w}x{h})");
            0
        }
        Err(e) => {
            eprintln!("kramnik: {e}");
            1
        }
    }
}

pub fn run() -> i32 {
    if let Ok(path) = std::env::var("KRAMNIK_SHOT") {
        return run_shot(&path);
    }
    let _warm = if std::env::var_os("SGW_SMOKE").is_none() { iq_llm::KeepWarm::start(&iq_llm::Config::load(), "Kramnik chess") } else { None };
    legacy::migrate();
    let (win, st) = build();
    iq_ui::app_id();
    {
        let mut a = st.borrow_mut();
        a.use_real_paths();
        a.configure_engines(EngineEnv::new(play::find_root()));
        a.use_settings_file(settings::config_path(), &settings::qsettings_source());
        if a.settings.str("opponent").is_none() {
            a.pick_first_opponent();
        }
        if a.settings.str("mode").is_none() {
            a.mode_sel = 0;
        }
        a.start_fresh();
        a.dlg.postgame_auto = true;
        a.welcome();
        a.pad_source = Box::new(iq_sgwplay::pads::GilrsPads::new().with_right_stick());
        a.lan_browser = true;
        a.announce = true;
        a.spawn_children = true;
        if !a.start_child_role(iq_sgwplay::local::child_role(kramnik::net::DEFAULT_PORT as i64)) {
            a.run_start_action(kramnik::together::lobby_on_start());
        }
    }
    if let Some((w, h, pos)) = st.borrow().saved_geometry() {
        win.window().set_size(slint::LogicalSize::new(w.clamp(640, 8000) as f32, h.clamp(480, 6000) as f32));
        if let Some((x, y)) = pos {
            win.window().set_position(slint::LogicalPosition::new(x as f32, y as f32));
        }
    }
    {
        let (w, s) = (win.as_weak(), st.clone());
        slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
            if let Some(win) = w.upgrade() {
                let mut a = s.borrow_mut();
                if let Some(screen) = a.screen_wanted.filter(|s| *s >= 0) {
                    a.win_mode.set_seat(screen);
                }
                a.win_mode.start(win.window());
                if !a.win_mode.is_full && a.win_mode.seat.is_none() {
                    iq_ui::monitor::fit_on_screen(win.window());
                }
                a.text_zoom.apply(win.window());
                drop(a);
                post(&win, &s);
            }
        });
    }
    sync(&win, &st);
    let (w, s) = (win.as_weak(), st.clone());
    let tick = slint::Timer::default();
    tick.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(200), move || {
        if let Some(win) = w.upgrade() {
            s.borrow_mut().tick();
            let moved = s.borrow_mut().pump();
            if moved || s.borrow().clock.timed() || s.borrow().game.over.is_some() {
                post(&win, &s);
            }
        }
    });
    if std::env::var_os("SGW_SMOKE").is_some() {
        let quit = slint::Timer::default();
        quit.start(slint::TimerMode::SingleShot, std::time::Duration::from_secs(2), || {
            let _ = slint::quit_event_loop();
        });
        win.run().expect("run");
        st.borrow_mut().close_down();
        println!("kramnik: smoke ok");
        return 0;
    }
    win.run().expect("run");
    remember_geometry(&win, &st);
    st.borrow_mut().close_down();
    0
}

pub fn render3d(win: &MainWindow, st: &Rc<RefCell<App>>, ss: Option<u32>) {
    let mut a = st.borrow_mut();
    if !a.scene.on {
        return;
    }
    let sf = win.window().scale_factor();
    let (w, h) = (win.get_board_w().max(64.0) * sf, win.get_board_h().max(64.0) * sf);
    let (pw, ph) = a.scene.draw_size(w, h);
    let ss = ss.unwrap_or(if a.scene.busy() { 1 } else { 2 });
    let bytes = a.scene.render(pw, ph, ss);
    a.scene.dirty = false;
    drop(a);
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&bytes, pw, ph);
    win.set_frame3d(slint::Image::from_rgba8(buf));
}

fn remember_geometry(win: &MainWindow, st: &Rc<RefCell<App>>) {
    if st.borrow().win_mode.is_full || st.borrow().win_mode.seat.is_some() {
        return;
    }
    let sf = st.borrow().text_zoom.base().unwrap_or_else(|| win.window().scale_factor());
    let size = win.window().size().to_logical(sf);
    let pos = win.window().position().to_logical(sf);
    let mut a = st.borrow_mut();
    a.set_geometry(size.width.round() as i64, size.height.round() as i64, Some((pos.x.round() as i64, pos.y.round() as i64)));
    a.save_settings();
}

pub fn refresh(win: &MainWindow, st: &Rc<RefCell<App>>) {
    post(win, st);
}
