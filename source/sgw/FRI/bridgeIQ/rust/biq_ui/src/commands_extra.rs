// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::matchctl::{Choices, Source};
use crate::scores::Purpose;
use crate::{paths, prefs, Ctl, MainWindow, PrefRow, State};
use biq_core::board_log;
use biq_core::game::Game;
use biq_core::models::*;
use biq_core::sgw::Format;
use biq_net::protocol::{make_chat_message, Message};
use iq_common::files::{self, Mode};
use iq_common::palette::MenuNode;
use slint::{ModelRc, SharedString, VecModel};
use std::path::{Path, PathBuf};

pub const C_ALL_HANDS: usize = 60;
pub const C_AIDS_RULE: usize = 79;
pub const C_PREV_DEAL: usize = 61;
pub const C_REPEAT: usize = 62;
pub const C_BID_INFO: usize = 63;
pub const C_OPEN_DEALS: usize = 64;
pub const C_SAVE_DEALS: usize = 65;
pub const C_LOG_CUR: usize = 66;
pub const C_LOG_PREV: usize = 67;
pub const C_CHAT: usize = 68;
pub const C_IMPORT: usize = 69;
pub const C_EXPORT_LOG: usize = 70;
pub const C_ANALOG: usize = 71;
pub const C_ANALOG_LIVE: usize = 72;
pub const C_SAVE_ANNOT: usize = 73;
pub const C_ANALOG_CARDS: usize = 74;

pub const FB_OPEN_DEALS: u8 = 0;
pub const FB_SAVE_DEALS: u8 = 1;
pub const FB_LOG_PREV: u8 = 2;
pub const FB_IMPORT: u8 = 3;
pub const FB_IMPORT_TO: u8 = 4;
pub const FB_EXPORT: u8 = 5;
pub const FB_EXPORT_TO: u8 = 6;
pub const FB_LIN_DB: u8 = 10;
pub const FB_ANALOG: u8 = 20;
pub const FB_CMP_LOAD: u8 = 21;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repeat {
    pub start_play: bool,
    pub by: u8,
    pub entry: u8,
}

pub enum Action {
    OpenDeals(PathBuf),
    Text(String, String),
    Browse(u8),
    Done(String, String, Option<PathBuf>),
    Analog(PathBuf),
}

#[derive(Default)]
pub struct Cmds {
    pub rp: Option<Repeat>,
    pub pending: Option<Action>,
    pub conv_src: Option<PathBuf>,
    pub offer: Option<PathBuf>,
    pub chat: iq_ui::chat::ChatLog,
    pub chat_hidden: bool,
}

pub const TABLE_SENDER: &str = "Table";

pub fn chat_line(m: &Message) -> String {
    format!("{}: {}", m.str_of("sender"), m.str_of("message"))
}

fn item(id: usize, text: &str, key: &str, enabled: bool) -> MenuNode {
    let mut n = MenuNode::item(id, text, key);
    n.enabled = enabled;
    n
}

fn splice(v: &mut Vec<MenuNode>, items: Vec<MenuNode>) {
    let at = v.iter().position(|n| n.separator).unwrap_or(v.len());
    v.splice(at..at, items);
}

pub fn file_items(s: &State, file: &mut Vec<MenuNode>) {
    let ok = s.env.is_ok();
    let items = vec![
        item(C_OPEN_DEALS, "Open Deal File ...", "Ctrl+O", ok && s.net.is_none()),
        item(C_SAVE_DEALS, "Save Deals ...", "Ctrl+S", s.game.is_some()),
        item(C_SAVE_ANNOT, "Save annotated PBN and PDF", "Ctrl+U", s.game.as_ref().is_some_and(|g| g.phase == biq_core::game::Phase::Done)),
        item(C_LOG_CUR, "Show Current Log File", "", true),
        item(C_LOG_PREV, "Show Previous Log Files ...", "", true),
        item(C_IMPORT, "Import a board log (.bdl, .pbn) ...", "", true),
        item(C_EXPORT_LOG, "Export a board log (.bdl, .pbn) ...", "", true),
        item(C_CHAT, "Chat with the table", "Ctrl+T", s.net.is_some()),
        item(C_ANALOG, "Analog table: play back recorded pictures ...", "", ok && s.net.is_none()),
        item(C_ANALOG_LIVE, "A real table with the table camera: the deal laid out, then played ...", "", ok && s.net.is_none()),
        item(C_ANALOG_CARDS, "Play with real cards and the table camera ...", "", ok && s.net.is_none()),
    ];
    splice(file, items);
}

pub fn deal_items(s: &State, deal: &mut Vec<MenuNode>) {
    let now = s.game.is_some();
    let mut all = item(C_ALL_HANDS, "Open All Hands", "Ctrl+Shift+H", now);
    all.checked = Some(s.pf.extra.all_hands == Some(s.epoch));
    let items = vec![
        item(C_PREV_DEAL, "Previous Deal", "Ctrl+PgUp", now && s.net.is_none()),
        item(C_REPEAT, "Repeat Deal ...", "Ctrl+Shift+R", now && s.net.is_none()),
        all,
    ];
    let at = deal.iter().position(|n| n.id == crate::C_NEW).map(|i| i + 1).unwrap_or(0);
    deal.splice(at..at, items);
}

pub fn bidding_items(s: &State, bidding: &mut Vec<MenuNode>) {
    let mut n = item(C_BID_INFO, "Bidding Information", "Ctrl+B", true);
    n.checked = Some(s.pf.extra.bid_info);
    bidding.insert(0, n);
    let host = s.net.as_ref().is_some_and(|n| n.is_host());
    let mut rule = item(C_AIDS_RULE, "Host: aids allowed at this network table (untick: none for anyone)", "", host);
    rule.checked = Some(host && !crate::table_aids::ruled_off(s));
    bidding.insert(1, rule);
    bidding.insert(2, MenuNode::sep());
}

impl Ctl {
    pub fn extra_key(&self, text: &str, t: &str, shift: bool) -> bool {
        let is = |l: &str, ctl: &str| t == l || t == ctl;
        let page_up = text == String::from(char::from(slint::platform::Key::PageUp));
        if shift && is("h", "\u{8}") {
            self.run_extra(C_ALL_HANDS);
        } else if shift && is("r", "\u{12}") {
            self.run_extra(C_REPEAT);
        } else if page_up {
            self.run_extra(C_PREV_DEAL);
        } else if !shift && is("b", "\u{2}") {
            self.run_extra(C_BID_INFO);
        } else if !shift && is("o", "\u{f}") {
            self.run_extra(C_OPEN_DEALS);
        } else if !shift && is("s", "\u{13}") {
            self.run_extra(C_SAVE_DEALS);
        } else if !shift && is("t", "\u{14}") {
            self.run_extra(C_CHAT);
        } else if !shift && is("u", "\u{15}") {
            self.run_extra(C_SAVE_ANNOT);
        } else if !shift && is("p", "\u{10}") {
            self.run_form(crate::forms::C_PRINT);
        } else {
            return false;
        }
        true
    }

    pub fn run_extra(&self, id: usize) {
        match id {
            C_ANALOG => {
                self.shared.lock().unwrap().note.status = "Analog table: choose the session.txt of a folder of recorded pictures.".into();
                self.scores_browse(Purpose::Extra(FB_ANALOG));
            }
            C_ANALOG_LIVE => self.analog_live_open(crate::analog_live::LiveDeps::for_this_pc()),
            C_ANALOG_CARDS => self.analog_cards_open(crate::analog_live::LiveDeps::for_this_pc()),
            C_AIDS_RULE => {
                let off = !crate::table_aids::ruled_off(&self.shared.lock().unwrap());
                self.set_aids_rule(off);
            }
            C_ALL_HANDS => {
                {
                    let mut s = self.shared.lock().unwrap();
                    if s.game.is_none() {
                        return;
                    }
                    let e = s.epoch;
                    s.pf.extra.all_hands = if s.pf.extra.all_hands == Some(e) { None } else { Some(e) };
                }
                self.show();
            }
            C_PREV_DEAL => self.previous_deal(),
            C_SAVE_ANNOT => self.save_annotated(false),
            C_REPEAT => self.open_repeat(),
            C_BID_INFO => {
                let now = self.shared.lock().unwrap().pf.extra.bid_info;
                self.prefs_change(&[("bid_info", (!now).to_string())]);
            }
            C_OPEN_DEALS => self.scores_browse(Purpose::Extra(FB_OPEN_DEALS)),
            C_SAVE_DEALS => {
                if self.shared.lock().unwrap().game.is_none() {
                    self.open_overlay("Save Deals", "There is no deal to save yet: deal a hand or enter one first.");
                } else {
                    self.scores_browse(Purpose::Extra(FB_SAVE_DEALS));
                }
            }
            C_LOG_CUR => {
                let f = self.shared.lock().unwrap().log.as_ref().map(|l| l.file.clone());
                match f.filter(|p| p.exists()) {
                    Some(p) => match std::fs::read(&p) {
                        Ok(b) => self.open_text(&format!("Current session log: {}", p.display()), &String::from_utf8_lossy(&b)),
                        Err(e) => self.open_overlay("Current session log", &format!("Could not read {}: {e}", p.display())),
                    },
                    None => self.open_overlay("Current session log", "No log file found: play a hand to create one."),
                }
            }
            C_LOG_PREV => self.scores_browse(Purpose::Extra(FB_LOG_PREV)),
            C_IMPORT => self.scores_browse(Purpose::Extra(FB_IMPORT)),
            C_EXPORT_LOG => {
                self.scores_browse(Purpose::Extra(FB_EXPORT));
                let mut s = self.shared.lock().unwrap();
                let cur = s.log.as_ref().map(|l| l.file.clone()).filter(|p| p.exists());
                if let (Some(cur), Some((b, _))) = (cur, s.scores.fb.as_mut()) {
                    if b.dir() == cur.parent().unwrap_or(Path::new("")) {
                        if let Some(i) = b.entries().iter().position(|e| !e.is_dir && cur.file_name().is_some_and(|n| n.to_string_lossy() == e.name.as_str())) {
                            b.select(i);
                        }
                    }
                }
                drop(s);
                self.scores_changed();
            }
            C_CHAT => {
                {
                    let mut s = self.shared.lock().unwrap();
                    if s.net.is_none() {
                        return;
                    }
                    let typing = self.win.upgrade().is_some_and(|w| w.get_chat_typing());
                    s.cx.chat_hidden = !s.cx.chat_hidden && typing;
                }
                self.show();
                if let Some(w) = self.win.upgrade() {
                    if w.get_chat_open() {
                        w.invoke_focus_chat();
                    } else {
                        w.invoke_focus_host();
                    }
                }
            }
            _ => {}
        }
    }

    pub fn open_text(&self, title: &str, text: &str) {
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_title(title.into());
            w.set_overlay_text(biq_core::bidding_systems::display_text(&text).into());
            w.set_overlay_mono(true);
            w.set_overlay_open(true);
        }
    }

    pub fn previous_deal(&self) {
        let msg = {
            let mut s = self.shared.lock().unwrap();
            if s.net.is_some() {
                Some("Previous Deal is not offered at a table with other people.".to_string())
            } else if s.game.is_none() || s.env.is_err() {
                Some("No current deal.".to_string())
            } else {
                let file = s.mc.session.as_ref().map(|x| x.choices.is_file()).unwrap_or(false);
                if file {
                    let sess = s.mc.session.as_mut().unwrap();
                    if sess.pos < 2 {
                        Some("Already at the first deal.".to_string())
                    } else {
                        sess.pos -= 2;
                        sess.played = sess.played.saturating_sub(1);
                        None
                    }
                } else if s.board_no <= 1 {
                    Some("Already at the first deal.".to_string())
                } else {
                    s.board_no -= 2;
                    if let Some(sess) = s.mc.session.as_mut() {
                        sess.played = sess.played.saturating_sub(1);
                    }
                    None
                }
            }
        };
        match msg {
            Some(m) => {
                self.shared.lock().unwrap().note.status = m;
                self.show();
            }
            None => self.new_deal(),
        }
    }

    pub fn open_repeat(&self) {
        let msg = {
            let mut s = self.shared.lock().unwrap();
            if s.net.is_some() {
                Some("Repeat Deal is not offered at a table with other people.")
            } else if s.game.is_none() {
                Some("There is no deal to repeat.")
            } else {
                s.cx.rp = Some(Repeat { start_play: false, by: 0, entry: 0 });
                None
            }
        };
        if let Some(m) = msg {
            self.open_overlay("Repeat Deal", m);
        } else {
            self.show();
        }
    }

    pub fn rp_toggled(&self, i: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let can_play = s.game.as_ref().map(|g| g.contract.is_some()).unwrap_or(false);
            let Some(r) = s.cx.rp.as_mut() else { return };
            match i {
                1 => r.start_play = false,
                2 if can_play => r.start_play = true,
                4..=6 => r.by = (i - 4) as u8,
                8..=10 => r.entry = (i - 8) as u8,
                _ => {}
            }
        }
        self.show();
    }

    pub fn rp_cancel(&self) {
        self.shared.lock().unwrap().cx.rp = None;
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn rp_ok(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(r) = s.cx.rp.take() else { return };
            let Some(g) = s.game.clone() else { return };
            let mut board = BoardState { board_number: g.board.board_number, dealer: g.board.dealer, vulnerability: g.board.vulnerability, ..Default::default() };
            for seat in 0..4 {
                board.hands[seat] = Some(Hand { cards: g.original[seat].clone() });
            }
            let mut ng = Game::from_board(board);
            ng.seat_person(s.human, s.partner_human);
            let play = r.start_play && g.contract.is_some();
            if play {
                ng.set_contract_direct(g.contract.unwrap());
            }
            let b = g.board.board_number;
            if !s.rooms.running {
                match r.entry {
                    0 => s.rooms.epoch += 1,
                    1 => {
                        s.table.rows.retain(|x| x.board_number != b);
                        s.table.recalc();
                        s.rooms.session.remove(&b);
                        s.rooms.epoch += 1;
                    }
                    _ => {}
                }
            }
            let key_epoch = s.rooms.epoch;
            s.reset_board();
            if r.entry == 2 {
                s.scored = Some((key_epoch, b, true));
            }
            if let Ok(env) = s.env.clone() {
                s.settings.apply_process();
                s.settings.begin_auction(&env);
                if play {
                    s.settings.begin_play(&env);
                }
            }
            s.game = Some(ng);
            s.autoplay = r.by == 2;
            s.note.status = format!("Repeat of board {b}: {}", if play { "play phase" } else { "auction restart" });
        }
        self.show();
        self.drive();
    }

    pub fn open_offered(&self) -> bool {
        let Some(p) = self.shared.lock().unwrap().cx.offer.take() else { return false };
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_open(false);
            w.set_overlay_extra_label("".into());
            w.invoke_focus_host();
        }
        self.shared.lock().unwrap().cx.pending = Some(Action::OpenDeals(p));
        self.extra_after();
        true
    }

    pub fn extra_after(&self) {
        let a = self.shared.lock().unwrap().cx.pending.take();
        match a {
            Some(Action::OpenDeals(p)) => {
                let mut c: Choices = self.shared.lock().unwrap().mc.choices.clone();
                c.source = Source::DealFile;
                c.file = p.to_string_lossy().into_owned();
                c.file_index = 1;
                let r = self.match_apply(c.clone());
                match r {
                    Ok(()) => crate::matchctl::save_choices(&c),
                    Err(e) => self.open_overlay("Open Deal File", &e),
                }
                self.show();
            }
            Some(Action::Text(t, x)) => self.open_text(&t, &x),
            Some(Action::Analog(dir)) => self.analog_replay(dir),
            Some(Action::Browse(k)) => self.scores_browse(Purpose::Extra(k)),
            Some(Action::Done(title, text, offer)) => {
                self.open_overlay(&title, &text);
                if let Some(p) = offer {
                    self.shared.lock().unwrap().cx.offer = Some(p);
                    if let Some(w) = self.win.upgrade() {
                        w.set_overlay_extra_label("Open it".into());
                    }
                }
            }
            None => {}
        }
    }

    fn analog_replay(&self, dir: PathBuf) {
        self.shared.lock().unwrap().note.status = format!("Analog table: reading the pictures of {} ...", dir.display());
        self.show();
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| crate::analog::run_recorded(&dir)).unwrap_or_else(|_| Err("The picture reading failed.".into()));
            let _ = slint::invoke_from_event_loop(move || me.analog_done(r));
        });
    }

    pub fn analog_live_open(&self, deps: crate::analog_live::LiveDeps) {
        self.analog_open_kind(deps, crate::analog_live::Kind::Scan)
    }

    pub fn analog_cards_open(&self, deps: crate::analog_live::LiveDeps) {
        self.analog_open_kind(deps, crate::analog_live::Kind::Cards)
    }

    fn analog_open_kind(&self, deps: crate::analog_live::LiveDeps, kind: crate::analog_live::Kind) {
        if let Some(l) = crate::analog_live::current() {
            match l.table() {
                Some(t) => drop(slint::ComponentHandle::show(&t.win)),
                None => drop(slint::ComponentHandle::show(l.win())),
            }
            return;
        }
        match crate::analog_live::AnalogLive::open_kind(deps, kind) {
            Err(e) => {
                self.shared.lock().unwrap().note.status = "Analog table: no camera.".into();
                self.open_overlay("Analog table", &e);
            }
            Ok(l) => {
                let me = self.clone();
                l.on_done(move |r| match r {
                    Err(e) => me.shared.lock().unwrap().note.status = format!("Analog table: {e}"),
                    ok => me.analog_done(ok),
                });
                let me = self.clone();
                l.on_close(move || {
                    crate::analog_live::set_current(None);
                    me.real_cards_end();
                });
                if kind == crate::analog_live::Kind::Cards {
                    let me = self.clone();
                    l.on_board(move |n| me.real_cards_board(n));
                    self.real_cards_open();
                }
                l.start_timers();
                crate::analog_live::set_current(Some(l));
                self.shared.lock().unwrap().note.status = match kind {
                    crate::analog_live::Kind::Cards => "Real cards: mark the four corners of the play area on the camera picture, then Accept.".into(),
                    crate::analog_live::Kind::Scan => "Analog table: mark the table's corners on the camera picture, then Accept.".into(),
                };
            }
        }
        self.show();
    }

    pub fn real_cards_open(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.real = Some(RealCards::default());
            real_cards_guard(&mut s);
        }
        self.show();
    }

    pub fn real_cards_board(&self, n: i64) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(r) = s.real.as_mut() else { return };
            r.board = Some(n);
            r.shown = None;
            real_cards_guard(&mut s);
            s.note.status = format!("Board {n} is played with real cards: enter the auction in the camera window.");
        }
        self.show();
    }

    pub fn real_cards_end(&self) {
        let deal = {
            let mut s = self.shared.lock().unwrap();
            if s.real.take().is_none() {
                return;
            }
            s.game.is_none()
        };
        if deal {
            self.new_deal();
        } else {
            self.show();
        }
    }

    pub fn real_cards_refuse(&self) -> bool {
        {
            let mut s = self.shared.lock().unwrap();
            if s.real.is_none() {
                return false;
            }
            s.note.status = "Next deal is off: the board is played with real cards. Close the camera window to play on the computer again.".into();
        }
        self.show();
        true
    }

    fn analog_done(&self, r: Result<(crate::analog::SessionResult, String), String>) {
        match r {
            Err(e) => {
                self.shared.lock().unwrap().note.status = "Analog table: stopped.".into();
                self.open_overlay("Analog table", &e);
            }
            Ok((res, text)) => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.epoch += 1;
                    s.rooms.cancel();
                    let mut g = res.game;
                    g.seat_person(s.human, s.partner_human);
                    s.game = Some(g);
                    s.done_handled = false;
                    s.history.clear();
                    let ep = s.epoch;
                    if let Some(r) = s.real.as_mut() {
                        r.shown = Some(ep);
                    }
                    s.note.status = format!("Analog table: {}", text.replace('\n', " "));
                }
                self.show();
                self.on_board_end();
                self.rooms_launch(false, false);
                self.show();
            }
        }
    }

    pub fn chat_push(&self, line: &str) {
        {
            let mut s = self.shared.lock().unwrap();
            s.cx.chat.push("", line);
            s.cx.chat_hidden = false;
        }
        self.show();
    }

    pub fn chat_notice(&self, text: &str) {
        let line = {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_mut() else { return };
            let crate::together::Role::Host(h) = &mut net.role else { return };
            let m = make_chat_message(TABLE_SENDER, text);
            h.table.server.broadcast(&m, None);
            chat_line(&m)
        };
        self.chat_push(&line);
    }

    pub fn chat_send(&self, text: &str) {
        let Some(text) = iq_ui::chat::clean(text) else { return };
        let text = text.as_str();
        if let Some(w) = self.win.upgrade() {
            w.set_chat_input("".into());
        }
        let line = {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_mut() else { return };
            let name = if net.name.is_empty() { "Player".to_string() } else { net.name.clone() };
            let m = make_chat_message(&name, text);
            match &mut net.role {
                crate::together::Role::Host(h) => h.table.server.broadcast(&m, None),
                crate::together::Role::Guest(g) => {
                    g.guest.send(&m);
                }
            }
            chat_line(&m)
        };
        self.chat_push(&line);
    }
}

pub fn browse_spec(kind: u8, s: &State) -> (&'static str, Mode, PathBuf, Vec<&'static str>, Vec<files::Place>) {
    let dir = paths::player_dir();
    let home = files::home_dir();
    let places = |earlier: &[PathBuf]| files::places_with_earlier(home.as_deref(), Some(("Bridge files", &dir)), earlier, &s.scores.recent);
    match kind {
        FB_ANALOG => {
            let a = dir.join("Analog table");
            ("Analog table: choose the session.txt of recorded pictures", Mode::Open, if a.is_dir() { a } else { dir.clone() }, vec!["txt"], places(&[]))
        }
        FB_OPEN_DEALS => ("Open Deal File", Mode::Open, s.scores.recent.first().cloned().unwrap_or_else(|| dir.clone()), vec!["sgw", "pbn", "bdl", "lin"], places(&paths::older_match_dirs())),
        FB_CMP_LOAD => {
            let d = crate::annotate_ui::folder();
            let start = s.vars.saved.clone().unwrap_or_else(|| if d.is_dir() { d.clone() } else { dir.clone() });
            ("Load a board into Compare: choose its .bdl file (both rooms and your variations)", Mode::Open, start, vec!["bdl"], places(&[d]))
        }
        FB_LIN_DB => ("Select LIN file (vugraph)", Mode::Open, s.scores.recent.first().cloned().unwrap_or_else(|| dir.clone()), vec!["lin"], places(&[])),
        FB_IMPORT => ("Import a board log: choose a .bdl or PBN (Portable Bridge Notation) file", Mode::Open, s.scores.recent.first().cloned().unwrap_or_else(|| dir.clone()), vec!["bdl", "pbn"], places(&paths::older_log_dirs())),
        FB_IMPORT_TO => {
            let src = s.cx.conv_src.clone().unwrap_or_else(|| dir.join("board-log.bdl"));
            ("Import: save it in the game's own format (.sgw)", Mode::Save, free_name(&src.with_extension("sgw")), vec!["sgw"], places(&[]))
        }
        FB_EXPORT => {
            let start = s.log.as_ref().map(|l| l.file.clone()).filter(|p| p.exists()).or_else(|| prefs::log_dir(s).filter(|d| d.is_dir())).unwrap_or_else(|| dir.clone());
            ("Export a board log: choose the log (the current one is picked)", Mode::Open, start, vec!["sgw", "bdl", "pbn"], places(&paths::older_log_dirs()))
        }
        FB_EXPORT_TO => {
            let src = s.cx.conv_src.clone().unwrap_or_else(|| dir.join("board-log.sgw"));
            let ext = if Format::of_path(&src) == Some(Format::Pbn) { "bdl" } else { "pbn" };
            ("Export: type a name ending in .pbn or .bdl", Mode::Save, free_name(&src.with_extension(ext)), vec![ext, if ext == "pbn" { "bdl" } else { "pbn" }], places(&[]))
        }
        FB_SAVE_DEALS => {
            let _ = std::fs::create_dir_all(&dir);
            let mut n = 1;
            while dir.join(format!("deals-{n:03}.pbn")).exists() {
                n += 1;
            }
            ("Save Deals", Mode::Save, dir.join(format!("deals-{n:03}.pbn")), vec!["pbn"], places(&[]))
        }
        _ => {
            let start = prefs::log_dir(s).filter(|d| d.is_dir()).unwrap_or_else(|| dir.clone());
            let mut earlier = paths::older_log_dirs();
            earlier.retain(|d| d.is_dir());
            ("Previous Log Files", Mode::Open, start, vec!["sgw", "bdl", "pbn"], places(&earlier))
        }
    }
}

pub fn chosen(s: &mut State, kind: u8, path: &Path) -> Result<(), String> {
    match kind {
        FB_OPEN_DEALS => {
            let deals = crate::dealfile::read_file(path)?;
            if deals.is_empty() {
                return Err(format!("{} holds no playable deals (four 13-card hands).", path.display()));
            }
            s.cx.pending = Some(Action::OpenDeals(path.to_path_buf()));
        }
        FB_LIN_DB => crate::u13_lin::load_database(s, path)?,
        FB_CMP_LOAD => crate::variations::load_into(s, path)?,
        FB_ANALOG => {
            let dir = path.parent().ok_or("Choose the session.txt inside the folder of pictures.")?;
            if !dir.join("frames").is_dir() {
                return Err(format!("{} has no frames folder of pictures.", dir.display()));
            }
            s.cx.pending = Some(Action::Analog(dir.to_path_buf()));
        }
        FB_IMPORT | FB_EXPORT => {
            let f = biq_core::sgw::read_file(path).map_err(|e| format!("This file could not be read as a board log. {}", plain(&e)))?;
            if f.boards.is_empty() {
                return Err(format!("{} holds no boards.", name_of(path)));
            }
            s.cx.conv_src = Some(path.to_path_buf());
            s.cx.pending = Some(Action::Browse(if kind == FB_IMPORT { FB_IMPORT_TO } else { FB_EXPORT_TO }));
        }
        FB_IMPORT_TO | FB_EXPORT_TO => {
            let src = s.cx.conv_src.clone().ok_or("Choose the file to convert first.")?;
            let to = Format::of_path(path);
            let ok = if kind == FB_IMPORT_TO { to == Some(Format::Sgw) } else { matches!(to, Some(Format::Bdl | Format::Pbn)) };
            if !ok {
                return Err(if kind == FB_IMPORT_TO { "Type a name ending in .sgw.".into() } else { "Type a name ending in .pbn or .bdl.".into() });
            }
            let n = biq_core::sgw::convert_file(&src, path, true).map_err(|e| format!("Nothing was written. {}", plain(&e)))?;
            let what = format!("{n} board{} from {} written to {}", if n == 1 { "" } else { "s" }, name_of(&src), path.display());
            s.note.status = format!("{}: {what}", if kind == FB_IMPORT_TO { "Imported" } else { "Exported" });
            s.cx.conv_src = None;
            s.cx.pending = Some(if kind == FB_IMPORT_TO {
                let open = if s.net.is_none() { "\n\n\"Open it\" plays its deals, from the first board." } else { "" };
                Action::Done("Import".into(), format!("Imported: {what}, in the game's own format (.sgw).{open}"), s.net.is_none().then(|| path.to_path_buf()))
            } else {
                Action::Done("Export".into(), format!("Exported: {what}."), None)
            });
        }
        FB_SAVE_DEALS => {
            if crate::table_aids::board_on(s) {
                return Err(crate::table_aids::AFTER_BOARD.into());
            }
            let g = s.game.as_ref().ok_or("There is no deal to save.")?;
            let text = board_log::pbn_entry(&g.board, &g.original);
            let mut p = path.to_path_buf();
            if p.extension().is_none() {
                p.set_extension("pbn");
            }
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            }
            std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
            s.note.status = format!("Saved: {}", p.display());
        }
        _ => {
            let bytes = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            s.cx.pending = Some(Action::Text(format!("Log file: {}", path.display()), String::from_utf8_lossy(&bytes).into_owned()));
        }
    }
    Ok(())
}

pub fn free_name(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let (stem, ext) = (p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), p.extension().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
    (2..1000).map(|n| p.with_file_name(format!("{stem}-{n}.{ext}"))).find(|q| !q.exists()).unwrap_or_else(|| p.to_path_buf())
}

fn name_of(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}

fn plain(e: &str) -> String {
    let e = e.replace(" (use --force to replace it)", " already.");
    let mut c = e.chars();
    let e = match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => e,
    };
    if e.ends_with('.') { e } else { format!("{e}.") }
}

fn blank() -> PrefRow {
    PrefRow { kind: 0, label: "".into(), on: false, options: ModelRc::new(VecModel::from(Vec::<SharedString>::new())), index: 0, text: "".into(), enabled: true }
}

pub fn repeat_rows(s: &State) -> Vec<PrefRow> {
    let Some(r) = s.cx.rp.as_ref() else { return vec![] };
    let can_play = s.game.as_ref().map(|g| g.contract.is_some()).unwrap_or(false);
    let t = |l: &str| PrefRow { label: l.into(), ..blank() };
    let radio = |l: &str, on: bool, en: bool| PrefRow { kind: 4, label: l.into(), on, enabled: en, ..blank() };
    vec![
        t("Start with"),
        radio("Start with auction", !r.start_play, true),
        radio("Start with play (same contract)", r.start_play, can_play),
        t("Repeat"),
        radio("by user", r.by == 0, true),
        radio("by computer: stepwise", r.by == 1, true),
        radio("by computer: automatic (Autoplay)", r.by == 2, true),
        t("Scoring table"),
        radio("The repeated deal is entered as a new line", r.entry == 0, true),
        radio("The repeated deal replaces this board's line", r.entry == 1, true),
        radio("The repeated deal is not entered", r.entry == 2, true),
    ]
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RealCards {
    pub board: Option<i64>,
    pub shown: Option<u64>,
}

pub fn real_cards_guard(s: &mut State) {
    let Some(r) = s.real.as_ref() else { return };
    if s.game.is_none() || r.shown == Some(s.epoch) {
        return;
    }
    s.rooms.cancel();
    s.reset_board();
    s.game = None;
    s.note.status = real_cards_text(s.real.as_ref()).replace('\n', " ");
}

pub fn real_cards_text(r: Option<&RealCards>) -> String {
    match r.and_then(|r| r.board) {
        Some(n) => format!("Board {n} is played with real cards at the table.\nThe auction and the tricks go in the camera window; the computer deals no cards here."),
        None => "Real cards at the table: the computer deals no cards here.\nSet up the camera, then press Start board in the camera window.".into(),
    }
}

pub fn real_cards_push(w: &MainWindow, s: &State) {
    if s.real.is_some() && s.game.is_none() {
        w.set_phase("real".into());
        w.set_real_text(real_cards_text(s.real.as_ref()).into());
    } else {
        w.set_real_text("".into());
    }
}

pub fn push(w: &MainWindow, s: &State) {
    w.set_rp_open(s.cx.rp.is_some());
    if s.cx.rp.is_some() {
        w.set_rp_rows(ModelRc::new(VecModel::from(repeat_rows(s))));
    }
    w.set_chat_open(!s.cx.chat_hidden && s.net.is_some());
    w.set_chat_room(s.net.is_some());
    w.set_chat_lines(SharedString::from(s.cx.chat.text().as_str()));
}

