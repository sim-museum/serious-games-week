// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

pub const MAGIC: &str = "SGWBOBROOM1 ";
pub const GAME: &str = "bobroom";
const GONE: Duration = Duration::from_secs(4);
const EVERY: Duration = Duration::from_millis(400);

#[derive(Clone, Debug, PartialEq)]
pub struct SeatDef {
    pub label: String,
    pub side: u8,
}

fn side_word(side: u8) -> &'static str {
    if side == 1 { "Luftwaffe" } else { "RAF" }
}

pub fn seat_defs(game: bob::MpGame, host_side: u8) -> Option<Vec<SeatDef>> {
    let bob::MpGame::Quick(q) = game else { return None };
    let (raf, lw) = bob::MP_QUICK.iter().find(|m| m.0 == q).map(|m| (m.1 as usize, m.2 as usize)).unwrap_or((2, 2));
    let side = |s: u8, n: usize| (1..=n).map(move |k| SeatDef { label: format!("{} {k}", side_word(s)), side: s });
    let cap = bob::MP_MAX_PLAYERS;
    Some(match bob::mp_side_rule(q) {
        bob::MpSideRule::Any => side(0, raf.min(cap)).chain(side(1, lw.min(cap))).collect(),
        bob::MpSideRule::Opposite => side(0, 1).chain(side(1, 1)).collect(),
        bob::MpSideRule::Same => side(host_side.min(1), if host_side == 1 { lw } else { raf }.min(cap)).collect(),
    })
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Holder {
    pub id: u32,
    pub name: String,
    pub colour: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Claim {
    pub holder: Holder,
    pub want: Option<usize>,
    pub side: u8,
}

pub fn arbitrate(defs: &[SeatDef], host: &[(Holder, u8)], joiners: &[Claim], held: &HashMap<u32, usize>) -> (Vec<Option<Holder>>, HashMap<u32, (Option<usize>, bool)>) {
    let mut seats: Vec<Option<Holder>> = vec![None; defs.len()];
    let first_free = |seats: &Vec<Option<Holder>>, side: Option<u8>| (0..defs.len()).find(|i| seats[*i].is_none() && side.is_none_or(|s| defs[*i].side == s));
    for (h, side) in host {
        if let Some(i) = first_free(&seats, Some(*side)) {
            seats[i] = Some(h.clone());
        }
    }
    let mut out = HashMap::new();
    let mut moving = vec![];
    for c in joiners {
        match held.get(&c.holder.id).copied().filter(|i| *i < defs.len() && seats[*i].is_none()) {
            Some(i) if c.want.is_none_or(|w| w == i) => {
                seats[i] = Some(c.holder.clone());
                out.insert(c.holder.id, (Some(i), false));
            }
            h => moving.push((c, h)),
        }
    }
    for (c, h) in moving {
        let want = c.want.filter(|w| *w < defs.len());
        let seat = match want {
            Some(w) if seats[w].is_none() => Some(w),
            _ => h.filter(|i| seats[*i].is_none()).or_else(|| first_free(&seats, Some(c.side))).or_else(|| first_free(&seats, None)),
        };
        if let Some(i) = seat {
            seats[i] = Some(c.holder.clone());
        }
        out.insert(c.holder.id, (seat, want.is_some() && seat != want));
    }
    (seats, out)
}

fn send(sock: &UdpSocket, to: SocketAddr, v: &Value) {
    let _ = sock.send_to(format!("{MAGIC}{v}").as_bytes(), to);
}

fn read(buf: &[u8]) -> Option<Value> {
    let s = std::str::from_utf8(buf).ok()?.strip_prefix(MAGIC)?;
    serde_json::from_str(s).ok()
}

struct Joiner {
    addr: SocketAddr,
    claim: Claim,
    last: Instant,
    authed: bool,
    asked: Option<Instant>,
}

pub struct RoomHost {
    sock: UdpSocket,
    gate: iq_sgwplay::joinauth::Gate,
    joiners: Vec<Joiner>,
    held: HashMap<u32, usize>,
    pub defs: Vec<SeatDef>,
    pub host: Vec<(Holder, u8)>,
    pub host_name: String,
    pub state: String,
    pub refused: Vec<String>,
    pub seats: Vec<Option<Holder>>,
}

impl RoomHost {
    pub fn open(port: u16, password: &str, defs: Vec<SeatDef>, host: Vec<(Holder, u8)>) -> std::io::Result<RoomHost> {
        let sock = UdpSocket::bind(("0.0.0.0", port))?;
        sock.set_nonblocking(true)?;
        let host_name = host.first().map(|h| h.0.name.clone()).unwrap_or_default();
        let mut r = RoomHost { sock, gate: iq_sgwplay::joinauth::Gate::new(GAME, password), joiners: vec![], held: HashMap::new(), defs, host, host_name, state: "wait".into(), refused: vec![], seats: vec![] };
        r.settle(&[]);
        Ok(r)
    }

    pub fn joiner_names(&self) -> Vec<String> {
        self.joiners.iter().filter(|j| j.authed).map(|j| j.claim.holder.name.replace(',', " ")).collect()
    }

    pub fn port(&self) -> u16 {
        self.sock.local_addr().map_or(0, |a| a.port())
    }

    fn settle(&mut self, heard: &[u32]) {
        let claims: Vec<Claim> = self.joiners.iter().filter(|j| j.authed).map(|j| j.claim.clone()).collect();
        let (seats, got) = arbitrate(&self.defs, &self.host, &claims, &self.held);
        self.held = got.iter().filter_map(|(id, (s, _))| s.map(|s| (*id, s))).collect();
        let changed = seats != self.seats;
        self.seats = seats;
        for j in self.joiners.iter().filter(|j| j.authed && (changed || heard.contains(&j.claim.holder.id))) {
            let (you, t) = got.get(&j.claim.holder.id).copied().unwrap_or((None, false));
            self.answer(j.addr, you, t);
        }
    }

    fn room_value(&self, you: Option<usize>, told: bool) -> Value {
        let seats: Vec<Value> = self
            .defs
            .iter()
            .zip(&self.seats)
            .map(|(d, h)| json!({"label": d.label, "side": d.side, "who": h.as_ref().map(|h| h.name.clone()).unwrap_or_default(), "colour": h.as_ref().map(|h| h.colour.clone()).unwrap_or_default(), "id": h.as_ref().map_or(-1i64, |h| h.id as i64)}))
            .collect();
        json!({"t": "room", "state": self.state, "host": self.host_name, "seats": seats, "you": you.map_or(-1i64, |y| y as i64), "told": told})
    }

    fn answer(&self, to: SocketAddr, you: Option<usize>, told: bool) {
        send(&self.sock, to, &self.room_value(you, told));
    }

    pub fn tick(&mut self) -> bool {
        let before = self.seats.clone();
        let mut heard = vec![];
        let mut buf = [0u8; 4096];
        let now = Instant::now();
        while let Ok((n, from)) = self.sock.recv_from(&mut buf) {
            let Some(m) = read(&buf[..n]) else { continue };
            if m["t"] != "hello" {
                continue;
            }
            let id = m["id"].as_u64().unwrap_or(0) as u32;
            if id == 0 {
                continue;
            }
            let name: String = m["name"].as_str().unwrap_or("Pilot").chars().take(24).collect();
            if m["leave"].as_bool() == Some(true) {
                self.joiners.retain(|j| j.claim.holder.id != id);
                self.held.remove(&id);
                continue;
            }
            let claim = Claim { holder: Holder { id, name: name.clone(), colour: m["colour"].as_str().unwrap_or("").chars().take(16).collect() }, want: m["want"].as_i64().filter(|w| *w >= 0).map(|w| w as usize), side: m["side"].as_u64().unwrap_or(0).min(1) as u8 };
            let i = match self.joiners.iter().position(|j| j.claim.holder.id == id) {
                Some(i) => i,
                None => {
                    self.joiners.push(Joiner { addr: from, claim: claim.clone(), last: now, authed: !self.gate.locked(), asked: None });
                    self.joiners.len() - 1
                }
            };
            let peer = from.ip().to_string();
            let (authed, asked) = {
                let j = &mut self.joiners[i];
                j.addr = from;
                j.last = now;
                j.claim = claim;
                (j.authed, j.asked)
            };
            if !authed {
                match m["auth"].as_str() {
                    Some(a) if asked.is_some() => match self.gate.check(id, &peer, a) {
                        Ok(()) => self.joiners[i].authed = true,
                        Err(w) => {
                            send(&self.sock, from, &json!({"t": "refused", "why": w}));
                            let line = format!("{name} could not join: {}", if w == iq_sgwplay::joinauth::WRONG { "wrong password." } else { "no password, or too many wrong ones." });
                            if !self.refused.contains(&line) {
                                self.refused.push(line);
                            }
                            self.joiners.remove(i);
                            continue;
                        }
                    },
                    _ if asked.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) => continue,
                    _ => {
                        match self.gate.hello(id, &peer) {
                            Ok(ch) => {
                                self.joiners[i].asked = Some(now);
                                send(&self.sock, from, &json!({"t": "auth", "challenge": ch}));
                            }
                            Err(w) => {
                                send(&self.sock, from, &json!({"t": "refused", "why": w}));
                                self.joiners.remove(i);
                            }
                        }
                        continue;
                    }
                }
            }
            heard.push(id);
        }
        self.joiners.retain(|j| j.last.elapsed() < GONE);
        self.settle(&heard);
        before != self.seats
    }

    pub fn tell(&mut self, state: &str) {
        self.state = state.into();
        for _ in 0..3 {
            for j in self.joiners.iter().filter(|j| j.authed) {
                let you = self.held.get(&j.claim.holder.id).copied();
                self.answer(j.addr, you, false);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Heard {
    pub state: String,
    pub host: String,
    pub seats: Vec<(String, u8, String, String, i64)>,
    pub you: Option<usize>,
    pub told: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Got {
    Room(Heard),
    Refused(String),
}

pub struct RoomGuest {
    sock: UdpSocket,
    to: SocketAddr,
    pub id: u32,
    pub name: String,
    pub colour: String,
    pub want: Option<usize>,
    pub side: u8,
    password: String,
    auth: Option<String>,
    last: Option<Instant>,
}

impl RoomGuest {
    pub fn open(host: &str, port: u16, name: &str, colour: &str, side: u8, password: &str) -> std::io::Result<RoomGuest> {
        use std::net::ToSocketAddrs;
        let to = (host, port).to_socket_addrs()?.find(|a| a.is_ipv4()).ok_or_else(|| std::io::Error::other("no address"))?;
        let sock = UdpSocket::bind(("0.0.0.0", 0))?;
        sock.set_nonblocking(true)?;
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos());
        let id = (t ^ std::process::id().rotate_left(13)) | 1;
        Ok(RoomGuest { sock, to, id, name: name.into(), colour: colour.into(), want: None, side, password: password.into(), auth: None, last: None })
    }

    fn hello(&self, leave: bool) {
        let mut v = json!({"t": "hello", "id": self.id, "name": self.name, "colour": self.colour, "want": self.want.map_or(-1i64, |w| w as i64), "side": self.side, "leave": leave});
        if let Some(a) = &self.auth {
            v["auth"] = json!(a);
        }
        send(&self.sock, self.to, &v);
    }

    pub fn tick(&mut self) -> Option<Got> {
        if self.last.is_none_or(|t| t.elapsed() >= EVERY) {
            self.hello(false);
            self.last = Some(Instant::now());
        }
        let mut buf = [0u8; 8192];
        let mut got = None;
        while let Ok((n, _)) = self.sock.recv_from(&mut buf) {
            let Some(m) = read(&buf[..n]) else { continue };
            match m["t"].as_str() {
                Some("auth") => match iq_sgwplay::joinauth::answer(GAME, &self.password, m["challenge"].as_str().unwrap_or("")) {
                    Ok(a) if a.is_empty() => got = Some(Got::Refused(iq_sgwplay::joinauth::NEEDS.into())),
                    Ok(a) => {
                        self.auth = Some(a);
                        self.hello(false);
                    }
                    Err(e) => got = Some(Got::Refused(e)),
                },
                Some("refused") => got = Some(Got::Refused(m["why"].as_str().unwrap_or("").to_string())),
                Some("room") => {
                    let seats = m["seats"].as_array().map(|a| a.iter().take(64).map(|s| (s["label"].as_str().unwrap_or("").to_string(), s["side"].as_u64().unwrap_or(0).min(1) as u8, s["who"].as_str().unwrap_or("").chars().take(24).collect(), s["colour"].as_str().unwrap_or("").to_string(), s["id"].as_i64().unwrap_or(-1))).collect()).unwrap_or_default();
                    got = Some(Got::Room(Heard { state: m["state"].as_str().unwrap_or("wait").to_string(), host: m["host"].as_str().unwrap_or("").chars().take(24).collect(), seats, you: m["you"].as_i64().filter(|y| *y >= 0).map(|y| y as usize), told: m["told"].as_bool().unwrap_or(false) }));
                }
                _ => {}
            }
        }
        got
    }

    pub fn now(&mut self) {
        self.last = None;
    }

    pub fn leave(&self) {
        for _ in 0..3 {
            self.hello(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(id: u32, n: &str) -> Holder {
        Holder { id, name: n.into(), colour: String::new() }
    }

    fn c(id: u32, n: &str, want: Option<usize>, side: u8) -> Claim {
        Claim { holder: h(id, n), want, side }
    }

    #[test]
    fn the_seats_follow_the_missions_side_rule() {
        let any = seat_defs(bob::MpGame::Quick(28), 0).unwrap();
        assert_eq!(any.iter().filter(|d| d.side == 0).count(), 8, "SUNMP-1221: RAF 12 aircraft, eight seats (the game takes eight pilots)");
        assert_eq!(any.iter().filter(|d| d.side == 1).count(), 3);
        assert_eq!(any[0].label, "RAF 1");
        let one = seat_defs(bob::MpGame::Quick(12), 1).unwrap();
        assert_eq!(one.iter().map(|d| d.label.as_str()).collect::<Vec<_>>(), ["RAF 1", "Luftwaffe 1"], "One on One: one a side");
        let train = seat_defs(bob::MpGame::Quick(0), 1).unwrap();
        assert!(train.len() == 4 && train.iter().all(|d| d.side == 1), "the training flights: four on the host's side (no aircraft of the other side to fly)");
        let fights = seat_defs(bob::MpGame::Quick(13), 1).unwrap();
        assert!(fights.iter().any(|d| d.side == 0) && fights.iter().any(|d| d.side == 1), "PO 12-15: a dogfight: either side");
        let many = seat_defs(bob::MpGame::Quick(bob::MP_QUICK_DEFAULT), 0).unwrap();
        assert!([0u8, 1].iter().all(|s| many.iter().filter(|d| d.side == *s).count() >= bob::MP_MAX_PLAYERS), "{many:?}");
        assert!(seat_defs(bob::MpGame::Campaign(0), 0).is_none(), "the campaign has no seat list before the start");
    }

    #[test]
    fn the_first_to_hold_a_seat_keeps_it_and_the_second_is_told() {
        let defs = seat_defs(bob::MpGame::Quick(12), 0).unwrap();
        let host = [(h(0, "Ann"), 0u8)];
        let (seats, got) = arbitrate(&defs, &host, &[c(5, "Bo", None, 0), c(9, "Cy", None, 0)], &HashMap::new());
        assert_eq!(seats.iter().map(|s| s.as_ref().map(|h| h.name.as_str())).collect::<Vec<_>>(), [Some("Ann"), Some("Bo")]);
        assert_eq!((got[&5], got[&9]), ((Some(1), false), (None, false)));
        let defs = seat_defs(bob::MpGame::Quick(28), 0).unwrap();
        let held: HashMap<u32, usize> = [(5, 1)].into();
        let (seats, got) = arbitrate(&defs, &host, &[c(9, "Cy", Some(1), 0), c(5, "Bo", Some(1), 0)], &held);
        assert_eq!(seats[1].as_ref().unwrap().name, "Bo");
        assert_eq!(got[&9], (Some(2), true), "told it is taken");
        let lw = defs.iter().position(|d| d.side == 1).unwrap();
        let held: HashMap<u32, usize> = [(5, 1), (9, 2)].into();
        let (_, got) = arbitrate(&defs, &host, &[c(5, "Bo", Some(1), 0), c(9, "Cy", Some(lw), 0)], &held);
        assert_eq!(got[&9], (Some(lw), false));
    }

    #[test]
    fn a_joiner_takes_a_seat_over_the_network_and_a_wrong_password_is_refused() {
        let defs = seat_defs(bob::MpGame::Quick(28), 0).unwrap();
        let mut host = RoomHost::open(0, "fish", defs.clone(), vec![(h(0, "Ann"), 0)]).unwrap();
        let port = host.port();
        let pump = |host: &mut RoomHost, g: &mut RoomGuest, until: &dyn Fn(&Got) -> bool| -> Option<Got> {
            let t = Instant::now();
            while t.elapsed() < Duration::from_secs(5) {
                host.tick();
                if let Some(x) = g.tick().filter(|x| until(x)) {
                    return Some(x);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            None
        };
        let mut bad = RoomGuest::open("127.0.0.1", port, "Eve", "sky", 0, "shark").unwrap();
        assert_eq!(pump(&mut host, &mut bad, &|g| matches!(g, Got::Refused(_))), Some(Got::Refused(iq_sgwplay::joinauth::WRONG.into())));
        assert!(host.refused.iter().any(|r| r.starts_with("Eve could not join")));
        std::thread::sleep(Duration::from_millis(1100));
        let mut g = RoomGuest::open("127.0.0.1", port, "Bo", "green", 1, "fish").unwrap();
        let Some(Got::Room(r)) = pump(&mut host, &mut g, &|g| matches!(g, Got::Room(h) if h.you.is_some())) else { panic!("in the room") };
        let lw = defs.iter().position(|d| d.side == 1).unwrap();
        assert_eq!((r.you, r.host.as_str(), r.seats[0].2.as_str()), (Some(lw), "Ann", "Ann"), "Bo's side: the first Luftwaffe seat");
        g.want = Some(3);
        g.now();
        let Some(Got::Room(r)) = pump(&mut host, &mut g, &|g| matches!(g, Got::Room(h) if h.you == Some(3))) else { panic!("RAF 4") };
        assert_eq!(r.seats[3].2, "Bo");
        host.tell("go");
        assert!(pump(&mut host, &mut g, &|g| matches!(g, Got::Room(h) if h.state == "go")).is_some());
    }
}
