// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::codec::*;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

pub const ROOMQMAGIC: u32 = 0x4A4D_5252;
pub const ROOM_EVERY_S: f64 = 0.4;
pub const GO_HOLD_S: f64 = 2.0;
pub const ROOM_MAX: usize = 800;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Driver {
    pub name: String,
    pub colour: String,
    pub car: String,
    pub slot: u8,
    pub ctl: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hello {
    pub id: u32,
    pub drivers: Vec<Driver>,
    pub ready: bool,
    pub leaving: bool,
    pub release: String,
    pub task: String,
    pub aids: Option<String>,
    pub watch: bool,
}

fn clean(s: &str) -> String {
    s.chars().map(|c| if c == '\t' || c == '\n' || c == '\r' { ' ' } else { c }).take(40).collect::<String>().trim().to_string()
}

impl Hello {
    pub fn to_text(&self) -> String {
        let mut t = format!("id {}\nready {}\nleave {}\n", self.id, self.ready as u8, self.leaving as u8);
        if !self.release.is_empty() {
            t += &format!("release {}\n", clean(&self.release));
        }
        if !self.task.is_empty() {
            t += &format!("task {}\n", clean(&self.task));
        }
        if let Some(a) = &self.aids {
            t += &format!("aids {}\n", iq_common::aids::encode(&iq_common::aids::decode(a)));
        }
        if self.watch {
            t += "watch 1\n";
        }
        for d in &self.drivers {
            t += &format!("d\t{}\t{}\t{}\t{}\t{}\n", clean(&d.name), clean(&d.colour), clean(&d.car), d.slot, clean(&d.ctl));
        }
        t
    }

    pub fn from_text(text: &str) -> Hello {
        let mut h = Hello::default();
        for l in text.lines() {
            if let Some(v) = l.strip_prefix("id ") { h.id = v.trim().parse().unwrap_or(0); }
            else if let Some(v) = l.strip_prefix("ready ") { h.ready = v.trim() == "1"; }
            else if let Some(v) = l.strip_prefix("leave ") { h.leaving = v.trim() == "1"; }
            else if let Some(v) = l.strip_prefix("release ") { h.release = clean(v); }
            else if let Some(v) = l.strip_prefix("task ") { h.task = clean(v); }
            else if let Some(v) = l.strip_prefix("watch ") { h.watch = v.trim() == "1"; }
            else if l == "aids" || l.starts_with("aids ") { h.aids = Some(iq_common::aids::encode(&iq_common::aids::decode(l.get(5..).unwrap_or("")))); }
            else if let Some(v) = l.strip_prefix("d\t") {
                let f: Vec<&str> = v.split('\t').collect();
                let slot = f.get(3).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
                h.drivers.push(Driver { name: clean(f.first().unwrap_or(&"")), colour: clean(f.get(1).unwrap_or(&"")), car: clean(f.get(2).unwrap_or(&"")), slot, ctl: clean(f.get(4).unwrap_or(&"")) });
            }
        }
        h
    }
}

pub fn encode_room_request(build_tag: u32, pw_tag: u32, hello: &Hello) -> Vec<u8> {
    let text = hello.to_text();
    let mut n = text.len().min(ROOM_MAX);
    while !text.is_char_boundary(n) { n -= 1; }
    let mut b = Vec::with_capacity(14 + n);
    b.extend_from_slice(&ROOMQMAGIC.to_le_bytes());
    b.extend_from_slice(&build_tag.to_le_bytes());
    b.extend_from_slice(&pw_tag.to_le_bytes());
    b.extend_from_slice(&(n as u16).to_le_bytes());
    b.extend_from_slice(&text.as_bytes()[..n]);
    b
}

pub fn decode_room_request(buf: &[u8]) -> Option<(u32, u32, Hello)> {
    if buf.len() < 14 || u32le(buf, 0) != ROOMQMAGIC { return None; }
    let n = u16::from_le_bytes([buf[12], buf[13]]) as usize;
    if buf.len() != 14 + n { return None; }
    Some((u32le(buf, 4), u32le(buf, 8), Hello::from_text(&String::from_utf8_lossy(&buf[14..]))))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatState {
    Host,
    HostHere,
    Ready,
    Waiting,
}

impl SeatState {
    fn word(self) -> &'static str {
        match self { SeatState::Host => "host", SeatState::HostHere => "here", SeatState::Ready => "ready", SeatState::Waiting => "waiting" }
    }
    fn from_word(w: &str) -> SeatState {
        match w { "host" => SeatState::Host, "here" => SeatState::HostHere, "ready" => SeatState::Ready, _ => SeatState::Waiting }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    pub id: u32,
    pub name: String,
    pub colour: String,
    pub car: String,
    pub state: SeatState,
    pub slot: u8,
    pub ctl: String,
}

pub fn seats(host: &[Driver], joiners: &[(u32, Vec<Driver>, bool)], palette: &[String], slots: usize, cars: &[String]) -> Vec<Seat> {
    let mut out: Vec<Seat> = Vec::new();
    let taken = |out: &Vec<Seat>, c: &str| !c.is_empty() && out.iter().any(|s| s.colour.eq_ignore_ascii_case(c));
    let car_taken = |out: &Vec<Seat>, c: &str| out.iter().any(|s| !c.is_empty() && s.car.eq_ignore_ascii_case(c));
    let slot_taken = |out: &Vec<Seat>, k: u8| out.iter().any(|s| s.slot == k);
    for (k, d) in host.iter().enumerate() {
        out.push(Seat { id: 0, name: d.name.clone(), colour: d.colour.clone(), car: d.car.clone(), state: if k == 0 { SeatState::Host } else { SeatState::HostHere }, slot: k as u8 + 1, ctl: d.ctl.clone() });
    }
    for (id, drivers, ready) in joiners {
        for d in drivers {
            let colour = if !d.colour.is_empty() && !taken(&out, &d.colour) { d.colour.clone() } else {
                let held: Vec<String> = out.iter().map(|s| s.colour.to_lowercase()).collect();
                crate::codec::nearest_free_colour(&d.colour.to_lowercase(), &held, palette).unwrap_or_else(|| d.colour.clone())
            };
            let known = cars.is_empty() || cars.iter().any(|c| c.eq_ignore_ascii_case(&d.car));
            let car = if !d.car.is_empty() && known && !car_taken(&out, &d.car) {
                d.car.clone()
            } else {
                let from = out.first().and_then(|h| cars.iter().position(|c| c.eq_ignore_ascii_case(&h.car))).map_or(0, |i| i + 1);
                (0..cars.len()).map(|k| &cars[(from + k) % cars.len()]).find(|c| !car_taken(&out, c)).cloned().unwrap_or_default()
            };
            let fits = |k: u8| k >= 1 && (slots == 0 || k as usize <= slots);
            let slot = if fits(d.slot) && !slot_taken(&out, d.slot) { d.slot } else { (1..=u8::MAX).find(|k| !slot_taken(&out, *k)).unwrap_or(0) };
            out.push(Seat { id: *id, name: d.name.clone(), colour, car, state: if *ready { SeatState::Ready } else { SeatState::Waiting }, slot, ctl: d.ctl.clone() });
        }
    }
    out
}

pub fn parse_room_slots(text: &str) -> usize {
    text.lines().find_map(|l| l.strip_prefix("--room-slots ")).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

pub fn room_text(state: &str, seats: &[Seat], slots: usize) -> String {
    let mut t = format!("--room {state}\n");
    if slots > 0 {
        t += &format!("--room-slots {slots}\n");
    }
    for s in seats {
        t += &format!("--room-seat {}\t{}\t{}\t{}\t{}\t{}\t{}\n", s.id, clean(&s.name), clean(&s.colour), clean(&s.car), s.state.word(), s.slot, clean(&s.ctl));
    }
    t
}

pub fn room_aids_text(off: bool, of: &[(u32, Option<String>)]) -> String {
    let mut t = format!("--room-aids {}\n", if off { "off" } else { "allowed" });
    for (id, a) in of {
        t += &format!("--room-aids-of {id}\t{}\n", a.as_deref().unwrap_or("?"));
    }
    t
}

pub fn parse_room_aids(text: &str) -> (Option<bool>, std::collections::BTreeMap<u32, Option<String>>) {
    let mut off = None;
    let mut m = std::collections::BTreeMap::new();
    for l in text.lines() {
        if let Some(v) = l.strip_prefix("--room-aids ") { off = Some(v.trim() == "off"); }
        else if let Some(v) = l.strip_prefix("--room-aids-of ") {
            let (id, a) = v.split_once('\t').unwrap_or((v, "?"));
            if let Ok(id) = id.trim().parse::<u32>() {
                m.insert(id, if a.trim() == "?" { None } else { Some(iq_common::aids::encode(&iq_common::aids::decode(a))) });
            }
        }
    }
    (off, m)
}

pub fn room_watchers_text(names: &[String]) -> String {
    names.iter().map(|n| format!("--room-watcher {}\n", clean(n))).collect()
}

pub fn parse_room_watchers(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| l.strip_prefix("--room-watcher ")).map(|n| n.trim().to_string()).collect()
}

pub fn parse_room(text: &str) -> Option<(String, Vec<Seat>)> {
    let mut state = None;
    let mut out = Vec::new();
    for l in text.lines() {
        if let Some(v) = l.strip_prefix("--room ") { state = Some(v.trim().to_string()); }
        else if let Some(v) = l.strip_prefix("--room-seat ") {
            let f: Vec<&str> = v.split('\t').collect();
            if f.len() >= 5 {
                let slot = f.get(5).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
                out.push(Seat { id: f[0].trim().parse().unwrap_or(0), name: f[1].to_string(), colour: f[2].to_string(), car: f[3].to_string(), state: SeatState::from_word(f[4].trim()), slot, ctl: f.get(6).map(|s| s.trim().to_string()).unwrap_or_default() });
            }
        }
    }
    state.map(|s| (s, out))
}

pub struct RoomProbe {
    sock: UdpSocket,
    pub to: SocketAddr,
    tags: (u32, u32),
    build: String,
    pub hello: Hello,
    last: Option<std::time::Instant>,
    heard: Option<std::time::Instant>,
    opened: std::time::Instant,
    pub sent: usize,
    pass: crate::auth::Pass,
}

impl RoomProbe {
    pub fn open(host: &str, port: u16, cfg: &crate::Config, hello: Hello) -> std::io::Result<RoomProbe> {
        let (ip, p) = crate::link::resolve(host, port)?;
        let sock = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0))?;
        sock.set_nonblocking(true)?;
        let mut hello = hello;
        if hello.release.is_empty() {
            hello.release = cfg.build.trim().to_string();
        }
        let pass = crate::auth::Pass::new(&cfg.password, cfg.token);
        Ok(RoomProbe { sock, to: SocketAddr::new(ip, p), tags: (buildtag(&cfg.build), pass.tag()), build: cfg.build.clone(), hello, last: None, heard: None, opened: std::time::Instant::now(), sent: 0, pass })
    }

    pub fn silent_s(&self) -> f64 { self.heard.unwrap_or(self.opened).elapsed().as_secs_f64() }

    pub fn tick(&mut self) -> Option<Result<String, String>> {
        if self.last.is_none_or(|t| t.elapsed().as_secs_f64() >= ROOM_EVERY_S) {
            if self.sock.send_to(&encode_room_request(self.tags.0, self.tags.1, &self.hello), self.to).is_ok() { self.sent += 1; }
            if self.silent_s() > 1.5 {
                let name = self.hello.drivers.first().map(|d| d.name.clone()).unwrap_or_default();
                let _ = self.sock.send_to(&encode_settings_request_who(self.tags.0, self.tags.1, "", &name), self.to);
            }
            self.last = Some(std::time::Instant::now());
        }
        let mut buf = [0u8; 2048];
        let mut got = None;
        while let Ok((n, _)) = self.sock.recv_from(&mut buf) {
            match self.pass.on_packet(&self.sock, self.to, &buf[..n]) {
                Some(Ok(true)) => { self.tags.1 = self.pass.tag(); self.last = None; self.heard = Some(std::time::Instant::now()); continue; }
                Some(Ok(false)) => { self.heard = Some(std::time::Instant::now()); continue; }
                Some(Err(e)) => { got = Some(Err(e)); continue; }
                None => {}
            }
            if let Some(t) = decode_settings(&buf[..n]) { self.heard = Some(std::time::Instant::now()); got = Some(Ok(t)); }
            else if let Some((r, hv)) = decode_refusal(&buf[..n]) { if r != REF_ID { got = Some(Err(refusal_text(r, &hv, &self.build))); } }
        }
        got
    }

    pub fn leave(&mut self) {
        self.hello.leaving = true;
        let b = encode_room_request(self.tags.0, self.tags.1, &self.hello);
        for _ in 0..3 { let _ = self.sock.send_to(&b, self.to); }
    }
}

