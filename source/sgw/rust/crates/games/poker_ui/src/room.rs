// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_lobby::{Leaving, Member, Room, RoomView, StartRule};
use poker::game::{BLIND_LEVELS, HANDS_PER_BLIND_LEVEL};
use poker::net::protocol::Msg;
use serde_json::{json, Value};

use crate::App;

pub const GAME: &str = "Poker";
pub const ROOM_MSG: &str = "WAITING_ROOM";
pub const SEAT_TAKEN: &str = "That seat is taken: another player was first. Click a free one.";

fn seat_names(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("Seat {i}")).collect()
}

fn rgb(key: &str) -> Option<iq_lobby::Rgb> {
    iq_sgwplay::seats::colour_rgb(key)
}

pub fn room_for_test(pad: bool) -> Room {
    let mut r = poker_room(Room::guest(GAME, StartRule::HostDecides, "Bo", &["Seat 1", "Seat 2"], ""), pad);
    r.connected = true;
    r.pick_seats = true;
    r
}

fn poker_room(mut r: Room, pad: bool) -> Room {
    r.task = iq_lobby::Task::new("Poker", "");
    r.tasks = vec!["Poker".into()];
    r.set_my_controller(if pad { iq_lobby::Controller::Kind("gamepad".into()) } else { iq_lobby::Controller::Keyboard });
    use iq_sgwplay::controls::with_keys;
    r.on_pad = pad;
    let w = &mut r.words;
    w.start = with_keys("Start Game", "Enter", "A", pad);
    w.cancel = with_keys("Cancel", "Esc", "B", pad);
    w.leave = with_keys("Leave Table", "Esc", "B", pad);
    w.free_host = "open: waiting for a player to join (sits out until then)".into();
    w.free_guest = "free: click to sit here".into();
    w.guest_head = "The host sets the table and starts the game. Click a free seat to move there; an open seat sits out until a player takes it.".into();
    r
}

fn seat_json(m: &Option<Member>, pc: &str) -> Value {
    match m {
        None => json!({"who": "", "kind": "open", "pc": ""}),
        Some(m) if m.computer => json!({"who": m.name, "kind": "computer", "pc": ""}),
        Some(m) => json!({"who": m.name, "kind": "person", "pc": pc}),
    }
}

impl App {
    pub(crate) fn open_host_room(&mut self, host_name: &str, port: u16, addresses: Vec<(String, String)>) {
        let n = self.sess.window().g.players.len();
        let names = seat_names(n);
        let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let mut r = poker_room(Room::host(GAME, StartRule::HostDecides, host_name, &refs, 0, rgb(&self.seat_colour), port, addresses), self.pad_last);
        r.set_announce(self.beacon.is_some());
        r.add_here = self.new_add_here();
        self.room = Some(r);
        self.room_hand0 = self.sess.window().g.hand_number;
        self.room_sent.clear();
        self.room_sync();
    }

    pub fn in_room(&self) -> bool {
        self.room.is_some()
    }

    pub fn room_view(&self) -> Option<RoomView> {
        self.room.as_ref().map(|r| r.view())
    }

    fn room_settings(&self, host: &str, computers: &[usize]) -> Vec<String> {
        let w = self.sess.window();
        let (sb, bb) = BLIND_LEVELS[w.g.blind_level.min(BLIND_LEVELS.len() - 1)];
        let stacks: Vec<i64> = w.g.players.iter().enumerate().filter(|(s, _)| !w.open_seats.contains(s) || w.network_seats.contains(s)).map(|(_, p)| p.stack).collect();
        let (lo, hi) = (stacks.iter().copied().min().unwrap_or(0), stacks.iter().copied().max().unwrap_or(0));
        let stack = if lo == hi { format!("Stacks: ${lo} each.") } else { format!("Stacks: from ${lo} to ${hi}, as the host's game has them.") };
        let nums: Vec<String> = computers.iter().map(|s| (s + 1).to_string()).collect();
        let bots = match nums.len() {
            0 => "Computer players: none.".to_string(),
            1 => format!("Computer players: Seat {}.", nums[0]),
            n => format!("Computer players: Seats {} and {}.", nums[..n - 1].join(", "), nums[n - 1]),
        };
        vec![format!("Set by the host ({host}):"), format!("Blinds: ${sb}/${bb}, going up every {HANDS_PER_BLIND_LEVEL} hands."), stack, bots]
    }

    pub(crate) fn room_sync(&mut self) {
        let Some(r) = self.room.as_ref() else { return };
        if !r.is_host {
            return;
        }
        let w = self.sess.window();
        if self.in_hand || w.g.hand_number != self.room_hand0 || !self.sess.server().is_running() {
            self.room = None;
            self.sync_beacon();
            return;
        }
        let host = r.my_name().to_string();
        let mut rows: Vec<(usize, Option<Member>, String)> = vec![];
        let mut computers: Vec<usize> = vec![];
        for (s, p) in w.g.players.iter().enumerate() {
            let pc = if s == 0 { self.seat_colour.clone() } else { self.table_colours.get(&s).cloned().unwrap_or_default() };
            let local = self.local_seats.iter().find(|(i, _, _)| *i == s);
            let m = if s == 0 {
                Some(Member::person(&host, rgb(&pc)))
            } else if w.network_seats.contains(&s) {
                Some(Member::person(&p.name, rgb(&pc)))
            } else if let Some((_, _, name)) = local {
                Some(Member::person(name, rgb(&pc)))
            } else if w.open_seats.contains(&s) || self.started_copies.iter().any(|(i, _)| *i as usize == s) {
                None
            } else {
                computers.push(s);
                continue;
            };
            rows.push((s, m, pc));
        }
        let settings = self.room_settings(&host, &computers);
        self.room_seats = rows.iter().map(|(s, _, _)| *s).collect();
        let Some(r) = self.room.as_mut() else { return };
        let names: Vec<String> = rows.iter().map(|(s, _, _)| format!("Seat {}", s + 1)).collect();
        if r.seats != names {
            r.seats = names;
            r.who = vec![None; rows.len()];
        }
        for (i, (_, m, _)) in rows.iter().enumerate() {
            r.set_member(i, m.clone());
        }
        r.settings = settings;
        let (people, all) = (r.people(), self.sess.window().g.players.len());
        r.status_line = Some(format!("{people}/{all} seats have people. Start Game deals; an open seat sits out until a player takes it."));
        let seats: Vec<Value> = rows.iter().map(|(s, m, pc)| {
            let mut v = seat_json(m, pc);
            v["seat"] = json!(s);
            v
        }).collect();
        let payload = json!({"host": host, "host_seat": 0, "seats": seats, "settings": r.settings});
        let text = payload.to_string();
        let guests = self.sess.window().network_seats.len();
        if text != self.room_sent || guests != self.room_sent_to {
            self.room_sent = text;
            self.room_sent_to = guests;
            if let Value::Object(m) = payload {
                self.sess.host_mut().server.broadcast(&Msg::new(ROOM_MSG, m));
            }
        }
    }

    pub(crate) fn room_from_host(&mut self, m: &Msg) {
        if self.child.is_some() || self.in_hand || self.dealt_any {
            return;
        }
        let me = self.guest.as_ref().and_then(|g| g.my_seat());
        if self.room.is_none() {
            let mut r = poker_room(Room::guest(GAME, StartRule::HostDecides, &self.player_name, &[], ""), self.pad_last);
            r.add_here = self.new_add_here();
            self.room = Some(r);
        }
        let Some(r) = self.room.as_mut() else { return };
        let seats: Vec<Value> = m.get("seats").and_then(Value::as_array).cloned().unwrap_or_default().into_iter().take(10).collect();
        let at: Vec<usize> = seats.iter().enumerate().map(|(i, v)| v.get("seat").and_then(Value::as_u64).map_or(i, |s| s as usize)).collect();
        r.seats = at.iter().map(|s| format!("Seat {}", s + 1)).collect();
        r.who = vec![None; seats.len()];
        for (i, v) in seats.iter().enumerate() {
            let who: String = v.get("who").and_then(Value::as_str).unwrap_or("").chars().take(40).collect();
            let pc = v.get("pc").and_then(Value::as_str).unwrap_or("");
            r.who[i] = match v.get("kind").and_then(Value::as_str) {
                Some("person") => Some(Member::person(&who, rgb(pc))),
                Some("computer") => Some(Member::computer(&who)),
                _ => None,
            };
        }
        let host_seat = m.get("host_seat").and_then(Value::as_u64).map(|s| s as usize);
        r.host_seat = host_seat.and_then(|h| at.iter().position(|s| *s == h));
        r.me = me.and_then(|m| at.iter().position(|s| *s == m));
        self.room_seats = at;
        let Some(r) = self.room.as_mut() else { return };
        r.settings = m.get("settings").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str()).take(8).map(|t| t.chars().take(120).collect()).collect()).unwrap_or_default();
        r.set_connected(true);
        r.pick_seats = true;
        if r.note != SEAT_TAKEN {
            r.note.clear();
        }
    }

    pub fn room_seat(&mut self, row: usize) {
        let free = self.room.as_ref().is_some_and(|r| !r.is_host && r.who.get(row).is_some_and(|w| w.is_none()));
        let Some(seat) = self.room_seats.get(row).copied().filter(|_| free) else { return };
        if let Some(g) = self.guest.as_mut() {
            g.client.request_seat(seat);
        }
        if let Some(r) = self.room.as_mut() {
            r.note.clear();
        }
    }

    pub(crate) fn room_ask_password(&mut self, why: &str, rejoin: Option<(String, u16)>) {
        let mut r = poker_room(Room::guest(GAME, StartRule::HostDecides, &self.player_name, &[], ""), self.pad_last);
        r.rejoin = rejoin;
        r.ask_password(why);
        self.room = Some(r);
    }

    pub fn room_password_retry(&mut self, password: &str) {
        let Some(r) = self.room.as_mut().filter(|r| !r.is_host) else { return };
        let Some((host, port)) = r.password_retry().filter(|(h, _)| !h.is_empty()) else { return };
        let plan = json!({"game": "pokeriq", "mode": "join", "seats": [], "address": format!("{host}:{port}"), "port": 0, "password": password, "name": self.player_name, "colour": self.seat_colour, "extra": []});
        if let Ok(plan) = iq_sgwplay::seats::Plan::from_json(&plan.to_string()) {
            self.apply_plan(&plan);
        }
    }

    pub(crate) fn room_host_gone(&mut self, why: &str) {
        if let Some(r) = self.room.as_mut().filter(|r| !r.is_host) {
            r.left(None, why);
        }
    }

    pub fn room_start(&mut self) {
        let Some(r) = self.room.as_mut().filter(|r| r.is_host) else { return };
        if r.start().is_err() {
            return;
        }
        self.room = None;
        self.sync_beacon();
        self.begin_hand_bookkeeping();
        let ev = self.sess.deal();
        self.apply(ev);
        if self.snap.dealt {
            self.positions = crate::positions(&self.snap);
        } else {
            self.dealt_any = self.snap.hand_number > 0;
        }
    }

    pub fn room_leave(&mut self) {
        let Some(mut r) = self.room.take() else { return };
        let host = r.leave() == Leaving::CloseTable;
        self.leave_network();
        self.message = if host { "You closed the table.".into() } else { "You left the table.".into() };
    }

    fn new_add_here(&self) -> Option<iq_lobby::AddHere> {
        (self.child.is_none() && self.add_target.is_some()).then(|| {
            let mut a = iq_lobby::AddHere::new(self.free_add_devices(), iq_sgwplay::local::monitor_names());
            iq_sgwplay::local::room_add_limit(&mut a, &crate::hubapp::rules(), 1 + self.added_envs.len());
            a
        })
    }

    fn free_add_devices(&self) -> Vec<(String, String)> {
        let mut taken = self.added_devices.clone();
        taken.push(self.host_device.clone());
        iq_sgwplay::local::free_devices(&self.pad_list, &taken)
    }

    pub fn room_add_toggle(&mut self) {
        let devs = self.free_add_devices();
        if let Some(a) = self.room.as_mut().and_then(|r| r.add_here.as_mut()) {
            a.set_devices(devs);
        }
        if let Some(r) = self.room.as_mut() {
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

    pub fn room_add_confirm(&mut self) {
        let Some((host, port, password)) = self.add_target.clone() else { return };
        let Some(req) = self.room.as_mut().and_then(|r| r.add_confirm()) else { return };
        let device = iq_pad::seat::stable_id(&mut *self.pad_source, &req.device);
        let env = iq_sgwplay::local::add_env(&device, req.screen, &req.name, "", &host, port, &password);
        self.added_devices.push(req.device.clone());
        self.pad_owners.give(&req.device);
        if self.spawn_children {
            match iq_sgwplay::local::spawn_copy("poker", &env) {
                Ok(c) => self.copies.push(c),
                Err(e) => {
                    if let Some(a) = self.room.as_mut().and_then(|r| r.add_here.as_mut()) {
                        a.failed(&format!("The window for {} could not be started: {e}", req.name));
                    }
                }
            }
        }
        self.added_envs.push(env);
    }

    pub fn join_locals(&mut self, extra: &[iq_sgwplay::seats::Seat], host: &str, port: i64, password: &str) {
        let src = &mut *self.pad_source;
        let envs = iq_sgwplay::local::join_together_envs(extra, host, port, password, &mut |d: &str| iq_pad::seat::stable_id(src, d));
        for s in extra {
            self.pad_owners.give(&s.device);
        }
        for (s, env) in extra.iter().zip(envs) {
            self.added_devices.push(s.device.clone());
            if self.spawn_children {
                match iq_sgwplay::local::spawn_copy("poker", &env) {
                    Ok(c) => self.copies.push(c),
                    Err(e) => self.message = format!("The window for {} could not be started: {e}", s.name),
                }
            }
            self.added_envs.push(env);
        }
        let here = 1 + self.added_envs.len();
        if let Some(a) = self.room.as_mut().and_then(|r| r.add_here.as_mut()) {
            a.here = here;
        }
    }

    pub(crate) fn sync_beacon(&mut self) {
        if self.beacon.is_some() && !self.room.as_ref().is_some_and(|r| r.announcing()) {
            if let Some(mut b) = self.beacon.take() {
                b.stop();
            }
        }
    }
}
