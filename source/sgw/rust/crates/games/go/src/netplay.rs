// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::py_truthy;
use crate::query::py_json_dumps;
use crate::utils::py_str;
use serde_json::{json, Map, Value};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const DEFAULT_PORT: u16 = 47830;
pub const PROTOCOL: i64 = 1;

pub type Message = Map<String, Value>;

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

pub fn password_hash(text: &str) -> String {
    let t = crate::sgf::py_strip(text);
    if t.is_empty() { String::new() } else { sha256_hex(t.as_bytes()) }
}

pub fn encode(msg: &[(&str, Value)]) -> String {
    let m: Message = msg.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    py_json_dumps(&Value::Object(m)) + "\n"
}

fn first_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn field(msg: &Message, key: &str, default: &str, n: usize) -> String {
    first_chars(&msg.get(key).map(py_str).unwrap_or_else(|| default.to_string()), n)
}

fn truthy_str(msg: &Message, key: &str) -> String {
    match msg.get(key) {
        Some(v) if py_truthy(v) => py_str(v),
        _ => String::new(),
    }
}

struct State {
    sock: Option<TcpStream>,
    peer_name: String,
    conn: u64,
    conn_counter: u64,
}

struct Shared {
    name: String,
    pw: String,
    gate: Mutex<iq_joinauth::Gate>,
    build: String,
    is_host: AtomicBool,
    closing: AtomicBool,
    st: Mutex<State>,
    on_message: Box<dyn Fn(Message) + Send + Sync>,
    record: AtomicBool,
    wire_sent: Mutex<String>,
    wire_recv: Mutex<String>,
    room: AtomicBool,
    watchers: Mutex<Vec<(u64, String, TcpStream)>>,
    watch_cap: AtomicUsize,
    watch: AtomicBool,
    relay: AtomicU64,
}

pub const WATCHER_REFUSED: &str = "You are watching: only the players can move, resign or pause.";

impl Shared {
    fn write(&self, s: &mut TcpStream, text: &str) -> bool {
        if self.record.load(Ordering::SeqCst) {
            self.wire_sent.lock().unwrap().push_str(text);
        }
        s.write_all(text.as_bytes()).and_then(|_| s.flush()).is_ok()
    }

    fn send(&self, msg: &[(&str, Value)]) -> bool {
        let line = encode(msg);
        let mut st = self.st.lock().unwrap();
        match st.sock.as_mut() {
            None => false,
            Some(s) => {
                let s: &mut TcpStream = s;
                if self.record.load(Ordering::SeqCst) {
                    self.wire_sent.lock().unwrap().push_str(&line);
                }
                s.write_all(line.as_bytes()).and_then(|_| s.flush()).is_ok()
            }
        }
    }

    fn message(&self, msg: Message) {
        (self.on_message)(msg);
    }

    fn tell(&self, t: &str, fields: &[(&str, Value)]) {
        let mut m = Message::new();
        m.insert("t".into(), json!(t));
        for (k, v) in fields {
            m.insert((*k).into(), v.clone());
        }
        (self.on_message)(m);
    }

    fn is_watcher(&self, conn: u64) -> bool {
        self.watchers.lock().unwrap().iter().any(|w| w.0 == conn)
    }

    fn hello(&self, auth: Option<&str>) -> Vec<(&'static str, Value)> {
        let mut hello = vec![("t", json!("hello")), ("name", json!(self.name)), ("version", json!(PROTOCOL)), ("build", json!(self.build)), ("pw", json!(""))];
        if let Some(a) = auth {
            hello.push(("auth", json!(a)));
        }
        if self.room.load(Ordering::SeqCst) {
            hello.push(("room", json!(true)));
        }
        if self.watch.load(Ordering::SeqCst) {
            hello.push(("watch", json!(true)));
        }
        hello
    }

    fn bye_line(why: &str) -> String {
        encode(&[("t", json!("bye")), ("why", json!(why))])
    }
}

pub struct NetLink {
    sh: Arc<Shared>,
    pub is_host: bool,
    pub port: u16,
    stop: Arc<AtomicBool>,
    listener_open: bool,
}

impl NetLink {
    pub fn new(name: &str, password: &str, build: Option<&str>, on_message: impl Fn(Message) + Send + Sync + 'static) -> NetLink {
        let build = match build {
            Some(b) => crate::sgf::py_strip(b).to_string(),
            None => iq_common::release::version(),
        };
        NetLink {
            sh: Arc::new(Shared {
                name: name.to_string(),
                pw: iq_joinauth::clean(password),
                gate: Mutex::new(iq_joinauth::Gate::new("go", password)),
                build,
                is_host: AtomicBool::new(false),
                closing: AtomicBool::new(false),
                st: Mutex::new(State { sock: None, peer_name: String::new(), conn: 0, conn_counter: 0 }),
                on_message: Box::new(on_message),
                record: AtomicBool::new(false),
                wire_sent: Mutex::new(String::new()),
                wire_recv: Mutex::new(String::new()),
                room: AtomicBool::new(false),
                watchers: Mutex::new(vec![]),
                watch_cap: AtomicUsize::new(0),
                watch: AtomicBool::new(false),
                relay: AtomicU64::new(0),
            }),
            is_host: false,
            port: 0,
            stop: Arc::new(AtomicBool::new(false)),
            listener_open: false,
        }
    }

    pub fn with_channel(name: &str, password: &str, build: Option<&str>) -> (NetLink, Receiver<Message>) {
        let (tx, rx) = channel();
        let tx = Mutex::new(tx);
        (NetLink::new(name, password, build, move |m| { let _ = tx.lock().unwrap().send(m); }), rx)
    }

    pub fn connected(&self) -> bool {
        self.sh.st.lock().unwrap().sock.is_some()
    }

    pub fn peer_name(&self) -> String {
        self.sh.st.lock().unwrap().peer_name.clone()
    }

    pub fn locked(&self) -> bool {
        self.sh.gate.lock().unwrap().locked()
    }

    pub fn build(&self) -> &str {
        &self.sh.build
    }

    pub fn record_wire(&self) {
        self.sh.record.store(true, Ordering::SeqCst);
    }
    pub fn wire_sent(&self) -> String {
        self.sh.wire_sent.lock().unwrap().clone()
    }
    pub fn wire_recv(&self) -> String {
        self.sh.wire_recv.lock().unwrap().clone()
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
        let line = encode(msg);
        let relay = self.sh.relay.load(Ordering::SeqCst);
        let mut w = self.sh.watchers.lock().unwrap();
        let mut n = 0;
        for (_, _, s) in w.iter_mut().filter(|x| x.0 != relay || relay == 0) {
            if s.write_all(line.as_bytes()).and_then(|_| s.flush()).is_ok() {
                n += 1;
            } else {
                let _ = s.shutdown(Shutdown::Both);
            }
        }
        n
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
        let line = encode(msg);
        let mut w = self.sh.watchers.lock().unwrap();
        let Some((_, _, s)) = w.iter_mut().find(|x| x.0 == id) else { return false };
        if self.sh.record.load(Ordering::SeqCst) {
            self.sh.wire_sent.lock().unwrap().push_str(&line);
        }
        s.write_all(line.as_bytes()).and_then(|_| s.flush()).is_ok()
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
        true
    }

    pub fn host(&mut self, port: u16, address: &str) -> std::io::Result<()> {
        self.is_host = true;
        self.sh.is_host.store(true, Ordering::SeqCst);
        let addr: SocketAddr = (address, port).to_socket_addrs()?.next().ok_or_else(|| std::io::Error::other("no address"))?;
        let listener = TcpListener::bind(addr)?;
        self.port = listener.local_addr()?.port();
        listener.set_nonblocking(true)?;
        self.listener_open = true;
        let (sh, stop) = (self.sh.clone(), self.stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut s, _)) => {
                        s.set_nonblocking(false).ok();
                        let cap = sh.watch_cap.load(Ordering::SeqCst);
                        if sh.st.lock().unwrap().sock.is_some() && sh.watchers.lock().unwrap().len() >= cap {
                            sh.write(&mut s, "{\"t\":\"bye\",\"why\":\"this game is full\"}\n");
                            let _ = s.shutdown(Shutdown::Both);
                            continue;
                        }
                        NetLink::attach_pending(&sh, s);
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(5)),
                }
            }
        });
        Ok(())
    }

    pub fn join(&mut self, host: &str, port: u16, timeout: Duration) -> std::io::Result<()> {
        let mut last = std::io::Error::other("no address");
        let mut stream = None;
        for addr in (host, port).to_socket_addrs()? {
            match TcpStream::connect_timeout(&addr, timeout) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) => last = e,
            }
        }
        let s = stream.ok_or(last)?;
        NetLink::attach(&self.sh, s);
        let hello = self.sh.hello(None);
        self.send(&hello);
        Ok(())
    }

    fn attach(sh: &Arc<Shared>, s: TcpStream) {
        s.set_nodelay(true).ok();
        let reader = s.try_clone().expect("clone the socket");
        let conn = {
            let mut st = sh.st.lock().unwrap();
            st.conn_counter += 1;
            st.conn = st.conn_counter;
            st.sock = Some(s);
            st.conn
        };
        let sh = sh.clone();
        std::thread::spawn(move || NetLink::read_loop(sh, reader, conn, None));
    }

    fn attach_pending(sh: &Arc<Shared>, s: TcpStream) {
        s.set_nodelay(true).ok();
        let Ok(reader) = s.try_clone() else { return };
        let conn = {
            let mut st = sh.st.lock().unwrap();
            st.conn_counter += 1;
            st.conn_counter
        };
        let sh = sh.clone();
        std::thread::spawn(move || NetLink::read_loop(sh, reader, conn, Some(s)));
    }

    fn read_loop(sh: Arc<Shared>, mut s: TcpStream, conn: u64, mut pending: Option<TcpStream>) {
        let mut refused = false;
        let mut buf: Vec<u8> = vec![];
        let mut why: Value = json!("the other player left");
        let mut host_checked = false;
        let mut byed = false;
        let mut chunk = vec![0u8; 65536];
        'recv: loop {
            let n = match s.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            if sh.record.load(Ordering::SeqCst) {
                sh.wire_recv.lock().unwrap().push_str(&String::from_utf8_lossy(&chunk[..n]));
            }
            buf.extend_from_slice(&chunk[..n]);
            while let Some(pos) = buf.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = buf.drain(..=pos).take(pos).collect();
                let Ok(Value::Object(msg)) = serde_json::from_slice::<Value>(&line) else { continue };
                let t = msg.get("t").and_then(|t| t.as_str()).unwrap_or("");
                let is_host = sh.is_host.load(Ordering::SeqCst);
                if t == "bye" {
                    byed = true;
                    let peer = sh.st.lock().unwrap().peer_name.clone();
                    why = match msg.get("why") {
                        Some(w) if py_truthy(w) => w.clone(),
                        _ => json!(format!("{} left", if peer.is_empty() { "the other player".to_string() } else { peer })),
                    };
                    break 'recv;
                }
                if is_host && pending.is_none() && sh.is_watcher(conn) {
                    if conn == sh.relay.load(Ordering::SeqCst) && t != "hello" {
                        sh.tell("relay", &[("id", json!(conn)), ("msg", Value::Object(msg.clone()))]);
                        continue;
                    }
                    match t {
                        "aids" => {
                            let ids = msg.get("ids").cloned().unwrap_or(json!([]));
                            sh.tell("watcher_aids", &[("id", json!(conn)), ("ids", ids)]);
                        }
                        "chat" => {
                            let name = sh.watchers.lock().unwrap().iter().find(|w| w.0 == conn).map(|w| w.1.clone()).unwrap_or_default();
                            let text: String = msg.get("text").and_then(|v| v.as_str()).unwrap_or("").chars().take(300).collect();
                            sh.tell("watcher_chat", &[("id", json!(conn)), ("name", json!(name)), ("text", json!(text))]);
                        }
                        "hello" | "pc" => {}
                        _ => {
                            let line = encode(&[("t", json!("refused")), ("why", json!(WATCHER_REFUSED))]);
                            sh.write(&mut s, &line);
                        }
                    }
                    continue;
                }
                let peer_ip = s.peer_addr().ok().map(|a| a.ip());
                if t == "hello" && is_host {
                    let peer_build = first_chars(&truthy_str(&msg, "build"), 64);
                    if iq_common::release::check(&sh.build, Some(&peer_build), peer_ip).is_err() {
                        let line = Shared::bye_line(&iq_common::release::mismatch(&peer_build, &sh.build));
                        sh.write(&mut s, &line);
                        why = json!(format!("{} could not join. {}", field(&msg, "name", "Guest", 24), iq_common::release::mismatch(&sh.build, &peer_build)));
                        refused = true;
                        break 'recv;
                    }
                }
                if (t == "room" || t == "start" || t == "resume" || t == "watch") && !is_host && !host_checked {
                    host_checked = true;
                    let host_build = first_chars(&truthy_str(&msg, "build"), 64);
                    if let Err(e) = iq_common::release::check(&sh.build, Some(&host_build), peer_ip) {
                        let line = Shared::bye_line(&iq_common::release::mismatch(&host_build, &sh.build));
                        sh.write(&mut s, &line);
                        why = json!(e);
                        break 'recv;
                    }
                }
                if t == "hello" && is_host && sh.gate.lock().unwrap().locked() {
                    let peer = s.peer_addr().map(|a| a.to_string()).unwrap_or_default();
                    let res = match msg.get("auth").and_then(Value::as_str) {
                        None => match sh.gate.lock().unwrap().hello(conn, &peer) {
                            Ok(ch) => {
                                let line = encode(&[("t", json!("auth")), ("challenge", json!(ch))]);
                                sh.write(&mut s, &line);
                                continue;
                            }
                            Err(w) => Err(w),
                        },
                        Some(a) => sh.gate.lock().unwrap().check(conn, &peer, a),
                    };
                    if let Err(w) = res {
                        sh.write(&mut s, &Shared::bye_line(&w));
                        why = json!(format!("Refused {}: {}", field(&msg, "name", "Guest", 24), if w == iq_joinauth::WRONG { "wrong password." } else { "no password, or too many wrong ones." }));
                        refused = true;
                        break 'recv;
                    }
                }
                if t == "auth" && !is_host {
                    let a = match iq_joinauth::answer("go", &sh.pw, &truthy_str(&msg, "challenge")) {
                        Ok(a) => a,
                        Err(e) => {
                            why = json!(e);
                            break 'recv;
                        }
                    };
                    let hello = sh.hello(Some(&a));
                    sh.send(&hello);
                    continue;
                }
                if t == "hello" && is_host {
                    if let Some(p) = pending.take() {
                        let mut st = sh.st.lock().unwrap();
                        let wants = msg.get("watch").is_some_and(py_truthy);
                        let cap = sh.watch_cap.load(Ordering::SeqCst);
                        if (st.sock.is_some() || wants) && cap > 0 {
                            drop(st);
                            let mut w = sh.watchers.lock().unwrap();
                            if w.len() >= cap {
                                drop(w);
                                let full = format!("this game is full: {cap} people are watching already");
                                sh.write(&mut s, &Shared::bye_line(&full));
                                why = json!(full);
                                pending = Some(p);
                                break 'recv;
                            }
                            let name = field(&msg, "name", "Guest", 24);
                            w.push((conn, name.clone(), p));
                            drop(w);
                            sh.tell("watcher", &[("id", json!(conn)), ("name", json!(name)), ("asked", json!(wants))]);
                            continue;
                        }
                        if st.sock.is_some() || wants {
                            drop(st);
                            let why_full = if wants { "this game takes no watchers" } else { "this game is full" };
                            sh.write(&mut s, &Shared::bye_line(why_full));
                            why = json!(why_full);
                            break 'recv;
                        }
                        st.sock = Some(p);
                        st.conn = conn;
                    }
                }
                if t == "hello" || t == "start" || t == "resume" {
                    let default = if is_host { "Guest" } else { "Host" };
                    sh.st.lock().unwrap().peer_name = field(&msg, "name", default, 24);
                }
                sh.message(msg);
            }
        }
        let gone = {
            let mut w = sh.watchers.lock().unwrap();
            w.iter().position(|x| x.0 == conn).map(|k| w.remove(k))
        };
        if let Some((_, name, sock)) = gone {
            let _ = sock.shutdown(Shutdown::Both);
            let _ = sh.relay.compare_exchange(conn, 0, Ordering::SeqCst, Ordering::SeqCst);
            if !sh.closing.load(Ordering::SeqCst) {
                sh.tell("watcher_left", &[("id", json!(conn)), ("name", json!(name))]);
            }
            return;
        }
        if let Some(p) = pending.take() {
            let _ = p.shutdown(Shutdown::Both);
            if refused && !sh.closing.load(Ordering::SeqCst) {
                let mut m = Message::new();
                m.insert("t".into(), json!("closed"));
                m.insert("why".into(), why);
                sh.message(m);
            }
            return;
        }
        let mut st = sh.st.lock().unwrap();
        if st.conn == conn && st.sock.is_some() {
            if let Some(sock) = st.sock.take() {
                let _ = sock.shutdown(Shutdown::Both);
            }
            drop(st);
            if !sh.closing.load(Ordering::SeqCst) {
                let mut m = Message::new();
                m.insert("t".into(), json!("closed"));
                m.insert("why".into(), why);
                if !byed && !refused {
                    m.insert("lost".into(), json!(true));
                }
                sh.message(m);
            }
        }
    }

    pub fn send(&self, msg: &[(&str, Value)]) -> bool {
        self.sh.send(msg)
    }

    pub fn drop_watcher(&self, id: u64, why: &str) -> bool {
        let w = self.sh.watchers.lock().unwrap();
        let Some((_, _, s)) = w.iter().find(|x| x.0 == id) else { return false };
        let Ok(mut s) = s.try_clone() else { return false };
        drop(w);
        self.sh.write(&mut s, &Shared::bye_line(why));
        let _ = s.shutdown(Shutdown::Both);
        true
    }

    pub fn drop_peer(&self, why: &str) {
        let s = self.sh.st.lock().unwrap().sock.take();
        if let Some(mut s) = s {
            self.sh.write(&mut s, &Shared::bye_line(why));
            let _ = s.shutdown(Shutdown::Both);
        }
    }

    pub fn cut(&self) {
        if let Some(s) = self.sh.st.lock().unwrap().sock.as_ref() {
            let _ = s.shutdown(Shutdown::Both);
        }
    }

    pub fn close(&mut self) {
        self.sh.closing.store(true, Ordering::SeqCst);
        self.drop_peer("");
        for (_, _, mut s) in std::mem::take(&mut *self.sh.watchers.lock().unwrap()) {
            let _ = s.write_all(Shared::bye_line("the host closed the table").as_bytes());
            let _ = s.shutdown(Shutdown::Both);
        }
        self.stop.store(true, Ordering::SeqCst);
        self.listener_open = false;
    }
}

impl Drop for NetLink {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}
