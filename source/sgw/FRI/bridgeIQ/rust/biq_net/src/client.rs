// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::protocol::*;
use biq_core::models::*;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum GuestEvent {
    Connected { server_name: String, seat: Seat, partner: Seat, host_seat: Seat, colour: String },
    SeatList { seats: Vec<(char, Option<String>)>, host_seat: String, colours: Vec<(char, String)> },
    GameStart,
    SeatTaken { reason: String, free: Vec<char> },
    Failed { reason: String, code: String },
    Message(Message),
    Disconnected,
    HostLeft,
}

pub struct Guest {
    stream: Arc<Mutex<Option<TcpStream>>>,
    stop: Arc<AtomicBool>,
}

#[derive(Clone, Debug)]
pub struct GuestConfig {
    pub host: String,
    pub port: u16,
    pub name: String,
    pub colour: String,
    pub seat: Option<Seat>,
    pub password: String,
    pub app_version: String,
    pub heartbeat: Duration,
    pub timeout: Duration,
    pub can_host: bool,
}

impl GuestConfig {
    pub fn new(host: &str, port: u16, name: &str, seat: Option<Seat>) -> GuestConfig {
        GuestConfig { host: host.into(), port, name: name.into(), colour: String::new(), seat, password: String::new(), app_version: iq_common::release::version(), heartbeat: Duration::from_millis(HEARTBEAT_INTERVAL_MS), timeout: Duration::from_millis(HEARTBEAT_TIMEOUT_MS), can_host: true }
    }
}

fn send_raw(stream: &Arc<Mutex<Option<TcpStream>>>, m: &Message) -> bool {
    match stream.lock().unwrap().as_mut() {
        Some(s) => s.write_all(m.to_line().as_bytes()).is_ok(),
        None => false,
    }
}

impl Guest {
    pub fn start(cfg: GuestConfig) -> (Guest, Receiver<GuestEvent>) {
        let (tx, rx) = channel();
        let stream: Arc<Mutex<Option<TcpStream>>> = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let g = Guest { stream: stream.clone(), stop: stop.clone() };
        thread::spawn(move || run(cfg, stream, stop, tx));
        (g, rx)
    }

    pub fn send(&self, m: &Message) -> bool {
        send_raw(&self.stream, m)
    }

    pub fn request_seat(&self, seat: Seat) -> bool {
        self.send(&make_seat_request(&seat_to_char(seat).to_string()))
    }

    pub fn leave(&self) {
        let _ = self.send(&make_disconnect("Guest left"));
        self.drop_connection();
    }

    pub fn drop_connection(&self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(s) = self.stream.lock().unwrap().take() {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
}

impl Drop for Guest {
    fn drop(&mut self) {
        self.drop_connection();
    }
}

fn run(cfg: GuestConfig, shared: Arc<Mutex<Option<TcpStream>>>, stop: Arc<AtomicBool>, tx: Sender<GuestEvent>) {
    let fail = |reason: String| {
        let _ = tx.send(GuestEvent::Failed { reason, code: String::new() });
    };
    let addrs: Vec<_> = match (cfg.host.as_str(), cfg.port).to_socket_addrs() {
        Ok(a) => a.collect(),
        Err(e) => return fail(format!("Cannot find {}: {e}", cfg.host)),
    };
    let mut stream = None;
    let mut last_err = String::from("no address");
    for a in addrs {
        match TcpStream::connect_timeout(&a, Duration::from_millis(CONNECTION_TIMEOUT_MS)) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    let Some(mut stream) = stream else { return fail(format!("Connection failed: {last_err}")) };
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let Ok(w) = stream.try_clone() else { return fail("socket".into()) };
    *shared.lock().unwrap() = Some(w);
    let seat = cfg.seat.map(|s| seat_to_char(s).to_string()).unwrap_or_default();
    let mut hello = make_connect_request(&cfg.name, &seat, "partner", &cfg.app_version, "");
    hello.payload["impl"] = serde_json::json!("rust");
    if !cfg.colour.is_empty() {
        hello.payload["colour"] = serde_json::json!(cfg.colour);
    }
    hello.payload["can_host"] = serde_json::json!(cfg.can_host);
    send_raw(&shared, &hello);
    let mut seated = false;
    let mut last_rx = Instant::now();
    let mut last_hb = Instant::now();
    let mut buf: Vec<u8> = vec![];
    let mut chunk = [0u8; 8192];
    loop {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        if seated && last_hb.elapsed() >= cfg.heartbeat {
            last_hb = Instant::now();
            send_raw(&shared, &make_heartbeat());
        }
        if last_rx.elapsed() > cfg.timeout {
            let _ = tx.send(GuestEvent::Disconnected);
            return;
        }
        match stream.read(&mut chunk) {
            Ok(0) => {
                if !stop.load(Ordering::SeqCst) {
                    let _ = tx.send(GuestEvent::Disconnected);
                }
                return;
            }
            Ok(n) => {
                last_rx = Instant::now();
                buf.extend_from_slice(&chunk[..n]);
                while let Some(p) = buf.iter().position(|b| *b == b'\n') {
                    let line: Vec<u8> = buf.drain(..=p).collect();
                    if line.len() <= 1 {
                        continue;
                    }
                    let Ok(m) = Message::from_line(&String::from_utf8_lossy(&line)) else { continue };
                    match m.ty {
                        MessageType::ConnectAccept => {
                            let peer = stream.peer_addr().ok().map(|a| a.ip());
                            if let Err(reason) = iq_common::release::check(&cfg.app_version, Some(&m.str_of("app_version")), peer) {
                                let _ = tx.send(GuestEvent::Failed { reason, code: "version_mismatch".into() });
                                let _ = stream.shutdown(Shutdown::Both);
                                return;
                            }
                            seated = true;
                            last_hb = Instant::now();
                            let host_seat = m.str_of("server_seat").chars().next().and_then(seat_from_char).unwrap_or(NORTH);
                            let s = m.str_of("client_seat").chars().next().and_then(seat_from_char).unwrap_or(NORTH);
                            let p = m.str_of("client_partner_seat").chars().next().and_then(seat_from_char).unwrap_or(seat_partner(s));
                            let _ = tx.send(GuestEvent::Connected { server_name: m.str_of("server_name"), seat: s, partner: p, host_seat, colour: m.str_of("colour") });
                        }
                        MessageType::AuthChallenge => match iq_sgwplay::joinauth::answer("bridge", &cfg.password, &m.str_of("challenge")) {
                            Ok(a) => {
                                let mut again = hello.clone();
                                again.payload["auth"] = serde_json::json!(a);
                                send_raw(&shared, &again);
                            }
                            Err(reason) => {
                                let _ = tx.send(GuestEvent::Failed { reason, code: "wrong_password".into() });
                                let _ = stream.shutdown(Shutdown::Both);
                                return;
                            }
                        },
                        MessageType::ConnectReject => {
                            let code = m.str_of("code");
                            let free: Vec<char> = m.payload.get("free_seats").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().and_then(|s| s.chars().next())).collect()).unwrap_or_default();
                            let reason = m.str_of("reason");
                            if code == "seat_taken" {
                                let _ = tx.send(GuestEvent::SeatTaken { reason, free });
                            } else {
                                let _ = tx.send(GuestEvent::Failed { reason, code });
                                let _ = stream.shutdown(Shutdown::Both);
                                return;
                            }
                        }
                        MessageType::Disconnect => {
                            let _ = tx.send(if m.str_of("code") == HOST_LEFT { GuestEvent::HostLeft } else { GuestEvent::Disconnected });
                            return;
                        }
                        MessageType::Heartbeat => {
                            send_raw(&shared, &make_heartbeat_ack());
                        }
                        MessageType::HeartbeatAck => {}
                        MessageType::SeatList => {
                            let seats: Vec<(char, Option<String>)> = m.payload.get("seats").and_then(|v| v.as_object()).map(|o| o.iter().filter_map(|(k, v)| k.chars().next().map(|c| (c, v.as_str().map(String::from)))).collect()).unwrap_or_default();
                            let _ = tx.send(GuestEvent::SeatList { seats, host_seat: m.str_of("host_seat"), colours: m.payload.get("colours").and_then(|v| v.as_object()).map(|o| o.iter().filter_map(|(k, v)| Some((k.chars().next()?, v.as_str()?.to_string()))).collect()).unwrap_or_default() });
                        }
                        MessageType::GameStart => {
                            let _ = tx.send(GuestEvent::GameStart);
                        }
                        _ => {
                            let _ = tx.send(GuestEvent::Message(m));
                        }
                    }
                }
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => {
                if !stop.load(Ordering::SeqCst) {
                    let _ = tx.send(GuestEvent::Disconnected);
                }
                return;
            }
        }
    }
}
