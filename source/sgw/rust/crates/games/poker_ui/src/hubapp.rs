// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Duration;

use iq_sgwplay::browser::Browser;
use iq_sgwplay::lobby::{LobbyModel, LobbyView};
use iq_sgwplay::seats::{Plan, Rules};
use poker::logic::DecisionJournal;
use poker::net::client::{Client, ClientEvent};
use poker::net::server::Server;
use poker::savegame;
use poker::trainers::{self, ClassStat, Mindset};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::hub::{self, html_plain, Hub, HubView, Kind};
use crate::{App, HubBlock, HubCol, HubBtn, HubSlider, LetterBoardData, LobbyData, LobbyRow, MainWindow, SetupData, SetupRowData};

pub const DEFAULT_PORT: i64 = 7778;

pub fn rules() -> Rules {
    let names: Vec<String> = (1..=6).map(|i| format!("Seat {i}")).collect();
    let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let mut r = Rules::new("pokeriq", "Poker", &refs, DEFAULT_PORT);
    r.max_here = 4;
    r.host_seat_fixed = true;
    r.computer_count = true;
    r.layout = "either".into();
    r.one_device_per_seat = true;
    iq_sgwplay::seats::require_names(r)
}

fn build_id() -> String {
    iq_common::release::version()
}

fn now_iso() -> String {
    savegame::local_iso_now()
}

impl App {
    pub fn open_hub(&mut self, id: usize) {
        let hero = self.sess.window().g.players[0].name.clone();
        let bankroll = self.sess.window().bankroll;
        let hub = match id {
            140 => Hub::akq(),
            141 => Hub::jam(self.sess.rng_mut()),
            142 => Hub::indiff(),
            143 => Hub::mtt(self.sess.rng_mut()),
            150 => Hub::variance(bankroll),
            151 => {
                let w = self.sess.window();
                let stats: Vec<(String, ClassStat)> = w
                    .ctx
                    .history
                    .history_of(&hero)
                    .map(|h| {
                        h.iter()
                            .map(|(k, c)| (k.clone(), ClassStat { hands_seen: c.seen, hands_played: c.played, hands_won: c.won, hands_lost: c.lost, net_cash: poker::pystats::Num::I(c.net_cash) }))
                            .collect()
                    })
                    .unwrap_or_default();
                Hub::doc("bb/100 by starting hand", hub::doc_hand_class(&stats, w.session.bb_amount), true)
            }
            152 => Hub::mindset(Mindset::initial_emotion(&self.sess.window().session)),
            153 => Hub::doc("Calibration score", hub::doc_calibration(&self.journal), false),
            154 => Hub::doc("Range Narrowing", hub::doc_range(&self.sess.window().action_history), false),
            155 => Hub::doc("Tilt Anatomy", hub::doc_tilt(&self.sess.window().session), false),
            130 => Hub::doc("Help - Poker", hub::doc_help(&self.key_table()), false),
            131 => Hub::plain(
                "About Poker",
                &format!("{}\n\nSession logs (poker_log_*.txt) are kept in:\n{}", poker::helptext::about_rust(&iq_common::about::version_line(env!("CARGO_PKG_VERSION"))), crate::session::log_dir().display()),
            ),
            101 | 102 => {
                let w = self.sess.window();
                let home = self.files_dir.as_ref().map_or_else(|| iq_common::files::ensure_player_dir("Poker").display().to_string(), |d| d.display().to_string());
                let path = if id == 101 { format!("{home}/pokerIQ_game_{}hands_{}.json", w.g.hand_number, now_iso().replace(['-', ':', 'T'], "")) } else { format!("{home}/") };
                let mut hub = Hub::file(id == 101, path.clone());
                if self.net_note_active() {
                    self.hub_file(&mut hub);
                } else {
                    use iq_common::files::{FileBrowser, Mode, home_dir, places_with_earlier};
                    let dir = std::path::PathBuf::from(&home);
                    let earlier: Vec<_> = home_dir().into_iter().collect();
                    let pl = places_with_earlier(home_dir().as_deref(), Some(("Poker games", &dir)), &earlier, &self.recent_dirs);
                    self.fb = Some(if id == 101 {
                        FileBrowser::new(Mode::Save, "Save game", std::path::Path::new(&path), &["json"], pl)
                    } else {
                        FileBrowser::new(Mode::Open, "Load game", &dir, &["json"], pl)
                    });
                    self.fb_dirty = true;
                }
                hub
            }
            103 => {
                if let Some(g) = self.guest.as_ref().filter(|g| g.my_seat().is_some()) {
                    let my = g.my_seat().unwrap_or(0);
                    Hub::buy(g.t.view.seats[my].stack, g.t.view.blind_level, g.t.view.in_hand)
                } else {
                    let w = self.sess.window();
                    Hub::buy(w.g.players[0].stack, w.g.blind_level, w.hand_in_progress)
                }
            }
            _ => return,
        };
        self.hub = Some(hub);
    }

    pub fn fb_event(&mut self, ev: iq_common::files::Event) {
        use iq_common::files::Outcome;
        let Some(b) = self.fb.as_mut() else { return };
        self.fb_dirty = true;
        if let Outcome::Chosen(p) = b.handle(ev) {
            if let Some(d) = p.parent() {
                iq_common::files::remember_recent(&mut self.recent_dirs, d, 6);
            }
            self.fb = None;
            self.hub_set_path(&p.display().to_string());
            self.hub_button(0);
        }
    }

    pub fn fb_cancel(&mut self) {
        self.fb = None;
        self.fb_dirty = true;
        self.hub = None;
    }

    fn hub_body(&self, k: &Kind) -> String {
        match k {
            Kind::Variance { bankroll } => html_plain(&trainers::variance_body(&self.sess.window().session, *bankroll as f64)),
            Kind::Mindset { .. } => html_plain(&Mindset::body(&self.journal, &self.sess.window().session)),
            Kind::Chat { .. } => {
                if self.chat.is_empty() {
                    "Nothing said yet. Type a line and press Send; everyone at the table sees it.".to_string()
                } else {
                    self.chat.join("\n")
                }
            }
            _ => String::new(),
        }
    }

    pub fn hub_view(&self) -> Option<HubView> {
        self.hub.as_ref().map(|h| h.view(&|k| self.hub_body(k)))
    }

    pub fn hub_button(&mut self, i: usize) {
        let instant = self.think_ms == 0;
        let Some(mut h) = self.hub.take() else { return };
        if let Kind::Chat { input } = &mut h.kind {
            let text = std::mem::take(input);
            self.chat_send(&text);
        } else if matches!(h.kind, Kind::File { .. }) {
            self.hub_file(&mut h);
        } else {
            h.button(i, self.sess.rng_mut(), instant);
        }
        self.hub = Some(h);
    }

    fn hub_file(&mut self, h: &mut Hub) {
        let Kind::File { save, path } = &h.kind else { return };
        let (save, path) = (*save, path.clone());
        if self.net_note_active() {
            h.note = if save {
                "Save / Load isn't supported during a network session. Disconnect first if you want to snapshot a hand.".into()
            } else {
                "Save / Load isn't supported during a network session. Disconnect first.".into()
            };
            return;
        }
        if save {
            let hms = now_iso()[11..].to_string();
            savegame::archive_finished_hand(self.sess.window(), &mut self.saved_hands, self.archive_floor, &hms);
            self.attach_analyses();
            let payload = savegame::build(self.sess.window(), &self.saved_hands, &now_iso());
            h.note = match std::fs::write(&path, savegame::dumps_indent2(&payload)) {
                Ok(()) => format!("Game saved ({} hands, plus the table state to resume from) to:\n{path}", self.saved_hands.len()),
                Err(e) => format!("Couldn't write the save file:\n{e}"),
            };
        } else {
            h.note = match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<serde_json::Value>(&t).map_err(|e| e.to_string())) {
                Err(e) => format!("Couldn't read the save file:\n{e}"),
                Ok(p) => match savegame::apply(self.sess.window_mut(), &p) {
                    Ok(hands) => {
                        self.saved_hands = hands;
                        self.archive_floor = self.sess.window().g.hand_number;
                        self.dealt_any = false;
                        self.in_hand = false;
                        format!("Loaded game from:\n{path}\n\nClick 'New Hand' to start the next hand from this state.")
                    }
                    Err(e) => format!("Save file looks corrupted ({e}). The game state may be partially loaded — start a new hand to recover."),
                },
            };
        }
    }

    pub fn hub_slider(&mut self, i: usize, v: i64) {
        if let Some(h) = self.hub.as_mut() {
            h.slider(i, v);
        }
    }

    pub fn hub_spin_changed(&mut self, v: i64) {
        if let Some(h) = self.hub.as_mut() {
            h.set_spin(v);
        }
    }

    pub fn hub_spin_pressed(&mut self) {
        let Some(mut h) = self.hub.take() else { return };
        match &h.kind {
            Kind::Variance { bankroll } => {
                self.sess.window_mut().bankroll = *bankroll;
                if let Some(s) = self.settings.as_mut() {
                    s.data.bankroll = *bankroll;
                    let _ = s.save();
                }
            }
            Kind::Mindset { emo, .. } => Mindset::log_emotion(&mut self.sess.window_mut().session, *emo),
            Kind::Buy { amount, wait: false, rebuy: true, .. } => {
                self.answer_rebuy(*amount);
                return;
            }
            Kind::Buy { amount, wait: false, .. } => {
                if let Some(t) = self.buy_chips(*amount) {
                    h.note = t;
                }
            }
            _ => {}
        }
        self.hub = Some(h);
    }

    pub fn hub_note_pressed(&mut self, text: &str) {
        if let Some(h) = self.hub.as_mut() {
            if let Kind::Mindset { note, .. } = &mut h.kind {
                if Mindset::save_note(&mut self.journal, text) {
                    note.clear();
                }
            }
        }
    }

    pub fn hub_set_path(&mut self, p: &str) {
        match self.hub.as_mut() {
            Some(Hub { kind: Kind::File { path, .. }, .. }) => *path = p.to_string(),
            Some(Hub { kind: Kind::Chat { input }, .. }) => *input = p.to_string(),
            _ => {}
        }
    }

    pub fn hub_next(&mut self) {
        if let Some(mut h) = self.hub.take() {
            h.next_scenario(self.sess.rng_mut());
            self.hub = Some(h);
        }
    }

    pub fn open_lobby(&mut self, mode: Option<&str>) {
        if self.net_note_active() && mode.is_none() {
            return;
        }
        let name = self.sess.window().g.players[0].name.clone();
        let name: String = if name.starts_with("Hero") || name == "Host" { std::env::var("SGW_NAME").unwrap_or_else(|_| "Hero".into()) } else { name };
        let mut m = LobbyModel::new(rules(), None, &name.chars().take(12).collect::<String>(), self.pad_list.clone(), iq_sgwplay::screens::labels().len() as i64).with_setup();
        if let Some(k) = mode {
            m.set_mode_key(k);
        }
        self.lobby_browser = Some(if self.lan_beacon { Browser::new(Some("pokeriq")) } else { Browser::silent(Some("pokeriq")) });
        self.lobby = Some(m);
    }

    fn buy_chips(&mut self, amount: i64) -> Option<String> {
        if let Some(g) = self.guest.as_mut().filter(|g| g.my_seat().is_some()) {
            if g.t.view.in_hand || amount <= 0 {
                return None;
            }
            let my = g.my_seat().unwrap_or(0);
            let amount = amount.min(1_000_000);
            let name = g.t.view.seats[my].name.clone();
            g.t.view.seats[my].stack += amount;
            let stack = g.t.view.seats[my].stack;
            g.client.send_chat(&format!("[buy-in] {name} bought ${amount} more \u{2014} please mirror on the host side."));
            self.guest_refresh();
            return Some(format!("Added ${amount} to {name}.\nNew stack: ${stack}"));
        }
        self.sess.buy(amount)
    }

    pub fn sess_engine(&self) -> bool {
        self.sess.window().engine_bots
    }

    pub fn start_child(&mut self, role: iq_sgwplay::local::ChildRole) {
        self.start_added(role, iq_sgwplay::local::added_in_room());
    }

    pub fn start_added(&mut self, role: iq_sgwplay::local::ChildRole, room: bool) {
        let mut plan = iq_sgwplay::seats::Plan::new("pokeriq", "join", vec![]);
        plan.address = format!("{}:{}", role.host, role.port);
        plan.password = role.password.clone();
        plan.name = role.name.clone();
        plan.colour = role.colour.clone();
        self.fullscreen_wanted = Some(role.screen);
        self.win_mode.tile = Some(iq_sgwplay::windows_here::Tile::from_env().unwrap_or_else(|| iq_sgwplay::windows_here::Tile::pair(1)));
        self.pad_owners = iq_pad::seat::PadOwners::copy(&role.pad);
        if let Some(d) = self.pad.as_mut() {
            d.seat = role.seat.max(0);
            d.host = false;
            d.colour = iq_ui::pad::rgb(iq_sgwplay::lobby::SEAT_COLOURS[(role.seat.max(0) as usize) % iq_sgwplay::lobby::SEAT_COLOURS.len()]);
            if !role.name.is_empty() {
                d.label = role.name.clone();
            }
        }
        self.child = (!room).then_some(role);
        self.apply_plan(&plan);
    }

    pub fn start_plan(&mut self) {
        if let Some(plan) = iq_sgwplay::seats::plan_from_env() {
            self.apply_plan(&plan);
        } else if std::env::var("SGW_LOBBY").is_ok_and(|v| !v.is_empty()) {
            self.open_lobby(None);
        }
    }

    pub fn sess_server_running(&self) -> bool {
        self.sess.server().is_running()
    }
    pub fn wire_log(&mut self, on: bool) -> Vec<(String, String)> {
        let s = &mut self.sess.host_mut().server;
        s.record_wire = on;
        s.wire.clone()
    }

    pub fn net_host(&self) -> &poker::net::host::Host {
        self.sess.host()
    }
    pub fn net_host_mut(&mut self) -> &mut poker::net::host::Host {
        self.sess.host_mut()
    }

    pub fn wire_seat(&self, id: &str) -> Option<usize> {
        self.sess.server().seat_of_client(id)
    }

    pub fn sess_server_port(&self) -> u16 {
        self.sess.server().port
    }
    pub fn sess_server_seats(&self) -> usize {
        self.sess.server().num_seats
    }
    pub fn sess_active(&self, i: usize) -> bool {
        self.sess.window().g.players.get(i).is_some_and(|p| p.active)
    }
    pub fn sess_name(&self, i: usize) -> String {
        self.sess.window().g.players.get(i).map(|p| p.name.clone()).unwrap_or_default()
    }

    pub fn chat_send(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        if let Some(g) = self.guest.as_mut().filter(|g| g.my_seat().is_some()) {
            g.client.send_chat(text);
        } else if self.sess.server().is_running() {
            let me = self.sess.window().g.players[0].name.clone();
            self.sess.host_mut().send_chat(text);
            self.push_chat(&me, text);
        }
    }

    pub fn push_chat(&mut self, who: &str, text: &str) {
        self.chat.push(format!("{who}: {text}"));
        let n = self.chat.len();
        if n > 200 {
            self.chat.drain(..n - 200);
        }
    }

    pub fn open_chat(&mut self) {
        if self.net_note_active() {
            self.hub = Some(Hub::chat());
        }
    }

    pub fn net_note_active(&self) -> bool {
        self.sess.server().is_running() || self.guest.is_some()
    }

    pub fn close_lobby(&mut self) {
        self.lobby = None;
        self.lobby_browser = None;
    }

    pub fn lobby_finish(&mut self) {
        let plan = match self.lobby.as_mut() {
            Some(l) => match l.accepted.clone() {
                Some(p) => Ok(p),
                None => l.accept(),
            },
            None => return,
        };
        if let Ok(p) = plan {
            if !self.lobby.as_mut().is_none_or(|l| l.check_join(&p)) {
                return;
            }
            self.close_lobby();
            self.apply_plan(&p);
        }
    }

    pub fn lobby_view(&self) -> Option<LobbyView> {
        self.lobby.as_ref().map(|l| l.view())
    }

    pub fn net_lost_text(&self) -> String {
        match self.guest.as_ref() {
            Some(g) if g.ended.is_some() => g.ended.clone().unwrap_or_default(),
            Some(g) if g.lost.is_some() => {
                let tries = g.lost.as_ref().map_or(0, |l| l.tries);
                if tries > 1 { format!("{LOST_WORDS} (attempt {tries})") } else { LOST_WORDS.to_string() }
            }
            _ => String::new(),
        }
    }

    pub fn reconnect_now(&mut self) {
        if let Some(g) = self.guest.as_mut() {
            if let Some((h, p)) = g.rejoin.clone() {
                g.try_back(&h, p, true);
            }
        }
    }

    pub fn answer_rebuy(&mut self, amount: i64) {
        self.rebuy_asked = false;
        if let Some(g) = self.guest.as_mut().filter(|g| g.my_seat().is_some()) {
            g.client.send(&poker::net::protocol::make_rebuy(amount.max(0)));
            self.message = if amount > 0 { format!("You asked for ${amount} more chips.") } else { "You sit out until you buy chips.".into() };
            return;
        }
        if let Some(t) = self.sess.host_mut().rebuy(crate::session::HERO, amount) {
            self.message = t;
            self.snap = self.sess_snap();
        }
    }

    pub fn hub_close(&mut self) {
        if self.hub.take().is_some_and(|h| h.is_rebuy()) {
            self.answer_rebuy(0);
        }
    }

    pub fn drop_host_connection(&mut self) {
        if let Some(g) = self.guest.as_mut() {
            g.client.drop_connection();
            g.lose();
            self.message = LOST_WORDS.into();
        }
    }

    pub fn leave_network(&mut self) {
        self.add_target = None;
        self.added_devices.clear();
        if !self.started_copies.is_empty() {
            self.fullscreen_wanted = Some(-1);
            self.win_mode.tile = None;
            self.started_copies.clear();
        }
        self.pad_owners.reset();
        for mut c in std::mem::take(&mut self.copies) {
            let _ = c.kill();
            let _ = c.wait();
        }
        self.clear_local_players();
        self.sess.host_mut().server.stop();
        if let Some(mut b) = self.beacon.take() {
            b.stop();
        }
        let saved = if self.guest.is_some() { self.new_match() } else { None };
        if let Some(mut g) = self.guest.take() {
            g.client.disconnect();
            self.snap = self.sess_snap();
            self.in_hand = false;
            self.dealt_any = false;
            self.positions = vec![""; 6];
        }
        self.sess.host_mut().w.network_seats.clear();
        let h = self.sess.host_mut();
        for s in std::mem::take(&mut h.w.open_seats) {
            if let (Some((n, _)), Some(p)) = (h.original.get(s).cloned(), h.w.g.players.get_mut(s)) {
                p.name = n;
            }
        }
        self.room = None;
        self.player_name.clear();
        self.seat_colour.clear();
        self.table_colours.clear();
        self.message = match saved {
            Some(m) => format!("Disconnected. {m}"),
            None => "Disconnected.".into(),
        };
    }

    pub fn apply_plan(&mut self, plan: &Plan) {
        self.leave_network();
        if plan.mode == "join" {
            let (host, port) = iq_sgwplay::discovery::parse_address(&plan.address, DEFAULT_PORT);
            let (Some(h), Some(p)) = (host, port) else {
                self.message = "That address is not one I can read: host, or host:port.".into();
                return;
            };
            let name: String = if plan.name.is_empty() { "Guest".into() } else { plan.name.chars().take(12).collect() };
            self.host_device = plan.main_seat().or(plan.seats.first()).map(|s| s.device.clone()).unwrap_or_default();
            let (pn, pc) = (name.clone(), plan.colour.clone());
            let mut c = Client::new(&name, &build_id(), &plan.password);
            c.token = format!("{}:{}", iq_sgwplay::me::token(), name);
            eprintln!("poker: joining the table at {h}:{p} (lobby address {:?})", plan.address);
            match c.connect(&h, p as u16, 10_000) {
                Ok(()) => {
                    let personas: Vec<String> = poker::bots::make_random_bot_lineup(&mut poker::rng::PyRandom::new(guest_seed())).into_iter().map(|(n, _)| n.to_string()).collect();
                    let mut pers = vec![name.clone()];
                    pers.extend(personas);
                    let saved = self.new_match();
                    let mut g = crate::guest::GuestSide::new(c, pers);
                    g.rejoin = Some((h.clone(), p as u16));
                    g.join_name = name.clone();
                    g.join_pw = plan.password.clone();
                    self.guest = Some(g);
                    self.add_target = Some((h.clone(), p, plan.password.clone()));
                    self.player_name = pn;
                    self.seat_colour = pc;
                    self.message = format!("Joining {h}:{p} ...");
                    if let Some(m) = saved {
                        self.message = format!("{} {m}", self.message);
                    }
                    self.join_locals(&plan.extra, &h, p, &plan.password);
                }
                Err(e) => {
                    eprintln!("poker: the join to {h}:{p} failed: {e}");
                    self.message = join_failed(&h, p, &e);
                    if self.child.is_none() && !self.pad_owners.exclusive() {
                        self.open_lobby(Some("join"));
                    }
                    let why = iq_lobby::join_failed(&format!("{h}:{p}"), &e);
                    if let Some(l) = self.lobby.as_mut() {
                        if !plan.name.trim().is_empty() {
                            l.set_row_name(0, &plan.name);
                        }
                        l.set_address(&plan.address);
                        l.join_failed(&why);
                        l.set_join_password(&plan.password);
                    }
                }
            }
            return;
        }
        let mut plan = plan.seated();
        for s in plan.seats.iter_mut() {
            s.device = iq_pad::seat::local_id(&mut *self.pad_source, &s.device);
        }
        if let Some(s) = plan.seats.iter().find(|s| s.kind == "here") {
            iq_sgwplay::sound::route_here(&s.sound);
        }
        if let Some(pos) = plan.seats.iter().position(|s| s.kind == "here") {
            let main = plan.seats.remove(pos);
            plan.seats.insert(0, main);
            for (i, s) in plan.seats.iter_mut().enumerate() {
                s.index = i as i64;
            }
        }
        let local_only = plan.mode == "local";
        let others_here = plan.seats.iter().skip(1).any(|s| s.kind == "here");
        let net = plan.seats.iter().any(|s| s.kind == "net");
        if local_only && !others_here && !net {
            let me: String = plan.seats.first().map(|s| s.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "You".into()).chars().take(12).collect();
            self.sess.window_mut().g.players[0].name = me;
            self.message = String::new();
            self.set_table_seats(plan.seats.len());
            return;
        }
        let host_name: String = plan.seats.first().map(|s| s.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| if plan.name.is_empty() { "Hero".into() } else { plan.name.clone() }).chars().take(12).collect();
        let password = if local_only {
            let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
            format!("{:016x}", n as u64)
        } else {
            plan.password.clone()
        };
        let mut server = Server::new(&format!("{host_name}'s table"), plan.seats.len().clamp(2, 6), 0, &host_name, &build_id(), &password);
        let port = if local_only { 0 } else if plan.port > 0 { plan.port as u16 } else { DEFAULT_PORT as u16 };
        if let Err(e) = server.start(port, if local_only { Some("127.0.0.1") } else { None }) {
            self.message = format!("Could not open the table: {e}");
            return;
        }
        let shared = (self.shared_screen || plan.share_screen) && local_only;
        let ai: Vec<usize> = plan.seats.iter().filter(|s| s.kind == "ai" || (shared && s.kind == "here" && s.index != 0)).map(|s| s.index as usize).collect();
        server.close_seats(&ai);
        let port = server.port;
        self.add_target = (!local_only).then(|| ("127.0.0.1".to_string(), port as i64, password.clone()));
        self.player_name = host_name.clone();
        self.seat_colour = plan.seats.first().map(|s| s.colour.clone()).unwrap_or_default();
        let here_colours: Vec<String> = plan.seats.iter().filter(|s| s.kind == "here" && !s.colour.is_empty()).map(|s| s.colour.clone()).collect();
        if !local_only && self.lan_beacon {
            let mut dests = iq_sgwplay::beacon::broadcast_addresses(&[]);
            dests.dedup();
            let n = plan.seats.len() as i64;
            let colours = here_colours.clone();
            let locked = !iq_sgwplay::joinauth::clean(&password).is_empty();
            let info: Box<dyn Fn() -> serde_json::Map<String, serde_json::Value> + Send> = Box::new(move || {
                let mut m = serde_json::Map::new();
                m.insert("max_players".into(), serde_json::json!(n));
                if locked {
                    m.insert("locked".into(), serde_json::json!(true));
                }
                if !colours.is_empty() {
                    m.insert("colours".into(), serde_json::json!(colours));
                }
                m
            });
            self.beacon = iq_sgwplay::beacon::Beacon::start("pokeriq", &host_name, port as i64, Some(info), dests, iq_sgwplay::beacon::PORT, Duration::from_secs(1)).ok();
        }
        self.sess.host_mut().attach_server(server);
        let open: Vec<usize> = plan.seats.iter().filter(|s| s.kind == "net").map(|s| s.index as usize).collect();
        let w = self.sess.window_mut();
        w.open_seats = open;
        w.mark_open_seats();
        self.sess.window_mut().g.players[0].name = plan.seats.first().map(|s| s.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "You".into()).chars().take(12).collect();
        let others: Vec<iq_sgwplay::seats::Seat> = plan.seats.iter().skip(1).filter(|s| s.kind == "here").cloned().collect();
        self.host_device = plan.seats.first().map(|s| s.device.clone()).unwrap_or_default();
        if !self.seat_colour.is_empty() {
            self.table_colours.insert(0, self.seat_colour.clone());
        }
        if shared {
            for s in &others {
                if !s.colour.is_empty() {
                    self.table_colours.insert(s.index as usize, s.colour.clone());
                }
            }
            let locals: Vec<(usize, String, String)> = others
                .iter()
                .map(|s| (s.index as usize, s.device.clone(), if s.name.is_empty() { format!("Player {}", s.index + 1) } else { s.name.chars().take(12).collect() }))
                .collect();
            self.set_local_players(locals);
        }
        let others: Vec<iq_sgwplay::seats::Seat> = if shared { vec![] } else { others };
        let main_screen = plan.seats.first().map_or(0, |s| s.screen);
        let places = iq_sgwplay::windows_here::tiles_for(main_screen, &others.iter().map(|s| (s.index, s.screen)).collect::<Vec<_>>());
        self.win_mode.tile = iq_sgwplay::windows_here::main_tile(&places);
        let mut failed: Vec<String> = vec![];
        for s in &others {
            self.started_copies.push((s.index, s.screen));
            self.pad_owners.give(&s.device);
            let mut s = s.clone();
            s.device = iq_pad::seat::stable_id(&mut *self.pad_source, &s.device);
            let env = iq_sgwplay::windows_here::copy_env(&places, &s, "127.0.0.1", port as i64, &password);
            if self.spawn_children {
                match iq_sgwplay::local::spawn_copy("poker", &env) {
                    Ok(c) => self.copies.push(c),
                    Err(e) => failed.push(format!("Could not start the window of seat {}: {e}", s.index + 1)),
                }
            }
            self.added_envs.push(env);
        }
        if !others.is_empty() {
            self.fullscreen_wanted = plan.seats.first().map(|s| s.screen);
            self.pad_owners.set_seat(plan.seats.first().map_or("", |s| s.device.as_str()));
        }
        self.message = if !failed.is_empty() {
            failed.join("\n")
        } else if local_only && shared {
            "Everyone here plays at this window. Deal when you are ready.".into()
        } else if local_only {
            let n = others.len();
            format!("{n} more player{} here get{} a window of their own. Deal when everyone is seated.", if n == 1 { "" } else { "s" }, if n == 1 { "s" } else { "" })
        } else {
            format!("Hosting {host_name}'s table on port {port}. Start Game deals when everyone is seated.")
        };
        if !local_only {
            let addresses = if self.spawn_children { iq_sgwplay::browser::room_addresses() } else { vec![] };
            self.open_host_room(&host_name, port, addresses);
        }
        if !self.in_hand {
            self.snap = self.sess_snap();
        }
    }

    pub fn pump_net(&mut self) -> bool {
        let mut changed = false;
        let vote_before = self.vote_banner();
        if self.guest.is_some() {
            changed |= self.pump_guest();
        }
        for (s, who) in std::mem::take(&mut self.sess.host_mut().left) {
            let open = self.sess.window().open_seats.contains(&s);
            let note = if open {
                format!("{who} left the table. Seat {} is open again for a player to join.", s + 1)
            } else {
                format!("{who} left the table. The computer plays Seat {} again.", s + 1)
            };
            self.push_chat("Table", &note);
            self.message = note;
            let row = self.room_seats.iter().position(|x| *x == s);
            if let Some(r) = self.room.as_mut().filter(|r| r.is_host) {
                r.left(row, &format!("{who} left"));
            }
            if !self.in_hand {
                self.snap = self.sess_snap();
            }
            changed = true;
        }
        for why in std::mem::take(&mut self.sess.host_mut().refused) {
            self.push_chat("Table", &why);
            self.message = why.clone();
            if let Some(r) = self.room.as_mut().filter(|r| r.is_host) {
                r.left(None, &why);
            }
            changed = true;
        }
        changed |= self.settle_colours();
        let said = std::mem::take(&mut self.sess.host_mut().chat_in);
        for (who, text) in said {
            self.push_chat(&who, &text);
            changed = true;
        }
        let room_before = self.room_view();
        self.room_sync();
        self.sync_beacon();
        changed |= self.room_view() != room_before;
        if self.sess.server().is_running() {
            let before = self.sess.window().g.hand_number;
            if let Some(ev) = self.sess.pump() {
                self.apply(ev);
                if self.sess.window().g.hand_number != before && self.snap.dealt {
                    self.begin_hand_bookkeeping();
                    self.positions = crate::positions(&self.snap);
                }
                changed = true;
            }
        }
        changed |= self.vote_banner() != vote_before;
        self.update_aid_board();
        if self.guest.is_none() && self.sess.server().is_running() {
            let asked = self.sess.host().rebuy_wait.contains_key(&crate::session::HERO);
            if asked && !self.rebuy_asked {
                let (amount, secs) = (self.sess.host().rebuy_default, self.sess.host().rebuy_secs as i64);
                self.hub = Some(crate::hub::Hub::rebuy(amount, secs));
                self.rebuy_asked = true;
                changed = true;
            } else if !asked && self.rebuy_asked && self.hub.as_ref().is_some_and(|h| h.is_rebuy()) {
                self.hub = None;
                self.rebuy_asked = false;
                changed = true;
            }
        }
        let playing = self.in_hand || self.is_guest() || (self.sess.server().is_running() && !self.sess.window().network_seats.is_empty());
        self.awake.set(playing, "A game of Poker is being played");
        changed
    }
}

pub const LOST_WORDS: &str = "Disconnected from the host \u{2014} trying to reconnect.";

fn guest_seed() -> u128 {
    std::env::var("POKERIQ_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos()))
}

impl App {
    pub(crate) fn sess_snap(&self) -> crate::session::Snap {
        self.sess.idle_snap()
    }

    fn pump_guest(&mut self) -> bool {
        let mut changed = false;
        let want = self.child.as_ref().map(|c| c.seat).filter(|s| *s >= 0).map(|s| s as usize);
        let Some(g) = self.guest.as_mut() else { return false };
        let pick = |seats: &std::collections::BTreeMap<usize, Option<String>>| want.filter(|w| seats.get(w).is_some_and(|v| v.is_none())).or_else(|| seats.iter().find(|(_, v)| v.is_none()).map(|(k, _)| *k));
        let mut drop_guest = false;
        let mut note: Option<String> = None;
        if g.lost.is_none() && g.ended.is_none() && g.my_seat().is_some() && g.client.is_connected() && g.client.silent_ms() > crate::guest::SILENT_MS {
            g.client.drop_connection();
            g.lose();
            note = Some(LOST_WORDS.into());
        }
        if g.lost.is_some() {
            if let Some((h, p)) = g.rejoin.clone() {
                g.try_back(&h, p, false);
            }
            if g.lost.is_none() {
                note = g.ended.clone();
            }
        }
        let mut pw_refused: Option<(String, Option<(String, u16)>)> = None;
        let mut seat_taken = false;
        let mut hand_started = false;
        let mut hand_ended = false;
        let mut rebuy_offer: Option<(i64, i64)> = None;
        let mut new_game = false;
        let mut chat_in: Vec<(String, String)> = vec![];
        let mut seated = false;
        let mut colours: Option<poker::net::protocol::Msg> = None;
        let mut room: Option<poker::net::protocol::Msg> = None;
        let mut finished: Vec<poker::match_report::HandRecord> = vec![];
        let pdf_colours = self.table_colours.clone();
        let my_colour = self.seat_colour.clone();
        for e in g.client.poll() {
            changed = true;
            match e {
                ClientEvent::Connected(_) if g.client.my_seat.is_some() => {
                    note = Some("Back at the table: your seat was held for you.".into());
                }
                ClientEvent::Connected(n) => {
                    let free = pick(&g.client.seats);
                    match free {
                        Some(s) => g.client.request_seat(s),
                        None if g.client.seats.is_empty() => g.seat_pending = true,
                        None => note = Some("The table is full".into()),
                    }
                    if note.is_none() {
                        note = Some(format!("Connected to {n}"));
                    }
                }
                ClientEvent::Failed(why, _) if g.lost.is_some() => {
                    g.lost = None;
                    g.ended = Some(format!("Could not get back to the table: {why}"));
                    note = g.ended.clone();
                    break;
                }
                ClientEvent::Failed(why, _) => {
                    if iq_sgwplay::joinauth::is_password_refusal(&why) {
                        pw_refused = Some((why.clone(), g.rejoin.clone()));
                    }
                    note = Some(format!("Could not join: {why}"));
                    drop_guest = true;
                    break;
                }
                ClientEvent::Disconnected if g.ended.is_some() => break,
                ClientEvent::Disconnected if g.my_seat().is_some() => {
                    g.lose();
                    note = Some(LOST_WORDS.into());
                    break;
                }
                ClientEvent::Disconnected => {
                    note = Some("The host left the game.".into());
                    drop_guest = true;
                    break;
                }
                ClientEvent::Message(m) if m.ty == "DISCONNECT" => {
                    g.lost = None;
                    g.t.request = None;
                    g.ended = Some("The host left; the game ended.".into());
                    note = g.ended.clone();
                }
                ClientEvent::Message(m) => {
                    if m.ty == "HAND_START" || m.ty == "NEW_GAME" {
                        let me = g.my_seat();
                        let colour = |s: usize| {
                            let key = if Some(s) == me && !my_colour.is_empty() { my_colour.clone() } else { pdf_colours.get(&s).cloned().unwrap_or_default() };
                            iq_sgwplay::seats::colour_rgb(&key)
                        };
                        let name = me.and_then(|s| g.t.view.seats.get(s)).map(|s| s.name.clone()).unwrap_or_default();
                        let model = g.t.view.analyses.iter().filter(|a| a.get("player").and_then(|x| x.as_str()) == Some(name.as_str())).filter_map(|a| a.get("text").and_then(|x| x.as_str()).map(String::from)).collect::<Vec<_>>().join("\n");
                        finished.extend(poker::match_report::record_from_guest(&g.t, &colour, &model));
                    }
                    g.t.apply(&m);
                    if m.ty == "SEAT_LIST" && g.seat_pending {
                        g.seat_pending = false;
                        match pick(&g.client.seats) {
                            Some(s) => g.client.request_seat(s),
                            None => note = Some("The table is full".into()),
                        }
                    }
                    match m.ty.as_str() {
                        "SEAT_TAKEN" if g.my_seat().is_none() => {
                            let refused = m.int("seat_index", -1);
                            match g.client.seats.iter().find(|(k, v)| v.is_none() && **k as i64 != refused).map(|(k, _)| *k) {
                                Some(s) => g.client.request_seat(s),
                                None => g.seat_pending = true,
                            }
                        }
                        "SEAT_TAKEN" => seat_taken = true,
                        "SEAT_CONFIRM" if g.lost.is_some() => {
                            g.lost = None;
                            seated = true;
                            note = Some("Back at the table: your seat was held for you.".into());
                        }
                        "SEAT_CONFIRM" => {
                            seated = true;
                            note = Some(format!("You are in seat {}.", m.int("seat_index", 0) + 1));
                        }
                        "PLAYER_COLOURS" => colours = Some(m.clone()),
                        crate::room::ROOM_MSG => room = Some(m.clone()),
                        "HAND_START" => {
                            g.voted = false;
                            hand_started = true;
                        }
                        "HAND_END" => hand_ended = true,
                        "REBUY_OFFER" => rebuy_offer = Some((m.int("amount", 200), m.int("seconds", 60))),
                        "NEW_GAME" => {
                            g.voted = false;
                            new_game = true;
                            hand_ended = false;
                        }
                        "CHAT_MESSAGE" => chat_in.push((m.str("sender").unwrap_or("?").to_string(), m.str("text").unwrap_or("").to_string())),
                        "NEW_HAND_VOTES" => {
                            let (r, w) = (g.t.ready.clone(), g.t.waiting.clone());
                            if r.is_empty() && w.is_empty() {
                                g.voted = false;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        for r in finished {
            self.match_pdf.rec.upsert(r);
        }
        if let Some((amount, secs)) = rebuy_offer {
            self.hub = Some(crate::hub::Hub::rebuy(amount, secs));
            self.rebuy_asked = true;
        }
        if new_game && !drop_guest {
            let saved = self.new_match();
            let text = "The host started a new game: everyone is back to the starting stack.";
            note = Some(match saved {
                Some(m) => format!("{text} {m}"),
                None => text.to_string(),
            });
            self.dealt_any = false;
            self.pot_override = None;
            self.at_showdown = false;
            self.game_over = None;
            self.summary_open = false;
            self.positions = vec![""; 6];
        }
        for (who, text) in chat_in {
            self.push_chat(&who, &text);
        }
        if seated {
            self.guest_send_colour();
        }
        if let Some(m) = colours {
            self.guest_colours(&m);
        }
        if let Some(m) = room {
            self.room_from_host(&m);
        }
        if hand_started && self.room.as_ref().is_some_and(|r| !r.is_host) {
            if let Some(r) = self.room.as_mut() {
                r.started_by_host();
            }
            self.room = None;
        }
        if let (Some(r), Some(g)) = (self.room.as_mut(), self.guest.as_ref()) {
            if r.connected {
                r.me = g.my_seat().and_then(|m| self.room_seats.iter().position(|s| *s == m));
            }
        }
        if seat_taken {
            if let Some(r) = self.room.as_mut().filter(|r| !r.is_host) {
                r.note = crate::room::SEAT_TAKEN.into();
            }
        }
        if let Some((why, rejoin)) = pw_refused {
            self.room_ask_password(&why, rejoin);
        } else if drop_guest {
            if let Some(n) = &note {
                self.room_host_gone(n);
            }
        }
        if drop_guest {
            self.guest = None;
            self.snap = self.sess_snap();
            self.in_hand = false;
        }
        if let Some(n) = note {
            self.message = n;
        }
        if self.guest.is_some() {
            if hand_started {
                if self.god_on() || self.tells_on() {
                    self.aids_off_after_hand();
                }
                self.begin_hand_bookkeeping();
            }
            self.guest_refresh();
            if hand_started {
                self.positions = crate::positions(&self.snap);
            }
            if hand_ended {
                self.guest_hand_over();
                self.record_match_hand();
                self.aids_off_after_hand();
            }
        }
        changed
    }

    pub(crate) fn guest_refresh(&mut self) {
        let tom = self.guest_tom;
        let god = self.god_on() && !self.aids_ruled_off();
        if let Some(g) = self.guest.as_mut() {
            g.god = god;
            g.update_mirror(tom);
        }
        let Some(g) = self.guest.as_ref() else { return };
        let Some(snap) = g.snap() else { return };
        self.in_hand = g.t.view.in_hand;
        self.snap = snap;
        self.hand_log = crate::log_entries(&self.snap.log);
    }

    fn guest_hand_over(&mut self) {
        let Some(g) = self.guest.as_ref() else { return };
        let active = (0..6).filter(|&i| self.snap.players[i].active).count();
        self.at_showdown = active > 1;
        self.message = g.t.view.status.clone();
    }
}

fn strings(v: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>()))
}

pub fn push_hub(win: &MainWindow, v: Option<HubView>) {
    let Some(v) = v else {
        win.set_hub_open(false);
        return;
    };
    win.set_hub_title(v.title.as_str().into());
    win.set_hub_intro(v.intro.as_str().into());
    win.set_hub_state(v.state.as_str().into());
    win.set_hub_score(v.score.as_str().into());
    win.set_hub_body(v.body.as_str().into());
    win.set_hub_result(v.result.as_str().into());
    win.set_hub_mono(v.mono);
    win.set_hub_about(v.about);
    win.set_hub_has_doc(v.doc.is_some());
    let (blocks, cols) = v.doc.clone().unwrap_or_default();
    win.set_hub_blocks(ModelRc::new(VecModel::from(
        blocks.iter().map(|b| HubBlock { kind: b.kind, cells: ModelRc::new(VecModel::from(b.cells.iter().map(|c| c.as_str().into()).collect::<Vec<slint::SharedString>>())) }).collect::<Vec<_>>(),
    )));
    win.set_hub_cols(ModelRc::new(VecModel::from(cols.iter().map(|(w, r)| HubCol { weight: *w, right: *r }).collect::<Vec<_>>())));
    win.set_hub_btns(ModelRc::new(VecModel::from(v.btns.iter().map(|(t, e)| HubBtn { text: t.as_str().into(), enabled: *e }).collect::<Vec<_>>())));
    win.set_hub_sliders(ModelRc::new(VecModel::from(
        v.sliders.iter().map(|(l, val, lo, hi, t)| HubSlider { label: l.as_str().into(), value: *val as i32, min: *lo as i32, max: *hi as i32, text: t.as_str().into() }).collect::<Vec<_>>(),
    )));
    match &v.spin {
        Some((l, val, lo, hi, b)) => {
            win.set_hub_has_spin(true);
            win.set_hub_spin_label(l.as_str().into());
            win.set_hub_spin_value(*val as i32);
            win.set_hub_spin_min(*lo as i32);
            win.set_hub_spin_max(*hi as i32);
            win.set_hub_spin_btn(b.as_str().into());
        }
        None => win.set_hub_has_spin(false),
    }
    match &v.note_box {
        Some((l, _t, b)) => {
            win.set_hub_has_note(true);
            win.set_hub_note_label(l.as_str().into());
            win.set_hub_note_btn(b.as_str().into());
        }
        None => win.set_hub_has_note(false),
    }
    match &v.path {
        Some(p) => {
            if !win.get_hub_has_path() {
                win.set_hub_path_text(p.as_str().into());
            }
            win.set_hub_has_path(true);
            win.set_hub_path_label(if v.path_label.is_empty() { "File:".into() } else { v.path_label.as_str().into() });
        }
        None => win.set_hub_has_path(false),
    }
    win.set_hub_open(true);
}

pub fn push_lobby(win: &MainWindow, v: Option<LobbyView>) {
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
    let ints = |v: Vec<i32>| ModelRc::new(VecModel::from(v));
    win.set_lobby_pcolours(ints(iq_sgwplay::lobby::pcolour_states(&v.rows)));
    win.set_lobby_name_states(slint::ModelRc::new(slint::VecModel::from(v.name_states.clone())));
    win.set_lobby_extra_name_states(slint::ModelRc::new(slint::VecModel::from(v.extra_name_states.clone())));
    win.set_lobby_name_typing(slint::ModelRc::new(slint::VecModel::from(v.name_typing.iter().map(|s| slint::SharedString::from(s.as_str())).collect::<Vec<_>>())));
    win.set_lobby_extra_name_typing(slint::ModelRc::new(slint::VecModel::from(v.extra_name_typing.iter().map(|s| slint::SharedString::from(s.as_str())).collect::<Vec<_>>())));
    win.set_lobby_join_name_need(v.join_name_need);
    win.set_lobby_ok_why(v.ok_why.as_str().into());
    win.set_lobby_layout_text(v.layout_text.as_str().into());
    win.set_lobby_mode_words(v.mode_words.as_str().into());
    win.set_lobby_tell(v.tell.as_str().into());
    win.set_lobby_setup(iq_ui::lobby_setup_data!(&v.setup, win.get_lobby_setup().rows, SetupData, SetupRowData));
    win.set_lobby_layout_focus(v.layout_focus);
    win.set_lobby_table_text(v.table_text.as_str().into());
    win.set_lobby_table_focus(v.table_focus);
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

pub fn new_journal() -> DecisionJournal {
    DecisionJournal::default()
}

fn join_failed(host: &str, port: i64, err: &str) -> String {
    if err.contains("refused") || err.contains("timed out") || err.contains("unreachable") || err.contains("failed to lookup") || err.contains("Name or service not known") {
        iq_lobby::unreachable(&format!("{host}:{port}"), err)
    } else {
        format!("Could not join the table at {host}:{port}: {err}")
    }
}
