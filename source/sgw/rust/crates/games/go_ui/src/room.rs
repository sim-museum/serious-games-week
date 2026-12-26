// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Colour;
use iq_lobby::{Room, RoomView, StartRule};
use serde_json::json;

use crate::net::TableSettings;
use crate::App;

pub const GAME: &str = "Go";
pub const SEATS: [&str; 2] = ["Black", "White"];

pub fn seat_of(c: Colour) -> usize {
    if c == Colour::B { 0 } else { 1 }
}

fn rgb(key: &str) -> Option<iq_lobby::Rgb> {
    iq_sgwplay::seats::colour_rgb(key)
}

pub fn room_for_test(pad: bool) -> Room {
    let mut r = go_room(Room::guest(GAME, StartRule::EveryoneReady, "Bo", &SEATS, ""), pad);
    r.connected = true;
    r
}

pub(crate) fn go_room(mut r: Room, pad: bool) -> Room {
    r.task = iq_lobby::Task::new("Go", "");
    r.tasks = vec!["Go".into()];
    r.set_my_controller(if pad { iq_lobby::Controller::Kind("gamepad".into()) } else { iq_lobby::Controller::Keyboard });
    use iq_sgwplay::controls::with_keys;
    r.on_pad = pad;
    let w = &mut r.words;
    w.start = with_keys("Start", "Enter", "A", pad);
    w.not_ready = with_keys("Not ready", "Enter", "A", pad);
    w.cancel = with_keys("Cancel", "Esc", "B", pad);
    w.leave = with_keys("Leave Table", "Esc", "B", pad);
    w.guest_head = "The host sets the board. The game and the clock start when both players have pressed Start.".into();
    w.host_mark = "(the host)".into();
    w.stop_watching = with_keys("Stop watching", "Esc", "B", pad);
    r
}

pub fn settings_lines(host: &str, ts: &TableSettings) -> Vec<String> {
    let (x, y) = match ts.size.split_once(':') {
        Some((x, y)) => (x.trim().to_string(), y.trim().to_string()),
        None => (ts.size.trim().to_string(), ts.size.trim().to_string()),
    };
    let mut rules = ts.rules.clone();
    if let Some(f) = rules.get(0..1) {
        rules = f.to_uppercase() + &rules[1..];
    }
    let handicap = if ts.handicap >= 2 { format!("{} stones", ts.handicap) } else { "none".into() };
    let main = if ts.main_time > 0.0 { format!("{} minutes, then ", ts.main_time) } else { String::new() };
    let over = match ts.canadian {
        Some((stones, minutes)) => format!("{stones} stones in {minutes} minutes (Canadian)"),
        None => format!("{} periods of {} seconds (byo-yomi)", ts.byo_periods, ts.byo_length),
    };
    vec![
        format!("Set by the host ({host}):"),
        format!("Board {x}x{y}, komi {}, {rules} rules, handicap: {handicap}.", ts.komi),
        match ts.side_limits() {
            Some([b, w]) => format!("Clock: Black {b}, White {w} (time handicap)."),
            None => format!("Clock: {main}{over}."),
        },
    ]
}

impl App {
    pub fn open_host_room(&mut self) {
        let Some(n) = self.net.as_mut().filter(|n| n.link.is_host) else { return };
        if n.host_colour != "B" && n.host_colour != "W" {
            let odd = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos()) % 2 == 1;
            n.host_colour = if odd { "W".into() } else { "B".into() };
        }
        let seat = if n.host_colour == "W" { 1 } else { 0 };
        let name = if n.name.trim().is_empty() { "Host".to_string() } else { n.name.clone() };
        let port = n.link.port;
        let mut r = go_room(Room::host(GAME, StartRule::EveryoneReady, &name, &SEATS, seat, rgb(&self.seat_colour), port, iq_sgwplay::browser::room_addresses()), self.pad_prompts());
        r.settings = settings_lines(&name, &TableSettings::from_cfg(&self.cfg));
        r.add_here = self.new_add_here();
        r.set_announce(self.announce);
        r.kick = true;
        self.room = Some(r);
        if let Some(n) = self.net.as_ref() {
            n.link.allow_watchers(iq_lobby::MAX_WATCHERS);
        }
    }

    pub fn room_kick(&mut self, row: usize) -> bool {
        let Some(target) = self.room.as_ref().and_then(|r| r.kick_target(row)) else { return false };
        let Some(n) = self.net.as_ref().filter(|n| n.link.is_host) else { return false };
        const WHY: &str = "the host sent you away from the table";
        let name = match &target {
            iq_lobby::KickTarget::Seat(s) => self.room.as_ref().and_then(|r| r.who.get(*s).cloned().flatten()).map(|m| m.name).unwrap_or_default(),
            iq_lobby::KickTarget::Watcher(id) => n.link.watcher_list().into_iter().find(|w| w.0 == *id).map(|w| w.1).unwrap_or_default(),
        };
        let done = match target {
            iq_lobby::KickTarget::Seat(_) if self.seat_player().is_some_and(|p| p.1 == name) => {
                let id = self.seat_player().map_or(0, |p| p.0);
                n.link.drop_watcher(id, WHY)
            }
            iq_lobby::KickTarget::Seat(_) => {
                n.link.drop_peer(WHY);
                let _ = self.room_closed(&format!("You sent {name} away"));
                true
            }
            iq_lobby::KickTarget::Watcher(id) => n.link.drop_watcher(id, WHY),
        };
        if done {
            self.net_status(format!("You sent {name} away from the table."), false);
        }
        done
    }

    pub fn open_guest_room(&mut self, name: &str, host: &str, port: u16) {
        let pad = self.pad_prompts();
        let mut r = go_room(Room::guest(GAME, StartRule::EveryoneReady, name, &SEATS, &format!("Connecting to {host}:{port} ...")), pad);
        r.rejoin = Some((host.to_string(), port));
        r.add_here = self.new_add_here();
        self.room = Some(r);
    }

    fn new_add_here(&self) -> Option<iq_lobby::AddHere> {
        (!self.child && self.add_target.is_some()).then(|| {
            let mut a = iq_lobby::AddHere::new(self.free_add_devices(), iq_sgwplay::local::monitor_names());
            iq_sgwplay::local::room_add_limit(&mut a, &crate::together_ui::rules(), 1 + self.added_envs.len());
            a
        })
    }

    fn free_add_devices(&self) -> Vec<(String, String)> {
        let mut taken = self.added_devices.clone();
        taken.extend(self.pad_owners.mine().iter().cloned());
        iq_sgwplay::local::free_devices(&self.pad_list, &taken)
    }

    pub fn room_add_toggle(&mut self) {
        let devs = self.free_add_devices();
        if let Some(r) = self.room.as_mut() {
            if let Some(a) = r.add_here.as_mut() {
                a.set_devices(devs);
            }
            r.add_toggle();
        }
    }

    pub fn room_add_step(&mut self, which: i32, d: i32) {
        if let Some(r) = self.room.as_mut() {
            r.add_step(which, d);
        }
    }

    pub fn room_add_name(&mut self, text: &str) {
        if let Some(r) = self.room.as_mut() {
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
                if let Ok(c) = iq_sgwplay::local::spawn_copy("go", &env) {
                    self.children.push(c);
                }
            }
            self.added_envs.push(env);
        }
        let here = 1 + self.added_envs.len();
        if let Some(a) = self.room.as_mut().and_then(|r| r.add_here.as_mut()) {
            a.here = here;
        }
    }

    pub fn room_add_confirm(&mut self) {
        let Some((host, port, password)) = self.add_target.clone() else { return };
        let free = self.room.as_ref().and_then(|r| r.who.iter().position(|w| w.is_none()));
        let Some(req) = self.room.as_mut().and_then(|r| r.add_confirm()) else { return };
        let device = iq_pad::seat::stable_id(&mut *self.pad_source, &req.device);
        let mut env = iq_sgwplay::local::add_env(&device, req.screen, &req.name, "", &host, port, &password);
        if let (Some(k), Some(e)) = (free, env.iter_mut().find(|(k, _)| k == "SGW_SEAT")) {
            e.1 = k.to_string();
        }
        self.added_devices.push(req.device.clone());
        self.pad_owners.give(&req.device);
        if self.spawn_children {
            match iq_sgwplay::local::spawn_copy("go", &env) {
                Ok(c) => self.children.push(c),
                Err(e) => {
                    if let Some(a) = self.room.as_mut().and_then(|r| r.add_here.as_mut()) {
                        a.failed(&format!("The window for {} could not be started: {e}", req.name));
                    }
                }
            }
        }
        self.added_envs.push(env);
    }

    pub fn room_password_retry(&mut self, password: &str) {
        let Some(r) = self.room.as_mut().filter(|r| !r.is_host) else { return };
        let Some((host, port)) = r.password_retry() else { return };
        let name = r.my_name().to_string();
        let joined = self.net_join_room(&name, &host, port, password, true);
        self.open_guest_room(&name, &host, port);
        if let Err(e) = joined {
            if let Some(r) = self.room.as_mut() {
                r.left(None, &e);
            }
        }
    }

    pub fn in_room(&self) -> bool {
        !self.child && self.room.is_some()
    }

    pub fn room_view(&self) -> Option<RoomView> {
        if !self.in_room() {
            return None;
        }
        self.room.as_ref().map(|r| r.view())
    }

    fn host_seat(&self) -> usize {
        self.room.as_ref().and_then(|r| r.host_seat).unwrap_or(0)
    }

    pub fn room_ready(&mut self) {
        let Some(on) = self.room.as_mut().and_then(|r| r.toggle_ready()) else { return };
        if let Some(n) = self.net.as_ref().filter(|n| n.link.connected()) {
            n.link.send(&[("t", json!("ready")), ("on", json!(on))]);
        }
        self.room_maybe_start();
    }

    pub fn room_leave(&mut self) {
        let Some(mut r) = self.room.take() else { return };
        let host = r.leave() == iq_lobby::Leaving::CloseTable;
        self.net_leave();
        self.stop_beacon();
        self.net_status(if host { "You closed the table." } else { "You left the waiting room." }, false);
    }

    pub(crate) fn room_maybe_start(&mut self) {
        let host = self.net.as_ref().is_some_and(|n| n.link.is_host && n.link.connected());
        if !host || !self.room.as_ref().is_some_and(|r| r.everyone_ready()) {
            return;
        }
        if self.room.as_mut().is_some_and(|r| r.start().is_ok()) {
            self.room = None;
            self.stop_beacon();
            let colour = if self.host_seat_colour() == "W" { Colour::W } else { Colour::B };
            self.net_start(colour);
            self.timer.paused = false;
        }
    }

    fn host_seat_colour(&self) -> String {
        self.net.as_ref().map(|n| n.host_colour.clone()).unwrap_or_else(|| "B".into())
    }

    pub fn room_send(&mut self, unready: bool) {
        let Some(r) = self.room.as_ref().filter(|r| r.is_host) else { return };
        let Some(n) = self.net.as_ref().filter(|n| n.link.connected()) else { return };
        let seat = r.host_seat.unwrap_or(0);
        let ready = r.me_ready();
        let name = match (self.host_watches(), self.seat_player()) {
            (true, Some((_, p))) => p,
            (true, None) => "Waiting for a player".to_string(),
            _ => r.my_name().to_string(),
        };
        let ready = if self.host_watches() { r.who.get(seat).and_then(|m| m.as_ref()).is_some_and(|m| m.ready) } else { ready };
        self.room_send_seat_player();
        n.link.send(&[
            ("t", json!("room")),
            ("name", json!(name)),
            ("seat", json!(seat)),
            ("pc", json!(self.seat_colour)),
            ("ready", json!(ready)),
            ("settings", json!(r.settings)),
            ("unready", json!(unready)),
            ("build", json!(n.link.build())),
        ]);
    }

    pub fn room_settings_changed(&mut self) {
        let ts = TableSettings::from_cfg(&self.cfg);
        let Some(r) = self.room.as_mut().filter(|r| r.is_host) else { return };
        let lines = settings_lines(&r.my_name().to_string(), &ts);
        if r.settings == lines {
            return;
        }
        r.settings = lines;
        for s in 0..SEATS.len() {
            r.ready_from(s, false);
        }
        self.room_send(true);
    }

    pub(crate) fn room_hello(&mut self, wants_room: bool) -> bool {
        if !wants_room || self.room.is_none() {
            return false;
        }
        let peer = self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default();
        let guest = 1 - self.host_seat();
        if let Some(r) = self.room.as_mut() {
            r.joined(guest, &peer, None);
        }
        if let Some(n) = self.net.as_mut() {
            n.watch.tell_again();
        }
        self.room_send(false);
        self.net_status(format!("{peer} joined the waiting room."), false);
        true
    }

    pub(crate) fn room_from_host(&mut self, msg: &go::netplay::Message) {
        let host_pc = msg.get("pc").and_then(|v| v.as_str()).unwrap_or("").to_string();
        self.seat_colour = crate::net::guest_colour(&self.seat_colour, &host_pc);
        self.peer_colour = host_pc.clone();
        let mine = self.seat_colour.clone();
        let Some(r) = self.room.as_mut() else { return };
        let name = msg.get("name").and_then(|v| v.as_str()).unwrap_or("Host").chars().take(24).collect::<String>();
        let hseat = msg.get("seat").and_then(|v| v.as_u64()).unwrap_or(0).min(1) as usize;
        r.host_said(&name, hseat, 1 - hseat, rgb(&mine));
        r.set_colour(hseat, rgb(&host_pc));
        r.ready_from(hseat, msg.get("ready").and_then(|v| v.as_bool()).unwrap_or(false));
        r.settings = msg.get("settings").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).take(8).map(|t| t.chars().take(120).collect()).collect()).unwrap_or_default();
        let unready = msg.get("unready").and_then(|v| v.as_bool()).unwrap_or(false) && r.me_ready();
        if unready {
            r.toggle_ready();
            self.net_status("The host changed the board: press Start again when you are ready.", false);
        }
        if let Some(n) = &self.net {
            n.link.send(&[("t", json!("pc")), ("pc", json!(mine))]);
            if unready {
                n.link.send(&[("t", json!("ready")), ("on", json!(false))]);
            }
        }
    }

    pub(crate) fn room_ready_from_peer(&mut self, on: bool) {
        let host = self.net.as_ref().is_some_and(|n| n.link.is_host);
        let Some(r) = self.room.as_mut() else { return };
        let other = if host { 1 - r.host_seat.unwrap_or(0) } else { r.host_seat.unwrap_or(0) };
        r.ready_from(other, on);
        self.room_maybe_start();
    }

    pub(crate) fn room_guest_colour(&mut self) {
        let c = rgb(&self.peer_colour);
        let guest = 1 - self.host_seat();
        if let Some(r) = self.room.as_mut().filter(|r| r.is_host) {
            r.set_colour(guest, c);
        }
    }

    pub(crate) fn room_closed(&mut self, why: &str) -> bool {
        let host = self.net.as_ref().is_some_and(|n| n.link.is_host);
        let guest = 1 - self.host_seat();
        let Some(r) = self.room.as_mut() else { return false };
        if host {
            r.left(Some(guest), why);
            if self.watcher_takes_seat(guest) {
                return true;
            }
            self.net_status(format!("{why} -- waiting for another player in the waiting room"), false);
        } else {
            r.left(None, why);
            self.net = None;
            self.net_status(why.to_string(), false);
        }
        true
    }

    pub(crate) fn sync_beacon(&mut self) {
        let want = self.announce && self.room.as_ref().is_some_and(|r| r.announcing());
        if want && self.together.beacon.is_none() {
            let Some((port, name, locked)) = self.net.as_ref().map(|n| (n.link.port as i64, n.name.clone(), n.link.locked())) else { return };
            self.start_beacon(port, &name, locked);
        } else if !want && self.together.beacon.is_some() {
            self.stop_beacon();
        }
    }
}
