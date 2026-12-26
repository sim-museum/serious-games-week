// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::process::Child;
use std::time::Instant;

use iq_sgwplay::browser::Browser;
use iq_sgwplay::lobby::{LobbyModel, LobbyView, Outcome, RowView};
use iq_sgwplay::pads::{PadEvent, PadInfo, PadSource};
use iq_sgwplay::seats::{Plan, Seat};
use kramnik::together::{self, StartAction, Together, TogetherHost};
use kramnik::{Board, Color};

use crate::App;

pub fn screen_count() -> i64 {
    iq_sgwplay::screens::labels().len() as i64
}

pub struct HostAdapter<'a>(pub &'a mut App);

fn colour_from(c: &str) -> Color {
    if c == "w" { Color::W } else { Color::B }
}

impl TogetherHost for HostAdapter<'_> {
    fn my_name(&self) -> String {
        self.0.net_form.name.clone()
    }
    fn start_joining(&mut self, name: &str, host: Option<&str>, port: Option<i64>, password: &str) {
        let (Some(h), Some(p)) = (host, port) else {
            self.0.note = "That address is not one I can read: host, or host:port.".into();
            return;
        };
        self.0.start_joining(name, h, p as u16, password);
    }
    fn start_hosting(&mut self, name: &str, port: i64, colour: &str, password: &str, address: Option<&str>) -> bool {
        self.0.start_hosting(name, port as u16, colour_from(colour), password, address)
    }
    fn link_port(&self) -> i64 {
        self.0.net_port() as i64
    }
    fn has_link(&self) -> bool {
        self.0.net.is_some()
    }
    fn leave_network(&mut self) {
        self.0.leave_network();
    }
    fn pad_available(&self, path: &str) -> bool {
        self.0.pad_list.iter().any(|p| p.path == path)
    }
    fn add_driver(&mut self, _path: &str, _colour: &str) {}
    fn detach_driver(&mut self, _path: &str) {}
    fn pad_key(&mut self) {
        self.0.pad_key_shown = true;
    }
    fn hide_pad_key(&mut self) {
        self.0.pad_key_shown = false;
        self.0.pad_key_last.clear();
    }
    fn pad_key_pressed(&mut self, name: &str) {
        self.0.pad_key_last = name.to_uppercase();
    }
    fn stop_players(&mut self) {
        if !self.0.children.is_empty() {
            self.0.screen_wanted = Some(-1);
            self.0.win_mode.tile = None;
        }
        for mut c in std::mem::take(&mut self.0.children) {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
    fn start_player(&mut self, seat: &Seat, host: &str, port: i64, token: &str) {
        let mut seat = seat.clone();
        if let Some(n) = self.0.typed_names.iter().find(|(i, _)| *i == seat.index).map(|(_, n)| n.clone()) {
            seat.name = n;
        }
        let seat = &seat;
        let main_screen = self.0.screen_wanted.filter(|s| *s >= 0).unwrap_or(0);
        let places = iq_sgwplay::windows_here::tiles_for(main_screen, &[(seat.index, seat.screen)]);
        self.0.win_mode.tile = iq_sgwplay::windows_here::main_tile(&places);
        self.0.pad_owners.give(&seat.device);
        if self.0.spawn_children {
            let mut seat = seat.clone();
            seat.device = iq_pad::seat::stable_id(&mut *self.0.pad_source, &seat.device);
            if let Ok(c) = iq_sgwplay::local::spawn_copy("chess", &iq_sgwplay::windows_here::copy_env(&places, &seat, host, port, token)) {
                self.0.children.push(c);
            }
        }
        self.0.started_players.push((seat.clone(), host.to_string(), port, token.to_string()));
    }
    fn set_note(&mut self, text: &str) {
        self.0.note = text.to_string();
    }
    fn render(&mut self) {}
    fn set_mode(&mut self, mode: &str) {
        self.0.mode_sel = if mode == "human" { 1 } else { 0 };
    }
    fn set_side(&mut self, colour: &str) {
        self.0.side_sel = if colour == "w" { 0 } else { 1 };
    }
    fn new_game(&mut self) {
        self.0.new_game();
    }
    fn orient(&self) -> Color {
        self.0.orient
    }
    fn game_turn(&self) -> Color {
        self.0.game.turn
    }
    fn game_human(&self) -> Color {
        self.0.game.human
    }
    fn game_over(&self) -> bool {
        self.0.game.over.is_some()
    }
    fn board(&self) -> Board {
        self.0.game.board
    }
    fn on_square(&mut self, i: usize, by: &str) {
        self.0.click_square_by(i, Some(by));
    }
    fn clear_selection(&mut self) {
        self.0.selected = None;
        self.0.targets.clear();
    }
    fn pad_cursor_changed(&mut self, _cursor: Option<(usize, bool)>) {}
    fn place_on_screen(&mut self, screen: i64) {
        self.0.screen_wanted = Some(screen);
    }
}

impl App {
    pub fn with_together<R>(&mut self, f: impl FnOnce(&mut Together, &mut HostAdapter) -> R) -> R {
        let mut t = std::mem::take(&mut self.together);
        let r = f(&mut t, &mut HostAdapter(self));
        self.together = t;
        r
    }

    pub fn apply_plan(&mut self, plan: &Plan) {
        let token = || {
            let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
            format!("{:016x}", (n as u64) ^ (std::process::id() as u64) << 32)
        };
        self.pad_owners.reset();
        self.keys_off = self.pad_owners.keys_elsewhere();
        self.seat_title.clear();
        self.board_names.clear();
        self.peer_colour.clear();
        self.seat_colour = if plan.mode == "join" { plan.colour.clone() } else { plan.main_seat().map(|s| s.colour.clone()).unwrap_or_default() };
        self.announcer.colours = Some(self.seat_colour.clone()).into_iter().filter(|c| !c.is_empty()).collect();
        let mut here: Vec<_> = plan.here().into_iter().cloned().collect();
        if here.len() == 2 && !self.shared_screen_plan(plan) {
            here.clear();
        }
        here.sort_by_key(|s| s.index);
        if here.len() == 2 {
            self.board_names = here.iter().map(|s| seat_title(s.index, &s.name)).collect::<Vec<_>>().join("   ");
        }
        self.pad_list = self.pad_source.pads();
        self.typed_names = plan.seats.iter().map(|s| (s.index, s.name.clone())).collect();
        if let Some(c) = iq_sgwplay::controls::Controls::of_plan(plan) {
            self.controls = c;
            self.controls_strict = true;
            if !c.takes_pads() {
                self.drop_pad_marks();
            }
        }
        if plan.mode == "join" && plan.watch_only {
            let (h, p) = iq_sgwplay::discovery::parse_address(&plan.address, kramnik::net::DEFAULT_PORT as i64);
            let name = if plan.name.is_empty() { self.net_form.name.clone() } else { plan.name.clone() };
            self.start_watching(&name, h.as_deref().unwrap_or("127.0.0.1"), p.unwrap_or(kramnik::net::DEFAULT_PORT as i64) as u16, &plan.password);
            let all: Vec<iq_sgwplay::seats::Seat> = plan.extra.iter().chain(plan.watchers.iter()).map(|s| iq_sgwplay::seats::Seat { kind: "watch".into(), ..s.clone() }).collect();
            self.join_locals(&all);
            return;
        }
        self.with_together(|t, h| t.apply_plan(h, plan, &token));
        if plan.mode == "join" {
            self.join_locals(&plan.extra);
            self.join_locals(&plan.watchers);
        }
        if plan.mode == "host" && plan.host_watch && kramnik::together::rules().host_watch && self.net.as_ref().is_some_and(|n| n.is_host) {
            self.host_watch_begin();
        }
        if plan.mode == "host" && self.net.as_ref().is_some_and(|n| n.is_host) {
            let main = plan.here().first().map(|s| s.index);
            let others: Vec<iq_sgwplay::seats::Seat> = plan.here().into_iter().filter(|s| Some(s.index) != main).cloned().chain(plan.watchers.iter().cloned()).collect();
            self.join_locals(&others);
        }
        if self.shared_screen() {
            self.multiplayer_aids_off();
        }
        if self.together.local_net && self.net.is_some() {
            if let Some(main) = plan.main_seat() {
                self.own_seat(main.index, &main.device, &main.name);
            }
        }
        self.refresh_pad_cursor();
    }

    fn own_seat(&mut self, index: i64, device: &str, name: &str) {
        self.pad_owners.set_seat(device);
        self.keys_off = !device.is_empty() && device != iq_sgwplay::seats::KEYBOARD;
        self.controls = iq_sgwplay::controls::Controls::of_device(device);
        self.seat_title = seat_title(index, name);
    }

    pub fn window_title(&self) -> String {
        let l = self.seat_label();
        if l.is_empty() { "Kramnik Chess".into() } else { format!("Kramnik Chess: {l}") }
    }

    pub fn seat_label(&self) -> String {
        if self.watching() {
            return format!("{} (watching)", self.net.as_ref().map(|n| n.my_name.trim().to_string()).unwrap_or_default());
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
        match &self.net {
            Some(n) if !n.my_name.trim().is_empty() => {
                if n.connected && self.game.mode == kramnik::game::Mode::Net {
                    seat_title(if self.game.human == kramnik::Color::W { 0 } else { 1 }, &n.my_name)
                } else {
                    n.my_name.trim().to_string()
                }
            }
            Some(_) => String::new(),
            None if self.game.mode == kramnik::game::Mode::Human => self.board_names.clone(),
            None => String::new(),
        }
    }

    fn shared_screen_plan(&self, plan: &Plan) -> bool {
        plan.here().len() == 2 && plan.child_seats().is_empty()
    }

    pub fn refresh_pad_cursor(&mut self) {
        self.pad_cursor = None;
    }

    pub fn mouse_may_move(&self, by: Option<&str>) -> bool {
        by.is_some() || self.together.mouse_colour.is_none() || Some(if self.game.turn == Color::W { "w" } else { "b" }) == self.together.mouse_colour
    }

    pub fn click_square_by(&mut self, i: usize, by: Option<&str>) {
        if self.mouse_may_move(by) {
            self.click_square(i);
        }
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
            StartAction::Nothing => {}
        }
    }

    pub fn start_child_role(&mut self, role: Option<iq_sgwplay::local::ChildRole>) -> bool {
        self.start_added_role_watch(role, iq_sgwplay::local::added_in_room(), iq_sgwplay::local::watch_copy())
    }

    fn own_copy_seat(&mut self, pad: &str, given: &str) {
        self.pad_owners = iq_pad::seat::PadOwners::copy(pad);
        self.pad_owners.add_mine(given);
    }

    pub fn start_added_role(&mut self, role: Option<iq_sgwplay::local::ChildRole>, room: bool) -> bool {
        self.start_added_role_watch(role, room, false)
    }

    pub fn start_added_role_watch(&mut self, mut role: Option<iq_sgwplay::local::ChildRole>, room: bool, watch: bool) -> bool {
        self.pad_list = self.pad_source.pads();
        let given = role.as_ref().map(|r| r.pad.clone()).unwrap_or_default();
        if let Some(r) = role.as_mut() {
            r.pad = iq_pad::seat::local_id(&mut *self.pad_source, &r.pad);
        }
        let seat = role.as_ref().map(|r| (r.seat.max(0), r.pad.clone(), r.name.clone()));
        if role.is_some() {
            self.win_mode.tile = Some(iq_sgwplay::windows_here::Tile::from_env().unwrap_or_else(|| iq_sgwplay::windows_here::Tile::pair(1)));
        }
        self.seat_colour = role.as_ref().map(|r| r.colour.clone()).unwrap_or_default();
        if room {
            let Some(r) = role else { return false };
            let name = if r.name.trim().is_empty() { "Pad player".to_string() } else { r.name.clone() };
            if watch {
                self.start_watching(&name, &r.host, r.port as u16, &r.password);
            } else {
                self.start_joining(&name, &r.host, r.port as u16, &r.password);
            }
            if let Some((index, pad, _)) = seat {
                self.own_seat(index, &pad, &name);
                self.own_copy_seat(&pad, &given);
            }
            return true;
        }
        let child = self.with_together(|t, h| together::start_child_with(t, h, role));
        if let Some((index, pad, name)) = seat {
            self.own_seat(index, &pad, &name);
            self.own_copy_seat(&pad, &given);
        }
        self.child |= child;
        child
    }

    pub fn pad_is_guest(&self, path: &str) -> bool {
        self.child
            || self.net.as_ref().is_some_and(|n| !n.is_host)
            || self.together.drivers.first().is_some_and(|(p, _)| p != path)
    }

    pub fn leave_seat(&mut self, path: &str) {
        if self.child {
            self.leave_quietly();
            let _ = slint::quit_event_loop();
        } else if self.net.as_ref().is_some_and(|n| !n.is_host) {
            self.leave_network();
        } else {
            self.together.drivers.retain(|(p, _)| p != path);
            self.note = "That pad has left the game.".into();
        }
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
        if self.in_room() && !grid && !self.pad_nav_open() && e.stick().is_none() && !matches!(e.name.as_str(), "start" | "back" | "rs") {
            if !e.repeat {
                match e.name.as_str() {
                    "a" => self.room_ready(),
                    "b" => self.room_leave(),
                    _ => {}
                }
            }
            return true;
        }
        if self.together.drivers.iter().any(|(p, _)| *p == e.pad) {
            self.pad_key_shown = true;
            self.together.screens_key_shown = true;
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
        format!("Pad:  D-pad  frame a square     A  pick up / put down     B  let go of the piece     Start  menus     {}{last}", iq_pad::grid::HINT_OPEN)
    }

    pub fn open_lobby(&mut self, mode: Option<&str>) {
        if self.net.is_some() && mode.is_none() {
            return;
        }
        let mut rules = together::rules();
        rules.title = "Kramnik Chess".into();
        let pads = self.pad_source.pads();
        self.pad_list = pads.clone();
        let colours = vec![(0xf2, 0xf2, 0xf2), (0x33, 0x33, 0x33)];
        let mut m = LobbyModel::new(rules, None, &self.net_form.name, pads, screen_count()).with_screen_labels(iq_sgwplay::screens::labels()).with_colours(colours).with_setup();
        if let Some(k) = mode {
            m.set_mode_key(k);
        }
        let browser = if self.lan_browser { Browser::new(Some(&together::rules().game)) } else { Browser::silent(Some(&together::rules().game)) };
        if !browser.error.is_empty() {
            m.seek_note = format!("Not listening for local network games: {}", browser.error);
        }
        self.lobby_browser = Some(browser);
        self.lobby = Some(m);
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
}

pub fn seat_title(index: i64, name: &str) -> String {
    let colour = if index == 0 { "White" } else { "Black" };
    let name = name.trim();
    if name.is_empty() { colour.into() } else { format!("{colour}, {name}") }
}

pub fn row_text(r: &RowView) -> String {
    format!("{}: {}", r.seat, r.who)
}

pub type Children = Vec<Child>;
pub type PadList = Vec<PadInfo>;
pub type PadBox = Box<dyn PadSource>;

impl Drop for App {
    fn drop(&mut self) {
        for mut c in std::mem::take(&mut self.children) {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}
