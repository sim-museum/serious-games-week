// SPDX-License-Identifier: MPL-2.0

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::ErrorKind;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use crate::wire::{R, W};

pub type PeerId = u32;
pub const HOST_ID: PeerId = 0;

const MAGIC: u8 = 0xA5;
const T_CONNECT: u8 = 1;
const T_ACCEPT: u8 = 2;
const T_REFUSE: u8 = 3;
const T_REL: u8 = 4;
const T_ACK: u8 = 5;
const T_UNREL: u8 = 6;
const T_PING: u8 = 7;
const T_PONG: u8 = 8;
const T_BYE: u8 = 9;
const T_AUTH: u8 = 10;

pub const MAX_RELIABLE: usize = 1100;
pub const MAX_UNRELIABLE: usize = 1400;
const WINDOW: usize = 96;
const CONNECT_EVERY: Duration = Duration::from_millis(250);
const CONNECT_GIVE_UP: Duration = Duration::from_secs(4);
const PING_EVERY: Duration = Duration::from_millis(500);
const DEAD_AFTER: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    WrongBuild { host: String, mine: String },
    Full,
    WrongGame { host: String },
    BadAddress(String),
    NoHost,
    TimedOut,
    Password(String),
}

impl Refusal {
    pub fn words(&self, addr: &str) -> String {
        match self {
            Refusal::WrongBuild { host, mine } => format!("The game at {addr} could not be joined. {}", iq_common::release::mismatch(mine, host)),
            Refusal::Full => format!("The game at {addr} is full."),
            Refusal::WrongGame { host } => format!("The program at {addr} is not the Ultimate game ({host})."),
            Refusal::BadAddress(a) => format!("\"{a}\" is not an address I can use. Type the numbers the host reads out, like 192.168.1.20."),
            Refusal::NoHost => format!("Nobody is hosting at {addr}. Check the address and the port, and that the host has started the game."),
            Refusal::Password(w) => format!("The game at {addr} could not be joined. {w}"),
            Refusal::TimedOut => format!("No answer from {addr}. Check the address, that you are on the same network (or the private network app is on), and that the host has started the game."),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LostWhy {
    TimedOut,
    Left,
}

#[derive(Clone, Debug)]
pub enum LinkEvent {
    Connected { peer: PeerId, addr: SocketAddr },
    Refused(Refusal),
    Turned { addr: SocketAddr, words: String },
    Disconnected { peer: PeerId, why: LostWhy },
    Reliable { peer: PeerId, data: Vec<u8> },
    Unreliable { peer: PeerId, data: Vec<u8> },
}

#[derive(Clone, Debug)]
pub struct PeerInfo {
    pub id: PeerId,
    pub addr: SocketAddr,
    pub rtt_ms: f32,
}

#[derive(Clone, Debug, Default)]
pub struct LinkStats {
    pub sent: u64,
    pub received: u64,
    pub dropped_by_hook: u64,
    pub resent: u64,
    pub bytes_sent: u64,
}

pub trait NetLink {
    fn listen(&mut self, port: u16) -> std::io::Result<u16>;
    fn connect(&mut self, host: &str, port: u16) -> Result<(), Refusal>;
    fn poll(&mut self) -> Vec<LinkEvent>;
    fn send_reliable(&mut self, to: PeerId, data: &[u8]) -> bool;
    fn send_unreliable(&mut self, to: PeerId, data: &[u8]);
    fn disconnect(&mut self, peer: PeerId);
    fn peers(&self) -> Vec<PeerInfo>;
    fn stats(&self) -> LinkStats;
    fn local_addr(&self) -> Option<SocketAddr>;
}

struct Loss {
    pct: f64,
    s: u64,
}

impl Loss {
    fn from_env() -> Option<Loss> {
        let v = std::env::var("VU_NET_LOSS").ok()?;
        let mut it = v.split(',');
        let pct: f64 = it.next()?.trim().parse().ok()?;
        let seed: u64 = it.next().and_then(|s| s.trim().parse().ok()).unwrap_or(12345);
        if pct <= 0.0 {
            return None;
        }
        Some(Loss { pct, s: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 })
    }
    fn next(&mut self) -> f64 {
        self.s ^= self.s >> 12;
        self.s ^= self.s << 25;
        self.s ^= self.s >> 27;
        (self.s.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn drop_it(&mut self) -> bool {
        self.next() * 100.0 < self.pct
    }
}

struct Inflight {
    seq: u32,
    data: Vec<u8>,
    sent: Instant,
}

struct Peer {
    id: PeerId,
    addr: SocketAddr,
    last_heard: Instant,
    next_seq: u32,
    inflight: VecDeque<Inflight>,
    backlog: VecDeque<Vec<u8>>,
    expected: u32,
    ooo: BTreeMap<u32, Vec<u8>>,
    srtt: f32,
    last_ping: Instant,
}

impl Peer {
    fn new(id: PeerId, addr: SocketAddr, now: Instant) -> Peer {
        Peer { id, addr, last_heard: now, next_seq: 0, inflight: VecDeque::new(), backlog: VecDeque::new(), expected: 0, ooo: BTreeMap::new(), srtt: 0.05, last_ping: now }
    }
}

enum Mode {
    Idle,
    Host { max_peers: usize },
    Join { target: SocketAddr, connected: bool, started: Instant, last_try: Instant, nonce: u32, auth: Option<String> },
}

pub struct UdpLink {
    sock: Option<UdpSocket>,
    mode: Mode,
    game: String,
    build: String,
    peers: HashMap<SocketAddr, Peer>,
    by_id: HashMap<PeerId, SocketAddr>,
    next_id: PeerId,
    loss: Option<Loss>,
    stats: LinkStats,
    out: Vec<LinkEvent>,
    started: Instant,
    gate: iq_sgwplay::joinauth::Gate,
    password: String,
}

impl UdpLink {
    pub fn new(game: &str, build: &str) -> UdpLink {
        UdpLink {
            sock: None,
            mode: Mode::Idle,
            game: game.into(),
            build: build.into(),
            peers: HashMap::new(),
            by_id: HashMap::new(),
            next_id: 1,
            loss: Loss::from_env(),
            stats: LinkStats::default(),
            out: vec![],
            started: Instant::now(),
            gate: iq_sgwplay::joinauth::Gate::new("ultimate", ""),
            password: String::new(),
        }
    }

    pub fn set_password(&mut self, password: &str) {
        self.gate = iq_sgwplay::joinauth::Gate::new("ultimate", password);
        self.password = iq_sgwplay::joinauth::clean(password);
    }

    pub fn locked(&self) -> bool {
        self.gate.locked()
    }

    pub fn set_max_peers(&mut self, n: usize) {
        if let Mode::Host { max_peers } = &mut self.mode {
            *max_peers = n;
        }
    }

    pub fn set_loss(&mut self, pct: f64, seed: u64) {
        self.loss = if pct > 0.0 { Some(Loss { pct, s: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 }) } else { None };
    }

    pub fn loss_percent(&self) -> f64 {
        self.loss.as_ref().map_or(0.0, |l| l.pct)
    }

    fn raw_send(&mut self, data: &[u8], to: SocketAddr) {
        if let Some(l) = &mut self.loss {
            if l.drop_it() {
                self.stats.dropped_by_hook += 1;
                return;
            }
        }
        if let Some(s) = &self.sock {
            let r = match self.mode {
                Mode::Join { .. } => s.send(data),
                _ => s.send_to(data, to),
            };
            if r.is_ok() {
                self.stats.sent += 1;
                self.stats.bytes_sent += data.len() as u64;
            }
        }
    }

    fn header(t: u8) -> W {
        let mut w = W::new();
        w.u8(MAGIC).u8(t);
        w
    }

    fn send_ack(&mut self, addr: SocketAddr) {
        let Some(p) = self.peers.get(&addr) else { return };
        let mut bits = 0u32;
        for (&s, _) in p.ooo.iter() {
            let d = s.wrapping_sub(p.expected);
            if (1..=32).contains(&d) {
                bits |= 1 << (d - 1);
            }
        }
        let mut w = Self::header(T_ACK);
        w.u32(p.expected).u32(bits);
        let b = w.buf;
        self.raw_send(&b, addr);
    }

    fn send_rel_packet(&mut self, addr: SocketAddr, seq: u32, data: &[u8]) {
        let mut w = Self::header(T_REL);
        w.u32(seq);
        w.buf.extend_from_slice(data);
        let b = w.buf;
        self.raw_send(&b, addr);
    }

    fn handle(&mut self, data: &[u8], from: SocketAddr, now: Instant) {
        let mut r = R::new(data);
        if r.u8() != Some(MAGIC) {
            return;
        }
        let Some(t) = r.u8() else { return };
        self.stats.received += 1;
        match t {
            T_CONNECT => {
                if !matches!(self.mode, Mode::Host { .. }) {
                    return;
                }
                let (Some(game), Some(build), Some(nonce)) = (r.str(), r.str(), r.u32()) else { return };
                if self.peers.contains_key(&from) {
                    let id = self.peers[&from].id;
                    let mut w = Self::header(T_ACCEPT);
                    w.u32(id).u32(nonce);
                    self.raw_send(&w.buf, from);
                    return;
                }
                let refuse = |code: u8, text: &str, me: &mut UdpLink| {
                    let mut w = Self::header(T_REFUSE);
                    w.u8(code).str(text).u32(nonce);
                    me.raw_send(&w.buf, from);
                };
                let max = if let Mode::Host { max_peers } = self.mode { max_peers } else { 0 };
                if game != self.game {
                    let g = self.game.clone();
                    refuse(2, &g, self);
                } else if build != self.build && !iq_common::release::same_pc(from.ip()) {
                    let b = self.build.clone();
                    refuse(1, &b, self);
                    let words = format!("A player at {} could not join. {}", from.ip(), iq_common::release::mismatch(&b, &build));
                    self.out.push(LinkEvent::Turned { addr: from, words });
                } else if self.peers.len() >= max {
                    refuse(3, "", self);
                } else if self.gate.locked() && {
                    let peer = from.to_string();
                    let res = match r.str().filter(|a| !a.is_empty()) {
                        None => match self.gate.hello(&peer, &peer) {
                            Ok(ch) => {
                                let mut w = Self::header(T_AUTH);
                                w.str(&ch).u32(nonce);
                                self.raw_send(&w.buf, from);
                                Err(None)
                            }
                            Err(wait) => Err(Some(wait)),
                        },
                        Some(a) => self.gate.check(&peer, &peer, &a).map_err(Some),
                    };
                    match res {
                        Ok(()) => false,
                        Err(None) => true,
                        Err(Some(why)) => {
                            refuse(4, &why, self);
                            if why == iq_sgwplay::joinauth::WRONG {
                                self.out.push(LinkEvent::Turned { addr: from, words: format!("A player at {} could not join: wrong password.", from.ip()) });
                            }
                            true
                        }
                    }
                } {
                } else {
                    let id = self.next_id;
                    self.next_id += 1;
                    self.peers.insert(from, Peer::new(id, from, now));
                    self.by_id.insert(id, from);
                    let mut w = Self::header(T_ACCEPT);
                    w.u32(id).u32(nonce);
                    self.raw_send(&w.buf, from);
                    self.out.push(LinkEvent::Connected { peer: id, addr: from });
                }
            }
            T_ACCEPT => {
                if let Mode::Join { target, connected, nonce, .. } = &mut self.mode {
                    let (Some(_id), Some(n)) = (r.u32(), r.u32()) else { return };
                    if *connected || from != *target || n != *nonce {
                        return;
                    }
                    *connected = true;
                    let target = *target;
                    self.peers.insert(target, Peer::new(HOST_ID, target, now));
                    self.by_id.insert(HOST_ID, target);
                    self.out.push(LinkEvent::Connected { peer: HOST_ID, addr: target });
                }
            }
            T_AUTH => {
                let (Some(ch), Some(n)) = (r.str(), r.u32()) else { return };
                let pw = self.password.clone();
                if let Mode::Join { connected: false, nonce, auth, last_try, .. } = &mut self.mode {
                    if n != *nonce || auth.is_some() {
                        return;
                    }
                    if pw.is_empty() {
                        self.mode = Mode::Idle;
                        self.out.push(LinkEvent::Refused(Refusal::Password(iq_sgwplay::joinauth::NEEDS.into())));
                        return;
                    }
                    match iq_sgwplay::joinauth::answer("ultimate", &pw, &ch) {
                        Ok(a) => {
                            *auth = Some(a);
                            *last_try = now - CONNECT_EVERY;
                        }
                        Err(e) => {
                            self.mode = Mode::Idle;
                            self.out.push(LinkEvent::Refused(Refusal::Password(e)));
                        }
                    }
                }
            }
            T_REFUSE => {
                if let Mode::Join { connected: false, nonce, .. } = &self.mode {
                    let (Some(code), Some(text), Some(n)) = (r.u8(), r.str(), r.u32()) else { return };
                    if n != *nonce {
                        return;
                    }
                    let why = match code {
                        1 => Refusal::WrongBuild { host: text, mine: self.build.clone() },
                        2 => Refusal::WrongGame { host: text },
                        4 => Refusal::Password(text),
                        _ => Refusal::Full,
                    };
                    self.mode = Mode::Idle;
                    self.out.push(LinkEvent::Refused(why));
                }
            }
            T_REL => {
                let Some(seq) = r.u32() else { return };
                let payload = r.rest().to_vec();
                let Some(p) = self.peers.get_mut(&from) else { return };
                p.last_heard = now;
                let d = seq.wrapping_sub(p.expected);
                if d == 0 {
                    let id = p.id;
                    p.expected = p.expected.wrapping_add(1);
                    let mut got = vec![payload];
                    while let Some(n) = p.ooo.remove(&p.expected) {
                        got.push(n);
                        p.expected = p.expected.wrapping_add(1);
                    }
                    for data in got {
                        self.out.push(LinkEvent::Reliable { peer: id, data });
                    }
                } else if d < 256 {
                    p.ooo.insert(seq, payload);
                }
                self.send_ack(from);
            }
            T_ACK => {
                let (Some(next), Some(bits)) = (r.u32(), r.u32()) else { return };
                let Some(p) = self.peers.get_mut(&from) else { return };
                p.last_heard = now;
                p.inflight.retain(|f| {
                    let d = f.seq.wrapping_sub(next);
                    if d >= 0x8000_0000 {
                        return false;
                    }
                    !((1..=32).contains(&d) && bits & (1 << (d - 1)) != 0)
                });
            }
            T_UNREL => {
                let Some(p) = self.peers.get_mut(&from) else { return };
                p.last_heard = now;
                let id = p.id;
                let data = r.rest().to_vec();
                self.out.push(LinkEvent::Unreliable { peer: id, data });
            }
            T_PING => {
                let Some(t) = r.u32() else { return };
                if let Some(p) = self.peers.get_mut(&from) {
                    p.last_heard = now;
                } else {
                    return;
                }
                let mut w = Self::header(T_PONG);
                w.u32(t);
                self.raw_send(&w.buf, from);
            }
            T_PONG => {
                let Some(t) = r.u32() else { return };
                let ms = (now.duration_since(self.started).as_millis() as u32).wrapping_sub(t) as f32;
                if let Some(p) = self.peers.get_mut(&from) {
                    p.last_heard = now;
                    if ms < 5000.0 {
                        p.srtt = p.srtt * 0.8 + ms / 1000.0 * 0.2;
                    }
                }
            }
            T_BYE => {
                if let Some(p) = self.peers.remove(&from) {
                    self.by_id.remove(&p.id);
                    self.out.push(LinkEvent::Disconnected { peer: p.id, why: LostWhy::Left });
                }
            }
            _ => {}
        }
    }

    fn pump_backlog(&mut self, addr: SocketAddr, now: Instant) {
        loop {
            let Some(p) = self.peers.get_mut(&addr) else { return };
            if p.inflight.len() >= WINDOW {
                return;
            }
            let Some(data) = p.backlog.pop_front() else { return };
            let seq = p.next_seq;
            p.next_seq = p.next_seq.wrapping_add(1);
            p.inflight.push_back(Inflight { seq, data: data.clone(), sent: now });
            self.send_rel_packet(addr, seq, &data);
        }
    }
}

impl NetLink for UdpLink {
    fn listen(&mut self, port: u16) -> std::io::Result<u16> {
        let s = UdpSocket::bind(("0.0.0.0", port))?;
        s.set_nonblocking(true)?;
        let p = s.local_addr()?.port();
        self.sock = Some(s);
        self.mode = Mode::Host { max_peers: 7 };
        Ok(p)
    }

    fn connect(&mut self, host: &str, port: u16) -> Result<(), Refusal> {
        let bad = || Refusal::BadAddress(format!("{host}:{port}"));
        let target = (host, port).to_socket_addrs().map_err(|_| bad())?.next().ok_or_else(bad)?;
        let bind = if target.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
        let s = UdpSocket::bind(bind).map_err(|_| bad())?;
        s.connect(target).map_err(|_| bad())?;
        s.set_nonblocking(true).map_err(|_| bad())?;
        self.sock = Some(s);
        let now = Instant::now();
        let nonce = (now.duration_since(self.started).as_nanos() as u32) ^ std::process::id().wrapping_mul(2654435761);
        self.mode = Mode::Join { target, connected: false, started: now, last_try: now - CONNECT_EVERY, nonce, auth: None };
        Ok(())
    }

    fn poll(&mut self) -> Vec<LinkEvent> {
        let now = Instant::now();
        let mut try_send: Option<(SocketAddr, u32, Option<String>)> = None;
        if let Mode::Join { target, connected: false, started, last_try, nonce, auth } = &mut self.mode {
            if now.duration_since(*started) > CONNECT_GIVE_UP {
                self.mode = Mode::Idle;
                self.out.push(LinkEvent::Refused(Refusal::TimedOut));
            } else if now.duration_since(*last_try) >= CONNECT_EVERY {
                *last_try = now;
                try_send = Some((*target, *nonce, auth.clone()));
            }
        }
        if let Some((target, nonce, auth)) = try_send {
            let mut w = Self::header(T_CONNECT);
            w.str(&self.game.clone()).str(&self.build.clone()).u32(nonce);
            if let Some(a) = auth {
                w.str(&a);
            }
            self.raw_send(&w.buf, target);
        }
        let mut buf = [0u8; 2048];
        for _ in 0..4000 {
            let Some(s) = &self.sock else { break };
            match s.recv_from(&mut buf) {
                Ok((n, from)) => {
                    if let Some(l) = &mut self.loss {
                        if l.drop_it() {
                            self.stats.dropped_by_hook += 1;
                            continue;
                        }
                    }
                    let d = buf[..n].to_vec();
                    self.handle(&d, from, now);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::ConnectionRefused || e.kind() == ErrorKind::ConnectionReset => {
                    match &self.mode {
                        Mode::Join { connected: false, .. } => {
                            self.mode = Mode::Idle;
                            self.out.push(LinkEvent::Refused(Refusal::NoHost));
                        }
                        Mode::Join { connected: true, .. } => {
                            if let Some(p) = self.peers.drain().next() {
                                self.by_id.clear();
                                self.out.push(LinkEvent::Disconnected { peer: p.1.id, why: LostWhy::TimedOut });
                            }
                            self.mode = Mode::Idle;
                        }
                        _ => {}
                    }
                }
                Err(_) => break,
            }
        }
        let addrs: Vec<SocketAddr> = self.peers.keys().copied().collect();
        for a in addrs {
            let Some(p) = self.peers.get_mut(&a) else { continue };
            if now.duration_since(p.last_heard) > DEAD_AFTER {
                let id = p.id;
                self.peers.remove(&a);
                self.by_id.remove(&id);
                self.out.push(LinkEvent::Disconnected { peer: id, why: LostWhy::TimedOut });
                continue;
            }
            let rto = Duration::from_secs_f32((p.srtt * 2.5).clamp(0.06, 0.5));
            let mut resend: Vec<(u32, Vec<u8>)> = vec![];
            for f in p.inflight.iter_mut() {
                if now.duration_since(f.sent) >= rto {
                    f.sent = now;
                    resend.push((f.seq, f.data.clone()));
                }
            }
            let ping = now.duration_since(p.last_ping) >= PING_EVERY;
            if ping {
                p.last_ping = now;
            }
            self.stats.resent += resend.len() as u64;
            for (seq, d) in resend {
                self.send_rel_packet(a, seq, &d);
            }
            if ping {
                let mut w = Self::header(T_PING);
                w.u32(now.duration_since(self.started).as_millis() as u32);
                self.raw_send(&w.buf, a);
            }
            self.pump_backlog(a, now);
        }
        std::mem::take(&mut self.out)
    }

    fn send_reliable(&mut self, to: PeerId, data: &[u8]) -> bool {
        if data.len() > MAX_RELIABLE {
            return false;
        }
        let Some(&a) = self.by_id.get(&to) else { return false };
        if let Some(p) = self.peers.get_mut(&a) {
            p.backlog.push_back(data.to_vec());
        }
        self.pump_backlog(a, Instant::now());
        true
    }

    fn send_unreliable(&mut self, to: PeerId, data: &[u8]) {
        if data.len() > MAX_UNRELIABLE {
            return;
        }
        let Some(&a) = self.by_id.get(&to) else { return };
        let mut w = Self::header(T_UNREL);
        w.buf.extend_from_slice(data);
        self.raw_send(&w.buf, a);
    }

    fn disconnect(&mut self, peer: PeerId) {
        if let Some(a) = self.by_id.remove(&peer) {
            let w = Self::header(T_BYE);
            for _ in 0..3 {
                self.raw_send(&w.buf, a);
            }
            self.peers.remove(&a);
        }
    }

    fn peers(&self) -> Vec<PeerInfo> {
        let mut v: Vec<PeerInfo> = self.peers.values().map(|p| PeerInfo { id: p.id, addr: p.addr, rtt_ms: p.srtt * 1000.0 }).collect();
        v.sort_by_key(|p| p.id);
        v
    }

    fn stats(&self) -> LinkStats {
        self.stats.clone()
    }

    fn local_addr(&self) -> Option<SocketAddr> {
        self.sock.as_ref().and_then(|s| s.local_addr().ok())
    }
}
