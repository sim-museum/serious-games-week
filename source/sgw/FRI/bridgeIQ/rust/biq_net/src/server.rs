// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::protocol::*;
use biq_core::models::*;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub type SeatMap = Vec<(char, Option<String>)>;

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub port: u16,
    pub address: Option<String>,
    pub name: String,
    pub seat: Seat,
    pub colour: String,
    pub palette: Vec<String>,
    pub password: String,
    pub app_version: String,
    pub closed: Vec<Seat>,
    pub heartbeat: Duration,
    pub timeout: Duration,
}

impl ServerConfig {
    pub fn new(name: &str, seat: Seat) -> ServerConfig {
        ServerConfig { port: 0, address: Some("127.0.0.1".into()), name: name.into(), seat, colour: String::new(), palette: vec![], password: String::new(), app_version: iq_common::release::version(), closed: vec![], heartbeat: Duration::from_millis(HEARTBEAT_INTERVAL_MS), timeout: Duration::from_millis(HEARTBEAT_TIMEOUT_MS) }
    }
}

#[derive(Clone, Debug)]
pub enum ServerEvent {
    Seated { seat: Seat, name: String },
    Left { seat: Seat, name: String, polite: bool },
    Message { seat: Seat, msg: Message },
    Refused { words: String },
}

struct Conn {
    stream: TcpStream,
    name: String,
    colour: String,
    seat: Option<Seat>,
    last_rx: Instant,
    seq: i64,
    rust: bool,
    can_host: bool,
    polite: bool,
}

struct Inner {
    cfg: ServerConfig,
    gate: iq_sgwplay::joinauth::Gate,
    conns: HashMap<u64, Conn>,
    next_id: u64,
}

pub struct Server {
    inner: Arc<Mutex<Inner>>,
    stop: Arc<AtomicBool>,
    port: u16,
}

fn write_line(conn: &mut Conn, m: &Message, number: bool) -> bool {
    let mut m = m.clone();
    if number && m.ty != MessageType::Heartbeat && m.ty != MessageType::HeartbeatAck {
        conn.seq += 1;
        m.sequence = conn.seq;
    }
    conn.stream.write_all(m.to_line().as_bytes()).is_ok()
}

impl Inner {
    fn guest_seats(&self) -> Vec<Seat> {
        let mut v: Vec<Seat> = self.conns.values().filter_map(|c| c.seat).collect();
        v.sort_unstable();
        v
    }

    fn occupied(&self, seat: Seat) -> bool {
        seat == self.cfg.seat || self.cfg.closed.contains(&seat) || self.conns.values().any(|c| c.seat == Some(seat))
    }

    fn free_seats(&self) -> Vec<char> {
        (0..4u8).filter(|s| !self.occupied(*s)).map(seat_to_char).collect()
    }

    fn seat_map(&self) -> SeatMap {
        (0..4u8)
            .map(|s| {
                let name = if s == self.cfg.seat {
                    Some(self.cfg.name.clone())
                } else if let Some(c) = self.conns.values().find(|c| c.seat == Some(s)) {
                    Some(c.name.clone())
                } else if self.cfg.closed.contains(&s) {
                    Some("(computer)".to_string())
                } else {
                    None
                };
                (seat_to_char(s), name)
            })
            .collect()
    }

    fn seat_colours(&self) -> Vec<(char, String)> {
        (0..4u8)
            .filter_map(|s| {
                let k = if s == self.cfg.seat { self.cfg.colour.clone() } else { self.conns.values().find(|c| c.seat == Some(s)).map(|c| c.colour.clone())? };
                (!k.is_empty()).then(|| (seat_to_char(s), k))
            })
            .collect()
    }

    fn colour_for(&self, id: u64, asked: &str) -> String {
        let taken: Vec<String> = self.seat_colours().into_iter().map(|c| c.1).chain(self.conns.iter().filter(|(i, c)| **i != id && c.seat.is_none()).map(|(_, c)| c.colour.clone())).collect();
        let free = |k: &str| !k.is_empty() && !taken.iter().any(|t| t == k);
        if free(asked) {
            return asked.to_string();
        }
        self.cfg.palette.iter().find(|k| free(k)).cloned().unwrap_or_default()
    }

    fn broadcast_seat_list(&mut self) {
        let m = with_colours(make_seat_list(&self.seat_map(), &seat_to_char(self.cfg.seat).to_string()), &self.seat_colours());
        for c in self.conns.values_mut().filter(|c| c.seat.is_some() || !c.name.is_empty()) {
            write_line(c, &m, true);
        }
    }
}

impl Server {
    pub fn start(cfg: ServerConfig) -> Result<(Server, Receiver<ServerEvent>), String> {
        let addr = format!("{}:{}", cfg.address.clone().unwrap_or_else(|| "0.0.0.0".into()), cfg.port);
        let listener = TcpListener::bind(&addr).map_err(|e| format!("Failed to start server: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let (tx, rx) = channel();
        let gate = iq_sgwplay::joinauth::Gate::new("bridge", &cfg.password);
        let inner = Arc::new(Mutex::new(Inner { cfg: cfg.clone(), gate, conns: HashMap::new(), next_id: 1 }));
        let stop = Arc::new(AtomicBool::new(false));
        {
            let (inner, stop, tx) = (inner.clone(), stop.clone(), tx.clone());
            thread::spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((s, _)) => accept(&inner, &stop, &tx, s),
                        Err(_) => thread::sleep(Duration::from_millis(10)),
                    }
                }
            });
        }
        {
            let (inner, stop, tx) = (inner.clone(), stop.clone(), tx);
            let step = cfg.heartbeat.min(Duration::from_millis(100));
            thread::spawn(move || {
                let mut last = Instant::now();
                while !stop.load(Ordering::SeqCst) {
                    thread::sleep(step);
                    let (hb, timeout) = {
                        let g = inner.lock().unwrap();
                        (g.cfg.heartbeat, g.cfg.timeout)
                    };
                    if last.elapsed() < hb {
                        continue;
                    }
                    last = Instant::now();
                    let hb_msg = make_heartbeat();
                    let dead: Vec<u64> = {
                        let mut g = inner.lock().unwrap();
                        let mut dead = vec![];
                        for (id, c) in g.conns.iter_mut() {
                            if c.seat.is_some() {
                                write_line(c, &hb_msg, false);
                            }
                            if c.last_rx.elapsed() > timeout {
                                dead.push(*id);
                            }
                        }
                        dead
                    };
                    for id in dead {
                        cleanup(&inner, &tx, id);
                    }
                }
            });
        }
        Ok((Server { inner, stop, port }, rx))
    }

    pub fn locked(&self) -> bool {
        self.inner.lock().unwrap().gate.locked()
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn seat_map(&self) -> SeatMap {
        self.inner.lock().unwrap().seat_map()
    }

    pub fn guest_seats(&self) -> Vec<Seat> {
        self.inner.lock().unwrap().guest_seats()
    }

    pub fn guest_is_rust(&self, seat: Seat) -> bool {
        self.inner.lock().unwrap().conns.values().any(|c| c.seat == Some(seat) && c.rust)
    }

    pub fn seat_colours(&self) -> Vec<(char, String)> {
        self.inner.lock().unwrap().seat_colours()
    }

    pub fn colours_taken(&self) -> Vec<String> {
        self.seat_colours().into_iter().map(|c| c.1).collect()
    }

    pub fn guest_name(&self, seat: Seat) -> Option<String> {
        self.inner.lock().unwrap().conns.values().find(|c| c.seat == Some(seat)).map(|c| c.name.clone())
    }

    pub fn send_to(&self, seat: Seat, m: &Message) -> bool {
        let mut g = self.inner.lock().unwrap();
        match g.conns.values_mut().find(|c| c.seat == Some(seat)) {
            Some(c) => write_line(c, m, true),
            None => false,
        }
    }

    pub fn broadcast(&self, m: &Message, except: Option<Seat>) {
        let mut g = self.inner.lock().unwrap();
        for c in g.conns.values_mut().filter(|c| c.seat.is_some() && c.seat != except) {
            write_line(c, m, true);
        }
    }

    pub fn broadcast_game_start(&self) {
        self.broadcast(&make_game_start(), None);
    }

    pub fn heirs(&self) -> Vec<Heir> {
        let g = self.inner.lock().unwrap();
        let mut v: Vec<Heir> = g
            .conns
            .values()
            .filter(|c| c.can_host && c.seat.is_some())
            .map(|c| Heir { seat: c.seat.unwrap(), name: c.name.clone(), addr: c.stream.peer_addr().map(|a| a.ip().to_string()).unwrap_or_default() })
            .collect();
        v.sort_by_key(|h| h.seat);
        v
    }

    pub fn succession(&self, match_info: Option<serde_json::Value>) -> Succession {
        let order = self.heirs();
        let g = self.inner.lock().unwrap();
        Succession { port: self.port, host_seat: g.cfg.seat, host_name: g.cfg.name.clone(), order, closed: g.cfg.closed.clone(), match_info }
    }

    pub fn closed(&self) -> Vec<Seat> {
        self.inner.lock().unwrap().cfg.closed.clone()
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        let mut g = self.inner.lock().unwrap();
        for c in g.conns.values_mut() {
            let _ = c.stream.write_all(make_host_left().to_line().as_bytes());
            let _ = c.stream.shutdown(Shutdown::Both);
        }
        g.conns.clear();
    }

    #[doc(hidden)]
    pub fn vanish(&self) {
        self.stop.store(true, Ordering::SeqCst);
        let mut g = self.inner.lock().unwrap();
        for c in g.conns.values_mut() {
            let _ = c.stream.shutdown(Shutdown::Both);
        }
        g.conns.clear();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

fn accept(inner: &Arc<Mutex<Inner>>, stop: &Arc<AtomicBool>, tx: &Sender<ServerEvent>, stream: TcpStream) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
    let Ok(wstream) = stream.try_clone() else { return };
    let id = {
        let mut g = inner.lock().unwrap();
        let id = g.next_id;
        g.next_id += 1;
        let seated = g.conns.values().filter(|c| c.seat.is_some()).count();
        let mut c = Conn { stream: wstream, name: String::new(), colour: String::new(), seat: None, last_rx: Instant::now(), seq: 0, rust: false, can_host: false, polite: false };
        if seated >= 3 {
            let m = make_connect_reject("Table is full (host + 3 guests)", Some(&g.free_seats()), "");
            write_line(&mut c, &m, false);
            let _ = c.stream.shutdown(Shutdown::Both);
            return;
        }
        g.conns.insert(id, c);
        id
    };
    let (inner, stop, tx) = (inner.clone(), stop.clone(), tx.clone());
    thread::spawn(move || reader(inner, stop, tx, id, stream));
}

fn reader(inner: Arc<Mutex<Inner>>, stop: Arc<AtomicBool>, tx: Sender<ServerEvent>, id: u64, mut stream: TcpStream) {
    let mut buf: Vec<u8> = vec![];
    let mut chunk = [0u8; 8192];
    loop {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        if !inner.lock().unwrap().conns.contains_key(&id) {
            let _ = stream.shutdown(Shutdown::Both);
            return;
        }
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                while let Some(p) = buf.iter().position(|b| *b == b'\n') {
                    let line: Vec<u8> = buf.drain(..=p).collect();
                    if line.len() > 1 {
                        if let Ok(m) = Message::from_line(&String::from_utf8_lossy(&line)) {
                            if !handle(&inner, &tx, id, m) {
                                cleanup(&inner, &tx, id);
                                return;
                            }
                        }
                    }
                }
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
    }
    cleanup(&inner, &tx, id);
}

fn handle(inner: &Arc<Mutex<Inner>>, tx: &Sender<ServerEvent>, id: u64, m: Message) -> bool {
    let mut g = inner.lock().unwrap();
    let Some(c) = g.conns.get_mut(&id) else { return false };
    c.last_rx = Instant::now();
    match m.ty {
        MessageType::ConnectRequest => connect_request(&mut g, tx, id, &m),
        MessageType::SeatRequest => {
            let name = {
                let c = &g.conns[&id];
                if c.seat.is_some() || c.name.is_empty() {
                    return true;
                }
                c.name.clone()
            };
            let requested = m.str_of("requested_seat").to_uppercase();
            match requested.chars().next().filter(|_| requested.len() == 1).and_then(seat_from_char) {
                Some(seat) => {
                    seat_client(&mut g, tx, id, &name, Some(seat));
                }
                None => {
                    let free = g.free_seats();
                    let c = g.conns.get_mut(&id).unwrap();
                    write_line(c, &make_connect_reject("Invalid seat", Some(&free), ""), false);
                }
            }
            true
        }
        MessageType::Disconnect => {
            c.polite = true;
            false
        }
        MessageType::Heartbeat => {
            let c = g.conns.get_mut(&id).unwrap();
            write_line(c, &make_heartbeat_ack(), false);
            true
        }
        MessageType::HeartbeatAck => true,
        _ => {
            if let Some(seat) = g.conns[&id].seat {
                let _ = tx.send(ServerEvent::Message { seat, msg: m });
            }
            true
        }
    }
}

fn connect_request(g: &mut Inner, tx: &Sender<ServerEvent>, id: u64, m: &Message) -> bool {
    let name = {
        let n = m.str_of("player_name");
        if n.is_empty() { "Guest".to_string() } else { n }
    };
    let client_version = m.str_of("app_version").trim().to_string();
    let want = g.cfg.app_version.trim().to_string();
    let reject = |g: &mut Inner, text: String, code: &str| {
        let c = g.conns.get_mut(&id).unwrap();
        write_line(c, &make_connect_reject(&text, None, code), false);
        let _ = c.stream.flush();
    };
    let peer = g.conns.get(&id).and_then(|c| c.stream.peer_addr().ok()).map(|a| a.ip());
    if iq_common::release::check(&want, Some(&client_version), peer).is_err() {
        reject(g, iq_common::release::mismatch(&client_version, &want), "version_mismatch");
        let _ = tx.send(ServerEvent::Refused { words: format!("{name} could not join. {}", iq_common::release::mismatch(&want, &client_version)) });
        return false;
    }
    if g.gate.locked() {
        let peer_s = g.conns.get(&id).and_then(|c| c.stream.peer_addr().ok()).map(|a| a.to_string()).unwrap_or_default();
        let res = match m.payload.get("auth").and_then(|v| v.as_str()) {
            None => match g.gate.hello(id, &peer_s) {
                Ok(ch) => {
                    let c = g.conns.get_mut(&id).unwrap();
                    write_line(c, &Message::new(MessageType::AuthChallenge, serde_json::json!({"challenge": ch})), false);
                    let _ = c.stream.flush();
                    return true;
                }
                Err(w) => Err(w),
            },
            Some(a) => g.gate.check(id, &peer_s, a),
        };
        if let Err(w) = res {
            reject(g, w.clone(), "wrong_password");
            if w == iq_sgwplay::joinauth::WRONG {
                let _ = tx.send(ServerEvent::Refused { words: format!("{name} could not join: wrong password.") });
            }
            return false;
        }
    }
    let colour = g.colour_for(id, &m.str_of("colour"));
    g.conns.get_mut(&id).unwrap().colour = colour;
    g.conns.get_mut(&id).unwrap().name = name.clone();
    g.conns.get_mut(&id).unwrap().rust = m.str_of("impl") == "rust";
    g.conns.get_mut(&id).unwrap().can_host = m.str_of("impl") == "rust" && m.payload.get("can_host").and_then(|v| v.as_bool()).unwrap_or(true);
    let requested = m.str_of("requested_seat").to_uppercase();
    let seat = if requested.len() == 1 { requested.chars().next().and_then(seat_from_char) } else { None };
    match seat {
        Some(s) => {
            seat_client(g, tx, id, &name, Some(s));
        }
        None => {
            let map = g.seat_map();
            let g_colours = g.seat_colours();
            let host = seat_to_char(g.cfg.seat).to_string();
            let c = g.conns.get_mut(&id).unwrap();
            let cols = g_colours;
            write_line(c, &with_colours(make_seat_list(&map, &host), &cols), true);
        }
    }
    true
}

fn seat_client(g: &mut Inner, tx: &Sender<ServerEvent>, id: u64, name: &str, target: Option<Seat>) -> bool {
    let free = g.free_seats();
    let ok = target.is_some_and(|s| !g.occupied(s));
    if !ok {
        let label = target.map(|s| seat_to_char(s).to_string()).unwrap_or_else(|| "?".into());
        let c = g.conns.get_mut(&id).unwrap();
        write_line(c, &make_connect_reject(&format!("Seat {label} is already taken"), Some(&free), "seat_taken"), false);
        return false;
    }
    let seat = target.unwrap();
    let host_seat = g.cfg.seat;
    let host_name = g.cfg.name.clone();
    let role = if seat == seat_partner(host_seat) { "partner" } else { "opponent" };
    let c = g.conns.get_mut(&id).unwrap();
    c.seat = Some(seat);
    c.name = name.to_string();
    let my_colour = c.colour.clone();
    let mut accept = with_colour(make_connect_accept(&host_name, &seat_to_char(host_seat).to_string(), &seat_to_char(seat).to_string(), &seat_to_char(seat_partner(seat)).to_string(), role), &my_colour);
    if let Some(p) = accept.payload.as_object_mut() {
        p.insert("app_version".into(), serde_json::json!(g.cfg.app_version.trim()));
    }
    write_line(c, &accept, true);
    g.broadcast_seat_list();
    let _ = tx.send(ServerEvent::Seated { seat, name: name.to_string() });
    true
}

fn cleanup(inner: &Arc<Mutex<Inner>>, tx: &Sender<ServerEvent>, id: u64) {
    let mut g = inner.lock().unwrap();
    let Some(c) = g.conns.remove(&id) else { return };
    let _ = c.stream.shutdown(Shutdown::Both);
    if let Some(seat) = c.seat {
        let _ = tx.send(ServerEvent::Left { seat, name: c.name.clone(), polite: c.polite });
        g.broadcast_seat_list();
    }
}
