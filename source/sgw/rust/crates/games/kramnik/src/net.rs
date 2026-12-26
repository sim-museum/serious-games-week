// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pyjson::dumps;
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader, Write};

fn clock_json(kind: &str, args: &[i64]) -> Value {
    let mut clock = vec![json!(kind)];
    clock.extend(args.iter().map(|a| json!(a)));
    Value::Array(clock)
}
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

pub const DEFAULT_PORT: u16 = 47810;
pub const PROTOCOL: i64 = 1;

pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[4 * i..4 * i + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

pub fn password_hash(password: &str) -> String {
    let p = password.trim();
    if p.is_empty() { String::new() } else { sha256_hex(p.as_bytes()) }
}

pub fn encode(msg: &[(&str, Value)]) -> String {
    let m: Map<String, Value> = msg.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    dumps(&Value::Object(m), None) + "\n"
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Connected(String),
    Started(char),
    Moved(i64, String),
    DrawOffered,
    DrawAnswered(bool),
    Resigned,
    Chat(String),
    Closed(String),
    TimeControl(String, Vec<i64>),
    TimeControlBlack(String, Vec<i64>),
    MoverClock(f64),
    Timeout,
    Aids(Vec<String>),
    PeerColour(String),
    AidRule(bool),
    Room(char),
    Ready(bool),
    View(i64),
    Lost(String),
    PeerRating(i64),
    Resume(Value),
    Watcher(u64, String),
    WatcherLeft(u64, String),
    WatcherAids(u64, Vec<String>),
    Watch(Value),
    Watchers(Value),
    Refused(String),
    WatcherChat(u64, String),
    ChatFrom(String, bool, String),
    ChatLog(Vec<String>),
    SeatGuest(u64, String),
    Relay(u64, Value),
}

pub const CHAT_MAX: usize = 300;
pub const CHAT_LOG: usize = 60;

pub const WATCHER_REFUSED: &str = "You are watching: only the players can move, offer a draw or resign.";

fn chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn pystr(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        other => other.to_string(),
    }
}

fn field(msg: &Map<String, Value>, key: &str, default: &str, n: usize) -> String {
    chars(&msg.get(key).map(pystr).unwrap_or_else(|| default.to_string()), n)
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

struct State {
    sock: Option<TcpStream>,
    peer_name: String,
    conn: u64,
    peer_room: bool,
    announced: bool,
}

struct Shared {
    name: String,
    build: String,
    pw: String,
    gate: Mutex<iq_joinauth::Gate>,
    is_host: AtomicBool,
    st: Mutex<State>,
    tx: Mutex<Sender<Event>>,
    sent: Mutex<Vec<String>>,
    closed: AtomicBool,
    room: AtomicBool,
    watchers: Mutex<Vec<(u64, String, TcpStream)>>,
    watch_cap: AtomicUsize,
    watch: AtomicBool,
    seat_wanted: AtomicBool,
    relay: AtomicU64,
}

fn write_to(s: &mut TcpStream, msg: &[(&str, Value)]) -> bool {
    s.write_all(encode(msg).as_bytes()).and_then(|_| s.flush()).is_ok()
}

impl Shared {
    fn is_watcher(&self, conn: u64) -> bool {
        self.watchers.lock().unwrap().iter().any(|w| w.0 == conn)
    }

    fn hello(&self, auth: Option<&str>) -> Vec<(&'static str, Value)> {
        let mut hello = vec![("t", json!("hello")), ("name", json!(self.name)), ("version", json!(PROTOCOL)), ("build", json!(self.build)), ("pw", json!(""))];
        if let Some(a) = auth {
            hello.push(("auth", json!(a)));
        }
        if self.room.load(Ordering::SeqCst) {
            hello.push(("room", json!(1)));
        }
        if self.watch.load(Ordering::SeqCst) {
            hello.push(("watch", json!(true)));
        }
        hello
    }

    fn check_hello(&self, conn: u64, msg: &Map<String, Value>, ip: Option<std::net::IpAddr>, send: &mut dyn FnMut(&[(&str, Value)])) -> Result<bool, (String, String)> {
        let peer_build = if truthy(msg.get("build")) { chars(&pystr(&msg["build"]), 64) } else { String::new() };
        if iq_common::release::check(&self.build, Some(&peer_build), ip).is_err() {
            let who = field(msg, "name", "Guest", 24);
            return Err((iq_common::release::mismatch(&peer_build, &self.build), format!("{who} could not join. {}", iq_common::release::mismatch(&self.build, &peer_build))));
        }
        if self.gate.lock().unwrap().locked() {
            let who = field(msg, "name", "Guest", 24);
            let peer = ip.map(|a| a.to_string()).unwrap_or_default();
            let res = match msg.get("auth").and_then(Value::as_str) {
                None => match self.gate.lock().unwrap().hello(conn, &peer) {
                    Ok(ch) => {
                        send(&[("t", json!("auth")), ("challenge", json!(ch))]);
                        return Ok(false);
                    }
                    Err(w) => Err(w),
                },
                Some(a) => self.gate.lock().unwrap().check(conn, &peer, a),
            };
            if let Err(w) = res {
                let here = if w == iq_joinauth::WRONG { format!("Refused {who}: wrong password.") } else { format!("Refused {who}: no password, or too many wrong ones.") };
                return Err((w, here));
            }
        }
        Ok(true)
    }

    fn watcher_said(&self, conn: u64, msg: &Map<String, Value>, s: &mut TcpStream) {
        let t = msg.get("t").and_then(Value::as_str).unwrap_or("");
        if conn != 0 && conn == self.relay.load(Ordering::SeqCst) {
            if t != "hello" && t != "bye" {
                self.emit(Event::Relay(conn, Value::Object(msg.clone())));
            }
            return;
        }
        match t {
            "aids" => {
                let ids: Vec<String> = msg.get("ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
                self.emit(Event::WatcherAids(conn, iq_common::aids::clean(ids.iter().map(|s| s.as_str())).into_iter().collect()));
            }
            "chat" => {
                let text = chars(&pystr(msg.get("text").unwrap_or(&json!(""))), CHAT_MAX);
                if !text.trim().is_empty() {
                    self.emit(Event::WatcherChat(conn, text));
                }
            }
            "hello" | "pc" | "bye" => {}
            _ => {
                write_to(s, &[("t", json!("refused")), ("why", json!(WATCHER_REFUSED))]);
            }
        }
    }

    fn add_watcher(&self, conn: u64, name: &str, mut s: TcpStream, asked: bool) -> bool {
        let cap = self.watch_cap.load(Ordering::SeqCst);
        let mut w = self.watchers.lock().unwrap();
        if w.len() >= cap {
            drop(w);
            let why = if cap == 0 { "this table takes no watchers".to_string() } else { format!("this table is full: {cap} people are watching already") };
            write_to(&mut s, &[("t", json!("bye")), ("why", json!(why))]);
            let _ = s.shutdown(Shutdown::Write);
            return false;
        }
        w.push((conn, name.to_string(), s));
        drop(w);
        if !asked && self.seat_wanted.load(Ordering::SeqCst) {
            self.emit(Event::SeatGuest(conn, name.to_string()));
        } else {
            self.emit(Event::Watcher(conn, name.to_string()));
        }
        true
    }

    fn to_relay(&self, msg: &Map<String, Value>) {
        let id = self.relay.load(Ordering::SeqCst);
        if id == 0 {
            return;
        }
        let fields: Vec<(&str, Value)> = msg.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
        let mut w = self.watchers.lock().unwrap();
        if let Some(x) = w.iter_mut().find(|x| x.0 == id) {
            write_to(&mut x.2, &fields);
        }
    }

    fn drop_watcher(&self, conn: u64) -> Option<String> {
        let mut w = self.watchers.lock().unwrap();
        let k = w.iter().position(|x| x.0 == conn)?;
        let (_, name, s) = w.remove(k);
        let _ = s.shutdown(Shutdown::Both);
        let _ = self.relay.compare_exchange(conn, 0, Ordering::SeqCst, Ordering::SeqCst);
        Some(name)
    }

    fn emit(&self, e: Event) {
        let _ = self.tx.lock().unwrap().send(e);
    }

    fn write_line(&self, line: &str) {
        let mut st = self.st.lock().unwrap();
        if let Some(s) = st.sock.as_mut() {
            let _ = s.write_all(line.as_bytes());
            let _ = s.flush();
        }
    }

    fn send(&self, msg: &[(&str, Value)]) {
        if self.st.lock().unwrap().sock.is_some() {
            let line = encode(msg);
            self.sent.lock().unwrap().push(line.trim_end().to_string());
            self.write_line(&line);
        }
    }

    fn peer_ip(&self) -> Option<std::net::IpAddr> {
        self.st.lock().unwrap().sock.as_ref().and_then(|s| s.peer_addr().ok()).map(|a| a.ip())
    }

    fn gone(&self, conn: u64, why: &str, lost: bool) {
        let mut st = self.st.lock().unwrap();
        if st.sock.is_none() || st.conn != conn {
            return;
        }
        if let Some(s) = st.sock.take() {
            let _ = s.shutdown(Shutdown::Both);
        }
        drop(st);
        self.emit(if lost { Event::Lost(why.to_string()) } else { Event::Closed(why.to_string()) });
    }

    fn refuse(&self, why_peer: &str, why_here: &str) {
        let s = self.st.lock().unwrap().sock.take();
        let Some(mut s) = s else { return };
        let line = encode(&[("t", json!("bye")), ("why", json!(why_peer))]);
        self.sent.lock().unwrap().push(line.trim_end().to_string());
        let _ = s.write_all(line.as_bytes());
        let _ = s.flush();
        let _ = s.shutdown(Shutdown::Write);
        self.emit(Event::Closed(why_here.to_string()));
    }

    fn dispatch(&self, conn: u64, msg: &Map<String, Value>) {
        let t = msg.get("t").and_then(Value::as_str).unwrap_or("");
        let host = self.is_host.load(Ordering::SeqCst);
        if host && matches!(t, "move" | "draw_offer" | "draw_accept" | "draw_decline" | "resign" | "timeout" | "aids" | "ready" | "pc") {
            self.to_relay(msg);
        }
        match t {
            "hello" if host => {
                match self.check_hello(conn, msg, self.peer_ip(), &mut |m| self.send(m)) {
                    Ok(true) => {}
                    Ok(false) => return,
                    Err((there, here)) => {
                        self.refuse(&there, &here);
                        return;
                    }
                }
                let peer = field(msg, "name", "Guest", 24);
                if truthy(msg.get("watch")) {
                    let s = {
                        let mut st = self.st.lock().unwrap();
                        if st.conn != conn {
                            return;
                        }
                        st.sock.take()
                    };
                    if let Some(s) = s {
                        self.add_watcher(conn, &peer, s, true);
                    }
                    return;
                }
                {
                    let mut st = self.st.lock().unwrap();
                    st.peer_name = peer.clone();
                    st.peer_room = truthy(msg.get("room"));
                }
                self.emit(Event::Connected(peer));
            }
            "start" | "room" | "resume" if !host => {
                if !self.st.lock().unwrap().announced {
                    let host_build = if truthy(msg.get("build")) { chars(&pystr(&msg["build"]), 64) } else { String::new() };
                    if let Err(why) = iq_common::release::check(&self.build, Some(&host_build), self.peer_ip()) {
                        self.refuse(&iq_common::release::mismatch(&host_build, &self.build), &why);
                        return;
                    }
                }
                let peer = field(msg, "name", "Host", 24);
                let first = {
                    let mut st = self.st.lock().unwrap();
                    st.peer_name = peer.clone();
                    !std::mem::replace(&mut st.announced, true)
                };
                if first {
                    self.emit(Event::Connected(peer));
                }
                if let Some(a) = msg.get("clock").and_then(Value::as_array).filter(|a| !a.is_empty()) {
                    let kind = a[0].as_str().unwrap_or("untimed").chars().take(16).collect();
                    let args = a[1..].iter().take(4).map(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)).unwrap_or(0)).collect();
                    self.emit(Event::TimeControl(kind, args));
                    if let Some(b) = msg.get("clock_b").and_then(Value::as_array).filter(|a| !a.is_empty()) {
                        let kind = b[0].as_str().unwrap_or("untimed").chars().take(16).collect();
                        let args = b[1..].iter().take(4).map(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)).unwrap_or(0)).collect();
                        self.emit(Event::TimeControlBlack(kind, args));
                    }
                }
                if t == "resume" {
                    self.emit(Event::Resume(Value::Object(msg.clone())));
                    return;
                }
                let you = if msg.get("you").and_then(Value::as_str) == Some("b") { 'b' } else { 'w' };
                self.emit(if t == "room" { Event::Room(you) } else { Event::Started(you) });
            }
            "auth" if !host => {
                match iq_joinauth::answer("kramnik", &self.pw, &pystr(msg.get("challenge").unwrap_or(&json!("")))) {
                    Ok(a) => {
                        let hello = self.hello(Some(&a));
                        self.send(&hello);
                    }
                    Err(e) => self.refuse("", &e),
                }
            }
            "ready" => self.emit(Event::Ready(truthy(msg.get("on")))),
            "move" => {
                let ply = msg.get("ply").and_then(|p| p.as_i64().or_else(|| p.as_f64().map(|f| f as i64))).unwrap_or(-1);
                if let Some(ms) = msg.get("clock").and_then(Value::as_f64).filter(|v| v.is_finite() && *v >= 0.0) {
                    self.emit(Event::MoverClock(ms));
                }
                self.emit(Event::Moved(ply, pystr(msg.get("san").unwrap_or(&json!("")))));
            }
            "draw_offer" => self.emit(Event::DrawOffered),
            "draw_accept" | "draw_decline" => self.emit(Event::DrawAnswered(t == "draw_accept")),
            "resign" => self.emit(Event::Resigned),
            "timeout" => self.emit(Event::Timeout),
            "view" if !host => {
                let ply = msg.get("ply").and_then(|p| p.as_i64().or_else(|| p.as_f64().map(|f| f as i64))).unwrap_or(-1);
                self.emit(Event::View(ply));
            }
            "aids" => {
                let list = |k: &str| msg.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(|n| n.replace(' ', "_")).collect::<Vec<_>>());
                let ids = list("ids").or_else(|| list("names")).unwrap_or_default();
                self.emit(Event::Aids(iq_common::aids::clean(ids.iter().map(|s| s.as_str())).into_iter().collect()));
            }
            "aid_rule" if !host => self.emit(Event::AidRule(truthy(msg.get("off")))),
            "watch" if !host => {
                if !self.st.lock().unwrap().announced {
                    let host_build = if truthy(msg.get("build")) { chars(&pystr(&msg["build"]), 64) } else { String::new() };
                    if let Err(why) = iq_common::release::check(&self.build, Some(&host_build), self.peer_ip()) {
                        self.refuse(&iq_common::release::mismatch(&host_build, &self.build), &why);
                        return;
                    }
                    let mut st = self.st.lock().unwrap();
                    st.announced = true;
                    st.peer_name = field(msg, "host", "Host", 24);
                }
                self.emit(Event::Watch(Value::Object(msg.clone())));
            }
            "watchers" if !host => self.emit(Event::Watchers(Value::Object(msg.clone()))),
            "refused" if !host => self.emit(Event::Refused(chars(&pystr(msg.get("why").unwrap_or(&json!(WATCHER_REFUSED))), 120))),
            "pc" => {
                if let Some(r) = msg.get("rating").and_then(Value::as_i64).filter(|r| (100..=3500).contains(r)) {
                    self.emit(Event::PeerRating(r));
                }
                self.emit(Event::PeerColour(chars(&pystr(msg.get("pc").unwrap_or(&json!(""))), 12)))
            }
            "chat" => {
                let text = chars(&pystr(msg.get("text").unwrap_or(&json!(""))), CHAT_MAX);
                match msg.get("from").filter(|_| !host).and_then(Value::as_str) {
                    Some(from) => self.emit(Event::ChatFrom(chars(from, 24), truthy(msg.get("watching")), text)),
                    None => self.emit(Event::Chat(text)),
                }
            }
            "chat_log" if !host => {
                let lines = msg.get("lines").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(|l| chars(l, CHAT_MAX + 40)).collect::<Vec<_>>()).unwrap_or_default();
                self.emit(Event::ChatLog(lines.into_iter().rev().take(CHAT_LOG).collect::<Vec<_>>().into_iter().rev().collect()));
            }
            "bye" => {
                let why = if truthy(msg.get("why")) {
                    pystr(&msg["why"])
                } else {
                    let p = self.st.lock().unwrap().peer_name.clone();
                    format!("{} left", if p.is_empty() { "the other player".to_string() } else { p })
                };
                self.gone(conn, &why, false);
            }
            _ => {}
        }
    }
}

pub struct Link {
    sh: Arc<Shared>,
    rx: Option<Receiver<Event>>,
    pub is_host: bool,
    pub port: u16,
    server_stop: Arc<AtomicBool>,
    conn_counter: Arc<Mutex<u64>>,
}

impl Link {
    pub fn new(name: &str, password: &str, build: Option<&str>) -> Link {
        let build = build.map(|b| b.trim().to_string()).unwrap_or_else(iq_common::release::version);
        let (tx, rx) = channel();
        Link {
            sh: Arc::new(Shared {
                name: name.into(),
                build,
                pw: iq_joinauth::clean(password),
                gate: Mutex::new(iq_joinauth::Gate::new("kramnik", password)),
                is_host: AtomicBool::new(false),
                st: Mutex::new(State { sock: None, peer_name: String::new(), conn: 0, peer_room: false, announced: false }),
                tx: Mutex::new(tx),
                sent: Mutex::new(vec![]),
                closed: AtomicBool::new(false),
                room: AtomicBool::new(false),
                watchers: Mutex::new(vec![]),
                watch_cap: AtomicUsize::new(0),
                watch: AtomicBool::new(false),
                seat_wanted: AtomicBool::new(false),
                relay: AtomicU64::new(0),
            }),
            rx: Some(rx),
            is_host: false,
            port: 0,
            server_stop: Arc::new(AtomicBool::new(false)),
            conn_counter: Arc::new(Mutex::new(0)),
        }
    }

    pub fn events(&mut self) -> Receiver<Event> {
        self.rx.take().expect("events already taken")
    }

    pub fn sent(&self) -> Vec<String> {
        self.sh.sent.lock().unwrap().clone()
    }

    pub fn peer_name(&self) -> String {
        self.sh.st.lock().unwrap().peer_name.clone()
    }

    pub fn offer_room(&self) {
        self.sh.room.store(true, Ordering::SeqCst);
    }

    pub fn offer_watch(&self) {
        self.sh.watch.store(true, Ordering::SeqCst);
    }

    pub fn allow_watchers(&self, n: usize) {
        self.sh.watch_cap.store(n, Ordering::SeqCst);
    }

    pub fn watcher_list(&self) -> Vec<(u64, String)> {
        self.sh.watchers.lock().unwrap().iter().map(|w| (w.0, w.1.clone())).collect()
    }

    pub fn send_watchers(&self, msg: &[(&str, Value)]) -> usize {
        let relay = self.sh.relay.load(Ordering::SeqCst);
        let mut w = self.sh.watchers.lock().unwrap();
        w.iter_mut().filter(|x| relay == 0 || x.0 != relay).map(|x| write_to(&mut x.2, msg)).filter(|ok| *ok).count()
    }

    pub fn want_seat_player(&self, on: bool) {
        self.sh.seat_wanted.store(on, Ordering::SeqCst);
    }

    pub fn set_relay(&self, id: u64) -> bool {
        if id != 0 && !self.sh.is_watcher(id) {
            return false;
        }
        self.sh.relay.store(id, Ordering::SeqCst);
        true
    }

    pub fn relay(&self) -> u64 {
        self.sh.relay.load(Ordering::SeqCst)
    }

    pub fn send_relay(&self, msg: &[(&str, Value)]) -> bool {
        let id = self.sh.relay.load(Ordering::SeqCst);
        if id == 0 {
            return false;
        }
        let mut w = self.sh.watchers.lock().unwrap();
        w.iter_mut().find(|x| x.0 == id).is_some_and(|x| write_to(&mut x.2, msg))
    }

    pub fn drop_watcher(&self, id: u64, why: &str) -> bool {
        let w = self.sh.watchers.lock().unwrap();
        let Some(x) = w.iter().find(|x| x.0 == id) else { return false };
        let Ok(mut s) = x.2.try_clone() else { return false };
        drop(w);
        write_to(&mut s, &[("t", json!("bye")), ("why", json!(why))]);
        let _ = s.shutdown(Shutdown::Both);
        true
    }

    pub fn room_message(&self, name: Option<&str>, guest_colour: char, kind: &str, args: &[i64], black: Option<(&str, &[i64])>) -> Vec<(&'static str, Value)> {
        let mut f = vec![("t", json!("room")), ("name", json!(name.unwrap_or(&self.sh.name))), ("you", json!(guest_colour.to_string())), ("clock", clock_json(kind, args))];
        if let Some((k, a)) = black {
            f.push(("clock_b", clock_json(k, a)));
        }
        f.push(("build", json!(self.sh.build)));
        f
    }

    pub fn start_message(&self, name: Option<&str>, guest_colour: char, kind: &str, args: &[i64], black: Option<(&str, &[i64])>) -> Vec<(&'static str, Value)> {
        let mut f = vec![("t", json!("start")), ("name", json!(name.unwrap_or(&self.sh.name))), ("you", json!(guest_colour.to_string())), ("clock", clock_json(kind, args))];
        if let Some((k, a)) = black {
            f.push(("clock_b", clock_json(k, a)));
        }
        f.push(("build", json!(self.sh.build)));
        f
    }

    pub fn send_watcher(&self, id: u64, msg: &[(&str, Value)]) -> bool {
        let mut w = self.sh.watchers.lock().unwrap();
        w.iter_mut().find(|x| x.0 == id).is_some_and(|x| write_to(&mut x.2, msg))
    }

    pub fn send_watchers_except(&self, skip: u64, msg: &[(&str, Value)]) -> usize {
        let relay = self.sh.relay.load(Ordering::SeqCst);
        let mut w = self.sh.watchers.lock().unwrap();
        w.iter_mut().filter(|x| x.0 != skip && (relay == 0 || x.0 != relay)).map(|x| write_to(&mut x.2, msg)).filter(|ok| *ok).count()
    }

    pub fn promote_watcher(&self, id: u64) -> bool {
        let mut st = self.sh.st.lock().unwrap();
        if st.sock.is_some() {
            return false;
        }
        let mut w = self.sh.watchers.lock().unwrap();
        let Some(k) = w.iter().position(|x| x.0 == id) else { return false };
        let (conn, name, sock) = w.remove(k);
        st.sock = Some(sock);
        st.conn = conn;
        st.peer_name = name;
        st.peer_room = true;
        true
    }

    pub fn locked(&self) -> bool {
        self.sh.gate.lock().unwrap().locked()
    }

    pub fn peer_has_room(&self) -> bool {
        self.sh.st.lock().unwrap().peer_room
    }

    fn attach(sh: &Arc<Shared>, counter: &Arc<Mutex<u64>>, s: TcpStream) {
        let conn = {
            let mut c = counter.lock().unwrap();
            *c += 1;
            *c
        };
        let reader = s.try_clone().expect("clone stream");
        {
            let mut st = sh.st.lock().unwrap();
            st.sock = Some(s);
            st.conn = conn;
            st.peer_room = false;
            st.announced = false;
        }
        let sh = sh.clone();
        std::thread::spawn(move || {
            let mut r = BufReader::new(reader);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match r.read_until(b'\n', &mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let Ok(Value::Object(msg)) = serde_json::from_slice::<Value>(&buf) else { continue };
                if sh.is_watcher(conn) {
                    if msg.get("t").and_then(Value::as_str) == Some("bye") {
                        break;
                    }
                    let mut w = r.get_ref().try_clone().expect("clone stream");
                    sh.watcher_said(conn, &msg, &mut w);
                    continue;
                }
                sh.dispatch(conn, &msg);
                if sh.is_watcher(conn) {
                    continue;
                }
                let st = sh.st.lock().unwrap();
                if st.sock.is_none() || st.conn != conn {
                    return;
                }
            }
            if let Some(name) = sh.drop_watcher(conn) {
                if !sh.closed.load(Ordering::SeqCst) {
                    sh.emit(Event::WatcherLeft(conn, name));
                }
                return;
            }
            sh.gone(conn, "the other player left", true);
        });
    }

    fn attach_watcher(sh: &Arc<Shared>, counter: &Arc<Mutex<u64>>, s: TcpStream) {
        let conn = {
            let mut c = counter.lock().unwrap();
            *c += 1;
            *c
        };
        let Ok(reader) = s.try_clone() else { return };
        let sh = sh.clone();
        std::thread::spawn(move || {
            let mut s = Some(s);
            let mut out = reader.try_clone().expect("clone stream");
            let ip = reader.peer_addr().ok().map(|a| a.ip());
            let mut r = BufReader::new(reader);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match r.read_until(b'\n', &mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let Ok(Value::Object(msg)) = serde_json::from_slice::<Value>(&buf) else { continue };
                let t = msg.get("t").and_then(Value::as_str).unwrap_or("");
                if let Some(sock) = s.take() {
                    if t != "hello" {
                        s = Some(sock);
                        continue;
                    }
                    match sh.check_hello(conn, &msg, ip, &mut |m| {
                        write_to(&mut out, m);
                    }) {
                        Ok(true) => {
                            if !sh.add_watcher(conn, &field(&msg, "name", "Guest", 24), sock, truthy(msg.get("watch"))) {
                                return;
                            }
                        }
                        Ok(false) => s = Some(sock),
                        Err((there, _)) => {
                            let mut sock = sock;
                            write_to(&mut sock, &[("t", json!("bye")), ("why", json!(there))]);
                            let _ = sock.shutdown(Shutdown::Write);
                            return;
                        }
                    }
                    continue;
                }
                if sh.is_watcher(conn) {
                    if t == "bye" {
                        break;
                    }
                    sh.watcher_said(conn, &msg, &mut out);
                    continue;
                }
                let peer = {
                    let st = sh.st.lock().unwrap();
                    st.sock.is_some() && st.conn == conn
                };
                if !peer {
                    return;
                }
                sh.dispatch(conn, &msg);
            }
            if let Some(name) = sh.drop_watcher(conn) {
                if !sh.closed.load(Ordering::SeqCst) {
                    sh.emit(Event::WatcherLeft(conn, name));
                }
                return;
            }
            sh.gone(conn, "the other player left", true);
        });
    }

    pub fn host(&mut self, port: u16, address: Option<&str>) -> bool {
        self.is_host = true;
        self.sh.is_host.store(true, Ordering::SeqCst);
        let addr: SocketAddr = match address {
            Some(a) => match (a, port).to_socket_addrs().ok().and_then(|mut x| x.next()) {
                Some(x) => x,
                None => return false,
            },
            None => SocketAddr::from(([0, 0, 0, 0], port)),
        };
        let Ok(l) = TcpListener::bind(addr) else { return false };
        self.port = l.local_addr().map(|a| a.port()).unwrap_or(port);
        l.set_nonblocking(true).ok();
        let (sh, counter, stop) = (self.sh.clone(), self.conn_counter.clone(), self.server_stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                match l.accept() {
                    Ok((mut s, _)) => {
                        s.set_nonblocking(false).ok();
                        let taken = sh.st.lock().unwrap().sock.is_some();
                        if taken && sh.watchers.lock().unwrap().len() < sh.watch_cap.load(Ordering::SeqCst) {
                            Link::attach_watcher(&sh, &counter, s);
                        } else if taken {
                            let _ = s.write_all(b"{\"t\":\"bye\",\"why\":\"this table is full\"}\n");
                            let _ = s.shutdown(Shutdown::Write);
                        } else {
                            Link::attach(&sh, &counter, s);
                        }
                    }
                    Err(_) => std::thread::sleep(std::time::Duration::from_millis(5)),
                }
            }
        });
        true
    }

    pub fn join(&mut self, host: &str, port: u16) {
        let (sh, counter) = (self.sh.clone(), self.conn_counter.clone());
        let target = format!("{host}:{port}");
        std::thread::spawn(move || match TcpStream::connect(&target) {
            Ok(s) => {
                Link::attach(&sh, &counter, s);
                let hello = sh.hello(None);
                sh.send(&hello);
            }
            Err(e) => sh.emit(Event::Closed(e.to_string())),
        });
    }

    pub fn send(&self, msg: &[(&str, Value)]) {
        self.sh.send(msg);
    }

    pub fn drop_peer(&self, why: &str) {
        let s = self.sh.st.lock().unwrap().sock.take();
        let Some(mut s) = s else { return };
        let line = encode(&[("t", json!("bye")), ("why", json!(why))]);
        self.sh.sent.lock().unwrap().push(line.trim_end().to_string());
        let _ = s.write_all(line.as_bytes());
        let _ = s.flush();
        let _ = s.shutdown(Shutdown::Write);
    }

    pub fn cut(&self) {
        if let Some(s) = self.sh.st.lock().unwrap().sock.as_ref() {
            let _ = s.shutdown(Shutdown::Both);
        }
    }

    pub fn attached(&self) -> bool {
        self.sh.st.lock().unwrap().sock.is_some()
    }

    pub fn start_game(&self, guest_colour: char) {
        self.send(&[("t", json!("start")), ("name", json!(self.sh.name)), ("you", json!(guest_colour.to_string())), ("build", json!(self.sh.build))]);
    }

    pub fn send_move(&self, ply: i64, san: &str) {
        self.send(&[("t", json!("move")), ("ply", json!(ply)), ("san", json!(san))]);
    }

    pub fn start_game_timed(&self, guest_colour: char, kind: &str, args: &[i64]) {
        self.start_game_sides(guest_colour, kind, args, None);
    }

    pub fn start_game_sides(&self, guest_colour: char, kind: &str, args: &[i64], black: Option<(&str, &[i64])>) {
        self.send(&self.start_message(None, guest_colour, kind, args, black));
    }

    pub fn send_resume(&self, guest_colour: char, sans: &[String], kind: &str, args: &[i64], left: [f64; 2], moves: [u32; 2]) {
        self.send_resume_sides(guest_colour, sans, kind, args, None, left, moves);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn send_resume_sides(&self, guest_colour: char, sans: &[String], kind: &str, args: &[i64], black: Option<(&str, &[i64])>, left: [f64; 2], moves: [u32; 2]) {
        let mut f = vec![
            ("t", json!("resume")),
            ("name", json!(self.sh.name)),
            ("you", json!(guest_colour.to_string())),
            ("sans", json!(sans)),
            ("clock", clock_json(kind, args)),
        ];
        if let Some((k, a)) = black {
            f.push(("clock_b", clock_json(k, a)));
        }
        f.push(("left", json!([left[0].max(0.0).round() as i64, left[1].max(0.0).round() as i64])));
        f.push(("moves", json!(moves)));
        f.push(("build", json!(self.sh.build)));
        self.send(&f);
    }

    pub fn send_room(&self, guest_colour: char, kind: &str, args: &[i64]) {
        self.send_room_sides(guest_colour, kind, args, None);
    }

    pub fn send_room_sides(&self, guest_colour: char, kind: &str, args: &[i64], black: Option<(&str, &[i64])>) {
        self.send(&self.room_message(None, guest_colour, kind, args, black));
    }

    pub fn send_ready(&self, on: bool) {
        self.send(&[("t", json!("ready")), ("on", json!(on))]);
    }

    pub fn send_move_clocked(&self, ply: i64, san: &str, left_ms: Option<f64>) {
        match left_ms {
            Some(ms) => self.send(&[("t", json!("move")), ("ply", json!(ply)), ("san", json!(san)), ("clock", json!(ms.max(0.0).round() as i64))]),
            None => self.send_move(ply, san),
        }
    }

    pub fn send_aids(&self, names: &[String], ids: &[String]) {
        self.send(&[("t", json!("aids")), ("names", json!(names)), ("ids", json!(ids))]);
    }

    pub fn send_simple(&self, t: &str) {
        self.send(&[("t", json!(t))]);
    }

    pub fn send_chat(&self, text: &str) {
        self.send(&[("t", json!("chat")), ("text", json!(text))]);
    }

    pub fn close(&self) {
        self.send(&[("t", json!("bye"))]);
        self.sh.closed.store(true, Ordering::SeqCst);
        if let Some(s) = self.sh.st.lock().unwrap().sock.as_ref() {
            let _ = s.shutdown(Shutdown::Write);
        }
        self.server_stop.store(true, Ordering::SeqCst);
        for (_, _, mut s) in std::mem::take(&mut *self.sh.watchers.lock().unwrap()) {
            write_to(&mut s, &[("t", json!("bye")), ("why", json!("the host closed the table"))]);
            let _ = s.shutdown(Shutdown::Both);
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.server_stop.store(true, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sha256_vectors() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(password_hash("  "), "");
    }
    #[test]
    fn encode_like_python() {
        assert_eq!(encode(&[("t", json!("chat")), ("text", json!("é🙂"))]), "{\"t\": \"chat\", \"text\": \"\\u00e9\\ud83d\\ude42\"}\n");
    }
}
