// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod analog;
pub mod analog_live;
pub mod clock;
mod common_keys;
pub mod help;
pub mod padnav;
pub mod padlayer;
pub mod engine;
pub mod gpu;
pub mod extras;
pub mod forms;
mod learn_ui;
pub mod commentary_ui;
pub mod annotated_ui;
pub mod review_ui;
pub use learn_ui::learn_dir;
pub mod net;
pub mod chat_ui;
pub mod host_watch;
pub mod left;
pub mod play;
pub mod room;
pub mod pvplay;
pub mod settings;
pub mod shot;
pub mod single;
pub mod together_ui;
pub mod table_aids;
pub mod tree_view;
pub mod watch;
mod view;

slint::include_modules!();

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use iq_sgwplay::controls::Controls;
use iq_common::pyrandom::PyRandom;

use go::extra::ExtraMode;
use go::game::{Game, GameError, Rules};
use go::insight::Insight;
use go::sgf::{Colour, Move, NodeId, Tree};
use go::story::{position_insight, AdviceCtx};
use iq_common::palette::{self, Command, Palette, PaletteEvent, PaletteKey};
use iq_common::zoom::{Effect, NumpadZoom, Pane, Screen};
use iq_ui::{key_input, palette_rows, palette_selected, KeyOptions};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use engine::Analyzer;

pub const C_NEW: usize = 1;
pub const C_LOAD: usize = 2;
pub const C_SAVE: usize = 3;
pub const C_UNDO: usize = 4;
pub const C_PASS: usize = 5;
pub const C_FIRST: usize = 6;
pub const C_PREV: usize = 7;
pub const C_NEXT: usize = 8;
pub const C_LAST: usize = 9;
pub const C_ABOUT: usize = 10;
pub const C_ANALYZE_ALL: usize = 11;
pub const C_STOP: usize = 12;
pub const C_RESIGN: usize = 13;
pub const C_COORDS: usize = 14;
pub const C_PLAYERS: usize = 15;
pub const C_CLOCK: usize = 16;
pub const C_TEACH: usize = 17;
pub const C_AISET: usize = 18;
pub const C_SETTINGS: usize = 19;
pub const C_LEARN: usize = 20;
pub const C_NET: usize = 27;
pub const C_REPORT: usize = 28;
pub const C_ROTATE: usize = 29;
pub const C_PONDER: usize = 30;
pub const C_TREE: usize = 31;
pub const C_SAVEAS: usize = 32;
pub const C_REANALYZE: usize = 33;
pub const C_TSUMEGO: usize = 34;
pub const C_EXTRA: usize = 35;
pub const C_LOBBY: usize = 36;
pub const C_EQUALIZE: usize = 37;
pub const C_SWEEP: usize = 38;
pub const C_ALTERNATIVE: usize = 39;
pub const C_LOCAL: usize = 40;
pub const C_SELBOX: usize = 41;
pub const C_INSERT: usize = 42;
pub const C_PLAYTOEND: usize = 43;
pub const C_AIMOVE: usize = 44;
pub const C_PREVMISTAKE: usize = 45;
pub const C_NEXTMISTAKE: usize = 46;
pub const C_RESET: usize = 47;
pub const C_BRANCHBACK: usize = 48;
pub const C_MAINBACK: usize = 49;
pub const C_BRANCHUP: usize = 50;
pub const C_BRANCHDOWN: usize = 51;
pub const C_DELNODE: usize = 52;
pub const C_MAKEMAIN: usize = 53;
pub const C_COLLAPSE: usize = 54;
pub const C_PAUSE: usize = 55;
pub const C_QUIET: usize = 56;
pub const C_COPY: usize = 57;
pub const C_PASTE: usize = 58;
pub const C_ZEN: usize = 59;
pub const C_COMMENTARY: usize = 60;
pub const C_LINES: usize = 68;
pub const C_ANNOTATED: usize = 69;
pub const C_OPEN_FOLDER: usize = 70;
pub const C_REVIEW_PREV: usize = 71;
pub const C_REVIEW_NEXT: usize = 72;
pub const C_REVIEW_VAR: usize = 73;
pub const C_REPLAY: usize = 74;
pub const C_VAR_START: usize = 75;
pub const C_TEXT_LARGER: usize = 61;
pub const C_TEXT_SMALLER: usize = 62;
pub const C_TEXT_NORMAL: usize = 63;
pub const C_FULL_SCREEN: usize = 65;
pub const C_WINDOW_SIZE: usize = 66;
pub const C_ANALOG: usize = 67;
pub const GO_MIN_LAYOUT: (f32, f32) = (960.0, 560.0);
pub const C_LANG: usize = 100;
pub const C_CARD: usize = 101;
pub const C_HELP: usize = 64;
pub const C_LEAVE: usize = 102;
pub const C_AIDS_RULE: usize = 190;
pub const C_CONTROLS: [usize; 3] = [103, 104, 105];
pub const A_NEXT: usize = 21;
pub const A_DOTS: usize = 22;
pub const A_TOP: usize = 23;
pub const A_POLICY: usize = 24;
pub const A_OWN: usize = 25;
pub const A_NUMS: usize = 26;
pub const A_PANEL: usize = 191;
pub const C_AIDS_USED: usize = 192;
pub const AIDS_USED_MENU: &str = "Aids used (after the game)";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aids {
    pub next: bool,
    pub dots: bool,
    pub top: bool,
    pub policy: bool,
    pub own: bool,
    pub nums: bool,
    pub coords: bool,
}

impl Aids {
    pub fn wants_engine(&self) -> bool {
        self.dots || self.top || self.policy || self.own
    }
}

impl Default for Aids {
    fn default() -> Self {
        Aids { next: true, dots: false, top: false, policy: false, own: false, nums: false, coords: true }
    }
}

pub struct App {
    pub game: Game,
    pub aids: Aids,
    pub aids_kept: Option<Aids>,
    pub aid_board: iq_common::aids::AidBoard,
    pub aid_ply: usize,
    pub aid_moves: Vec<(usize, String)>,
    pub aids_last: Option<Vec<String>>,
    pub aids_rule_off: bool,
    pub aids_rule_kept: Option<Aids>,
    pub aids_rule_known: bool,
    pub panel_aid: bool,
    pub panel_rule_kept: bool,
    pub analyzer: Option<Arc<Analyzer>>,
    pub engine_error: Option<String>,
    pub cfg: settings::Config,
    pub players: [play::PlayerCfg; 2],
    pub play_mode: u8,
    pub epoch: u64,
    ai_job: Option<play::AiJob>,
    build_visits: i64,
    rng: PyRandom,
    pub net: Option<net::Net>,
    pub left: Option<iq_lobby::left::Leaving>,
    pub left_clock: Option<settings::Config>,
    pub net_log: Vec<String>,
    pub room: Option<iq_lobby::Room>,
    pub together: together_ui::Together,
    pub pad_source: Box<dyn iq_sgwplay::pads::PadSource>,
    pub pad_list: Vec<iq_sgwplay::pads::PadInfo>,
    pub pad_key_shown: bool,
    pub controls: iq_sgwplay::controls::Controls,
    pub follow: iq_pad::hints::Follow,
    pub controls_strict: bool,
    pub pad_grid_hint: String,
    pub pad_key_last: String,
    pub lobby: Option<iq_sgwplay::lobby::LobbyModel>,
    pub lobby_browser: Option<iq_sgwplay::browser::Browser>,
    pub lan_browser: bool,
    pub announce: bool,
    pub child: bool,
    pub add_target: Option<(String, i64, String)>,
    pub chat: chat_ui::Chat,
    pub added_devices: Vec<String>,
    pub added_envs: Vec<Vec<(String, String)>>,
    pub children: Vec<std::process::Child>,
    pub spawn_children: bool,
    pub started_players: Vec<(iq_sgwplay::seats::Seat, String, i64, String)>,
    pub screen_wanted: Option<i64>,
    pub pad_owners: iq_pad::seat::PadOwners,
    pub keys_off: bool,
    pub seat_title: String,
    pub seat_colour: String,
    pub peer_colour: String,
    pub board_names: String,
    pub pad_cursor: Option<(i32, i32, bool)>,
    learn: learn_ui::Learn,
    pub commentary: commentary_ui::Commentary,
    pub annot: annotated_ui::Annot,
    pub form: Option<forms::Form>,
    pub(crate) cfg_draft: Option<settings::Config>,
    pub(crate) recovery_shown: bool,
    pub(crate) recovery_message: Option<String>,
    pub(crate) recovery_code: String,
    pub engine_allowed: bool,
    pub use_py_config: bool,
    pub visits: i64,
    pub status: String,
    pub status_bad: bool,
    pub last_saved: Option<String>,
    pub advice_sel: Option<usize>,
    pub timer: clock::Timer,
    pub engine_started: Option<Instant>,
    pub rotation: u8,
    pub tree_hover: Option<NodeId>,
    pub tree_ctx: Option<NodeId>,
    pub pondering: bool,
    pub text_zoom: iq_ui::textzoom::TextZoom,
    pub win_mode: iq_ui::winmode::WinMode,
    pub roi: Option<[i32; 4]>,
    pub roi_sel: Option<[i32; 4]>,
    pub selecting_roi: bool,
    wheel_acc: i32,
    pub pv: Option<pvplay::PvAnim>,
    pub last_mouse: Option<(f32, f32)>,
    pub insert_after: Option<NodeId>,
    pub selfplay: Option<pvplay::SelfPlay>,
    pub zen: u8,
    pub card_open: bool,
    pub help: iq_help::Help,
    pub card_until: Option<std::time::Instant>,
    pub who_open: bool,
    pub who_until: Option<Instant>,
    pub lbrb: iq_ui::padnav::LbRb,
    pub pad_queue: Vec<(String, String, bool)>,
    pub pads: Vec<(String, iq_pad::screen::Dispatcher)>,
    pub pad_rings: Vec<iq_ui::pad::RingView>,
    pub menu_open: bool,
    pub menu_sel: usize,
    pub seat_menu: Option<String>,
    pub form_sel: usize,
    pub form_sub: usize,
    pub audio: iq_audio::Audio,
    zoom: NumpadZoom,
    palette: Option<Palette>,
    pub dialog: u8,
    dialog_error: String,
    dialog_path: String,
    pub(crate) fb: Option<iq_common::files::FileBrowser>,
    pub(crate) fb_dirty: bool,
    pub(crate) fb_save_as: bool,
    pub(crate) recent_dirs: Vec<std::path::PathBuf>,
    pub sgf_dir: Option<String>,
    pub dialog_text: String,
    pub analog: Option<analog_live::AnalogGo>,
    pub analog_computer: Option<go::sgf::Colour>,
}

pub fn mt(id: &str, en: &str) -> String {
    let t = go::i18n::tr(id);
    if t == id || t.trim().is_empty() { en.to_string() } else { t.trim().replace('\n', " ") }
}

fn with_clipboard<T>(f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>) -> Result<T, String> {
    static CB: std::sync::Mutex<Option<arboard::Clipboard>> = std::sync::Mutex::new(None);
    let mut g = CB.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
    }
    f(g.as_mut().expect("just made")).map_err(|e| e.to_string())
}

pub fn clipboard_set(text: &str) -> Result<(), String> {
    with_clipboard(|c| c.set_text(text.to_string()))
}

pub fn clipboard_get() -> Result<String, String> {
    with_clipboard(|c| c.get_text())
}

fn form_button_label(b: &str) -> String {
    match b {
        "OK" | "Cancel" | "Save" => mt(b, b),
        _ => b.to_string(),
    }
}

pub fn mt_lines(id: &str, en: &str) -> String {
    let t = go::i18n::tr(id);
    if t == id || t.trim().is_empty() { en.to_string() } else { t.trim().to_string() }
}

fn set_texts(win: &MainWindow) {
    let tr = win.global::<Tr>();
    tr.set_next_moves(mt_lines("analysis:nextmoves", "Next\nMoves").into());
    tr.set_dots(mt_lines("analysis:dots", "Show\nDots").into());
    tr.set_top_moves(mt_lines("analysis:topmoves", "Top\nMoves").into());
    tr.set_policy(mt_lines("analysis:policy", "Policy\nMoves").into());
    tr.set_territory(mt_lines("analysis:territory", "Expected\nTerritory").into());
    tr.set_options(mt("btn:Analyze", "Analysis Options").into());
    tr.set_ok(mt("OK", "OK").into());
    tr.set_cancel(mt("Cancel", "Cancel").into());
    tr.set_pass(mt("pass-button-text", "Pass").into());
    tr.set_undo(mt("undo-button-text", "Undo").into());
    tr.set_resign(mt("resign", "Resign").into());
    tr.set_play(mt("btn:Play", "Play").into());
    tr.set_analysis(mt("btn:Analysis", "Analysis").into());
    tr.set_tab_score(mt("tab:score", "Score").into());
    tr.set_tab_winrate(mt("tab:winrate", "Win Rate").into());
    tr.set_tab_points(mt("tab:points", "Point Loss").into());
    tr.set_stat_winrate(mt("stats:winrate", "Win Rate").into());
    tr.set_stat_score(mt("stats:score", "Estimated Score").into());
    tr.set_stat_loss(mt("stats:pointslost", "Points Lost").into());
    tr.set_tab_info(mt("tab:info", "Info").into());
    tr.set_tab_details(mt("tab:info-details", "Details").into());
    tr.set_tab_notes(mt("tab:notes", "Notes").into());
    tr.set_tab_advice(mt("tab:advice", "Advice").into());
    tr.set_tab_tree(mt("tab:tree", "Tree").into());
}

fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rem) = ((secs / 86400) as i64, secs % 86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let _ = rem;
    format!("{y:04}-{m:02}-{d:02}")
}

impl App {
    pub fn recent_folders(&self) -> &[std::path::PathBuf] {
        &self.recent_dirs
    }

    pub(crate) fn sgf_folder(&self) -> String {
        self.sgf_dir.clone().unwrap_or_else(sgf_dir)
    }

    pub(crate) fn save_folder(&self) -> String {
        let v = self.cfg.s("general/sgf_save", "");
        if v.is_empty() || matches!(v.trim_end_matches('/'), "./sgfout" | "sgfout") { self.sgf_folder() } else { v }
    }
}

fn sgf_dir() -> String {
    match std::env::var("GO_SGF_DIR") {
        Ok(d) if !d.is_empty() => d,
        _ => iq_common::files::ensure_player_dir("Go").display().to_string(),
    }
}

pub(crate) fn sgf_dir_default() -> String {
    sgf_dir()
}

fn about_text() -> String {
    format!(
        "Go, in Rust and Slint (Serious Games Week), after KaTrain. {}.\n\n\
         Go analysis, SGF handling and the Advice texts are ported from KaTrain {} (https://github.com/sanderland/katrain), \
         with the board and stone pictures.\n\n\
         KaTrain is MIT licensed:\n\
         Copyright (c) 2020 Sander Land and the KaTrain contributors. Permission is hereby granted, free of charge, to any \
         person obtaining a copy of this software and associated documentation files, to deal in the software without \
         restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, \
         and/or sell copies, subject to the following condition: the above copyright notice and this permission notice shall \
         be included in all copies or substantial portions of the software. THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT \
         WARRANTY OF ANY KIND. The full text is in LICENSE-KaTrain (usr/share/doc/sgw-rust in the AppImage, crates/games/go in the source).\n\n\
         Analysis engine: KataGo (MIT).\n\n\
         Built in Rust; the window is built with Slint, used under the Slint Royalty-free Desktop, Mobile, and Web \
         Applications License 2.0.",
        iq_common::about::version_line(env!("CARGO_PKG_VERSION")),
        go::sgf::VERSION
    )
}

impl App {
    pub fn new() -> App {
        let mut a = App {
            game: Game::new_game(&[], 0).expect("new game"),
            aids: Aids::default(),
            aids_kept: None,
            aid_board: Default::default(),
            aid_ply: 0,
            aid_moves: vec![],
            aids_last: None,
            aids_rule_off: false,
            aids_rule_kept: None,
            aids_rule_known: false,
            panel_aid: false,
            panel_rule_kept: false,
            analyzer: None,
            engine_error: None,
            cfg: settings::Config::defaults(),
            players: Default::default(),
            play_mode: 0,
            epoch: 0,
            ai_job: None,
            build_visits: 100,
            rng: PyRandom::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos())),
            net: None,
            left: None,
            left_clock: None,
            net_log: vec![],
            room: None,
            together: Default::default(),
            pad_source: Box::new(iq_sgwplay::pads::InjectedPads::new()),
            pad_list: vec![],
            pad_key_shown: false,
            pad_grid_hint: String::new(),
            controls: iq_sgwplay::controls::Controls::Auto,
            follow: iq_pad::hints::Follow::last_used(iq_pad::InputKind::KeyboardMouse),
            controls_strict: false,
            pad_key_last: String::new(),
            lobby: None,
            lobby_browser: None,
            lan_browser: false,
            announce: false,
            child: false,
            add_target: None,
            chat: chat_ui::Chat::default(),
            added_devices: vec![],
            added_envs: vec![],
            children: vec![],
            spawn_children: false,
            started_players: vec![],
            screen_wanted: None,
            pad_owners: Default::default(),
            keys_off: false,
            seat_title: String::new(),
            seat_colour: String::new(),
            peer_colour: String::new(),
            board_names: String::new(),
            pad_cursor: None,
            learn: Default::default(),
            commentary: Default::default(),
            annot: Default::default(),
            form: None,
            cfg_draft: None,
            recovery_shown: false,
            recovery_message: None,
            recovery_code: String::new(),
            engine_allowed: true,
            use_py_config: true,
            visits: std::env::var("GO_VISITS").ok().and_then(|v| v.parse().ok()).unwrap_or(100),
            status: String::new(),
            status_bad: false,
            last_saved: None,
            advice_sel: None,
            timer: clock::Timer::new(),
            engine_started: None,
            rotation: 0,
            tree_hover: None,
            tree_ctx: None,
            pondering: false,
            text_zoom: iq_ui::textzoom::TextZoom::load("go", GO_MIN_LAYOUT),
            win_mode: iq_ui::winmode::WinMode::load("go"),
            roi: None,
            roi_sel: None,
            selecting_roi: false,
            wheel_acc: 0,
            pv: None,
            last_mouse: None,
            insert_after: None,
            selfplay: None,
            zen: 0,
            card_open: false,
            help: help::new_help(),
            card_until: None,
            who_open: false,
            who_until: None,
            lbrb: (None, None),
            pad_queue: vec![],
            pads: vec![],
            pad_rings: vec![],
            menu_open: false,
            menu_sel: 0,
            seat_menu: None,
            form_sel: 0,
            form_sub: 0,
            audio: iq_audio::Audio::new(iq_audio::Mode::Off),
            zoom: NumpadZoom::new(true),
            palette: None,
            dialog: 0,
            dialog_error: String::new(),
            dialog_path: String::new(),
            fb: None,
            fb_dirty: false,
            fb_save_as: false,
            recent_dirs: Vec::new(),
            sgf_dir: None,
            dialog_text: String::new(),
            analog: None,
            analog_computer: None,
        };
        a.stamp_root();
        a
    }

    pub fn set_play_mode(&mut self, m: u8) {
        let m = m.min(1);
        if m == self.play_mode {
            return;
        }
        let multiplayer = self.aids_kept.is_some();
        let (panel, panel_kept, rule, rule_kept, known) = (self.panel_aid, self.panel_rule_kept, self.aids_rule_off, self.aids_rule_kept, self.aids_rule_known);
        self.multiplayer_aids_back();
        self.save_mode_aids();
        self.play_mode = m;
        self.load_mode_aids();
        if multiplayer {
            self.multiplayer_aids_off();
            self.panel_aid = panel;
            self.panel_rule_kept = panel_kept;
            self.aids_rule_off = rule;
            self.aids_rule_kept = rule_kept;
            self.aids_rule_known = known;
        }
    }

    pub fn multiplayer_aids_off(&mut self) {
        if self.aids_kept.is_none() {
            self.aids_kept = Some(self.aids);
        }
        self.panel_aid = false;
        self.aids = Aids { next: false, dots: false, top: false, policy: false, own: false, nums: false, coords: self.aids.coords };
    }

    pub fn multiplayer_aids_back(&mut self) {
        self.aids_rule_off = false;
        self.aids_rule_kept = None;
        self.aids_rule_known = false;
        self.panel_aid = false;
        self.panel_rule_kept = false;
        if let Some(mut k) = self.aids_kept.take() {
            k.coords = self.aids.coords;
            self.aids = k;
        }
    }

    pub fn kept_aids(&self) -> Aids {
        self.aids_kept.unwrap_or(self.aids)
    }

    fn mode_key(m: u8) -> &'static str {
        if m == 0 { "play" } else { "analyze" }
    }

    fn save_mode_aids(&mut self) {
        let key = format!("ui_state/{}", Self::mode_key(self.play_mode));
        let mut v = self.cfg.get(&key).cloned().filter(|v| v.is_object()).unwrap_or_else(|| serde_json::json!({}));
        let a = self.kept_aids();
        v["analysis_controls"] = serde_json::json!({
            "show_children": a.next, "eval": a.dots, "hints": a.top, "policy": a.policy, "ownership": a.own
        });
        self.cfg.set(&key, v);
        let _ = self.cfg.save();
    }

    pub fn load_mode_aids(&mut self) {
        let analyze = self.play_mode == 1;
        let key = format!("ui_state/{}", Self::mode_key(self.play_mode));
        let c = self.cfg.get(&key).and_then(|v| v.get("analysis_controls")).cloned().unwrap_or_default();
        let b = |k: &str, d: bool| c.get(k).and_then(|v| v.as_bool()).unwrap_or(d);
        self.aids.next = b("show_children", true);
        self.aids.dots = b("eval", analyze);
        self.aids.top = b("hints", analyze);
        self.aids.policy = b("policy", false);
        self.aids.own = b("ownership", analyze);
    }

    fn stamp_root(&mut self) {
        let t = &mut self.game.tree;
        t.set_property(0, "AP", vec![{ let (n, v) = go::sgf::writer_id(); format!("{n}:{v}") }]);
        if t.node(0).get("DT").is_none() {
            t.set_property(0, "DT", vec![today()]);
        }
    }

    pub(crate) fn stamp_clock(&mut self) {
        let l = go::timelimit::TimeLimit::both(self.clock_cfg());
        go::timelimit::write_props(&mut self.game.tree, &l);
    }

    pub fn cur(&self) -> NodeId {
        self.game.current
    }

    pub fn next_player(&self) -> Colour {
        self.game.tree.next_player(self.game.current)
    }

    fn say(&mut self, text: impl Into<String>, bad: bool) {
        self.status = text.into();
        self.status_bad = bad;
    }

    pub fn end_text(&self) -> Option<String> {
        let t = &self.game.tree;
        let cur = self.game.current;
        let p = t.node(cur).parent?;
        if t.is_pass(cur).unwrap_or(false) && t.is_pass(p).unwrap_or(false) {
            let na = |n: NodeId| go::score::NodeAnalysis {
                ownership: t.node(n).analysis.ownership.as_ref().map(|o| o.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect()),
                score_lead: t.score(n),
            };
            let par = t.node(p).parent.map(na);
            let _ = par;
            let pa = na(p);
            let score = self.game.manual_score(&na(cur), Some(&pa)).or_else(|| self.game.manual_score(&na(cur), None));
            return Some(score.unwrap_or_else(|| "game\nend".into()));
        }
        None
    }

    pub fn play_at(&mut self, x: i32, y: i32) -> bool {
        let mv = Move::new(Some((x, y)), self.next_player());
        self.play(mv)
    }

    pub fn pass(&mut self) -> bool {
        let mv = Move::pass(self.next_player());
        self.play(mv)
    }

    fn play(&mut self, mv: Move) -> bool {
        if self.watching() {
            return self.net_check_local_play();
        }
        if self.net.as_ref().is_some_and(|n| n.colour.is_some()) {
            if !self.net_check_local_play() {
                return false;
            }
        } else if self.ai_job.is_some() || self.player(self.next_player()).ai {
            return false;
        }
        let before = self.game.tree.nodes.len();
        let prisoners = self.prisoners_now();
        match self.game.play(mv, false) {
            Ok(node) => {
                if self.game.tree.nodes.len() > before {
                    self.game.tree.nodes[node].undo_threshold = self.rng.random();
                }
                self.sound_after_move(prisoners);
                self.status.clear();
                self.timer.new_move();
                if self.net_in_game() {
                    self.net_after_local_play();
                }
                self.after_position_change();
                self.note_game_end();
                true
            }
            Err(GameError::Illegal(e)) => {
                self.say(format!("Illegal move: {e}"), true);
                false
            }
            Err(e) => {
                self.say(format!("{e}"), true);
                false
            }
        }
    }

    pub fn undo(&mut self) {
        if self.insert_navigation(-1) {
            return;
        }
        if self.game.current == Tree::ROOT || self.net_in_game() {
            return;
        }
        let mut n = 1;
        if self.play_mode == 0 && self.ai_job.is_none() {
            let cur = self.game.current;
            let last = self.game.tree.player(cur);
            if self.player(last).ai && !self.player(last.opponent()).ai && self.game.tree.node(cur).parent.is_some_and(|p| p != Tree::ROOT) {
                n = 2;
            }
        }
        let own = {
            let t = &self.game.tree;
            let mut node = self.game.current;
            for _ in 1..n {
                node = t.node(node).parent.unwrap_or(node);
            }
            self.taught_mover(node).then(|| {
                let mv = t.single_move(node).ok().flatten().map(|m| m.gtp()).unwrap_or_default();
                (mv, t.points_lost(node).ok().flatten())
            })
        };
        self.cancel_ai();
        let _ = self.game.take_back(n);
        self.status.clear();
        if let Some((mv, lost)) = own {
            match lost {
                Some(l) if l < 0.05 => self.say(format!("Took back {mv}: it lost no points."), false),
                Some(l) => self.say(format!("Took back {mv}: it lost {l:.1} points."), false),
                None => self.say(format!("Took back {mv} before KataGo had judged it."), false),
            }
        }
        self.timer.new_move();
        self.after_position_change();
    }

    pub fn nav(&mut self, d: i32) {
        if self.insert_navigation(d) {
            return;
        }
        let g = &mut self.game;
        let before = g.current;
        match d {
            -1 => {
                let _ = g.undo(go::game::UndoSteps::N(1));
            }
            -5 => {
                let _ = g.undo(go::game::UndoSteps::N(5));
            }
            1 => {
                let _ = g.redo(1);
            }
            5 => {
                let _ = g.redo(5);
            }
            -2 => {
                let _ = g.undo(go::game::UndoSteps::N(100_000));
            }
            2 => {
                let _ = g.redo(100_000);
            }
            -10 => {
                let _ = g.undo(go::game::UndoSteps::N(10));
            }
            10 => {
                let _ = g.redo(10);
            }
            -4 => {
                let _ = g.undo(go::game::UndoSteps::Branch);
            }
            -6 => {
                let _ = g.undo(go::game::UndoSteps::MainBranch);
            }
            -3 | 3 => {
                let th = self.cfg.trainer_thresholds();
                let thr = if th.len() >= 4 { th[th.len() - 4] } else { 3.0 };
                let ai = [self.players[0].ai, self.players[1].ai];
                let is_ai = move |c: Colour| ai[usize::from(c != Colour::B)];
                let stop = go::game::MistakeStop { thr, is_ai: &is_ai };
                if d == -3 {
                    let _ = g.undo_stop(go::game::UndoSteps::N(9999), Some(stop));
                } else {
                    let _ = g.redo_stop(9999, Some(stop));
                }
            }
            _ => {}
        }
        if g.current != before {
            self.after_position_change();
        }
    }

    pub fn goto(&mut self, node: NodeId) {
        if self.insert_navigation(3) {
            return;
        }
        if node < self.game.tree.nodes.len() && node != self.game.current {
            let _ = self.game.set_current_node(node);
            self.after_position_change();
        }
    }

    fn after_position_change(&mut self) {
        if self.ai_job.as_ref().is_some_and(|j| j.node != self.game.current) {
            self.cancel_ai();
        }
        self.after_position_change_inner();
        self.maybe_start_ai();
        self.net_send_view();
    }

    pub(crate) fn after_position_change_inner(&mut self) {
        self.advice_sel = None;
        self.request_analysis();
        self.ponder_now();
    }

    pub fn new_game_from_dialog(&mut self, size: i32, komi: &str, handicap: i64, rules: &str) -> Result<(), String> {
        if self.net.is_some() {
            let k: f64 = komi.trim().parse().map_err(|_| format!("Komi must be a number, not \"{komi}\""))?;
            return self.net_new_game_settings(&size.to_string(), k, handicap, rules);
        }
        if let Ok(k) = komi.trim().parse::<f64>() {
            let sec = single::board_section(self.is_single());
            self.cfg.set(&format!("{sec}/size"), serde_json::json!(size.to_string()));
            self.cfg.set(&format!("{sec}/komi"), serde_json::json!(k));
            self.cfg.set(&format!("{sec}/handicap"), serde_json::json!(handicap));
            self.cfg.set(&format!("{sec}/rules"), serde_json::json!(rules));
            let _ = self.cfg.save();
        }
        self.new_game(size, komi, handicap, rules)
    }

    pub fn new_game(&mut self, size: i32, komi: &str, handicap: i64, rules: &str) -> Result<(), String> {
        self.start_game(size, komi, handicap, rules, false)
    }

    pub(crate) fn start_game(&mut self, size: i32, komi: &str, handicap: i64, rules: &str, two_players: bool) -> Result<(), String> {
        self.start_game_sz(&size.to_string(), komi, handicap, rules, two_players)
    }

    pub(crate) fn start_game_sz(&mut self, sz: &str, komi: &str, handicap: i64, rules: &str, two_players: bool) -> Result<(), String> {
        let komi_v: f64 = komi.trim().parse().map_err(|_| format!("Komi must be a number, not \"{komi}\""))?;
        let km = format!("{komi_v}");
        let props = [("SZ", sz), ("KM", km.as_str()), ("RU", rules)];
        let g = Game::new_game(&props, handicap).map_err(|e| e.to_string())?;
        if two_players {
            self.multiplayer_aids_off();
        } else {
            self.multiplayer_aids_back();
        }
        self.set_play_mode(0);
        self.replace_game(g);
        self.stamp_clock();
        Ok(())
    }

    pub(crate) fn replace_game(&mut self, g: Game) {
        let before = self.status.clone();
        self.annotated_new_game();
        let leave_note = (self.status != before && self.status.starts_with("Saved")).then(|| self.status.clone());
        self.left_clock = None;
        self.keep_aids_record();
        self.aid_board = Default::default();
        self.aid_moves.clear();
        self.aid_ply = 0;
        self.cancel_ai();
        self.pv = None;
        self.insert_after = None;
        self.selfplay = None;
        self.game = g;
        self.annot.replaying = None;
        self.rotation = 0;
        self.stamp_root();
        self.advice_sel = None;
        self.timer.reset();
        self.timer.paused = false;
        self.learn = Default::default();
        self.roi = None;
        self.roi_sel = None;
        self.selecting_roi = false;
        if let Some(an) = &self.analyzer {
            an.new_game();
        }
        self.status = leave_note.unwrap_or_default();
        self.request_analysis();
        self.maybe_start_ai();
    }

    pub fn load_sgf_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let g = Game::from_sgf_bytes(bytes).map_err(|e| format!("Could not read the SGF: {e}"))?;
        if let Some(e) = go::extra::off_board_move(&g.tree) {
            return Err(format!("Could not read the SGF: {e}"));
        }
        if self.net_in_game() {
            return Err("Leave the network game before loading a game".into());
        }
        self.players = Default::default();
        if self.together.mouse_colour.is_none() && self.together.drivers.len() < 2 {
            self.multiplayer_aids_back();
        }
        self.replace_game(g);
        self.set_play_mode(1);
        Ok(())
    }

    pub fn load_sgf_with(&mut self, bytes: &[u8], fast: bool, rewind: bool) -> Result<(), String> {
        self.load_sgf_bytes(bytes)?;
        if !rewind {
            let _ = self.game.redo(999);
        }
        if fast {
            self.analyze_all_fast();
        }
        Ok(())
    }

    pub fn analyze_all_fast(&mut self) {
        if self.analyzer.is_none() && !self.start_engine() {
            return;
        }
        if let Some(an) = &self.analyzer {
            for id in 0..self.game.tree.nodes.len() {
                an.request(&mut self.game.tree, id, true);
            }
        }
    }

    pub fn copy_sgf(&mut self) {
        let msg = match self.save_sgf_text().and_then(|t| clipboard_set(&t)) {
            Ok(()) => (mt("Copied SGF to clipboard.", "Copied SGF to clipboard."), false),
            Err(e) => (format!("Could not copy to the clipboard: {e}"), true),
        };
        self.say(msg.0, msg.1);
    }

    pub fn paste_sgf(&mut self) {
        match clipboard_get() {
            Ok(t) if t.trim().is_empty() => self.say("Ctrl-V pressed but clipboard is empty.", false),
            Ok(t) => self.paste_sgf_text(&t),
            Err(e) => self.say(format!("Could not read the clipboard: {e}"), true),
        }
    }

    pub fn paste_sgf_text(&mut self, text: &str) {
        match self.load_sgf_with(text.as_bytes(), true, false) {
            Ok(()) => self.say("Imported game from clipboard.", false),
            Err(e) => {
                let head: String = text.chars().take(50).collect();
                self.say(format!("Failed to import from clipboard: {e} ({head})"), true);
            }
        }
    }

    fn update_root_properties(&mut self) {
        self.stamp_root();
        if !self.game.external_game {
            for c in [Colour::B, Colour::W] {
                let p = self.player(c).clone();
                let key = if c == Colour::B { "PB" } else { "PW" };
                let existing = self.game.tree.node(0).get(key).map(|s| s.to_string());
                let name = if !p.ai && existing.as_ref().is_some_and(|n| !n.is_empty() && !n.contains(go::sgf::SGF_INTERNAL_COMMENTS_MARKER)) {
                    existing.unwrap_or_default()
                } else {
                    format!("{} ({}){}", go::i18n::tr(if p.ai { "player:ai" } else { "player:human" }), go::i18n::tr(&if p.ai { p.strategy.clone() } else if p.teaching { "game:teach".into() } else { "game:normal".to_string() }), go::sgf::SGF_INTERNAL_COMMENTS_MARKER)
                };
                self.game.tree.set_property(0, key, vec![name]);
                if p.ai {
                    let r = play::rank_label(self.ai_rank(c));
                    self.game.tree.set_property(0, if c == Colour::B { "BR" } else { "WR" }, vec![r]);
                }
            }
        }
        if let Some(r) = self.end_result() {
            if r.contains('+') {
                self.game.tree.set_property(0, "RE", vec![r]);
            }
        }
    }

    pub fn save_sgf_text(&mut self) -> Result<String, String> {
        self.update_root_properties();
        let show_ai = self.cfg.b("trainer/eval_show_ai", true);
        let o = go::sgf::SgfWriteOptions {
            save_comments_player: Some([show_ai || !self.players[0].ai, show_ai || !self.players[1].ai]),
            save_comments_class: Some(self.cfg.list_b("trainer/save_feedback")),
            eval_thresholds: Some(self.cfg.trainer_thresholds()),
            save_analysis: self.cfg.b("trainer/save_analysis", false),
            save_marks: self.cfg.b("trainer/save_marks", false),
            kt_mtime: None,
        };
        if let Some((head, moves)) = self.aids_used() {
            let mut t = self.game.tree.clone();
            let add = |t: &mut go::sgf::Tree, id: usize, text: &str| {
                let old = t.node(id).get("C").unwrap_or("").to_string();
                let c = if old.is_empty() { text.to_string() } else { format!("{old}\n{text}") };
                t.set_property(id, "C", vec![c]);
            };
            t.set_property(0, "GC", vec![head.join("\n")]);
            let path = t.nodes_from_root(self.game.current);
            for (ply, aids) in &moves {
                if let Some(&id) = path.iter().find(|&&id| t.depth(id).ok() == Some(*ply as i32)) {
                    add(&mut t, id, &format!("Played with {aids} on."));
                }
            }
            return t.to_sgf_with(&o).map_err(|e| e.to_string());
        }
        self.game.tree.to_sgf_with(&o).map_err(|e| e.to_string())
    }

    pub fn request_analysis(&mut self) {
        if self.ai_job.is_some() {
            return;
        }
        if self.analyzer.is_none() && !self.start_engine() {
            return;
        }
        let cur = self.game.current;
        let region = self.learn.region;
        let roi = self.roi.filter(|_| region.is_none());
        if let Some(an) = &self.analyzer {
            let t = &mut self.game.tree;
            match roi {
                Some(r) if !t.analysis_complete(cur) => {
                    an.request_in(t, cur, true, None, None);
                    an.request_roi(t, cur, false, r);
                }
                _ => an.request_in(t, cur, false, None, region),
            }
            if let Some(p) = t.node(cur).parent {
                an.request_in(t, p, true, None, region);
            }
        }
    }

    pub fn start_engine(&mut self) -> bool {
        if !self.engine_allowed || self.engine_error.is_some() {
            return false;
        }
        let backend = self.cfg.s("engine/backend", "");
        let custom = (backend == "custom").then(|| self.cfg.s("engine/altcommand", "")).filter(|c| !c.trim().is_empty());
        if backend == "remote" {
            let e = "The remote KataGo engine is not available in this window yet (Settings -> Engine files).".to_string();
            self.engine_error = Some(e.clone());
            self.say(e, true);
            return false;
        }
        let engine_cfg = self.cfg.data.get("engine").and_then(|v| v.as_object()).cloned();
        let paths = match engine::discover_with(self.use_py_config, engine_cfg.as_ref()) {
            Ok(p) => p,
            Err(e) => {
                self.engine_error = Some(e.clone());
                self.say(e, true);
                return false;
            }
        };
        self.build_visits = engine::default_visits(paths.opencl);
        if std::env::var_os("GO_VISITS").is_none() {
            self.visits = self.cfg.get("engine/max_visits").and_then(|v| v.as_f64()).map(|v| v as i64).unwrap_or(self.build_visits);
        }
        let max_time = self.cfg.f("engine/max_time", 8.0);
        let noise = self.cfg.f("engine/wide_root_noise", 0.04);
        #[cfg(windows)]
        let gpu_paths = paths.clone();
        match Analyzer::start_tuned(paths, self.visits, custom.as_deref(), max_time, noise) {
            Ok(a) => {
                self.analyzer = Some(Arc::new(a));
                self.engine_started = Some(Instant::now());
                self.say("KataGo engine starting...", false);
                #[cfg(windows)]
                self.gpu_after_start(&gpu_paths, custom.is_some());
                true
            }
            Err(e) => {
                self.engine_error = Some(e.clone());
                self.say(e, true);
                false
            }
        }
    }

    pub fn analyze_line(&mut self) {
        if self.analyzer.is_none() && !self.start_engine() {
            return;
        }
        let mut path = self.game.tree.nodes_from_root(self.game.current);
        let mut n = self.game.current;
        while let Some(&c) = self.game.tree.ordered_children(n).first() {
            path.push(c);
            n = c;
        }
        if let Some(an) = &self.analyzer {
            for id in path {
                an.request(&mut self.game.tree, id, true);
            }
        }
    }

    pub fn reset_analysis(&mut self) {
        if let Some(an) = &self.analyzer {
            an.engine.terminate_queries(None);
        }
        let cur = self.game.current;
        self.game.tree.clear_analysis(cur);
        self.request_analysis();
        self.ponder_now();
    }

    pub fn stop_analysis(&mut self) {
        self.selfplay = None;
        if let Some(an) = &self.analyzer {
            an.engine.terminate_queries(None);
        }
    }

    pub fn poll_engine(&mut self) -> bool {
        if self.ai_job.is_some() {
            return false;
        }
        let Some(an) = &self.analyzer else { return false };
        let (changed, err) = an.poll(&mut self.game.tree);
        if changed && self.status.starts_with("KataGo engine starting") {
            self.status.clear();
        }
        if changed && self.status.starts_with("Game ended:") {
            if let Some(r) = self.end_result() {
                self.status = format!("Game ended: {}", r.replace('\n', " "));
            }
        }
        if let Some(e) = err {
            self.status = e;
            self.status_bad = true;
            return true;
        }
        changed
    }

    pub fn engine_state(&self) -> &'static str {
        match &self.analyzer {
            _ if self.engine_error.is_some() => "error",
            None => "off",
            Some(a) if !a.engine.check_alive() => "error",
            Some(a) if a.busy() => "busy",
            Some(_) if self.game.tree.analysis_exists(self.game.current) => "ready",
            Some(_) => "starting",
        }
    }

    pub fn shutdown(&mut self) {
        self.cancel_ai();
        self.save_on_leaving();
        self.net_leave();
        if let Some(a) = self.analyzer.take() {
            a.stop();
        }
    }

    pub fn advice(&self) -> Insight {
        let ctx = AdviceCtx { human_b: !self.players[0].ai, human_w: !self.players[1].ai, learn_start: self.learn.start, problem_region: self.learn.region };
        position_insight(&self.game, &ctx, self.analyzer.is_some())
    }

    pub fn seat_entries(&self) -> Vec<MenuEntry> {
        let e = |id: usize, text: &str, enabled: bool| MenuEntry { id: id as i32, text: text.into(), key: "".into(), enabled, checked: false, separator: false };
        let mut v = vec![e(C_CARD, "Controls card", true), e(C_PASS, &mt("pass-button-text", "Pass"), true)];
        if !self.net_in_game() {
            v.push(e(C_UNDO, &mt("undo-button-text", "Undo"), self.game.current != Tree::ROOT));
        }
        v.push(e(C_RESIGN, &mt("resign", "Resign"), true));
        v.push(e(C_AIDS_USED, AIDS_USED_MENU, self.aids_used_ready()));
        v.push(e(C_TEXT_LARGER, "Larger text", true));
        v.push(e(C_TEXT_SMALLER, "Smaller text", true));
        v.push(e(C_FULL_SCREEN, "Full screen or a window (F11)", true));
        v.push(e(C_LEAVE, "Leave this game", true));
        if self.watching() {
            v.retain(|m| !matches!(m.id as usize, C_PASS | C_UNDO | C_RESIGN));
        }
        v
    }

    fn menu_entries(&self) -> Vec<MenuEntry> {
        if self.seat_menu.is_some() {
            return self.seat_entries();
        }
        fn e(id: usize, text: &str, key: &str, enabled: bool, checked: Option<bool>) -> MenuEntry {
            MenuEntry { id: id as i32, text: text.into(), key: key.into(), enabled, checked: checked == Some(true), separator: false }
        }
        let sep = MenuEntry { id: 0, text: "".into(), key: "".into(), enabled: false, checked: false, separator: true };
        let a = &self.aids;
        let mut v = vec![
            e(C_NEW, &mt("menu:newgame", "New Game"), "Ctrl+N", true, None),
            e(C_LOAD, &mt("menu:load", "Load SGF"), "Ctrl+L", true, None),
            e(C_SAVE, &mt("menu:save", "Save SGF"), "Ctrl+S", true, None),
            e(C_SAVEAS, &mt("menu:save-as", "Save SGF as..."), "Ctrl+D", true, None),
            sep.clone(),
            e(C_UNDO, &mt("undo-button-text", "Undo"), "Ctrl+Z", true, None),
            e(C_PASS, &mt("pass-button-text", "Pass"), "P", true, None),
            e(C_RESIGN, &mt("resign", "Resign"), "", true, None),
            sep.clone(),
            e(A_NEXT, &mt("analysis:nextmoves", "Show next moves"), "Q", true, Some(a.next)),
            e(A_DOTS, &mt("analysis:dots", "Show evaluation dots"), "W", true, Some(a.dots)),
            e(A_TOP, &mt("analysis:topmoves", "Show top moves"), "E", true, Some(a.top)),
            e(A_POLICY, &mt("analysis:policy", "Show policy moves"), "R", true, Some(a.policy)),
            e(A_OWN, &mt("analysis:territory", "Show expected territory"), "T", true, Some(a.own)),
            e(A_NUMS, "Show move numbers", "M", true, Some(a.nums)),
            e(A_PANEL, "Show the analysis panel (an aid: in this window only)", "", self.panel_is_aid() && !self.aids_ruled_off(), Some(self.analysis_shown())),
            e(C_COORDS, "Show coordinates", "K", true, Some(a.coords)),
            sep.clone(),
            e(C_ROTATE, "Rotate the board", "", true, None),
            e(C_PREVMISTAKE, "Previous mistake", "Shift+N", true, None),
            e(C_NEXTMISTAKE, "Next mistake", "N", true, None),
            e(C_AIMOVE, "AI move", "Enter", true, None),
            sep.clone(),
            e(C_VAR_START, "Variations: try a move (Analysis mode, then click a point)", "", !self.watching(), Some(self.play_mode == 1)),
            e(C_PREV, "Variations: one move back", "Left", true, None),
            e(C_NEXT, "Variations: one move on", "Right", true, None),
            e(C_FIRST, "Variations: to the first move", "Home", true, None),
            e(C_LAST, "Variations: to the last move", "End", true, None),
            e(C_BRANCHUP, "Variations: the variation above", "Up", true, None),
            e(C_BRANCHDOWN, "Variations: the variation below", "Down", true, None),
            e(C_BRANCHBACK, "Variations: back to where this variation starts", "B", true, None),
            e(C_MAINBACK, "Variations: back to the game", "Shift+B", true, None),
            e(C_MAKEMAIN, "Variations: make this variation the game's line", "PageUp", true, None),
            e(C_COLLAPSE, "Variations: fold or unfold this variation", "C", true, None),
            e(C_DELNODE, "Variations: delete this move and what follows", "Ctrl+Delete", true, None),
            sep.clone(),
            e(C_PONDER, &mt("analysis:continuous", "Continuous analysis"), "Space", true, Some(self.pondering)),
            e(C_AIDS_RULE, "Aids allowed at this network table (host; untick: none for both players)", "", self.net.is_some() && !self.net_guest(), Some(!self.aids_rule_off)),
            e(C_TREE, "Tree view column", "", true, Some(self.cfg.b("ui_state/sabaki_tree", false))),
            e(C_ANALYZE_ALL, "Analyze the whole line", "", true, None),
            e(C_COPY, "Copy the game as SGF to the clipboard", "Ctrl+C", true, None),
            e(C_PASTE, "Load an SGF from the clipboard", "Ctrl+V", true, None),
            e(C_ZEN, "Zen mode (cycle: no bars, board only, all)", "` / F12", true, None),
            e(C_TEXT_LARGER, "Larger text", "Ctrl++", true, None),
            e(C_TEXT_SMALLER, "Smaller text", "Ctrl+-", true, None),
            e(C_TEXT_NORMAL, &format!("Normal text size (now {:.0}%)", self.text_zoom.zoom * 100.0), "Ctrl+0", true, None),
            e(C_FULL_SCREEN, "Full screen", "F11", true, Some(self.win_mode.is_full)),
            e(C_WINDOW_SIZE, &format!("Window size: {}", self.win_mode.size_text()), "", true, None),
            e(C_EXTRA, &mt("analysis:extra", "Extra analysis"), "A", true, None),
            e(C_EQUALIZE, &mt("analysis:equalize", "Equalize visits"), "S", true, None),
            e(C_SWEEP, &mt("analysis:sweep", "Sweep the board"), "D", true, None),
            e(C_ALTERNATIVE, &mt("analysis:alternatives", "Look for alternatives"), "F", true, None),
            e(C_SELBOX, &mt("analysis:region", "Select a region to analyse"), "G", true, None),
            e(C_INSERT, &mt("analysis:insert", "Insert moves"), "I", true, Some(self.insert_after.is_some())),
            e(C_PLAYTOEND, &mt("analysis:playtoend", "Fast playout to game end"), "L", true, None),
            e(C_REANALYZE, &mt("analysis:game", "Re-analyze the game..."), "F2", true, None),
            e(C_TSUMEGO, &mt("analysis:tsumegoframe", "Tsumego frame..."), "F10", true, None),
            e(C_RESET, &mt("analysis:reset", "Reset analysis"), "Ctrl+H", true, None),
            e(C_STOP, "Stop analysis", "", true, None),
            sep.clone(),
            e(C_PLAYERS, &mt("menu:playersetup", "Player setup (Human / AI)"), "", true, None),
            e(C_CLOCK, &mt("menu:clocksettings", "Clock settings"), "F5", true, None),
            e(C_TEACH, &mt("menu:teachsettings", "Teaching settings"), "F6", true, None),
            e(C_AISET, &mt("menu:aisettings", "AI settings"), "F7", true, None),
            e(C_SETTINGS, &mt("menu:settings", "General settings"), "F8", true, None),
            e(C_LEARN, "Learn: lessons and problems", "", true, None),
            e(C_LOBBY, "Host or join a game (who is playing)", "", true, None),
            e(C_NET, "Network game", "", true, None),
            e(C_ANALOG, "Real board with the table camera...", "Alt+A", true, None),
            e(C_CONTROLS[0], "Play with the keyboard and mouse (no gamepad hints)", "", true, Some(self.controls == Controls::Keyboard)),
            e(C_CONTROLS[1], "Play with a gamepad", "", true, Some(self.controls == Controls::Pad)),
            e(C_CONTROLS[2], "Play with: automatic (a gamepad while one is plugged in)", "", true, Some(self.controls == Controls::Auto)),
            e(C_REPORT, &mt("analysis:report", "Game report"), "F3", true, None),
            e(C_AIDS_USED, AIDS_USED_MENU, "", self.aids_used_ready(), None),
            e(C_COMMENTARY, "Language-model commentary on the game", "", self.can_commentary(), None),
            e(C_LINES, "Explain the engine's lines here", "", true, None),
            e(C_ANNOTATED, annotated_ui::MENU_SAVE, "Ctrl+E", self.can_commentary(), None),
            e(C_REPLAY, annotated_ui::MENU_REPLAY, "Ctrl+O", true, None),
            e(C_REVIEW_NEXT, "Next key moment", "J", true, None),
            e(C_REVIEW_PREV, "Previous key moment", "Shift+J", true, None),
            e(C_REVIEW_VAR, "Engine's line here / back to the game", "V", true, None),
            e(C_OPEN_FOLDER, annotated_ui::MENU_OPEN, "", true, None),
            sep,
            e(C_HELP, if self.pad_prompts() { "Help: Go controls (the gamepad)" } else { "Help: Go controls (keys and mouse)" }, "F1", true, None),
            e(C_ABOUT, "About", "", true, None),
        ];
        if self.watching() {
            v.retain(|m| !matches!(m.id as usize, C_PASS | C_UNDO | C_RESIGN));
        }
        v
    }

    fn commands(&self) -> Vec<Command> {
        let mut v = vec![
            Command::new(C_NEW, "New game").key("Ctrl+N"),
            Command::new(C_LOAD, &mt("menu:load", "Load SGF")).key("Ctrl+L"),
            Command::new(C_SAVE, &mt("menu:save", "Save SGF")).key("Ctrl+S"),
            Command::new(C_SAVEAS, &mt("menu:save-as", "Save SGF as...")).key("Ctrl+D"),
            Command::new(C_EXTRA, &mt("analysis:extra", "Extra analysis")).key("A"),
            Command::new(C_EQUALIZE, &mt("analysis:equalize", "Equalize visits")).key("S"),
            Command::new(C_SWEEP, &mt("analysis:sweep", "Sweep the board")).key("D"),
            Command::new(C_ALTERNATIVE, &mt("analysis:alternatives", "Look for alternatives")).key("F"),
            Command::new(C_LOCAL, "Local analysis (candidates, no wait)"),
            Command::new(C_SELBOX, &mt("analysis:region", "Select a region to analyse")).key("G"),
            Command::new(C_INSERT, &mt("analysis:insert", "Insert moves")).key("I").checkable(self.insert_after.is_some()),
            Command::new(C_PLAYTOEND, &mt("analysis:playtoend", "Fast playout to game end")).key("L"),
            Command::new(C_REANALYZE, &mt("analysis:game", "Re-analyze the game...")).key("F2"),
            Command::new(C_TSUMEGO, &mt("analysis:tsumegoframe", "Tsumego frame...")).key("F10"),
            Command::new(C_UNDO, "Undo (take back a move)").key("Ctrl+Z"),
            Command::new(C_PASS, &mt("pass-button-text", "Pass")).key("P"),
            Command::new(C_RESIGN, &mt("resign", "Resign")),
            Command::new(C_FIRST, "First move").key("Home"),
            Command::new(C_PREV, "Previous move").key("Left"),
            Command::new(C_NEXT, "Next move").key("Right"),
            Command::new(C_LAST, "Last move").key("End"),
            Command::new(C_ANALYZE_ALL, "Analyze the whole line"),
            Command::new(C_STOP, "Stop analysis"),
            Command::new(C_RESET, &mt("analysis:reset", "Reset analysis")).key("Ctrl+H"),
            Command::new(C_PREVMISTAKE, "Previous mistake").key("Shift+N"),
            Command::new(C_NEXTMISTAKE, "Next mistake").key("N"),
            Command::new(C_AIMOVE, "AI move").key("Enter"),
            Command::new(C_BRANCHBACK, "Back to the branch point").key("B"),
            Command::new(C_MAINBACK, "Back to the main branch").key("Shift+B"),
            Command::new(C_BRANCHUP, "Switch to the branch above").key("Up"),
            Command::new(C_BRANCHDOWN, "Switch to the branch below").key("Down"),
            Command::new(C_COLLAPSE, "Collapse or expand the branch").key("C"),
            Command::new(C_MAKEMAIN, "Make this variation the game's line").key("PageUp"),
            Command::new(C_DELNODE, "Delete this move and what follows").key("Ctrl+Delete"),
            Command::new(C_VAR_START, "Try a move: a new variation (Analysis mode, then click a point)"),
            Command::new(C_PAUSE, "Pause or resume the clock").key("Pause"),
            Command::new(C_COPY, "Copy the game as SGF to the clipboard").key("Ctrl+C"),
            Command::new(C_PASTE, "Load an SGF from the clipboard").key("Ctrl+V"),
            Command::new(C_ZEN, "Zen mode (cycle: no bars, board only, all)").key("` / F12"),
            Command::new(C_QUIET, "Toggle continuous analysis, hints unchanged").key("Shift+Space"),
            Command::new(C_ROTATE, "Rotate the board"),
            Command::new(C_TREE, "Toggle the tree view column").checkable(self.cfg.b("ui_state/sabaki_tree", false)),
            Command::new(C_PONDER, "Toggle continuous analysis").key("Space").checkable(self.pondering),
            Command::new(A_DOTS, "Toggle evaluation dots").key("W").checkable(self.aids.dots),
            Command::new(A_TOP, "Toggle top moves").key("E").checkable(self.aids.top),
            Command::new(A_POLICY, "Toggle policy moves").key("R").checkable(self.aids.policy),
            Command::new(A_OWN, "Toggle expected territory").key("T").checkable(self.aids.own),
            Command::new(A_NEXT, "Toggle next moves").key("Q").checkable(self.aids.next),
            Command::new(A_NUMS, "Toggle move numbers").key("M").checkable(self.aids.nums),
            Command::new(A_PANEL, "Toggle the analysis panel (an aid in a game of two players)").checkable(self.analysis_shown()),
            Command::new(C_COORDS, "Toggle coordinates").key("K").checkable(self.aids.coords),
            Command::new(C_ABOUT, "About"),
            Command::new(C_HELP, if self.pad_prompts() { "Help: Go controls (the gamepad)" } else { "Help: Go controls (keys and mouse)" }).key("F1"),
            Command::new(C_PLAYERS, &mt("menu:playersetup", "Player setup (Human / AI)")),
            Command::new(C_CLOCK, &mt("menu:clocksettings", "Clock settings")).key("F5"),
            Command::new(C_TEACH, &mt("menu:teachsettings", "Teaching settings")).key("F6"),
            Command::new(C_AISET, &mt("menu:aisettings", "AI settings")).key("F7"),
            Command::new(C_SETTINGS, &mt("menu:settings", "General settings")).key("F8"),
            Command::new(C_LEARN, "Learn: lessons and problems"),
            Command::new(C_LOBBY, "Host or join a game (who is playing)"),
            Command::new(C_NET, "Network game (host or join)"),
            Command::new(C_ANALOG, "Real board with the table camera...").key("Alt+A"),
            Command::new(C_REPORT, &mt("analysis:report", "Game report")).key("F3"),
            Command::new(C_AIDS_USED, AIDS_USED_MENU),
            Command::new(C_COMMENTARY, "Language-model commentary on the game"),
            Command::new(C_LINES, "Explain the engine's lines here"),
            Command::new(C_ANNOTATED, annotated_ui::MENU_SAVE),
            Command::new(C_OPEN_FOLDER, annotated_ui::MENU_OPEN),
            Command::new(C_REPLAY, annotated_ui::MENU_REPLAY).key("Ctrl+O"),
            Command::new(C_REVIEW_NEXT, "Next key moment").key("J"),
            Command::new(C_REVIEW_PREV, "Previous key moment").key("Shift+J"),
            Command::new(C_REVIEW_VAR, "Engine's line here / back to the game").key("V"),
        ];
        for (i, (_, name)) in go::i18n::LANGUAGES.iter().enumerate() {
            v.push(Command::new(C_LANG + i, &format!("Language: {name}")));
        }
        for c in &mut v {
            c.where_ = "Game".into();
        }
        v
    }
}

impl Default for App {
    fn default() -> Self {
        App::new()
    }
}

pub(crate) fn sync(win: &MainWindow, st: &Rc<RefCell<App>>) {
    if !win.get_menu_open() {
        st.borrow_mut().seat_menu = None;
    }
    sync_fb(win, st);
    st.borrow_mut().help_sync(win);
    let a = st.borrow();
    let v = view::build(&a);
    let rows = match win.get_info_tab() {
        0 => v.info_rows(&a, false),
        1 => v.info_rows(&a, true),
        3 => v.advice_rows(&a),
        _ => vec![],
    };
    set_texts(win);
    win.set_bx(v.bx);
    win.set_by(v.by);
    win.set_coords(a.aids.coords);
    win.set_stones(ModelRc::new(VecModel::from(v.stones)));
    win.set_hints(ModelRc::new(VecModel::from(v.hints)));
    win.set_pvs(ModelRc::new(VecModel::from(v.pvs)));
    win.set_insert_mode(a.insert_after.is_some());
    win.set_watcher(a.watching());
    win.set_card_open(a.card_open);
    if a.card_open {
        win.set_card_text(a.controls_text().into());
    }
    if a.help.open {
        help::help_push(win, &a.help.view());
    }
    let who_open = a.who_open || a.who_until.is_some_and(|t| t > Instant::now());
    win.set_who_open(who_open);
    let pad_sel = a.pad_prompts() && a.form.is_some();
    win.set_form_sel(if pad_sel { a.form_sel as i32 } else { -1 });
    win.set_form_sub(a.form_sub as i32);
    if who_open {
        win.set_who_text(a.who_text().into());
    }
    win.set_marks(ModelRc::new(VecModel::from(v.marks)));
    win.set_owns(ModelRc::new(VecModel::from(v.owns)));
    win.set_stars(ModelRc::new(VecModel::from(v.stars)));
    let cols: Vec<SharedString> = v.colnames.into_iter().map(Into::into).collect();
    win.set_colnames(ModelRc::new(VecModel::from(cols)));
    let rows_: Vec<SharedString> = v.rownames.into_iter().map(Into::into).collect();
    win.set_rownames(ModelRc::new(VecModel::from(rows_)));
    win.set_pondering(a.pondering);
    win.set_tree_on(a.tree_wanted());
    win.set_zen(i32::from(a.zen));
    if a.tree_wanted() {
        let h = win.window().size().to_logical(win.window().scale_factor()).height;
        let td = tree_view::build(&a, tree_view::grid_for(h));
        win.set_tnodes(ModelRc::new(VecModel::from(td.nodes)));
        win.set_tlabels(ModelRc::new(VecModel::from(td.labels)));
        let [off_f, off, on_f, on] = td.edges;
        win.set_tedge_off_faded(off_f.into());
        win.set_tedge_off(off.into());
        win.set_tedge_on_faded(on_f.into());
        win.set_tedge_on(on.into());
        win.set_tree_vw(td.width);
        win.set_tree_vh(td.height);
        win.set_tree_grid(td.grid);
        let (vy, view_h) = (win.get_tree_vy(), h - 24.0);
        let y = td.cur_y;
        if y + vy < td.grid || y + vy > view_h - 2.0 * td.grid {
            win.set_tree_vy((-(y - view_h / 3.0)).clamp(-(td.height - view_h).max(0.0), 0.0));
        }
        let lay = tree_view::layout(&a.game.tree, a.game.current);
        let tip = a.tree_hover.map(|n| tree_view::describe(&a, n, &lay)).unwrap_or_default();
        win.set_tree_tip(tip.replace('\n', " | ").into());
    }
    if a.play_mode == 1 {
        let td = tree_view::build_dir(&a, 18.0, true);
        win.set_mt_nodes(ModelRc::new(VecModel::from(td.nodes)));
        let [e0, e1, e2, e3] = td.edges;
        win.set_mt_e0(e0.into());
        win.set_mt_e1(e1.into());
        win.set_mt_e2(e2.into());
        win.set_mt_e3(e3.into());
        win.set_mt_vw(td.width);
        win.set_mt_vh(td.height);
        let view_w = win.get_panel_w() * 0.633 - 4.0;
        let (vx, x) = (win.get_mt_vx(), td.cur_y);
        if x + vx < td.grid || x + vx > view_w - 2.0 * td.grid {
            win.set_mt_vx((-(x - view_w * 2.0 / 3.0)).clamp(-(td.width - view_w).max(0.0), 0.0));
        }
    }
    win.set_occupied(ModelRc::new(VecModel::from(v.occupied)));
    win.set_next_color(if a.next_player() == Colour::B { 0 } else { 1 });
    win.set_pass_text(v.pass_text.into());
    {
        let (c, r, live) = a.pad_cursor_cell().unwrap_or((-1, -1, false));
        win.set_pad_cursor(ModelRc::new(VecModel::from(if c >= 0 { vec![c, r, live as i32] } else { vec![] })));
        win.set_pad_key(a.pad_key_text().into());
        win.set_seat_label(a.seat_label().into());
        let rgb = iq_sgwplay::seats::colour_rgb(&a.seat_colour);
        win.set_seat_has_colour(rgb.is_some());
        let (r, g, b) = rgb.unwrap_or((0, 0, 0));
        win.set_seat_colour(slint::Color::from_rgb_u8(r, g, b));
        win.set_window_title(a.window_title().into());
        push_lobby(win, a.lobby_view());
        let rv = a.room_view();
        win.set_room_task(rv.as_ref().map(|v| v.task.clone()).unwrap_or_default().into());
        if let Some(v) = rv.as_ref() {
            iq_lobby::push_room_add!(win, v);
        }
        iq_lobby::push_room!(win, RoomRow, rv);
        let shown = a.chat_shown();
        win.set_chat_shown(shown);
        if !shown {
            win.set_chat_focused(false);
        }
        win.set_chat_drawer(a.room.is_none());
        win.set_chat_dock(a.chat_dock());
        win.set_text_size_label(format!("{:.0}%", a.text_zoom.zoom * 100.0).into());
        win.set_var_help(a.variation_help().into());
        win.set_chat_focus_req(a.chat.focus_req);
        win.set_chat_log(a.chat.log.text().into());
        win.set_chat_can_write(a.chat_can_write());
        win.set_chat_placeholder(a.chat_placeholder().into());
        win.set_chat_send_label(a.chat_send_label().into());
        win.set_chat_option_text(if a.chat_option_shown() { chat_ui::WATCHERS_MAY } else { "" }.into());
        win.set_chat_option_on(a.chat.watchers_may);
        match a.left_view() {
            Some((title, text, keys, sel)) => {
                win.set_lp_title(title.into());
                win.set_lp_text(text.into());
                win.set_lp_keys(keys.into());
                win.set_lp_sel(sel as i32);
                let (b0, b1) = a.left_buttons();
                win.set_lp_continue(b0.into());
                win.set_lp_quit(b1.into());
                win.set_lp_open(true);
            }
            None => win.set_lp_open(false),
        }
        win.set_room_aids_rule(if a.net.is_none() || (a.net_guest() && !a.aids_rule_known) { 0 } else if a.aids_rule_off { 2 } else { 1 });
    }
    if a.aid_table() {
        let board = a.shown_aid_board();
        win.set_aid_badges(iq_ui::aid_badges!(&board, a.shown_aid_viewer(), AidBadge));
        win.set_aid_rows(iq_ui::aid_strip!(&board, a.shown_aid_viewer(), AidStripRow));
    } else {
        win.set_aid_badges(ModelRc::default());
        win.set_aid_rows(ModelRc::default());
    }
    win.set_aids_ruled_off(a.aids_ruled_off());
    win.set_aid_next(a.aids.next);
    win.set_aid_dots(a.aids.dots);
    win.set_aid_top(a.aids.top);
    win.set_aid_policy(a.aids.policy);
    win.set_aid_own(a.aids.own);
    win.set_analysis_shown(a.analysis_shown());
    win.set_analysis_switch(a.panel_is_aid());
    win.set_aid_panel(a.panel_is_aid() && a.panel_aid);
    win.set_analysis_note(if a.analysis_shown() { a.analysis_note() } else { String::new() }.into());
    win.set_show_nums(a.aids.nums);
    win.set_cap_b(v.cap_b.into());
    win.set_cap_w(v.cap_w.into());
    win.set_to_play(if a.next_player() == Colour::B { "B" } else { "W" }.into());
    sync_clock(win, &a);
    let (tb, sb) = a.couch_player_texts(Colour::B).unwrap_or_else(|| a.player_texts(Colour::B));
    let (tw, sw) = a.couch_player_texts(Colour::W).unwrap_or_else(|| a.player_texts(Colour::W));
    win.set_name_b(tb.into());
    win.set_sub_b(sb.into());
    win.set_name_w(tw.into());
    win.set_sub_w(sw.into());
    win.set_active_b(a.next_player() == Colour::B);
    win.set_active_w(a.next_player() == Colour::W);
    win.set_play_mode(a.play_mode as i32);
    win.set_roi_selecting(a.selecting_roi);
    win.set_region(ModelRc::new(VecModel::from(v.region.map(|r| r.to_vec()).unwrap_or_default())));
    if let Some(f) = &a.form {
        let rows: Vec<FormRow> = f
            .rows
            .iter()
            .map(|r| FormRow { kind: r.kind, label: r.label.as_str().into(), text: r.text.as_str().into(), text2: r.text2.as_str().into(), checked: r.checked, fa: r.fa, fb: r.fb, col: r.col, col2: r.col2, h: r.h, secret: r.secret, btns: ModelRc::new(VecModel::from(r.opts.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>())) })
            .collect();
        win.set_form_rows(ModelRc::new(VecModel::from(rows)));
        win.set_form_buttons(ModelRc::new(VecModel::from(f.buttons.iter().map(|b| SharedString::from(form_button_label(b))).collect::<Vec<_>>())));
        win.set_form_title(f.title.as_str().into());
        win.set_form_h(f.height());
        win.set_form_w(f.w);
    } else if !win.get_form_title().is_empty() {
        win.set_form_title("".into());
    }
    win.set_st_winrate(v.st_winrate.into());
    win.set_st_score(v.st_score.into());
    win.set_st_loss(v.st_loss.into());
    win.set_graph_score(v.graph_score.into());
    win.set_graph_wr(v.graph_wr.into());
    win.set_graph_loss(v.graph_loss.into());
    win.set_graph_cursor(v.graph_cursor);
    win.set_info_rows(ModelRc::new(VecModel::from(rows)));
    win.set_tree_rows(ModelRc::new(VecModel::from(v.tree_rows)));
    if win.get_info_tab() != 2 || win.get_notes().as_str() != v.notes {
        win.set_notes(v.notes.into());
    }
    win.set_status(a.status.as_str().into());
    win.set_status_col(if a.status_bad { slint::Color::from_rgb_u8(0xe0, 0x66, 0x66) } else { slint::Color::from_rgb_u8(0xf2, 0xf2, 0xf2) });
    win.set_engine_state(a.engine_state().into());
    win.set_menu(ModelRc::new(VecModel::from(a.menu_entries())));
    win.set_dialog(a.dialog as i32);
    win.set_dialog_error(a.dialog_error.as_str().into());
    win.set_dialog_text(a.dialog_text.as_str().into());
    let over = a.end_result();
    let panel = over.is_some() && a.can_commentary();
    win.set_game_over(panel);
    let over_text = match (over.unwrap_or_default().replace('\n', " "), a.game.tree.node(Tree::ROOT).get("RE").map(str::trim).filter(|r| !r.is_empty())) {
        (o, Some(re)) if !o.contains('+') && !o.contains('=') => format!("Game over: {re}"),
        (o, _) => format!("Game over: {o}"),
    };
    win.set_game_over_text(over_text.into());
    win.set_commentary_help(if panel { commentary_ui::help(a.commentary_backend()) } else { String::new() }.into());
    let rv = a.review_view();
    win.set_review_on(rv.on);
    win.set_review_note_on(rv.note_on);
    win.set_review_note(rv.note.into());
    win.set_review_keys(rv.keys);
    win.set_review_var(rv.var);
    win.set_review_var_text(rv.var_text.into());
    win.set_review_saved(rv.saved.into());
}

fn sync_clock(win: &MainWindow, a: &App) {
    win.set_timer_text(a.timer.text().into());
    win.set_timer_periods(a.timer.periods_text().into());
    win.set_timer_canadian(clock::canadian(a.clock_cfg()) && !a.timer.periods_text().is_empty());
    win.set_clocks(ModelRc::new(VecModel::from(clock_faces(a))));
    win.set_timer_paused(a.timer.paused && a.clock_counts());
}

pub fn clock_faces(a: &App) -> Vec<ClockFace> {
    let (cfg, mover) = (a.clock_cfg(), play::idx(a.next_player()));
    (0..2)
        .map(|c| {
            let s = a.timer.side_clock(cfg, c, mover);
            ClockFace {
                big: s.big.into(),
                frac: s.frac.clamp(0.0, 1.0),
                main_frac: s.main_frac.clamp(0.0, 1.0),
                caption: s.caption.into(),
                limit: clock::limit_line(cfg, c).unwrap_or_default().into(),
                left: s.left as i32,
                total: s.total as i32,
                level: s.level,
                active: c == mover && a.end_result().is_none(),
                paused: a.timer.paused && a.clock_counts(),
            }
        })
        .collect()
}

pub fn refresh(win: &MainWindow, st: &Rc<RefCell<App>>) {
    sync(win, st);
}

pub fn screen(win: &MainWindow, typing: bool) -> Screen {
    let sz = win.window().size().to_logical(win.window().scale_factor());
    let (w, h) = (sz.width as i32, win.get_hh() as i32);
    let bar = win.get_bar().round() as i32;
    let lw = win.get_left_w().round() as i32;
    let px = win.get_panel_x().round() as i32;
    let pw = win.get_panel_w().round() as i32;
    let panel = Pane::new("panel", px, 0, pw, h)
        .child(Pane::new("players", px, 62, pw, 170))
        .child(Pane::new("graph", px, 232, pw, 190))
        .child(Pane::new("stats", px, 422, pw, 130))
        .child(Pane::new("info", px, 552, pw, h - 552));
    let mut s = Screen::new(w, h)
        .pane(Pane::new("aids", 0, 0, lw, bar))
        .pane(Pane::new("board", 0, bar, lw, h - 2 * bar))
        .pane(Pane::new("nav", 0, h - bar, lw, bar))
        .pane(panel);
    s.typing = typing;
    s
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

fn open_dialog(win: &MainWindow, a: &mut App, which: u8) {
    a.dialog = which;
    a.dialog_error.clear();
    match which {
        1 => a.open_save_browser(false),
        2 => {
            a.open_load_browser();
            win.set_load_fast(a.cfg.b("general/load_fast_analysis", false));
            win.set_load_rewind(a.cfg.b("general/load_sgf_rewind", true));
        }
        3 => {
            let (bx, _) = a.game.board_size().unwrap_or((19, 19));
            win.set_ng_size(bx);
            win.set_ng_komi(format!("{}", a.game.komi()).into());
            win.set_ng_handicap(a.game.tree.handicap() as i32);
            let ru = match a.game.rules() {
                Rules::Name(n) => n,
                _ => "japanese".into(),
            };
            win.set_ng_rules(ru.into());
        }
        4 => a.dialog_text = about_text(),
        _ => {}
    }
}

fn run_command(win: &MainWindow, a: &mut App, id: usize) {
    if let Some(pad) = a.seat_menu.take() {
        match id {
            C_CARD => {
                a.toggle_card();
                return;
            }
            C_LEAVE => {
                a.leave_seat(&pad);
                return;
            }
            C_PASS | C_UNDO | C_RESIGN | C_TEXT_LARGER | C_TEXT_SMALLER | C_FULL_SCREEN => {}
            _ => return,
        }
    }
    match id {
        C_NEW => a.open_form(forms::FormId::NewGame),
        C_SAVEAS => a.open_save_browser(true),
        C_REANALYZE => a.open_form(forms::FormId::ReAnalyze),
        C_TSUMEGO => a.open_form(forms::FormId::Tsumego),
        C_EXTRA => a.analyze_extra(),
        C_EQUALIZE => {
            a.analyze_mode(ExtraMode::Equalize);
        }
        C_SWEEP => {
            a.analyze_mode(ExtraMode::Sweep);
        }
        C_ALTERNATIVE => {
            a.analyze_mode(ExtraMode::Alternative);
        }
        C_LOCAL => {
            a.analyze_mode(ExtraMode::Local);
        }
        C_SELBOX => a.select_box(),
        C_INSERT => a.insert_toggle(),
        C_PLAYTOEND => a.selfplay_to_end(),
        c if (C_LANG..C_LANG + go::i18n::LANGUAGES.len()).contains(&c) => a.set_language(go::i18n::LANGUAGES[c - C_LANG].0),
        C_LOAD => open_dialog(win, a, 2),
        C_SAVE => open_dialog(win, a, 1),
        C_ABOUT => open_dialog(win, a, 4),
        C_HELP => a.toggle_card(),
        c if C_CONTROLS.contains(&c) => a.choose_controls([Controls::Keyboard, Controls::Pad, Controls::Auto][c - C_CONTROLS[0]]),
        C_UNDO => a.undo(),
        C_PASS => {
            a.pass();
        }
        C_RESIGN => a.resign_now(),
        C_PLAYERS => a.open_form(forms::FormId::Players),
        C_CLOCK => a.open_form(forms::FormId::Clock),
        C_TEACH => a.open_form(forms::FormId::Teacher),
        C_AIDS_RULE => {
            let off = !a.aids_rule_off;
            a.set_aids_rule(off);
        }
        C_AISET => a.open_form(forms::FormId::Ai),
        C_SETTINGS => a.open_form(forms::FormId::Settings),
        C_LEARN => a.open_form(forms::FormId::Learn),
        C_NET => a.open_form(forms::FormId::Network),
        C_ANALOG => a.open_analog(),
        C_LOBBY => a.open_lobby(None),
        C_REPORT => a.open_form(forms::FormId::Report),
        C_AIDS_USED => a.open_form(forms::FormId::AidsUsed),
        C_COMMENTARY => {
            if a.can_commentary() {
                a.ask_commentary();
            }
        }
        C_LINES => a.ask_lines(),
        C_ANNOTATED => a.save_annotated(false),
        C_REVIEW_PREV => a.review_key(-1),
        C_REVIEW_NEXT => a.review_key(1),
        C_REVIEW_VAR => a.review_var(),
        C_REPLAY => {
            if !a.replay_saved() {
                open_dialog(win, a, 2);
            }
        }
        C_OPEN_FOLDER => a.open_saved_folder(),
        C_FIRST => a.nav(-2),
        C_PREV => a.nav(-1),
        C_NEXT => a.nav(1),
        C_LAST => a.nav(2),
        C_ROTATE => a.rotate(),
        C_TREE => a.toggle_tree_view(),
        C_PONDER => a.toggle_ponder(),
        C_ANALYZE_ALL => a.analyze_line(),
        C_COPY => a.copy_sgf(),
        C_PASTE => a.paste_sgf(),
        C_ZEN => a.zen = (a.zen + 1) % 3,
        C_TEXT_LARGER | C_TEXT_SMALLER => {
            a.text_zoom.step(if id == C_TEXT_LARGER { 1 } else { -1 }, win.window());
            if !a.text_zoom.note.is_empty() {
                a.status = a.text_zoom.note.clone();
            }
        }
        C_TEXT_NORMAL => {
            a.text_zoom.reset(win.window());
        }
        C_FULL_SCREEN => {
            a.win_mode.toggle(win.window());
            a.status = a.win_mode.note().into();
        }
        C_WINDOW_SIZE => {
            a.win_mode.step_size(1, win.window());
            a.status = format!("Window size: {} (kept for the next start).", a.win_mode.size_text());
        }
        C_STOP => a.stop_analysis(),
        C_RESET => a.reset_analysis(),
        C_AIMOVE => a.ai_move_now(),
        C_PREVMISTAKE => a.nav(-3),
        C_NEXTMISTAKE => a.nav(3),
        C_BRANCHBACK => a.nav(-4),
        C_MAINBACK => a.nav(-6),
        C_BRANCHUP => a.switch_branch(-1),
        C_BRANCHDOWN => a.switch_branch(1),
        C_VAR_START => {
            if a.play_mode != 1 {
                a.set_play_mode(1);
                a.request_analysis();
            }
            a.say("Analysis mode: click a point to try a move there (a new variation; the game stays as it was). Up / Down: other variations, Shift+B: back to the game.", false);
        }
        C_DELNODE => a.tree_key_action("delete"),
        C_MAKEMAIN => a.tree_key_action("main"),
        C_COLLAPSE => a.tree_key_action("collapse"),
        C_PAUSE => a.toggle_clock_pause(),
        C_QUIET => a.toggle_ponder_quiet(true),
        C_COORDS => a.aids.coords = !a.aids.coords,
        A_NEXT | A_DOTS | A_TOP | A_POLICY | A_OWN | A_NUMS | A_PANEL => toggle_aid(a, id),
        _ => {}
    }
}

fn toggle_aid(a: &mut App, id: usize) {
    if a.aids_ruled_off() && matches!(id, A_DOTS | A_TOP | A_POLICY | A_OWN | A_PANEL) {
        return;
    }
    match id {
        A_PANEL => {
            a.toggle_panel_aid();
            return;
        }
        A_NEXT => a.aids.next = !a.aids.next,
        A_DOTS => a.aids.dots = !a.aids.dots,
        A_TOP => a.aids.top = !a.aids.top,
        A_POLICY => a.aids.policy = !a.aids.policy,
        A_OWN => a.aids.own = !a.aids.own,
        A_NUMS => a.aids.nums = !a.aids.nums,
        _ => {}
    }
    if a.aids.wants_engine() {
        a.request_analysis();
    }
}

fn fb_apply(win: &MainWindow, a: &mut App, ev: iq_common::files::Event) {
    fb_apply_inner(win, a, ev);
    if a.fb.is_none() {
        win.invoke_focus_host();
    }
}

fn fb_apply_inner(win: &MainWindow, a: &mut App, ev: iq_common::files::Event) {
    let Some(p) = a.fb_handle(ev) else { return };
    let path = p.display().to_string();
    let name = p.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let result: Result<(), String> = if a.dialog == 1 {
        a.save_sgf_text().and_then(|text| {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            std::fs::write(&p, text).map_err(|e| format!("Could not save {name}: {e}"))?;
            if a.fb_save_as {
                if let Some(dir) = p.parent() {
                    a.cfg.set("general/sgf_save", serde_json::json!(dir.display().to_string()));
                    let _ = a.cfg.save();
                }
            }
            a.last_saved = Some(path.clone());
            a.say(format!("Saved {path}"), false);
            Ok(())
        })
    } else {
        match std::fs::read(&p) {
            Ok(bytes) => {
                let (fast, rewind) = (win.get_load_fast(), win.get_load_rewind());
                a.cfg.set("general/load_fast_analysis", serde_json::json!(fast));
                a.cfg.set("general/load_sgf_rewind", serde_json::json!(rewind));
                let _ = a.cfg.save();
                a.load_sgf_with(&bytes, fast, rewind).map(|()| {
                    a.last_saved = Some(path.clone());
                    a.say(format!("Loaded {path}"), false);
                })
            }
            Err(e) => Err(format!("Could not open {name}: {e}")),
        }
    };
    match result {
        Ok(()) => {
            if let Some(d) = p.parent() {
                iq_common::files::remember_recent(&mut a.recent_dirs, d, 6);
            }
            a.fb_close();
        }
        Err(e) => {
            if let Some(b) = a.fb.as_mut() {
                b.fail(&e);
            }
        }
    }
}

fn sync_fb(win: &MainWindow, st: &Rc<RefCell<App>>) {
    let mut a = st.borrow_mut();
    if !std::mem::take(&mut a.fb_dirty) {
        return;
    }
    match a.fb.as_ref() {
        Some(b) => {
            win.set_fb_data(iq_ui::file_browser_data!(b, FileBrowserData, FbRow, FbPlace));
            win.set_fb_open(true);
        }
        None => win.set_fb_open(false),
    }
}

fn dialog_ok(win: &MainWindow, a: &mut App) {
    let result: Result<(), String> = match a.dialog {
        1 | 2 => return fb_apply(win, a, iq_common::files::Event::Accept),
        3 => {
            let (size, komi, ha, ru) = (win.get_ng_size(), win.get_ng_komi().to_string(), win.get_ng_handicap(), win.get_ng_rules().to_string());
            a.new_game_from_dialog(size, &komi, ha as i64, &ru)
        }
        7 => {
            a.close_commentary();
            Ok(())
        }
        _ => Ok(()),
    };
    match result {
        Ok(()) => {
            a.dialog = 0;
            a.dialog_error.clear();
        }
        Err(e) => a.dialog_error = e,
    }
}

pub fn tick(win: &MainWindow, st: &Rc<RefCell<App>>) -> bool {
    thread_local! {
        static AWAKE: RefCell<iq_common::awake::AwakeWhile> = RefCell::new(Default::default());
    }
    let on = st.borrow().net_game_on();
    AWAKE.with(|w| w.borrow_mut().set(on, "A game of Go is being played"));
    let (changed, clock) = {
        let mut a = st.borrow_mut();
        let c = a.step();
        (c || a.pv_animating(), a.timer.running())
    };
    if changed {
        sync(win, st);
    } else if clock {
        sync_clock(win, &st.borrow());
    }
    changed
}

pub fn build() -> (MainWindow, Rc<RefCell<App>>) {
    let win = MainWindow::new().expect("window");
    let st = Rc::new(RefCell::new(App::new()));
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
            sync(&$wv, &s);
        });
    }};
}

fn wire_file_browser(win: &MainWindow, st: &Rc<RefCell<App>>) {
    use iq_common::files::Event;
    use iq_ui::filebrowser::event_for;
    hook!(win, st, on_fb_select, |win, a, i| { fb_apply(&win, &mut a, event_for("select", i)); });
    hook!(win, st, on_fb_open_row, |win, a, i| { fb_apply(&win, &mut a, event_for("open", i)); });
    hook!(win, st, on_fb_place, |win, a, i| { fb_apply(&win, &mut a, event_for("place", i)); });
    hook!(win, st, on_fb_up, |win, a| { fb_apply(&win, &mut a, Event::Up); });
    hook!(win, st, on_fb_navigate, |win, a, n| { fb_apply(&win, &mut a, Event::Navigate(n)); });
    hook!(win, st, on_fb_activate, |win, a| { fb_apply(&win, &mut a, Event::Activate); });
    hook!(win, st, on_fb_choose, |win, a| { fb_apply(&win, &mut a, Event::Accept); });
    hook!(win, st, on_fb_name_edited, |win, a, t| { fb_apply(&win, &mut a, Event::NameEdited(t.to_string())); });
    hook!(win, st, on_fb_confirm_yes, |win, a| { fb_apply(&win, &mut a, Event::ConfirmYes); });
    hook!(win, st, on_fb_confirm_no, |win, a| { fb_apply(&win, &mut a, Event::ConfirmNo); });
    hook!(win, st, on_fb_cancel, |win, a| { a.fb_close(); a.maybe_start_ai(); win.invoke_focus_host(); });
}

fn set_lobby_fields(l: &mut iq_sgwplay::lobby::LobbyModel, win: &MainWindow) {
    l.set_port(win.get_lobby_port().as_str());
    l.set_host_password(win.get_lobby_password().as_str());
    l.set_address(win.get_lobby_address().as_str());
    l.set_join_name(win.get_lobby_join_name().as_str());
    l.set_join_password(win.get_lobby_join_password().as_str());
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

fn wire(win: &MainWindow, st: &Rc<RefCell<App>>) {
    hook!(win, st, on_board_clicked, |_w, a, c, r| {
        let (bx, by) = a.game.board_size().unwrap_or((19, 19));
        let (c, r) = view::from_display(a.rotation % 4, (bx, by), c, r);
        a.pv = None;
        if (0..bx).contains(&c) && (0..by).contains(&r) {
            let occupied = a.game.board.get(r as usize).and_then(|row| row.get(c as usize)).is_some_and(|&ch| ch >= 0);
            if occupied {
                a.show_pv_of_stone(c, r);
            } else if !a.keys_off && a.mouse_may_move() {
                a.play_at(c, r);
            }
        }
    });
    hook!(win, st, on_board_hover, |_w, a, c, r, x, y, st| { a.board_hover(c, r, x, y, st); });
    hook!(win, st, on_tab_released, |_w, a| { a.who_open = false; });
    hook!(win, st, on_board_leave, |_w, a| { a.board_leave(); });
    hook!(win, st, on_board_middle, |_w, a| { a.pv_play(); });
    hook!(win, st, on_board_wheel, |_w, a, d| { a.wheel(d); });
    hook!(win, st, on_board_roi, |_w, a, phase, c, r| { a.roi_pointer(phase, c, r); });
    hook!(win, st, on_pass, |_w, a| {
        if !a.keys_off && a.mouse_may_move() {
            a.pass();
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
            set_lobby_fields(l, &win);
        }
    });
    hook!(win, st, on_lobby_ok, |win, a| {
        if let Some(l) = a.lobby.as_mut() {
            set_lobby_fields(l, &win);
        }
        a.lobby_finish();
    });
    hook!(win, st, on_lobby_cancel, |_w, a| { a.close_lobby(); });
    hook!(win, st, on_chat_send, |win, a, t| {
        if a.chat_send(t.as_str()) {
            win.set_chat_input("".into());
        } else if t.trim().is_empty() && a.room.is_none() {
            a.chat.open = false;
            win.set_chat_focused(false);
            win.invoke_focus_host();
        }
    });
    hook!(win, st, on_chat_option_toggled, |_w, a| { a.chat_toggle_watchers(); });
    hook!(win, st, on_chat_close, |win, a| { a.chat.open = false; win.invoke_focus_host(); });
    hook!(win, st, on_lobby_setup_act, |_w, a, act, r, v, t| {
        if let Some(l) = a.lobby.as_mut() {
            iq_ui::lobby_setup_act(l, act.as_str(), r, v, t.as_str());
        }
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
    hook!(win, st, on_undo, |_w, a| { a.undo(); });
    hook!(win, st, on_resign, |win, a| { run_command(&win, &mut a, C_RESIGN); });
    hook!(win, st, on_nav, |_w, a, d| { a.nav(d); });
    hook!(win, st, on_tree_clicked, |_w, a, id| { a.goto(id as usize); });
    hook!(win, st, on_tree_context, |_w, a, id| { a.open_tree_menu(id as usize); });
    hook!(win, st, on_tree_hover, |_w, a, id| { a.tree_hover = if id >= 0 { Some(id as usize) } else { None }; });
    hook!(win, st, on_toggle, |_w, a, id| {
        let aid = match id { 1 => A_NEXT, 2 => A_DOTS, 3 => A_TOP, 4 => A_POLICY, 5 => A_OWN, 6 => A_NUMS, 10 => A_PANEL, _ => 0 };
        match id {
            8 => a.rotate(),
            9 => a.toggle_ponder(),
            _ if aid == 0 => a.aids.coords = !a.aids.coords,
            _ => toggle_aid(&mut a, aid),
        }
    });
    hook!(win, st, on_menu_activated, |win, a, id| { run_command(&win, &mut a, id as usize); });
    hook!(win, st, on_pause_clicked, |_w, a| { a.toggle_clock_pause(); });
    hook!(win, st, on_text_size, |win, a, d| { run_command(&win, &mut a, if d > 0 { C_TEXT_LARGER } else { C_TEXT_SMALLER }); });
    hook!(win, st, on_tab_changed, |_w, _a| {});
    hook!(win, st, on_notes_edited, |_w, a, text| {
        let cur = a.game.current;
        a.game.tree.nodes[cur].note = text.to_string();
    });
    hook!(win, st, on_dialog_ok, |win, a| { dialog_ok(&win, &mut a); });
    wire_file_browser(win, st);
    hook!(win, st, on_dialog_cancel, |win, a| { a.close_commentary(); a.dialog = 0; a.dialog_error.clear(); a.form = None; a.fb_close(); a.maybe_start_ai(); win.invoke_focus_host(); });
    hook!(win, st, on_commentary_clicked, |_w, a| { a.ask_commentary(); });
    hook!(win, st, on_review_prev, |_w, a| { a.review_key(-1); });
    hook!(win, st, on_review_next, |_w, a| { a.review_key(1); });
    hook!(win, st, on_review_var_clicked, |_w, a| { a.review_var(); });
    hook!(win, st, on_save_game_clicked, |_w, a| { a.save_annotated(false); });
    hook!(win, st, on_replay_clicked, |w, a| { run_command(&w, &mut a, C_REPLAY); });
    hook!(win, st, on_mode_changed, |_w, a, m| { a.set_play_mode(m as u8); a.request_analysis(); a.maybe_start_ai(); });
    hook!(win, st, on_player_clicked, |_w, a, _i| { a.open_form(forms::FormId::Players); });
    hook!(win, st, on_form_choice, |_w, a, row, d| { a.form_choice(row as usize, d); });
    hook!(win, st, on_form_toggle, |_w, a, row| { a.form_toggle(row as usize); });
    hook!(win, st, on_form_action, |_w, a, i| { a.form_action(i as usize); });
    hook!(win, st, on_form_accepted, |_w, a, row| { a.form_accepted(row as usize); });
    hook!(win, st, on_form_button, |_w, a, i| { a.form_button(i as usize); a.maybe_start_ai(); });
    {
        let s = st.clone();
        win.on_form_edited(move |row, text| s.borrow_mut().form_edit(row as usize, &text));
    }
    hook!(win, st, on_info_clicked, |_w, a, id| {
        let id = id as usize;
        a.advice_sel = if a.advice_sel == Some(id) { None } else { Some(id) };
    });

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
                sync(&win, &s);
                return true;
            }
            if a.left_prompt_up() {
                if !repeat && !ctrl && !alt && !meta {
                    a.left_key(text.as_str());
                }
                drop(a);
                sync(&win, &s);
                return true;
            }
            let t = text.to_lowercase();
            if !meta && a.win_mode.key(text.as_str(), ctrl, alt, win.window()) {
                a.status = a.win_mode.note().into();
                drop(a);
                sync(&win, &s);
                return true;
            }
            if a.text_zoom.key(text.as_str(), ctrl, alt, win.window()) {
                if !a.text_zoom.note.is_empty() {
                    a.status = a.text_zoom.note.clone();
                }
                drop(a);
                sync(&win, &s);
                return true;
            }
            if alt && !ctrl && !meta && t == "a" && win.get_dialog() == 0 && win.get_form_title().is_empty() && !win.get_lobby_open() {
                win.set_menu_open(false);
                run_command(&win, &mut a, C_ANALOG);
                drop(a);
                sync(&win, &s);
                return true;
            }
            if ctrl && !alt && (t == "k" || t == "\u{b}" || (shift && (t == "p" || t == "\u{10}"))) {
                let p = Palette::new(palette::entries(a.commands(), vec![]));
                show_palette(&win, &p);
                a.palette = Some(p);
                win.set_palette_open(true);
                return true;
            }
            let esc = text.as_str() == "\u{1b}";
            if a.in_room() && !ctrl && !alt && !meta && win.get_dialog() == 0 && win.get_form_title().is_empty() && !win.get_palette_open() && !win.get_lobby_open() && !win.get_menu_open() {
                if text.as_str() == "\n" || text.as_str() == "\r" || esc {
                    if esc {
                        a.room_leave();
                    } else if !repeat {
                        a.room_ready();
                    }
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
            }
            let overlay = win.get_dialog() != 0 || !win.get_form_title().is_empty() || win.get_palette_open() || win.get_lobby_open();
            if !alt && !meta && !ctrl && text.as_str() == String::from(char::from(slint::platform::Key::F1)) {
                a.toggle_card();
                drop(a);
                sync(&win, &s);
                return true;
            }
            if esc && !win.get_palette_open() && !win.get_zoomed() {
                if a.card_open {
                    a.card_open = false;
                    a.card_until = None;
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                if win.get_lobby_open() {
                    a.close_lobby();
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                if overlay {
                    drop(a);
                    win.invoke_dialog_cancel();
                    return true;
                }
            }
            if !typing && !win.get_zoomed() && !alt && !meta && !ctrl && !overlay {
                if text.as_str() == String::from(char::from(slint::platform::Key::F1)) {
                    a.toggle_card();
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                if text.as_str() == "\t" {
                    a.who_open = true;
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                if esc {
                    if win.get_menu_open() {
                        win.set_menu_open(false);
                    } else if a.escape_pressed() {
                        win.set_menu_open(true);
                    }
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                if (text.as_str() == "\n" || text.as_str() == "\r") && !win.get_menu_open() && a.enter_pressed() {
                    a.chat_toggle();
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
            }
            if !typing && !win.get_zoomed() && !alt && !meta && !overlay && !win.get_menu_open() {
                let (nav, cmd) = match help::board_key_raw(text.as_str(), ctrl, shift) {
                    Some(help::BoardAct::Nav(d)) => (Some(d), None),
                    Some(help::BoardAct::Cmd(c)) => (None, Some(c)),
                    _ => (None, None),
                };
                if let Some(d) = nav {
                    a.nav(d);
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                if let Some(c) = cmd {
                    run_command(&win, &mut a, c);
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
            }
            if !typing && !win.get_zoomed() && !alt && !meta {
                let act = help::file_key_raw(text.as_str(), ctrl, shift);
                let cmd = match act {
                    Some(help::BoardAct::Cmd(c)) => Some(c),
                    _ => None,
                };
                if act == Some(help::BoardAct::Ponder) {
                    a.toggle_ponder();
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                if let Some(c) = cmd {
                    run_command(&win, &mut a, c);
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
            }
            let k = key_input(&text, ctrl, alt, shift, meta, repeat, KeyOptions::default());
            let scr = screen(&win, typing);
            let out = a.zoom.handle_key(&scr, k);
            apply_zoom(&win, &a, out.effect);
            out.consumed
        });
    }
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
            sync(&win, &s);
        }
    });
    {
        let (w, s) = (win.as_weak(), st.clone());
        help::help_clicks(&win, move |c| {
            s.borrow_mut().help_click(c);
            sync(&w.unwrap(), &s);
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
    let (w, h) = std::env::var("GO_SHOT_SIZE")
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
    if let Some(z) = std::env::var("GO_SHOT_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) {
        let mut a = st.borrow_mut();
        a.text_zoom.zoom = z;
        a.text_zoom.apply(win.window());
        win.window().set_size(slint::PhysicalSize::new(w, h));
    }
    if let Ok(l) = std::env::var("GO_SHOT_LANG") {
        go::i18n::set_lang(&l);
    }
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        if let Ok(f) = std::env::var("GO_SHOT_SGF") {
            let bytes = match std::fs::read(&f) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("go: GO_SHOT_SGF: {f}: {e}");
                    return 1;
                }
            };
            if let Err(e) = a.load_sgf_bytes(&bytes) {
                eprintln!("go: {e}");
                return 1;
            }
        }
        if let Some(n) = std::env::var("GO_SHOT_MOVE").ok().and_then(|v| v.parse::<usize>().ok()) {
            let mut node = Tree::ROOT;
            for _ in 0..n {
                match a.game.tree.ordered_children(node).first() {
                    Some(&c) => node = c,
                    None => break,
                }
            }
            let _ = a.game.set_current_node(node);
        }
    }
    if let Ok(list) = std::env::var("GO_SHOT_AIDS") {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.engine_allowed = true;
        for aid in list.split(',') {
            match aid.trim() {
                "top" => a.aids.top = true,
                "dots" => a.aids.dots = true,
                "policy" => a.aids.policy = true,
                "own" => a.aids.own = true,
                _ => {}
            }
        }
        a.request_analysis();
        let cur = a.game.current;
        let parent = a.game.tree.node(cur).parent;
        drop(a);
        let t0 = Instant::now();
        while t0.elapsed() < std::time::Duration::from_secs(180) {
            let done = {
                let mut a = st.borrow_mut();
                a.poll_engine();
                a.game.tree.analysis_complete(cur) && parent.is_none_or(|p| a.game.tree.analysis_exists(p))
            };
            if done {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    if let Some(n) = std::env::var("GO_SHOT_ANALYZE").ok().and_then(|v| v.parse::<usize>().ok()) {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.engine_allowed = true;
        a.start_engine();
        let mut path = vec![Tree::ROOT];
        let mut node = Tree::ROOT;
        while path.len() <= n {
            match a.game.tree.ordered_children(node).first() {
                Some(&c) => {
                    node = c;
                    path.push(c);
                }
                None => break,
            }
        }
        if let Some(an) = a.analyzer.clone() {
            for &id in &path {
                an.request(&mut a.game.tree, id, true);
            }
        }
        drop(a);
        let t0 = Instant::now();
        while t0.elapsed() < std::time::Duration::from_secs(600) {
            let done = {
                let mut a = st.borrow_mut();
                a.poll_engine();
                path.iter().all(|&id| a.game.tree.analysis_complete(id))
            };
            if done {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if let Ok(out) = std::env::var("GO_SHOT_SAVE_SGF") {
            let mut a = st.borrow_mut();
            a.cfg.set("trainer/save_analysis", serde_json::json!(true));
            match a.save_sgf_text() {
                Ok(t) => {
                    let _ = std::fs::write(&out, t);
                    println!("go: wrote {out}");
                }
                Err(e) => eprintln!("go: {e}"),
            }
        }
        st.borrow_mut().shutdown();
    }
    if let Ok(list) = std::env::var("GO_SHOT_PLAYERS") {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        for part in list.split(';') {
            let Some((c, v)) = part.split_once('=') else { continue };
            let col = if c.trim() == "B" { Colour::B } else { Colour::W };
            match v.trim() {
                "human" => a.set_player(col, false, false, None),
                "teach" => a.set_player(col, false, true, None),
                s => a.set_player(col, true, false, Some(s)),
            }
        }
    }
    if std::env::var_os("GO_SHOT_START").is_some() {
        st.borrow_mut().run_start_action(together_ui::StartAction::Nothing);
    }
    if let Ok(what) = std::env::var("GO_SHOT_LEARN") {
        let mut a = st.borrow_mut();
        let p: Vec<&str> = what.split(':').collect();
        let r = match p.as_slice() {
            ["lesson", n] => a.learn_open_lesson(n.parse::<usize>().unwrap_or(1) - 1),
            ["problem", set, n] => a.learn_open_problem(set, n.parse::<i64>().unwrap_or(1) - 1, false),
            _ => Err("GO_SHOT_LEARN: lesson:<n> or problem:<set>:<n>".into()),
        };
        if let Err(e) = r {
            eprintln!("go: {e}");
            return 1;
        }
    }
    if std::env::var("GO_SHOT_FORM").as_deref() == Ok("lobby") {
        st.borrow_mut().open_lobby(None);
    } else if let Some(which @ ("fbsave" | "fbsaveas" | "fbload")) = std::env::var("GO_SHOT_FORM").ok().as_deref() {
        let mut a = st.borrow_mut();
        match which {
            "fbsave" => a.open_save_browser(false),
            "fbsaveas" => a.open_save_browser(true),
            _ => {
                a.open_load_browser();
                win.set_load_fast(a.cfg.b("general/load_fast_analysis", false));
                win.set_load_rewind(a.cfg.b("general/load_sgf_rewind", true));
            }
        }
    } else if std::env::var("GO_SHOT_FORM").as_deref() == Ok("about") {
        run_command(&win, &mut st.borrow_mut(), C_ABOUT);
    } else if let Ok(f) = std::env::var("GO_SHOT_FORM") {
        let mut a = st.borrow_mut();
        let id = match f.as_str() {
            "players" => forms::FormId::Players,
            "ai" => forms::FormId::Ai,
            "clock" => forms::FormId::Clock,
            "teacher" => forms::FormId::Teacher,
            "settings" => forms::FormId::Settings,
            "network" => forms::FormId::Network,
            "learn" => forms::FormId::Learn,
            "newgame" => forms::FormId::NewGame,
            "saveas" => forms::FormId::SaveAs,
            "reanalyze" => forms::FormId::ReAnalyze,
            "tsumego" => forms::FormId::Tsumego,
            "recovery" => forms::FormId::Recovery,
            "aidsused" => forms::FormId::AidsUsed,
            _ => forms::FormId::Report,
        };
        a.open_form(id);
        if let (forms::FormId::Ai, Ok(s)) = (id, std::env::var("GO_SHOT_AI")) {
            a.form_pick_strategy(&s);
        }
    }
    if std::env::var_os("GO_SHOT_COUCH").is_some() {
        let mut a = st.borrow_mut();
        a.cfg.set("timer/main_time", serde_json::json!(10));
        let _ = a.net_host("Player", 0, "B", "shot", "127.0.0.1");
        a.seat_title = "Black, Player".into();
        a.aids.top = true;
        a.aids.own = true;
        if let Some(n) = a.net.as_mut() {
            n.peer_aids = Some(vec!["territory".into()]);
        }
        let _ = a.step();
    }
    if let Ok(spec) = std::env::var("GO_SHOT_CLOCK") {
        let mut a = st.borrow_mut();
        let mut node = 0.0;
        let mut run = false;
        for part in spec.split(';') {
            let Some((k, v)) = part.split_once('=') else { continue };
            match k.trim() {
                c @ ("B" | "W") => {
                    let mut s4 = [0.0; 4];
                    for (i, x) in v.split(':').filter_map(|x| x.trim().parse::<f64>().ok()).take(4).enumerate() {
                        s4[i] = x;
                    }
                    a.timer.set_side_state(usize::from(c == "W"), &s4);
                }
                "node" => node = v.trim().parse().unwrap_or(0.0),
                "run" => run = v.trim() == "1",
                _ => {
                    for kv in part.split(',') {
                        let Some((k, v)) = kv.split_once('=') else { continue };
                        let key = match k.trim() {
                            "main" => "timer/main_time",
                            "len" => "timer/byo_length",
                            "periods" => "timer/byo_periods",
                            "stones" => "timer/canadian_stones",
                            "cmin" => "timer/canadian_minutes",
                            "kind" => "timer/kind",
                            "hcol" => "timer/handicap_colour",
                            "hmain" => "timer/handicap_main_time",
                            "hlen" => "timer/handicap_byo_length",
                            "hperiods" => "timer/handicap_byo_periods",
                            "hstones" => "timer/handicap_canadian_stones",
                            "hcmin" => "timer/handicap_canadian_minutes",
                            "hon" => {
                                a.cfg.set("timer/handicap_on", serde_json::json!(v.trim() == "1"));
                                continue;
                            }
                            _ => continue,
                        };
                        let val = v.trim().parse::<f64>().map(|n| serde_json::json!(n)).unwrap_or_else(|_| serde_json::json!(v.trim()));
                        a.cfg.set(key, val);
                    }
                }
            }
        }
        let (cfg, cur, next) = (a.cfg.clone(), a.game.current, play::idx(a.next_player()));
        a.timer.paused = false;
        let t0 = Instant::now();
        a.timer.tick_at(t0, &cfg, cur, true, next, true);
        a.timer.tick_at(t0 + std::time::Duration::from_secs_f64(node), &cfg, cur, true, next, true);
        a.timer.paused = !run;
    }
    if std::env::var_os("GO_SHOT_TREE").is_some() {
        st.borrow_mut().toggle_tree_view();
    }
    if let Ok(list) = std::env::var("GO_SHOT_REVIEW") {
        let mut a = st.borrow_mut();
        for t in list.split(',').map(str::trim) {
            match t {
                "j" => a.review_key(1),
                "J" => a.review_key(-1),
                "v" => a.review_var(),
                "r" => a.nav(1),
                "l" => a.nav(-1),
                "s" => a.save_annotated(false),
                _ => {}
            }
        }
    }
    if let Ok(tab) = std::env::var("GO_SHOT_TAB") {
        win.set_info_tab(match tab.as_str() {
            "details" => 1,
            "notes" => 2,
            "advice" => 3,
            "tree" => 4,
            _ => 0,
        });
    }
    sync(&win, &st);
    if let Ok(pad) = std::env::var("GO_SHOT_PAD") {
        st.borrow_mut().pad_key_shown = true;
        for t in pad.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let q: Vec<(String, String, bool)> = t.split('+').map(|b| ("shot".to_string(), b.to_string(), false)).collect();
            padlayer::run(&win, &st, q);
            sync(&win, &st);
        }
    }
    let crop = if std::env::var_os("GO_SHOT_CROP").is_some() {
        st.borrow().form.as_ref().map(|f| {
            let (dw, dh) = ((f.w as u32).min(w - 40), (f.height() as u32).min(h - 30));
            ((w - dw) / 2, (h - dh) / 2, dw, dh)
        })
    } else {
        None
    };
    let rc = match shot::render_png_crop(&sw, w, h, path, crop) {
        Ok(()) => {
            println!("go: wrote {path} ({w}x{h})");
            0
        }
        Err(e) => {
            eprintln!("go: {e}");
            1
        }
    };
    st.borrow_mut().shutdown();
    rc
}

pub fn fit_size(win: (u32, u32), mon: (u32, u32)) -> Option<(u32, u32)> {
    if mon.0 < 320 || mon.1 < 240 {
        return None;
    }
    let (mw, mh) = (mon.0, mon.1 * 92 / 100);
    (win.0 > mw || win.1 > mh).then(|| (win.0.min(mw), win.1.min(mh)))
}

fn fit_to_monitor(w: &slint::Window) {
    use slint::winit_030::{winit, WinitWindowAccessor};
    let mon = w.with_winit_window(|ww: &winit::window::Window| ww.current_monitor().map(|m| (m.size().width, m.size().height))).flatten();
    let s = w.size();
    if let Some((ww, hh)) = mon.and_then(|m| fit_size((s.width, s.height), m)) {
        w.set_size(slint::PhysicalSize::new(ww, hh));
    }
}

pub fn run() -> i32 {
    if let Ok(path) = std::env::var("GO_SHOT") {
        return run_shot(&path);
    }
    let (win, st) = build();
    iq_ui::app_id();
    st.borrow_mut().annot.auto = true;
    {
        let (w, s) = (win.as_weak(), st.clone());
        slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
            if let Some(win) = w.upgrade() {
                let mut a = s.borrow_mut();
                if let Some(screen) = a.screen_wanted.filter(|s| *s >= 0) {
                    a.win_mode.seat = Some(screen);
                }
                a.win_mode.start(win.window());
                if !a.win_mode.is_full && a.win_mode.seat.is_none() {
                    fit_to_monitor(win.window());
                }
                a.text_zoom.apply(win.window());
                drop(a);
                sync(&win, &s);
            }
        });
    }
    let smoke = std::env::var_os("SGW_SMOKE").is_some();
    st.borrow_mut().set_audio_mode(App::audio_mode_for_run(smoke));
    if smoke {
        st.borrow_mut().engine_allowed = false;
    } else {
        let katrain = std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".katrain/config.json"));
        let cfg = settings::Config::first_run(&settings::config_path(), katrain.as_deref());
        go::i18n::set_lang(&cfg.s("general/lang", "en"));
        st.borrow_mut().cfg = cfg;
        st.borrow_mut().load_mode_aids();
        sync(&win, &st);
    }
    if !smoke {
        let mut a = st.borrow_mut();
        a.pad_source = Box::new(iq_sgwplay::pads::GilrsPads::new().with_right_stick());
        a.lan_browser = true;
        a.announce = true;
        a.spawn_children = true;
        if !a.start_child_role(iq_sgwplay::local::child_role(net::DEFAULT_PORT as i64)) {
            a.run_start_action(together_ui::lobby_on_start());
        }
        drop(a);
        sync(&win, &st);
    }
    if let Some(f) = std::env::args().skip(2).find(|a| a.to_lowercase().ends_with(".sgf")) {
        if let Ok(bytes) = std::fs::read(&f) {
            let _ = st.borrow_mut().load_sgf_bytes(&bytes);
            sync(&win, &st);
        }
    }
    {
        let (w, s) = (win.as_weak(), st.clone());
        let pad_tick = slint::Timer::default();
        pad_tick.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(33), move || {
            let Some(win) = w.upgrade() else { return };
            let mut changed = s.borrow_mut().pump_pads(Instant::now());
            changed |= padnav::run(&win, &s);
            if changed {
                sync(&win, &s);
            }
        });
        std::mem::forget(pad_tick);
    }
    let (w, s) = (win.as_weak(), st.clone());
    let tick = slint::Timer::default();
    tick.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(100), move || {
        if let Some(win) = w.upgrade() {
            self::tick(&win, &s);
        }
    });
    let s2 = st.clone();
    win.window().on_close_requested(move || {
        s2.borrow_mut().shutdown();
        slint::CloseRequestResponse::HideWindow
    });
    if smoke {
        let quit = slint::Timer::default();
        quit.start(slint::TimerMode::SingleShot, std::time::Duration::from_secs(2), || {
            let _ = slint::quit_event_loop();
        });
        win.run().expect("run");
        st.borrow_mut().shutdown();
        println!("go: smoke ok");
        return 0;
    }
    win.run().expect("run");
    st.borrow_mut().win_mode.remember(win.window());
    st.borrow_mut().shutdown();
    0
}
