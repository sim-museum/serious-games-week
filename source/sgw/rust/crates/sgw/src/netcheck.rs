// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use crate::ports::{GAMES, Probe};
const KNOCK_PORT: u16 = 47099;
const WAIT: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub ok: bool,
    pub line: String,
}

fn step(ok: bool, line: impl Into<String>) -> Step {
    Step { ok, line: line.into() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Game(String),
    Open,
    Closed,
    Silent,
    Failed(String),
}

pub fn tcp(to: SocketAddr, wait: Duration) -> Answer {
    match TcpStream::connect_timeout(&to, wait) {
        Ok(_) => Answer::Open,
        Err(e) if e.kind() == ErrorKind::ConnectionRefused || e.kind() == ErrorKind::ConnectionReset => Answer::Closed,
        Err(e) if e.kind() == ErrorKind::TimedOut || e.kind() == ErrorKind::WouldBlock => Answer::Silent,
        Err(e) => Answer::Failed(e.to_string()),
    }
}

pub fn ultimate_hello(to: SocketAddr, wait: Duration) -> Answer {
    let bind = if to.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let s = match UdpSocket::bind(bind).and_then(|s| s.connect(to).map(|_| s)) {
        Ok(s) => s,
        Err(e) => return Answer::Failed(e.to_string()),
    };
    let _ = s.set_read_timeout(Some(Duration::from_millis(250)));
    let nonce = (std::process::id() as u32).wrapping_mul(2654435761) ^ 0x5eed;
    let mut pkt = vec![0xA5u8, 1];
    for t in ["sgw-netcheck", "netcheck"] {
        pkt.push(t.len() as u8);
        pkt.extend_from_slice(t.as_bytes());
    }
    pkt.extend_from_slice(&nonce.to_le_bytes());
    let t0 = Instant::now();
    let mut buf = [0u8; 512];
    let mut sent = Instant::now() - Duration::from_secs(1);
    while t0.elapsed() < wait {
        if sent.elapsed() >= Duration::from_millis(400) {
            sent = Instant::now();
            if let Err(e) = s.send(&pkt) {
                if e.kind() == ErrorKind::ConnectionRefused || e.kind() == ErrorKind::ConnectionReset {
                    return Answer::Closed;
                }
                return Answer::Failed(e.to_string());
            }
        }
        match s.recv(&mut buf) {
            Ok(n) if n >= 4 && buf[0] == 0xA5 && buf[1] == 3 => {
                let len = buf[3] as usize;
                let name = String::from_utf8_lossy(buf.get(4..4 + len).unwrap_or(&[])).to_string();
                return Answer::Game(name);
            }
            Ok(_) => return Answer::Game(String::new()),
            Err(e) if e.kind() == ErrorKind::ConnectionRefused || e.kind() == ErrorKind::ConnectionReset => return Answer::Closed,
            Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::TimedOut => {}
            Err(e) => return Answer::Failed(e.to_string()),
        }
    }
    Answer::Silent
}

fn crc32(p: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in p {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

pub fn flight_probe_packet() -> Vec<u8> {
    let mut p = Vec::with_capacity(24);
    for w in [0x424f_4250u32, 1, 0, 0] {
        p.extend_from_slice(&w.to_le_bytes());
    }
    p.extend_from_slice(b"\0CRC");
    let c = crc32(&p);
    p.extend_from_slice(&c.to_le_bytes());
    p
}

fn flight_offer(buf: &[u8]) -> Option<String> {
    let w = |i: usize| buf.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    if !matches!(w(0)?, 0x424f_4250 | 0x4342_4f42) || w(4)? != 2 {
        return None;
    }
    let name = buf.get(16..).unwrap_or(&[]);
    let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    Some(String::from_utf8_lossy(&name[..end]).trim().to_string())
}

fn udp_knock(to: SocketAddr, pkt: &[u8], wait: Duration, read: impl Fn(&[u8]) -> Option<String>) -> Answer {
    let bind = if to.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let s = match UdpSocket::bind(bind).and_then(|s| s.connect(to).map(|_| s)) {
        Ok(s) => s,
        Err(e) => return Answer::Failed(e.to_string()),
    };
    let _ = s.set_read_timeout(Some(Duration::from_millis(250)));
    let t0 = Instant::now();
    let mut buf = [0u8; 512];
    let mut sent = Instant::now() - Duration::from_secs(1);
    while t0.elapsed() < wait {
        if sent.elapsed() >= Duration::from_millis(400) {
            sent = Instant::now();
            if let Err(e) = s.send(pkt) {
                if e.kind() == ErrorKind::ConnectionRefused || e.kind() == ErrorKind::ConnectionReset {
                    return Answer::Closed;
                }
                return Answer::Failed(e.to_string());
            }
        }
        match s.recv(&mut buf) {
            Ok(n) => return Answer::Game(read(&buf[..n]).unwrap_or_default()),
            Err(e) if e.kind() == ErrorKind::ConnectionRefused || e.kind() == ErrorKind::ConnectionReset => return Answer::Closed,
            Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::TimedOut => {}
            Err(e) => return Answer::Failed(e.to_string()),
        }
    }
    Answer::Silent
}

pub fn ask(probe: Probe, to: SocketAddr, wait: Duration) -> Answer {
    match probe {
        Probe::Tcp => tcp(to, wait),
        Probe::UltimateUdp => ultimate_hello(to, wait),
        Probe::FlightUdp => udp_knock(to, &flight_probe_packet(), wait, flight_offer),
        Probe::PlainUdp => udp_knock(to, b"sgw netcheck: are you there?", wait, |_| None),
    }
}

pub fn leaves_from(ip: IpAddr) -> Option<IpAddr> {
    let s = UdpSocket::bind(if ip.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" }).ok()?;
    s.connect((ip, 9)).ok()?;
    s.local_addr().ok().map(|a| a.ip())
}

fn split(address: &str) -> (String, Option<u16>) {
    let a = address.trim();
    match a.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') && p.parse::<u16>().is_ok() => (h.to_string(), p.parse().ok()),
        _ => (a.trim_matches(|c| c == '[' || c == ']').to_string(), None),
    }
}

fn kind_words(k: iq_lobby::addr::AddrKind) -> &'static str {
    use iq_lobby::addr::AddrKind::*;
    match k {
        LocalNetwork => "an address on a local network",
        Tailscale => "a Tailscale address",
        ThisComputer => "this computer",
        Name => "a computer's name (a Tailscale name, or a local network's)",
        Other => "an address outside the local networks and Tailscale",
    }
}

pub fn check(address: &str, port: Option<u16>, wait: Duration) -> (Vec<Step>, bool) {
    let mut out = vec![];
    let (host, typed_port) = split(address);
    let port = port.or(typed_port);
    let kind = iq_lobby::addr::addr_kind(&host);
    out.push(step(true, format!("1. Address: {host} is {}.", kind_words(kind))));
    let ips: Vec<IpAddr> = match (host.as_str(), 9).to_socket_addrs() {
        Ok(a) => a.map(|s| s.ip()).collect(),
        Err(_) => vec![],
    };
    let Some(&ip) = ips.iter().find(|i| i.is_ipv4()).or(ips.first()) else {
        let ts = if kind == iq_lobby::addr::AddrKind::Name || kind == iq_lobby::addr::AddrKind::Tailscale { " A Tailscale name works only while Tailscale is up on this computer too." } else { "" };
        out.push(step(false, format!("2. Name: {host} stands for no address here. Check the spelling, or type the host's address (its waiting room shows it).{ts}")));
        return (out, false);
    };
    if ip.to_string() != host {
        out.push(step(true, format!("2. Name: {host} is {ip}.")));
    } else {
        out.push(step(true, "2. Name: (an address, nothing to look up)."));
    }
    let ip_kind = iq_lobby::addr::addr_kind(&ip.to_string());
    let mine = iq_sgwplay::browser::addresses();
    match leaves_from(ip) {
        None => {
            out.push(step(false, format!("3. Route: this computer has no way to {ip} (no network, or no route to it). Is it connected to the network?")));
            return (out, false);
        }
        Some(src) => {
            let src_kind = iq_lobby::addr::addr_kind(&src.to_string());
            let mut line = format!("3. Route: it leaves this computer from {src}");
            let mut ok = true;
            if ip_kind == iq_lobby::addr::AddrKind::Tailscale && src_kind != iq_lobby::addr::AddrKind::Tailscale {
                ok = false;
                line += ": not a Tailscale address. Tailscale is not up on this computer, and an address 100.x is reached only over Tailscale (or type the host's local network address if you are on the same network).";
            } else if ip_kind == iq_lobby::addr::AddrKind::LocalNetwork && src_kind != iq_lobby::addr::AddrKind::LocalNetwork {
                ok = false;
                line += ": not a local network address. This computer is not on a local network now (or a VPN takes the traffic).";
            } else if ip_kind == iq_lobby::addr::AddrKind::LocalNetwork {
                let same = same_24(src, ip);
                line += if same { " (the same local network)." } else { ": a different part of the network. Both PCs should be on the same network (the same router; not the visitors Wi-Fi)." };
                ok = same;
            } else {
                line += ".";
            }
            if mine.is_empty() {
                line += " (This computer lists no network address.)";
            }
            out.push(step(ok, line));
        }
    }
    let knock = tcp(SocketAddr::new(ip, KNOCK_PORT), wait);
    out.push(match knock {
        Answer::Open | Answer::Closed => step(true, format!("4. The computer at {ip} answers.")),
        Answer::Silent => step(false, format!("4. The computer at {ip} does not answer a knock (it may still let the game through: a Windows PC answers nothing by default). If the game's port is silent too: is the PC on, on this network (not the visitors Wi-Fi), and is the game allowed through its firewall?")),
        Answer::Failed(e) => step(false, format!("4. This computer could not knock at {ip}: {e}")),
        Answer::Game(_) => step(true, format!("4. The computer at {ip} answers.")),
    });
    let mut any = false;
    let ports: Vec<(String, u16, Vec<Probe>)> = match port {
        Some(p) => match crate::ports::game_on(p) {
            Some(g) => vec![(format!("{} (port {p})", g.title()), p, vec![g.probe])],
            None => vec![(format!("port {p}"), p, vec![Probe::UltimateUdp, Probe::Tcp])],
        },
        None => GAMES.iter().map(|g| (g.title().to_string(), g.port, vec![g.probe])).collect(),
    };
    for (what, p, probes) in ports {
        let to = SocketAddr::new(ip, p);
        let mut lines = vec![];
        for probe in probes.iter().copied().filter(|p| p.udp()) {
            let a = ask(probe, to, wait);
            any |= matches!(a, Answer::Game(_));
            lines.push(match a {
                Answer::Game(g) if g.is_empty() => step(true, format!("{what}, UDP {p}: a program answers.")),
                Answer::Game(g) => step(true, format!("{what}, UDP {p}: the host game answers ({g}): joining should work.")),
                Answer::Closed => step(false, format!("{what}, UDP {p}: the computer answers that nothing listens there: is the host game open and waiting (its waiting room shown), on this port?")),
                Answer::Silent if probe == Probe::PlainUdp => step(false, format!("{what}, UDP {p}: no answer. This game answers only its own players, so silence can mean it is hosted there; or the host game is not open and a firewall drops the knock (on Windows allow the game through the firewall on private networks, on the host and on this PC).")),
                Answer::Silent => step(false, format!("{what}, UDP {p}: no answer. The host game is not open, or a firewall drops it (on Windows allow the game through the firewall on private networks, on the host and on this PC), or the network keeps the PCs apart.")),
                Answer::Failed(e) => step(false, format!("{what}, UDP {p}: could not send: {e}")),
                Answer::Open => step(true, format!("{what}, UDP {p}: answers.")),
            });
        }
        if probes.contains(&Probe::Tcp) {
            let a = tcp(to, wait);
            any |= a == Answer::Open;
            lines.push(match a {
                Answer::Open => step(true, format!("{what}, TCP {p}: the host game answers: joining should work.")),
                Answer::Closed => step(false, format!("{what}, TCP {p}: nothing listens there (no such game hosted now).")),
                Answer::Silent => step(false, format!("{what}, TCP {p}: no answer (not hosted, or a firewall drops it).")),
                Answer::Failed(e) => step(false, format!("{what}, TCP {p}: could not knock: {e}")),
                Answer::Game(_) => step(true, format!("{what}, TCP {p}: answers.")),
            });
        }
        for l in lines {
            out.push(Step { ok: l.ok, line: format!("5. {}", l.line) });
        }
    }
    (out, any)
}

fn same_24(a: IpAddr, b: IpAddr) -> bool {
    match (a, b) {
        (IpAddr::V4(a), IpAddr::V4(b)) => a.octets()[..3] == b.octets()[..3] || (a.octets()[0] == 10 && b.octets()[0] == 10),
        _ => true,
    }
}

pub fn ports_words() -> String {
    GAMES.iter().map(|g| format!("{} {} {}", g.title(), g.probe.words(), g.port)).collect::<Vec<_>>().join(", ")
}

fn usage() -> String {
    format!(
        "usage: sgw netcheck <address> [port]

Checks the way from this computer to a host game, a step at a time: the address, its name, the route, the host
computer, the games' ports ({}; or the port given: a game's port as that game listens, another over UDP and TCP). It
changes nothing on this computer (no firewall setting, no Tailscale) and joins no game. Windows: sgw.exe netcheck
<address> [port], in a command window. See docs/WINDOWS.md.",
        ports_words()
    )
}

pub fn run(args: &[String]) -> i32 {
    let Some(addr) = args.first().filter(|a| !a.starts_with('-')) else {
        println!("{}", usage());
        return 2;
    };
    let port = match args.get(1) {
        None => None,
        Some(p) => match p.parse::<u16>() {
            Ok(p) => Some(p),
            Err(_) => {
                println!("{}", usage());
                return 2;
            }
        },
    };
    println!("Checking the way to {addr} ...");
    let (steps, ok) = check(addr, port, WAIT);
    for s in &steps {
        println!("  [{}] {}", if s.ok { "ok" } else { "!!" }, s.line);
    }
    println!();
    if ok {
        println!("The host game answers: joining from this computer should work.");
        0
    } else if let Some(s) = steps.iter().find(|s| !s.ok) {
        println!("First step that fails: {}", s.line);
        1
    } else {
        println!("No game answered.");
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_ultimate() -> (u16, std::thread::JoinHandle<()>) {
        let s = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = s.local_addr().unwrap().port();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let h = std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            if let Ok((n, from)) = s.recv_from(&mut buf) {
                assert!(n > 2 && buf[0] == 0xA5 && buf[1] == 1, "Ultimate's CONNECT");
                let g = "vancouver_ultimate";
                let mut r = vec![0xA5, 3, 2, g.len() as u8];
                r.extend_from_slice(g.as_bytes());
                r.extend_from_slice(&buf[n - 4..n]);
                s.send_to(&r, from).unwrap();
            }
        });
        (port, h)
    }

    #[test]
    fn an_ultimate_host_answers_its_hello() {
        let (port, h) = fake_ultimate();
        assert_eq!(ultimate_hello(SocketAddr::from(([127, 0, 0, 1], port)), WAIT), Answer::Game("vancouver_ultimate".into()));
        h.join().unwrap();
        let (steps, ok) = check(&format!("127.0.0.1:{port}"), None, Duration::from_millis(600));
        assert!(steps[0].line.contains("this computer"), "{steps:?}");
        let _ = ok;
    }

    #[test]
    fn a_closed_port_and_an_open_one() {
        let free = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(ultimate_hello(SocketAddr::from(([127, 0, 0, 1], free)), Duration::from_millis(800)), Answer::Closed, "nothing listens: the computer says so");
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let p = l.local_addr().unwrap().port();
        let (steps, ok) = check("127.0.0.1", Some(p), Duration::from_millis(800));
        assert!(ok, "{steps:?}");
        assert!(steps.iter().any(|s| s.line.contains(&format!("TCP {p}: the host game answers"))), "{steps:?}");
        assert!(steps.iter().any(|s| s.line.starts_with("4.") && s.ok), "the computer answers: {steps:?}");
    }

    #[test]
    fn every_game_of_the_week_is_checked_on_its_own_port() {
        let w = ports_words();
        for want in ["Poker TCP 7778", "Ultimate UDP 47070", "Kramnik Chess TCP 47810", "Go TCP 47830", "Bridge TCP 7777", "Sim Racing UDP 47700", "Combat Flight Sim 1940 UDP 47624"] {
            assert!(w.contains(want), "{want} in {w}");
        }
        assert!(usage().contains("Bridge TCP 7777") && !usage().contains("Poker and Bridge"));
    }

    #[test]
    fn a_bridge_host_answers_on_its_port() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let p = l.local_addr().unwrap().port();
        let (steps, ok) = check("127.0.0.1", Some(p), Duration::from_millis(600));
        assert!(ok && steps.iter().any(|s| s.line.contains(&format!("port {p}, TCP {p}: the host game answers"))), "{steps:?}");
        let five: Vec<_> = steps.iter().filter(|s| s.line.starts_with("5.")).collect();
        assert_eq!(five.len(), 2, "another port: UDP and TCP: {five:?}");
    }

    #[test]
    fn a_flight_host_offers_its_session() {
        let s = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = s.local_addr().unwrap().port();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let h = std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            let (n, from) = s.recv_from(&mut buf).unwrap();
            assert_eq!(&buf[..n], &flight_probe_packet()[..]);
            assert_eq!(n, 24);
            assert_eq!(crc32(&buf[..20]).to_le_bytes(), buf[20..24], "the handshake's CRC tail");
            let mut r = vec![];
            for w in [0x424f_4250u32, 2, 0, 0] {
                r.extend_from_slice(&w.to_le_bytes());
            }
            r.extend_from_slice(b"Biggin Hill\0\0\0");
            s.send_to(&r, from).unwrap();
        });
        assert_eq!(ask(Probe::FlightUdp, SocketAddr::from(([127, 0, 0, 1], port)), WAIT), Answer::Game("Biggin Hill".into()));
        h.join().unwrap();
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn a_racing_port_where_nothing_listens() {
        let free = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(ask(Probe::PlainUdp, SocketAddr::from(([127, 0, 0, 1], free)), Duration::from_millis(800)), Answer::Closed);
    }

    #[test]
    fn a_name_that_stands_for_nothing() {
        let (steps, ok) = check("no-such-pc-netcheck.invalid", None, Duration::from_millis(300));
        assert!(!ok && steps.last().unwrap().line.starts_with("2. Name:"), "{steps:?}");
    }

    #[test]
    fn the_address_typed_with_its_port() {
        assert_eq!(split("192.168.1.14:47070"), ("192.168.1.14".into(), Some(47070)));
        assert_eq!(split("my-desk"), ("my-desk".into(), None));
        assert!(run(&[]) == 2 && run(&["x".into(), "notaport".into()]) == 2);
    }
}
