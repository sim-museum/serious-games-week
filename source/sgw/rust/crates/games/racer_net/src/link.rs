// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::jmath::trig;

use crate::codec::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Default)]
pub struct Compat {
    pub zero_id_refresh: bool,
    pub learn_port0: bool,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub build: String,
    pub password: String,
    pub token: u32,
    pub assign: bool,
    pub compat: Compat,
    pub ask_id: u8,
}

impl Config {
    pub fn from_env() -> Config {
        let g = |k: &str| std::env::var(k).unwrap_or_default();
        Config {
            build: iq_common::release::version(),
            password: g("JM_NET_PASSWORD"),
            token: std::env::var("JM_NET_TOKEN").ok().and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or_else(crate::auth::remembered_token),
            assign: std::env::var("JM_NET_ASSIGN").map(|v| v != "0").unwrap_or(true),
            compat: Compat { zero_id_refresh: g("R3_COMPAT") == "1", learn_port0: g("R3_COMPAT") == "1" },
            ask_id: g("JM_NET_ID").trim().parse::<u8>().ok().filter(|i| (2..AI_ID0).contains(i)).unwrap_or(0),
        }
    }
}

impl Config {
    pub fn host_token(&mut self) -> u32 {
        if iq_joinauth::clean(&self.password).is_empty() {
            self.token = 0;
        } else if self.token == 0 {
            self.token = crate::auth::new_token();
            crate::auth::remember_token(self.token);
        }
        self.token
    }
}

impl Default for Config {
    fn default() -> Config {
        Config { build: String::new(), password: String::new(), token: 0, assign: true, compat: Compat::default(), ask_id: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemotePose {
    pub tick: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub v: f64,
    pub steer: f64,
    pub car: u8,
}

pub fn predict(p: &RemotePose, dt: f64) -> RemotePose {
    if dt <= 0.0 {
        return *p;
    }
    RemotePose { x: p.x + p.v * trig::cos(p.yaw) * dt, z: p.z + p.v * trig::sin(p.yaw) * dt, ..*p }
}

type Peer = (IpAddr, u16);

pub struct NetLink {
    rsock: UdpSocket,
    ssock: UdpSocket,
    pub port: u16,
    pub peers: Vec<Peer>,
    pub remote: BTreeMap<u8, RemotePose>,
    pub rxtime: HashMap<u8, f64>,
    pub rx: usize,
    pub dropped: usize,
    pub skew: usize,
    pub pwbad: usize,
    pub pwtag: u32,
    desk: Arc<std::sync::Mutex<crate::auth::Desk>>,
    pub ishost: bool,
    pub open: bool,
    pub refused: String,
    reftime: HashMap<Peer, f64>,
    pub t0: f64,
    pub car: u8,
    pub carname: String,
    pub myid: u8,
    pub ask_id: u8,
    pub idof: HashMap<Peer, u8>,
    pub max_id: u8,
    pub full_refused: HashSet<Peer>,
    pub relayed: usize,
    pub log: Vec<String>,
    pub settings: String,
    pub settings_sent: usize,
    pub book: Option<crate::settings::CarBook>,
    pump: Option<Pump>,
    pub fake_now: Option<f64>,
    build: String,
    buildtag: u32,
    assign: bool,
    compat: Compat,
    pub me: (String, String),
    pub palette: Vec<String>,
    pub roster: BTreeMap<u8, (String, String)>,
    who_t: f64,
    roster_t: f64,
    roster_dirty: bool,
    pub state: HostState,
    pub heard_state: bool,
    state_t: f64,
    state_dirty: bool,
    pub acks: BTreeMap<u8, u32>,
    pub ready_gen: Option<u32>,
    ack_t: f64,
    pub my_aids: Option<String>,
    pub aid_rule_off: bool,
    pub aids: BTreeMap<u8, Option<String>>,
    pub heard_aids: bool,
    aids_t: f64,
    aids_dirty: bool,
    pub watching: bool,
    watch_t: f64,
    pub watchers: Vec<(Peer, String, f64)>,
    pub watchers_ok: bool,
}

type PumpOut = (Option<crate::settings::CarBook>, usize, std::collections::VecDeque<(Vec<u8>, SocketAddr)>);

struct Pump {
    stop: Arc<AtomicBool>,
    h: Option<std::thread::JoinHandle<PumpOut>>,
}

impl Drop for Pump {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(h) = self.h.take() { let _ = h.join(); }
    }
}

fn settings_reply(buf: &[u8], from: SocketAddr, settings: &str, book: &mut Option<crate::settings::CarBook>, build: &str, buildtag: u32, desk: &mut crate::auth::Desk, last: Option<u8>) -> Option<(Vec<u8>, bool)> {
    if settings.is_empty() { return None; }
    let (tag, pw, car) = decode_settings_request_car(buf)?;
    if let (Some(last), Some(b), true) = (last, book.as_ref(), car.is_some()) {
        if b.given.len() + 1 >= last as usize && !b.given.iter().any(|g| g.0 == from) { return Some((encode_refusal(REF_FULL, "race"), false)); }
    }
    let name = buildname(build);
    Some(if !build_ok(tag, buildtag, from.ip()) {
        (encode_refusal(REF_VERSION, &name), false)
    } else if !desk.tag_ok(pw) {
        (desk.challenge_packet(from), false)
    } else {
        match (car, book.as_mut()) {
            (Some(c), Some(b)) => (encode_settings(&format!("{settings}--your-car {}\n", b.assign(from, &c))), true),
            _ => (encode_settings(settings), true),
        }
    })
}

pub const HOST_SESSION: &str = "--host-session ";

pub fn host_racing(text: &str) -> Option<bool> {
    text.lines().find_map(|l| l.strip_prefix(HOST_SESSION)).map(|v| v.trim() == "race")
}

pub fn gather_joiners(port: u16, cfg: &Config, book: &mut crate::settings::CarBook, expected: usize, wait_s: f64) -> std::io::Result<usize> {
    let sock = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), port))?;
    sock.set_read_timeout(Some(std::time::Duration::from_millis(50)))?;
    let (bt, name) = (buildtag(&cfg.build), buildname(&cfg.build));
    let mut desk = crate::auth::Desk::new(&cfg.password, cfg.token);
    let t = std::time::Instant::now();
    let mut buf = [0u8; 2048];
    while book.given.len() < expected && t.elapsed().as_secs_f64() < wait_s {
        let Ok((n, from)) = sock.recv_from(&mut buf) else { continue };
        if desk.on_packet(&sock, &buf[..n], from, &name) { continue; }
        let Some((tag, pw, car)) = decode_settings_request_car(&buf[..n]) else { continue };
        if !build_ok(tag, bt, from.ip()) {
            let _ = sock.send_to(&encode_refusal(REF_VERSION, &name), from);
        } else if !desk.tag_ok(pw) {
            desk.challenge(&sock, from, &name);
        } else if let Some(c) = car {
            book.assign(from, &c);
        }
    }
    Ok(book.given.len())
}

pub(crate) fn resolve(host: &str, port: u16) -> std::io::Result<Peer> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok((ip, port));
    }
    let a = (host, port).to_socket_addrs()?.find(|a| a.is_ipv4()).ok_or_else(|| std::io::Error::new(ErrorKind::NotFound, "no address"))?;
    Ok((a.ip(), port))
}

impl NetLink {
    pub fn open(port: u16, peer: Option<(&str, u16)>, cfg: &Config) -> std::io::Result<NetLink> {
        let rsock = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), port))?;
        rsock.set_nonblocking(true)?;
        let ssock = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0))?;
        let mut peers = Vec::new();
        if let Some((h, p)) = peer {
            peers.push(resolve(h, p)?);
        }
        let desk = crate::auth::Desk::new(if peer.is_none() { cfg.password.as_str() } else { "" }, cfg.token);
        let mut n = NetLink { watching: false, watch_t: f64::NEG_INFINITY, watchers: Vec::new(), watchers_ok: true,
            rsock,
            ssock,
            port,
            peers,
            remote: BTreeMap::new(),
            rxtime: HashMap::new(),
            rx: 0,
            dropped: 0,
            skew: 0,
            pwbad: 0,
            pwtag: if peer.is_none() { desk.token } else { cfg.token },
            desk: Arc::new(std::sync::Mutex::new(desk)),
            ishost: peer.is_none(),
            open: true,
            refused: String::new(),
            reftime: HashMap::new(),
            t0: 0.0,
            car: 0xff,
            carname: String::new(),
            myid: 0,
            ask_id: if peer.is_some() { cfg.ask_id } else { 0 },
            idof: HashMap::new(),
            max_id: 0,
            full_refused: HashSet::new(),
            relayed: 0,
            log: Vec::new(),
            settings: String::new(),
            settings_sent: 0,
            book: None,
            pump: None,
            fake_now: None,
            build: cfg.build.clone(),
            buildtag: buildtag(&cfg.build),
            assign: cfg.assign,
            compat: cfg.compat,
            me: (String::new(), String::new()),
            palette: Vec::new(),
            roster: BTreeMap::new(),
            who_t: f64::NEG_INFINITY,
            roster_t: f64::NEG_INFINITY,
            roster_dirty: false,
            state: HostState::default(),
            heard_state: false,
            state_t: f64::NEG_INFINITY,
            state_dirty: false,
            acks: BTreeMap::new(),
            ready_gen: None,
            ack_t: f64::NEG_INFINITY,
            my_aids: None,
            aid_rule_off: false,
            aids: BTreeMap::new(),
            heard_aids: false,
            aids_t: f64::NEG_INFINITY,
            aids_dirty: false,
        };
        n.t0 = n.now();
        Ok(n)
    }

    pub fn now(&self) -> f64 {
        self.fake_now.unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0))
    }

    pub fn local_port(&self) -> u16 {
        self.rsock.local_addr().map(|a| a.port()).unwrap_or(0)
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    fn say(&mut self, s: String) {
        println!("{s}");
        self.log.push(s);
    }

    pub fn set_identity(&mut self, name: &str, colour: &str, palette: &[String]) {
        self.me = (name.trim().to_string(), colour.trim().to_string());
        self.palette = palette.to_vec();
        if self.ishost {
            let c = own_or_free_colour(&self.me.1, &[], &self.palette);
            self.roster.insert(1, (self.me.0.clone(), c));
            self.roster_dirty = true;
        }
    }

    pub fn person(&self, id: u8) -> Option<&(String, String)> { self.roster.get(&id) }

    fn heard_who(&mut self, host: IpAddr, text: &str) {
        let mut f = text.splitn(3, '\t');
        let (Some(lp), Some(want), Some(name)) = (f.next(), f.next(), f.next()) else { return };
        let Ok(lp) = lp.trim().parse::<u16>() else { return };
        let Some(&id) = self.idof.get(&(host, lp)).filter(|id| **id >= 2) else { return };
        let old = self.roster.get(&id).cloned();
        let colour = match &old {
            Some((_, c)) if !c.is_empty() => c.clone(),
            _ => { let taken: Vec<String> = self.roster.iter().filter(|e| *e.0 != id).map(|e| e.1 .1.clone()).collect(); own_or_free_colour(want, &taken, &self.palette) }
        };
        let now = (name.trim().to_string(), colour);
        if old.as_ref() != Some(&now) {
            self.say(format!("  netplay: car {id} is {} in {}{}", now.0, now.1, if now.1 != want.trim() { format!(" (it chose {want}, which another driver has)") } else { String::new() }));
            self.roster.insert(id, now);
            self.roster_dirty = true;
        }
    }

    pub fn set_my_aids(&mut self, ids: Option<String>) {
        if self.my_aids != ids { self.my_aids = ids; self.aids_dirty = true; }
    }

    pub fn set_aid_rule(&mut self, off: bool) {
        if self.ishost && self.aid_rule_off != off { self.aid_rule_off = off; self.aids_dirty = true; }
    }

    pub fn aid_table(&self) -> BTreeMap<u8, Option<String>> {
        if !self.ishost { return self.aids.clone(); }
        let mut t: BTreeMap<u8, Option<String>> = self.roster.keys().filter(|id| **id >= 2).map(|id| (*id, self.aids.get(id).cloned().flatten())).collect();
        for (id, v) in &self.aids { t.insert(*id, v.clone()); }
        t.insert(1, self.my_aids.clone());
        t
    }

    fn heard_aids_packet(&mut self, host: IpAddr, text: &str) {
        if self.ishost {
            let (lp, ids) = text.split_once('\t').unwrap_or((text, ""));
            let Ok(lp) = lp.trim().parse::<u16>() else { return };
            let Some(&id) = self.idof.get(&(host, lp)).filter(|id| **id >= 2) else { return };
            let ids = iq_common::aids::encode(&iq_common::aids::decode(ids));
            if self.aids.get(&id) != Some(&Some(ids.clone())) {
                self.say(format!("  netplay: car {id} aids: {}", if ids.is_empty() { "none" } else { &ids }));
                self.aids.insert(id, Some(ids));
                self.aids_dirty = true;
            }
        } else {
            if !self.peers.iter().any(|p| p.0 == host) { return; }
            let (off, t) = parse_aids_table(text);
            let t: BTreeMap<u8, Option<String>> = t.into_iter().map(|(id, v)| (id, v.map(|s| iq_common::aids::encode(&iq_common::aids::decode(&s))))).collect();
            if !self.heard_aids || off != self.aid_rule_off { self.say(format!("  netplay: the host's aids rule: {}", if off { "aids off for everyone" } else { "aids allowed" })); }
            self.heard_aids = true;
            self.aid_rule_off = off;
            self.aids = t;
        }
    }

    pub fn set_state(&mut self, s: HostState) {
        if self.ishost && s != self.state { self.state = s; self.state_dirty = true; }
    }

    pub fn send_state_now(&mut self, times: usize) {
        if !self.ishost { return; }
        let buf = encode_refusal(REF_STATE, &self.state.to_text());
        for _ in 0..times { for (h, p) in self.dests() { let _ = self.ssock.send_to(&buf, SocketAddr::new(h, p)); } }
        self.state_t = self.now();
        self.state_dirty = false;
    }

    pub fn set_ready_gen(&mut self, g: u32) {
        if self.ready_gen != Some(g) { self.ready_gen = Some(g); self.ack_t = f64::NEG_INFINITY; }
    }

    pub fn ready_for(&self, round: u32) -> Vec<u8> {
        let now = self.now();
        self.acks.iter().filter(|(id, g)| **g == round && self.rxtime.get(id).is_some_and(|t| !is_stale(now - t))).map(|e| *e.0).collect()
    }

    fn identity_tick(&mut self) {
        let now = self.now();
        if self.ishost { self.watchers.retain(|w| now - w.2 < 5.0); }
        if self.watching {
            if !self.ishost && self.refused.is_empty() && now - self.watch_t >= 1.0 {
                let buf = encode_refusal(REF_WATCH, &format!("{}\t{}\t{}\t{}", self.port, self.buildtag, self.pwtag, self.me.0));
                for &(h, p) in &self.peers { let _ = self.ssock.send_to(&buf, SocketAddr::new(h, p)); }
                self.watch_t = now;
            }
            return;
        }
        if (self.aids_dirty || now - self.aids_t >= 1.0) && !self.dests().is_empty() {
            let text = if self.my_aids.is_none() {
                None
            } else if self.ishost {
                Some(aids_table_text(self.aid_rule_off, &self.aid_table()))
            } else if self.refused.is_empty() {
                self.my_aids.as_ref().map(|ids| format!("{}\t{ids}", self.port))
            } else { None };
            if let Some(t) = text {
                let buf = encode_aids(&t);
                for (h, p) in self.dests() { let _ = self.ssock.send_to(&buf, SocketAddr::new(h, p)); }
            }
            self.aids_t = now;
            self.aids_dirty = false;
        }
        if self.ishost && !self.dests().is_empty() && (self.state_dirty || now - self.state_t >= 0.25) { self.send_state_now(1); }
        if !self.ishost && self.refused.is_empty() && now - self.ack_t >= 1.0 {
            if let Some(g) = self.ready_gen {
                let buf = encode_refusal(REF_ACK, &format!("{}\t{}", self.port, g));
                for &(h, p) in &self.peers { let _ = self.ssock.send_to(&buf, SocketAddr::new(h, p)); }
                self.ack_t = now;
            }
        }
        if self.ishost {
            if self.roster.is_empty() || self.dests().is_empty() || !(self.roster_dirty || now - self.roster_t >= 1.0) { return; }
            let buf = encode_refusal(REF_ROSTER, &roster_text(&self.roster));
            for (h, p) in self.dests() { let _ = self.ssock.send_to(&buf, SocketAddr::new(h, p)); }
            self.roster_t = now;
            self.roster_dirty = false;
        } else if self.refused.is_empty() && !(self.me.0.is_empty() && self.me.1.is_empty()) && now - self.who_t >= 1.0 {
            let buf = encode_refusal(REF_WHO, &format!("{}\t{}\t{}", self.port, self.me.1, self.me.0));
            for &(h, p) in &self.peers { let _ = self.ssock.send_to(&buf, SocketAddr::new(h, p)); }
            self.who_t = now;
        }
    }

    pub fn watch(host: &str, port: u16, cfg: &Config, name: &str) -> std::io::Result<NetLink> {
        let mut n = NetLink::open(0, Some((host, port)), cfg)?;
        n.port = n.local_port();
        n.watching = true;
        n.me = (name.trim().to_string(), String::new());
        Ok(n)
    }

    fn dests(&self) -> Vec<Peer> {
        let mut v = self.peers.clone();
        if self.ishost { v.extend(self.watchers.iter().map(|w| w.0)); }
        v
    }

    fn heard_watch(&mut self, host: IpAddr, text: &str) {
        let f: Vec<&str> = text.split('\t').collect();
        let (Some(Ok(lp)), Some(Ok(tag)), Some(Ok(pw))) = (f.first().map(|x| x.trim().parse::<u16>()), f.get(1).map(|x| x.trim().parse::<u32>()), f.get(2).map(|x| x.trim().parse::<u32>())) else { return };
        let name: String = f.get(3).map(|n| n.trim().chars().take(40).collect()).unwrap_or_default();
        if lp == 0 { return; }
        if !build_ok(tag, self.buildtag, host) { self.refuse(host, lp, REF_VERSION, None); return; }
        if !(pw == self.pwtag || self.pwtag == 0) { self.refuse(host, lp, if pw == 0 { REF_NEEDPW } else { REF_BADPW }, None); return; }
        let now = self.now();
        if let Some(w) = self.watchers.iter_mut().find(|w| w.0 == (host, lp)) { w.2 = now; w.1 = name; return; }
        if !self.watchers_ok { self.refuse(host, lp, REF_FULL, Some("nowatch")); return; }
        if self.watchers.len() >= MAX_WATCHERS { self.refuse(host, lp, REF_FULL, Some("watch")); return; }
        let who = if name.is_empty() { host.to_string() } else { name.clone() };
        self.say(format!("  netplay: {who} watches from {host}:{lp}"));
        self.watchers.push(((host, lp), name, now));
        self.state_dirty = true; self.roster_dirty = true; self.aids_dirty = true;
    }

    pub fn watcher_names(&self) -> Vec<String> { self.watchers.iter().map(|w| w.1.clone()).collect() }

    pub fn myid_or(&self, default: u8) -> u8 {
        if self.myid != 0 { self.myid } else if self.ask_id != 0 { self.ask_id } else { default }
    }

    pub fn send_pose(&mut self, id: u8, tick: u32, vals: [f64; 6], car: u8) -> usize {
        let buf = encode_pose(self.buildtag, self.pwtag, id, tick, self.port, vals, car);
        if !self.refused.is_empty() || self.watching {
            return 0;
        }
        let to = self.dests();
        for &(h, p) in &to {
            let _ = self.ssock.send_to(&buf, SocketAddr::new(h, p));
        }
        to.len()
    }

    pub fn refuse(&mut self, host: IpAddr, lport: u16, reason: u8, text: Option<&str>) -> bool {
        if !(self.ishost && lport > 0) {
            return false;
        }
        let k = (host, lport);
        let now = self.now();
        if now - self.reftime.get(&k).copied().unwrap_or(f64::NEG_INFINITY) < 1.0 {
            return false;
        }
        self.reftime.insert(k, now);
        let name = buildname(&self.build);
        let buf = encode_refusal(reason, text.unwrap_or(&name));
        self.ssock.send_to(&buf, SocketAddr::new(host, lport)).is_ok()
    }

    pub fn status_text(&self, now: f64) -> String {
        if self.ishost {
            return String::new();
        }
        if !self.refused.is_empty() {
            return self.refused.clone();
        }
        if self.rx == 0 && now - self.t0 > NOREPLY_S && !self.peers.is_empty() {
            let (h, p) = self.peers[0];
            return format!("No reply from the host at {h}:{p}. Check the address and port, and that the host's race has started.");
        }
        String::new()
    }

    pub fn poll(&mut self, maxpkts: usize) -> usize {
        let mut got = self.stop_pump();
        let mut buf = [0u8; 2048];
        while got < maxpkts {
            let (len, from) = match self.rsock.recv_from(&mut buf) {
                Ok(x) => x,
                Err(_) => break,
            };
            if is_settings_request(&buf[..len]) {
                self.answer_settings(&buf[..len], from);
                continue;
            }
            if self.ishost && self.desk.lock().unwrap().on_packet(&self.ssock, &buf[..len], from, &buildname(&self.build)) {
                continue;
            }
            if self.handle(&buf[..len], from.ip()) {
                got += 1;
            }
        }
        self.identity_tick();
        got
    }

    fn answer_settings(&mut self, buf: &[u8], from: SocketAddr) {
        if !self.ishost {
            return;
        }
        if self.race_full() && decode_settings_request_car(buf).is_some_and(|r| r.2.is_some()) {
            let _ = self.ssock.send_to(&encode_refusal(REF_FULL, "race"), from);
            return;
        }
        let desk = self.desk.clone();
        let last = self.last_id().filter(|_| !self.state.go && self.state.round == 0);
        let text = if self.settings.is_empty() { String::new() } else { format!("{}{HOST_SESSION}{}\n", self.settings, if self.state.race { "race" } else { "practice" }) };
        if let Some((out, sent)) = settings_reply(buf, from, &text, &mut self.book, &self.build, self.buildtag, &mut desk.lock().unwrap(), last) {
            if sent { self.settings_sent += 1; }
            let _ = self.ssock.send_to(&out, from);
        }
    }

    pub fn last_id(&self) -> Option<u8> {
        (self.max_id >= 2 && !self.compat.zero_id_refresh).then(|| self.max_id.min(AI_ID0 - 1))
    }

    pub fn race_full(&self) -> bool {
        let Some(last) = self.last_id() else { return false };
        let now = self.now();
        let held = self.idof.values().filter(|id| (2..=last).contains(*id) && self.rxtime.get(id).is_some_and(|t| !is_stale(now - t))).collect::<HashSet<_>>();
        held.len() >= (last - 1) as usize
    }

    pub fn start_pump(&mut self) -> bool {
        if !self.ishost || self.settings.is_empty() || self.pump.is_some() { return false; }
        let (Ok(rs), Ok(ss)) = (self.rsock.try_clone(), self.ssock.try_clone()) else { return false };
        let stop = Arc::new(AtomicBool::new(false));
        let (settings, mut book, build, bt, desk, halt, last) = (self.settings.clone(), self.book.take(), self.build.clone(), self.buildtag, self.desk.clone(), stop.clone(), self.last_id());
        let h = std::thread::Builder::new().name("racer-net-settings".into()).spawn(move || {
            let (mut sent, mut held) = (0usize, std::collections::VecDeque::new());
            let mut buf = [0u8; 2048];
            while !halt.load(Ordering::Acquire) {
                match rs.recv_from(&mut buf) {
                    Ok((n, from)) if is_settings_request(&buf[..n]) => {
                        if let Some((out, ok)) = settings_reply(&buf[..n], from, &settings, &mut book, &build, bt, &mut desk.lock().unwrap(), last) {
                            if ok { sent += 1; }
                            let _ = ss.send_to(&out, from);
                        }
                    }
                    Ok((n, from)) if desk.lock().unwrap().on_packet(&ss, &buf[..n], from, &buildname(&build)) => {}
                    Ok((n, from)) => { if held.len() >= 2048 { held.pop_front(); } held.push_back((buf[..n].to_vec(), from)); }
                    Err(_) => std::thread::sleep(std::time::Duration::from_millis(5)),
                }
            }
            (book, sent, held)
        });
        match h {
            Ok(h) => { self.pump = Some(Pump { stop, h: Some(h) }); true }
            Err(_) => false,
        }
    }

    pub fn pumping(&self) -> bool { self.pump.is_some() }

    fn stop_pump(&mut self) -> usize {
        let Some(mut p) = self.pump.take() else { return 0 };
        p.stop.store(true, Ordering::Release);
        let Some(Ok((book, sent, held))) = p.h.take().map(|h| h.join()) else { return 0 };
        self.book = book;
        self.settings_sent += sent;
        let mut got = 0;
        for (b, from) in held {
            if is_settings_request(&b) { self.answer_settings(&b, from); } else if self.handle(&b, from.ip()) { got += 1; }
        }
        got
    }

    fn handle(&mut self, buf: &[u8], host: IpAddr) -> bool {
        if let Some(t) = decode_aids(buf) {
            if self.my_aids.is_some() { self.heard_aids_packet(host, &t); }
            return false;
        }
        if buf.len() >= 6 && u32le(buf, 0) == REFMAGIC {
            if !self.ishost && buf[4] == REF_ID {
                let nv = buf[5] as usize;
                let txt = String::from_utf8_lossy(&buf[6..buf.len().min(6 + nv)]).into_owned();
                if let Ok(a) = txt.trim().parse::<i64>() {
                    if (2..AI_ID0 as i64).contains(&a) && a != self.myid as i64 {
                        self.myid = a as u8;
                        self.say(format!("  netplay: the host gives us car id {a} (stall_{})", a - 1));
                    }
                }
                return false;
            }
            if self.ishost && buf[4] == REF_WHO {
                if let Some((_, t)) = decode_refusal(buf) { self.heard_who(host, &t); }
                return false;
            }
            if self.ishost && buf[4] == REF_ACK {
                if let Some((_, t)) = decode_refusal(buf) {
                    let mut f = t.split('\t');
                    if let (Some(Ok(lp)), Some(Ok(g))) = (f.next().map(|x| x.trim().parse::<u16>()), f.next().map(|x| x.trim().parse::<u32>())) {
                        if let Some(&id) = self.idof.get(&(host, lp)) { self.acks.insert(id, g); }
                    }
                }
                return false;
            }
            if !self.ishost && buf[4] == REF_STATE {
                if let Some(s) = decode_refusal(buf).and_then(|(_, t)| HostState::parse(&t)) {
                    if !self.heard_state || s != self.state { self.say(format!("  netplay: the host's race: {}", s.to_text())); }
                    self.state = s; self.heard_state = true;
                }
                return false;
            }
            if !self.ishost && buf[4] == REF_ROSTER {
                if let Some((_, t)) = decode_refusal(buf) {
                    let r = parse_roster(&t);
                    if !r.is_empty() && r != self.roster {
                        let who: Vec<String> = r.iter().map(|(id, (n, c))| format!("{id} {n} ({c})")).collect();
                        self.say(format!("  netplay: the host's drivers: {}", who.join(", ")));
                        self.roster = r;
                    }
                }
                return false;
            }
            if self.ishost && buf[4] == REF_WATCH {
                if let Some((_, t)) = decode_refusal(buf) { self.heard_watch(host, &t); }
                return false;
            }
            if self.ishost {
                return false;
            }
            if !self.ishost && self.refused.is_empty() {
                let (reason, hv) = decode_refusal(buf).unwrap();
                self.refused = refusal_text(reason, &hv, &self.build);
                let line = format!("  netplay: refused by {host}: {}", self.refused);
                self.say(line);
            }
            return false;
        }
        let old = buf.len() == OLDPKTSIZE;
        let carless = buf.len() == CARLESS_PKTSIZE;
        if buf.len() != PKTSIZE && !old && !carless {
            self.dropped += 1;
            return false;
        }
        if u32le(buf, 0) != MAGIC {
            self.dropped += 1;
            return false;
        }
        let tag = u32le(buf, 4);
        if old || carless || !build_ok(tag, self.buildtag, host) {
            self.skew += 1;
            if self.skew == 1 {
                let l = format!(
                    "  netplay: ignoring {host}: that racer runs another Serious Games Week release (this computer: {}). All players need the same release.",
                    buildname(&self.build)
                );
                self.say(l);
            }
            let at = if old { 13 } else { 17 };
            let lp = u16::from_le_bytes([buf[at], buf[at + 1]]);
            self.refuse(host, lp, REF_VERSION, None);
            return false;
        }
        let pw = u32le(buf, 8);
        let ok = pw == self.pwtag || (if self.ishost { self.pwtag == 0 } else { pw == 0 });
        if !ok {
            self.pwbad += 1;
            if self.pwbad == 1 {
                let why = if self.ishost {
                    "that racer has the wrong race password."
                } else if self.pwtag == 0 {
                    "that race needs a password."
                } else {
                    "wrong race password for that race."
                };
                self.say(format!("  netplay: ignoring {host}: {why}"));
            }
            let lp = u16::from_le_bytes([buf[17], buf[18]]);
            self.refuse(host, lp, if pw == 0 { REF_NEEDPW } else { REF_BADPW }, None);
            return false;
        }
        let w = decode_pose(buf).unwrap();
        let mut id = w.id;
        let lport = w.port;
        if self.ishost && self.watchers.iter().any(|x| x.0 == (host, lport)) { return false; }
        if self.ishost && lport > 0 && id < AI_ID0 && self.assign {
            let k = (host, lport);
            let known = self.idof.get(&k).copied();
            let fresh = match known {
                None => true,
                Some(a) => self.compat.zero_id_refresh && a == 0,
            };
            let mut aid = known.unwrap_or(0);
            if fresh && !self.compat.zero_id_refresh {
                let now = self.now();
                let old: Option<(Peer, u8)> = self.idof.iter()
                    .filter(|(k, v)| k.0 == host && k.1 != lport && **v >= 2 && self.rxtime.get(v).map_or(true, |t| is_stale(now - t)))
                    .map(|(k, v)| (*k, *v)).min_by_key(|e| e.1);
                if let Some((k, oid)) = old {
                    self.idof.remove(&k);
                    self.peers.retain(|p| *p != k);
                    self.acks.remove(&oid);
                    self.say(format!("  netplay: racer {host}:{lport} takes car {oid} back from its silent game at port {}", k.1));
                    self.idof.insert((host, lport), oid);
                    self.reftime.remove(&(host, lport));
                    self.refuse(host, lport, REF_ID, Some(&oid.to_string()));
                    aid = oid;
                }
            }
            let fresh = fresh && (self.compat.zero_id_refresh || !self.idof.contains_key(&k));
            if fresh {
                let taken: HashSet<u8> = self.idof.values().copied().collect();
                let last = self.last_id();
                let top = last.unwrap_or(AI_ID0 - 1);
                let free: Vec<u8> = (2..=top).filter(|j| !taken.contains(j)).collect();
                aid = if (2..=top).contains(&id) && !taken.contains(&id) {
                    id
                } else if let Some(f) = free.first() {
                    *f
                } else if last.is_some() {
                    let now = self.now();
                    let gone: Option<(Peer, u8)> = self.idof.iter()
                        .filter(|(_, v)| (2..=top).contains(*v) && self.rxtime.get(v).map_or(true, |t| now - t >= LEFT_S))
                        .map(|(k, v)| (*k, *v)).min_by_key(|e| e.1);
                    let Some((gk, gid)) = gone else {
                        if self.full_refused.insert(k) {
                            self.say(format!("  netplay: racer {host}:{lport} refused: the race is full ({} human drivers)", top));
                        }
                        self.refuse(host, lport, REF_FULL, Some("race"));
                        return false;
                    };
                    self.idof.remove(&gk);
                    self.peers.retain(|p| *p != gk);
                    self.acks.remove(&gid);
                    self.say(format!("  netplay: racer {host}:{lport} takes the place of car {gid}, whose driver has left ({}:{})", gk.0, gk.1));
                    gid
                } else {
                    id
                };
                self.full_refused.remove(&k);
                self.idof.insert(k, aid);
                let asked = if id == aid { String::new() } else { format!(" (it asked for {id})") };
                self.say(format!("  netplay: racer {host}:{lport} is car {aid}{asked} -- stall_{}", aid as i32 - 1));
            }
            if fresh {
                self.reftime.remove(&k);
            }
            if fresh || id != aid {
                self.refuse(host, lport, REF_ID, Some(&aid.to_string()));
            }
            id = aid;
            let mut fw = buf.to_vec();
            fw[ID_OFFSET] = aid;
            let peers = self.dests();
            for (h, p) in peers {
                if h == host && p == lport {
                    continue;
                }
                if self.ssock.send_to(&fw, SocketAddr::new(h, p)).is_ok() {
                    self.relayed += 1;
                }
            }
        }
        let [x, y, z, yaw, v, st] = w.vals.map(|f| f as f64);
        self.remote.insert(id, RemotePose { tick: w.tick, x, y, z, yaw, v, steer: st, car: w.car });
        let now = self.now();
        self.rxtime.insert(id, now);
        self.rx += 1;
        if (self.ishost || !self.assign) && (lport > 0 || self.compat.learn_port0) && !self.peers.iter().any(|p| p.0 == host && p.1 == lport) {
            self.peers.push((host, lport));
        }
        true
    }

    pub fn remote_poses(&self) -> Vec<(u8, RemotePose)> {
        self.remote.iter().map(|(k, v)| (*k, *v)).collect()
    }

    pub fn remote_poses_at(&self, now: f64) -> Vec<(u8, RemotePose)> {
        let mut out = Vec::new();
        for (&id, p) in &self.remote {
            let age = now - self.rxtime.get(&id).copied().unwrap_or(now);
            if is_stale(age) || p.tick == KNOCK_TICK {
                continue;
            }
            out.push((id, predict(p, age.min(EXTRAP_MAX))));
        }
        out
    }
}

pub struct SettingsProbe {
    sock: UdpSocket,
    to: SocketAddr,
    req: Vec<u8>,
    last: Option<std::time::Instant>,
    build: String,
    car: String,
    name: String,
    tags: (u32, u32),
    pub sent: usize,
    pass: crate::auth::Pass,
}

impl SettingsProbe {
    pub fn open(host: &str, port: u16, cfg: &Config) -> std::io::Result<SettingsProbe> {
        let (ip, p) = resolve(host, port)?;
        let sock = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0))?;
        sock.set_nonblocking(true)?;
        let pass = crate::auth::Pass::new(&cfg.password, cfg.token);
        let tags = (buildtag(&cfg.build), pass.tag());
        Ok(SettingsProbe { sock, to: SocketAddr::new(ip, p), req: encode_settings_request(tags.0, tags.1), last: None, build: cfg.build.clone(), car: String::new(), name: String::new(), tags, sent: 0, pass })
    }

    pub fn with_name(mut self, name: &str) -> SettingsProbe {
        self.name = name.trim().to_string();
        self.req = encode_settings_request_who(self.tags.0, self.tags.1, &self.car, &self.name);
        self
    }

    pub fn with_car(mut self, car: &str, cfg: &Config) -> SettingsProbe {
        if !car.is_empty() { self.car = car.to_string(); self.req = encode_settings_request_who(buildtag(&cfg.build), self.tags.1, car, &self.name); }
        self
    }

    pub fn token(&self) -> u32 { self.pass.token }

    pub fn tick(&mut self) -> Option<Result<String, String>> {
        if self.last.is_none_or(|t| t.elapsed().as_secs_f64() >= 1.0) {
            if self.sock.send_to(&self.req, self.to).is_ok() { self.sent += 1; }
            self.last = Some(std::time::Instant::now());
        }
        let mut buf = [0u8; 2048];
        while let Ok((n, _)) = self.sock.recv_from(&mut buf) {
            match self.pass.on_packet(&self.sock, self.to, &buf[..n]) {
                Some(Ok(true)) => {
                    self.tags.1 = self.pass.tag();
                    self.req = if self.car.is_empty() && self.name.is_empty() { encode_settings_request(self.tags.0, self.tags.1) } else { encode_settings_request_who(self.tags.0, self.tags.1, &self.car, &self.name) };
                    self.last = None;
                    continue;
                }
                Some(Ok(false)) => continue,
                Some(Err(e)) => return Some(Err(e)),
                None => {}
            }
            if let Some(t) = decode_settings(&buf[..n]) { return Some(Ok(t)); }
            if let Some((r, hv)) = decode_refusal(&buf[..n]) { if r != REF_ID { return Some(Err(refusal_text(r, &hv, &self.build))); } }
        }
        None
    }

    pub fn fetch(&mut self, wait_s: f64) -> Result<Option<String>, String> {
        let t = std::time::Instant::now();
        loop {
            if let Some(r) = self.tick() { return r.map(Some); }
            if t.elapsed().as_secs_f64() >= wait_s { return Ok(None); }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LobbyJoiner {
    pub ip: IpAddr,
    pub name: String,
    pub car: Option<String>,
    pub ready: bool,
}

pub struct HostLobby {
    sock: UdpSocket,
    tags: (u32, u32),
    bname: String,
    pub settings: String,
    seen: Vec<(LobbyJoiner, std::time::Instant, Option<std::time::Instant>)>,
    pub answered: usize,
    pub room_host: Vec<crate::room::Driver>,
    pub room_state: String,
    pub palette: Vec<String>,
    pub room_slots: usize,
    pub room_task: String,
    pub room_cars: Vec<String>,
    pub room_guests: usize,
    rooms: Vec<(SocketAddr, crate::room::Hello, std::time::Instant)>,
    release: String,
    pub refused: Vec<String>,
    refused_seen: Vec<String>,
    desk: crate::auth::Desk,
    pub room_aids_off: bool,
    pub room_host_aids: Option<String>,
    pub watchers_ok: bool,
}

pub fn places_words(n: usize) -> String {
    match n {
        0 => "every place is taken".to_string(),
        1 => "the host allows 1 player from another computer, and that place is taken".to_string(),
        n => format!("the host allows {n} players from other computers, and every place is taken"),
    }
}

fn same_drivers(a: &[crate::room::Driver], b: &[crate::room::Driver]) -> bool {
    !a.is_empty() && a.len() == b.len() && a.iter().zip(b).all(|(x, y)| !x.name.trim().is_empty() && x.name.trim().eq_ignore_ascii_case(y.name.trim()))
}

fn lone_id(e: &LobbyJoiner) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in e.ip.to_string().bytes().chain([0]).chain(e.name.to_ascii_lowercase().bytes()) {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    (h | 0x8000_0000) & !1
}

pub const LOBBY_GONE_S: f64 = 4.0;

impl HostLobby {
    pub fn open(port: u16, cfg: &Config) -> std::io::Result<HostLobby> {
        let sock = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), port))?;
        sock.set_nonblocking(true)?;
        let desk = crate::auth::Desk::new(&cfg.password, cfg.token);
        Ok(HostLobby { sock, tags: (buildtag(&cfg.build), desk.token), bname: buildname(&cfg.build), settings: String::new(), seen: vec![], answered: 0,
            room_host: vec![], room_state: "wait".into(), palette: vec![], room_slots: 0, room_task: String::new(), room_cars: vec![], room_guests: 0, rooms: vec![], release: cfg.build.trim().to_string(), refused: vec![], refused_seen: vec![], desk, room_aids_off: false, room_host_aids: None, watchers_ok: true })
    }

    pub fn local_port(&self) -> u16 { self.sock.local_addr().map_or(0, |a| a.port()) }

    pub fn locked(&self) -> bool { self.desk.locked() }

    pub fn tick(&mut self) -> bool {
        let before = self.joiners();
        let mut buf = [0u8; 2048];
        let now = std::time::Instant::now();
        let rooms_before = self.room_seats();
        let watchers_before = self.room_watchers();
        let aids_before = self.room_aids();
        while let Ok((n, from)) = self.sock.recv_from(&mut buf) {
            if self.desk.on_packet(&self.sock, &buf[..n], from, &self.bname) {
                for w in std::mem::take(&mut self.desk.refused) {
                    if !self.refused_seen.contains(&w) { self.refused_seen.push(w.clone()); self.refused.push(w); }
                }
                continue;
            }
            if let Some((tag, pw, hello)) = crate::room::decode_room_request(&buf[..n]) {
                if !build_ok(tag, self.tags.0, from.ip()) {
                    let _ = self.sock.send_to(&encode_refusal(REF_VERSION, &self.bname), from);
                    let who = hello.drivers.first().map(|d| d.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| from.ip().to_string());
                    let why = format!("{who} could not join. {}", iq_common::release::mismatch(&self.release, &hello.release));
                    if !self.refused_seen.contains(&why) { self.refused_seen.push(why.clone()); self.refused.push(why); }
                    continue;
                }
                if !self.desk.tag_ok(pw) { self.desk.challenge(&self.sock, from, &self.bname); continue; }
                let mut i = self.rooms.iter().position(|r| r.0.ip() == from.ip() && r.1.id == hello.id);
                if i.is_none() && !hello.leaving {
                    i = self.rooms.iter().position(|r| r.0.ip() == from.ip() && same_drivers(&r.1.drivers, &hello.drivers));
                }
                if hello.leaving { if let Some(i) = i { self.rooms.remove(i); } continue; }
                if hello.watch && !self.watchers_ok {
                    if let Some(i) = i { self.rooms.remove(i); }
                    let _ = self.sock.send_to(&encode_refusal(REF_FULL, "nowatch"), from);
                    continue;
                }
                if i.is_none() && hello.watch {
                    let n = self.rooms.iter().filter(|r| r.1.watch && r.2.elapsed().as_secs_f64() < LOBBY_GONE_S).count();
                    if !self.watchers_ok || n >= MAX_WATCHERS {
                        let _ = self.sock.send_to(&encode_refusal(REF_FULL, if self.watchers_ok { "watch" } else { "nowatch" }), from);
                        continue;
                    }
                }
                if i.is_none() && !hello.watch {
                    let names: Vec<&str> = hello.drivers.iter().map(|d| d.name.as_str()).collect();
                    if self.no_place(from.ip(), &names, hello.drivers.len().max(1)) {
                        let who = hello.drivers.first().map(|d| d.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| from.ip().to_string());
                        self.full(from, &who);
                        continue;
                    }
                }
                match i { Some(i) => self.rooms[i] = (from, hello, now), None => self.rooms.push((from, hello, now)) }
                let text = self.answer_text();
                if self.sock.send_to(&encode_settings(&text), from).is_ok() { self.answered += 1; }
                continue;
            }
            let Some((tag, pw, car, name)) = decode_settings_request_who(&buf[..n]) else { continue };
            if !build_ok(tag, self.tags.0, from.ip()) { let _ = self.sock.send_to(&encode_refusal(REF_VERSION, &self.bname), from); continue; }
            if !self.desk.tag_ok(pw) { self.desk.challenge(&self.sock, from, &self.bname); continue; }
            if car.is_none() && !self.settings.is_empty() { let text = self.answer_text(); if self.sock.send_to(&encode_settings(&text), from).is_ok() { self.answered += 1; } }
            let name = name.unwrap_or_default();
            if !self.member(from.ip(), &name) && self.no_place(from.ip(), &[name.as_str()], 1) {
                let who = if name.is_empty() { from.ip().to_string() } else { name.clone() };
                self.full(from, &who);
                continue;
            }
            let i = match self.seen.iter().position(|e| e.0.ip == from.ip() && e.0.name == name) {
                Some(i) => i,
                None => { self.seen.push((LobbyJoiner { ip: from.ip(), name: name.clone(), car: None, ready: false }, now, None)); self.seen.len() - 1 }
            };
            let e = &mut self.seen[i];
            e.1 = now;
            if car.is_some() { e.0.car = car; e.2 = Some(now); }
        }
        self.seen.retain(|e| e.1.elapsed().as_secs_f64() < LOBBY_GONE_S);
        for e in &mut self.seen { e.0.ready = e.2.is_some_and(|t| t.elapsed().as_secs_f64() < LOBBY_GONE_S); }
        self.rooms.retain(|r| r.2.elapsed().as_secs_f64() < LOBBY_GONE_S);
        before != self.joiners() || rooms_before != self.room_seats() || aids_before != self.room_aids() || watchers_before != self.room_watchers()
    }

    fn places(&self) -> Option<usize> { (self.room_guests > 0).then_some(self.room_guests) }

    fn member(&self, ip: std::net::IpAddr, name: &str) -> bool {
        let live = |t: &std::time::Instant| t.elapsed().as_secs_f64() < LOBBY_GONE_S;
        self.rooms.iter().any(|r| live(&r.2) && r.0.ip() == ip && (name.is_empty() || r.1.drivers.iter().any(|d| d.name.eq_ignore_ascii_case(name))))
            || self.seen.iter().any(|e| live(&e.1) && e.0.ip == ip && e.0.name == name)
    }

    pub fn guests(&self) -> usize { self.guests_but(None, &[]) }

    fn guests_but(&self, ip: Option<std::net::IpAddr>, except: &[&str]) -> usize {
        let live = |t: &std::time::Instant| t.elapsed().as_secs_f64() < LOBBY_GONE_S;
        let its = |a: std::net::IpAddr, n: &str| ip == Some(a) && except.iter().any(|e| e.eq_ignore_ascii_case(n));
        let rooms: usize = self.rooms.iter().filter(|r| live(&r.2) && !r.1.watch).map(|r| r.1.drivers.len().max(1)).sum();
        let others = self.seen.iter().filter(|e| live(&e.1) && !its(e.0.ip, &e.0.name))
            .filter(|e| !self.rooms.iter().any(|r| live(&r.2) && r.0.ip() == e.0.ip && (e.0.name.is_empty() || r.1.drivers.iter().any(|d| d.name.eq_ignore_ascii_case(&e.0.name)))))
            .count();
        rooms + others
    }

    fn no_place(&self, ip: std::net::IpAddr, names: &[&str], need: usize) -> bool {
        self.places().is_some_and(|p| self.guests_but(Some(ip), names) + need > p)
    }

    pub fn is_full(&self) -> bool { self.places().is_some_and(|p| self.guests() >= p) }

    fn full(&mut self, from: SocketAddr, who: &str) {
        let n = self.room_guests;
        let _ = self.sock.send_to(&encode_refusal(REF_FULL, &format!("lobby {n}")), from);
        let why = format!("{who} could not join: the lobby is full ({}).", places_words(n));
        if !self.refused_seen.contains(&why) { self.refused_seen.push(why.clone()); self.refused.push(why); }
    }

    pub fn room_seats(&self) -> Vec<crate::room::Seat> {
        let for_task = |h: &crate::room::Hello| self.room_task.is_empty() || h.task.is_empty() || h.task == self.room_task;
        let mut j: Vec<(u32, Vec<crate::room::Driver>, bool)> = self.rooms.iter().filter(|r| !r.1.watch).map(|r| (r.1.id, r.1.drivers.clone(), r.1.ready && for_task(&r.1))).collect();
        j.extend(self.lone_guests().into_iter().map(|e| (lone_id(e), vec![crate::room::Driver { name: if e.name.trim().is_empty() { format!("a driver at {}", e.ip) } else { e.name.clone() }, car: e.car.clone().unwrap_or_default(), ..Default::default() }], e.ready)));
        crate::room::seats(&self.room_host, &j, &self.palette, self.room_slots, &self.room_cars)
    }

    fn lone_guests(&self) -> Vec<&LobbyJoiner> {
        let live = |t: &std::time::Instant| t.elapsed().as_secs_f64() < LOBBY_GONE_S;
        self.seen.iter().filter(|e| live(&e.1))
            .filter(|e| !self.rooms.iter().any(|r| live(&r.2) && r.0.ip() == e.0.ip && (e.0.name.is_empty() || r.1.drivers.iter().any(|d| d.name.eq_ignore_ascii_case(&e.0.name)))))
            .map(|e| &e.0)
            .collect()
    }

    pub fn room_addresses(&self) -> Vec<(u32, SocketAddr)> { self.rooms.iter().map(|r| (r.1.id, r.0)).collect() }

    fn answer_text(&self) -> String {
        format!("{}{}{}{}", self.settings, crate::room::room_text(&self.room_state, &self.room_seats(), self.room_slots), crate::room::room_aids_text(self.room_aids_off, &self.room_aids()), crate::room::room_watchers_text(&self.room_watchers()))
    }

    pub fn room_watchers(&self) -> Vec<String> {
        self.rooms.iter().filter(|r| r.1.watch).map(|r| r.1.drivers.first().map(|d| d.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| r.0.ip().to_string())).collect()
    }

    pub fn room_aids(&self) -> Vec<(u32, Option<String>)> {
        let mut v = vec![(0, self.room_host_aids.clone())];
        v.extend(self.rooms.iter().filter(|r| !r.1.watch).map(|r| (r.1.id, r.1.aids.clone())));
        v
    }

    pub fn close_room(&mut self) {
        self.room_state = "closed".into();
        let b = encode_settings(&self.answer_text());
        for _ in 0..3 { for r in &self.rooms { let _ = self.sock.send_to(&b, r.0); } }
    }

    pub fn tell_room(&mut self) {
        let b = encode_settings(&self.answer_text());
        for r in &self.rooms { let _ = self.sock.send_to(&b, r.0); }
    }

    pub fn joiners(&self) -> Vec<LobbyJoiner> { self.seen.iter().map(|e| e.0.clone()).collect() }
}
