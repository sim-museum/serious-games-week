// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::mpsc::Receiver;

use kramnik::net::{Event, Link};
use kramnik::{Color, Game, Mode, Over};

use crate::clock::{self, Clock, Control, PRESETS};
use crate::App;
pub use iq_lobby::{Room as WaitingRoom, RoomView};

const GAME: &str = "Kramnik Chess";
const SEATS: [&str; 2] = ["White", "Black"];

pub fn room_for_test(pad: bool) -> WaitingRoom {
    let mut r = chess_room(WaitingRoom::guest(GAME, iq_lobby::StartRule::EveryoneReady, "Bo", &SEATS, ""), pad);
    r.connected = true;
    r
}

fn chess_room(mut r: WaitingRoom, pad: bool) -> WaitingRoom {
    r.task = iq_lobby::Task::new("Kramnik Chess", "");
    r.tasks = vec!["Kramnik Chess".into()];
    r.set_my_controller(if pad { iq_lobby::Controller::Kind("gamepad".into()) } else { iq_lobby::Controller::Keyboard });
    use iq_sgwplay::controls::with_keys;
    r.on_pad = pad;
    let w = &mut r.words;
    w.start = with_keys("Start", "Enter", "A", pad);
    w.not_ready = with_keys("Not ready", "Enter", "A", pad);
    w.cancel = with_keys("Cancel", "Esc", "B", pad);
    w.leave = with_keys("Leave Table", "Esc", "B", pad);
    w.guest_head = "The host sets the game. The board opens when every player has pressed Start.".into();
    w.host_mark = "(the host)".into();
    w.stop_watching = with_keys("Stop watching", "Esc", "B", pad);
    r
}

fn seat_of(c: Color) -> usize {
    if c == Color::W { 0 } else { 1 }
}

pub struct Net {
    pub link: Link,
    pub rx: Receiver<Event>,
    pub my_name: String,
    pub host_colour: Color,
    pub is_host: bool,
    pub connected: bool,
    pub chat: Vec<String>,
    pub watcher_chat: bool,
    pub control: Control,
    pub control_b: Option<Control>,
    pub peer_clock: Option<f64>,
    pub peer_aids: Option<Vec<String>>,
    pub sent_aids: Option<Vec<String>>,
    pub room: Option<WaitingRoom>,
    sent_room: Option<(char, clock::Sides)>,
    sent_view: Option<usize>,
    pub addr: Option<(String, u16)>,
    pub peer_rating: Option<i64>,
    pub sent_rule: Option<bool>,
    pub watch: crate::watch::WatchNet,
}

impl Net {
    fn new(link: Link, rx: Receiver<Event>, my_name: &str, host_colour: Color, is_host: bool) -> Net {
        Net {
            link,
            rx,
            my_name: my_name.into(),
            host_colour,
            is_host,
            connected: false,
            chat: vec![],
            watcher_chat: true,
            control: Control::Untimed,
            control_b: None,
            peer_clock: None,
            peer_aids: None,
            sent_aids: None,
            room: None,
            sent_room: None,
            sent_view: None,
            addr: None,
            peer_rating: None,
            sent_rule: None,
            watch: Default::default(),
        }
    }

    pub(crate) fn room_sent_clear(&mut self) {
        self.sent_room = None;
    }

    pub fn sides(&self) -> clock::Sides {
        [self.control, self.control_b.unwrap_or(self.control)]
    }

    pub fn set_sides(&mut self, s: clock::Sides) {
        self.control = s[0];
        self.control_b = (s[1] != s[0]).then_some(s[1]);
    }
}

pub const WATCHER_CHAT_OFF: &str = "The host has turned the watchers' chat off.";
const CHAT_KEEP: usize = 400;

pub fn chat_clean(text: &str) -> String {
    let one: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    one.trim().chars().take(kramnik::net::CHAT_MAX).collect::<String>().trim_end().to_string()
}

pub fn chat_line_of(name: &str, watching: bool, text: &str) -> String {
    if watching { format!("{name} (watching): {text}") } else { format!("{name}: {text}") }
}

fn chat_msg(from: &str, watching: bool, text: &str) -> [(&'static str, serde_json::Value); 4] {
    [("t", serde_json::json!("chat")), ("text", serde_json::json!(text)), ("from", serde_json::json!(from)), ("watching", serde_json::json!(watching))]
}

fn push_chat(chat: &mut Vec<String>, line: String) {
    chat.push(line);
    if chat.len() > CHAT_KEEP {
        chat.drain(..chat.len() - CHAT_KEEP);
    }
}

fn name_of(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

impl App {
    pub fn peer_name(&self) -> String {
        self.net.as_ref().map(|n| n.link.peer_name()).filter(|s| !s.is_empty()).unwrap_or_else(|| "opponent".into())
    }

    fn net_reset_game(&mut self, colour: Color) {
        self.token.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.thinking = false;
        self.review = None;
        self.keep_aids_record();
        self.game = Game::new(Mode::Net, colour);
        self.clock = Clock::with_sides(self.net.as_ref().map_or([Control::Untimed; 2], |n| n.sides()));
        self.rated = None;
        self.orient = colour;
        self.selected = None;
        self.targets.clear();
        self.pending.clear();
        self.offer = None;
        self.two_players = false;
        self.multiplayer_aids_off();
        self.left = None;
        self.left_note = None;
    }

    pub fn start_hosting(&mut self, name: &str, port: u16, colour: Color, password: &str, address: Option<&str>) -> bool {
        self.leave_quietly();
        let mut link = Link::new(name, password, None);
        if !link.host(port, address) {
            self.note = format!("Could not listen on TCP port {port}.");
            return false;
        }
        let rx = link.events();
        let port = link.port;
        let mut net = Net::new(link, rx, name, colour, true);
        if !self.together.local_net {
            let seat = seat_of(colour);
            let mut room = chess_room(WaitingRoom::host(GAME, iq_lobby::StartRule::EveryoneReady, name, &SEATS, seat, None, net.link.port, iq_sgwplay::browser::room_addresses()), self.pad_prompts());
            self.add_target = Some(("127.0.0.1".into(), net.link.port as i64, password.to_string()));
            room.add_here = self.new_add_here();
            room.kick = true;
            net.room = Some(room);
            net.link.allow_watchers(iq_lobby::MAX_WATCHERS);
        }
        self.net = Some(net);
        self.net_reset_game(colour);
        let heard = self.announce_table();
        self.note = format!(
            "Hosting on TCP {port} — waiting for an opponent{}.",
            if heard { " (heard on the local network; over Tailscale they type this computer's address)" } else { "" }
        );
        true
    }

    pub fn start_joining(&mut self, name: &str, host: &str, port: u16, password: &str) {
        self.start_joining_as(name, host, port, password, false);
    }

    pub fn start_watching(&mut self, name: &str, host: &str, port: u16, password: &str) {
        self.start_joining_as(name, host, port, password, true);
    }

    fn start_joining_as(&mut self, name: &str, host: &str, port: u16, password: &str, watch: bool) {
        self.leave_quietly();
        let mut link = Link::new(name, password, None);
        let rx = link.events();
        link.offer_room();
        if watch {
            link.offer_watch();
        }
        let mut net = Net::new(link, rx, name, Color::W, false);
        net.watch.on = watch;
        let mut room = chess_room(WaitingRoom::guest(GAME, iq_lobby::StartRule::EveryoneReady, name, &SEATS, &format!("Connecting to {host}:{port} ...")), self.pad_prompts());
        room.watching = watch;
        room.rejoin = Some((host.to_string(), port));
        self.add_target = Some((host.to_string(), port as i64, password.to_string()));
        room.add_here = self.new_add_here();
        net.room = Some(room);
        net.addr = Some((host.to_string(), port));
        self.net = Some(net);
        self.net_reset_game(Color::W);
        self.token.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.thinking = false;
        self.note = format!("Connecting to {host}:{port} ...");
        if let Some(n) = self.net.as_mut() {
            n.link.join(host, port);
        }
    }

    fn announce_table(&mut self) -> bool {
        let Some(n) = self.net.as_ref().filter(|n| n.is_host) else { return false };
        let (port, name) = (n.link.port, n.my_name.clone());
        self.announcer.locked = n.link.locked();
        self.announce && !self.together.local_net && self.announcer.start(port as i64, &format!("{name}'s Kramnik chess game"), &name, 2, env!("CARGO_PKG_VERSION")).is_ok()
    }

    fn new_add_here(&self) -> Option<iq_lobby::AddHere> {
        (!self.child && self.add_target.is_some()).then(|| {
            let mut a = iq_lobby::AddHere::new(self.free_add_devices(), iq_sgwplay::local::monitor_names());
            iq_sgwplay::local::room_add_limit(&mut a, &kramnik::together::rules(), 1 + self.added_envs.len());
            a
        })
    }

    fn free_add_devices(&self) -> Vec<(String, String)> {
        let mut taken = self.added_devices.clone();
        taken.extend(self.pad_owners.mine().iter().cloned());
        iq_sgwplay::local::free_devices(&self.pad_list, &taken)
    }

    fn room_mut(&mut self) -> Option<&mut WaitingRoom> {
        self.net.as_mut().and_then(|n| n.room.as_mut())
    }

    pub fn room_add_toggle(&mut self) {
        let devs = self.free_add_devices();
        if let Some(r) = self.room_mut() {
            if let Some(a) = r.add_here.as_mut() {
                a.set_devices(devs);
            }
            r.add_toggle();
        }
    }

    pub fn room_add_step(&mut self, which: i32, d: i32) {
        if let Some(r) = self.room_mut() {
            r.add_step(which, d);
        }
    }

    pub fn room_add_name(&mut self, text: &str) {
        if let Some(r) = self.room_mut() {
            r.add_name(text);
        }
    }

    pub fn join_locals(&mut self, extra: &[iq_sgwplay::seats::Seat]) {
        let Some((host, port, password)) = self.add_target.clone() else { return };
        let src = &mut *self.pad_source;
        let envs = iq_sgwplay::local::join_together_envs(extra, &host, port, &password, &mut |d: &str| iq_pad::seat::stable_id(src, d));
        for s in extra {
            self.pad_owners.give(&s.device);
        }
        for (s, env) in extra.iter().zip(envs) {
            self.added_devices.push(s.device.clone());
            if self.spawn_children {
                if let Ok(c) = iq_sgwplay::local::spawn_copy("chess", &env) {
                    self.children.push(c);
                }
            }
            self.added_envs.push(env);
        }
        let here = 1 + self.added_envs.len();
        if let Some(a) = self.room_mut().and_then(|r| r.add_here.as_mut()) {
            a.here = here;
        }
    }

    pub fn room_add_confirm(&mut self) {
        let Some((host, port, password)) = self.add_target.clone() else { return };
        let free = self.net.as_ref().and_then(|n| n.room.as_ref()).and_then(|r| r.who.iter().position(|w| w.is_none()));
        let Some(req) = self.room_mut().and_then(|r| r.add_confirm()) else { return };
        let device = iq_pad::seat::stable_id(&mut *self.pad_source, &req.device);
        let mut env = iq_sgwplay::local::add_env(&device, req.screen, &req.name, "", &host, port, &password);
        if let (Some(k), Some(e)) = (free, env.iter_mut().find(|(k, _)| k == "SGW_SEAT")) {
            e.1 = k.to_string();
        }
        self.added_devices.push(req.device.clone());
        self.pad_owners.give(&req.device);
        if self.spawn_children {
            match iq_sgwplay::local::spawn_copy("chess", &env) {
                Ok(c) => self.children.push(c),
                Err(e) => {
                    if let Some(a) = self.room_mut().and_then(|r| r.add_here.as_mut()) {
                        a.failed(&format!("The window for {} could not be started: {e}", req.name));
                    }
                }
            }
        }
        self.added_envs.push(env);
    }

    pub fn in_room(&self) -> bool {
        !self.child && self.net.as_ref().is_some_and(|n| n.room.is_some())
    }

    pub fn room_ready(&mut self) {
        if self.host_watches() {
            self.note = "You only watch: the game starts when both players have pressed Start.".into();
            return;
        }
        let Some(n) = self.net.as_mut() else { return };
        let Some(on) = n.room.as_mut().and_then(|r| r.toggle_ready()) else { return };
        if n.connected {
            n.link.send_ready(on);
        }
        self.room_maybe_start();
    }

    pub fn room_password_retry(&mut self, password: &str) {
        let Some(r) = self.net.as_mut().and_then(|n| n.room.as_mut()).filter(|r| !r.is_host) else { return };
        let Some((host, port)) = r.password_retry() else { return };
        let name = r.my_name().to_string();
        self.start_joining(&name, &host, port, password);
    }

    pub fn room_leave(&mut self) {
        if self.net.as_ref().is_some_and(|n| n.room.is_some()) {
            self.leave_network();
            self.note = "You left the waiting room.".into();
        }
    }

    pub(crate) fn room_maybe_start(&mut self) {
        let Some(n) = self.net.as_mut() else { return };
        if !(n.is_host && n.connected && n.room.as_ref().is_some_and(|r| r.everyone_ready())) {
            return;
        }
        n.room = None;
        let hc = n.host_colour;
        self.host_starts(hc);
    }

    fn send_room_if_changed(&mut self) {
        let sides = self.table_sides();
        let shown = self.host_watch_peer_sees();
        let Some(n) = self.net.as_mut().filter(|n| n.is_host && n.room.is_some() && n.connected) else { return };
        let guest = if n.host_colour == Color::W { 'b' } else { 'w' };
        if n.sent_room != Some((guest, sides)) {
            n.set_sides(sides);
            let (kind, args) = clock::kind_args(sides[0]);
            let b = (sides[0] != sides[1]).then(|| clock::kind_args(sides[1]));
            n.link.send(&n.link.room_message(shown.as_deref(), guest, kind, &args, b.as_ref().map(|(k, a)| (*k, a.as_slice()))));
            n.sent_room = Some((guest, sides));
        }
    }

    pub fn net_port(&self) -> u16 {
        self.net.as_ref().map_or(0, |n| n.link.port)
    }

    pub fn leave_quietly(&mut self) {
        self.left = None;
        self.announcer.stop();
        if let Some(n) = self.net.take() {
            n.link.close();
        }
    }

    pub fn leave_network(&mut self) {
        self.leave_quietly();
        self.add_target = None;
        self.added_devices.clear();
        self.pad_owners.reset();
        self.keys_off = self.pad_owners.keys_elsewhere();
        self.seat_title.clear();
        self.start_fresh();
    }

    pub fn net_new_game(&mut self) {
        let Some(n) = &self.net else { return };
        if !n.is_host || !n.connected || n.room.is_some() {
            return;
        }
        let colour = self.game.human.opp();
        self.host_starts(colour);
    }

    fn host_starts(&mut self, colour: Color) {
        let sides = self.table_sides();
        let (kind, args) = clock::kind_args(sides[0]);
        let b = (sides[0] != sides[1]).then(|| clock::kind_args(sides[1]));
        let shown = self.host_watch_peer_sees();
        let black = b.as_ref().map(|(k, a)| (*k, a.as_slice()));
        if let Some(n) = self.net.as_mut() {
            n.set_sides(sides);
            n.link.send(&n.link.start_message(shown.as_deref(), if colour.opp() == Color::W { 'w' } else { 'b' }, kind, &args, black));
        }
        self.host_watch_start(colour, kind, &args, black);
        self.start_net_game(colour);
    }

    fn start_net_game(&mut self, colour: Color) {
        if let Some(n) = self.net.as_mut() {
            n.room = None;
        }
        self.net_reset_game(colour);
        let now = self.now();
        self.clock.start(0, now);
        if let Some(n) = self.net.as_mut() {
            n.sent_aids = None;
            n.peer_clock = None;
            n.sent_view = None;
            n.sent_rule = None;
        }
        self.restart_aid_board();
        self.note = if self.host_watches() {
            format!("New game: {} plays {}, {} plays {}; you watch.", self.host_side_name(), name_of(colour), self.peer_name(), name_of(colour.opp()))
        } else {
            format!("New game against {} — you play {}.", self.peer_name(), name_of(colour))
        };
    }

    pub fn send_chat(&mut self, text: &str) -> bool {
        let text = chat_clean(text);
        if text.is_empty() {
            return false;
        }
        let Some(n) = self.net.as_mut() else { return false };
        if n.watch.on {
            if !n.connected {
                return false;
            }
            if !n.watcher_chat {
                self.note = WATCHER_CHAT_OFF.into();
                return false;
            }
            n.link.send_chat(&text);
            let line = chat_line_of(&n.my_name, true, &text);
            push_chat(&mut n.chat, line);
            return true;
        }
        if n.is_host {
            let watchers = !n.link.watcher_list().is_empty();
            if !n.connected && !watchers {
                self.note = "Nobody else is at the table yet: the chat starts when someone joins.".into();
                return false;
            }
            if n.connected {
                n.link.send_chat(&text);
            }
            let from = n.my_name.clone();
            n.link.send_watchers(&chat_msg(&from, false, &text));
            n.link.send_relay(&chat_msg(&from, false, &text));
        } else {
            if !n.connected {
                return false;
            }
            n.link.send_chat(&text);
        }
        let line = chat_line_of(&n.my_name, false, &text);
        push_chat(&mut n.chat, line);
        true
    }

    pub fn chat_text(&self) -> String {
        self.net.as_ref().map(|n| n.chat.join("\n")).unwrap_or_default()
    }

    pub fn chat_can_write(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.connected || (n.is_host && !n.watch.names.is_empty())) && (!self.watching() || self.net.as_ref().is_some_and(|n| n.watcher_chat))
    }

    pub fn chat_placeholder(&self) -> String {
        let Some(n) = self.net.as_ref() else { return String::new() };
        if n.watch.on {
            return if n.watcher_chat { "Write to everyone here" } else { "Chat off for watchers" }.into();
        }
        if n.watch.names.is_empty() { "Write to your opponent" } else { "Write to everyone here" }.into()
    }

    pub fn set_watcher_chat(&mut self, on: bool) {
        let Some(n) = self.net.as_mut().filter(|n| n.is_host) else { return };
        if n.watcher_chat == on {
            return;
        }
        n.watcher_chat = on;
        self.chat_line(if on { "The host lets the watchers chat.".into() } else { "The host has turned the watchers' chat off.".into() });
    }

    pub fn watcher_chat_on(&self) -> bool {
        self.net.as_ref().is_none_or(|n| n.watcher_chat)
    }

    pub(crate) fn watcher_chat(&mut self, id: u64, text: &str) {
        let Some(n) = self.net.as_mut().filter(|n| n.is_host) else { return };
        let text = chat_clean(text);
        if text.is_empty() {
            return;
        }
        if !n.watcher_chat {
            n.link.send_watcher(id, &[("t", serde_json::json!("refused")), ("why", serde_json::json!(WATCHER_CHAT_OFF))]);
            return;
        }
        let Some(name) = n.link.watcher_list().into_iter().find(|w| w.0 == id).map(|w| w.1) else { return };
        let msg = chat_msg(&name, true, &text);
        if n.connected {
            n.link.send(&msg);
        }
        n.link.send_watchers_except(id, &msg);
        n.link.send_relay(&msg);
        push_chat(&mut n.chat, chat_line_of(&name, true, &text));
    }

    pub(crate) fn chat_log_to(&mut self, id: u64) {
        let Some(n) = self.net.as_ref().filter(|n| n.is_host) else { return };
        let k = n.chat.len().saturating_sub(kramnik::net::CHAT_LOG);
        n.link.send_watcher(id, &[("t", serde_json::json!("chat_log")), ("lines", serde_json::json!(n.chat[k..]))]);
    }

    pub(crate) fn net_pump(&mut self) -> bool {
        let mut any = self.left_step();
        loop {
            let Some(e) = self.net.as_ref().and_then(|n| n.rx.try_recv().ok()) else { break };
            any = true;
            self.net_event(e);
        }
        self.host_watch_sync();
        self.send_room_if_changed();
        self.send_rule_if_changed();
        self.send_aids_if_changed();
        self.send_view_if_changed();
        self.watch_sync();
        any
    }

    fn send_view_if_changed(&mut self) {
        if self.game.mode != Mode::Net || self.game.over.is_none() {
            return;
        }
        let ply = self.review.unwrap_or(self.game.history.len());
        let Some(n) = self.net.as_mut().filter(|n| n.is_host && n.connected && n.room.is_none()) else { return };
        if n.sent_view != Some(ply) {
            n.sent_view = Some(ply);
            n.link.send(&[("t", serde_json::json!("view")), ("ply", serde_json::json!(ply))]);
            n.link.send_relay(&[("t", serde_json::json!("view")), ("ply", serde_json::json!(ply))]);
        }
    }

    fn send_aids_if_changed(&mut self) {
        if self.host_watches() {
            return;
        }
        let ready = self.net.as_ref().is_some_and(|n| n.connected && n.room.is_none()) && self.game.mode == Mode::Net;
        if !ready {
            return;
        }
        let mine = self.my_aid_names();
        let ids = self.my_aid_ids();
        if let Some(n) = self.net.as_mut() {
            if n.sent_aids.as_ref() != Some(&mine) {
                n.link.send_aids(&mine, &ids);
                n.sent_aids = Some(mine);
            }
        }
        self.update_aid_board();
    }

    pub(crate) fn table_line(&mut self, s: String) {
        if let Some(n) = self.net.as_ref().filter(|n| n.is_host && n.connected) {
            n.link.send(&chat_msg("", false, &s));
        }
        if let Some(n) = self.net.as_ref().filter(|n| n.is_host) {
            n.link.send_relay(&chat_msg("", false, &s));
        }
        self.chat_line(s);
    }

    pub(crate) fn chat_line_only(&mut self, s: String) {
        if let Some(n) = self.net.as_mut() {
            push_chat(&mut n.chat, s);
        }
    }

    pub(crate) fn chat_line(&mut self, s: String) {
        if let Some(n) = self.net.as_mut() {
            if n.is_host {
                n.link.send_watchers(&chat_msg("", false, &s));
            }
            push_chat(&mut n.chat, s);
        }
    }

    pub(crate) fn net_event(&mut self, e: Event) {
        match &e {
            Event::SeatGuest(id, name) => return self.seat_guest_came(*id, name),
            Event::Relay(id, msg) => return self.relay_event(*id, msg),
            Event::WatcherLeft(id, name) if self.seat_player_went(*id, name) => return,
            _ => {}
        }
        if self.watch_event(&e) {
            return;
        }
        match e {
            Event::Closed(why) | Event::Lost(why) if self.host_watch_peer_left(&why) => {}
            Event::Closed(why) | Event::Lost(why) if self.watching() && !self.host_watches() && !self.net.as_ref().is_some_and(|n| n.room.is_some()) => {
                self.leave_quietly();
                self.multiplayer_aids_back();
                self.note = format!("You stopped watching: {why}.");
            }
            Event::Connected(peer) => {
                let host = self.net.as_ref().is_some_and(|n| n.is_host);
                let hw = self.host_watches();
                if let Some(n) = self.net.as_mut() {
                    n.connected = true;
                    if hw {
                        if !n.watch.relay_colour.is_empty() {
                            n.link.send(&[("t", serde_json::json!("pc")), ("pc", serde_json::json!(n.watch.relay_colour))]);
                        }
                    } else if !self.seat_colour.is_empty() {
                        match self.profile.as_ref().map(|p| p.rating) {
                            Some(r) => n.link.send(&[("t", serde_json::json!("pc")), ("pc", serde_json::json!(self.seat_colour)), ("rating", serde_json::json!(r))]),
                            None => n.link.send(&[("t", serde_json::json!("pc")), ("pc", serde_json::json!(self.seat_colour))]),
                        }
                    }
                }
                if host && self.left_rejoin(&peer) {
                    return;
                }
                if host {
                    if let Some(n) = self.net.as_mut() {
                        n.watch.tell_again();
                    }
                    self.announcer.stop();
                    self.chat_line(format!("{peer} joined."));
                    let room = !self.together.local_net && self.net.as_ref().is_some_and(|n| n.link.peer_has_room());
                    if room {
                        if let Some(n) = self.net.as_mut() {
                            let guest_seat = seat_of(n.host_colour.opp());
                            if let Some(r) = n.room.as_mut() {
                                r.joined(guest_seat, &peer, None);
                            }
                            n.sent_room = None;
                        }
                        self.send_room_if_changed();
                        if let Some(n) = self.net.as_ref().filter(|n| n.room.as_ref().is_some_and(|r| r.me_ready())) {
                            n.link.send_ready(true);
                        }
                    } else {
                        if let Some(n) = self.net.as_mut() {
                            n.room = None;
                        }
                        let hc = self.net.as_ref().map_or(Color::W, |n| n.host_colour);
                        self.host_starts(hc);
                    }
                } else {
                    self.chat_line(format!("Playing {peer}."));
                }
            }
            Event::Room(c) => {
                if let Some(n) = self.net.as_mut() {
                    if n.watch.on {
                        n.watch.on = false;
                        if let Some(r) = n.room.as_mut() {
                            r.become_player();
                        }
                        self.note = "A seat came free: you play now.".into();
                    }
                    n.host_colour = if c == 'b' { Color::W } else { Color::B };
                    let (hs, me) = (seat_of(n.host_colour), seat_of(n.host_colour.opp()));
                    let host = n.link.peer_name();
                    if let Some(r) = n.room.as_mut() {
                        r.host_said(&host, hs, me, None);
                    }
                }
            }
            Event::Ready(on) => {
                if let Some(n) = self.net.as_mut() {
                    let seat = seat_of(if n.is_host { n.host_colour.opp() } else { n.host_colour });
                    if let Some(r) = n.room.as_mut() {
                        r.ready_from(seat, on);
                    }
                }
                self.room_maybe_start();
            }
            Event::Started(c) => {
                let colour = if c == 'b' { Color::B } else { Color::W };
                self.start_net_game(colour);
            }
            Event::Moved(ply, san) => {
                let ok = ply == self.game.history.len() as i64 && self.game.over.is_none() && self.game.turn != self.game.human;
                let m = if ok { self.game.move_from_san(&san) } else { None };
                match m {
                    Some(m) => {
                        self.review = None;
                        let peer = self.net.as_mut().and_then(|n| n.peer_clock.take());
                        let mover = if self.game.turn == Color::W { 0 } else { 1 };
                        let now = self.now();
                        if let Some(ms) = peer {
                            self.clock.set_left(mover, ms + 1.0, now);
                        }
                        self.play_inner(m, true);
                        if let Some(ms) = peer {
                            let now = self.now();
                            self.clock.set_left(mover, ms, now);
                        }
                    }
                    None => {
                        let why = format!(
                            "{} sent a move this board cannot play ({san} at ply {ply}); the connection was closed.",
                            self.peer_name()
                        );
                        self.chat_line(why.clone());
                        if let Some(n) = &self.net {
                            n.link.close();
                        }
                        self.note = why;
                    }
                }
            }
            Event::DrawOffered if self.host_watches() => self.note = format!("{} offers a draw.", self.peer_name()),
            Event::DrawOffered => {
                if self.game.over.is_none() {
                    self.offer = Some(format!("{} offers a draw.", self.peer_name()));
                }
            }
            Event::DrawAnswered(accepted) => {
                if accepted && self.game.over.is_none() {
                    self.game.over = Some(Over::Draw { reason: "by agreement" });
                    let now = self.now();
                    self.clock.stop(now);
                }
                self.note = if accepted { String::new() } else { format!("{} declines the draw — play on.", self.peer_name()) };
            }
            Event::Resigned => {
                if self.game.over.is_none() {
                    self.game.over = Some(Over::Resign { winner: self.game.human });
                    self.offer = None;
                    let now = self.now();
                    self.clock.stop(now);
                }
            }
            Event::TimeControl(kind, args) => {
                if let Some(n) = self.net.as_mut() {
                    n.control = clock::from_kind_args(&kind, &args);
                    n.control_b = None;
                }
            }
            Event::TimeControlBlack(kind, args) => {
                if let Some(n) = self.net.as_mut() {
                    n.control_b = Some(clock::from_kind_args(&kind, &args));
                }
            }
            Event::MoverClock(ms) => {
                if let Some(n) = self.net.as_mut() {
                    n.peer_clock = Some(ms);
                }
            }
            Event::Timeout => {
                if self.game.over.is_none() && self.game.mode == Mode::Net && self.clock.timed() {
                    let c = if self.game.human == Color::W { 1 } else { 0 };
                    let now = self.now();
                    self.clock.set_left(c, 0.0, now);
                    self.flag_fell(c, now);
                }
            }
            Event::PeerColour(c) => {
                let host = self.net.as_ref().is_some_and(|n| n.is_host);
                if !host {
                    let mine = iq_sgwplay::seats::own_or_free_colour(&self.seat_colour, &[c.clone()]);
                    if mine != self.seat_colour {
                        self.seat_colour = mine;
                        if let Some(n) = self.net.as_ref() {
                            n.link.send(&[("t", serde_json::json!("pc")), ("pc", serde_json::json!(self.seat_colour))]);
                        }
                    }
                }
                self.peer_colour = c;
            }
            Event::View(ply) => {
                if self.game.mode == Mode::Net && self.game.over.is_some() && ply >= 0 {
                    let ply = (ply as usize).min(self.game.history.len());
                    if self.review.unwrap_or(self.game.history.len()) != ply {
                        self.go_to(ply);
                    }
                }
            }
            Event::AidRule(off) => {
                self.aids_rule_known = true;
                self.apply_aids_rule(off);
            }
            Event::Aids(names) => {
                if let Some(n) = self.net.as_mut() {
                    n.peer_aids = Some(names);
                }
            }
            Event::Chat(text) => {
                let text = chat_clean(&text);
                if text.is_empty() {
                    return;
                }
                let peer = self.peer_name();
                if let Some(n) = self.net.as_mut() {
                    if n.is_host {
                        n.link.send_watchers(&chat_msg(&peer, false, &text));
                        n.link.send_relay(&chat_msg(&peer, false, &text));
                    }
                    push_chat(&mut n.chat, chat_line_of(&peer, false, &text));
                }
            }
            Event::ChatFrom(from, watching, text) => {
                let line = if from.is_empty() { text } else { chat_line_of(&from, watching, &chat_clean(&text)) };
                if let Some(n) = self.net.as_mut() {
                    push_chat(&mut n.chat, line);
                }
            }
            Event::ChatLog(lines) => {
                if let Some(n) = self.net.as_mut() {
                    n.chat = lines;
                }
            }
            Event::WatcherChat(id, text) => self.watcher_chat(id, &text),
            Event::PeerRating(r) => {
                if let Some(n) = self.net.as_mut() {
                    n.peer_rating = Some(r);
                }
            }
            Event::Resume(v) => self.left_resume_from_host(&v),
            Event::Lost(why) if self.left_lost() => self.chat_line(why),
            Event::Closed(why) if self.left_closed() => self.chat_line(why),
            Event::Closed(why) | Event::Lost(why) => {
                self.chat_line(why.clone());
                let now = self.now();
                self.clock.stop(now);
                if let Some(n) = self.net.as_mut() {
                    n.connected = false;
                    n.sent_room = None;
                }
                let host = self.net.as_ref().is_some_and(|n| n.is_host);
                let mut in_room = false;
                let mut free = None;
                if let Some(n) = self.net.as_mut() {
                    let seat = seat_of(n.host_colour.opp());
                    if let Some(r) = n.room.as_mut() {
                        r.left(Some(seat), &why);
                        in_room = true;
                        free = Some(seat);
                    }
                }
                if let (true, Some(seat)) = (host, free) {
                    if self.watcher_takes_seat(seat) {
                        if let Some(n) = self.net.as_ref().filter(|n| n.room.as_ref().is_some_and(|r| r.me_ready())) {
                            n.link.send_ready(true);
                        }
                        return;
                    }
                }
                if in_room && host {
                    self.announce_table();
                }
                let why = match self.net.as_ref().and_then(|n| n.addr.clone()).filter(|_| !host && !self.net.as_ref().is_some_and(|n| n.room.as_ref().is_some_and(|r| r.connected))) {
                    Some((h, p)) if ["refused", "timed out", "unreachable", "lookup", "not known"].iter().any(|w| why.contains(w)) => iq_lobby::unreachable(&format!("{h}:{p}"), &why),
                    _ => why,
                };
                if let Some(r) = self.net.as_mut().and_then(|n| n.room.as_mut()).filter(|r| !r.is_host && !r.connected) {
                    r.note = why.clone();
                }
                self.note = if host { format!("{why} — waiting for another opponent.") } else { why };
            }
            Event::Watcher(..) | Event::WatcherLeft(..) | Event::WatcherAids(..) | Event::Watch(_) | Event::Watchers(_) | Event::Refused(_) => {}
            Event::SeatGuest(..) | Event::Relay(..) => {}
        }
    }
}

impl App {
    pub fn room_view(&self) -> Option<RoomView> {
        if !self.in_room() {
            return None;
        }
        let n = self.net.as_ref()?;
        let mut r = n.room.clone()?;
        let sides = if n.is_host { self.table_sides() } else { n.sides() };
        let control = sides[0];
        let time = match clock::handicap_line(sides) {
            Some(l) => l.trim_end_matches('.').to_string(),
            None => PRESETS.iter().find(|p| p.1 == control).map_or_else(|| clock::words(control), |p| p.0.to_string()),
        };
        let host_name = r.host_seat.and_then(|h| r.who[h].as_ref()).map_or_else(|| "the host".to_string(), |m| m.name.clone());
        let guest_name = r.who[seat_of(n.host_colour.opp())].as_ref().map_or_else(|| "the player who joins".to_string(), |m| m.name.clone());
        r.settings = vec![
            format!("Set by the host ({host_name}):"),
            format!("Colours: {host_name} plays {}, {guest_name} plays {}.", name_of(n.host_colour), name_of(n.host_colour.opp())),
            format!("Time: {time}."),
            "Opponent: a person at another computer (no computer player).".into(),
            if n.is_host { "The player who joins sees these and cannot change them.".into() } else { "The colours and the time are set by the host.".into() },
        ];
        let (mine, theirs) = (iq_sgwplay::seats::colour_rgb(&self.seat_colour), iq_sgwplay::seats::colour_rgb(&self.peer_colour));
        if let Some(me) = r.me {
            r.set_colour(me, mine);
            for i in 0..r.who.len() {
                if i != me {
                    r.set_colour(i, theirs);
                }
            }
        }
        Some(r.view())
    }
}
