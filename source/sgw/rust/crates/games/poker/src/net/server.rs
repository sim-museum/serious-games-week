// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::protocol::*;
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub fn new_client_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    format!("{:08x}", h.finish() as u32)
}

#[derive(Clone, Debug, PartialEq)]
pub enum ServerEvent {
    ClientConnected(String, String),
    ClientDisconnected(String),
    SeatAssigned(String, usize),
    ActionReceived(String, String, Value),
    FeatureToggled(String, Value),
    NewHandVoted(String),
    ChatReceived(String, String),
    ColourChosen(String, String),
    Error(String),
    Refused(String),
    SeatHeld(usize, String),
    Rejoined(String, usize),
    RebuyAnswer(String, i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owner {
    Free,
    Host,
    Closed,
    Client(String),
    Held(String, String),
}

enum Inbox {
    New(String, TcpStream),
    Line(String, String),
    Closed(String),
}

struct Conn {
    stream: TcpStream,
    name: Option<String>,
    seat: Option<usize>,
    missed: u32,
    token: String,
}

pub struct Server {
    pub server_name: String,
    pub num_seats: usize,
    pub host_seat: usize,
    pub host_name: String,
    pub app_version: String,
    gate: iq_joinauth::Gate,
    clients: IndexMap<String, Conn>,
    seats: BTreeMap<usize, Owner>,
    personas: BTreeMap<usize, String>,
    rx: Receiver<Inbox>,
    tx: Sender<Inbox>,
    stop: Arc<AtomicBool>,
    pub port: u16,
    heartbeat_ms: u64,
    last_beat: Instant,
    pub wire: Vec<(String, String)>,
    pub record_wire: bool,
    pub relay_features: bool,
    pub hold_seats: bool,
    leaving: Vec<String>,
}

impl Server {
    pub fn new(server_name: &str, num_seats: usize, host_seat: usize, host_name: &str, app_version: &str, password: &str) -> Server {
        let (tx, rx) = channel();
        let mut seats: BTreeMap<usize, Owner> = (0..num_seats).map(|i| (i, Owner::Free)).collect();
        seats.insert(host_seat, Owner::Host);
        Server {
            server_name: server_name.into(),
            num_seats,
            host_seat,
            host_name: host_name.into(),
            app_version: app_version.trim().into(),
            gate: iq_joinauth::Gate::new("poker", password),
            clients: IndexMap::new(),
            seats,
            personas: BTreeMap::new(),
            rx,
            tx,
            stop: Arc::new(AtomicBool::new(false)),
            port: 0,
            heartbeat_ms: HEARTBEAT_INTERVAL_MS,
            last_beat: Instant::now(),
            wire: vec![],
            record_wire: false,
            relay_features: true,
            hold_seats: false,
            leaving: vec![],
        }
    }

    pub fn set_heartbeat_ms(&mut self, ms: u64) {
        self.heartbeat_ms = ms;
    }

    pub fn start(&mut self, port: u16, address: Option<&str>) -> Result<u16, String> {
        let l = TcpListener::bind((address.unwrap_or("0.0.0.0"), port)).map_err(|e| format!("Failed to start server: {e}"))?;
        self.port = l.local_addr().map(|a| a.port()).unwrap_or(port);
        l.set_nonblocking(true).map_err(|e| e.to_string())?;
        let (tx, stop) = (self.tx.clone(), self.stop.clone());
        stop.store(false, Ordering::SeqCst);
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                match l.accept() {
                    Ok((s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let id = new_client_id();
                        let Ok(reader) = s.try_clone() else { continue };
                        let _ = tx.send(Inbox::New(id.clone(), s));
                        let tx2 = tx.clone();
                        std::thread::spawn(move || {
                            let mut r = BufReader::new(reader);
                            let mut buf = Vec::new();
                            loop {
                                buf.clear();
                                match r.read_until(b'\n', &mut buf) {
                                    Ok(0) | Err(_) => break,
                                    Ok(_) => {
                                        let _ = tx2.send(Inbox::Line(id.clone(), String::from_utf8_lossy(&buf).into_owned()));
                                    }
                                }
                            }
                            let _ = tx2.send(Inbox::Closed(id));
                        });
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(3)),
                    Err(_) => break,
                }
            }
        });
        self.last_beat = Instant::now();
        Ok(self.port)
    }

    pub fn stop(&mut self) {
        if self.hold_seats {
            let mut bye = make_disconnect();
            bye.payload.insert("reason".into(), json!("host_left"));
            self.broadcast(&bye);
        }
        self.stop.store(true, Ordering::SeqCst);
        for c in self.clients.values() {
            let _ = c.stream.shutdown(Shutdown::Both);
        }
        self.clients.clear();
    }

    pub fn is_running(&self) -> bool {
        self.port != 0 && !self.stop.load(Ordering::SeqCst)
    }

    pub fn close_seats(&mut self, seats: &[usize]) {
        for &s in seats {
            if s < self.num_seats && self.seats.get(&s) == Some(&Owner::Free) {
                self.seats.insert(s, Owner::Closed);
            }
        }
    }

    pub fn set_personas(&mut self, personas: BTreeMap<usize, String>) {
        self.personas = personas;
    }

    pub fn free_seats(&self) -> usize {
        self.seats.values().filter(|o| **o == Owner::Free).count()
    }

    pub fn get_seats(&self) -> Vec<(usize, Option<String>)> {
        self.seats
            .iter()
            .map(|(&s, o)| {
                let n = match o {
                    Owner::Host => Some(self.host_name.clone()),
                    Owner::Closed => Some(self.personas.get(&s).cloned().unwrap_or_else(|| "Bot".into())),
                    Owner::Client(id) => self.clients.get(id).and_then(|c| c.name.clone()),
                    Owner::Held(n, _) => Some(n.clone()),
                    Owner::Free => None,
                };
                (s, n)
            })
            .collect()
    }

    pub fn connected_count(&self) -> usize {
        self.clients.len()
    }

    pub fn seated_count(&self) -> usize {
        self.seats.values().filter(|o| **o != Owner::Free).count()
    }

    pub fn client_for_seat(&self, seat: usize) -> Option<String> {
        match self.seats.get(&seat) {
            Some(Owner::Client(id)) => Some(id.clone()),
            _ => None,
        }
    }

    pub fn client_ids(&self) -> Vec<String> {
        self.clients.keys().cloned().collect()
    }

    pub fn seat_of_client(&self, id: &str) -> Option<usize> {
        self.seats.iter().find(|(_, o)| **o == Owner::Client(id.to_string())).map(|(s, _)| *s)
    }

    pub fn client_name(&self, id: &str) -> Option<String> {
        self.clients.get(id).and_then(|c| c.name.clone())
    }

    pub fn held(&self, seat: usize) -> Option<String> {
        match self.seats.get(&seat) {
            Some(Owner::Held(n, _)) => Some(n.clone()),
            _ => None,
        }
    }

    pub fn release_held(&mut self, seat: usize) {
        if matches!(self.seats.get(&seat), Some(Owner::Held(..))) {
            self.seats.insert(seat, Owner::Free);
            self.broadcast_seat_list();
        }
    }

    pub fn is_seat_human(&self, seat: usize) -> bool {
        !matches!(self.seats.get(&seat), None | Some(Owner::Free))
    }

    fn log(&mut self, id: &str, line: &str) {
        if self.record_wire {
            self.wire.push((id.to_string(), line.trim_end().to_string()));
        }
    }

    pub fn send_to(&mut self, id: &str, msg: &Msg) {
        let line = msg.to_json();
        if let Some(c) = self.clients.get_mut(id) {
            let _ = c.stream.write_all(line.as_bytes());
            let _ = c.stream.flush();
            self.log(id, &line);
        }
    }

    pub fn broadcast(&mut self, msg: &Msg) {
        let ids: Vec<String> = self.clients.keys().cloned().collect();
        for id in ids {
            self.send_to(&id, msg);
        }
    }

    pub fn broadcast_seat_list(&mut self) {
        let m = make_seat_list(&self.get_seats());
        self.broadcast(&m);
    }

    pub fn send_hole_cards(&mut self, id: &str, cards: &[String]) {
        self.send_to(id, &make_hole_cards(cards));
    }
    pub fn broadcast_community_cards(&mut self, cards: &[String], street: &str) {
        self.broadcast(&make_community_cards(cards, street));
    }
    pub fn request_action(&mut self, id: &str, valid: &[&str], to_call: Value, min_raise: Value, max_raise: Value, pot: Value) {
        let Some(seat) = self.clients.get(id).and_then(|c| c.seat) else { return };
        self.send_to(id, &make_action_request(seat as i64, valid, to_call, min_raise, max_raise, pot));
    }
    pub fn broadcast_action(&mut self, seat: usize, name: &str, action: &str, amount: Value, pot: Value, stacks: Option<&[(usize, i64)]>) {
        self.broadcast(&make_action_broadcast(seat as i64, name, action, amount, pot));
        if let Some(s) = stacks {
            self.broadcast(&make_stack_update(s));
        }
    }
    pub fn broadcast_active_player(&mut self, seat: usize) {
        self.broadcast(&make_active_player(seat as i64));
    }
    pub fn broadcast_hand_start(&mut self, hand_number: i64, button: usize, blinds: (i64, i64), stacks: &[(usize, i64)]) {
        self.broadcast(&make_hand_start(hand_number, button as i64, blinds, stacks));
    }
    pub fn broadcast_hand_end(&mut self, winners: &[usize], pot: i64, shown: &[(usize, Vec<String>)], summary: Option<Value>) {
        self.broadcast(&make_hand_end(winners, pot, shown, summary));
    }
    pub fn broadcast_stack_update(&mut self, stacks: &[(usize, i64)]) {
        self.broadcast(&make_stack_update(stacks));
    }
    pub fn broadcast_new_hand_votes(&mut self, ready: &[String], waiting: &[String]) {
        self.broadcast(&make_new_hand_votes(ready, waiting));
    }
    pub fn broadcast_feature_toggle(&mut self, name: &str, features: Value) {
        self.broadcast(&make_feature_toggle(name, features));
    }
    pub fn send_tom_advice(&mut self, id: &str, advice: &str, notation: &str, for_seat: i64) -> bool {
        if !self.clients.contains_key(id) {
            return false;
        }
        self.send_to(id, &make_tom_advice(advice, notation, for_seat));
        true
    }
    pub fn send_all_hole_cards(&mut self, id: &str, by_seat: &[(usize, Vec<String>)]) -> bool {
        if !self.clients.contains_key(id) {
            return false;
        }
        self.send_to(id, &make_all_hole_cards(by_seat));
        true
    }
    pub fn broadcast_board_snapshot(&mut self, street: &str, street_idx: i64, board: &[String], log: &[String]) {
        self.broadcast(&make_board_snapshot(street, street_idx, board, log));
    }
    pub fn broadcast_hand_interpretation(&mut self, text: &str, hand_number: i64, assists: Value) {
        self.broadcast(&make_hand_interpretation(text, hand_number, assists));
    }
    pub fn broadcast_hand_analysis(&mut self, analyses: Vec<Value>, hand_number: i64) {
        self.broadcast(&make_hand_analysis(analyses, hand_number));
    }

    pub fn poll(&mut self) -> Vec<ServerEvent> {
        let mut ev = vec![];
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Inbox::New(id, stream) => {
                    self.clients.insert(id, Conn { stream, name: None, seat: None, missed: 0, token: String::new() });
                }
                Inbox::Line(id, line) => {
                    if self.clients.contains_key(&id) {
                        if let Some(msg) = Msg::from_json(&line) {
                            self.handle(&id, msg, &mut ev);
                        }
                    }
                }
                Inbox::Closed(id) => self.on_disconnected(&id, &mut ev),
            }
        }
        if self.is_running() && self.last_beat.elapsed() >= Duration::from_millis(self.heartbeat_ms) {
            self.last_beat = Instant::now();
            self.send_heartbeats(&mut ev);
        }
        ev
    }

    fn send_heartbeats(&mut self, ev: &mut Vec<ServerEvent>) {
        let hb = make_heartbeat();
        let mut gone = vec![];
        let ids: Vec<String> = self.clients.keys().cloned().collect();
        for id in ids {
            let c = self.clients.get_mut(&id).unwrap();
            c.missed += 1;
            if c.missed > 6 {
                gone.push(id);
            } else {
                self.send_to(&id, &hb);
            }
        }
        for id in gone {
            if let Some(c) = self.clients.get(&id) {
                let _ = c.stream.shutdown(Shutdown::Both);
            }
            self.on_disconnected(&id, ev);
        }
    }

    fn names_in_use(&self) -> Vec<String> {
        let mut v = vec![];
        if !self.host_name.is_empty() {
            v.push(self.host_name.clone());
        }
        v.extend(self.clients.values().filter_map(|c| c.name.clone()).filter(|n| !n.is_empty()));
        v
    }

    fn name_taken(&self, name: &str) -> bool {
        let lc = name.trim().to_lowercase();
        if !self.host_name.is_empty() && self.host_name.trim().to_lowercase() == lc {
            return true;
        }
        self.clients.values().any(|c| c.name.as_ref().map(|n| !n.is_empty() && n.trim().to_lowercase() == lc).unwrap_or(false))
    }

    fn reject_and_close(&mut self, id: &str, reason: &str, code: &str, ev: &mut Vec<ServerEvent>) {
        let line = make_connect_reject(reason, code).to_json();
        if let Some(c) = self.clients.get_mut(id) {
            let _ = c.stream.write_all(line.as_bytes());
            let _ = c.stream.flush();
            let _ = c.stream.shutdown(Shutdown::Write);
        }
        self.log(id, &line);
        self.on_disconnected(id, ev);
    }

    fn handle(&mut self, id: &str, msg: Msg, ev: &mut Vec<ServerEvent>) {
        match msg.ty.as_str() {
            "CONNECT_REQUEST" => {
                let name = msg.str("player_name").unwrap_or("").trim().to_string();
                let ver = msg.str("app_version").unwrap_or("").trim().to_string();
                let peer = self.clients.get(id).and_then(|c| c.stream.peer_addr().ok()).map(|a| a.ip());
                if iq_common::release::check(&self.app_version, Some(&ver), peer).is_err() {
                    let who = if name.is_empty() { "A player".to_string() } else { name.clone() };
                    ev.push(ServerEvent::Refused(format!("{who} could not join. {}", iq_common::release::mismatch(&self.app_version, &ver))));
                    self.reject_and_close(id, &iq_common::release::mismatch(&ver, &self.app_version), "version_mismatch", ev);
                    return;
                }
                if self.gate.locked() {
                    let peer_s = peer.map(|p| p.to_string()).unwrap_or_default();
                    let who = if name.is_empty() { "A player".to_string() } else { name.clone() };
                    match msg.str("auth") {
                        None => {
                            match self.gate.hello(id, &peer_s) {
                                Ok(ch) => self.send_to(id, &make_auth_challenge(&ch)),
                                Err(wait) => self.reject_and_close(id, &wait, "wrong_password", ev),
                            }
                            return;
                        }
                        Some(a) => {
                            if let Err(why) = self.gate.check(id, &peer_s, a) {
                                if why == iq_joinauth::WRONG {
                                    ev.push(ServerEvent::Refused(format!("{who} could not join: wrong password.")));
                                }
                                self.reject_and_close(id, &why, "wrong_password", ev);
                                return;
                            }
                        }
                    }
                }
                if name.is_empty() {
                    self.reject_and_close(id, "Name cannot be empty.", "name_empty", ev);
                    return;
                }
                let token = msg.str("token").unwrap_or("").trim().to_string();
                if let Some(c) = self.clients.get_mut(id) {
                    c.token = token.clone();
                }
                let lc = name.to_lowercase();
                let held = self.seats.iter().find(|(_, o)| matches!(o, Owner::Held(n, _) if n.trim().to_lowercase() == lc)).map(|(s, o)| (*s, o.clone()));
                if let Some((seat, Owner::Held(hn, ht))) = held {
                    if token.is_empty() || token != ht {
                        let why = format!("The seat of {hn} is held for them until they come back: choose another name.");
                        self.reject_and_close(id, &why, "seat_held", ev);
                        return;
                    }
                    self.clients.get_mut(id).unwrap().name = Some(hn.clone());
                    let mut accept = make_connect_accept(id, &self.server_name);
                    accept.payload.insert("app_version".into(), json!(self.app_version));
                    accept.payload.insert("rejoined".into(), json!(seat));
                    self.send_to(id, &accept);
                    self.seats.insert(seat, Owner::Client(id.to_string()));
                    self.clients.get_mut(id).unwrap().seat = Some(seat);
                    let list = make_seat_list(&self.get_seats());
                    self.send_to(id, &list);
                    self.send_to(id, &make_seat_confirm(seat as i64));
                    self.broadcast_seat_list();
                    ev.push(ServerEvent::ClientConnected(id.to_string(), hn));
                    ev.push(ServerEvent::SeatAssigned(id.to_string(), seat));
                    ev.push(ServerEvent::Rejoined(id.to_string(), seat));
                    return;
                }
                let n = name.chars().count();
                if n > MAX_NAME_LEN {
                    let why = format!("Name is too long ({n} chars); max is {MAX_NAME_LEN}.");
                    self.reject_and_close(id, &why, "name_too_long", ev);
                    return;
                }
                if self.name_taken(&name) {
                    let mut taken = self.names_in_use();
                    taken.sort();
                    let why = format!("Name '{}' is already in use. Taken: {}.", name, taken.join(", "));
                    self.reject_and_close(id, &why, "name_taken", ev);
                    return;
                }
                if self.free_seats() == 0 {
                    self.reject_and_close(id, "Table is full.", "full", ev);
                    return;
                }
                self.clients.get_mut(id).unwrap().name = Some(name.clone());
                let mut accept = make_connect_accept(id, &self.server_name);
                accept.payload.insert("app_version".into(), json!(self.app_version));
                self.send_to(id, &accept);
                let list = make_seat_list(&self.get_seats());
                self.send_to(id, &list);
                ev.push(ServerEvent::ClientConnected(id.to_string(), name));
            }
            "SEAT_REQUEST" => {
                if let Some(s) = msg.get("seat_index").filter(|v| !v.is_null()) {
                    let seat = s.as_i64().unwrap_or(-1);
                    self.seat_request(id, seat, ev);
                }
            }
            "PLAYER_ACTION" => {
                let a = msg.str("action").unwrap_or("").to_string();
                let amt = msg.get("amount").cloned().unwrap_or(json!(0));
                ev.push(ServerEvent::ActionReceived(id.to_string(), a, amt));
            }
            "CHAT_MESSAGE" => ev.push(ServerEvent::ChatReceived(id.to_string(), msg.str("text").unwrap_or("").to_string())),
            "NEW_HAND_VOTE" => ev.push(ServerEvent::NewHandVoted(id.to_string())),
            "REBUY" => ev.push(ServerEvent::RebuyAnswer(id.to_string(), msg.int("amount", 0))),
            "PLAYER_COLOUR" => ev.push(ServerEvent::ColourChosen(id.to_string(), msg.str("pc").unwrap_or("").chars().take(12).collect())),
            "FEATURE_TOGGLE" => {
                let name = msg.str("player_name").map(String::from).or_else(|| self.clients.get(id).and_then(|c| c.name.clone())).unwrap_or_default();
                let features = msg.get("features").cloned().unwrap_or(json!({}));
                ev.push(ServerEvent::FeatureToggled(name.clone(), features.clone()));
                if self.relay_features {
                    self.broadcast_feature_toggle(&name, features);
                }
            }
            "HEARTBEAT_ACK" => {
                if let Some(c) = self.clients.get_mut(id) {
                    c.missed = 0;
                }
            }
            "DISCONNECT" => {
                self.leaving.push(id.to_string());
                self.on_disconnected(id, ev)
            }
            _ => {}
        }
    }

    fn seat_request(&mut self, id: &str, seat: i64, ev: &mut Vec<ServerEvent>) {
        if seat < 0 || seat as usize >= self.num_seats {
            self.send_to(id, &make_seat_taken(seat, "Invalid seat"));
            return;
        }
        let seat = seat as usize;
        if self.seats[&seat] != Owner::Free {
            self.send_to(id, &make_seat_taken(seat as i64, "Seat already taken"));
            return;
        }
        if let Some(old) = self.clients.get(id).and_then(|c| c.seat) {
            self.seats.insert(old, Owner::Free);
        }
        self.seats.insert(seat, Owner::Client(id.to_string()));
        self.clients.get_mut(id).unwrap().seat = Some(seat);
        self.send_to(id, &make_seat_confirm(seat as i64));
        self.broadcast_seat_list();
        ev.push(ServerEvent::SeatAssigned(id.to_string(), seat));
    }

    fn on_disconnected(&mut self, id: &str, ev: &mut Vec<ServerEvent>) {
        let Some(c) = self.clients.get(id) else { return };
        let name = c.name.clone().unwrap_or_else(|| id.to_string());
        let hold = self.hold_seats && c.name.is_some() && !self.leaving.iter().any(|x| x == id);
        let held = c.seat.filter(|_| hold);
        if let Some(s) = c.seat {
            self.seats.insert(s, if hold { Owner::Held(name.clone(), c.token.clone()) } else { Owner::Free });
        }
        self.leaving.retain(|x| x != id);
        let c = self.clients.shift_remove(id).unwrap();
        let _ = c.stream.shutdown(Shutdown::Both);
        self.broadcast_seat_list();
        if held.is_none() {
            self.broadcast(&make_player_left(&name));
        }
        if let Some(s) = held {
            ev.push(ServerEvent::SeatHeld(s, name));
        }
        ev.push(ServerEvent::ClientDisconnected(id.to_string()));
    }
}
