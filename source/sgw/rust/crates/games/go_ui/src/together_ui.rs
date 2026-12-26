// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use go::sgf::Colour;
use iq_sgwplay::beacon::{self, Beacon};
use iq_sgwplay::browser::Browser;
use iq_sgwplay::discovery::parse_address;
use iq_sgwplay::lobby::{LobbyModel, LobbyView, Outcome};
use iq_sgwplay::pads::{PadEvent, PadInfo, PadSource};
use iq_sgwplay::seats::{KEYBOARD, Plan, Rules, Seat, plan_from_env};
use serde_json::json;

use crate::net::DEFAULT_PORT;
use crate::{view, App};

pub const GAME_ID: &str = "go";

pub fn rules() -> Rules {
    iq_sgwplay::seats::require_names(Rules { max_here: 2, layout: "either".into(), one_device_per_seat: true, watchers: true, host_watch: true, ..Rules::new(GAME_ID, "Go", &["Black", "White"], DEFAULT_PORT as i64) })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PadSide {
    Net,
    Side(Colour),
}

#[derive(Default)]
pub struct Together {
    pub drivers: Vec<(String, Option<PadSide>)>,
    pub cursor: [Option<(i32, i32)>; 2],
    pub mouse_colour: Option<Colour>,
    pub beacon: Option<Beacon>,
}

fn ci(c: Colour) -> usize {
    if c == Colour::B { 0 } else { 1 }
}

fn colour_of_index(i: i64) -> Colour {
    if i == 0 { Colour::B } else { Colour::W }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StartAction {
    ApplyPlan(Plan),
    OpenLobby,
    Nothing,
}

pub fn lobby_on_start() -> StartAction {
    lobby_on_start_with(plan_from_env(), std::env::var("SGW_LOBBY").is_ok_and(|v| !v.is_empty()))
}

pub fn lobby_on_start_with(plan: Option<Plan>, lobby_env: bool) -> StartAction {
    match plan {
        Some(p) => StartAction::ApplyPlan(p),
        None if lobby_env => StartAction::OpenLobby,
        None => StartAction::Nothing,
    }
}

impl App {
    fn together_reset(&mut self) {
        self.together.drivers.clear();
        self.together.cursor = [None, None];
        self.together.mouse_colour = None;
        self.stop_players();
        self.pad_key_shown = false;
        self.pad_key_last.clear();
        self.stop_beacon();
        self.pad_cursor = None;
        self.pad_owners.reset();
        self.keys_off = self.pad_owners.keys_elsewhere();
        self.seat_title.clear();
        self.seat_colour.clear();
        self.peer_colour.clear();
        self.board_names.clear();
        if self.net.is_some() {
            self.net_leave();
        }
    }

    fn own_seat(&mut self, index: i64, device: &str, name: &str, colour: &str) {
        self.seat_colour = colour.to_string();
        self.pad_owners.set_seat(device);
        self.keys_off = !device.is_empty() && device != KEYBOARD;
        self.seat_title = seat_title(index, name);
        self.controls = iq_sgwplay::controls::Controls::of_device(device);
    }

    pub fn couch(&self) -> bool {
        !self.seat_title.is_empty() && self.net.is_some()
    }

    pub fn aid_names(&self) -> Vec<String> {
        let a = &self.aids;
        let panel = self.panel_is_aid() && self.panel_aid;
        [(a.dots, "evaluation dots"), (a.top, "hints"), (a.policy, "policy"), (a.own, "territory"), (panel, "analysis")].iter().filter(|(on, _)| *on).map(|(_, n)| n.to_string()).collect()
    }

    fn couch_colour(&self) -> Colour {
        self.net.as_ref().and_then(|n| n.colour).unwrap_or(if self.seat_title.starts_with("White") { Colour::W } else { Colour::B })
    }

    pub fn couch_aids_line(&self) -> String {
        if !self.couch() {
            return String::new();
        }
        let mine = self.aid_names();
        format!("Aids on (only you see this): {}.", if mine.is_empty() { "none".to_string() } else { mine.join(", ") })
    }

    pub fn couch_clock_line(&self) -> String {
        if !self.couch() {
            return String::new();
        }
        let (cfg, mover) = (self.clock_cfg(), crate::play::idx(self.next_player()));
        let t = &self.timer;
        format!("Clock: Black {}, White {}{}", t.side_text(cfg, 0, mover), t.side_text(cfg, 1, mover), if t.paused { " (paused)" } else { "" })
    }

    pub fn couch_player_texts(&self, c: Colour) -> Option<(String, String)> {
        if !self.couch() {
            return None;
        }
        let (cfg, mover) = (self.clock_cfg(), crate::play::idx(self.next_player()));
        let clock = self.timer.side_text(cfg, crate::play::idx(c), mover);
        let name = self.game.tree.node(0).get(if c == Colour::B { "PB" } else { "PW" }).unwrap_or("").to_string();
        let name = if name.is_empty() || name.contains(go::sgf::SGF_INTERNAL_COMMENTS_MARKER) { if c == Colour::B { "Black" } else { "White" }.to_string() } else { name };
        if c != self.couch_colour() {
            return Some((format!("{name}  {clock}"), self.player_texts(c).0));
        }
        let aids = self.aid_names();
        let aids = if aids.is_empty() { "none".to_string() } else { aids.join(", ") };
        Some((format!("{name}  {clock}"), format!("Aids: {aids}")))
    }

    #[allow(dead_code)]
    pub(crate) fn couch_send_aids(&mut self) {
        if !self.couch() {
            return;
        }
        let names = self.aid_names();
        let Some(n) = self.net.as_mut() else { return };
        if !n.link.connected() || n.sent_aids.as_ref() == Some(&names) {
            return;
        }
        if n.link.send(&[("t", json!("aids")), ("on", json!(names))]) {
            n.sent_aids = Some(names);
        }
    }

    pub fn pad_owns_aids(&self, path: &str) -> bool {
        !self.pad_is_guest(path) || !self.seat_title.is_empty()
    }

    pub fn window_title(&self) -> String {
        let l = self.seat_label();
        if l.is_empty() { "Go".into() } else { format!("Go: {l}") }
    }

    pub fn seat_label(&self) -> String {
        if self.watching() {
            return format!("{} (watching)", self.net.as_ref().map(|n| n.name.trim().to_string()).unwrap_or_default());
        }
        let l = self.seat_label_of_player();
        match self.watching_text() {
            w if w.is_empty() || l.is_empty() => l,
            w => format!("{l} ({w})"),
        }
    }

    fn seat_label_of_player(&self) -> String {
        if !self.seat_title.is_empty() {
            return self.seat_title.clone();
        }
        if self.net.is_none() && !self.board_names.is_empty() {
            return self.board_names.clone();
        }
        match &self.net {
            Some(n) if !n.name.trim().is_empty() => match n.colour {
                Some(c) => seat_title(if c == Colour::B { 0 } else { 1 }, &n.name),
                None => n.name.trim().to_string(),
            },
            _ => String::new(),
        }
    }

    fn stop_players(&mut self) {
        if !self.children.is_empty() {
            self.screen_wanted = Some(-1);
            self.win_mode.tile = None;
        }
        for mut c in std::mem::take(&mut self.children) {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn start_player(&mut self, seat: &Seat, host: &str, port: i64, token: &str) {
        let main_screen = self.screen_wanted.filter(|s| *s >= 0).unwrap_or(0);
        let places = iq_sgwplay::windows_here::tiles_for(main_screen, &[(seat.index, seat.screen)]);
        self.win_mode.tile = iq_sgwplay::windows_here::main_tile(&places);
        self.pad_owners.give(&seat.device);
        if self.spawn_children {
            let mut seat = seat.clone();
            seat.device = iq_pad::seat::stable_id(&mut *self.pad_source, &seat.device);
            if let Ok(c) = iq_sgwplay::local::spawn_copy("go", &iq_sgwplay::windows_here::copy_env(&places, &seat, host, port, token)) {
                self.children.push(c);
            }
        }
        self.started_players.push((seat.clone(), host.to_string(), port, token.to_string()));
    }

    pub fn start_child_role(&mut self, role: Option<iq_sgwplay::local::ChildRole>) -> bool {
        self.start_added_role_watch(role, iq_sgwplay::local::added_in_room(), iq_sgwplay::local::watch_copy())
    }

    pub fn start_added_role(&mut self, role: Option<iq_sgwplay::local::ChildRole>, room: bool) -> bool {
        self.start_added_role_watch(role, room, false)
    }

    pub fn start_added_role_watch(&mut self, role: Option<iq_sgwplay::local::ChildRole>, room: bool, watch: bool) -> bool {
        let Some(mut role) = role else { return false };
        self.pad_list = self.pad_source.pads();
        let given = role.pad.clone();
        role.pad = iq_pad::seat::local_id(&mut *self.pad_source, &role.pad);
        let name = if role.name.trim().is_empty() { "Pad player".to_string() } else { role.name.clone() };
        self.own_seat(role.seat.max(0), &role.pad, &name, &role.colour);
        self.pad_owners = iq_pad::seat::PadOwners::copy(&role.pad);
        self.pad_owners.add_mine(&given);
        self.screen_wanted = Some(role.screen);
        self.win_mode.tile = Some(iq_sgwplay::windows_here::Tile::from_env().unwrap_or_else(|| iq_sgwplay::windows_here::Tile::pair(1)));
        if room && watch {
            let _ = self.net_watch(&name, &role.host, role.port as u16, &role.password);
        } else if room {
            if self.net_join_room(&name, &role.host, role.port as u16, &role.password, true).is_ok() {
                self.open_guest_room(&name, &role.host, role.port as u16);
            }
        } else {
            let _ = self.net_join(&name, &role.host, role.port as u16, &role.password);
        }
        if !role.pad.is_empty() && self.pad_list.iter().any(|p| p.path == role.pad) {
            self.together.drivers.push((role.pad.clone(), Some(PadSide::Net)));
            self.pad_key_shown = true;
        }
        self.child = !room;
        true
    }

    pub fn stop_beacon(&mut self) {
        if let Some(mut b) = self.together.beacon.take() {
            b.stop();
        }
    }

    fn seat_name(&self, s: &Seat) -> String {
        if !s.name.is_empty() {
            s.name.clone()
        } else if s.device == KEYBOARD {
            self.my_name()
        } else {
            "Pad player".into()
        }
    }

    pub fn my_name(&self) -> String {
        std::env::var("SGW_NAME").ok().filter(|n| !n.trim().is_empty()).or_else(|| std::env::var("USER").ok()).unwrap_or_else(|| "Player".into())
    }

    fn attach_pads(&mut self, seats: &[Seat], side: impl Fn(&Seat) -> PadSide) {
        for s in seats {
            if s.device == KEYBOARD || !self.pad_list.iter().any(|p| p.path == s.device) {
                continue;
            }
            self.together.drivers.push((s.device.clone(), Some(side(s))));
            self.pad_key_shown = true;
        }
    }

    pub fn apply_plan(&mut self, plan: &Plan) {
        self.together_reset();
        self.pad_list = self.pad_source.pads();
        if let Some(c) = iq_sgwplay::controls::Controls::of_plan(plan) {
            self.controls = c;
            self.controls_strict = true;
            if !c.takes_pads() {
                self.drop_pad_marks();
            }
        }
        let name = |a: &App, s: &Seat| a.seat_name(s);
        if plan.mode == "join" {
            let (h, p) = parse_address(&plan.address, DEFAULT_PORT as i64);
            let me = if plan.name.is_empty() { self.my_name() } else { plan.name.clone() };
            let (Some(h), Some(p)) = (h, p) else {
                self.say("That address is not one I can read: host, or host:port.", true);
                return;
            };
            self.seat_colour = plan.colour.clone();
            if plan.watch_only {
                match self.net_watch(&me, &h, p as u16, &plan.password) {
                    Ok(()) => {
                        let all: Vec<Seat> = plan.extra.iter().chain(plan.watchers.iter()).map(|s| Seat { kind: "watch".into(), ..s.clone() }).collect();
                        self.join_locals(&all);
                    }
                    Err(e) => self.join_screen_again(plan, &e),
                }
                return;
            }
            match self.net_join_room(&me, &h, p as u16, &plan.password, true) {
                Ok(()) => {
                    self.open_guest_room(&me, &h, p as u16);
                    self.join_locals(&plan.extra);
                    self.join_locals(&plan.watchers);
                }
                Err(e) => self.join_screen_again(plan, &e),
            }
            return;
        }
        let here: Vec<Seat> = plan.here().into_iter().cloned().collect();
        if plan.mode == "host" {
            let Some(seat) = plan.main_seat().cloned().or_else(|| here.first().cloned()) else { return };
            let port = if plan.port != 0 { plan.port } else { DEFAULT_PORT as i64 };
            let colour = if seat.index == 0 { "B" } else { "W" };
            let me = name(self, &seat);
            let addr = "0.0.0.0";
            let Ok(real_port) = self.net_host(&me, port as u16, colour, &plan.password, addr) else { return };
            self.seat_colour = seat.colour.clone();
            self.attach_pads(std::slice::from_ref(&seat), |_| PadSide::Net);
            let _ = real_port;
            self.open_host_room();
            if plan.host_watch && rules().host_watch {
                if let Some(n) = self.net.as_mut() {
                    n.watch.host_watch = true;
                }
                self.host_watch_room();
            }
            self.sync_beacon();
            let others: Vec<Seat> = here.iter().filter(|s| s.index != seat.index).cloned().chain(plan.watchers.iter().cloned()).collect();
            if !others.is_empty() {
                self.join_locals(&others);
            }
            return;
        }
        if let (Some(main), Some(other)) = (plan.main_seat(), plan.child_seats().first().copied()) {
            let token = {
                let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
                format!("{:016x}", (n as u64) ^ (std::process::id() as u64) << 32)
            };
            let colour = if main.index == 0 { "B" } else { "W" };
            let me = name(self, main);
            let Ok(port) = self.net_host(&me, 0, colour, &token, "127.0.0.1") else { return };
            self.attach_pads(&[main.clone()], |_| PadSide::Net);
            self.screen_wanted = Some(main.screen);
            self.own_seat(main.index, &main.device, &me, &main.colour);
            let other = other.clone();
            self.start_player(&other, "127.0.0.1", port as i64, &token);
            self.say(&format!("The second player's board opens on monitor {}.", other.screen + 1), false);
            return;
        }
        if here.is_empty() {
            return;
        }
        if here.len() == 2 {
            let mut both = here.clone();
            both.sort_by_key(|s| s.index);
            self.board_names = both.iter().map(|s| seat_title(s.index, &self.seat_name(s))).collect::<Vec<_>>().join("   ");
            self.players[0].ai = false;
            self.players[1].ai = false;
            self.together.mouse_colour = here.iter().find(|s| s.device == KEYBOARD).map(|s| colour_of_index(s.index));
        } else {
            let mine = colour_of_index(here[0].index);
            self.attach_pads(&here, |s| PadSide::Side(colour_of_index(s.index)));
            if let Err(e) = self.start_single(mine) {
                self.say(&e, true);
                return;
            }
            if !self.status_bad {
                self.say("Players set from the lobby.", false);
            }
            self.refresh_pad_cursor();
            return;
        }
        let size: i32 = self.cfg.s("game/size", "19").split(':').next().and_then(|t| t.trim().parse().ok()).unwrap_or(19);
        let komi = format!("{}", self.cfg.f("game/komi", 6.5));
        let (handicap, rules) = (self.cfg.f("game/handicap", 0.0) as i64, self.cfg.s("game/rules", "japanese"));
        for c in [Colour::B, Colour::W] {
            self.players[ci(c)].teaching = false;
        }
        self.attach_pads(&here, |s| PadSide::Side(colour_of_index(s.index)));
        let ai_side = [Colour::B, Colour::W].into_iter().find(|c| self.players[ci(*c)].ai);
        if let Some(c) = ai_side {
            self.set_player(c, true, false, Some("ai:default"));
        }
        let _ = self.start_game(size, &komi, handicap, &rules, here.len() == 2);
        self.say("Players set from the lobby.", false);
        self.refresh_pad_cursor();
    }

    pub(crate) fn start_beacon(&mut self, port: i64, name: &str, locked: bool) {
        let colours: Vec<String> = Some(self.seat_colour.clone()).into_iter().filter(|c| !c.is_empty()).collect();
        let info = move || json!({"title": "Go", "seats": 2, "free": 1, "joined": 1, "version": env!("CARGO_PKG_VERSION"), "colours": colours, "locked": locked}).as_object().cloned().unwrap_or_default();
        match Beacon::start(GAME_ID, name, port, Some(Box::new(info)), beacon::broadcast_addresses(&[]), beacon::PORT, Duration::from_secs(1)) {
            Ok(b) => self.together.beacon = Some(b),
            Err(e) => self.net_status(format!("The local network announcement did not start: {e}"), true),
        }
    }

    fn pad_colour(&self, side: PadSide) -> Colour {
        match side {
            PadSide::Side(c) => c,
            PadSide::Net => self.net.as_ref().and_then(|n| n.colour).unwrap_or_else(|| self.next_player()),
        }
    }

    pub(crate) fn board_dims(&self) -> (i32, i32) {
        self.game.board_size().unwrap_or((19, 19))
    }

    pub fn refresh_pad_cursor(&mut self) {
        self.pad_cursor = None;
    }

    pub fn pad_cursor_cell(&self) -> Option<(i32, i32, bool)> {
        let (x, y, live) = self.pad_cursor?;
        let (c, r) = view::to_display(self.rotation % 4, self.board_dims(), x, y);
        Some((c, r, live))
    }

    pub fn pad_is_guest(&self, path: &str) -> bool {
        self.child || self.net.as_ref().is_some_and(|n| !n.link.is_host) || self.together.drivers.first().is_some_and(|(p, _)| p != path)
    }

    pub fn leave_seat(&mut self, path: &str) {
        if self.child {
            self.net_leave();
            let _ = slint::quit_event_loop();
        } else if self.net.as_ref().is_some_and(|n| !n.link.is_host) {
            self.net_leave();
        } else {
            self.together.drivers.retain(|(p, _)| p != path);
            self.say("That pad has left the game.", false);
        }
    }

    pub fn pad_side_of(&self, path: &str) -> Option<Colour> {
        self.together.drivers.iter().find(|(p, _)| p == path).and_then(|(_, s)| *s).map(|s| self.pad_colour(s))
    }

    pub fn mouse_may_move(&self) -> bool {
        self.together.mouse_colour.is_none_or(|c| c == self.next_player())
    }

    pub fn pump_pads(&mut self, now: Instant) -> bool {
        let mut changed = false;
        let infos = self.pad_source.pads();
        if infos != self.pad_list {
            self.pad_list = infos.clone();
            self.pad_owners.pads_changed();
            if let Some(l) = self.lobby.as_mut() {
                l.set_pads(infos);
            }
            changed = true;
        }
        if let (Some(b), Some(l)) = (self.lobby_browser.as_mut(), self.lobby.as_mut()) {
            if b.poll(now) {
                l.set_found(b.games());
                changed = true;
            }
        }
        for e in self.pad_source.poll(now) {
            let lobby = self.lobby.is_some();
            if !self.pad_owners.admits(&e, &mut *self.pad_source, lobby) {
                continue;
            }
            if self.lobby.is_none() && !self.controls.takes_pads() {
                if self.one_human() && !self.controls_strict && !e.repeat && e.stick().is_none() && e.button().is_some() {
                    self.choose_controls(iq_sgwplay::controls::Controls::Pad);
                    changed = true;
                } else {
                    continue;
                }
            }
            changed |= self.pad_event(e);
        }
        changed
    }

    pub fn one_human(&self) -> bool {
        self.net.is_none() && !self.keys_off && !self.child && self.together.drivers.len() <= 1
    }

    pub fn pad_event(&mut self, e: PadEvent) -> bool {
        if !e.repeat {
            self.follow.used(iq_pad::InputKind::Pad, std::time::Instant::now());
        }
        let grid = self.pads.iter().any(|(p, d)| *p == e.pad && d.grid_open());
        if self.lobby.is_some() && (grid || e.name == "rs" || e.stick().is_some()) {
            self.pad_queue.push((e.pad.clone(), e.name.clone(), e.repeat));
            return true;
        }
        if self.lobby.is_some() {
            let outcome = self.lobby.as_mut().map_or(Outcome::None, |l| l.pad_pressed(&e.pad, &e.name, e.repeat));
            match outcome {
                Outcome::Accept => self.lobby_finish(),
                Outcome::Cancel => self.close_lobby(),
                Outcome::None => {}
            }
            return true;
        }
        if self.in_room() && !grid && e.stick().is_none() && !matches!(e.name.as_str(), "start" | "back" | "rs") {
            if !e.repeat {
                match e.name.as_str() {
                    "a" => self.room_ready(),
                    "b" => self.room_leave(),
                    _ => {}
                }
            }
            return true;
        }
        if self.together.drivers.iter().any(|(p, s)| *p == e.pad && s.is_some()) {
            self.pad_key_last = e.name.to_uppercase();
        }
        self.pad_queue.push((e.pad.clone(), e.name.clone(), e.repeat));
        true
    }

    pub fn pad_key_text(&self) -> String {
        if !self.pad_key_shown || !self.pad_prompts() {
            return String::new();
        }
        if !self.pad_grid_hint.is_empty() {
            return format!("Pad:  {}", self.pad_grid_hint);
        }
        let last = iq_ui::pad::last_button_tail(&self.pad_key_last);
        format!("Pad:  D-pad  frame a point     A  play there     X  pass     Start  menus     {}{last}", iq_pad::grid::HINT_OPEN)
    }

    pub fn open_lobby(&mut self, mode: Option<&str>) {
        let pads = self.pad_source.pads();
        self.pad_list = pads.clone();
        let colours = vec![(0x33, 0x33, 0x33), (0xf2, 0xf2, 0xf2)];
        let mut m = LobbyModel::new(rules(), None, &self.my_name(), pads, screen_count()).with_colours(colours).with_setup();
        if let Some(k) = mode {
            m.set_mode_key(k);
        }
        let browser = if self.lan_browser { Browser::new(Some(GAME_ID)) } else { Browser::silent(Some(GAME_ID)) };
        if !browser.error.is_empty() {
            m.seek_note = format!("Not listening for games on the local network: {}", browser.error);
        }
        self.lobby_browser = Some(browser);
        self.lobby = Some(m);
    }

    pub fn join_screen_again(&mut self, plan: &Plan, why: &str) {
        self.board_names.clear();
        self.open_lobby(Some("join"));
        if let Some(l) = self.lobby.as_mut() {
            if !plan.name.trim().is_empty() {
                l.set_row_name(0, &plan.name);
            }
            if let Some(k) = iq_sgwplay::seats::PLAYER_COLOURS.iter().position(|c| c.0 == plan.colour) {
                l.set_row_colour(0, k);
            }
            l.set_address(&plan.address);
            l.join_failed(why);
            l.set_join_password(&plan.password);
        }
        self.say(why, true);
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

    pub fn run_start_action(&mut self, action: StartAction) {
        match action {
            StartAction::ApplyPlan(p) => {
                let mut p = p;
                for s in p.seats.iter_mut().chain(p.extra.iter_mut()) {
                    s.device = iq_pad::seat::local_id(&mut *self.pad_source, &s.device);
                }
                self.apply_plan(&p)
            }
            StartAction::OpenLobby => self.open_lobby(None),
            StartAction::Nothing => {
                if let Err(e) = self.start_single(Colour::B) {
                    self.say(&e, true);
                }
            }
        }
    }
}

pub fn seat_title(index: i64, name: &str) -> String {
    let colour = if index == 0 { "Black" } else { "White" };
    let name = name.trim();
    if name.is_empty() { colour.into() } else { format!("{colour}, {name}") }
}

pub fn screen_count() -> i64 {
    if let Some(n) = std::env::var("SGW_SCREENS").ok().and_then(|v| v.trim().parse::<i64>().ok()) {
        return n.max(1);
    }
    std::process::Command::new("xrandr")
        .arg("--listmonitors")
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().next().and_then(|l| l.strip_prefix("Monitors:")?.trim().parse::<i64>().ok()))
        .unwrap_or(1)
        .max(1)
}

pub type PadList = Vec<PadInfo>;
pub type PadBox = Box<dyn PadSource>;

impl Drop for App {
    fn drop(&mut self) {
        self.stop_players();
    }
}
