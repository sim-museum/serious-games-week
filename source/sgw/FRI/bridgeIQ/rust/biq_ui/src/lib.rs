// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod after;
pub mod variations;
pub mod awake;
pub mod table_aids;
pub mod analog;
pub mod analog_live;
pub mod camtricks;
pub mod evalactions;
pub mod evalactions_ui;
pub mod hover;
pub mod testenv;
pub mod ai;
pub mod ai_books;
pub mod analysis;
pub mod analysis_ui;
pub mod beliefs;
pub mod blunder;
pub mod sigwarn;
pub mod coach;
pub mod ddmid;
pub mod lessons;
pub mod lessons_ui;
pub mod compare;
pub mod dealfile;
pub mod fake_llm;
pub mod matchctl;
pub mod deck;
pub mod headless;
pub mod local;
pub mod pad;
pub mod padlayer;
pub mod prefs;
pub mod commands_extra;
pub mod competeq;
pub mod dealfilter;
pub mod defence;
pub mod forms;
pub mod printout;
pub mod paths;
pub mod quiz;
pub mod teach_ui;
pub mod rooms;
pub mod rubber;
mod scores;
pub mod scoretab;
pub mod youare;
pub mod entry;
pub mod fontscale;
pub mod mnemonics;
pub mod altkeys;
pub mod seating;
pub mod simboth;
pub mod together;
pub mod hostleft;
pub mod view;
pub mod viewtext;
pub mod suittext;
pub mod whatif;
pub mod whatif_ui;
pub mod u10;
pub mod u11;
pub mod u11_text;
pub mod u13;
pub mod u13_lin;
pub mod u13_flow;
pub mod flow_ui;
pub mod flowtree;
pub mod u13_sim;
pub mod u13_mini;
pub mod u14;
pub mod u14_lead;
pub mod u14_one;
pub mod u14_rules;
pub mod lessondeck;
pub mod infer;
pub mod plan;
pub mod plan_ui;
pub mod toolwin;
pub mod annotate;
pub mod annotate_pdf;
pub mod pbn_check;
pub mod annotate_ui;

use biq_core::bidding_systems::list_systems;
use biq_core::board_log::{self, BoardLog};
use biq_core::hand_evaluation as he;
use biq_core::game::{self, Actor, Env, Game, Phase, Settings};
use biq_core::models::*;
use biq_core::play::declarer_search as ds;
use iq_common::palette::{self, Command, MenuNode, Palette, PaletteEvent, PaletteKey};
use iq_common::zoom::{Effect, NumpadZoom, Pane, Screen};
use iq_ui::{key_input, palette_rows, palette_selected, KeyOptions};
use slint::platform::Key;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

slint::include_modules!();

pub fn run() -> i32 {
    let role = iq_sgwplay::local::child_role(seating::DEFAULT_PORT);
    if let Some(role) = &role {
        local::isolate_child(role);
    }
    local::install_crash_report(&role.as_ref().map_or("table".to_string(), |r| format!("seat{}", r.seat)));
    paths::setup_package_env();
    let code = run_window();
    game::exit_clean(code)
}

fn run_window() -> i32 {
    let win = match MainWindow::new() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("Bridge: cannot open the window: {e}");
            return 1;
        }
    };
    iq_ui::app_id();
    let first = std::env::var("BIQ_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or_else(|| {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() as i64).unwrap_or(0);
        1 + n % 999
    });
    let ctl = Ctl::new(&win, paths::find_env(), first);
    let layout = if std::env::var_os("SGW_SMOKE").is_none() { ctl.restore_layout(&win) } else { None };
    pad::set_source(Box::new(iq_sgwplay::pads::GilrsPads::new().with_right_stick()));
    ctl.start_pad_timer();
    ctl.apply_font_scale(&win);
    let _fs_timer = slint::Timer::default();
    {
        let (c, w) = (ctl.clone(), win.as_weak());
        _fs_timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(250), move || {
            if let Some(w) = w.upgrade() {
                c.apply_font_scale(&w);
            }
        });
    }
    let _awake_timer = slint::Timer::default();
    {
        let c = ctl.clone();
        _awake_timer.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), move || {
            c.keep_awake();
        });
    }
    let child = iq_sgwplay::local::child_role(seating::DEFAULT_PORT);
    let _wm_timer = slint::Timer::default();
    {
        let (c, w) = (ctl.clone(), win.as_weak());
        _wm_timer.start(slint::TimerMode::SingleShot, std::time::Duration::from_millis(30), move || {
            if let Some(w) = w.upgrade() {
                c.window_start(&w);
            }
        });
    }
    if child.is_none() {
        ctl.resume_saved_match();
    }
    let smoke = std::env::var_os("SGW_SMOKE").is_some();
    if child.is_some() {
        ctl.start_child(child.clone());
    } else if smoke {
        if let Some(sg) = seating::from_env() {
            ctl.set_seating(sg.seat, sg.partner_human);
            ctl.set_partner_computer(sg.partner_computer);
        }
        ctl.start();
    } else {
        ctl.run_start_action(together::lobby_on_start());
    }
    if layout.is_some_and(|l| l.analysis) {
        ctl.an_show(true);
    }
    let _smoke = std::env::var_os("SGW_SMOKE").is_some().then(|| {
        let quit = slint::Timer::default();
        quit.start(slint::TimerMode::SingleShot, std::time::Duration::from_secs(2), || {
            eprintln!("biq: smoke ok");
            let _ = slint::quit_event_loop();
        });
        quit
    });
    let exit_test = std::env::var("BIQ_EXIT_TEST").ok();
    let _exit_test_timer = exit_test.as_ref().map(|_| {
        let t = slint::Timer::default();
        let w = win.as_weak();
        t.start(slint::TimerMode::SingleShot, std::time::Duration::from_millis(1500), move || {
            let c = toolwin::Content { title: "Strategy plan".into(), heading: "Strategy plan".into(), text: "-".into(), ..Default::default() };
            let _ = toolwin::open(toolwin::PLAN, &c, None);
            if let Some(w) = w.upgrade() {
                w.window().dispatch_event(slint::platform::WindowEvent::CloseRequested);
            }
        });
        t
    });
    let code = match win.run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("Bridge: {e}");
            1
        }
    };
    iq_common::procs::exit_watchdog(exit_watchdog(), code, "Bridge");
    if exit_test.as_deref() == Some("stuck") {
        let shared = ctl.shared.clone();
        std::thread::spawn(move || {
            let _held = shared.lock();
            std::thread::sleep(std::time::Duration::from_secs(3600));
        });
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    toolwin::close_all();
    if child.is_none() && !smoke {
        ctl.window_remember(&win);
        ctl.save_layout(&win);
    }
    if child.is_none() {
        ctl.autosave_at_close();
    }
    {
        let s = ctl.shared.lock().unwrap();
        let role = match s.net.as_ref().map(|n| &n.role) {
            Some(together::Role::Host(h)) => format!("hosting, {} guest(s)", h.table.server.guest_seats().len()),
            Some(together::Role::Guest(_)) => "a guest".to_string(),
            None => "no table".to_string(),
        };
        let board = s.game.as_ref().map(|g| format!("board {} {:?}", g.board.board_number, g.phase)).unwrap_or_default();
        local::log_exit(&child.as_ref().map_or("table".to_string(), |r| format!("seat{}", r.seat)), &format!("{role}, {board}, {} copies", s.children.len()));
    }
    ctl.shutdown();
    code
}

pub fn exit_watchdog() -> Duration {
    let s = std::env::var("BIQ_EXIT_WATCHDOG_S").ok().and_then(|v| v.parse::<f32>().ok()).filter(|s| *s > 0.0).unwrap_or(30.0);
    Duration::from_secs_f32(s)
}

pub fn shared_ui_dir() -> &'static str {
    iq_ui::slint_dir()
}

pub const KEYS_TEXT: &str = "Bidding\n  1-7 then c d h s n   the call (1c ... 7n); Esc or Backspace clears a half-typed call\n  p   Pass\n  x   Double (or Redouble when only that is legal),  r   Redouble\n\nCard play (your turn, South or dummy)\n  Left / Right   move the selection over your legal cards,  Enter or Space   play it\n  s h d c then a k q j t 9 ... 2   play that card directly (t = ten)\n\nCompare screen (the board is over, both rooms in)\n  Right / Left   one card on or back,  Down or PageDown / Up or PageUp   one trick,  Home / End   the ends,  Esc   closes\n\nAnywhere\n  Ctrl+N   new deal      Ctrl+H   hint        Ctrl+Z   undo\n  Ctrl+L   claim         Ctrl+K   command palette (every command, by typing)\n  Ctrl+/   this list     Ctrl+Q   quit\n  Ctrl+Shift+H   open all hands (PyQt's Ctrl+H is Hint here)     Ctrl+B   bidding information on / off\n  Ctrl+PgUp   previous deal     Ctrl+Shift+R   repeat deal     Ctrl+O   open a deal file     Ctrl+S   save deals     Ctrl+T   chat (at a table with other people)\n  F1-F9 or numpad 1-9   magnify a part of the table, the same key or Esc returns; numpad 0 / F10 flips\n\nThe buttons of the bottom bar (the key is also in the button's tip)\n  Next deal   Ctrl+N       Next card   Space        Hint   Ctrl+H          Undo   Ctrl+Z\n  Claim   Ctrl+L           Evaluate   Ctrl+E        Autoplay   Ctrl+A      Review   Ctrl+R\n  Scores   Ctrl+M          Hint (AI)   Ctrl+I       Compare   Ctrl+3      DD review   Ctrl+D\n  Ctrl+G   the strategy plan / AI analysis window (a window of its own beside the table) to the front\n  Ctrl+1 / Alt+T / Esc   from the analysis view back to the table (Esc closes an open box first)\n  Ctrl+T   the table chat at a network table: the keys into it (again: hide it); Enter sends\n  (a key does nothing while its button is greyed out)\n\nText size\n  Ctrl+Plus   larger text,  Ctrl+Minus   smaller text,  Ctrl+0   normal size (80 to 160 percent; the window limits it: a small window stays at 100 percent)\n  + / -   the text size of the screen or box on top that has Text \u{2212} / Text + (each keeps its own size; LT / RT on the pad)\n\nMenus\n  Alt + the underlined letter of a menu name (File, Deal, Bidding, Systems, Play, Tools, Help) opens that menu; then the underlined letter of an item runs it.\n  Every window of a network table has the same keys.\n\nMouse: click a call in the bidding box, click a card of yours to play it. The Alert box and Explanation field go with your next call.";

const C_NEW: usize = 1;
const C_HINT: usize = 2;
const C_UNDO: usize = 3;
const C_CLAIM: usize = 4;
const C_PASS: usize = 5;
const C_DBL: usize = 6;
const C_RDBL: usize = 7;
const C_QUIT: usize = 8;
const C_PAUSE: usize = 9;
const C_PREFS: usize = 10;
const C_KEYS: usize = 11;
const C_PALETTE: usize = 12;
const C_NEXT_CARD: usize = 13;
const C_AUTOPLAY: usize = 14;
const C_REVIEW: usize = 15;
const C_AUCTION: usize = 16;
const C_DDREVIEW: usize = 17;
const C_EVALUATE: usize = 18;
const C_AI_HINT: usize = 19;
const C_AI_ANALYSIS: usize = 20;
pub const C_TOOL_FRONT: usize = 25;
const C_COMPARE: usize = 21;
pub const C_SCORES: usize = 22;
pub const C_RESTORE: usize = 23;
pub const C_SAVE_EXIT: usize = 24;
pub const C_MATCH: usize = 40;
pub const C_MATCH_RESULT: usize = 41;
pub const C_RUBBER: usize = 42;
pub const C_CLOSED_LATER: usize = 43;
pub const C_ENTER_DEAL: usize = 44;
pub const C_TABLE_VIEW: usize = 60;
pub const C_ANALYSIS_VIEW: usize = 61;
pub const C_ANALYSIS_DETAIL: usize = 62;
pub const C_CHECK_ACTIONS: usize = 80;
pub const C_DD_ANALYSIS: usize = 81;
const C_TOGETHER: usize = 30;
const C_LEAVE_NET: usize = 31;
pub const C_ABOUT: usize = 170;
const C_SYSTEM: usize = 200;

pub struct State {
    pub env: Result<Env, String>,
    pub ya: youare::Ya,
    pub me_name: String,
    pub me_colour: String,
    pub entry: Option<entry::Entry>,
    pub settings: Settings,
    pub pf: prefs::Ui,
    pub cx: commands_extra::Cmds,
    pub fm: forms::Forms,
    pub prefs_source: String,
    pub game: Option<Game>,
    pub human: Seat,
    pub partner_human: bool,
    pub partner_computer: bool,
    pub board_no: i64,
    pub epoch: u64,
    pub note: view::Note,
    pub history: Vec<Game>,
    pub sel: Option<u8>,
    pub pending: String,
    pub trick_pause_ms: u64,
    pub pause_enabled: bool,
    pub pause_next: bool,
    pub waiting_next: bool,
    pub autoplay: bool,
    pub palette: Option<Palette>,
    pub zoom: NumpadZoom,
    pub an: analysis_ui::An,
    pub fs: fontscale::Fs,
    pub wm: iq_ui::winmode::WinMode,
    pub wi: Option<whatif_ui::Wi>,
    pub after: after::AfterData,
    pub after_epoch: u64,
    pub score_open: bool,
    pub review: Option<after::Review>,
    pub done_handled: bool,
    pub log: Option<BoardLog>,
    pub log_text: String,
    pub ai: Option<ai::Ai>,
    pub ai_keep: Option<iq_llm::KeepWarm>,
    pub ai_run: Option<AiRun>,
    pub hint_ctx: Option<plan_ui::HintCtx>,
    pub plan_made_for: String,
    pub aid_board: iq_common::aids::AidBoard,
    pub aid_sent: Option<Vec<String>>,
    pub ai_hint_on: bool,
    pub eval_on: bool,
    pub aids_kept: Option<bool>,
    pub lobby: Option<iq_sgwplay::lobby::LobbyModel>,
    pub lobby_browser: Option<iq_sgwplay::browser::Browser>,
    pub net: Option<together::Net>,
    pub net_id: u64,
    pub trick_hidden: bool,
    pub lost_text: String,
    pub own_systems: Option<(String, String)>,
    pub own_conv: Option<(bool, Option<biq_core::game::SideConv>)>,
    pub frozen: bool,
    pub rooms: rooms::Rooms,
    pub table: scoretab::Table,
    pub scored: Option<(u64, i64, bool)>,
    pub scores: scores::Ui,
    pub mc: matchctl::Mc,
    pub pad: pad::PadNav,
    pub children: Vec<std::process::Child>,
    pub child: Option<iq_sgwplay::local::ChildRole>,
    pub added_here: bool,
    pub added_envs: Vec<Vec<(String, String)>>,
    pub local_wait: Option<Vec<Seat>>,
    pub annot: annotate_ui::Annot,
    pub vars: variations::Kept,
    pub real: Option<commands_extra::RealCards>,
    pub left: hostleft::LeftUi,
}

impl State {
    pub fn rooms_settle(&mut self) {
        let Some(g) = self.game.as_ref() else { return };
        if g.phase != Phase::Done {
            return;
        }
        if let Some(c) = &self.rooms.closed {
            if !rooms::matches_board(c, &g.board, &g.original) {
                self.rooms.closed = None;
                self.table_sync();
                return;
            }
        }
        let (board, open_ns) = (g.board.board_number, g.outcome.as_ref().map(|o| o.ns_score));
        self.rooms.settle(board, open_ns);
        self.table_sync();
    }

    pub fn can_compare(&self) -> bool {
        match (&self.game, &self.rooms.closed) {
            (Some(g), Some(c)) => g.phase == Phase::Done && c.played && c.board_number == g.board.board_number,
            _ => false,
        }
    }

    pub fn ensure_log(&mut self) -> Option<std::path::PathBuf> {
        if !self.pf.extra.log_enabled {
            return None;
        }
        if self.log.is_none() {
            let env = self.env.clone().ok()?;
            let dir = prefs::log_dir(self).unwrap_or_else(|| board_log::log_dir(&env.data_dir));
            let _ = std::fs::create_dir_all(&dir);
            match BoardLog::new_with(&dir, &paths::older_log_dirs(), biq_core::sgw::conventions_of(&self.settings)) {
                Ok(l) => self.log = Some(l),
                Err(e) => {
                    self.log_text = format!("Board log could not be started: {e}");
                    return None;
                }
            }
        }
        self.log.as_ref().map(|l| l.file.clone())
    }

    pub fn log_extras(&self) -> biq_core::sgw::LogExtras {
        let mut x = biq_core::sgw::LogExtras::default();
        let aids = crate::table_aids::board_report(self);
        if !aids.is_empty() {
            x.sections.push(biq_core::sgw::Section { label: "Aids used".into(), paragraphs: aids });
        }
        let who = self.net.as_ref().map(|n| n.who());
        let human = self.game.as_ref().map(|g| g.human);
        for seat in 0..4 {
            let named = self.table.names[seat].trim();
            let net = who.as_ref().map(|w| w[seat].trim()).unwrap_or("");
            x.players[seat] = if !named.is_empty() {
                named.to_string()
            } else if !net.is_empty() {
                net.to_string()
            } else if human == Some(seat as Seat) {
                "You".into()
            } else {
                "Computer".into()
            };
        }
        if self.net.is_none() && !self.rooms.disabled && self.closed_on() {
            x.room = "Open".into();
        }
        x
    }

    pub fn reset_board(&mut self) {
        self.epoch += 1;
        crate::table_aids::new_deal(self);
        if let Some(r) = self.ai_run.take() {
            r.handle.cancel();
        }
        self.note = view::Note::default();
        self.history.clear();
        self.sel = None;
        self.pending.clear();
        self.pause_next = false;
        self.waiting_next = false;
        self.autoplay = false;
        self.after = after::AfterData::default();
        self.score_open = false;
        self.review = None;
        self.done_handled = false;
        self.log_text.clear();
        self.trick_hidden = false;
    }
}

pub struct AiRun {
    pub handle: ai::Handle,
    pub title: String,
    pub label: String,
    pub secs: u64,
    pub epoch: u64,
}

#[derive(Clone)]
pub struct Ctl {
    pub shared: Arc<Mutex<State>>,
    win: slint::Weak<MainWindow>,
}

thread_local! {
    static DECK: std::cell::RefCell<deck::Deck> = std::cell::RefCell::new(deck::Deck::default());
}

enum Move {
    Call(Bid, String),
    Card(Card),
}

fn seat_word(s: Seat) -> &'static str {
    view::SEAT_NAMES[s as usize]
}

fn side_word(side: usize) -> &'static str {
    if side == 0 { "North-South" } else { "East-West" }
}

fn about_text() -> String {
    format!(
        "Bridge. {}.\n\nContract bridge against the computer, from Serious Games Week: you sit South (or the seat the table plan \
         gives you), the computer bids and plays the other seats. Bidding systems by side, the bidding-information panel with the meaning of every call, hints, \
         claim and undo.\n\nBuilt in Rust; the window is built with Slint, used under the Slint Royalty-free Desktop, Mobile, and \
         Web Applications License 2.0 (the Slint notice is shown below).",
        iq_common::about::version_line(env!("CARGO_PKG_VERSION"))
    )
}

impl Ctl {
    pub fn new(win: &MainWindow, env: Result<Env, String>, first_board: i64) -> Ctl {
        let mut settings = Settings::default();
        let mut source = "built-in defaults (B-PREFER.CFG not found)".to_string();
        if let Ok(e) = &env {
            ds::set_paths(&e.data_dir.to_string_lossy(), &e.sys_dir.to_string_lossy());
            if let Some(dir) = paths::find_config_dir(Some(&e.data_dir)) {
                let f = dir.join("B-PREFER.CFG");
                if let Ok(t) = std::fs::read_to_string(&f) {
                    settings = Settings::from_cfg(&t);
                    view::set_legacy_colors(settings.legacy_colors);
                    source = f.display().to_string();
                }
            }
            if let Some(d) = paths::find_deck_dir(Some(&e.data_dir)) {
                DECK.with(|k| *k.borrow_mut() = deck::Deck::load(&d, settings.legacy_colors));
            }
        }
        let pause = std::env::var("BIQ_TRICK_PAUSE_MS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1000);
        let note = view::Note { status: "Press New deal.".into(), thinking: false, error: env.as_ref().err().cloned(), hint: String::new() };
        let st = State {
            env,
            settings,
            pf: Default::default(),
            cx: Default::default(),
            fm: Default::default(),
            prefs_source: source,
            game: None,
            human: SOUTH,
            partner_human: true,
            partner_computer: true,
            board_no: first_board - 1,
            epoch: 0,
            note,
            history: vec![],
            sel: None,
            pending: String::new(),
            trick_pause_ms: pause,
            pause_enabled: pause > 0,
            pause_next: false,
            waiting_next: false,
            autoplay: false,
            palette: None,
            zoom: NumpadZoom::new(true),
            an: analysis_ui::An::new(),
            fs: fontscale::Fs::load(),
            wm: iq_ui::winmode::WinMode::load("bridge"),
            wi: None,
            after: after::AfterData::default(),
            after_epoch: 0,
            score_open: false,
            review: None,
            done_handled: false,
            log: None,
            log_text: String::new(),
            ai: None,
            ai_keep: None,
            ai_run: None,
            annot: Default::default(),
            vars: Default::default(),
            real: None,
            hint_ctx: None,
            plan_made_for: String::new(),
            aid_board: Default::default(),
            aid_sent: None,
            ai_hint_on: false,
            eval_on: false,
            aids_kept: None,
            lobby: None,
            lobby_browser: None,
            net: None,
            net_id: 0,
            trick_hidden: false,
            lost_text: String::new(),
            own_systems: None,
            own_conv: None,
            frozen: false,
            table: scoretab::Table::default(),
            ya: Default::default(),
            me_name: String::new(),
            me_colour: String::new(),
            entry: None,
            scored: None,
            scores: scores::Ui::default(),
            mc: matchctl::Mc::default(),
            pad: pad::PadNav::new(),
            children: vec![],
            child: None,
            added_here: false,
            added_envs: vec![],
            local_wait: None,
            left: Default::default(),
            rooms: rooms::Rooms { disabled: std::env::var("BIQ_NO_CLOSED_ROOM").map(|v| v == "1").unwrap_or(false), ..Default::default() },
        };
        let ctl = Ctl { shared: Arc::new(Mutex::new(st)), win: win.as_weak() };
        {
            let mut s = ctl.shared.lock().unwrap();
            let (mut c, mut src) = matchctl::load_cfg(&s.env);
            if matchctl::load_saved(&mut c) {
                src += " + the choices of the last run (bridge.toml)";
            }
            s.mc.choices = c;
            s.mc.cfg_source = src;
        }
        ctl.prefs_init();
        ctl.wire(win);
        together::wire_lobby(&ctl, win);
        let cfg = iq_llm::Config::load();
        let on = cfg.current_backend() != iq_llm::Backend::None;
        ctl.shared.lock().unwrap().settings.ai_analysis = on;
        if on {
            ctl.set_ai_config(cfg);
        }
        ctl.show();
        ctl
    }

    pub fn set_seating(&self, seat: Seat, partner_human: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            s.human = seat;
            s.partner_human = partner_human;
        }
        self.show();
    }

    pub fn set_partner_computer(&self, on: bool) {
        self.shared.lock().unwrap().partner_computer = on;
    }

    pub fn set_ai_config(&self, cfg: iq_llm::Config) {
        let mut s = self.shared.lock().unwrap();
        s.ai_keep = None;
        s.ai_keep = iq_llm::KeepWarm::start(&cfg, "bridgeIQ");
        s.ai = Some(ai::Ai::new(cfg));
    }

    pub fn shutdown(&self) {
        self.net_leave_quiet();
        self.release_awake();
        self.stop_children();
        let mut s = self.shared.lock().unwrap();
        if let Some(r) = s.ai_run.take() {
            r.handle.cancel();
        }
        s.ai_keep = None;
    }

    fn wire(&self, win: &MainWindow) {
        viewtext::load_into(win);
        let ww = win.as_weak();
        win.on_cmp_text_size(move |d| {
            if let Some(w) = ww.upgrade() {
                viewtext::compare_step(&w, d);
            }
        });
        let ww = win.as_weak();
        win.on_rv_text_size(move |d| {
            if let Some(w) = ww.upgrade() {
                viewtext::review_step(&w, d);
            }
        });
        let c = self.clone();
        win.on_view_text_size(move |view, d| {
            if let Some(w) = c.win.upgrade() {
                if viewtext::view_step(&w, view.as_str(), d) && view == "analysis" {
                    c.show();
                }
            }
        });
        let c = self.clone();
        win.on_card_clicked(move |code| c.human_card(code as u8));
        let c = self.clone();
        win.on_bid(move |level, strain| c.human_call(game::level_bid(level as i64, strain as Suit)));
        let c = self.clone();
        win.on_pass(move || c.human_call(game::pass()));
        let c = self.clone();
        win.on_dbl(move || c.human_call(game::double()));
        let c = self.clone();
        win.on_rdbl(move || c.human_call(game::redouble()));
        let c = self.clone();
        win.on_new_deal(move || c.new_deal());
        let c = self.clone();
        win.on_hint(move || c.hint());
        let c = self.clone();
        win.on_undo(move || c.undo());
        let c = self.clone();
        win.on_claim(move || c.claim());
        let c = self.clone();
        win.on_next_card(move || c.next_card());
        let c = self.clone();
        win.on_autoplay(move || c.toggle_autoplay());
        let c = self.clone();
        win.on_evaluate(move || c.open_eval());
        let c = self.clone();
        win.on_review(move || c.open_review(false));
        let c = self.clone();
        win.on_dd_review(move || c.open_review(true));
        let c = self.clone();
        win.on_score_close(move || c.close_score());
        let c = self.clone();
        win.on_compare(move || c.open_compare());
        let c = self.clone();
        win.on_an_view(move |on| c.an_show(on));
        let c = self.clone();
        win.on_cmp_whatif(move |k| match k {
            0 => c.wi_open(0),
            1 => c.wi_open(1),
            2 => c.wi_open_call(),
            4 => c.wi_open_call_room(1),
            5 => c.cmp_save(),
            6 => c.cmp_load(),
            _ => c.wi_engine_compare(),
        });
        let c = self.clone();
        win.on_wi_pick(move |id| c.wi_pick(id));
        let c = self.clone();
        win.on_wi_others(move || c.wi_others());
        let c = self.clone();
        win.on_wi_auto(move || c.wi_auto());
        let c = self.clone();
        win.on_wi_undo(move || c.wi_undo());
        let c = self.clone();
        win.on_wi_restart(move || c.wi_restart());
        let c = self.clone();
        win.on_wi_play_out(move || c.wi_play_out());
        let c = self.clone();
        win.on_wi_close(move || c.wi_close());
        let c = self.clone();
        win.on_an_step(move |k| c.an_step(k));
        let c = self.clone();
        win.on_an_quiz(move |k| c.an_quiz(k));
        let c = self.clone();
        win.on_scores(move || c.open_scores());
        let c = self.clone();
        win.on_sc_cell(move |r, col| c.scores_cell(r as usize, col as usize));
        let c = self.clone();
        win.on_sc_dbl(move |r, col| c.scores_dbl(r as usize, col as usize));
        let c = self.clone();
        win.on_sc_pick_view(move |v| c.scores_view(v as usize));
        let c = self.clone();
        win.on_sc_compare(move || c.scores_compare());
        let c = self.clone();
        win.on_sc_lessons(move || c.open_lessons());
        let c = self.clone();
        win.on_bl_act(move |k| c.blunder_act(k));
        let c = self.clone();
        win.on_lessons_act(move |k, i, w| c.lessons_act(k, i, w));
        let c = self.clone();
        win.on_lessons_close(move || c.lessons_close());
        let c = self.clone();
        win.on_rv_analysis(move || c.ea_open());
        let c = self.clone();
        win.on_ea_toggle(move |k| c.ea_toggle(k));
        let c = self.clone();
        win.on_ea_pick_seat(move |s| c.ea_seat(s));
        let c = self.clone();
        win.on_ea_start(move || c.ea_start());
        let c = self.clone();
        win.on_ea_back(move || c.ea_back());
        let c = self.clone();
        win.on_ea_close(move || c.ea_close());
        let c = self.clone();
        win.on_sc_replay(move || c.scores_replay());
        let c = self.clone();
        win.on_sc_save(move || c.scores_browse(scores::Purpose::Save));
        let c = self.clone();
        win.on_sc_load(move || c.scores_browse(scores::Purpose::Load));
        let c = self.clone();
        win.on_sc_retrieve(move || c.scores_browse(scores::Purpose::Retrieve));
        let c = self.clone();
        win.on_sc_names(move || c.scores_names());
        let c = self.clone();
        win.on_sc_names_ok(move |a, b, cc, d, e, f| c.scores_names_ok([a.to_string(), b.to_string(), cc.to_string(), d.to_string(), e.to_string(), f.to_string()]));
        let c = self.clone();
        win.on_sc_names_cancel(move || c.scores_names_cancel());
        let c = self.clone();
        win.on_sc_export(move || c.scores_browse(scores::Purpose::Export));
        let c = self.clone();
        win.on_sc_clear(move || c.scores_clear());
        let c = self.clone();
        win.on_sc_close(move || c.close_scores());
        {
            use iq_common::files::Event as FbEvent;
            use iq_ui::filebrowser::event_for;
            let c = self.clone();
            win.on_fb_select(move |i| c.fb_event(event_for("select", i)));
            let c = self.clone();
            win.on_fb_open_row(move |i| c.fb_event(event_for("open", i)));
            let c = self.clone();
            win.on_fb_place(move |i| c.fb_event(event_for("place", i)));
            let c = self.clone();
            win.on_fb_up(move || c.fb_event(FbEvent::Up));
            let c = self.clone();
            win.on_fb_navigate(move |n| c.fb_event(FbEvent::Navigate(n)));
            let c = self.clone();
            win.on_fb_activate(move || c.fb_event(FbEvent::Activate));
            let c = self.clone();
            win.on_fb_choose(move || c.fb_event(FbEvent::Accept));
            let c = self.clone();
            win.on_fb_name_edited(move |t| c.fb_event(FbEvent::NameEdited(t.to_string())));
            let c = self.clone();
            win.on_fb_confirm_yes(move || c.fb_event(FbEvent::ConfirmYes));
            let c = self.clone();
            win.on_fb_confirm_no(move || c.fb_event(FbEvent::ConfirmNo));
            let c = self.clone();
            win.on_fb_cancel(move || c.fb_cancel());
        }
        let c = self.clone();
        win.on_mc_pick(move |f, v| c.mc_pick(f, v));
        let c = self.clone();
        win.on_mc_pick_file(move || c.scores_browse(scores::Purpose::MatchFile));
        let c = self.clone();
        win.on_mc_clear_file(move || c.mc_clear_file());
        let c = self.clone();
        win.on_mc_ok(move |a, b, cc| c.mc_ok(&a, &b, &cc));
        let c = self.clone();
        win.on_mc_cancel(move || c.mc_cancel());
        let c = self.clone();
        win.on_pf_toggled(move |i| c.pf_toggled(i));
        let c = self.clone();
        win.on_pf_picked(move |i, v| c.pf_picked(i, v));
        let c = self.clone();
        win.on_pf_edited(move |i, t| c.pf_edited(i, &t));
        let c = self.clone();
        win.on_pf_defaults(move || c.pf_defaults());
        let c = self.clone();
        win.on_pf_close(move || c.pf_close());
        let c = self.clone();
        win.on_rp_toggled(move |i| c.rp_toggled(i));
        let c = self.clone();
        win.on_rp_ok(move || c.rp_ok());
        let c = self.clone();
        win.on_rp_cancel(move || c.rp_cancel());
        let c = self.clone();
        win.on_fm_toggled(move |i| c.fm_toggled(i));
        let c = self.clone();
        win.on_fm_picked(move |i, v| c.fm_picked(i, v));
        let c = self.clone();
        win.on_fm_edited(move |i, t| c.fm_edited(i, &t));
        let c = self.clone();
        win.on_fm_btn(move |b| c.fm_btn(b));
        let c = self.clone();
        win.on_chat_send(move |t| c.chat_send(&t));
        let c = self.clone();
        win.on_me_new(move || c.me_new());
        let c = self.clone();
        win.on_de_pick(move |f, v| c.de_pick(f, v));
        let c = self.clone();
        win.on_de_edited(move |t| c.de_edited(&t));
        let c = self.clone();
        win.on_de_ok(move |b, t| c.de_ok(&b, &t));
        let c = self.clone();
        win.on_de_cancel(move || c.de_cancel());
        let c = self.clone();
        win.on_me_scores(move || c.me_scores());
        let c = self.clone();
        win.on_me_control(move || c.me_control());
        let c = self.clone();
        win.on_me_close(move || c.me_close());
        let c = self.clone();
        win.on_cmp_nav(move |k| c.compare_nav(k));
        let c = self.clone();
        win.on_flow_nav(move |k| c.flow_nav(k));
        let c = self.clone();
        win.on_flow_close(move || c.flow_close());
        let c = self.clone();
        win.on_cmp_pick(move |room, i| c.compare_pick(room, i));
        let c = self.clone();
        win.on_cmp_ai(move || c.compare_ai());
        let c = self.clone();
        win.on_cmp_close(move || c.close_compare());
        let c = self.clone();
        win.on_ai_hint(move || c.ai_hint());
        let c = self.clone();
        win.on_ai_analysis(move || c.ai_analysis());
        let c = self.clone();
        win.on_ai_cancel(move || c.ai_cancel());
        let c = self.clone();
        win.on_rv_nav(move |k| c.review_nav(k));
        let c = self.clone();
        win.on_rv_jump(move |st| c.review_jump(st));
        let c = self.clone();
        win.on_rv_toggle_dd(move || c.review_toggle_dd());
        let c = self.clone();
        win.on_rv_close(move || c.close_review());
        let c = self.clone();
        win.on_eval_ok(move || c.eval_run(false));
        let c = self.clone();
        win.on_eval_own(move || c.eval_run(true));
        let c = self.clone();
        win.on_eval_cancel(move || c.close_eval());
        let c = self.clone();
        win.on_menu_activated(move |id| c.run_command(id as usize));
        let c = self.clone();
        win.on_menu_letter(move |menu, text| match mnemonics::item_of_letter(&c.menu_bar(), menu as usize, text.as_str()) {
            Some(id) => {
                c.run_command(id);
                true
            }
            None => false,
        });
        win.global::<Mn>().on_pre(|text, _| altkeys::pre(&text).into());
        win.global::<Mn>().on_letter(|text, _| altkeys::letter(&text).into());
        win.global::<SuitInk>().on_styled(|text, dark, bold, _| suittext::styled(&text, dark, bold));
        win.global::<SuitInk>().set_gen(suittext::generation());
        let c = self.clone();
        win.on_key(move |text, ctrl, alt, shift, meta, repeat, typing| c.key(&text, ctrl, alt, shift, meta, repeat, typing));
        let c = self.clone();
        win.on_key_released(move |text| c.key_released(&text));
        let c = self.clone();
        win.on_overlay_close(move || {
            if let Some(w) = c.win.upgrade() {
                w.set_overlay_open(false);
                w.set_overlay_extra_label("".into());
                w.set_overlay_rich(Default::default());
                w.invoke_focus_host();
            }
        });
        let c = self.clone();
        win.on_overlay_extra(move || c.overlay_extra());
        let c = self.clone();
        win.on_annot_open_folder(move || c.annot_open_folder());
        let c = self.clone();
        win.on_annot_copy(move || c.annot_copy(None));
        win.window().on_close_requested(|| {
            toolwin::close_all();
            local::note_quit("the window's close box");
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
        let c = self.clone();
        win.on_palette_edited(move |q| {
            if let Some(p) = c.shared.lock().unwrap().palette.as_mut() {
                p.set_query(&q);
                if let Some(w) = c.win.upgrade() {
                    show_palette(&w, p);
                }
            }
        });
        let c = self.clone();
        win.on_palette_navigate(move |step| {
            if let Some(p) = c.shared.lock().unwrap().palette.as_mut() {
                p.move_by(step);
                if let Some(w) = c.win.upgrade() {
                    show_palette(&w, p);
                }
            }
        });
        let c = self.clone();
        win.on_palette_activate(move |row| {
            let ev = {
                let mut s = c.shared.lock().unwrap();
                let Some(p) = s.palette.as_mut() else { return };
                if row >= 0 {
                    p.select(row as usize);
                }
                p.handle_key(PaletteKey::Enter)
            };
            if let PaletteEvent::Run(id) = ev {
                c.close_palette();
                c.run_command(id);
            }
        });
        let c = self.clone();
        win.on_palette_close(move || c.close_palette());
    }

    fn close_palette(&self) {
        self.shared.lock().unwrap().palette = None;
        if let Some(w) = self.win.upgrade() {
            w.set_palette_open(false);
            w.invoke_focus_host();
        }
    }

    pub fn menu_bar(&self) -> Vec<MenuNode> {
        let s = self.shared.lock().unwrap();
        let (ns, ew) = s.settings.side_names();
        let human_call = s.game.as_ref().map(|g| g.phase == Phase::Bidding && g.actor() == Actor::Human(g.human)).unwrap_or(false);
        let human_play = s.game.as_ref().map(|g| g.phase == Phase::Play && matches!(g_actor(g), Actor::Human(_))).unwrap_or(false);
        let mut item = |id: usize, text: &str, key: &str, enabled: bool| {
            let mut n = MenuNode::item(id, text, key);
            n.enabled = enabled;
            n
        };
        let mut file = vec![
            item(C_NEW, if s.net.is_some() { "Ready for the next board" } else { "New deal" }, "Ctrl+N", s.env.is_ok()),
            item(C_TOGETHER, "Host or join a game (who is playing) ...", "", true),
            item(C_SCORES, "Scores (the scoring table) ...", "Ctrl+M", true),
            item(C_RESTORE, "Restore Score Table ...", "", true),
            item(C_LEAVE_NET, "Leave the table", "", s.net.is_some()),
            item(C_PREFS, "Preferences ...", "", true),
            MenuNode::sep(),
            item(C_SAVE_EXIT, "Save Match + Exit", "", true),
            item(C_QUIT, "Quit", "Ctrl+Q", true),
        ];
        let mut bidding = vec![item(C_PASS, "Pass", "p", human_call), item(C_DBL, "Double", "x", human_call), item(C_RDBL, "Redouble", "r", human_call), MenuNode::sep(), item(C_AUCTION, "Interpret the auction", "", s.game.as_ref().map(|g| !g.board.auction.is_empty()).unwrap_or(false)), MenuNode::sep()];
        let mut systems: Vec<MenuNode> = vec![];
        for side in 0..2usize {
            let cur = if side == 0 { &ns } else { &ew };
            for (i, name) in list_systems().iter().enumerate() {
                let mut n = item(C_SYSTEM + side * 20 + i, &format!("{}: {}", if side == 0 { "NS" } else { "EW" }, biq_core::bidding_systems::display_name(name)), "", true);
                n.checked = Some(name == cur);
                systems.push(n);
            }
            if side == 0 {
                systems.push(MenuNode::sep());
            }
        }
        let mut pause = item(C_PAUSE, "Pause before a finished trick clears", "", true);
        pause.checked = Some(s.pause_enabled);
        let mut check_actions = item(C_CHECK_ACTIONS, "Check User Actions (warn about a weak call or card)", "", true);
        check_actions.checked = Some(blunder::enabled(&s));
        let mut autoplay = item(C_AUTOPLAY, "Autoplay (the computer plays South's cards)", "Ctrl+A", s.game.is_some() && s.net.is_none());
        autoplay.checked = Some(s.autoplay);
        let finished = s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false);
        let ai_on = s.settings.ai_analysis;
        let ai_idle = s.ai_run.is_none();
        let mut play = vec![
            item(C_NEXT_CARD, "Next card", "Space", s.waiting_next),
            item(C_HINT, "Hint", "Ctrl+H", human_call || human_play),
            item(C_UNDO, "Undo my last call or card", "Ctrl+Z", !s.history.is_empty() && s.net.is_none()),
            item(C_CLAIM, "Claim the rest", "Ctrl+L", human_play),
            autoplay,
            item(C_REVIEW, "Review the board (step through auction and tricks)", "Ctrl+R", finished),
            item(C_DDREVIEW, "DD review (each card's double-dummy cost)", "Ctrl+D", finished),
            item(C_COMPARE, "Compare with the closed room (both tables side by side)", "Ctrl+3", s.can_compare()),
            item(C_EVALUATE, "Evaluate (what a player can know about a hand)", "Ctrl+E", s.game.is_some()),
            item(C_TABLE_VIEW, "View: the table (Alt+T, Esc)", "Ctrl+1", s.an.open),
            item(C_ANALYSIS_VIEW, "View: the analysis (3 x 3 board of panes)", "Ctrl+2", s.game.is_some() && !s.an.open),
            item(C_ANALYSIS_DETAIL, "Analysis detail: Beginner / Intermediate / Expert", "", s.an.open),
            item(C_DD_ANALYSIS, "Double Dummy Analysis (the table, from this position)", "", s.game.is_some() && !crate::table_aids::board_on(&s)),
            MenuNode::sep(),
            pause,
            check_actions,
        ];
        if ai_on {
            let at = play.iter().position(|n| n.id == C_UNDO).unwrap_or(play.len());
            play.insert(at, item(C_AI_HINT, "Hint (AI)", "Ctrl+I", (human_call || human_play) && ai_idle && !s.autoplay));
            play.push(MenuNode::sep());
            play.push(item(C_AI_ANALYSIS, "AI analysis of this board", "", finished && ai_idle));
        }
        if toolwin::any_made() {
            let at = play.iter().position(|n| n.id == C_UNDO).unwrap_or(play.len());
            play.insert(at, item(C_TOOL_FRONT, "Strategy plan / AI analysis window to the front", toolwin::RAISE_KEY, true));
        }
        let closed_later_ok = finished && s.net.is_none() && s.rooms.closed.is_none() && !s.rooms.running && !s.rooms.disabled;
        let mut deal = vec![
            item(C_NEW, if s.net.is_some() { "Ready for the next board" } else { "Next deal" }, "Ctrl+N", s.env.is_ok()),
            item(C_MATCH, "Match control (deal source, scoring, comparison) ...", "", s.env.is_ok()),
            item(C_ENTER_DEAL, "Enter a deal (type the four hands) ...", "", s.env.is_ok() && s.net.is_none()),
            item(C_MATCH_RESULT, "Match total ...", "", s.mc.session.is_some() || s.guest_has_match()),
            item(C_RUBBER, "Rubber scorecard ...", "", true),
            MenuNode::sep(),
            item(C_CLOSED_LATER, "Play the closed room for this board", "", closed_later_ok),
        ];
        commands_extra::file_items(&s, &mut file);
        forms::file_items(&s, &mut file);
        forms::deal_items(&s, &mut deal);
        forms::play_items(&s, &mut play);
        commands_extra::deal_items(&s, &mut deal);
        commands_extra::bidding_items(&s, &mut bidding);
        {
            let (_, u_bid, _) = u10::menu_items(&s);
            let (_, u13_bid, _) = u13::menu_items(&s);
            bidding.extend(u13_bid);
            let at = bidding.iter().position(|n| n.id == C_SYSTEM).unwrap_or(bidding.len());
            bidding.splice(at..at, u_bid);
        }
        let (u_file, u_deal, u_play, u_help) = u11::menu_items(&s);
        let at = file.len().saturating_sub(3);
        file.splice(at..at, u_file);
        file.splice(at..at, u13::menu_items(&s).2);
        deal.extend(u_deal);
        play.extend(u_play);
        play.extend(u13::menu_items(&s).0);
        let mut full = item(fontscale::C_FULL, "Full screen", "F11", true);
        full.checked = Some(s.wm.is_full);
        let view = vec![
            item(fontscale::C_BIGGER, "Larger text", "Ctrl+Plus", s.fs.scale < fontscale::MAX - 0.01),
            item(fontscale::C_SMALLER, "Smaller text", "Ctrl+Minus", s.fs.scale > fontscale::MIN + 0.01),
            item(fontscale::C_NORMAL, &format!("Normal text size (now {:.0} percent)", s.fs.scale * 100.0), "Ctrl+0", true),
            MenuNode::sep(),
            full,
            item(fontscale::C_WSIZE, &format!("Window size: {}", s.wm.size_text()), "", !s.wm.is_full && s.wm.seat.is_none()),
        ];
        let mut help = u_help;
        help.extend(vec![
            item(C_KEYS, "Keys", "Ctrl+/", true),
            item(C_PALETTE, "Command palette", "Ctrl+K", true),
            MenuNode::sep(),
            item(C_ABOUT, "About Bridge", "", true),
        ]);
        let at = play.iter().position(|n| n.id == forms::C_COMPETE).unwrap_or(play.len());
        let mut tools = play.split_off(at);
        while tools.first().is_some_and(|n| n.separator) {
            tools.remove(0);
        }
        while play.last().is_some_and(|n| n.separator) {
            play.pop();
        }
        let mut bar = vec![MenuNode::menu("&File", file), MenuNode::menu("&Deal", deal), MenuNode::menu("&Bidding", bidding), MenuNode::menu("&Systems", systems), MenuNode::menu("&Play", play), MenuNode::menu("&Tools", tools), MenuNode::menu("&View", view), MenuNode::menu("&Help", help)];
        mnemonics::assign_bar(&mut bar);
        bar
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
                Some(MenuDef { title: palette::clean(&top.text).into(), pre: pre.into(), mn: mn.into(), post: post.into(), items: ModelRc::new(VecModel::from(rows)), height: y + 8.0 })
            })
            .collect()
    }

    fn palette_entries(&self) -> Vec<Command> {
        let mut own = vec![
            Command::new(C_NEW, "New deal").key("Ctrl+N"),
            Command::new(C_TOGETHER, "Host or join a game (who is playing)"),
            Command::new(C_SCORES, "Scores (the scoring table)").key("Ctrl+M"),
            Command::new(C_MATCH, "Match control"),
            Command::new(C_ENTER_DEAL, "Enter a deal"),
            Command::new(C_RUBBER, "Rubber scorecard"),
            Command::new(C_HINT, "Hint").key("Ctrl+H"),
            Command::new(C_UNDO, "Undo").key("Ctrl+Z"),
            Command::new(C_CLAIM, "Claim the rest").key("Ctrl+L"),
            Command::new(C_KEYS, "Show the keys").key("Ctrl+/"),
            Command::new(C_ANALYSIS_VIEW, "Analysis view (3 x 3 board)").key("Ctrl+2"),
            Command::new(C_TABLE_VIEW, "Table view (Alt+T, Esc)").key("Ctrl+1"),
        ];
        for c in &mut own {
            c.where_ = "Game".into();
        }
        palette::entries(own, palette::menu_commands(&self.menu_bar()))
    }

    pub fn command_enabled(&self, id: usize) -> bool {
        fn find(nodes: &[MenuNode], id: usize) -> Option<bool> {
            nodes.iter().find_map(|n| match &n.submenu {
                Some(sub) => find(sub, id),
                None => (!n.separator && n.id == id).then_some(n.enabled),
            })
        }
        find(&self.menu_bar(), id).unwrap_or(false)
    }

    pub fn run_command(&self, id: usize) {
        match id {
            C_NEW => self.new_deal(),
            C_TOGETHER => self.open_lobby(None),
            C_MATCH => self.open_match_control(),
            C_MATCH_RESULT => self.open_match_end(),
            C_ENTER_DEAL => self.open_deal_entry(),
            C_RUBBER => self.open_rubber(),
            C_CLOSED_LATER => self.closed_later(),
            C_LEAVE_NET => self.net_leave(),
            C_HINT => self.hint(),
            C_UNDO => self.undo(),
            C_CLAIM => self.claim(),
            C_NEXT_CARD => self.next_card(),
            C_AUTOPLAY => self.toggle_autoplay(),
            C_REVIEW => self.open_review(false),
            C_DDREVIEW => self.open_review(true),
            C_COMPARE => self.open_compare(),
            C_SCORES => self.open_scores(),
            C_RESTORE => self.restore_score_table(),
            C_SAVE_EXIT => self.save_match_and_exit(),
            C_EVALUATE => self.open_eval(),
            C_TABLE_VIEW => self.an_show(false),
            C_ANALYSIS_VIEW => self.an_show(true),
            C_ANALYSIS_DETAIL => self.an_step(0),
            C_AI_HINT => self.ai_hint(),
            C_TOOL_FRONT => {
                toolwin::raise_all();
            }
            C_AI_ANALYSIS => self.ai_analysis(),
            C_AUCTION => {
                let t = {
                    let s = self.shared.lock().unwrap();
                    match (&s.game, &s.env) {
                        (Some(g), Ok(e)) if !g.board.auction.is_empty() => Some(view::auction_text(g, e, &s.settings)),
                        _ => None,
                    }
                };
                if let Some(t) = t {
                    self.open_overlay("The auction", &t);
                }
            }
            C_PASS => self.human_call(game::pass()),
            C_DBL => self.human_call(game::double()),
            C_RDBL => self.human_call(game::redouble()),
            C_QUIT => {
                local::note_quit("File > Quit");
                let _ = slint::quit_event_loop();
            }
            C_PAUSE => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.pause_enabled = !s.pause_enabled;
                    if s.pause_enabled && s.trick_pause_ms == 0 {
                        s.trick_pause_ms = 1000;
                    }
                    prefs::save(&s);
                }
                self.show();
            }
            C_PREFS => self.open_prefs(),
            fontscale::C_BIGGER => self.font_scale_step(1),
            fontscale::C_SMALLER => self.font_scale_step(-1),
            fontscale::C_NORMAL => self.font_scale_step(0),
            fontscale::C_FULL => self.toggle_full(),
            fontscale::C_WSIZE => self.window_size_step(1),
            C_CHECK_ACTIONS => self.blunder_toggle(),
            C_DD_ANALYSIS => self.dd_analysis(),
            x if (commands_extra::C_ALL_HANDS..=commands_extra::C_ANALOG_CARDS).contains(&x) || x == commands_extra::C_AIDS_RULE => self.run_extra(x),
            x if (forms::C_DEAL_FILTER..=forms::C_SINGLE).contains(&x) => self.run_form(x),
            x if (u10::C_VARIATIONS..=u10::C_INFER).contains(&x) => self.run_u10(x),
            x if (u11::C_FIRST..=u11::C_LAST).contains(&x) => self.run_u11(x),
            x if (u13::C_FIRST..=u13::C_LAST).contains(&x) => self.run_u13(x),
            C_KEYS => self.open_overlay("Keys", &self.keys_full()),
            C_PALETTE => self.open_palette(),
            C_ABOUT => {
                if let Some(w) = self.win.upgrade() {
                    w.set_about_text(about_text().into());
                    w.set_about_open(true);
                }
            }
            x if (C_SYSTEM..C_SYSTEM + 40).contains(&x) => {
                let side = (x - C_SYSTEM) / 20;
                let idx = (x - C_SYSTEM) % 20;
                if let Some(name) = list_systems().get(idx) {
                    self.set_system(side, name);
                }
            }
            _ => {}
        }
    }

    pub fn keys_full(&self) -> String {
        let cmds = palette::menu_commands(&self.menu_bar());
        let mut t = KEYS_TEXT.to_string();
        t.push_str("\n\nEvery menu command (all of them are also in the Ctrl+K palette, by typing part of the name)\n");
        for c in &cmds {
            t.push_str(&format!("  {}  {}{}\n", c.where_, c.name, if c.key.is_empty() { String::new() } else { format!("   {}", c.key) }));
        }
        t
    }

    pub fn command_lists(&self) -> (Vec<(usize, String, String)>, Vec<(usize, String, String)>) {
        let m = palette::menu_commands(&self.menu_bar()).into_iter().map(|c| (c.id, c.name, c.key)).collect();
        let p = self.palette_entries().into_iter().map(|c| (c.id, c.name, c.key)).collect();
        (m, p)
    }

    pub fn text_size_key(&self, win: &MainWindow, t: &str, typing: bool) -> bool {
        let d = match t {
            "+" | "=" => 1,
            "-" | "_" => -1,
            "0" => 0,
            _ => return false,
        };
        if typing {
            return false;
        }
        let _ = win;
        self.font_scale_step(d);
        true
    }

    fn open_overlay(&self, title: &str, text: &str) {
        if let Ok(mut s) = self.shared.try_lock() {
            s.cx.offer = None;
        }
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_title(title.into());
            w.set_overlay_text(biq_core::bidding_systems::display_text(text).into());
            w.set_overlay_mono(false);
            w.set_overlay_extra_label("".into());
            w.set_overlay_open(true);
        }
    }

    pub fn set_system(&self, side: usize, name: &str) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.own_systems.is_some() && s.net.as_ref().is_some_and(|n| !n.is_host()) {
                s.note.hint = "Bidding systems are set by the host.".into();
                drop(s);
                self.show();
                return;
            }
            if side == 0 {
                s.settings.prefs.ns_bidding_system = Some(name.to_string());
            } else {
                s.settings.prefs.ew_bidding_system = Some(name.to_string());
            }
            let (ns, ew) = s.settings.side_names();
            s.settings.prefs.ns_bidding_system = Some(ns);
            s.settings.prefs.ew_bidding_system = Some(ew);
            let phase = s.game.as_ref().map(|g| g.phase);
            if let (Ok(env), Some(ph)) = (s.env.clone(), phase) {
                match ph {
                    Phase::Bidding => s.settings.begin_auction(&env),
                    Phase::Play => s.settings.begin_play(&env),
                    Phase::Done => {}
                }
            }
            s.note.hint.clear();
            let _ = side_word(side);
            prefs::save(&s);
        }
        self.show();
    }

    pub fn seat_palette_entries(&self) -> Vec<Command> {
        const SEAT_OK: [usize; 22] = [
            C_HINT, C_CLAIM, C_AI_HINT, C_TOOL_FRONT, C_NEXT_CARD, C_REVIEW, C_DDREVIEW, C_COMPARE, C_TABLE_VIEW, C_ANALYSIS_VIEW, C_ANALYSIS_DETAIL, C_DD_ANALYSIS, C_SCORES, C_RUBBER, C_KEYS, C_AUCTION,
            fontscale::C_BIGGER, fontscale::C_SMALLER, fontscale::C_NORMAL, fontscale::C_FULL, u11::C_HELP, C_LEAVE_NET,
        ];
        let mut v = self.palette_entries();
        v.retain(|c| SEAT_OK.contains(&c.id) && !["Previous Deal", "Repeat Deal", "Open All Hands"].contains(&c.name.as_str()));
        v
    }

    fn open_seat_palette(&self) {
        let p = Palette::new(self.seat_palette_entries());
        if let Some(w) = self.win.upgrade() {
            show_palette(&w, &p);
            w.set_palette_open(true);
        }
        self.shared.lock().unwrap().palette = Some(p);
    }

    fn open_palette(&self) {
        let p = Palette::new(self.palette_entries());
        if let Some(w) = self.win.upgrade() {
            show_palette(&w, &p);
            w.set_palette_open(true);
        }
        self.shared.lock().unwrap().palette = Some(p);
    }

    pub fn show(&self) {
        self.net_host_sync();
        let Some(w) = self.win.upgrade() else { return };
        commands_extra::real_cards_guard(&mut self.shared.lock().unwrap());
        w.global::<SuitInk>().set_gen(suittext::generation());
        self.u11_remark_tick();
        {
            let s = self.shared.lock().unwrap();
            annotate_ui::push(&w, &s);
            let env = s.env.as_ref().ok();
            let turn = s.game.as_ref().map(|g| g.actor());
            let human_turn = matches!(turn, Some(Actor::Human(_)));
            let bidding = s.game.as_ref().map(|g| g.phase == Phase::Bidding).unwrap_or(false);
            let playing = s.game.as_ref().map(|g| g.phase == Phase::Play).unwrap_or(false);
            let remaining_ok = s.game.as_ref().map(|g| g.board.tricks.len() <= 11 && g.board.current_trick.is_some()).unwrap_or(false);
            let pending_text = if s.pending.is_empty() {
                String::new()
            } else if bidding {
                format!("Call: {} ... then c d h s n", s.pending)
            } else {
                format!("Card: {} ... then a k q j t 9-2", s.pending)
            };
            let deck = DECK.with(|k| k.borrow().clone());
            let table = Self::table_info(&s);
            let in_net = s.net.is_some();
            let review_view = match (&s.game, &s.review) {
                (Some(g), Some(r)) => Some(after::review_view(g, r, &s.after)),
                _ => None,
            };
            let done = s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false);
            let score_view = match &s.game {
                Some(g) if g.phase == Phase::Done => Some(after::score_view(g, &s.after)),
                _ => None,
            };
            let cx = view::Ctx {
                game: s.game.as_ref(),
                note: &s.note,
                deck: &deck,
                env,
                settings: &s.settings,
                sel: s.sel,
                pending: &pending_text,
                can_undo: !s.history.is_empty() && !s.pause_next && !in_net,
                can_claim: playing && human_turn && remaining_ok && !s.note.thinking && !s.autoplay,
                can_hint: (bidding || playing) && human_turn && !s.note.thinking && !s.autoplay,
                can_next_card: s.waiting_next,
                can_review: s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false),
                autoplay: s.autoplay,
                review: review_view.as_ref(),
                score: score_view.as_ref(),
                score_open: s.score_open && done,
                log_text: &s.log_text,
                can_evaluate: s.game.is_some() && s.env.is_ok(),
                human: s.human,
                table: table.as_ref(),
            };
            view::set_all_hands(s.pf.extra.all_hands == Some(s.epoch));
            view::set_secret(crate::table_aids::secret_seats(&s));
            view::render(&w, &cx);
            commands_extra::real_cards_push(&w, &s);
            w.set_can_compare(s.can_compare());
            let human_ns = seat_is_ns(s.human);
            match s.game.as_ref().filter(|g| g.phase == Phase::Done) {
                Some(g) => {
                    let open = rooms::run_of_game(g, "open", &s.settings);
                    w.set_score_rooms(rooms::score_lines(&open, s.rooms.closed.as_ref(), s.rooms.running, s.rooms.error.as_deref(), s.rooms.totals(), human_ns).into());
                    let h = rooms::imp_headline(&open, s.rooms.closed.as_ref(), s.rooms.running, s.rooms.error.as_deref(), s.rooms.totals(), human_ns);
                    w.set_score_imp_head(h.head.into());
                    w.set_score_imp_sub(h.sub.into());
                    w.set_score_imp_sign(h.sign);
                }
                None => {
                    w.set_score_rooms("".into());
                    w.set_score_imp_head("".into());
                }
            }
            match (s.rooms.compare, Self::both_runs(&s)) {
                (Some(step), Some((o, c, dealer))) => {
                    let max = compare::max_step(&o, c.as_ref().unwrap_or(&o));
                    let step = step.min(max);
                    let step_c = s.rooms.compare_closed.unwrap_or(step).min(max);
                    let title = |r: &rooms::BoardRun| if r.table == "closed" { "Closed room: the computer at all four seats" } else { "Open room: your table" };
                    let lp = compare::panel(&o, title(&o), dealer, step);
                    let (rp, summary) = match &c {
                        Some(c) => (compare::panel(c, title(c), dealer, step_c), compare::summary(&o, c, human_ns)),
                        None => (compare::Panel { title: "No second room for this board".into(), ..Default::default() }, rooms::room_line(&o)),
                    };
                    compare::push(&w, Some((&lp, &rp, summary, step, step_c, max)));
                    let (note, vars) = variations::compare_lines(&s, &o, dealer);
                    w.set_cmp_var_note(note.into());
                    w.set_cmp_vars(slint::ModelRc::new(slint::VecModel::from(vars.into_iter().map(slint::SharedString::from).collect::<Vec<_>>())));
                }
                _ => compare::push(&w, None),
            }
            w.set_cmp_ai_visible(s.rooms.cmp.is_none());
            scores::push(&w, &s);
            self.an_push(&w, &s);
            self.wi_push(&w, &s);
            w.set_next_deal_enabled((!in_net || done) && s.real.is_none());
            w.set_autoplay_enabled(!in_net && s.real.is_none());
        }
        use slint::Model as _;
        let defs = self.menu_defs();
        let cur = w.get_menus();
        if cur.row_count() == defs.len() && cur.row_count() > 0 {
            for (i, d) in defs.into_iter().enumerate() {
                if cur.row_data(i).as_ref() != Some(&d) {
                    cur.set_row_data(i, d);
                }
            }
        } else {
            w.set_menus(ModelRc::new(VecModel::from(defs)));
        }
        crate::table_aids::sync(&mut self.shared.lock().unwrap());
        crate::table_aids::push(&w, &self.shared.lock().unwrap());
        self.show_together(&w);
        matchctl::push(&w, &self.shared.lock().unwrap());
        prefs::push(&w, &self.shared.lock().unwrap());
        commands_extra::push(&w, &self.shared.lock().unwrap());
        forms::push(&w, &self.shared.lock().unwrap());
        entry::push(&w, &self.shared.lock().unwrap());
        infer::push(&w, &self.shared.lock().unwrap());
        self.youare_show(&w);
        pad::push(&w, &self.shared.lock().unwrap());
        altkeys::schedule(self);
        self.apply_font_scale(&w);
        {
            let s = self.shared.lock().unwrap();
            w.set_ai_on(s.settings.ai_analysis);
            w.set_ai_can_hint(s.settings.ai_analysis && s.ai_run.is_none() && w.get_can_hint());
            w.set_ai_busy(s.ai_run.is_some());
            if let Some(r) = &s.ai_run {
                w.set_ai_busy_title(r.title.clone().into());
                w.set_ai_busy_text(format!("{} {}:{:02}", r.label, r.secs / 60, r.secs % 60).into());
            }
        }
    }

    pub fn start(&self) {
        self.new_deal();
    }

    pub fn new_deal(&self) {
        if self.real_cards_refuse() {
            return;
        }
        if self.net_next_board_vote() {
            return;
        }
        if matchctl::guard_new_deal(self) {
            return;
        }
        {
            let mut s = self.shared.lock().unwrap();
            if s.env.is_err() {
                return;
            }
            s.epoch += 1;
            if s.frozen {
                s.frozen = false;
                s.human = SOUTH;
                s.partner_human = true;
                s.partner_computer = true;
            }
            if let Some(r) = s.ai_run.take() {
                r.handle.cancel();
            }
            let env = s.env.clone().unwrap();
            let (n, made) = s.mc_next(&env, false);
            match made {
                Ok(mut g) => {
                    g.seat_person(s.human, s.partner_human);
                    s.u14_ensure_loaded();
                    s.settings.apply_process();
                    s.settings.begin_auction(&env);
                    if g.phase == Phase::Play {
                        s.settings.begin_play(&env);
                    }
                    s.game = Some(g);
                    s.note = view::Note::default();
                    if let Some(h) = s.fm.u.hint.take() {
                        s.note.hint = h;
                    }
                    s.history.clear();
                    s.sel = None;
                    s.pending.clear();
                    s.pause_next = false;
                    s.waiting_next = false;
                    s.autoplay = s.fm.u13.mp.is_some();
                    s.after = after::AfterData::default();
                    s.score_open = false;
                    s.review = None;
                    s.done_handled = false;
                    s.log_text.clear();
                }
                Err(e) => {
                    s.game = None;
                    s.note = view::Note { status: String::new(), thinking: false, error: Some(format!("Could not deal board {n}: {e}")), hint: String::new() };
                }
            }
        }
        self.one_after_deal();
        self.mini_after_deal();
        self.rooms_start();
        self.drive();
    }

    pub fn rooms_start(&self) {
        self.rooms_launch(true, false);
    }

    pub fn rooms_launch(&self, fresh: bool, force: bool) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            if fresh && s.real.is_some() {
                return;
            }
            if fresh {
                s.rooms.cancel();
            } else if s.rooms.running || s.rooms.closed.is_some() {
                return;
            }
            if s.rooms.disabled || (!force && !s.closed_on()) {
                return;
            }
            if matches!(s.net.as_ref().map(|n| &n.role), Some(together::Role::Guest(_))) {
                return;
            }
            let Ok(env) = s.env.clone() else { return };
            let Some(g) = s.game.as_ref() else { return };
            let mut board = g.board.clone();
            if !fresh {
                for seat in 0..4 {
                    board.hands[seat] = Some(Hand { cards: g.original[seat].clone() });
                }
            }
            let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
            s.rooms.stop = Some(stop.clone());
            s.rooms.running = true;
            s.rooms.board = board.board_number;
            (s.rooms.epoch, env, s.settings.clone(), board, stop)
        };
        let (epoch, env, st, board, stop) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rooms::play_closed(&env, &st, &board, &stop))).unwrap_or_else(|_| Err("the computer could not play the closed room".into()));
            let _ = slint::invoke_from_event_loop(move || me.closed_done(epoch, r));
        });
    }

    fn closed_done(&self, epoch: u64, r: Result<Option<rooms::BoardRun>, String>) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.rooms.epoch != epoch {
                return;
            }
            s.rooms.running = false;
            s.rooms.stop = None;
            match r {
                Ok(Some(run)) => s.rooms.closed = Some(run),
                Ok(None) => {}
                Err(e) => s.rooms.error = Some(e),
            }
            s.rooms_settle();
        }
        self.net_send_closed();
        self.show();
    }

    pub fn open_compare(&self) {
        let msg = {
            let mut s = self.shared.lock().unwrap();
            if s.can_compare() {
                s.rooms.cmp = None;
                s.rooms.compare = Some(0);
                s.rooms.compare_closed = None;
                s.score_open = false;
                s.review = None;
                None
            } else if s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) {
                Some(if s.rooms.running {
                    "The computer is still playing this board in the closed room. Try again in a moment.".to_string()
                } else {
                    "There is no closed room for this board.".to_string()
                })
            } else {
                Some("The Compare screen opens when the board is over.".to_string())
            }
        };
        match msg {
            Some(m) => self.open_overlay("Compare", &m),
            None => {
                self.show();
                if let Some(w) = self.win.upgrade() {
                    w.invoke_focus_host();
                }
            }
        }
    }

    pub fn close_compare(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.rooms.compare = None;
            s.rooms.cmp = None;
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn compare_nav(&self, kind: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(step) = s.rooms.compare else { return };
            let Some((o, c, _)) = Self::both_runs(&s) else { return };
            let max = compare::max_step(&o, c.as_ref().unwrap_or(&o));
            let f = |step: usize| match kind {
                0 => 0,
                1 => {
                    if step == 0 {
                        0
                    } else if (step - 1) % 4 == 0 {
                        step.saturating_sub(4)
                    } else {
                        step - (step - 1) % 4
                    }
                }
                2 => step.saturating_sub(1),
                3 => step + 1,
                4 => step + (4 - step % 4),
                _ => max,
            };
            s.rooms.compare = Some(f(step).min(max));
            s.rooms.compare_closed = match s.rooms.compare_closed {
                Some(c) if kind != 0 && kind != 5 => Some(f(c.min(max)).min(max)),
                _ => None,
            };
        }
        self.show();
    }

    pub fn compare_pick(&self, room: i32, i: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(step) = s.rooms.compare else { return };
            let Some((o, c, _)) = Self::both_runs(&s) else { return };
            let run = if room == 0 { Some(&o) } else { c.as_ref() };
            let Some(run) = run else { return };
            let Some(errs) = compare::dd_errors(run) else { return };
            let Some(d) = errs.get(i.max(0) as usize) else { return };
            let to = d.step as usize;
            if room == 0 {
                if s.rooms.compare_closed.is_none() {
                    s.rooms.compare_closed = Some(step);
                }
                s.rooms.compare = Some(to);
            } else {
                s.rooms.compare_closed = Some(to);
            }
            if s.rooms.compare_closed == s.rooms.compare {
                s.rooms.compare_closed = None;
            }
        }
        self.show();
    }

    fn both_runs(s: &State) -> Option<(rooms::BoardRun, Option<rooms::BoardRun>, Seat)> {
        if let Some(c) = s.rooms.cmp.clone() {
            return Some(c);
        }
        let g = s.game.as_ref()?;
        let c = s.rooms.closed.clone()?;
        Some((rooms::run_of_game(g, "open", &s.settings), Some(c), g.board.dealer))
    }

    pub fn compare_ai(&self) {
        let job = {
            let s = self.shared.lock().unwrap();
            if s.ai_run.is_some() || !s.can_compare() || s.rooms.cmp.is_some() {
                return;
            }
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_ref() else { return };
            let closed = s.rooms.closed.as_ref().and_then(ai::Closed::from_run);
            let lost = if s.after.epoch == s.after_epoch { s.after.steps.as_ref().map(|st| st.lost.clone()) } else { None };
            (s.epoch, ai::FinishedBoard::from_game(g), env, s.settings.clone(), lost, closed, s.ai.is_some())
        };
        let (epoch, fin, env, settings, lost, closed, have_ai) = job;
        if !have_ai {
            self.annot_no_model();
            self.open_overlay("AI comparison (no answer)", &format!("{}\n\nThe comparison of the two tables above is the game's own.", ai::ai_off_text()));
            return;
        }
        if fin.contract.is_none() {
            self.open_overlay("AI comparison", "Passed out in the open room: there is nothing to compare.");
            return;
        }
        let mut j = ai::analysis_job(env, settings, fin, lost, closed);
        j.title = "AI comparison".into();
        j.wait_label = format!("{} is comparing the two rooms...", ai::MODEL_MARK);
        self.ai_start(j, epoch);
    }

    pub fn net_send_closed(&self) {
        let s = self.shared.lock().unwrap();
        let (Some(net), Some(run)) = (s.net.as_ref(), s.rooms.closed.as_ref()) else { return };
        if let together::Role::Host(h) = &net.role {
            h.table.server.broadcast(&biq_net::protocol::make_closed_room_ingested(run), None);
        }
    }

    fn status_for(g: &Game, thinking: bool) -> String {
        match (g.phase, g.actor()) {
            (Phase::Done, _) => "Board finished. Press Next deal.".into(),
            (Phase::Bidding, Actor::Human(s)) => format!("Your bid ({})", seat_to_char(s)),
            (Phase::Bidding, Actor::Computer(s)) => format!("{} is bidding", seat_word(s)),
            (Phase::Play, Actor::Human(s)) => {
                if s == g.human { format!("Your play ({})", seat_to_char(s)) } else { format!("Your play from {} (dummy)", seat_word(s)) }
            }
            (Phase::Play, Actor::Computer(s)) => {
                if thinking { format!("{} is playing", seat_word(s)) } else { String::new() }
            }
            _ => String::new(),
        }
    }

    fn drive(&self) {
        if self.shared.lock().unwrap().real.is_some() {
            self.on_board_end();
            self.show();
            return;
        }
        if self.net_active() {
            return self.net_drive();
        }
        if self.shared.lock().unwrap().frozen {
            self.show();
            return;
        }
        if self.shared.lock().unwrap().fm.u13.mini_hold {
            self.show();
            return;
        }
        if self.one_gate() {
            self.show();
            return;
        }
        self.on_board_end();
        let job = {
            let mut s = self.shared.lock().unwrap();
            let Some(env) = s.env.clone().ok() else {
                drop(s);
                self.show();
                return;
            };
            let Some(g) = s.game.as_ref() else {
                drop(s);
                self.show();
                return;
            };
            if s.waiting_next {
                drop(s);
                self.show();
                return;
            }
            let actor = g.actor();
            let snapshot = g.snapshot();
            let phase = g.phase;
            let status_think = Self::status_for(g, true);
            let auto_status = format!("Autoplay: {} is {}", seat_word(g.to_act), if g.phase == Phase::Bidding { "bidding" } else { "playing" });
            let status_idle = Self::status_for(g, false);
            let legal = g.legal_plays();
            let human_play = phase == Phase::Play && matches!(actor, Actor::Human(_));
            let sel_ok = s.sel.map(|c| human_play && legal.iter().any(|x| x.code52() == c)).unwrap_or(false);
            if !sel_ok {
                s.sel = None;
            }
            s.pending.clear();
            let acting = match actor {
                Actor::Computer(seat) => Some(seat),
                Actor::Human(seat) if s.autoplay => Some(seat),
                _ => None,
            };
            let status_think = if s.autoplay && matches!(actor, Actor::Human(_)) { auto_status } else { status_think };
            match acting {
                Some(seat) => {
                    if s.pause_next && !s.autoplay && !(s.pause_enabled && s.trick_pause_ms > 0) && (seat == EAST || seat == WEST) {
                        s.pause_next = false;
                        s.waiting_next = true;
                        s.note.thinking = false;
                        s.note.status = format!("Trick won by {}. Press Next card (or Space).", seat_to_char(seat));
                        drop(s);
                        self.show();
                        return;
                    }
                    if s.pause_next && s.pause_enabled && s.trick_pause_ms > 0 {
                        s.pause_next = false;
                        let epoch = s.epoch;
                        let ms = s.trick_pause_ms;
                        s.note.thinking = false;
                        s.note.status = status_think;
                        drop(s);
                        self.show();
                        let me = self.clone();
                        slint::Timer::single_shot(Duration::from_millis(ms), move || {
                            let same = me.shared.lock().unwrap().epoch == epoch;
                            if same {
                                me.drive();
                            }
                        });
                        return;
                    }
                    s.pause_next = false;
                    let job = (s.epoch, env, s.settings.clone(), snapshot, seat, phase);
                    s.note.thinking = true;
                    s.note.status = status_think;
                    Some(job)
                }
                None => {
                    s.pause_next = false;
                    s.note.thinking = false;
                    s.note.status = status_idle;
                    None
                }
            }
        };
        self.show();
        if let Some((epoch, env, settings, board, seat, phase)) = job {
            let me = self.clone();
            std::thread::spawn(move || {
                let _busy = biq_core::dds::FrontBusy::new();
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match phase {
                    Phase::Bidding => {
                        let (b, who) = game::computer_call(&env, &settings, &board, seat);
                        Move::Call(b, who)
                    }
                    _ => match game::computer_card(&env, &settings, &board, seat) {
                        Some(c) => Move::Card(c),
                        None => Move::Card(Card::new(0, 0)),
                    },
                }));
                let mv = r.map_err(|_| "the engine failed on this move".to_string());
                let _ = slint::invoke_from_event_loop(move || me.computer_done(epoch, seat, mv));
            });
        }
    }

    fn on_board_end(&self) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            let done = s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false);
            if !done {
                s.done_handled = false;
                return;
            }
            if s.done_handled {
                return;
            }
            let guest_log: Option<Option<String>> = match s.net.as_ref().map(|n| &n.role) {
                Some(together::Role::Guest(g)) => {
                    if g.table.host_result.is_none() {
                        return;
                    }
                    Some(g.table.logged_to.clone())
                }
                _ => None,
            };
            s.done_handled = true;
            s.rubber_feed();
            s.rooms_settle();
            let Some(env) = s.env.clone().ok() else { return };
            let g = s.game.as_ref().unwrap();
            let (board, original, vul, trump) = (g.board.clone(), g.original.clone(), g.board.vul(), after::trump_of(g));
            let has_contract = g.contract.is_some();
            let full = original.iter().all(|h| h.len() == 13);
            let text = if !has_contract {
                "Passed out: nothing is logged for this board.".to_string()
            } else if let Some(at) = &guest_log {
                match at {
                    Some(p) => format!("Logged by the host to {p}"),
                    None => "Not logged here: the host keeps this table's log.".to_string(),
                }
            } else if !s.pf.extra.log_enabled {
                "Hand log is off (Preferences): nothing is logged.".to_string()
            } else if !full {
                "Not logged here: this window did not see every hand.".to_string()
            } else {
                let _ = s.ensure_log();
                let lo = board_log::LogOpts { sgw: s.pf.extra.log_format != 2, pbn: s.pf.extra.log_format != 1, pavlicek: s.pf.extra.pav_numbers };
                let extras = s.log_extras();
                match s.log.as_ref().map(|l| (l.file.clone(), l.log_board(&board, &original, lo, &extras))) {
                    Some((f, Ok(true))) => format!("Logged to {}", f.display()),
                    Some((_, Ok(false))) => "Passed out: nothing is logged for this board.".to_string(),
                    Some((f, Err(e))) => format!("Board log {} failed: {e}", f.display()),
                    None => s.log_text.clone(),
                }
            };
            s.log_text = text;
            s.after_epoch += 1;
            let ep = s.after_epoch;
            s.after = after::AfterData { epoch: ep, dd: None, steps: None };
            s.score_open = true;
            s.review = None;
            if !full {
                s.after = after::AfterData { epoch: ep, dd: Some(Err("The double-dummy table needs every hand, and this window did not see them all.".into())), steps: Some(after::Steps::default()) };
                drop(s);
                self.show();
                return;
            }
            (ep, original, vul, board.tricks.clone(), trump)
        };
        self.multiplay_board_end();
        self.show();
        let (ep, original, vul, tricks, trump) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let dd = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| after::compute_dd(&original, vul))).unwrap_or_else(|_| Err("the solver failed".into()));
            let me2 = me.clone();
            let _ = slint::invoke_from_event_loop(move || me2.dd_done(ep, dd));
            let steps = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| after::compute_steps(&original, &tricks, trump))).unwrap_or_default();
            let _ = slint::invoke_from_event_loop(move || me.steps_done(ep, steps));
        });
    }

    fn dd_done(&self, ep: u64, r: Result<after::DdInfo, String>) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.after.epoch != ep {
                return;
            }
            s.after.dd = Some(r);
        }
        self.show();
    }

    fn steps_done(&self, ep: u64, steps: after::Steps) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.after.epoch != ep {
                return;
            }
            s.after.steps = Some(steps);
            if let (Some(g), Some(r)) = (s.game.as_ref(), s.review) {
                if r.first_error && r.pos == 0 {
                    let t = after::nav_target(g, &s.after, 0, 6);
                    s.review = Some(after::Review { pos: t, first_error: false, ..r });
                }
            }
        }
        self.show();
    }

    pub fn close_score(&self) {
        self.shared.lock().unwrap().score_open = false;
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn open_review(&self, dd: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(g) = s.game.as_ref() else { return };
            if g.phase != Phase::Done {
                return;
            }
            let mut pos = 0;
            let mut first_error = false;
            if dd {
                if s.after.steps.is_some() {
                    pos = after::nav_target(g, &s.after, 0, 6);
                } else {
                    first_error = true;
                }
            }
            s.review = Some(after::Review { pos, dd, first_error });
            s.score_open = false;
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn close_review(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.review = None;
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn review_nav(&self, kind: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let (Some(g), Some(r)) = (s.game.as_ref(), s.review) else { return };
            let t = after::nav_target(g, &s.after, r.pos, kind);
            s.review = Some(after::Review { pos: t, first_error: false, ..r });
        }
        self.show();
    }

    pub fn review_jump(&self, step: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let (Some(g), Some(r)) = (s.game.as_ref(), s.review) else { return };
            let t = (g.board.auction.len() + step.max(0) as usize).min(after::max_pos(g));
            s.review = Some(after::Review { pos: t, first_error: false, ..r });
        }
        self.show();
    }

    pub fn review_toggle_dd(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            if let Some(r) = s.review {
                s.review = Some(after::Review { dd: !r.dd, ..r });
            }
        }
        self.show();
    }

    pub fn open_eval(&self) {
        let Some(w) = self.win.upgrade() else { return };
        let human = {
            let s = self.shared.lock().unwrap();
            match &s.game {
                Some(g) => g.human,
                None => return,
            }
        };
        w.set_eval_sel(human as i32 * 4 + seat_partner(human) as i32);
        w.set_eval_note(
            "Asks what the player in the column can know about the hand in the row: exact for a hand it sees (its own, dummy once the \
             opening lead is down), otherwise its belief from the calls, the play and the cards it sees. Own Hand: your own hand."
                .into(),
        );
        w.set_eval_open(true);
        self.show();
    }

    pub fn close_eval(&self) {
        if let Some(w) = self.win.upgrade() {
            w.set_eval_open(false);
            w.invoke_focus_host();
        }
        self.show();
    }

    pub fn eval_run(&self, own: bool) {
        let Some(w) = self.win.upgrade() else { return };
        let sel = w.get_eval_sel().clamp(0, 15) as u8;
        w.set_eval_open(false);
        let job = {
            let mut s = self.shared.lock().unwrap();
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_ref() else { return };
            let (ask, about) = if own { (g.human, g.human) } else { (sel / 4, sel % 4) };
            if crate::table_aids::board_on(&s) && ask != g.human {
                s.note.hint = format!("Evaluate: {}", crate::table_aids::EVAL_OWN);
                drop(s);
                self.show();
                return;
            }
            let board = if s.net.is_some() { crate::table_aids::public_board(&s, &g.board) } else { g.board.clone() };
            let round = board.auction.len() / 4 + 1;
            let ns = view::system_of(&env, &s.settings, NORTH);
            let ew = view::system_of(&env, &s.settings, EAST);
            if g.phase != Phase::Done && crate::table_aids::ruled_off(&s) {
                s.note.hint = crate::table_aids::RULED_OFF.into();
                drop(s);
                self.show();
                return;
            }
            s.eval_on = s.eval_on || (s.net.is_some() && g.phase != Phase::Done);
            s.note.hint = format!("{}{} about {} ...", crate::table_aids::EVAL_NOTE, seat_word(ask), seat_word(about));
            s.epoch += 0;
            (env, board, ask, about, round, ns, ew)
        };
        self.show();
        let (env, board, ask, about, round, ns, ew) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| he::evaluate(&env.data_dir, &env.sys_dir, &board, ask, about, Some(&ns), Some(&ew), 300, 0, 4.0, usize::MAX)));
            let _ = slint::invoke_from_event_loop(move || me.eval_done(ask, about, round, r.map_err(|_| "the evaluation failed on this position".to_string())));
        });
    }

    fn eval_done(&self, ask: Seat, about: Seat, round: usize, r: Result<he::View, String>) {
        self.shared.lock().unwrap().note.hint.clear();
        let (title, text) = match r {
            Ok(v) => after::eval_text(&v, ask, about, round),
            Err(e) => ("Evaluate".to_string(), format!("Could not evaluate: {e}")),
        };
        self.show();
        self.open_overlay(&title, &text);
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_mono(true);
        }
    }

    fn computer_done(&self, epoch: u64, seat: Seat, mv: Result<Move, String>) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.epoch != epoch {
                return;
            }
            let env = s.env.clone().unwrap();
            let settings = s.settings.clone();
            let solo = s.net.is_none() && s.partner_computer;
            let Some(g) = s.game.as_mut() else { return };
            if g.to_act != seat {
                return;
            }
            let before = g.phase;
            let tricks_before = g.board.tricks.len();
            match mv {
                Ok(Move::Call(b, _who)) => {
                    let _ = g.call(b);
                }
                Ok(Move::Card(c)) => {
                    if g.play(c, &game::engine_score(&env)).is_err() {
                        let first = g.legal_plays()[0];
                        let _ = g.play(first, &game::engine_score(&env));
                    }
                }
                Err(_) => match g.phase {
                    Phase::Bidding => {
                        let _ = g.call(game::pass());
                    }
                    _ => {
                        let first = g.legal_plays()[0];
                        let _ = g.play(first, &game::engine_score(&env));
                    }
                },
            }
            if before == Phase::Bidding && g.phase == Phase::Play {
                settings.begin_play(&env);
                u11::turn_for_declarer(g, settings.swap_ns_declarer && solo);
            }
            let trick_done = g.board.tricks.len() > tricks_before && g.phase == Phase::Play;
            s.pause_next = trick_done;
            s.note.hint.clear();
        }
        self.drive();
    }

    fn after_human_action(&self) {
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
        self.drive();
    }

    pub fn human_call(&self, b: Bid) {
        if self.blunder_gate_call(&b) {
            return;
        }
        self.human_call_now(b);
        self.blunder_clear();
    }

    pub fn human_call_now(&self, mut b: Bid) {
        let (alert, expl) = match self.win.upgrade() {
            Some(w) => (w.get_alert_checked(), w.get_explain_text().to_string()),
            None => (false, String::new()),
        };
        if self.net_active() {
            if alert {
                b.alert = true;
            }
            if !expl.trim().is_empty() {
                b.explanation = expl.trim().to_string();
            }
            if self.net_human_call(b) {
                if let Some(w) = self.win.upgrade() {
                    w.set_alert_checked(false);
                    w.set_explain_text("".into());
                }
            }
            return;
        }
        {
            let mut s = self.shared.lock().unwrap();
            let env = s.env.clone().ok();
            let settings = s.settings.clone();
            let solo = s.net.is_none() && s.partner_computer;
            let Some(g) = s.game.as_mut() else { return };
            if g.actor() != Actor::Human(g.human) || g.phase != Phase::Bidding {
                return;
            }
            if !game::call_is_legal(&g.board.auction, g.board.dealer, &b) {
                return;
            }
            if alert {
                b.alert = true;
            }
            if !expl.trim().is_empty() {
                b.explanation = expl.trim().to_string();
            }
            let snapshot = g.clone();
            if g.call(b).is_err() {
                return;
            }
            if g.phase == Phase::Play {
                if let Some(env) = env {
                    settings.begin_play(&env);
                }
                u11::turn_for_declarer(g, settings.swap_ns_declarer && solo);
            }
            s.history.push(snapshot);
            s.note.hint.clear();
        }
        if let Some(w) = self.win.upgrade() {
            w.set_alert_checked(false);
            w.set_explain_text("".into());
        }
        self.after_human_action();
    }

    pub fn human_card(&self, code: u8) {
        if self.sigwarn_gate(code) {
            return;
        }
        self.human_card_checked(code);
    }

    pub fn human_card_checked(&self, code: u8) {
        if self.blunder_gate_card(code) {
            return;
        }
        self.human_card_now(code);
        self.blunder_clear();
    }

    pub fn human_card_now(&self, code: u8) {
        if self.net_active() {
            self.net_human_card(Card::from_code52(code));
            return;
        }
        {
            let mut s = self.shared.lock().unwrap();
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_mut() else { return };
            if !matches!(g.actor(), Actor::Human(_)) || g.phase != Phase::Play {
                return;
            }
            let card = Card::from_code52(code);
            let snapshot = g.clone();
            let tricks_before = g.board.tricks.len();
            if g.play(card, &game::engine_score(&env)).is_err() {
                return;
            }
            let trick_done = g.board.tricks.len() > tricks_before && g.phase == Phase::Play;
            s.pause_next = trick_done;
            s.history.push(snapshot);
            s.sel = None;
            s.note.hint.clear();
        }
        self.after_human_action();
    }

    pub fn next_card(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            if !s.waiting_next {
                return;
            }
            s.waiting_next = false;
            s.pause_next = false;
        }
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
        self.drive();
    }

    pub fn toggle_autoplay(&self) {
        if self.net_active() {
            return;
        }
        let on = {
            let mut s = self.shared.lock().unwrap();
            if s.game.is_none() {
                return;
            }
            s.autoplay = !s.autoplay;
            s.autoplay
        };
        if on {
            self.shared.lock().unwrap().waiting_next = false;
        }
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
        self.drive();
    }

    pub fn undo(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(prev) = s.history.pop() else { return };
            let env = s.env.clone().ok();
            let settings = s.settings.clone();
            s.epoch += 1;
            s.pause_next = false;
            s.waiting_next = false;
            s.sel = None;
            s.pending.clear();
            s.note.hint.clear();
            s.note.thinking = false;
            s.review = None;
            s.score_open = false;
            if let Some(env) = env {
                match prev.phase {
                    Phase::Bidding => settings.begin_auction(&env),
                    _ => settings.begin_play(&env),
                }
            }
            s.game = Some(prev);
        }
        self.drive();
    }

    pub fn hint(&self) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            if crate::table_aids::ruled_off(&s) {
                s.note.hint = crate::table_aids::RULED_OFF.into();
                drop(s);
                self.show();
                return;
            }
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_ref() else { return };
            let seat = match g.actor() {
                Actor::Human(x) => x,
                _ => return,
            };
            if s.note.thinking {
                return;
            }
            let net = s.net.is_some();
            let mut settings = s.settings.clone();
            settings.use_nopeek |= net;
            let board = if net { crate::table_aids::own_view(&g.snapshot(), seat) } else { g.snapshot() };
            let job = (s.epoch, env, settings, board, seat, g.phase);
            let ctx = plan_ui::HintCtx { epoch: s.epoch, env: job.1.clone(), settings: job.2.clone(), input: ai::HintInput::from_game(g).at_table(seat, net), seat };
            s.hint_ctx = Some(ctx);
            s.note.hint = "Hint: thinking ...".into();
            job
        };
        self.show();
        let (epoch, env, settings, board, seat, phase) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match phase {
                Phase::Bidding => {
                    let (b, who) = game::computer_call(&env, &settings, &board, seat);
                    let (t, _) = view::call_text(&b);
                    let sys_name = {
                        let (ns, ew) = settings.side_names();
                        if seat_is_ns(seat) { ns } else { ew }
                    };
                    let sys = biq_core::bidding_systems::get_system(&env.sys_dir, &sys_name);
                    let d = biq_core::bid_descriptions::describe_bid(&b, &board.auction, seat, board.dealer, &sys);
                    let why = if !b.explanation.is_empty() {
                        b.explanation.clone()
                    } else if !b.rule_reason.is_empty() {
                        b.rule_reason.clone()
                    } else {
                        d.help.clone()
                    };
                    (format!("Hint: bid {} \u{2014} {} ({}; {})", t, why, d.points, who), format!("Bid {t}"), format!("{why}\n\n{} ({who})", d.points))
                }
                _ => match game::card_hint(&env, &settings, &board, seat) {
                    Some((c, why)) => {
                        let rank = match rank_to_char(c.rank) {
                            'T' => "10".to_string(),
                            x => x.to_string(),
                        };
                        let head = format!("Play {}{}", view::suit_symbol(c.suit), rank);
                        (format!("Hint: play {}{}{}", view::suit_symbol(c.suit), rank, if why.is_empty() { String::new() } else { format!(" \u{2014} {why}") }), head, why)
                    }
                    None => ("Hint: no card found.".to_string(), "No card found".to_string(), String::new()),
                },
            }));
            let (text, head, body) = r.unwrap_or_else(|_| ("Hint: the engine failed on this position.".to_string(), "The engine failed".to_string(), "The engine failed on this position.".to_string()));
            let _ = slint::invoke_from_event_loop(move || {
                me.hint_done(epoch, text);
                me.hint_window(epoch, &head, &body);
            });
        });
    }

    fn hint_done(&self, epoch: u64, text: String) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.epoch != epoch {
                return;
            }
            s.note.hint = text;
        }
        self.show();
    }

    pub fn ai_hint(&self) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            if s.ai_run.is_some() || s.note.thinking || s.autoplay {
                return;
            }
            if crate::table_aids::ruled_off(&s) {
                s.note.hint = crate::table_aids::RULED_OFF.into();
                drop(s);
                self.show();
                return;
            }
            s.ai_hint_on = s.net.is_some();
            if !s.settings.ai_analysis || s.ai.is_none() {
                drop(s);
                self.open_overlay(&format!("{} (no answer)", plan::PLAN_TITLE), &ai::ai_off_text());
                return;
            }
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_ref() else { return };
            let seat = match g.actor() {
                Actor::Human(x) => x,
                _ => return,
            };
            let net = s.net.is_some();
            let input = ai::HintInput::from_game(g).at_table(seat, net);
            let made_for = plan_ui::made_for(&input);
            let mut settings = s.settings.clone();
            settings.use_nopeek |= net;
            (s.epoch, plan::plan_job(env, settings, input, seat), made_for)
        };
        self.shared.lock().unwrap().plan_made_for = job.2;
        self.ai_start(job.1, job.0);
    }

    pub fn ai_analysis(&self) {
        let job = {
            let s = self.shared.lock().unwrap();
            if s.ai_run.is_some() {
                return;
            }
            if !s.settings.ai_analysis || s.ai.is_none() {
                drop(s);
                self.open_overlay("AI Analysis (no answer)", &ai::ai_off_text());
                return;
            }
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_ref() else { return };
            if g.phase != Phase::Done {
                return;
            }
            let fin = ai::FinishedBoard::from_game(g);
            let lost = if s.after.epoch == s.after_epoch { s.after.steps.as_ref().map(|st| st.lost.clone()) } else { None };
            (s.epoch, fin, env, s.settings.clone(), lost)
        };
        let (epoch, fin, env, settings, lost) = job;
        if fin.contract.is_none() {
            self.open_overlay("AI Analysis", "Passed out: there is nothing to analyse on this board.");
            return;
        }
        self.ai_start(ai::analysis_job(env, settings, fin, lost, None), epoch);
    }

    fn ai_start(&self, job: ai::Job, epoch: u64) {
        let (title, label) = (job.title.clone(), job.wait_label.clone());
        {
            let mut s = self.shared.lock().unwrap();
            let label = ai::with_model(&label, s.ai.as_ref().map(|a| a.config().current_backend()).unwrap_or(iq_llm::Backend::None));
            let (me_tick, me_done) = (self.clone(), self.clone());
            let t2 = title.clone();
            let Some(a) = s.ai.as_ref() else { return };
            let handle = a.run(
                job,
                move |secs| {
                    let me = me_tick.clone();
                    let _ = slint::invoke_from_event_loop(move || me.ai_tick(epoch, secs));
                },
                move |out| {
                    let _ = slint::invoke_from_event_loop(move || me_done.ai_done(epoch, &t2, out));
                },
            );
            s.ai_run = Some(AiRun { handle, title, label, secs: 0, epoch });
        }
        self.show();
    }

    fn ai_tick(&self, epoch: u64, secs: u64) {
        {
            let mut s = self.shared.lock().unwrap();
            match s.ai_run.as_mut() {
                Some(r) if r.epoch == epoch => r.secs = secs,
                _ => return,
            }
        }
        self.show();
    }

    fn ai_done(&self, epoch: u64, title: &str, out: ai::Outcome) {
        if matches!(out, ai::Outcome::Cancelled) {
            return;
        }
        let who = self.shared.lock().unwrap().ai.as_ref().map(|a| a.config().current_backend()).unwrap_or(iq_llm::Backend::Local);
        {
            let mut s = self.shared.lock().unwrap();
            match s.ai_run.take() {
                Some(r) if r.epoch == epoch && s.epoch == epoch => {}
                Some(r) => {
                    s.ai_run = Some(r);
                    return;
                }
                None => return,
            }
        }
        if who == iq_llm::Backend::None && matches!(out, ai::Outcome::NoModel(_)) && (title == "AI comparison" || title == "AI Analysis") {
            self.annot_no_model();
        }
        match out {
            ai::Outcome::Answer { text, .. } => {
                let text = if title == plan::PLAN_TITLE { text } else { format!("{}\n\nwritten by: {}", text.trim_end(), who.writer()) };
                self.annot_answer(title, &text, who);
                if title == "AI Analysis" {
                    let mut s = self.shared.lock().unwrap();
                    if let Some(g) = s.game.as_ref() {
                        let e = u10::LogEntry { board: g.board.board_number, deal_id: biq_core::pavlicek::deal_id(&g.original), title: title.to_string(), text: text.clone() };
                        s.fm.u.remember(e);
                    }
                }
                if title == plan::PLAN_TITLE {
                    match plan::open_payload(&text) {
                        Some((header, p)) => self.open_plan(&header, &p),
                        None => self.open_plan_text(&text),
                    }
                    self.show();
                    return;
                }
                if title == "AI Analysis" || title == "AI comparison" {
                    self.open_analysis_window(title, &text);
                    self.show();
                    return;
                }
                self.open_overlay(title, &text)
            }
            ai::Outcome::NoModel(_) if who == iq_llm::Backend::None => self.open_overlay(&format!("{title} (no answer)"), &ai::ai_off_text()),
            ai::Outcome::NoModel(t) => self.open_overlay(&format!("{title} (no answer)"), &format!("The {} model did not answer.\n\n{t}", who.word())),
            ai::Outcome::Failed(e) => self.open_overlay(&format!("{title} (no answer)"), &ai::failed_text(who, &e)),
            ai::Outcome::Cancelled => {}
        }
        self.show();
    }

    pub fn open_analysis_window(&self, heading: &str, text: &str) {
        let (title, made_for) = {
            let s = self.shared.lock().unwrap();
            let board = s.game.as_ref().map(|g| g.board.board_number).unwrap_or(0);
            let what = if heading == "AI comparison" { "both rooms as they were played" } else { "as it was played" };
            (plan_ui::tool_title("AI analysis", &s.me_name, s.human), format!("Made for board {board}, {what}."))
        };
        let c = toolwin::Content { title, heading: heading.into(), made_for, text: biq_core::bidding_systems::display_text(text), ..Default::default() };
        let table = self.win.upgrade();
        if let Some(w) = toolwin::open(toolwin::ANALYSIS, &c, table.as_ref().map(|w| w.window())) {
            self.annot_window(&w);
        }
    }

    pub fn ai_cancel(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            if let Some(r) = s.ai_run.take() {
                r.handle.cancel();
                s.note.status = "AI request cancelled.".into();
            }
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn claim(&self) {
        if self.net_active() {
            self.claim_run(None);
            return;
        }
        let job = {
            let mut s = self.shared.lock().unwrap();
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_ref() else { return };
            if g.phase != Phase::Play || !matches!(g.actor(), Actor::Human(_)) || s.note.thinking {
                return;
            }
            if s.fm.u14.one.is_some() {
                s.note.hint = "Claim needs all four hands: in One Player mode play the board out.".into();
                drop(s);
                self.show();
                return;
            }
            let Actor::Human(claimer) = g.actor() else { return };
            let job = (s.epoch, env, g.snapshot(), claimer);
            s.note.hint = "Claim: checking double dummy ...".into();
            job
        };
        self.show();
        let (epoch, env, board, claimer) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game::claim_check_by(&env, &board, claimer))).unwrap_or(None);
            let _ = slint::invoke_from_event_loop(move || me.claim_done(epoch, r));
        });
    }

    fn claim_done(&self, epoch: u64, r: Option<(String, i64, i64)>) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.epoch != epoch {
                return;
            }
            let Some(env) = s.env.clone().ok() else { return };
            match r {
                None => {
                    s.note.hint = "Claim refused: your side cannot be shown to take every remaining trick against best defence.".into();
                }
                Some((side, decl_total, _def)) => {
                    let snapshot = s.game.clone();
                    let Some(g) = s.game.as_mut() else { return };
                    if g.apply_claim(decl_total, &game::engine_score(&env)).is_ok() {
                        if let Some(sn) = snapshot {
                            s.history.push(sn);
                        }
                        s.note.hint = format!("Claim accepted: {} take the rest.", if side == "NS" { "North-South" } else { "East-West" });
                        s.note.status = "Board finished. Press Next deal.".into();
                        s.note.thinking = false;
                    }
                }
            }
        }
        self.drive();
    }

    #[allow(clippy::too_many_arguments)]
    fn key(&self, text: &str, ctrl: bool, alt: bool, shift: bool, meta: bool, repeat: bool, typing: bool) -> bool {
        if !repeat {
            let mut sh = self.shared.lock().unwrap();
            if !sh.pad.drivers.is_empty() && !sh.pad.keys_last {
                sh.pad.keys_last = true;
                drop(sh);
                self.show();
            }
        }
        local::note_key(text, ctrl, alt);
        let Some(win) = self.win.upgrade() else { return false };
        let named = |k: Key| text == String::from(char::from(k));
        let t = text.to_lowercase();
        if !meta && iq_ui::winmode::is_f11(text, ctrl, alt) {
            self.toggle_full();
            return true;
        }
        if text == "\t" && !ctrl && !alt && !meta && !typing && self.youare_tab(true, repeat) {
            return true;
        }
        if alt && !ctrl && !meta && !(typing && win.get_text_typing()) && t.chars().count() == 1 && t.chars().all(|c| c.is_alphanumeric()) {
            if let Some(e) = altkeys::find(&win, &self.menu_bar(), &t) {
                let heading = if e.heading { mnemonics::menu_of_letter(&self.menu_bar(), &t) } else { None };
                match heading {
                    Some(i) => {
                        win.set_menu_open_which(i as i32);
                        win.set_menu_open_seq(win.get_menu_open_seq() + 1);
                    }
                    None => {
                        let (wk, c, (x, y)) = (win.as_weak(), self.clone(), e.rect.center());
                        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                            if let Some(w) = wk.upgrade() {
                                iq_ui::pad::click(w.window(), x as f32, y as f32);
                                c.show();
                            }
                        });
                    }
                }
                return true;
            }
        }
        if !ctrl && self.shared.lock().unwrap().ai_run.is_some() {
            if named(Key::Escape) {
                self.ai_cancel();
            }
            return true;
        }
        if !ctrl && self.shared.lock().unwrap().wi.is_some() {
            if named(Key::Escape) {
                self.wi_close();
            } else if let Some(d) = viewtext::key_step(text).filter(|_| !alt && !meta) {
                viewtext::view_step(&win, "whatif", d);
            }
            return true;
        }
        if !ctrl && self.shared.lock().unwrap().rooms.compare.is_some() && !win.get_fb_open() {
            if named(Key::RightArrow) {
                self.compare_nav(3);
            } else if named(Key::LeftArrow) {
                self.compare_nav(2);
            } else if named(Key::DownArrow) || named(Key::PageDown) {
                self.compare_nav(4);
            } else if named(Key::UpArrow) || named(Key::PageUp) {
                self.compare_nav(1);
            } else if named(Key::Home) {
                self.compare_nav(0);
            } else if named(Key::End) {
                self.compare_nav(5);
            } else if t == "o" {
                self.wi_open(0);
            } else if t == "c" {
                self.wi_open(1);
            } else if t == "b" {
                self.wi_open_call();
            } else if t == "k" {
                self.wi_open_call_room(1);
            } else if named(Key::Escape) {
                self.close_compare();
            } else if let Some(d) = viewtext::key_step(text).filter(|_| !alt && !meta) {
                viewtext::compare_step(&win, d);
            }
            return true;
        }
        if !ctrl && !alt && !meta && self.shared.lock().unwrap().scores.open && self.shared.lock().unwrap().scores.fb.is_none() {
            if self.scores_key(named(Key::Escape), named(Key::UpArrow), named(Key::DownArrow), text == "\n" || text == "\r") {
                return true;
            }
            if let Some(d) = viewtext::key_step(text).filter(|_| !typing) {
                viewtext::view_step(&win, "scores", d);
                return true;
            }
            if !typing {
                return true;
            }
        }
        if alt && !ctrl && !meta && !typing && t.chars().count() == 1 && t.chars().all(|c| c.is_alphanumeric()) {
            if let Some(i) = mnemonics::menu_of_letter(&self.menu_bar(), &t) {
                win.set_menu_open_which(i as i32);
                win.set_menu_open_seq(win.get_menu_open_seq() + 1);
                return true;
            }
        }
        if ctrl && !alt {
            let is = |l: &str, ctl: &str| t == l || t == ctl;
            if is("k", "\u{b}") || (shift && is("p", "\u{10}")) {
                self.open_palette();
                return true;
            }
            if !typing {
                if self.extra_key(text, &t, shift) || self.u13_key(&t, shift) {
                    return true;
                }
                if t == "1" {
                    self.an_show(false);
                    return true;
                }
                if t == "2" {
                    self.an_show(true);
                    return true;
                }
                if t == "3" {
                    self.open_compare();
                    return true;
                }
                if is("n", "\u{e}") {
                    self.new_deal();
                    return true;
                }
                if is("z", "\u{1a}") {
                    self.undo();
                    return true;
                }
                if is("h", "\u{8}") {
                    self.hint();
                    return true;
                }
                if is("l", "\u{c}") {
                    self.claim();
                    return true;
                }
                if is("q", "\u{11}") {
                    local::note_quit("Ctrl+Q");
                    let _ = slint::quit_event_loop();
                    return true;
                }
                if is("d", "\u{4}") {
                    self.open_review(true);
                    return true;
                }
                if is("e", "\u{5}") {
                    self.open_eval();
                    return true;
                }
                if !shift && is("g", "\u{7}") {
                    toolwin::raise_all();
                    return true;
                }
                if !shift {
                    let id = if is("a", "\u{1}") {
                        Some(C_AUTOPLAY)
                    } else if is("r", "\u{12}") {
                        Some(C_REVIEW)
                    } else if is("m", "\u{d}") {
                        Some(C_SCORES)
                    } else if is("i", "\u{9}") {
                        Some(C_AI_HINT)
                    } else {
                        None
                    };
                    if let Some(id) = id {
                        if self.command_enabled(id) {
                            self.run_command(id);
                        }
                        return true;
                    }
                }
                if t == "/" || t == "\u{1f}" {
                    self.open_overlay("Keys", &self.keys_full());
                    return true;
                }
                if self.text_size_key(&win, &t, typing) {
                    return true;
                }
            }
        }
        if !ctrl && !alt && !meta {
            if let Some(d) = viewtext::key_step(text) {
                if let Some(view) = viewtext::top_view(&win).filter(|v| !typing || matches!(*v, "text" | "flow" | "prefs" | "match" | "deal")) {
                    if viewtext::view_step(&win, view, d) && view == "analysis" {
                        self.show();
                    }
                    return true;
                }
            }
        }
        if typing {
            if !ctrl && !alt && crate::sigwarn::is_open() && win.get_bl_open() && (named(Key::Escape) || text == "\n" || text == "\r") {
                win.invoke_bl_act(2);
                return true;
            }
            if named(Key::Escape) {
                if win.get_fm_open() {
                    self.fm_close();
                    return true;
                }
                if win.get_pf_open() {
                    self.pf_close();
                    return true;
                }
                if win.get_overlay_open() {
                    win.set_overlay_open(false);
                    win.set_overlay_extra_label("".into());
                    win.set_overlay_rich(Default::default());
                    win.invoke_focus_host();
                    return true;
                }
                if !win.get_palette_open() && !win.get_about_open() {
                    win.invoke_focus_host();
                    return true;
                }
            }
            return false;
        }
        if !ctrl && !alt && !meta {
            if named(Key::Escape) {
                if win.get_ea_open() {
                    self.ea_close();
                    return true;
                }
                if win.get_eval_open() {
                    self.close_eval();
                    return true;
                }
                if self.shared.lock().unwrap().review.is_some() {
                    self.close_review();
                    return true;
                }
                if self.shared.lock().unwrap().score_open {
                    self.close_score();
                    return true;
                }
                if self.shared.lock().unwrap().an.open && !win.get_zoomed() {
                    self.an_show(false);
                    return true;
                }
            }
            if self.shared.lock().unwrap().review.is_some() {
                let k = if named(Key::LeftArrow) {
                    Some(2)
                } else if named(Key::RightArrow) {
                    Some(3)
                } else if named(Key::Home) {
                    Some(0)
                } else if named(Key::End) {
                    Some(5)
                } else if t == "f" {
                    Some(6)
                } else {
                    None
                };
                if let Some(k) = k {
                    self.review_nav(k);
                    return true;
                }
                if let Some(d) = viewtext::key_step(text).filter(|_| !typing) {
                    viewtext::review_step(&win, d);
                    return true;
                }
            }
        }
        if !ctrl && !alt && !meta && text == " " && self.shared.lock().unwrap().waiting_next {
            self.next_card();
            return true;
        }
        if !ctrl && !alt && !meta {
            let (phase, actor) = {
                let s = self.shared.lock().unwrap();
                match &s.game {
                    Some(g) => (Some(g.phase), Some(g.actor())),
                    None => (None, None),
                }
            };
            match (phase, actor) {
                (Some(Phase::Bidding), Some(Actor::Human(_))) => {
                    if self.bidding_key(&t, named(Key::Escape) || named(Key::Backspace)) {
                        return true;
                    }
                }
                (Some(Phase::Play), Some(Actor::Human(_))) => {
                    if self.play_key(&t, named(Key::LeftArrow), named(Key::RightArrow), text == "\n" || text == "\r" || text == " ", named(Key::Escape) || named(Key::Backspace)) {
                        return true;
                    }
                }
                _ => {}
            }
        }
        if !ctrl && !alt && !meta && (text == "b" || text == "B") && win.get_zoomed() && self.shared.lock().unwrap().an.open {
            let g = analysis_ui::geo(&win);
            let cur = (win.get_src_x() as i32, win.get_src_y() as i32);
            let seat = (0..4usize).find(|s| {
                let (x, y, _, _) = analysis_ui::pane_rect(&g, analysis_ui::hand_digit(*s));
                (x - cur.0).abs() <= 1 && (y - cur.1).abs() <= 1
            });
            if let Some(seat) = seat.filter(|s| win.get_an_belief_mask() & (1 << s) != 0) {
                let (x, y, w, h) = analysis_ui::beliefs_rect(&g, seat);
                win.set_src_x(x as f32);
                win.set_src_y(y as f32);
                win.set_src_w(w as f32);
                win.set_src_h(h as f32);
                win.set_an_belief_force(seat as i32);
                return true;
            }
        }
        let k = key_input(text, ctrl, alt, shift, meta, repeat, KeyOptions::default());
        let scr = self.screen(&win, typing);
        let out = self.shared.lock().unwrap().zoom.handle_key(&scr, k);
        self.apply_zoom(&win, out.effect);
        out.consumed
    }

    fn bidding_key(&self, t: &str, clear: bool) -> bool {
        let pending = self.shared.lock().unwrap().pending.clone();
        if clear && !pending.is_empty() {
            self.shared.lock().unwrap().pending.clear();
            self.show();
            return true;
        }
        let ch = if t.chars().count() == 1 { t.chars().next().unwrap() } else { return false };
        if ('1'..='7').contains(&ch) {
            self.shared.lock().unwrap().pending = ch.to_string();
            self.show();
            return true;
        }
        let strain = match ch {
            'c' => Some(CLUBS),
            'd' => Some(DIAMONDS),
            'h' => Some(HEARTS),
            's' => Some(SPADES),
            'n' => Some(NOTRUMP),
            _ => None,
        };
        if let (Some(st), Some(l)) = (strain, pending.chars().next()) {
            self.shared.lock().unwrap().pending.clear();
            self.human_call(game::level_bid(l.to_digit(10).unwrap() as i64, st));
            self.show();
            return true;
        }
        match ch {
            'p' => {
                self.human_call(game::pass());
                true
            }
            'x' => {
                let (can_x, can_xx) = {
                    let s = self.shared.lock().unwrap();
                    s.game.as_ref().map(|g| (game::call_is_legal(&g.board.auction, g.board.dealer, &game::double()), game::call_is_legal(&g.board.auction, g.board.dealer, &game::redouble()))).unwrap_or((false, false))
                };
                if can_x {
                    self.human_call(game::double());
                } else if can_xx {
                    self.human_call(game::redouble());
                }
                true
            }
            'r' => {
                self.human_call(game::redouble());
                true
            }
            _ => false,
        }
    }

    fn play_key(&self, t: &str, left: bool, right: bool, enter: bool, clear: bool) -> bool {
        let (legal_sorted, sel, pending) = {
            let s = self.shared.lock().unwrap();
            let Some(g) = s.game.as_ref() else { return false };
            let legal = g.legal_plays();
            (view::display_sorted(&legal), s.sel, s.pending.clone())
        };
        if clear && (!pending.is_empty() || sel.is_some()) {
            {
                let mut s = self.shared.lock().unwrap();
                s.pending.clear();
                s.sel = None;
            }
            self.show();
            return true;
        }
        if left || right {
            if legal_sorted.is_empty() {
                return true;
            }
            let pos = sel.and_then(|c| legal_sorted.iter().position(|x| x.code52() == c));
            let n = legal_sorted.len();
            let next = match (pos, right) {
                (None, true) => 0,
                (None, false) => n - 1,
                (Some(p), true) => (p + 1) % n,
                (Some(p), false) => (p + n - 1) % n,
            };
            self.shared.lock().unwrap().sel = Some(legal_sorted[next].code52());
            self.show();
            return true;
        }
        if enter {
            if let Some(c) = sel {
                self.human_card(c);
                return true;
            }
            return false;
        }
        let ch = if t.chars().count() == 1 { t.chars().next().unwrap() } else { return false };
        if pending.is_empty() {
            let suit = match ch {
                's' => Some(SPADES),
                'h' => Some(HEARTS),
                'd' => Some(DIAMONDS),
                'c' => Some(CLUBS),
                _ => None,
            };
            if let Some(s) = suit {
                if legal_sorted.iter().any(|c| c.suit == s) {
                    self.shared.lock().unwrap().pending = view::suit_symbol(s).to_string();
                    self.show();
                    return true;
                }
            }
            return false;
        }
        let suit = [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().find(|s| view::suit_symbol(*s) == pending);
        self.shared.lock().unwrap().pending.clear();
        let rank = match ch {
            'a' => Some('A'),
            'k' => Some('K'),
            'q' => Some('Q'),
            'j' => Some('J'),
            't' | '0' | '1' => Some('T'),
            '2'..='9' => Some(ch),
            _ => None,
        };
        if let (Some(s), Some(r)) = (suit, rank) {
            if let Some(c) = legal_sorted.iter().find(|c| c.suit == s && rank_to_char(c.rank) == r) {
                self.human_card(c.code52());
                return true;
            }
        }
        self.show();
        true
    }

    pub fn screen(&self, win: &MainWindow, typing: bool) -> Screen {
        let sz = win.window().size().to_logical(win.window().scale_factor());
        let p = |id: &str, x: f32, y: f32, w: f32, h: f32| Pane::new(id, x as i32, y as i32, w as i32, h as i32);
        let mut s = Screen::new(sz.width as i32, win.get_hh() as i32);
        let cs = win.get_cs();
        if self.shared.lock().unwrap().an.open {
            let mut a = analysis_ui::zoom_screen(s, &analysis_ui::geo(win));
            a.typing = typing;
            a.has_flip = true;
            return a;
        }
        if win.get_bidding() {
            s = s
                .pane(p("info", win.get_info_x(), win.get_info_y(), win.get_info_w(), win.get_info_h()))
                .pane(p("table", win.get_tab_x(), win.get_tab_y(), win.get_tab_w(), win.get_tab_h()))
                .pane(p("bidbox", win.get_bb_x(), win.get_bb_y(), win.get_bb_w(), win.get_bb_h()));
        } else {
            s = s.pane(p("table", win.get_felt_x(), win.get_felt_y(), win.get_felt_w(), win.get_felt_h()));
        }
        let sw = win.get_south_w() * cs;
        if sw > 0.0 {
            s = s.pane(p("south", win.get_south_px(), win.get_south_y(), sw, win.get_ch()));
        }
        let nw = win.get_north_w() * cs;
        if nw > 0.0 {
            s = s.pane(p("north", win.get_north_px(), win.get_north_y(), nw, win.get_ch()));
        }
        s.typing = typing;
        s.has_flip = self.shared.lock().unwrap().game.is_some();
        s
    }

    fn apply_zoom(&self, win: &MainWindow, e: Effect) {
        if !matches!(e, Effect::None) {
            win.set_an_belief_force(-1);
        }
        match e {
            Effect::Show(v) => {
                let r = v.source.rect;
                win.set_src_x(r.x as f32);
                win.set_src_y(r.y as f32);
                win.set_src_w(r.w as f32);
                win.set_src_h(r.h as f32);
                let scr = self.screen(win, false);
                let cap = {
                    let s = self.shared.lock().unwrap();
                    s.zoom.caption(&scr)
                };
                win.set_caption(cap.into());
                win.set_zoomed(true);
            }
            Effect::Restore => win.set_zoomed(false),
            Effect::Flip { follow } => {
                win.set_zoomed(false);
                self.an_flip(win, follow);
            }
            Effect::None => {}
        }
    }

    pub fn info(&self) -> (Option<Phase>, usize, bool) {
        let s = self.shared.lock().unwrap();
        match &s.game {
            None => (None, 0, s.note.thinking),
            Some(g) => (Some(g.phase), g.board.tricks.len(), s.note.thinking),
        }
    }
}

fn g_actor(g: &Game) -> Actor {
    g.actor()
}

fn show_palette(win: &MainWindow, p: &Palette) {
    win.set_palette_rows(palette_rows(p, |label, menu, key, enabled| PaletteRow { label, menu, key, enabled }));
    win.set_palette_selected(palette_selected(p));
}
