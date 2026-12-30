// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod aids;
pub mod table_aids;
mod common_keys;
pub mod help;
pub mod hotseat;
pub mod padnav;
pub mod padlayer;
pub mod guest;
pub mod analysis_ui;
pub mod analog;
pub mod analog_live;
pub mod colours;
pub mod hands;
pub mod hub;
pub mod hubapp;
pub mod keys;
pub mod match_ui;
pub mod room;
pub mod session;
pub mod shot;
pub mod handlog;

slint::include_modules!();

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use hands::{g, made_name, round0, start_name};
use iq_common::palette::{self, Command, MenuNode, Palette, PaletteEvent, PaletteKey};
use iq_common::zoom::{Effect, NumpadZoom, Pane, Screen};
use iq_ui::{KeyOptions, key_input, palette_rows, palette_selected};
use poker::bots::DEFAULT_BOT_LINEUP;
use poker::cards::Card;
use poker::game::{BLIND_LEVELS, HANDS_PER_BLIND_LEVEL};
use session::{Event, HERO, Session, Snap};
use slint::{Color, ComponentHandle, ModelRc, SharedString, VecModel};

const C_NEW_HAND: usize = 1;
const C_FOLD: usize = 2;
const C_CHECK: usize = 3;
const C_CALL: usize = 4;
const C_RAISE: usize = 5;
const C_NEW_GAME: usize = 6;
const C_EXIT: usize = 100;
const C_TEXT_LARGER: usize = 180;
const C_TEXT_SMALLER: usize = 181;
const C_TEXT_NORMAL: usize = 182;
const C_FULL_SCREEN: usize = 183;
const C_WINDOW_SIZE: usize = 184;
pub const POKER_MIN_LAYOUT: (f32, f32) = (1100.0, 600.0);
pub const POKER_FULL_LAYOUT: (f32, f32) = (1200.0, 850.0);

fn text_command(win: &MainWindow, a: &mut App, id: usize) -> bool {
    match id {
        C_TEXT_LARGER | C_TEXT_SMALLER => {
            a.text_zoom.step(if id == C_TEXT_LARGER { 1 } else { -1 }, win.window());
            if !a.text_zoom.note.is_empty() {
                a.message = a.text_zoom.note.clone();
            }
            true
        }
        C_TEXT_NORMAL => {
            a.text_zoom.reset(win.window());
            true
        }
        C_FULL_SCREEN => {
            a.win_mode.toggle(win.window());
            a.message = a.win_mode.note().into();
            true
        }
        C_WINDOW_SIZE => {
            a.win_mode.step_size(1, win.window());
            a.message = format!("Window size: {} (kept for the next start).", a.win_mode.size_text());
            true
        }
        _ => false,
    }
}
const C_RESET_BOTS: usize = 120;

pub const THINK_MS: u64 = 500;

#[derive(Clone, Debug)]
pub struct RaiseState {
    pub to_call: i64,
    pub min: i64,
    pub max: i64,
    pub pot: i64,
    pub bb: i64,
    pub prev: i64,
    pub value: i64,
    pub typed: String,
}

impl RaiseState {
    pub fn set(&mut self, v: i64) {
        self.value = v.clamp(self.min, self.max);
    }
}

pub struct App {
    sess: Session,
    pub snap: Snap,
    pub dealt_any: bool,
    pub in_hand: bool,
    pub at_showdown: bool,
    pub message: String,
    pub analog: Option<analog_live::AnalogPoker>,
    pub pot_override: Option<i64>,
    hand_log: Vec<String>,
    pub log: handlog::HandLog,
    positions: Vec<&'static str>,
    pub raise: Option<RaiseState>,
    pub raise_ring: bool,
    pub pad_box_open: bool,
    pub pad_box_serial: u32,
    pub confirm: Option<(char, i64, String)>,
    pub game_over: Option<String>,
    pub think_ms: u64,
    timer: slint::Timer,
    timer_armed: bool,
    btn_text: (String, String),
    zoom: NumpadZoom,
    pub text_zoom: iq_ui::textzoom::TextZoom,
    pub win_mode: iq_ui::winmode::WinMode,
    palette: Option<Palette>,
    pub board2: bool,
    pub spec_snaps: Vec<(usize, Vec<Card>, Vec<String>)>,
    pub spec_view: Option<usize>,
    spec_hand: i64,
    pub chat: Vec<String>,
    pub guest_tom: bool,
    pub summary_open: bool,
    pub stats_font: f32,
    pub history_seat: Option<usize>,
    pub prefs_open: bool,
    pub prefs_draft: (bool, bool, bool),
    pub prefs_bots: Vec<String>,
    pub settings: Option<poker::settings::Settings>,
    turn: Option<(usize, Instant)>,
    pub hub: Option<hub::Hub>,
    pub fb: Option<iq_common::files::FileBrowser>,
    fb_dirty: bool,
    recent_dirs: Vec<std::path::PathBuf>,
    pub files_dir: Option<std::path::PathBuf>,
    hub_timer: slint::Timer,
    hub_armed: bool,
    journal: poker::logic::DecisionJournal,
    saved_hands: Vec<serde_json::Value>,
    archive_floor: i64,
    pub lobby: Option<iq_sgwplay::lobby::LobbyModel>,
    lobby_browser: Option<iq_sgwplay::browser::Browser>,
    pub lan_beacon: bool,
    beacon: Option<iq_sgwplay::beacon::Beacon>,
    pub room: Option<iq_lobby::Room>,
    pub(crate) room_hand0: i64,
    pub(crate) room_sent: String,
    pub(crate) room_sent_to: usize,
    pub(crate) room_seats: Vec<usize>,
    pub guest: Option<guest::GuestSide>,
    net_timer: slint::Timer,
    pub llm: analysis_ui::State,
    pub match_pdf: match_ui::MatchPdf,
    pub auto_match_pdf: bool,
    pub prefs_auto_pdf: bool,
    pub prefs_table: usize,
    pub watch_gaps: aids::WatchGaps,
    pub pad_source: Box<dyn iq_sgwplay::pads::PadSource>,
    pub pad_list: Vec<iq_sgwplay::pads::PadInfo>,
    pub pad_last: bool,
    pub pad_queue: Vec<(String, bool)>,
    pub pad: Option<iq_pad::screen::Dispatcher>,
    pub pad_rings: Vec<iq_ui::pad::RingView>,
    pub spawn_children: bool,
    pub copies: Vec<std::process::Child>,
    pub started_copies: Vec<(i64, i64)>,
    pub child: Option<iq_sgwplay::local::ChildRole>,
    pub add_target: Option<(String, i64, String)>,
    pub added_devices: Vec<String>,
    pub added_envs: Vec<Vec<(String, String)>>,
    pub player_name: String,
    pub seat_colour: String,
    pub table_colours: std::collections::BTreeMap<usize, String>,
    pub aid_board: iq_common::aids::AidBoard,
    pub fullscreen_wanted: Option<i64>,
    pub pad_owners: iq_pad::seat::PadOwners,
    pub shared_screen: bool,
    pub local_seats: Vec<(usize, String, String)>,
    pub rebuy_asked: bool,
    pub awake: iq_common::awake::AwakeWhile,
    pub host_device: String,
    pub hot_router: iq_pad::seat::Router,
    pub privacy: iq_pad::privacy::HandPrivacy,
    pub lbrb: iq_ui::padnav::LbRb,
    pub card_open: bool,
    pub help: iq_help::Help,
    pub who_held: bool,
    pub who_until: Option<Instant>,
    pub hub_sel: usize,
    pub prefs_sel: usize,
}

static LEGACY_COLORS: AtomicBool = AtomicBool::new(false);

pub(crate) fn card_v(c: Option<Card>) -> CardV {
    match c {
        None => CardV { rank: "".into(), suit: "".into(), color: Color::from_rgb_u8(0, 0, 0), back: true },
        Some(c) => {
            let rank = poker::cards::RANKS[c.rank() as usize] as char;
            let rank = if rank == 'T' { "10".to_string() } else { rank.to_string() };
            iq_ui::cardtext::set_legacy(LEGACY_COLORS.load(Ordering::Relaxed));
            let suit = ["\u{2663}", "\u{2666}", "\u{2665}", "\u{2660}"][(c.suit() as usize).min(3)];
            let (r, g, b) = iq_ui::cardtext::face_rgb(c.suit() as usize);
            let color = Color::from_rgb_u8(r, g, b);
            CardV { rank: rank.into(), suit: suit.into(), color, back: false }
        }
    }
}

fn menu_off(id: usize, text: &str, key: &str) -> MenuNode {
    MenuNode { enabled: false, ..MenuNode::item(id, text, key) }
}

impl App {
    pub fn new(seed: u128) -> App {
        let (sess, snap) = Session::start(seed);
        App {
            sess,
            snap,
            dealt_any: false,
            in_hand: false,
            at_showdown: false,
            message: String::new(),
            analog: None,
            pot_override: None,
            hand_log: vec![],
            log: handlog::HandLog::new(),
            positions: vec![""; 6],
            raise: None,
            raise_ring: false,
            pad_box_open: false,
            pad_box_serial: 0,
            confirm: None,
            game_over: None,
            think_ms: THINK_MS,
            timer: slint::Timer::default(),
            timer_armed: false,
            btn_text: ("Call".into(), "Raise".into()),
            zoom: NumpadZoom::new(true),
            text_zoom: iq_ui::textzoom::TextZoom::load("poker", POKER_MIN_LAYOUT).with_full(POKER_FULL_LAYOUT),
            win_mode: iq_ui::winmode::WinMode::load("poker"),
            palette: None,
            board2: false,
            spec_snaps: vec![],
            spec_view: None,
            spec_hand: -1,
            chat: vec![],
            guest_tom: false,
            summary_open: false,
            stats_font: iq_ui::textzoom::load_view(SUMMARY_TEXT_VIEW, SUMMARY_TEXT_MIN, SUMMARY_TEXT_MAX).unwrap_or(1.0),
            history_seat: None,
            prefs_open: false,
            prefs_draft: (true, false, true),
            prefs_bots: vec![],
            settings: None,
            turn: None,
            hub: None,
            fb: None,
            fb_dirty: false,
            recent_dirs: Vec::new(),
            files_dir: None,
            hub_timer: slint::Timer::default(),
            hub_armed: false,
            journal: hubapp::new_journal(),
            saved_hands: vec![],
            archive_floor: 0,
            lobby: None,
            lobby_browser: None,
            lan_beacon: std::env::var_os("SGW_OFF").is_none(),
            beacon: None,
            room: None,
            room_hand0: 0,
            room_sent: String::new(),
            room_sent_to: 0,
            room_seats: vec![],
            guest: None,
            net_timer: slint::Timer::default(),
            llm: analysis_ui::State::default(),
            pad_source: Box::new(iq_sgwplay::pads::InjectedPads::new()),
            pad_list: vec![],
            pad_last: false,
            pad_queue: vec![],
            pad: Some(iq_pad::screen::Dispatcher::new_pointing(0, true, iq_ui::pad::rgb(iq_sgwplay::lobby::SEAT_COLOURS[0]), "You", iq_pad::buttons::DEFAULT)),
            pad_rings: vec![],
            spawn_children: false,
            copies: vec![],
            started_copies: vec![],
            child: None,
            add_target: None,
            added_devices: vec![],
            added_envs: vec![],
            player_name: String::new(),
            seat_colour: String::new(),
            table_colours: Default::default(),
            aid_board: Default::default(),
            fullscreen_wanted: None,
            pad_owners: Default::default(),
            shared_screen: std::env::var("POKER_SHARED_SCREEN").is_ok_and(|v| v == "1"),
            local_seats: vec![],
            rebuy_asked: false,
            awake: Default::default(),
            host_device: String::new(),
            hot_router: iq_pad::seat::Router::default(),
            privacy: iq_pad::privacy::HandPrivacy::new(iq_pad::privacy::Screens::OwnMonitor),
            lbrb: (None, None),
            card_open: false,
            help: help::new_help(),
            who_held: false,
            who_until: None,
            hub_sel: 0,
            prefs_sel: 0,
            match_pdf: Default::default(),
            auto_match_pdf: true,
            prefs_auto_pdf: true,
            prefs_table: 6,
            watch_gaps: Default::default(),
        }
    }

    pub fn attach_settings(&mut self, mut s: poker::settings::Settings) {
        self.apply_settings(&s.data);
        let n = self.snap.players.len();
        let prefs = s.data.load_bot_preferences(n);
        if prefs.iter().any(|p| p != "default") {
            let ev = self.sess.set_bot_preferences(prefs);
            self.apply(ev);
        }
        self.settings = Some(s);
    }

    pub fn prefs_table_on(&self) -> bool {
        !self.is_guest() && !self.sess_server_running()
    }

    fn apply_settings(&mut self, d: &poker::settings::PokerSettings) {
        LEGACY_COLORS.store(d.legacy_colors, Ordering::Relaxed);
        iq_ui::cardtext::set_legacy(d.legacy_colors);
        self.shared_screen |= d.shared_screen;
        self.auto_match_pdf = d.auto_match_pdf;
        self.sess.set_visible_only_quiet(d.use_visible_cards_only);
        if d.table_seats != 6 {
            self.set_table_seats(d.table_seats as usize);
        }
    }

    pub fn window(&self) -> &poker::window::Window {
        self.sess.window()
    }
    pub fn god_on(&self) -> bool {
        let w = self.sess.window();
        if w.fixes.god_all && self.shared_active() && !self.is_guest() {
            return w.seat_god_on(self.me());
        }
        w.god_mode
    }
    pub fn god_own_only(&self) -> bool {
        if self.is_guest() {
            return self.sess.window().fixes.god_all;
        }
        self.sess.host().god_own_only()
    }
    pub fn god_seat_on(&self, slot: usize) -> bool {
        let w = self.sess.window();
        if !w.fixes.god_all {
            return false;
        }
        match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => {
                let seat = (g.my_seat().unwrap_or(0) + slot) % 6;
                g.t.view.god_seats.contains(&seat)
            }
            None => w.seat_god_on(slot),
        }
    }
    pub fn god_panel(&self) -> Option<Vec<poker::window::PanelRow>> {
        if !self.god_own_only() || !self.god_on() {
            return None;
        }
        let (figs, names): (poker::window::GodFigures, Vec<(String, bool)>) = if self.is_guest() {
            let g = self.guest.as_ref()?;
            let f = g.t.view.god_figs.clone()?;
            (f, self.snap.players.iter().map(|p| (p.name.clone(), p.active)).collect())
        } else {
            let me = self.me();
            if !self.privacy.shows(me as i64) {
                return None;
            }
            let f = self.sess.host().god_figures_of(me)?.clone();
            (f, self.sess.window().g.players.iter().map(|p| (p.name.clone(), p.active)).collect())
        };
        let mine = if self.is_guest() { 0 } else { figs.seat };
        Some(
            names
                .into_iter()
                .enumerate()
                .map(|(i, (name, active))| {
                    if i == mine {
                        poker::window::PanelRow { name, true_eq: figs.true_eq, perceived_eq: None, pot_odds: figs.pot_odds, active: figs.active, hero: true, tells: String::new(), thinks: figs.thinks, price: figs.price.clone() }
                    } else {
                        poker::window::PanelRow { name, true_eq: None, perceived_eq: None, pot_odds: 0.0, active, hero: false, tells: String::new(), thinks: None, price: String::new() }
                    }
                })
                .collect(),
        )
    }
    pub fn fixes_mut(&mut self) -> &mut poker::window::Fixes {
        &mut self.sess.window_mut().fixes
    }
    pub fn god_figures_of(&self, seat: usize) -> Option<poker::window::GodFigures> {
        self.sess.host().god_figures_of(seat).cloned()
    }
    pub fn panel_rows(&self) -> Option<Vec<poker::window::PanelRow>> {
        if self.spectating() && self.aids_ruled_off() {
            return None;
        }
        if self.is_guest() && (self.spectating() || self.god_on()) && self.guest.as_ref().is_some_and(|g| g.panel.is_some()) {
            let rows = self.guest.as_ref().and_then(|g| g.panel.clone())?;
            let n = self.table_n().min(rows.len());
            return Some((0..n).filter_map(|p| rows.get(self.slot_at_place(p)).cloned()).collect());
        }
        if let Some(r) = self.god_panel() {
            return Some(r);
        }
        let w = self.sess.window();
        let mut rows = w.stats_rows.clone().filter(|_| w.show_stats)?;
        if self.god_own_only() && !self.spectating() {
            for r in rows.iter_mut().filter(|r| !r.hero) {
                r.true_eq = None;
                r.perceived_eq = None;
                r.thinks = None;
            }
        }
        Some(rows)
    }
    pub fn tells_on(&self) -> bool {
        self.sess.window().show_stats
    }
    pub fn peek_ok(&self, i: usize) -> bool {
        if self.is_guest() || !self.aid_table() || !self.sess.window().fixes.guest_view {
            return self.is_guest() || !self.aids_ruled_off() || !self.spectating();
        }
        if self.aids_ruled_off() {
            return i == HERO;
        }
        self.sess.host().entitled(HERO, i)
    }
    pub fn tom_on(&self) -> bool {
        if self.is_guest() {
            return self.guest_tom;
        }
        self.sess.window().tom_visible
    }
    pub fn spectating(&self) -> bool {
        if !self.privacy.shows_extra() {
            return false;
        }
        match &self.guest {
            Some(g) => g.spectating(),
            None => self.sess.window().spectating,
        }
    }
    pub fn is_guest(&self) -> bool {
        self.guest.as_ref().is_some_and(|g| g.my_seat().is_some())
    }
    pub fn god_enabled(&self) -> bool {
        if self.aids_ruled_off() && !self.god_on() {
            return false;
        }
        if self.sess.window().fixes.god_all && self.shared_active() && !self.is_guest() {
            return self.privacy.shows(self.me() as i64) && !self.tom_on();
        }
        self.privacy.shows_extra() && !self.tom_on() && !self.spectating()
    }
    pub fn tells_enabled(&self) -> bool {
        if self.aids_ruled_off() && !self.tells_on() {
            return false;
        }
        self.privacy.shows_extra() && !self.tom_on() && !self.spectating()
    }
    pub fn tom_enabled(&self) -> bool {
        if self.is_guest() {
            return true;
        }
        self.privacy.shows_extra() && !self.god_on() && !self.tells_on()
    }
    pub fn toggle_god(&mut self) {
        if self.god_enabled() {
            let on = !self.god_on();
            let me = self.me();
            if self.sess.window().fixes.god_all && self.shared_active() && !self.is_guest() && me != HERO {
                self.sess.set_seat_god(me, on);
                return;
            }
            self.sess.toggle_god(on);
            if !on && self.is_guest() {
                self.guest_drop_god_cards();
            }
            self.guest_send_features();
        }
    }
    pub fn toggle_tells(&mut self) {
        if self.tells_enabled() {
            let on = !self.tells_on();
            self.sess.toggle_tells(on);
            self.guest_send_features();
        }
    }
    pub(crate) fn guest_drop_god_cards(&mut self) {
        let watching = self.spectating();
        if let Some(g) = self.guest.as_mut() {
            g.t.view.god_figs = None;
            if !watching && g.t.view.in_hand {
                let my = g.my_seat();
                let shown = g.t.view.shown.clone();
                for (i, s) in g.t.view.seats.iter_mut().enumerate() {
                    if Some(i) != my && !shown.contains(&i) {
                        s.hand.clear();
                    }
                }
                g.t.all_hole.clear();
                g.panel = None;
                g.panel_key.clear();
            }
        }
        self.guest_refresh();
    }

    fn guest_send_features(&mut self) {
        let features = serde_json::json!({"god_mode": self.god_on(), "tells": self.tells_on(), "theory_of_mind": self.guest_tom});
        if let Some(g) = self.guest.as_mut().filter(|g| g.my_seat().is_some()) {
            g.client.send_feature_toggle(features);
        }
    }
    pub fn toggle_tom(&mut self) {
        if self.is_guest() {
            if self.tom_enabled() {
                self.guest_tom = !self.guest_tom;
                self.guest_send_features();
                self.guest_refresh();
            }
            return;
        }
        if self.tom_enabled() {
            let on = !self.tom_on();
            self.sess.toggle_tom(on);
        }
    }
    pub fn show_screen(&mut self, k: usize) {
        if k == 0 {
            if self.tom_on() {
                self.toggle_tom();
            }
            return;
        }
        if !self.tom_on() {
            self.toggle_tom();
        }
        if self.tom_on() {
            self.board2 = k == 2;
        }
    }
    pub fn close_view(&mut self) -> bool {
        if self.guest.is_some() || !self.sess.window().spectating {
            return false;
        }
        self.sess.window_mut().exit_spectator_mode();
        self.spec_snaps.clear();
        self.spec_view = None;
        true
    }
    fn seat_of_pane(pane: i32) -> Option<usize> {
        [9, 6, 1, 4, 7].iter().position(|p| *p == pane).map(|i| i + 1)
    }
    pub fn open_history_pane(&mut self, pane: i32) {
        if !self.is_guest() && self.tom_on() {
            self.history_seat = Self::seat_of_pane(pane).filter(|s| *s < self.sess.window().g.players.len());
        }
    }
    pub fn open_history_zoomed(&mut self) {
        let d = self.zoom.current().map(|v| v.digit as i32);
        if let Some(d) = d {
            self.open_history_pane(d);
        }
    }
    pub fn pick_mode(&mut self, k: i32) {
        let m = ["loose", "neutral", "tight"].get(k as usize).copied().unwrap_or("neutral");
        if let Some(g) = self.guest.as_mut().filter(|g| g.my_seat().is_some()) {
            g.mirror.tom.range_mode = m.into();
            let tom = self.guest_tom;
            g.update_mirror(tom);
            return;
        }
        self.sess.set_range_mode(m);
    }
    pub fn cycle_mode(&mut self) {
        let cur = match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => g.mirror.tom.range_mode.clone(),
            None => self.sess.window().tom.range_mode.clone(),
        };
        let order = ["loose", "neutral", "tight"];
        let i = order.iter().position(|m| *m == cur).unwrap_or(1);
        if self.is_guest() {
            self.pick_mode(((i + 1) % 3) as i32);
            return;
        }
        self.sess.set_range_mode(order[(i + 1) % 3]);
    }
    pub fn summary_available(&self) -> bool {
        if self.shared_active() {
            return false;
        }
        match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => g.t.view.summary.is_some() || !g.t.view.analyses.is_empty() || !g.t.view.interpretation.is_empty(),
            None => !self.sess.window().street_stats.is_empty(),
        }
    }
    pub fn open_prefs(&mut self) {
        let (vis, legacy, random) = match &self.settings {
            Some(s) => (s.data.use_visible_cards_only, s.data.legacy_colors, s.data.randomize_bots_enabled),
            None => (self.sess.window().tom.use_visible_cards_only, LEGACY_COLORS.load(Ordering::Relaxed), true),
        };
        self.prefs_draft = (vis, legacy, random);
        self.prefs_auto_pdf = self.auto_match_pdf;
        self.prefs_table = self.table_n();
        self.prefs_bots = self.sess.bot_preferences();
        self.prefs_sel = 0;
        self.prefs_open = true;
    }

    pub fn bot_options(&self) -> Vec<(&'static str, &'static str, bool)> {
        poker::settings::bot_type_options(self.sess.window().engine_bots)
    }

    pub fn prefs_seats(&self) -> Vec<(String, usize)> {
        let opts = self.bot_options();
        (1..self.snap.players.len())
            .map(|seat| {
                let id = self.prefs_bots.get(seat).map(String::as_str).unwrap_or("default");
                (format!("{}:", self.snap.players[seat].name), opts.iter().position(|o| o.1 == id).unwrap_or(0))
            })
            .collect()
    }

    pub fn prefs_pick(&mut self, row: usize, idx: usize) {
        let opts = self.bot_options();
        let seat = row + 1;
        if let (Some(o), true) = (opts.get(idx), seat < self.prefs_bots.len()) {
            self.prefs_bots[seat] = o.1.to_string();
        }
    }
    pub fn prefs_save(&mut self) {
        let (vis, legacy, random) = self.prefs_draft;
        LEGACY_COLORS.store(legacy, Ordering::Relaxed);
        iq_ui::cardtext::set_legacy(legacy);
        self.sess.set_visible_only(vis);
        if let Some(s) = self.settings.as_mut() {
            s.data.use_visible_cards_only = vis;
            s.data.legacy_colors = legacy;
            s.data.randomize_bots_enabled = random;
            s.data.auto_match_pdf = self.prefs_auto_pdf;
        }
        self.auto_match_pdf = self.prefs_auto_pdf;
        self.sess.window_mut().randomize_bots_enabled = random;
        if self.prefs_table_on() {
            let n = self.prefs_table.clamp(2, 6);
            if let Some(s) = self.settings.as_mut() {
                s.data.table_seats = n as u32;
            }
            self.set_table_seats(n);
        }
        let prefs = self.prefs_bots.clone();
        if let Some(s) = self.settings.as_mut() {
            let map: std::collections::BTreeMap<u32, String> = prefs.iter().enumerate().skip(1).map(|(i, p)| (i as u32, p.clone())).collect();
            s.data.save_bot_preferences(&map);
            let _ = s.save();
        }
        if !prefs.is_empty() && !self.is_guest() {
            let ev = self.sess.set_bot_preferences(prefs);
            self.apply(ev);
        }
        self.prefs_open = false;
    }

    fn start_clock(&mut self) {
        match (self.snap.to_act, self.in_hand) {
            (Some(s), true) => {
                if self.turn.map(|t| t.0) != Some(s) {
                    self.turn = Some((s, Instant::now()));
                }
            }
            _ => {}
        }
    }
    fn stop_clock(&mut self) {
        if let Some((s, t0)) = self.turn.take() {
            self.sess.record_decision(s, t0.elapsed().as_secs_f64());
        }
    }

    fn apply(&mut self, ev: Event) {
        self.apply_inner(ev);
        self.privacy_follow();
    }
    fn apply_inner(&mut self, ev: Event) {
        match ev {
            Event::Turn(s) => {
                self.snap = s;
                self.in_hand = true;
            }
            Event::Table(s) => {
                self.snap = s;
                self.in_hand = false;
            }
            Event::HandOver(s) => {
                self.in_hand = false;
                if !s.dealt {
                    self.snap = s;
                    self.game_over_check();
                    return;
                }
                self.snap = s;
                self.finish_hand();
            }
        }
        if self.dealt_any {
            self.hand_log = log_entries(&self.snap.log);
        }
        self.start_clock();
    }

    fn game_over_check(&mut self) {
        self.game_over_check_after_hand();
    }

    fn finish_hand(&mut self) {
        let s = &self.snap;
        let active: Vec<usize> = (0..s.players.len()).filter(|&i| s.players[i].active).collect();
        self.at_showdown = active.len() > 1;
        if active.len() == 1 {
            if let Some(l) = s.log.iter().rev().find(|l| l.contains(" wins $") && l.ends_with('!')) {
                self.message = l.clone();
                if let Some(n) = l.rsplit('$').next().and_then(|t| t.trim_end_matches('!').parse::<i64>().ok()) {
                    self.pot_override = Some(n);
                }
            }
        } else if let Some(l) = s.log.iter().rev().find(|l| l.starts_with("WINNER: ")) {
            let body = l.trim_start_matches("WINNER: ").trim_end_matches('!');
            let pots: Vec<String> = s
                .log
                .iter()
                .filter(|l| l.starts_with("  ") && l.contains(": $") && l.contains(" -> "))
                .map(|l| {
                    let t = l.trim().replace(" (uncontested)", "");
                    let (label, rest) = t.split_once(": ").unwrap_or((&t, ""));
                    let (amt, names) = rest.split_once(" -> ").unwrap_or((rest, ""));
                    format!("{label} {amt}->{}", names.split(", ").collect::<Vec<_>>().join("/"))
                })
                .collect();
            let tag = if pots.len() > 1 { format!(" | {}", pots.join(", ")) } else { String::new() };
            self.message = format!("Winner: {body}{tag}");
            let won = poker::window::contested_pot(&self.sess.window().last_pot_breakdown);
            if self.guest.is_none() && won > 0 {
                self.pot_override = Some(won);
            }
        }
        self.record_match_hand();
        self.aids_off_after_hand();
        self.game_over_check_after_hand();
    }

    fn game_over_check_after_hand(&mut self) {
        if self.aid_table() && self.sess.window().fixes.guest_view {
            return;
        }
        let s = &self.snap;
        if s.players[HERO].stack <= 0 {
            self.game_over = Some("You are out of chips. Would you like to play another game?".into());
        } else if s.players.iter().filter(|q| q.stack > 0).count() == 1 {
            self.game_over = Some(format!(
                "{} wins the game with ${}! Would you like to play another game?",
                s.players[HERO].name, s.players[HERO].stack
            ));
        }
    }

    pub fn hero_turn(&self) -> bool {
        if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            return self.in_hand && g.my_turn() && self.confirm.is_none();
        }
        let me = self.me();
        self.in_hand && self.snap.to_act == Some(me) && self.confirm.is_none() && self.privacy.shows(me as i64)
    }
    pub fn bot_turn(&self) -> bool {
        self.guest.is_none() && self.in_hand && !self.sess.awaiting_guest() && (self.snap.runout || matches!(self.snap.to_act, Some(s) if !self.is_local_human(s)))
    }
    pub fn vote_banner(&self) -> String {
        if self.in_hand {
            return String::new();
        }
        let (ready, waiting, me_ready, me) = match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => {
                let me = g.my_seat().and_then(|s| g.t.view.seats.get(s)).map(|p| p.name.clone()).unwrap_or_default();
                let mine = g.voted || g.t.ready.contains(&me);
                (g.t.ready.clone(), g.t.waiting.clone(), mine, me)
            }
            None => match self.sess.vote_lists() {
                Some((r, w, h)) => (r, w, h, self.sess.server().host_name.clone()),
                None => return String::new(),
            },
        };
        if ready.is_empty() || waiting.is_empty() {
            return String::new();
        }
        let others: Vec<String> = waiting.iter().filter(|n| **n != me).cloned().collect();
        if me_ready {
            format!("You are ready for the next hand. Waiting for {} to press New Hand.", names_list(&others))
        } else if waiting.contains(&me) {
            let verb = if ready.len() == 1 { "is" } else { "are" };
            let also = if others.is_empty() { String::new() } else { format!(" (and for {})", names_list(&others)) };
            format!("{} {verb} ready for the next hand and waiting for you{also}: press New Hand (N).", names_list(&ready))
        } else {
            format!("Ready for the next hand: {}. Waiting for {}.", names_list(&ready), names_list(&waiting))
        }
    }

    pub fn new_hand_enabled(&self) -> bool {
        if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            return !self.in_hand && !g.voted;
        }
        !self.in_hand && self.game_over.is_none()
    }
    fn to_call(&self) -> i64 {
        self.snap.to_call(self.me())
    }
    pub fn can_fold(&self) -> bool {
        self.hero_turn() && self.to_call() > 0
    }
    pub fn can_check(&self) -> bool {
        self.hero_turn() && self.to_call() <= 0
    }
    pub fn can_call(&self) -> bool {
        self.hero_turn() && self.to_call() > 0
    }
    pub fn can_raise(&self) -> bool {
        let me = self.me();
        let others = self.snap.players.iter().enumerate().any(|(i, p)| i != me && p.active && p.stack > 0);
        self.hero_turn() && self.snap.players[me].stack > self.to_call() && others
    }
    pub fn stacks(&self) -> Vec<i64> {
        self.snap.players.iter().map(|p| p.stack).collect()
    }

    pub fn new_hand(&mut self) {
        if self.room.is_some() {
            self.room_start();
            return;
        }
        if !self.new_hand_enabled() {
            return;
        }
        self.record_match_hand();
        if self.is_guest() {
            if let Some(g) = self.guest.as_mut() {
                g.client.send_new_hand_vote();
                g.voted = true;
            }
            return;
        }
        if self.sess.server().is_running() {
            match self.sess.vote() {
                Some(ev) => {
                    self.begin_hand_bookkeeping();
                    self.apply(ev);
                    self.positions = if self.snap.dealt { positions(&self.snap) } else { self.positions.clone() };
                }
                None => {}
            }
            return;
        }
        let hms = poker::savegame::local_iso_now()[11..].to_string();
        poker::savegame::archive_finished_hand(self.sess.window(), &mut self.saved_hands, self.archive_floor, &hms);
        self.attach_analyses();
        self.dealt_any = true;
        self.message.clear();
        self.pot_override = None;
        self.at_showdown = false;
        let ev = self.sess.deal();
        self.apply(ev);
        if self.snap.dealt {
            self.positions = positions(&self.snap);
        } else {
            self.dealt_any = self.snap.hand_number > 0;
        }
    }

    pub(crate) fn begin_hand_bookkeeping(&mut self) {
        self.dealt_any = true;
        self.message.clear();
        self.pot_override = None;
        self.at_showdown = false;
    }

    pub fn new_game(&mut self) {
        if self.in_hand || self.guest.is_some() {
            return;
        }
        let saved = self.new_match();
        let ev = self.sess.new_game();
        self.dealt_any = false;
        self.message = match saved {
            Some(m) => format!("Game reset! Click 'New Hand' to start. {m}"),
            None => "Game reset! Click 'New Hand' to start.".into(),
        };
        self.pot_override = None;
        self.at_showdown = false;
        self.game_over = None;
        self.hand_log = vec!["Game reset! Click 'New Hand' to start.".into()];
        self.apply(ev);
        self.positions = vec![""; 6];
    }

    pub fn reset_bots(&mut self) {
        if self.in_hand {
            return;
        }
        let ev = self.sess.reset_bots();
        self.apply(ev);
    }

    pub fn bot_go(&mut self) {
        if self.bot_turn() {
            self.stop_clock();
            let ev = self.sess.go();
            self.apply(ev);
        }
    }

    pub fn fold(&mut self) {
        if self.can_fold() {
            self.commit('f', 0);
        }
    }
    pub fn check(&mut self) {
        if self.can_check() {
            self.commit('c', 0);
        }
    }
    pub fn call(&mut self) {
        if self.can_call() {
            self.human_action('c', 0);
        }
    }
    pub fn primary(&mut self) {
        if self.can_check() {
            self.check();
        } else {
            self.call();
        }
    }

    pub fn human_action(&mut self, action: char, amount: i64) {
        if !self.hero_turn() {
            return;
        }
        if action == 'c' || action == 'r' {
            let hero = &self.snap.players[self.me()];
            let extra = if action == 'r' { (amount - hero.bet_in_round).max(0) } else { (self.snap.current_bet - hero.bet_in_round).max(0) };
            if hero.stack > 0 && extra as f64 > hero.stack as f64 * 0.5 {
                let pct = round0(100.0 * extra as f64 / hero.stack.max(1) as f64);
                let label = if action == 'r' { "raise" } else { "call" };
                self.confirm = Some((action, amount, format!("This {label} commits ${} \u{2014} {pct}% of your stack. Are you sure you want to continue?", group(extra))));
                return;
            }
        }
        self.commit(action, amount);
    }

    fn commit(&mut self, action: char, amount: i64) {
        self.raise = None;
        self.confirm = None;
        self.stop_clock();
        if self.is_guest() {
            let to_call = self.snap.to_call(HERO);
            let word = poker::net::guest::wire_action(action, self.snap.current_bet, to_call, &poker::window::Fixes::default());
            if let Some(g) = self.guest.as_mut() {
                g.client.send_action(word, serde_json::json!(amount));
                g.t.request = None;
                g.t.view.active_seat = None;
            }
            self.guest_refresh();
            return;
        }
        let me = self.me();
        let to_call = self.snap.to_call(me);
        self.privacy.acted(me as i64);
        let ev = if me == HERO { self.sess.act(action, amount) } else { self.sess.act_local(action, amount, to_call) };
        self.apply(ev);
    }

    pub fn confirm_ok(&mut self) {
        if let Some((a, amt, _)) = self.confirm.take() {
            self.commit(a, amt);
        }
    }

    pub fn raise_open(&mut self) {
        if !self.can_raise() {
            return;
        }
        let s = &self.snap;
        let me = self.me();
        let to_call = s.to_call(me);
        let min = s.min_raise_above();
        let max = s.players[me].stack - to_call;
        if max < 1 || max <= min {
            let all = s.players[me].stack;
            self.human_action('r', all);
            return;
        }
        self.raise = Some(RaiseState { to_call, min, max, pot: s.pot, bb: s.bb(), prev: s.last_raise_size, value: min, typed: String::new() });
    }

    pub fn raise_ok(&mut self) {
        if let Some(mut r) = self.raise.take() {
            if let Ok(t) = r.typed.parse::<i64>() {
                r.set(t);
            }
            self.human_action('r', r.to_call + r.value);
        }
    }

    pub fn play_script(&mut self, actions: &mut VecDeque<String>) {
        loop {
            match self.snap.to_act {
                _ if !self.in_hand => return,
                None if self.snap.runout => {
                    let ev = self.sess.go();
                    self.apply(ev);
                }
                Some(sn) if sn != HERO && self.is_local_human(sn) => return,
                Some(HERO) => {
                    let Some(a) = actions.pop_front() else { return };
                    let to_call = self.to_call();
                    let (c, amt) = match a.chars().next() {
                        Some('r') => ('r', to_call + a[1..].parse::<i64>().unwrap_or(0)),
                        Some(c) => (c, 0),
                        None => return,
                    };
                    self.commit(c, amt);
                }
                Some(_) => {
                    let ev = self.sess.go();
                    self.apply(ev);
                }
                None => return,
            }
        }
    }

    pub fn slot_at_place(&self, place: usize) -> usize {
        match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => g.slot(place),
            None => place,
        }
    }

    pub fn table_n(&self) -> usize {
        match self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
            Some(g) => g.t.view.n_seats.clamp(2, 6),
            None => self.sess.table_seats().clamp(2, 6),
        }
    }

    pub fn set_table_seats(&mut self, n: usize) {
        let n = n.clamp(2, 6);
        if self.is_guest() || self.sess_server_running() {
            return;
        }
        let was = self.sess.table_seats();
        let now = self.sess.set_table_seats(n);
        if now {
            self.snap = self.sess_snap();
            self.positions = vec![""; 6];
        } else if was != n {
            self.message = format!("A table of {n} seats from the next new game (File > New Game).");
        }
    }

    pub fn seat_view(&self, i: usize) -> Seat {
        let s = &self.snap;
        let p = &s.players[i];
        let bb = s.bb().max(1) as f64;
        let max_stack = s.players.iter().map(|q| q.stack).max().unwrap_or(1).max(1) as f64;
        let hero = i == self.me();
        let dealt = p.hand.len() >= 2;
        let reveal = (self.god_on() && (self.is_guest() || !self.god_own_only())) || self.spectating();
        let reveal = reveal && self.peek_ok(i);
        let show = dealt && ((hero && self.privacy.shows(i as i64)) || reveal || (self.at_showdown && p.active));
        let visible = !(p.stack <= 0 && !p.active && !hero);
        let (c0, c1) = if show { (card_v(Some(p.hand[0])), card_v(Some(p.hand[1]))) } else { (card_v(None), card_v(None)) };
        let person = !hero && (p.style == "network_human" || p.style == "human");
        let open_seat = !hero && p.name == poker::window::OPEN_SEAT;
        let dealt_in = dealt || self.guest.as_ref().filter(|g| g.my_seat().is_some()).is_some_and(|g| g.acted_this_hand(i));
        let (best, best_dim) = if show {
            (if s.board.is_empty() { start_name(&p.hand) } else { made_name(&p.hand, &s.board) }, false)
        } else if open_seat {
            ("waiting for a player to join".to_string(), false)
        } else if person {
            (if !p.active && !dealt_in { "joined: plays from the next deal" } else { "player" }.to_string(), false)
        } else if !hero {
            ("thinking level 1".to_string(), true)
        } else {
            (String::new(), false)
        };
        let pc = colours::slint_colour(&self.slot_colour(i));
        Seat {
            visible,
            name: p.name.as_str().into(),
            stack: format!("${}  \u{b7}  {} BB", p.stack, round0(p.stack as f64 / bb)).into(),
            frac: (p.stack.max(0) as f64 / max_stack) as f32,
            hero,
            bet: if p.bet_in_round > 0 { format!("Bet ${}  \u{b7}  {} BB", p.bet_in_round, g(p.bet_in_round as f64 / bb)) } else { String::new() }.into(),
            c0,
            c1,
            folded: !p.active && !(person && !dealt_in),
            turn: self.in_hand && s.to_act == Some(i),
            pos: self.positions.get(i).copied().unwrap_or("").into(),
            best: best.into(),
            best_dim,
            dots: if best_dim { "\u{25cf}\u{25cb}\u{25cb}" } else { "" }.into(),
            has_pc: pc.0,
            pc: pc.1,
        }
    }

    fn pot_text(&self) -> String {
        let s = &self.snap;
        let pot = self.pot_override.unwrap_or(s.pot);
        let bb = s.bb().max(1) as f64;
        if pot != 0 { format!("Pot: ${pot}  \u{b7}  {} BB", g(pot as f64 / bb)) } else { format!("Pot: ${pot}") }
    }

    fn blinds_text(&self) -> String {
        let s = &self.snap;
        if s.hand_number == 0 {
            return "Blinds: $1/$2".into();
        }
        let (sb, bb) = BLIND_LEVELS[s.blind_level];
        let mut left = HANDS_PER_BLIND_LEVEL - (s.hand_number % HANDS_PER_BLIND_LEVEL);
        if left == HANDS_PER_BLIND_LEVEL {
            left = 0;
        }
        if s.blind_level >= BLIND_LEVELS.len() - 1 || left <= 0 {
            return format!("Blinds ${sb}/${bb}");
        }
        let (nsb, nbb) = BLIND_LEVELS[s.blind_level + 1];
        let done = HANDS_PER_BLIND_LEVEL - left;
        format!("Blinds ${sb}/${bb}  {}{}  \u{2192} ${nsb}/${nbb}", "\u{25b0}".repeat(done as usize), "\u{25b1}".repeat(left as usize))
    }

    fn board_view(&self) -> Vec<CardV> {
        match self.spec_shown() {
            Some((_, board, _)) => board.iter().map(|&c| card_v(Some(c))).collect(),
            None => self.snap.board.iter().map(|&c| card_v(Some(c))).collect(),
        }
    }

    pub fn spec_record(&mut self) {
        if !self.spectating() || !self.snap.dealt {
            self.spec_snaps.clear();
            self.spec_view = None;
            return;
        }
        if self.spec_hand != self.snap.hand_number {
            self.spec_hand = self.snap.hand_number;
            self.spec_snaps.clear();
            self.spec_view = None;
        }
        let entry = (self.snap.street_idx, self.snap.board.clone(), log_entries(&self.snap.log));
        if let Some(i) = self.spec_snaps.iter().position(|s| s.0 == entry.0) {
            self.spec_snaps[i] = entry;
        } else {
            let n = self.spec_snaps.len();
            let on_latest = self.spec_view.is_none_or(|v| v + 1 >= n);
            self.spec_snaps.push(entry);
            if on_latest {
                self.spec_view = None;
            }
        }
    }

    fn spec_cur(&self) -> usize {
        self.spec_view.unwrap_or(self.spec_snaps.len().saturating_sub(1))
    }
    pub fn spec_prev_en(&self) -> bool {
        self.spectating() && !self.spec_snaps.is_empty() && self.spec_cur() > 0
    }
    pub fn spec_next_en(&self) -> bool {
        self.spectating() && !self.spec_snaps.is_empty() && self.spec_cur() + 1 < self.spec_snaps.len()
    }
    pub fn spec_prev(&mut self) {
        if self.spec_prev_en() {
            self.spec_view = Some(self.spec_cur() - 1);
        }
    }
    pub fn spec_next(&mut self) {
        if self.spec_next_en() {
            let n = self.spec_cur() + 1;
            self.spec_view = if n + 1 >= self.spec_snaps.len() { None } else { Some(n) };
        }
    }
    pub fn spec_shown(&self) -> Option<&(usize, Vec<Card>, Vec<String>)> {
        if !self.spectating() {
            return None;
        }
        self.spec_view.and_then(|i| self.spec_snaps.get(i))
    }

    pub fn log_source(&self) -> ((i64, i64), Vec<String>) {
        let n = self.snap.hand_number;
        if let Some((_, _, log)) = self.spec_shown() {
            ((n, self.spec_view.map_or(-1, |i| i as i64)), log.clone())
        } else if self.dealt_any || !self.hand_log.is_empty() {
            ((n, -1), self.hand_log.clone())
        } else {
            ((n, -2), vec!["Click 'New Hand' to start playing!".into()])
        }
    }

    fn menu_bar(&self) -> Vec<MenuNode> {
        let off = menu_off;
        vec![
            MenuNode::menu(
                "&File",
                vec![
                    MenuNode { enabled: self.new_hand_enabled() || self.game_over.is_some() || !self.in_hand, ..MenuNode::item(C_NEW_GAME, "&New Game", "") },
                    MenuNode::item(101, "&Save Game\u{2026}", "Ctrl+S"),
                    MenuNode::item(102, "&Load Game\u{2026}", "Ctrl+O"),
                    MenuNode::item(103, "&Buy More Chips\u{2026}", ""),
                    MenuNode { enabled: !self.net_note_active(), ..MenuNode::item(104, "Real cards with the t&able camera\u{2026}", "") },
                    MenuNode::sep(),
                    MenuNode::item(105, "Save match &PDF", "Ctrl+E"),
                    MenuNode { enabled: self.match_pdf.dir.is_some(), ..MenuNode::item(106, "Open match PDF &folder", "") },
                    MenuNode::sep(),
                    MenuNode::item(C_EXIT, "E&xit", "Ctrl+Q"),
                ],
            ),
            MenuNode::menu(
                "&Network",
                vec![
                    MenuNode { enabled: !self.net_note_active(), ..MenuNode::item(110, "&Host a game...", "") },
                    MenuNode { enabled: !self.net_note_active(), ..MenuNode::item(111, "&Join a game...", "") },
                    MenuNode { enabled: self.net_note_active(), ..MenuNode::item(112, "Network &Status...", "") },
                    MenuNode { enabled: self.net_note_active(), ..MenuNode::item(114, "&Chat...", "") },
                    MenuNode { enabled: self.net_note_active(), ..MenuNode::item(113, "&Disconnect", "") },
                    MenuNode { enabled: self.sess_server_running(), ..MenuNode::item(115, if self.aids_ruled_off() { "&Allow aids again (God Mode, Show Tells)" } else { "Turn &aids off for everyone at this table" }, "") },
                    MenuNode { enabled: self.sess_server_running(), ..MenuNode::item(116, if self.sess.host().rebuys_allowed { "No &rebuys at this table (out of chips: sit out)" } else { "Allow &rebuys (out of chips: buy more)" }, "") },
                ],
            ),
            MenuNode::menu("&Bots", vec![MenuNode { enabled: !self.in_hand, ..MenuNode::item(C_RESET_BOTS, "&Reset Bots to Default Lineup", "") }]),
            MenuNode::menu(
                "&View",
                vec![
                    MenuNode::item(C_TEXT_LARGER, "&Larger text", "Ctrl++"),
                    MenuNode::item(C_TEXT_SMALLER, "&Smaller text", "Ctrl+-"),
                    MenuNode::item(C_TEXT_NORMAL, &format!("&Normal text size (now {:.0}%)", self.text_zoom.zoom * 100.0), "Ctrl+0"),
                    MenuNode::sep(),
                    MenuNode { checked: Some(self.win_mode.is_full), ..MenuNode::item(C_FULL_SCREEN, "&Full screen", "F11") },
                    MenuNode::item(C_WINDOW_SIZE, &format!("&Window size: {}", self.win_mode.size_text()), ""),
                ],
            ),
            MenuNode::menu("&Help", vec![MenuNode::item(130, "&Help...", "?"), MenuNode::item(131, "&About", "")]),
            MenuNode::menu(
                "Tr&ain",
                vec![
                    MenuNode::item(140, "&AKQ Toy Game", ""),
                    MenuNode::item(141, "&Jam-or-Fold Trainer", ""),
                    MenuNode::item(142, "&Indifference / Bluff-Frequency Visualiser", ""),
                    MenuNode::item(143, "&MTT Bubble Drill (ICM)", ""),
                ],
            ),
            MenuNode::menu(
                "&Review",
                vec![
                    MenuNode::item(150, "&Variance / Edge / Bankroll dashboard", ""),
                    MenuNode::item(151, "&Hand-class P&&L", ""),
                    MenuNode::item(152, "&Mindset Coach", ""),
                    MenuNode::item(153, "&Calibration score", ""),
                    MenuNode::item(154, "&Range narrowing walk-through", ""),
                    MenuNode::item(155, "&Tilt Anatomy", ""),
                ],
            ),
        ]
    }

    pub fn menu_of_letter(&self, letter: &str) -> Option<usize> {
        let l = letter.to_lowercase();
        self.menu_bar().iter().filter(|t| t.submenu.is_some()).position(|t| mnemonic_parts(&t.text).1.to_lowercase() == l)
    }

    pub fn menu_item_of_letter(&self, menu: usize, letter: &str) -> Option<usize> {
        let l = letter.to_lowercase();
        let bar = self.menu_bar();
        let top = bar.iter().filter(|t| t.submenu.is_some()).nth(menu)?;
        top.submenu.as_ref()?.iter().find(|n| !n.separator && n.enabled && mnemonic_parts(&n.text).1.to_lowercase() == l).map(|n| n.id)
    }

    fn menu_defs(&self) -> Vec<MenuDef> {
        self.menu_bar()
            .iter()
            .filter_map(|top| {
                let items = top.submenu.as_ref()?;
                let mut y = 0.0f32;
                let ok: Vec<bool> = items.iter().map(|n| !n.separator && n.enabled).collect();
                let n_items = items.len();
                let step = |i: usize, d: isize| -> i32 {
                    (1..=n_items as isize).map(|k| (i as isize + d * k).rem_euclid(n_items as isize) as usize).find(|&j| ok[j]).map_or(-1, |j| j as i32)
                };
                let first = ok.iter().position(|&b| b).map_or(-1, |j| j as i32);
                let last = ok.iter().rposition(|&b| b).map_or(-1, |j| j as i32);
                let rows: Vec<MenuEntry> = items
                    .iter()
                    .enumerate()
                    .map(|(ix, n)| {
                        let (h, ystep) = if n.separator { (1.0, 9.0) } else { (26.0, 26.0) };
                        let (pre, mn, post) = mnemonic_parts(&n.text);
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
                            down: step(ix, 1),
                            up: step(ix, -1),
                        };
                        y += ystep;
                        e
                    })
                    .collect();
                let (pre, mn, post) = mnemonic_parts(&top.text);
                Some(MenuDef {
                    title: palette::clean(&top.text).into(),
                    pre: pre.into(),
                    mn: mn.into(),
                    post: post.into(),
                    items: ModelRc::new(VecModel::from(rows)),
                    height: y + 8.0,
                    first,
                    last,
                })
            })
            .collect()
    }

    fn own_commands(&self) -> Vec<Command> {
        let en = |c: Command, on: bool| if on { c } else { c.disabled() };
        let raise_name = if self.snap.current_bet == 0 { "Bet" } else { "Raise" };
        vec![
            en(Command::new(C_NEW_HAND, "New hand").key("N"), self.new_hand_enabled()),
            en(Command::new(C_FOLD, "Fold").key("F"), self.can_fold()),
            en(Command::new(C_CHECK, "Check").key("K"), self.can_check()),
            en(Command::new(C_CALL, "Call").key("C"), self.can_call()),
            en(Command::new(C_RAISE, raise_name).key("R"), self.can_raise()),
            en(Command::new(C_NEW_GAME, "New game").key("Alt+F, N"), !self.in_hand),
            en(Command::new(160, "Theory of Mind").key("T"), self.tom_enabled()),
            en(Command::new(161, "God Mode").key("G"), self.god_enabled()),
            en(Command::new(162, "Show Tells").key("S"), self.tells_enabled()),
            Command::new(165, "Table view").key("Ctrl+1"),
            en(Command::new(166, "Theory of Mind: pickboard 1").key("Ctrl+2"), self.tom_on() || self.tom_enabled()),
            en(Command::new(167, "Theory of Mind: pickboard 2").key("Ctrl+3"), self.tom_on() || self.tom_enabled()),
            en(Command::new(168, "Betting history of the magnified opponent").key("Y"), self.tom_on()),
            en(Command::new(169, "Close View").key("Esc"), self.spectating()),
            en(Command::new(163, "Hand Summary").key("H"), self.summary_available()),
            Command::new(164, "Preferences").key("Alt+P"),
        ]
    }

    fn menu_commands_keyed(&self) -> Vec<Command> {
        let bar = self.menu_bar();
        let mut v = palette::menu_commands(&bar);
        for c in v.iter_mut().filter(|c| c.key.is_empty()) {
            let found = bar.iter().filter_map(|t| Some((t, t.submenu.as_ref()?))).find_map(|(t, items)| items.iter().find(|n| n.id == c.id && !n.separator).map(|n| keys::menu_path(&t.text, &n.text)));
            if let Some(k) = found {
                c.key = k;
            }
        }
        v
    }

    pub fn key_table(&self) -> Vec<keys::KeyRow> {
        keys::key_table(&self.menu_bar())
    }

    pub fn palette_entries(&self) -> Vec<Command> {
        palette::entries(self.own_commands(), self.menu_commands_keyed())
    }

    pub fn seat_palette_entries(&self) -> Vec<Command> {
        const SEAT_OWN: [usize; 13] = [C_NEW_HAND, C_FOLD, C_CHECK, C_CALL, C_RAISE, 160, 163, 165, 166, 167, 168, 169, 0];
        const SEAT_MENU: [usize; 9] = [112, 113, 114, C_TEXT_LARGER, C_TEXT_SMALLER, C_TEXT_NORMAL, C_FULL_SCREEN, 130, 131];
        let god = self.sess.window().fixes.god_all;
        let own: Vec<Command> = self.own_commands().into_iter().filter(|c| SEAT_OWN[..12].contains(&c.id) || (god && c.id == 161)).collect();
        let menu: Vec<Command> = self.menu_commands_keyed().into_iter().filter(|c| SEAT_MENU.contains(&c.id)).collect();
        palette::entries(own, menu)
    }
}

fn group_signed(n: i64) -> String {
    format!("{}{}", if n < 0 { "-" } else { "+" }, group(n.abs()))
}

fn group(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn place_seats(n: usize) -> Vec<i32> {
    let places: &[usize] = match n {
        0..=2 => &[0, 3],
        3 => &[0, 2, 4],
        4 => &[0, 2, 3, 5],
        5 => &[0, 1, 2, 3, 4],
        _ => &[0, 1, 2, 3, 4, 5],
    };
    let mut v = vec![-1; 6];
    for (seat, &p) in places.iter().enumerate() {
        v[p] = seat as i32;
    }
    v
}

fn positions(s: &Snap) -> Vec<&'static str> {
    let n = s.players.len();
    let active: Vec<bool> = (0..n).map(|i| s.starting_stacks.get(i).copied().unwrap_or(0) > 0).collect();
    let (dealer, sb, bb) = (s.dealer_idx, s.sb_idx, s.bb_idx);
    let mut utg = (bb + 1) % n;
    while !active[utg] && utg != bb {
        utg = (utg + 1) % n;
    }
    let mut co = (dealer + n - 1) % n;
    while !active[co] && co != dealer {
        co = (co + n - 1) % n;
    }
    (0..n)
        .map(|i| {
            if i == dealer {
                "BT"
            } else if i == sb {
                "SB"
            } else if i == bb {
                "BB"
            } else if i == utg && utg != dealer {
                "UTG"
            } else if i == co && ![sb, bb, utg].contains(&co) {
                "CO"
            } else {
                ""
            }
        })
        .collect()
}

pub fn book_text(out: &poker::tom::TomOut) -> String {
    if out.decision_script.is_empty() {
        return out.advisor_advice.clone();
    }
    let (head, steps) = out.decision_script.split_once("<br>").unwrap_or((out.decision_script.as_str(), ""));
    if out.decision_odds.is_empty() {
        return format!("{head}<br>{steps}");
    }
    format!("{head}<br>{}<br>{steps}", out.decision_odds)
}

fn log_entries(log: &[String]) -> Vec<String> {
    log.iter().filter(|l| !l.starts_with("WINNER: ") && !l.starts_with("  ")).map(|l| l.trim().to_string()).collect()
}

fn log_segs(text: &str, hot: bool) -> Vec<Seg> {
    let green = Color::from_rgb_u8(0, 255, 0);
    let yellow = Color::from_rgb_u8(255, 214, 51);
    suit_segs(vec![Seg { text: text.into(), color: if hot { yellow } else { green }, bold: hot }])
}

fn suit_segs(segs: Vec<Seg>) -> Vec<Seg> {
    if !iq_ui::cardtext::enabled() {
        return segs;
    }
    let mut out = vec![];
    for sg in segs {
        let t = sg.text.to_string();
        let mut at = 0;
        for r in iq_ui::cardtext::runs(&t) {
            if r.start > at {
                out.push(Seg { text: t[at..r.start].into(), ..sg.clone() });
            }
            out.push(Seg { text: t[r.start..r.end].into(), color: iq_ui::cardtext::suit_color(r.suit, true), bold: sg.bold });
            at = r.end;
        }
        if at < t.len() || at == 0 {
            out.push(Seg { text: t[at..].into(), ..sg });
        }
    }
    out
}

pub fn names_list(n: &[String]) -> String {
    match n {
        [] => String::new(),
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

pub use iq_common::palette::mnemonic_parts;

pub const TOP_ALT: [&str; 8] = ["&God Mode", "&Show Tells", "&Theory of Mind", "He&lp", "Ab&out", "&Prefs", "Hand S&ummary", "N&ew Hand"];

pub const ACT_ALT: [(&str, &str); 4] = [("d", "Alt+D"), ("k", "Alt+K"), ("c", "Alt+C"), ("i", "Alt+I")];

pub const ACT_PAD: [&str; 4] = ["LT", "RT", "RT", "X"];

pub fn act_key_labels(on_pad: bool) -> [String; 4] {
    std::array::from_fn(|i| if on_pad { format!("pad {}", ACT_PAD[i]) } else { ACT_ALT[i].1.to_string() })
}

pub const TOM_TAB_ALT: [&str; 2] = ["Pickboard &1 · Table: ranges, cards, odds", "Pickboard &2 · Reads: why, patterns, advice"];

fn alt_model(list: &[&str]) -> ModelRc<SharedString> {
    let v: Vec<SharedString> = list.iter().flat_map(|t| { let (a, b, c) = mnemonic_parts(t); [a, b, c] }).map(SharedString::from).collect();
    ModelRc::new(VecModel::from(v))
}

pub fn top_alt_model() -> ModelRc<SharedString> {
    alt_model(&TOP_ALT)
}

pub fn tom_tab_alt_model() -> ModelRc<SharedString> {
    alt_model(&TOM_TAB_ALT)
}

pub fn window_alt_letters(app: &App) -> Vec<String> {
    let bar = app.menu_bar();
    let heads = bar.iter().filter(|t| t.submenu.is_some()).map(|t| mnemonic_parts(&t.text).1);
    heads
        .chain(TOP_ALT.iter().chain(TOM_TAB_ALT.iter()).map(|t| mnemonic_parts(t).1))
        .chain(ACT_ALT.iter().map(|(l, _)| l.to_string()))
        .map(|l| l.to_lowercase())
        .collect()
}

pub fn screen(win: &MainWindow, typing: bool) -> Screen {
    let sz = win.window().size().to_logical(win.window().scale_factor());
    let p = |id: &str, x: f32, y: f32, w: f32, h: f32| Pane::new(id, x as i32, y as i32, w as i32, h as i32);
    let (w, hh) = (sz.width, win.get_hh());
    if win.get_tom_view() {
        let (tx, ty) = (8.0f32, win.get_game_y() - 6.0);
        let (tw, th) = (w - 16.0, win.get_act_y() - win.get_game_y());
        let (pw, ph) = ((tw - 24.0) / 3.0, (th - 48.0) / 3.0);
        let ids: Vec<String> = (1..=9).map(|d| format!("tom{d}")).collect();
        let mut s = Screen::new(w as i32, hh as i32);
        for d in 1..=9u8 {
            let (col, row) = (((d - 1) % 3) as f32, (2 - (d - 1) / 3) as f32);
            s = s.pane(p(&ids[d as usize - 1], tx + 4.0 + col * (pw + 8.0), ty + 40.0 + row * (ph + 4.0), pw, ph));
        }
        let cells: Vec<(u8, &str)> = (1..=9u8).map(|d| (d, ids[d as usize - 1].as_str())).collect();
        s = s.with_cells(&cells);
        s.has_flip = true;
        s.typing = typing;
        return s;
    }
    let (cx, cw) = (win.get_cx(), win.get_cw());
    let ps = win.get_ps();
    let mut s = Screen::new(w as i32, hh as i32)
        .pane(p("table", cx, win.get_table_y(), cw, win.get_table_h()))
        .pane(p("left", 15.0, win.get_left_y(), 240.0 * ps, 620.0 * ps))
        .pane(p("seat5", win.get_top_x(), win.get_game_y(), 240.0 * ps, 285.0 * ps))
        .pane(p("hero", win.get_top_x() + 286.0 * ps, win.get_game_y(), 240.0 * ps, 285.0 * ps))
        .pane(p("right", win.get_right_x(), win.get_right_y(), 240.0 * ps, 620.0 * ps))
        .pane(p("actions", w / 2.0 - 269.0, win.get_act_y(), 538.0, 55.0))
        .pane(p("blinds", 173.0, win.get_bar_y(), 420.0, 70.0))
        .pane(p("log", 601.0, win.get_bar_y(), w - 616.0, 70.0));
    s.typing = typing;
    s
}

pub(crate) fn open_seat_palette(win: &MainWindow, a: &mut App) {
    let p = Palette::new(a.seat_palette_entries());
    show_palette(win, &p);
    a.palette = Some(p);
    win.set_palette_open(true);
}

pub(crate) fn open_palette(win: &MainWindow, a: &mut App) {
    let p = Palette::new(a.palette_entries());
    show_palette(win, &p);
    a.palette = Some(p);
    win.set_palette_open(true);
}

fn show_palette(win: &MainWindow, p: &Palette) {
    win.set_palette_rows(palette_rows(p, |label, menu, key, enabled| PaletteRow { label, menu, key, enabled }));
    win.set_palette_selected(palette_selected(p));
}

pub fn zoom_caption(win: &MainWindow, a: &App) -> String {
    let c = a.zoom.caption(&screen(win, false));
    if !win.get_tom_view() {
        return c;
    }
    format!("Pickboard {}: {}", if a.board2 { 2 } else { 1 }, c.replace("other board", "other pickboard"))
}

pub(crate) fn apply_zoom(win: &MainWindow, a: &App, e: Effect) {
    match e {
        Effect::Show(v) => {
            let r = v.source.rect;
            win.set_src_x(r.x as f32);
            win.set_src_y(r.y as f32);
            win.set_src_w(r.w as f32);
            win.set_src_h(r.h as f32);
            win.set_caption(zoom_caption(win, a).into());
            win.set_tom_zoom_pane(if win.get_tom_view() { v.digit as i32 } else { 0 });
            win.set_zoomed(true);
        }
        Effect::Restore | Effect::Flip { .. } => {
            win.set_tom_zoom_pane(0);
            win.set_zoomed(false);
        }
        Effect::None => {}
    }
}

fn run_command(a: &mut App, id: usize) {
    match id {
        C_NEW_HAND => a.new_hand(),
        C_FOLD => a.fold(),
        C_CHECK => a.check(),
        C_CALL => a.call(),
        C_RAISE => a.raise_open(),
        C_NEW_GAME => a.new_game(),
        C_RESET_BOTS => a.reset_bots(),
        160 => a.toggle_tom(),
        161 => a.toggle_god(),
        162 => a.toggle_tells(),
        163 => {
            if a.summary_available() {
                a.summary_open = true;
            }
        }
        164 => a.open_prefs(),
        165..=167 => a.show_screen(id - 165),
        168 => a.open_history_zoomed(),
        169 => {
            a.close_view();
        }
        130 => a.card_open = true,
        101 | 102 | 103 | 131 | 140..=143 | 150..=155 => a.open_hub(id),
        104 => a.open_analog(),
        105 => {
            a.save_match_pdf();
        }
        106 => a.open_pdf_folder(),
        110 => a.open_lobby(Some("host")),
        115 => {
            let off = !a.aids_ruled_off();
            a.set_aids_off(off);
        }
        116 => {
            let on = !a.sess.host().rebuys_allowed;
            a.sess.host_mut().set_rebuys_allowed(on);
            a.message = if on { "Rebuys allowed: a player out of chips may buy more before the next hand.".into() } else { "No rebuys at this table: a player out of chips sits out.".into() };
        }
        111 => a.open_lobby(Some("join")),
        112 => {
            a.message = if a.sess.server().is_running() {
                format!("Hosting on port {}: {} connected, {} seated.", a.sess.server().port, a.sess.server().connected_count(), a.sess.server().seated_count())
            } else {
                "Connected to a table.".into()
            };
        }
        113 => a.leave_network(),
        114 => a.open_chat(),
        C_EXIT => {
            if a.request_exit() {
                let _ = slint::quit_event_loop();
            }
        }
        _ => {}
    }
}

fn sync_aids(win: &MainWindow, a: &App) {
    common_keys::sync_overlays(win, a);
    let pad = !a.pad_list.is_empty();
    win.set_prefs_sel(if pad && a.prefs_open { a.prefs_sel as i32 } else { -1 });
    win.set_hub_sel(if pad && a.hub.is_some() { a.hub_sel as i32 } else { -1 });
    use aids::model_of as m;
    let w = a.sess.window();
    let st = |t: &str| iq_ui::cardtext::styled(t, true);
    win.set_tom_text(aids::switch_on("POKER_TOM_TEXT"));
    win.set_suit_text(iq_ui::cardtext::enabled());
    win.set_money_on(aids::switch_on("POKER_MONEY_BARS"));
    win.set_god_on(a.god_on());
    win.set_god_en(a.god_enabled());
    win.set_tells_on(a.tells_on());
    win.set_tells_en(a.tells_enabled());
    win.set_tom_on(a.tom_on());
    win.set_tom_en(a.tom_enabled());
    win.set_tom_view(a.tom_on());
    let panel = a.panel_rows();
    win.set_stats_on(panel.is_some() || w.show_stats);
    match &panel {
        Some(rows) => {
            let (t, mut r) = aids::stat_rows(rows);
            if a.is_guest() && a.spectating() {
                for row in r.iter_mut().filter(|row| row.active && !row.hero && row.bar.is_empty()) {
                    row.tell = "still in: cards not shown".into();
                }
            }
            if a.spectating() && aids::switch_on("POKER_GAP") {
                r = aids::watch_rows(r, rows, &a.watch_gaps);
            } else if a.tells_on() && !rows.iter().any(|p| p.active && p.true_eq.is_some()) && aids::switch_on("POKER_GAP") {
                r = aids::tells_rows(r, rows);
            }
            for row in r.iter_mut() {
                if let Some((cr, cg, cb)) = a.own_row_colour(row.name.as_str()) {
                    row.has_pc = true;
                    row.pc = slint::Color::from_rgb_u8(cr, cg, cb);
                }
            }
            win.set_stat_title(t.into());
            win.set_stat_rows(m(r));
        }
        _ => {
            win.set_stat_title("".into());
            win.set_stat_rows(m(vec![]));
        }
    }
    win.set_board2(a.board2);
    win.set_summary_en(a.summary_available());
    win.set_summary_open(a.summary_open);
    if a.summary_open {
        let guest_sum = a.guest.as_ref().filter(|g| g.my_seat().is_some()).and_then(|g| g.t.view.summary.as_ref());
        let host_sum = (guest_sum.is_none() && !a.is_guest() && a.aid_table() && w.fixes.guest_view).then(|| a.sess.host().summary_for(Some(HERO)));
        let guest_sum = guest_sum.or(host_sum.as_ref());
        let (head, mut streets) = if let Some(sum) = guest_sum {
            aids::summary_from_value(sum)
        } else if a.is_guest() {
            ("Hand analysis from the host".to_string(), vec![])
        } else {
            aids::summary(w)
        };
        let results = match guest_sum {
            Some(sum) => aids::results_from_value(sum),
            None if a.is_guest() => vec![],
            None => aids::results_of(w),
        };
        let rebuys: Vec<(String, i64)> = match guest_sum {
            Some(sum) => sum.get("rebuys").and_then(|x| x.as_object()).map(|o| o.iter().map(|(n, v)| (n.clone(), v.as_i64().unwrap_or(0))).collect()).unwrap_or_default(),
            None if a.is_guest() => vec![],
            None => w.rebuys.clone(),
        };
        let mut money = aids::money_rows(&results);
        for r in money.iter_mut() {
            if let Some((_, amt)) = rebuys.iter().find(|(n, _)| n.as_str() == r.name.as_str()) {
                r.stack_text = format!("{}, rebought ${amt}", r.stack_text).into();
            }
        }
        win.set_summary_money(m(money));
        let general = aids::merge_analysis(&mut streets, &a.review_text());
        let folds = match guest_sum {
            Some(sum) => aids::folds_from_value(sum),
            None if a.is_guest() => vec![],
            None => aids::folds_of(w),
        };
        aids::finish_rows(&mut streets, &folds);
        aids::confidence_rows(&mut streets);
        aids::style_streets(&mut streets);
        aids::own_colours(&mut streets, &|n| a.own_row_colour(n));
        win.set_analysis_st(st(&general));
        win.set_summary_head(head.into());
        win.set_summary_reads(aids::reads_legend(&streets).into());
        win.set_summary(m(streets));
        win.set_analysis_text(general.into());
        win.set_summary_font(a.stats_font);
        win.set_interpretation_text(a.interpretation_text().into());
        win.set_interpretation_st(st(&a.interpretation_text()));
        win.set_assists_banner(a.assists_banner().into());
        win.set_analysis_en(a.analysis_enabled());
    }
    let hseat = a.history_seat.filter(|i| *i < w.g.players.len());
    win.set_history_open(hseat.is_some());
    if let Some(i) = hseat {
        let name = &w.g.players[i].name;
        let empty = vec![];
        let h = w.ctx.history.history_of(name).unwrap_or(&empty);
        let sum = |f: fn(&poker::tom::Cell169) -> i64| h.iter().map(|(_, c)| f(c)).sum::<i64>();
        let (seen, played, raised, won, lost, net) = (sum(|c| c.seen), sum(|c| c.played), sum(|c| c.raised), sum(|c| c.won), sum(|c| c.lost), sum(|c| c.net_cash));
        let pct = |n: i64| if seen > 0 { 100.0 * n as f64 / seen as f64 } else { 0.0 };
        win.set_history_name(format!("{name} \u{2014} session history").into());
        win.set_history_totals(
            format!(
                "Hands seen: {seen}   VPIP: {:.0}%   PFR: {:.0}%   Win rate: {:.0}%   Net chips: {}   Showdowns won/lost: {won} / {lost}",
                pct(played),
                pct(raised),
                pct(won),
                group_signed(net)
            )
            .into(),
        );
        win.set_history_cells(m(aids::history_cells(w, name)));
    }
    win.set_prefs_open(a.prefs_open);
    if a.prefs_open {
        let opts = a.bot_options();
        win.set_prefs_bot_options(ModelRc::new(VecModel::from(
            opts.iter().map(|o| slint::SharedString::from(if o.2 && !a.sess_engine() { format!("{} (unavailable)", o.0) } else { o.0.to_string() })).collect::<Vec<_>>(),
        )));
        win.set_prefs_seats(ModelRc::new(VecModel::from(
            a.prefs_seats().into_iter().map(|(l, i)| PrefSeat { label: l.into(), index: i as i32 }).collect::<Vec<_>>(),
        )));
    }
    win.set_prefs_note(
        if w.beat_defaults_unlocked { "\u{2713} You have beaten the default bots \u{2014} random pool unlocked." } else { "Beat the default bots once to unlock the advanced random pool." }.into(),
    );
    let evw: &poker::window::Window = match a.guest.as_ref().filter(|g| g.my_seat().is_some()) {
        Some(g) => &g.mirror,
        None => w,
    };
    let ev = |k: usize| evw.ev_badges[k].map(|e| format!("EV ${e:+.1}")).unwrap_or_default();
    win.set_ev_fold(ev(0).into());
    win.set_ev_check(ev(1).into());
    win.set_ev_call(ev(2).into());
    win.set_ev_raise(ev(3).into());
    win.set_ev_note_fold(evw.ev_basis_text[0].as_str().into());
    win.set_ev_note_check(evw.ev_basis_text[1].as_str().into());
    win.set_ev_note_call(evw.ev_basis_text[2].as_str().into());
    win.set_ev_note_raise(evw.ev_basis_text[3].as_str().into());
    if !a.tom_on() {
        return;
    }
    let w: &poker::window::Window = match a.guest.as_ref().filter(|g| g.my_seat().is_some()) {
        Some(g) => &g.mirror,
        None => w,
    };
    let Some(out) = &w.tom_out else { return };
    let pane_of_seat = [9, 6, 1, 4, 7];
    let opps: Vec<TomOpp> = (1..w.g.players.len().min(6))
        .filter_map(|i| {
            let p = &w.g.players[i];
            let t = out.tabs.iter().find(|t| t.name == p.name)?;
            Some(TomOpp {
                pane: pane_of_seat[i - 1],
                title: p.name.as_str().into(),
                sub: aids::style_label(&p.style).into(),
                alive: p.active,
                notation: t.notation.as_str().into(),
                explain: aids::html_to_text(&t.explanation).into(),
                cells: m(aids::range_cells(t)),
                hist: m(aids::history_cells(w, &p.name)),
                explain_st: st(&aids::html_to_text(&t.explanation)),
                notation_st: st(&t.notation),
            })
        })
        .collect();
    use slint::Model as _;
    let cur = win.get_tom_opps();
    match cur.as_any().downcast_ref::<VecModel<TomOpp>>().filter(|v| v.row_count() == opps.len() && aids::switch_on("POKER_TOM_TEXT")) {
        Some(v) => {
            for (i, o) in opps.into_iter().enumerate() {
                v.set_row_data(i, o);
            }
        }
        None => win.set_tom_opps(m(opps)),
    }
    let pos = match w.hero_position() {
        "MP" => "Middle",
        "CO" => "Cutoff",
        "BTN" => "Button",
        "SB" => "Sm Blind",
        "BB" => "Big Blind",
        p => p,
    };
    win.set_hero_title(if a.is_guest() { "You" } else { "Host" }.into());
    win.set_hero_sub(pos.into());
    win.set_hero_made(out.hero_made_label.clone().unwrap_or_default().into());
    win.set_hero_made_st(st(&out.hero_made_label.clone().unwrap_or_default()));
    win.set_outs_label(out.outs_label.as_str().into());
    win.set_outs_st(st(&out.outs_label));
    win.set_scare_st(st(&out.scare_cards_label));
    win.set_texture_st(st(&aids::html_to_text(&out.board_texture_label)));
    win.set_outs_kind(if out.outs_style == poker::tom::STYLE_OUTS_HIT { 1 } else { 0 });
    win.set_scare_label(out.scare_cards_label.as_str().into());
    win.set_pot_label(out.pot_label.as_str().into());
    win.set_equity_label(out.equity_label.as_str().into());
    win.set_equity_kind(if out.equity_style == poker::tom::STYLE_EQ_GREEN {
        1
    } else if out.equity_style == poker::tom::STYLE_EQ_RED {
        2
    } else {
        0
    });
    win.set_potodds_label(out.pot_odds_label.as_str().into());
    win.set_implied_label(out.implied_odds_label.as_str().into());
    win.set_texture_label(aids::html_to_text(&out.board_texture_label).into());
    win.set_advisor_summary(aids::html_to_text(&out.advisor_summary).into());
    let book = book_text(out);
    win.set_advisor_book_key(format!("{}|{}", w.g.hand_number, w.g.board.len()).into());
    win.set_advisor_advice(aids::html_to_text(&book).into());
    win.set_advisor_summary_lines(m(aids::html_to_lines(&out.advisor_summary)));
    win.set_advisor_advice_lines(m(aids::html_to_lines(&book)));
    let hand_actions = aids::html_to_text(&poker::tom::TomState::hand_actions_text(Some(&w.street_actions)));
    win.set_hand_actions_st(st(&hand_actions));
    win.set_hand_actions(hand_actions.into());
    win.set_range_mode(match w.tom.range_mode.as_str() {
        "loose" => 0,
        "tight" => 2,
        _ => 1,
    });
    let hero_cards: Vec<Card> = w.g.players[0].hand.clone();
    win.set_hero_cards(m(aids::cards_v2(&hero_cards, 2)));
    win.set_board_cards(m(aids::cards_v2(&w.g.board, 5)));
    match &out.hero_view {
        Some(v) => {
            win.set_outs_cells(m(aids::outs_cells(v)));
            let c = &v.commit;
            let commit = [v.made_label.as_str(), v.outs_count.as_str(), v.outs_text.as_str(), c.ratio.as_str(), c.spr.as_str(), c.equity.as_str(), c.math.as_str()]
                .iter()
                .map(|t| aids::html_to_text(t))
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            win.set_commit_st(st(&commit));
            win.set_commit_text(commit.into());
        }
        None => {
            win.set_outs_cells(m(vec![]));
            win.set_commit_text("".into());
            win.set_commit_st(st(""));
        }
    }
    let hero_hand: Vec<String> = hero_cards.iter().map(|c| c.to_string()).collect();
    match &out.dashboard {
        Some(d) => {
            let (t, rows) = aids::metric_rows(d, &hero_hand);
            win.set_dash_title(t.into());
            win.set_metrics(m(rows));
        }
        None => {
            win.set_dash_title("Waiting for the first decision".into());
            win.set_metrics(m(vec![]));
        }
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
            key.push_str(&format!("{}|{}|{}|{}|{}|{}|{};", it.id, it.text, it.mn, it.key, it.enabled, it.checked, it.separator));
        }
    }
    let same = LAST.with(|l| *l.borrow() == key) && win.get_menus().row_count() == defs.len();
    if !same {
        LAST.with(|l| *l.borrow_mut() = key);
        win.set_menus(ModelRc::new(VecModel::from(defs)));
    }
}

fn act_keys_model(on_pad: bool) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(act_key_labels(on_pad).into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

pub fn log_sync(win: &MainWindow, st: &Rc<RefCell<App>>) {
    use slint::Model;
    let changed = {
        let mut a = st.borrow_mut();
        let (source, entries) = a.log_source();
        let measure = |t: &str, hot: bool| {
            win.set_log_measure_bold(hot);
            win.set_log_measure(t.into());
            win.get_log_measure_w()
        };
        let sized = a.log.set_size(win.get_log_w(), LOG_PANE_H, win.window().scale_factor(), measure);
        let fed = a.log.set_entries(source, &entries, measure);
        sized || fed
    };
    if changed || win.get_log_rows().row_count() != st.borrow().log.rows().len() {
        log_push(win, &st.borrow().log, true);
    }
}

pub const LOG_PANE_H: f32 = 70.0;

fn log_push(win: &MainWindow, log: &handlog::HandLog, rows: bool) {
    if rows {
        let items: Vec<LogRow> =
            log.rows().iter().map(|r| LogRow { cont: r.cont, segs: ModelRc::new(VecModel::from(log_segs(&r.text, r.hot))) }).collect();
        win.set_log_rows(ModelRc::new(VecModel::from(items)));
    }
    if win.get_log_scroll() != log.offset() {
        win.set_log_scroll(log.offset());
    }
    let (ty, th) = log.thumb().unwrap_or((0.0, 0.0));
    win.set_log_thumb_y(ty);
    win.set_log_thumb_h(th);
    win.set_log_following(log.following());
}

pub fn log_scroll(win: &MainWindow, st: &Rc<RefCell<App>>, cmd: iq_ui::scroll::Cmd) {
    log_sync(win, st);
    let mut a = st.borrow_mut();
    a.log.apply(cmd);
    log_push(win, &a.log, false);
}

pub fn sync(win: &MainWindow, st: &Rc<RefCell<App>>) {
    sync_fb(win, st);
    st.borrow_mut().help_sync(win);
    if st.borrow().help.open {
        help::help_push(win, &st.borrow().help.view());
    }
    {
        let mut a = st.borrow_mut();
        a.spec_record();
        if a.spectating() {
            if let Some(rows) = a.panel_rows() {
                let (hand, street) = (a.snap.hand_number, a.snap.street_idx);
                a.watch_gaps.note(hand, street, &rows);
            }
        }
        a.update_aid_board();
        if a.hero_turn() {
            let to_call = a.to_call();
            a.btn_text = (
                if to_call > 0 { format!("Call ${to_call}") } else { "Call".to_string() },
                if a.snap.current_bet == 0 { "Bet" } else { "Raise" }.to_string(),
            );
        }
    }
    log_sync(win, st);
    {
        let a = st.borrow();
        let seats: Vec<Seat> = (0..6).map(|p| a.seat_view(a.slot_at_place(p))).collect();
        win.set_seats(ModelRc::new(VecModel::from(seats)));
        win.set_place_seat(ModelRc::new(VecModel::from(place_seats(a.table_n()))));
        let shown = a.shown_aid_board();
        let viewer = a.aid_viewer();
        win.set_aid_badges(iq_ui::aid_badges!(&shown, &viewer, AidBadge));
        win.set_aid_rows(iq_ui::aid_strip!(&shown, &viewer, AidStripRow));
        win.set_board(ModelRc::new(VecModel::from(a.board_view())));
        win.set_pot_text(a.pot_text().into());
        win.set_message(a.message.as_str().into());
        let mut room = a.room_view();
        if let Some(v) = room.as_mut().filter(|v| v.rows.len() > 3 && !v.addresses.is_empty()) {
            if win.window().size().to_logical(win.window().scale_factor()).height < 700.0 {
                v.head = format!("{} {}", v.head, v.addresses.replace('\n', ", "));
                v.addresses.clear();
            }
        }
        win.set_room_task(room.as_ref().map(|v| v.task.clone()).unwrap_or_default().into());
        if let Some(v) = room.as_ref() {
            iq_lobby::push_room_add!(win, v);
        }
        iq_lobby::push_room!(win, RoomRow, room);
        win.set_room_aids_rule(a.aids_rule_shown());
        set_menus_if_changed(win, a.menu_defs());
        win.set_blinds_text(a.blinds_text().into());

        sync_aids(win, &a);
        hubapp::push_hub(win, if a.fb.is_some() { None } else { a.hub_view() });
        hubapp::push_lobby(win, a.lobby_view());
        win.set_window_title(a.window_title().into());
        let tags: Vec<PlayerTag> = a
            .player_labels()
            .into_iter()
            .map(|(t, c)| {
                let (has, colour) = colours::slint_colour(&c);
                PlayerTag { text: t.into(), has_colour: has, colour }
            })
            .collect();
        win.set_player_tags(ModelRc::new(VecModel::from(tags)));
        let to_call = a.to_call();
        win.set_act_keys(act_keys_model(a.pad_last));
        win.global::<InputHints>().set_pad(a.pad_last);
        win.set_fold_on(a.can_fold());
        win.set_check_on(a.can_check());
        win.set_call_on(a.can_call());
        win.set_raise_on(a.can_raise());
        win.set_call_text(a.btn_text.0.as_str().into());
        win.set_raise_text(a.btn_text.1.as_str().into());
        win.set_new_hand_on(a.new_hand_enabled());
        win.set_vote_note(a.vote_banner().into());
        win.set_net_lost(a.net_lost_text().into());
        win.set_net_ended(a.guest.as_ref().is_some_and(|g| g.ended.is_some()));
        win.set_pass_open(a.pass_name().is_some());
        win.set_pass_name(a.pass_name().unwrap_or_default().into());
        win.set_spec_nav(a.spectating());
        win.set_spec_prev_en(a.spec_prev_en());
        win.set_spec_next_en(a.spec_next_en());

        match &a.raise {
            Some(r) => {
                win.set_raise_open(true);
                win.set_raise_min(r.min as i32);
                win.set_raise_max(r.max as i32);
                win.set_raise_value(r.value as i32);
                let mut info = format!("To call: ${}   |  Raise min: ${}   max: ${}   |  Pot: ${}   |  BB: ${}", r.to_call, r.min, r.max, r.pot, r.bb);
                if r.prev > 0 {
                    info += &format!("   |  Prev raise: ${}", r.prev);
                }
                win.set_raise_info(info.into());
                win.set_raise_total(format!("Total bet this round: ${}", r.to_call + r.value).into());
                win.set_raise_above(format!("Raise of ${} above the previous bet (call ${} + raise ${})", r.value, r.to_call, r.value).into());
                let near = |v: i64| v.clamp(r.min, r.max) as i32;
                let bbp: Vec<Preset> = keys::BB_PRESETS.iter().map(|(m, k)| Preset { label: format!("{m}x").into(), value: near(r.bb * m), key: (*k).into() }).collect();
                let mut potp: Vec<Preset> = keys::POT_PRESETS
                    .iter()
                    .map(|(l, m, k)| Preset { label: (*l).into(), value: near((r.pot as f64 * m) as i64), key: (*k).into() })
                    .collect();
                potp.push(Preset { label: keys::ALL_IN.0.into(), value: r.max as i32, key: keys::ALL_IN.1.into() });
                win.set_raise_typed(keys::typed_line(r).into());
                win.set_bb_presets(ModelRc::new(VecModel::from(bbp)));
                win.set_pot_presets(ModelRc::new(VecModel::from(potp)));
            }
            None => win.set_raise_open(false),
        }
        match &a.confirm {
            Some((_, _, t)) => {
                win.set_confirm_text(t.as_str().into());
                win.set_confirm_open(true);
            }
            None => win.set_confirm_open(false),
        }
        match &a.game_over {
            Some(t) => {
                win.set_over_text(t.as_str().into());
                win.set_over_open(true);
            }
            None => win.set_over_open(false),
        }
        win.set_pdf_saved(a.match_pdf.dir.is_some());
    }
    let hub_arm = {
        let mut a = st.borrow_mut();
        let need = a.think_ms > 0 && !a.hub_armed && a.hub.as_ref().is_some_and(|h| h.delay_ms() > 0 && h.pending_next());
        if need {
            a.hub_armed = true;
        }
        need
    };
    if hub_arm {
        let (w, s2) = (win.as_weak(), st.clone());
        let ms = st.borrow().hub.as_ref().map_or(1500, |h| h.delay_ms());
        st.borrow().hub_timer.start(slint::TimerMode::SingleShot, Duration::from_millis(ms), move || {
            {
                let mut a = s2.borrow_mut();
                a.hub_armed = false;
                a.hub_next();
            }
            if let Some(win) = w.upgrade() {
                sync(&win, &s2);
            }
        });
    }
    let arm = {
        let mut a = st.borrow_mut();
        let need = a.bot_turn() && !a.timer_armed && a.think_ms > 0;
        if need {
            a.timer_armed = true;
        }
        need
    };
    if arm {
        let (w, s) = (win.as_weak(), st.clone());
        let ms = st.borrow().think_ms;
        st.borrow().timer.start(slint::TimerMode::SingleShot, Duration::from_millis(ms), move || {
            {
                let mut a = s.borrow_mut();
                a.timer_armed = false;
                a.bot_go();
            }
            if let Some(win) = w.upgrade() {
                sync(&win, &s);
            }
        });
    }
    stats_reclamp(win);
}

pub fn build_seeded(seed: u128) -> (MainWindow, Rc<RefCell<App>>) {
    let win = MainWindow::new().expect("window");
    win.set_top_alt(top_alt_model());
    win.set_tom_tab_alt(tom_tab_alt_model());
    let st = Rc::new(RefCell::new(App::new(seed)));
    wire(&win, &st);
    sync(&win, &st);
    (win, st)
}

fn env_seed(name: &str) -> Option<u128> {
    std::env::var(name).ok().and_then(|s| s.trim().parse().ok())
}

pub fn build() -> (MainWindow, Rc<RefCell<App>>) {
    let seed = env_seed("POKERIQ_SEED").unwrap_or_else(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() & 0xffff_ffff_ffff)
    });
    let (win, st) = build_seeded(seed);
    if env_seed("POKERIQ_NO_SETTINGS").is_none() {
        if let Ok(s) = poker::settings::Settings::open_default() {
            st.borrow_mut().attach_settings(s);
            sync(&win, &st);
        }
    }
    (win, st)
}

const STATS_LINE: f32 = 54.0;

fn stats_view(win: &MainWindow) -> iq_ui::scroll::View {
    iq_ui::scroll::View {
        offset: win.get_summary_scroll(),
        max: win.get_summary_max_scroll(),
        page: win.get_summary_view_h().max(40.0),
        line: STATS_LINE,
        overlap: win.get_summary_line_h().max(1.0),
        scale: win.window().scale_factor(),
    }
}

pub fn stats_apply(win: &MainWindow, cmd: iq_ui::scroll::Cmd) {
    let y = iq_ui::scroll::apply(&stats_view(win), cmd);
    if y != win.get_summary_scroll() {
        win.set_summary_scroll(y);
    }
}

pub fn stats_reclamp(win: &MainWindow) {
    if !win.get_summary_open() {
        return;
    }
    let cur = win.get_summary_scroll();
    let y = iq_ui::scroll::reclamp(cur, win.get_summary_max_scroll(), win.window().scale_factor());
    if y != cur {
        win.set_summary_scroll(y);
    }
}

pub fn stats_pad(win: &MainWindow, st: &Rc<RefCell<App>>) {
    if !win.get_summary_open() {
        return;
    }
    use iq_ui::scroll::Cmd;
    let mut a = st.borrow_mut();
    let queue = std::mem::take(&mut a.pad_queue);
    let mut scrolled = false;
    for (name, repeat) in queue {
        let d = match name.as_str() {
            "up" => Cmd::Line(-1.0),
            "down" => Cmd::Line(1.0),
            "lb" => Cmd::Page(-1.0),
            "rb" => Cmd::Page(1.0),
            "lt" | "rt" => {
                a.stats_resize(if name == "rt" { 1 } else { -1 });
                scrolled = true;
                continue;
            }
            _ => {
                a.pad_queue.push((name, repeat));
                continue;
            }
        };
        stats_apply(win, d);
        scrolled = true;
    }
    drop(a);
    if scrolled {
        sync(win, st);
    }
}

pub const SUMMARY_TEXT_VIEW: &str = "poker_summary";
pub const SUMMARY_TEXT_MIN: f32 = 0.7;
pub const SUMMARY_TEXT_MAX: f32 = 2.2;

impl App {
    pub fn stats_resize(&mut self, step: i32) {
        let f = ((self.stats_font + 0.15 * step as f32).clamp(SUMMARY_TEXT_MIN, SUMMARY_TEXT_MAX) * 100.0).round() / 100.0;
        if (f - self.stats_font).abs() > 1e-4 {
            self.stats_font = f;
            iq_ui::textzoom::save_view(SUMMARY_TEXT_VIEW, f);
        }
    }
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
        None => {
            if win.get_fb_open() {
                win.set_fb_open(false);
                win.invoke_focus_host();
            }
        }
    }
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
    hook!(win, st, on_fb_cancel, |_w, a| { a.fb_cancel(); });
}

fn wire(win: &MainWindow, st: &Rc<RefCell<App>>) {
    wire_file_browser(win, st);
    hook!(win, st, on_fold, |_w, a| { a.fold(); });
    hook!(win, st, on_spec_prev, |_w, a| { a.spec_prev(); });
    hook!(win, st, on_spec_next, |_w, a| { a.spec_next(); });
    hook!(win, st, on_check, |_w, a| { a.check(); });
    hook!(win, st, on_call, |_w, a| { a.call(); });
    hook!(win, st, on_raise, |_w, a| { a.raise_open(); });
    hook!(win, st, on_new_hand, |_w, a| { a.new_hand(); });
    hook!(win, st, on_net_reconnect, |_w, a| { a.reconnect_now(); });
    hook!(win, st, on_net_leave, |_w, a| { a.leave_network(); });
    hook!(win, st, on_summary_new_hand, |w, a| {
        a.summary_open = false;
        w.set_summary_stats(false);
        w.set_summary_scroll(0.0);
        w.invoke_focus_host();
        a.new_hand();
    });
    hook!(win, st, on_menu_activated, |w, a, id| {
        if !text_command(&w, &mut a, id as usize) {
            run_command(&mut a, id as usize);
        }
    });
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
                    if !text_command(&win, &mut s.borrow_mut(), id) {
                        run_command(&mut s.borrow_mut(), id);
                    }
                    sync(&win, &s);
                    true
                }
                _ => false,
            }
        });
    }
    hook!(win, st, on_raise_changed, |_w, a, v| {
        if let Some(r) = a.raise.as_mut() {
            r.set(v as i64);
        }
    });
    hook!(win, st, on_raise_ok, |win, a| { a.raise_ok(); win.invoke_focus_host(); });
    hook!(win, st, on_raise_cancel, |win, a| { a.raise = None; win.invoke_focus_host(); });
    hook!(win, st, on_confirm_ok, |win, a| { a.confirm_ok(); win.invoke_focus_host(); });
    hook!(win, st, on_confirm_cancel, |win, a| { a.confirm = None; win.invoke_focus_host(); });
    hook!(win, st, on_over_new_game, |win, a| { a.game_over = None; a.new_game(); win.invoke_focus_host(); });
    hook!(win, st, on_over_close, |win, a| { a.game_over = None; win.invoke_focus_host(); });
    hook!(win, st, on_save_match_pdf, |_w, a| { a.save_match_pdf(); });
    hook!(win, st, on_open_pdf_folder, |_w, a| { a.open_pdf_folder(); });
    {
        let s = st.clone();
        let w = win.as_weak();
        win.window().on_close_requested(move || {
            let quit = s.borrow_mut().request_exit();
            if let Some(win) = w.upgrade() {
                sync(&win, &s);
            }
            if quit { slint::CloseRequestResponse::HideWindow } else { slint::CloseRequestResponse::KeepWindowShown }
        });
    }
    hook!(win, st, on_toggle_god, |_w, a| { a.toggle_god(); });
    hook!(win, st, on_toggle_tells, |_w, a| { a.toggle_tells(); });
    hook!(win, st, on_toggle_tom, |_w, a| { a.toggle_tom(); });
    hook!(win, st, on_pick_board, |_w, a, k| { a.board2 = k == 1; });
    hook!(win, st, on_pick_mode, |_w, a, k| { a.pick_mode(k); });
    hook!(win, st, on_open_summary, |_w, a| { if a.summary_available() { a.summary_open = true; } });
    hook!(win, st, on_summary_text_size, |_w, a, d| { a.stats_resize(d); });
    hook!(win, st, on_hub_btn, |win, a, i| {
        let p = win.get_hub_path_text();
        a.hub_set_path(p.as_str());
        a.hub_button(i as usize);
        if matches!(a.hub.as_ref().map(|h| &h.kind), Some(hub::Kind::Chat { .. })) {
            win.set_hub_path_text("".into());
        }
    });
    hook!(win, st, on_hub_slider, |_w, a, i, v| { a.hub_slider(i as usize, v as i64); });
    hook!(win, st, on_hub_spin_changed, |_w, a, v| { a.hub_spin_changed(v as i64); });
    hook!(win, st, on_hub_spin_pressed, |win, a| {
        let v = win.get_hub_spin_value();
        a.hub_spin_changed(v as i64);
        a.hub_spin_pressed();
    });
    hook!(win, st, on_hub_note_pressed, |win, a| {
        let t = win.get_hub_note_text();
        a.hub_note_pressed(t.as_str());
        win.set_hub_note_text("".into());
    });
    hook!(win, st, on_hub_close, |win, a| { a.hub_close(); win.set_hub_has_path(false); win.invoke_focus_host(); });
    hook!(win, st, on_lobby_mode, |_w, a, i| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_mode(i as usize);
        }
    });
    hook!(win, st, on_lobby_layout, |_w, a, d| {
        if let Some(l) = a.lobby.as_mut() {
            l.step_layout(d as i64);
        }
    });
    hook!(win, st, on_lobby_table, |_w, a, d| {
        if let Some(l) = a.lobby.as_mut() {
            l.step_table(d as i64);
        }
    });
    hook!(win, st, on_lobby_who, |_w, a, r, d| {
        if let Some(l) = a.lobby.as_mut() {
            l.step_who(r as usize, d as i64);
        }
    });
    hook!(win, st, on_lobby_name, |_w, a, r, t| {
        if let Some(l) = a.lobby.as_mut() {
            l.set_name(r as usize, t.as_str());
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
            l.set_extra_name(r as usize, t.as_str());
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
    hook!(win, st, on_reveal_cards, |_w, a| { a.reveal_cards(None); });
    hook!(win, st, on_lobby_cancel, |_w, a| { a.close_lobby(); });
    hook!(win, st, on_lobby_setup_act, |_w, a, act, r, v, t| {
        if let Some(l) = a.lobby.as_mut() {
            iq_ui::lobby_setup_act(l, act.as_str(), r, v, t.as_str());
        }
    });
    hook!(win, st, on_room_start, |_w, a| { a.room_start(); });
    hook!(win, st, on_room_leave, |_w, a| { a.room_leave(); });
    hook!(win, st, on_room_seat, |_w, a, i| { a.room_seat(i.max(0) as usize); });
    hook!(win, st, on_room_password_retry, |_w, a, pw| { a.room_password_retry(pw.as_str()); });
    hook!(win, st, on_room_aids_toggled, |_w, a, off| { a.set_aids_off(off); });
    hook!(win, st, on_room_add_toggle, |_w, a| { a.room_add_toggle(); });
    hook!(win, st, on_room_add_step, |_w, a, which, d| { a.room_add_step(which, d); });
    hook!(win, st, on_room_add_name_edited, |_w, a, t| { a.room_add_name(t.as_str()); });
    hook!(win, st, on_room_add_confirm, |_w, a| { a.room_add_confirm(); });
    {
        let w = win.as_weak();
        win.on_lobby_key(move |n| {
            let win = w.unwrap();
            if n.as_str() == "start" {
                if win.get_lobby().ok_enabled {
                    win.invoke_lobby_ok();
                }
            } else {
                win.invoke_lobby_nav_key(n);
            }
        });
    }
    hook!(win, st, on_lobby_nav_key, |_w, a, n| {
        if let Some(l) = a.lobby.as_mut() {
            let _ = l.nav(n.as_str());
        }
    });
    {
        let (w, s2) = (win.as_weak(), st.clone());
        st.borrow().net_timer.start(slint::TimerMode::Repeated, Duration::from_millis(40), move || {
            let changed = {
                let mut guard = s2.borrow_mut();
                let a = &mut *guard;
                let mut c = a.pump_net();
                c |= a.pump_analysis();
                c |= a.pump_metaphors();
                c |= a.pump_pads(Instant::now());
                c |= a.privacy_tick(Instant::now());
                if let (Some(b), Some(l)) = (a.lobby_browser.as_mut(), a.lobby.as_mut()) {
                    if b.poll(Instant::now()) {
                        l.set_found(b.games());
                        c = true;
                    }
                }
                c
            };
            if let Some(win) = w.upgrade() {
                stats_pad(&win, &s2);
                let ran = padnav::run(&win, &s2);
                if changed && !ran {
                    sync(&win, &s2);
                }
            }
        });
    }
    hook!(win, st, on_analyze_hand, |_w, a| { a.start_analysis(); });
    hook!(win, st, on_show_history, |_w, a, pane| { a.open_history_pane(pane); });
    hook!(win, st, on_close_history, |win, a| { a.history_seat = None; win.invoke_focus_host(); });
    hook!(win, st, on_close_view, |_w, a| { a.close_view(); });
    {
        let (w, s) = (win.as_weak(), st.clone());
        win.on_log_wheel(move |dy| {
            if let Some(win) = w.upgrade() {
                log_scroll(&win, &s, iq_ui::scroll::Cmd::Wheel(dy));
            }
        });
        let (w, s) = (win.as_weak(), st.clone());
        win.on_log_resized(move || {
            if let Some(win) = w.upgrade() {
                if let Ok(_a) = s.try_borrow_mut() {
                    drop(_a);
                    log_sync(&win, &s);
                }
            }
        });
    }
    {
        let w = win.as_weak();
        win.on_summary_wheel(move |dy| {
            if let Some(win) = w.upgrade() {
                stats_apply(&win, iq_ui::scroll::Cmd::Wheel(dy));
            }
        });
    }
    hook!(win, st, on_close_summary, |win, a| {
        a.summary_open = false;
        win.set_summary_stats(false);
        win.set_summary_scroll(0.0);
        win.invoke_focus_host();
    });
    hook!(win, st, on_open_prefs, |win, a| {
        a.open_prefs();
        win.set_prefs_visible(a.prefs_draft.0);
        win.set_prefs_legacy(a.prefs_draft.1);
        win.set_prefs_random(a.prefs_draft.2);
        win.set_prefs_auto_pdf(a.prefs_auto_pdf);
        win.set_prefs_table(a.prefs_table as i32);
        win.set_prefs_table_on(a.prefs_table_on());
    });
    hook!(win, st, on_prefs_save, |win, a| {
        a.prefs_draft = (win.get_prefs_visible(), win.get_prefs_legacy(), win.get_prefs_random());
        a.prefs_auto_pdf = win.get_prefs_auto_pdf();
        a.prefs_table = win.get_prefs_table().clamp(2, 6) as usize;
        a.prefs_save();
        win.invoke_focus_host();
    });
    hook!(win, st, on_prefs_bot_picked, |_w, a, row, idx| { a.prefs_pick(row as usize, idx as usize); });
    hook!(win, st, on_prefs_cancel, |win, a| { a.prefs_open = false; win.invoke_focus_host(); });

    {
        let (w, s) = (win.as_weak(), st.clone());
        win.on_key(move |text, ctrl, alt, shift, meta, repeat, typing| {
            let win = w.unwrap();
            if !typing && s.borrow().keys_elsewhere() {
                return true;
            }
            let t = text.to_lowercase();
            if s.borrow().pad_last {
                s.borrow_mut().pad_last = false;
                win.set_act_keys(act_keys_model(false));
                win.global::<InputHints>().set_pad(false);
            }
            if s.borrow_mut().help_key(text.as_str(), ctrl, shift) {
                sync(&win, &s);
                return true;
            }
            if !meta && s.borrow_mut().win_mode.key(text.as_str(), ctrl, alt, win.window()) {
                let mut a = s.borrow_mut();
                a.message = a.win_mode.note().into();
                drop(a);
                sync(&win, &s);
                return true;
            }
            if !alt && !meta && !ctrl && text.as_str() == String::from(char::from(slint::platform::Key::F1)) {
                {
                    let mut a = s.borrow_mut();
                    a.card_open = !a.card_open;
                }
                sync(&win, &s);
                return true;
            }
            if (t == "\n" || t == "\r") && !ctrl && !alt && !meta && win.get_pass_open() {
                s.borrow_mut().reveal_cards(None);
                sync(&win, &s);
                return true;
            }
            if !typing && !ctrl && !alt && !meta && padnav::top_of(&win, &s) == padnav::Top::Lobby {
                let n = match keys::named(text.as_str()) {
                    Some("Enter") => Some("start"),
                    Some("Up") => Some("up"),
                    Some("Down") => Some("down"),
                    Some("Left") => Some("left"),
                    Some("Right") => Some("right"),
                    _ => None,
                };
                if let Some(n) = n {
                    win.invoke_lobby_key(n.into());
                    return true;
                }
            }
            if t == "\u{1b}" && !win.get_zoomed() && padnav::top_of(&win, &s) != padnav::Top::Table {
                padnav::press(&win, &s, "b");
                sync(&win, &s);
                return true;
            }
            if !typing && !ctrl && !alt && !meta {
                let top = padnav::top_of(&win, &s);
                if top == padnav::Top::Room && keys::named(text.as_str()) == Some("Enter") {
                    if !repeat {
                        padnav::press(&win, &s, "a");
                    }
                    sync(&win, &s);
                    return true;
                }
                if matches!(top, padnav::Top::Hub | padnav::Top::Prefs | padnav::Top::Summary | padnav::Top::History) {
                    let arrows = matches!(top, padnav::Top::Hub | padnav::Top::Prefs);
                    let name = match (keys::named(text.as_str()), t.as_str()) {
                        (Some("Up"), _) if arrows => Some("up"),
                        (Some("Down"), _) if arrows => Some("down"),
                        (Some("Left"), _) if arrows => Some("left"),
                        (Some("Right"), _) if arrows => Some("right"),
                        (Some("Enter"), _) => Some(if top == padnav::Top::Prefs { "start" } else { "a" }),
                        (_, " ") if top == padnav::Top::Prefs => Some("a"),
                        (_, "x") if top == padnav::Top::Summary => Some("x"),
                        (_, "s") if top == padnav::Top::Summary && !win.get_summary_stats() => Some("stats"),
                        (_, "p") if top == padnav::Top::Summary && !win.get_summary_stats() => Some("pdf"),
                        (_, "o") if top == padnav::Top::Summary && !win.get_summary_stats() && win.get_pdf_saved() => Some("folder"),
                        (_, "n") if top == padnav::Top::Summary => Some("newhand"),
                        _ => None,
                    };
                    if name == Some("newhand") {
                        if win.get_new_hand_on() {
                            win.invoke_summary_new_hand();
                        }
                        return true;
                    }
                    if matches!(name, Some("pdf") | Some("folder")) {
                        if name == Some("pdf") {
                            s.borrow_mut().save_match_pdf();
                        } else {
                            s.borrow_mut().open_pdf_folder();
                        }
                        sync(&win, &s);
                        return true;
                    }
                    if name == Some("stats") {
                        win.set_summary_stats(true);
                        win.set_summary_scroll(0.0);
                        sync(&win, &s);
                        return true;
                    }
                    if let Some(n) = name {
                        padnav::press(&win, &s, n);
                        sync(&win, &s);
                        return true;
                    }
                    if top == padnav::Top::Hub {
                        if let Some(c) = iq_ui::scroll::key_cmd(text.as_str(), false) {
                            use iq_ui::scroll::Cmd;
                            win.invoke_hub_scroll(match c {
                                Cmd::Page(n) if n < 0.0 => 2,
                                Cmd::Page(_) => 3,
                                Cmd::Top => 4,
                                _ => 5,
                            });
                            return true;
                        }
                        if let Some(d) = t.chars().next().and_then(|c| c.to_digit(10)).filter(|d| (1..=9).contains(d) && t.chars().count() == 1) {
                            let i = d as usize - 1;
                            let on = s.borrow().hub_view().is_some_and(|v| v.btns.get(i).is_some_and(|b| b.1));
                            if on {
                                win.invoke_hub_btn(i as i32);
                                sync(&win, &s);
                            }
                            return true;
                        }
                    }
                    if t.chars().count() == 1 && t.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '?') {
                        return true;
                    }
                }
            }
            if t == "\t" && !typing && !ctrl && !alt && !meta {
                s.borrow_mut().who_held = true;
                sync(&win, &s);
                return true;
            }
            if typing {
                let mut a = s.borrow_mut();
                let esc = t == "\u{1b}";
                let enter = t == "\n" || t == "\r";
                if !ctrl && !alt && !meta {
                    if let Some(r) = a.raise.as_mut() {
                        let k = keys::raise_key(r, text.as_str());
                        match k {
                            keys::RaiseKey::Ok => a.raise_ok(),
                            keys::RaiseKey::Cancel => a.raise = None,
                            keys::RaiseKey::Changed => {}
                            keys::RaiseKey::Ignored => return false,
                        }
                        drop(a);
                        sync(&win, &s);
                        if k != keys::RaiseKey::Changed {
                            win.invoke_focus_host();
                        }
                        return true;
                    }
                }
                if a.game_over.is_some() && a.raise.is_none() && a.confirm.is_none() && (esc || enter) {
                    drop(a);
                    if enter {
                        win.invoke_over_new_game();
                    } else {
                        win.invoke_over_close();
                    }
                    sync(&win, &s);
                    return true;
                }
                if a.confirm.is_some() && (esc || enter) {
                    if enter {
                        a.confirm_ok();
                    } else {
                        a.confirm = None;
                    }
                    drop(a);
                    sync(&win, &s);
                    win.invoke_focus_host();
                    return true;
                }
                return false;
            }
            {
                let mut a = s.borrow_mut();
                if a.text_zoom.key(t.as_str(), ctrl, alt, win.window()) {
                    if !a.text_zoom.note.is_empty() {
                        a.message = a.text_zoom.note.clone();
                    }
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
            }
            if alt && !ctrl && !meta {
                let l = t.to_lowercase();
                if let Some(i) = ACT_ALT.iter().position(|(k, _)| *k == l) {
                    let mut a = s.borrow_mut();
                    match i {
                        0 => a.fold(),
                        1 => a.check(),
                        2 => a.call(),
                        _ => a.raise_open(),
                    }
                    drop(a);
                    sync(&win, &s);
                    return true;
                }
                let tab = TOM_TAB_ALT.iter().position(|t| mnemonic_parts(t).1.to_lowercase() == l);
                let tom = s.borrow().tom_on();
                if let (Some(k), true) = (tab, tom) {
                    s.borrow_mut().board2 = k == 1;
                    sync(&win, &s);
                    return true;
                }
                let hit = TOP_ALT.iter().position(|t| mnemonic_parts(t).1.to_lowercase() == l);
                if let Some(i) = hit.filter(|&i| i >= 3) {
                    match i {
                        3 => win.invoke_menu_activated(130),
                        4 => win.invoke_menu_activated(131),
                        5 => win.invoke_open_prefs(),
                        6 if win.get_summary_en() => win.invoke_open_summary(),
                        7 if win.get_new_hand_on() => win.invoke_new_hand(),
                        _ => {}
                    }
                    return true;
                }
                let mut a = s.borrow_mut();
                let done = match hit {
                    Some(0) => { a.toggle_god(); true }
                    Some(1) => { a.toggle_tells(); true }
                    Some(2) => {
                        a.toggle_tom();
                        if a.zoom.restore() {
                            win.set_zoomed(false);
                        }
                        true
                    }
                    _ => match a.menu_of_letter(&l) {
                        Some(i) => {
                            win.set_menu_open_which(i as i32);
                            win.set_menu_open_seq(win.get_menu_open_seq() + 1);
                            true
                        }
                        None => false,
                    },
                };
                drop(a);
                if done {
                    sync(&win, &s);
                    return true;
                }
            }
            if ctrl && !alt && !meta {
                use help::TableAct as A;
                match help::table_key_raw(text.as_str(), ctrl, shift) {
                    Some(A::Palette) => {
                        open_palette(&win, &mut s.borrow_mut());
                        return true;
                    }
                    Some(A::NewHand) => s.borrow_mut().new_hand(),
                    Some(A::Save) => s.borrow_mut().open_hub(101),
                    Some(A::Load) => s.borrow_mut().open_hub(102),
                    Some(A::Screen(i)) => s.borrow_mut().show_screen(i as usize),
                    Some(A::Quit) => {
                        if s.borrow_mut().request_exit() {
                            let _ = slint::quit_event_loop();
                        }
                    }
                    Some(A::MatchPdf) => {
                        s.borrow_mut().save_match_pdf();
                    }
                    _ => {}
                }
                if help::table_key_raw(text.as_str(), ctrl, shift).is_some() {
                    sync(&win, &s);
                    return true;
                }
            }
            if (t == "\n" || t == "\r") && !ctrl && !alt && !meta && s.borrow().net_note_active() {
                s.borrow_mut().open_chat();
                sync(&win, &s);
                return true;
            }
            if t == "\u{1b}" && s.borrow().history_seat.is_some() {
                s.borrow_mut().history_seat = None;
                sync(&win, &s);
                return true;
            }
            if !ctrl && !alt && !meta && !typing && win.get_summary_open() {
                let mut a = s.borrow_mut();
                let done = match iq_ui::scroll::key_cmd(t.as_str(), true) {
                    Some(c) => {
                        stats_apply(&win, c);
                        true
                    }
                    None => match t.as_str() {
                        "+" | "=" => { a.stats_resize(1); true }
                        "-" | "_" => { a.stats_resize(-1); true }
                        _ => false,
                    },
                };
                drop(a);
                if done {
                    sync(&win, &s);
                    return true;
                }
            }
            if !ctrl && !alt && !meta && s.borrow().tom_on() {
                let mut a = s.borrow_mut();
                let done = match t.as_str() {
                    "o" => { a.cycle_mode(); true }
                    "0" => { a.board2 = !a.board2; true }
                    "\u{f702}" if !a.zoom.is_zoomed() => { a.board2 = false; true }
                    "\u{f703}" if !a.zoom.is_zoomed() => { a.board2 = true; true }
                    "\u{1b}" if a.zoom.is_zoomed() => false,
                    "\u{1b}" | "t" => {
                        a.toggle_tom();
                        if a.zoom.restore() {
                            win.set_zoomed(false);
                        }
                        true
                    }
                    _ => false,
                };
                drop(a);
                if done {
                    sync(&win, &s);
                    return true;
                }
            }
            if !ctrl && !alt && !meta {
                let mut a = s.borrow_mut();
                use help::TableAct as A;
                let done = match help::table_key_raw(text.as_str(), false, shift) {
                    Some(A::Tom) => {
                        a.toggle_tom();
                        if a.zoom.restore() {
                            win.set_zoomed(false);
                        }
                        true
                    }
                    Some(A::Fold) => { a.fold(); true }
                    Some(A::Call) => { a.call(); true }
                    Some(A::Check) => { a.check(); true }
                    Some(A::Raise) => { a.raise_open(); true }
                    Some(A::Primary) => { a.primary(); true }
                    Some(A::NewHand) => { a.new_hand(); true }
                    Some(A::God) => { a.toggle_god(); true }
                    Some(A::Tells) => { a.toggle_tells(); true }
                    Some(A::Summary) => { if a.summary_available() { a.summary_open = true; } true }
                    Some(A::Help) => { a.card_open = true; true }
                    Some(A::History) => { a.open_history_zoomed(); true }
                    Some(A::Prev) => { a.spec_prev(); true }
                    Some(A::Next) => { a.spec_next(); true }
                    Some(A::Log(c)) if !win.get_zoomed() => {
                        drop(a);
                        log_scroll(&win, &s, c.cmd());
                        return true;
                    }
                    _ if t == "\u{1b}" && a.spectating() && !a.zoom.is_zoomed() => a.close_view(),
                    _ => false,
                };
                drop(a);
                if done {
                    sync(&win, &s);
                    return true;
                }
            }
            if t == "\u{1b}" && !alt && !meta && !ctrl && !win.get_zoomed() {
                open_palette(&win, &mut s.borrow_mut());
                return true;
            }
            let mut a = s.borrow_mut();
            let k = key_input(&text, ctrl, alt, shift, meta, repeat, KeyOptions::default());
            let scr = screen(&win, typing);
            let out = a.zoom.handle_key(&scr, k);
            apply_zoom(&win, &a, out.effect);
            out.consumed
        });
    }
    {
        let (w, s) = (win.as_weak(), st.clone());
        help::help_clicks(win, move |c| {
            s.borrow_mut().help_click(c);
            if let Some(win) = w.upgrade() {
                sync(&win, &s);
            }
        });
    }
    let (w, s) = (win.as_weak(), st.clone());
    win.on_tab_released(move || {
        if s.borrow().who_held {
            s.borrow_mut().who_held = false;
            if let Some(win) = w.upgrade() {
                sync(&win, &s);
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
                run_command(&mut a, id);
            }
            win.invoke_focus_host();
            sync(&win, &s);
        }
    });
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_close(move || {
        let win = w.unwrap();
        s.borrow_mut().palette = None;
        win.set_palette_open(false);
        win.invoke_focus_host();
    });
}

fn run_shot(path: &str) -> i32 {
    let (w, h) = std::env::var("POKERIQ_SHOT_SIZE")
        .ok()
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((1800u32, 1000u32));
    let sw = shot::install(w, h);
    let (win, st) = build_seeded(env_seed("POKERIQ_SHOT_SEED").unwrap_or(7));
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().expect("show");
    if let Some(z) = std::env::var("POKERIQ_SHOT_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) {
        let mut a = st.borrow_mut();
        a.text_zoom.zoom = z;
        a.text_zoom.apply(win.window());
        win.window().set_size(slint::PhysicalSize::new(w, h));
    }
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        if a.shared_screen {
            a.set_local_players(vec![(1, "gilrs:1".into(), "Ann".into())]);
        }
        for _ in 0..std::env::var("POKERIQ_SHOT_HANDS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) {
            a.new_hand();
            let mut calls: VecDeque<String> = std::iter::repeat("f".to_string()).take(80).collect();
            a.play_script(&mut calls);
        }
        a.new_hand();
        let mut script: VecDeque<String> = std::env::var("POKERIQ_SHOT_ACTIONS")
            .unwrap_or_default()
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|t| !t.is_empty())
            .map(|t| t.to_string())
            .collect();
        a.play_script(&mut script);
        for t in std::env::var("POKERIQ_SHOT_AIDS").unwrap_or_default().split(',') {
            match t.trim() {
                "god" => a.toggle_god(),
                "stats" => a.toggle_tells(),
                "tom" => a.toggle_tom(),
                "board2" => a.board2 = true,
                "summary" => a.summary_open = true,
                "summary:stats" => {
                    a.summary_open = true;
                    win.set_summary_stats(true);
                    if let Some(t) = std::env::var_os("POKERIQ_SHOT_ANALYSIS").and_then(|f| std::fs::read_to_string(f).ok()) {
                        let hand = a.current_hand();
                        a.llm.done.push((hand, t));
                    }
                    if let Some(f) = std::env::var("POKERIQ_SHOT_FONT").ok().and_then(|v| v.parse::<f32>().ok()) {
                        a.stats_font = f;
                    }
                }
                "prefs" => a.open_prefs(),
                "lobby:host" => a.open_lobby(Some("host")),
                "lobby:join" => a.open_lobby(Some("join")),
                "files:save" | "files:load" => {
                    a.files_dir = std::env::var_os("POKERIQ_SHOT_FILES").map(Into::into);
                    a.open_hub(if t == "files:save" { 101 } else { 102 });
                }
                t if t.starts_with("hub:") => {
                    let id = match &t[4..] {
                        "akq" => 140,
                        "jam" => 141,
                        "indiff" => 142,
                        "mtt" => 143,
                        "variance" => 150,
                        "mindset" => 152,
                        "help" => 130,
                        "about" => 131,
                        "handclass" => 151,
                        "calib" => {
                            for (p, r) in [(0.7, 1), (0.4, 0), (0.55, 1), (0.2, 0), (0.8, 0), (0.35, 1)] {
                                a.journal.record("", vec![("predicted_equity".into(), poker::logic::Json::Float(p)), ("result".into(), poker::logic::Json::Int(r))]);
                            }
                            153
                        }
                        "range" => 154,
                        "tilt" => {
                            for d in [2.1, 2.4, 1.8, 2.2, 2.0, 2.3, 1.9, 2.1, 5.8, 6.4, 7.1, 6.9, 7.4] {
                                a.sess.window_mut().session.record_decision_time(d);
                            }
                            155
                        }
                        _ => 0,
                    };
                    a.open_hub(id);
                }
                _ => {}
            }
        }
    }
    sync(&win, &st);
    if std::env::var("POKERIQ_SHOT_REVEAL").is_ok_and(|v| v == "1") {
        st.borrow_mut().reveal_cards(None);
        sync(&win, &st);
    }
    if let Some(y) = std::env::var("POKERIQ_SHOT_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
        win.set_summary_scroll(iq_ui::scroll::snap(y.clamp(0.0, win.get_summary_max_scroll().max(0.0)), win.window().scale_factor()));
        sync(&win, &st);
        if std::env::var_os("POKERIQ_SHOT_LOG").is_some() {
            println!("poker: stats scroll {} of {}", win.get_summary_scroll(), win.get_summary_max_scroll());
        }
    }
    if let Ok(pad) = std::env::var("POKERIQ_SHOT_PAD") {
        let pads = iq_sgwplay::pads::SharedPads::new();
        pads.plug("shot", "Pad");
        st.borrow_mut().pad_source = Box::new(pads);
        for t in pad.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let q: Vec<(String, bool)> = t.split('+').map(|b| (b.to_string(), false)).collect();
            padlayer::run(&win, &st, q);
            sync(&win, &st);
        }
    }
    if let Some(d) = std::env::var("POKERIQ_SHOT_ZOOMPANE").ok().and_then(|v| v.parse::<u8>().ok()) {
        let scr = screen(&win, false);
        {
            let mut a = st.borrow_mut();
            let e = a.zoom.zoom_digit(&scr, d);
            apply_zoom(&win, &a, e);
        }
        for k in std::env::var("POKERIQ_SHOT_ZOOMKEYS").unwrap_or_default().split(',').map(str::trim).filter(|k| !k.is_empty()) {
            match k {
                "pgdn" => win.invoke_zoom_scroll(0.0, 1.0),
                "pgup" => win.invoke_zoom_scroll(0.0, -1.0),
                "+" => win.invoke_zoom_text(1),
                "-" => win.invoke_zoom_text(-1),
                _ => {}
            }
        }
    }
    match shot::render_png(&sw, w, h, path) {
        Ok(()) => {
            let a = st.borrow();
            if std::env::var_os("POKERIQ_SHOT_LOG").is_some() {
                println!("poker: hand log {}", a.sess.window().action_history.join(" | "));
            }
            println!(
                "poker: wrote {path} ({w}x{h}) {:?} hero {:?} stacks {:?}",
                a.snap.players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
                a.snap.players[HERO].hand.iter().map(|c| c.to_string()).collect::<Vec<_>>(),
                a.stacks()
            );
            0
        }
        Err(e) => {
            eprintln!("poker: {e}");
            1
        }
    }
}

pub fn run() -> i32 {
    if let Ok(path) = std::env::var("POKERIQ_SHOT") {
        return run_shot(&path);
    }
    let (win, st) = build();
    iq_ui::app_id();
    st.borrow_mut().pad_source = Box::new(iq_sgwplay::pads::GilrsPads::new().with_right_stick());
    st.borrow_mut().spawn_children = true;
    if let Some(role) = iq_sgwplay::local::child_role(hubapp::DEFAULT_PORT) {
        st.borrow_mut().start_child(role);
    } else {
        st.borrow_mut().start_plan();
    }
    {
        let (w, s) = (win.as_weak(), st.clone());
        slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
            if let Some(win) = w.upgrade() {
                let mut a = s.borrow_mut();
                if let Some(screen) = a.fullscreen_wanted.filter(|s| *s >= 0) {
                    a.win_mode.set_seat(screen);
                }
                a.win_mode.start(win.window());
                if !a.win_mode.is_full && a.win_mode.seat.is_none() && a.win_mode.tile.is_none() {
                    iq_ui::monitor::fit_on_screen(win.window());
                }
                a.text_zoom.apply(win.window());
                drop(a);
                sync(&win, &s);
            }
        });
    }
    let refit = slint::Timer::default();
    {
        let (w, s) = (win.as_weak(), st.clone());
        refit.start(slint::TimerMode::Repeated, Duration::from_millis(250), move || {
            if let (Some(win), Ok(mut a)) = (w.upgrade(), s.try_borrow_mut()) {
                a.text_zoom.refit(win.window());
            }
        });
    }
    sync(&win, &st);
    if std::env::var_os("SGW_SMOKE").is_some() {
        let quit = slint::Timer::default();
        quit.start(slint::TimerMode::SingleShot, Duration::from_secs(2), || {
            let _ = slint::quit_event_loop();
        });
        win.run().expect("run");
        println!("poker: smoke ok");
        return 0;
    }
    st.borrow_mut().sess.start_logging();
    let cfg = st.borrow().llm.config.clone().unwrap_or_else(iq_llm::Config::load);
    let _warm = iq_llm::KeepWarm::start(&cfg, "pokerIQ");
    win.run().expect("run");
    st.borrow_mut().win_mode.remember(win.window());
    st.borrow_mut().sess.close_log();
    0
}


impl App {
    pub fn open_analog(&mut self) {
        self.open_analog_with(analog_live::LiveDeps::for_this_pc());
    }

    pub fn open_analog_with(&mut self, deps: analog_live::LiveDeps) {
        if self.analog.as_ref().is_some_and(|t| !t.closed()) {
            self.message = "The table camera is open already.".into();
            return;
        }
        match analog_live::AnalogPoker::open(deps) {
            Ok(t) => {
                t.start_timers();
                self.analog = Some(t);
            }
            Err(m) => {
                self.analog = None;
                self.message = m;
            }
        }
    }
}
