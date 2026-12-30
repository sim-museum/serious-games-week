// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::protocol::*;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum ClientEvent {
    Connected(String),
    Disconnected,
    Failed(String, String),
    Message(Msg),
}

enum Inbox {
    Line(String),
    Closed,
}

pub struct Client {
    pub player_name: String,
    pub app_version: String,
    pw: String,
    pub client_id: Option<String>,
    pub server_name: Option<String>,
    pub my_seat: Option<usize>,
    pub seats: BTreeMap<usize, Option<String>>,
    stream: Option<TcpStream>,
    rx: Option<Receiver<Inbox>>,
    pub wire: Vec<String>,
    pub record_wire: bool,
    pub token: String,
    last_rx: std::time::Instant,
}

impl Client {
    pub fn new(player_name: &str, app_version: &str, password: &str) -> Client {
        Client {
            player_name: player_name.into(),
            app_version: app_version.trim().into(),
            pw: iq_joinauth::clean(password),
            client_id: None,
            server_name: None,
            my_seat: None,
            seats: BTreeMap::new(),
            stream: None,
            rx: None,
            wire: vec![],
            record_wire: false,
            token: String::new(),
            last_rx: std::time::Instant::now(),
        }
    }

    pub fn connect(&mut self, host: &str, port: u16, timeout_ms: u64) -> Result<(), String> {
        self.disconnect_quiet();
        let addrs = (host, port).to_socket_addrs().map_err(|e| format!("Connection error: {e}"))?;
        let mut last = "Connection timed out".to_string();
        let mut stream = None;
        for a in addrs {
            match TcpStream::connect_timeout(&a, Duration::from_millis(timeout_ms)) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => last = "Connection timed out".into(),
                Err(e) => last = format!("Connection error: {e}"),
            }
        }
        let s = stream.ok_or(last)?;
        let reader = s.try_clone().map_err(|e| e.to_string())?;
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut r = BufReader::new(reader);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match r.read_until(b'\n', &mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let _ = tx.send(Inbox::Line(String::from_utf8_lossy(&buf).into_owned()));
                    }
                }
            }
            let _ = tx.send(Inbox::Closed);
        });
        self.stream = Some(s);
        self.rx = Some(rx);
        let mut req = make_connect_request(&self.player_name, &self.app_version, "");
        if !self.token.is_empty() {
            req.payload.insert("token".into(), serde_json::json!(self.token));
        }
        self.last_rx = std::time::Instant::now();
        self.send(&req);
        Ok(())
    }

    pub fn is_connected(&self) -> bool {
        self.stream.is_some()
    }

    pub fn send(&mut self, msg: &Msg) {
        let line = msg.to_json();
        if let Some(s) = self.stream.as_mut() {
            let _ = s.write_all(line.as_bytes());
            let _ = s.flush();
            if self.record_wire {
                self.wire.push(line.trim_end().to_string());
            }
        }
    }

    pub fn request_seat(&mut self, seat: usize) {
        self.send(&make_seat_request(seat as i64));
    }
    pub fn send_action(&mut self, action: &str, amount: serde_json::Value) {
        self.send(&make_player_action(action, amount));
    }
    pub fn send_chat(&mut self, text: &str) {
        let m = make_chat_message(&self.player_name, text);
        self.send(&m);
    }
    pub fn send_new_hand_vote(&mut self) {
        self.send(&make_new_hand_vote());
    }
    pub fn send_feature_toggle(&mut self, features: serde_json::Value) {
        let m = make_feature_toggle(&self.player_name, features);
        self.send(&m);
    }

    pub fn silent_ms(&self) -> u128 {
        self.last_rx.elapsed().as_millis()
    }

    pub fn drop_connection(&mut self) -> bool {
        if self.stream.is_none() {
            return false;
        }
        self.disconnect_quiet();
        self.reset();
        true
    }

    pub fn disconnect(&mut self) {
        if self.stream.is_some() {
            self.send(&make_disconnect());
        }
        self.disconnect_quiet();
    }

    fn disconnect_quiet(&mut self) {
        if let Some(s) = self.stream.take() {
            let _ = s.shutdown(Shutdown::Both);
        }
        self.rx = None;
    }

    fn reset(&mut self) {
        self.client_id = None;
        self.server_name = None;
        self.my_seat = None;
        self.seats.clear();
    }

    pub fn poll(&mut self) -> Vec<ClientEvent> {
        let mut out = vec![];
        let mut lines = vec![];
        let mut closed = false;
        if let Some(rx) = &self.rx {
            while let Ok(m) = rx.try_recv() {
                match m {
                    Inbox::Line(l) => lines.push(l),
                    Inbox::Closed => closed = true,
                }
            }
        }
        if !lines.is_empty() {
            self.last_rx = std::time::Instant::now();
        }
        for l in lines {
            if let Some(m) = Msg::from_json(&l) {
                self.handle(m, &mut out);
            }
        }
        if closed && self.stream.is_some() {
            self.disconnect_quiet();
            self.reset();
            out.push(ClientEvent::Disconnected);
        }
        out
    }

    pub fn poll_wait(&mut self, ms: u64) -> Vec<ClientEvent> {
        let t = std::time::Instant::now();
        loop {
            let v = self.poll();
            if !v.is_empty() || t.elapsed() >= Duration::from_millis(ms) {
                return v;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn handle(&mut self, msg: Msg, out: &mut Vec<ClientEvent>) {
        match msg.ty.as_str() {
            "CONNECT_ACCEPT" => {
                let host_ver = msg.str("app_version").unwrap_or("").trim().to_string();
                let peer = self.stream.as_ref().and_then(|s| s.peer_addr().ok()).map(|a| a.ip());
                if let Err(why) = iq_common::release::check(&self.app_version, Some(&host_ver), peer) {
                    let bye = Msg::new("DISCONNECT", serde_json::Map::new());
                    self.send(&bye);
                    self.disconnect_quiet();
                    out.push(ClientEvent::Failed(why, "version_mismatch".into()));
                    return;
                }
                self.client_id = msg.str("client_id").map(String::from);
                if let Some(seat) = msg.get("rejoined").and_then(|v| v.as_u64()) {
                    self.my_seat = Some(seat as usize);
                }
                let n = msg.str("server_name").unwrap_or("Poker Table").to_string();
                self.server_name = Some(n.clone());
                out.push(ClientEvent::Connected(n));
            }
            "AUTH_CHALLENGE" => {
                match iq_joinauth::answer("poker", &self.pw, msg.str("challenge").unwrap_or("")) {
                    Ok(a) => {
                        let mut req = make_connect_request_auth(&self.player_name, &self.app_version, &a);
                        if !self.token.is_empty() {
                            req.payload.insert("token".into(), serde_json::json!(self.token));
                        }
                        self.send(&req);
                    }
                    Err(why) => {
                        self.disconnect_quiet();
                        out.push(ClientEvent::Failed(why, "wrong_password".into()));
                    }
                }
            }
            "CONNECT_REJECT" => {
                let why = msg.str("reason").unwrap_or("Connection rejected").to_string();
                let code = msg.str("code").unwrap_or("").to_string();
                out.push(ClientEvent::Failed(why, code));
            }
            "SEAT_LIST" => {
                self.seats = match msg.get("seats") {
                    Some(serde_json::Value::Object(m)) => {
                        m.iter().filter_map(|(k, v)| Some((k.parse::<usize>().ok()?, v.as_str().map(String::from)))).collect()
                    }
                    _ => BTreeMap::new(),
                };
                out.push(ClientEvent::Message(msg));
            }
            "SEAT_CONFIRM" => {
                self.my_seat = msg.get("seat_index").and_then(|v| v.as_u64()).map(|s| s as usize);
                out.push(ClientEvent::Message(msg));
            }
            "HEARTBEAT" => self.send(&make_heartbeat_ack()),
            _ => out.push(ClientEvent::Message(msg)),
        }
    }
}
