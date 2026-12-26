// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;
use std::net::UdpSocket;
use std::process::Command;
use std::time::{Duration, Instant};

use crate::beacon::PORT;

pub const FORGET: Duration = Duration::from_secs(4);

#[derive(Clone, Debug)]
pub struct FoundGame {
    pub address: String,
    pub port: i64,
    pub game: String,
    pub name: String,
    pub title: String,
    pub joined: Option<i64>,
    pub free: Option<i64>,
    pub seen: Instant,
    pub colours: Vec<String>,
    pub release: Option<String>,
    pub locked: bool,
}

impl FoundGame {
    pub fn release_problem(&self) -> Option<String> {
        let theirs = self.release.as_deref()?;
        iq_common::release::check_host(&iq_common::release::version(), Some(theirs), &self.address).err()
    }

    pub fn line(&self) -> String {
        let mut parts = vec![if !self.title.is_empty() {
            self.title.clone()
        } else if !self.name.is_empty() {
            self.name.clone()
        } else {
            "a game".to_string()
        }];
        parts.push(format!("hosted by {}", if self.name.is_empty() { "?" } else { &self.name }));
        if self.locked {
            parts.push("needs a password".to_string());
        }
        if let Some(f) = self.free {
            parts.push(if f <= 0 { "full".to_string() } else { format!("{} seat{} free", f, if f == 1 { "" } else { "s" }) });
        }
        if self.release_problem().is_some() {
            parts.push(match self.release.as_deref().map(str::trim) {
                Some("") | None => "another release".to_string(),
                Some(v) if iq_common::release::is_dev(v) => "another release: a developer build".to_string(),
                Some(v) => format!("another release: {v}"),
            });
        }
        parts.push(format!("{}:{}", self.address, self.port));
        parts.join(" · ")
    }
}

#[cfg(windows)]
pub fn shared_bind(port: u16) -> std::io::Result<UdpSocket> {
    crate::winsock::shared_bind(port)
}

#[cfg(unix)]
pub fn shared_bind(port: u16) -> std::io::Result<UdpSocket> {
    use std::os::fd::FromRawFd;
    unsafe {
        #[cfg(not(target_vendor = "apple"))]
        let fd = libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0);
        #[cfg(target_vendor = "apple")]
        let fd = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        #[cfg(target_vendor = "apple")]
        libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
        let one: libc::c_int = 1;
        for opt in [libc::SO_REUSEADDR, libc::SO_REUSEPORT] {
            if libc::setsockopt(fd, libc::SOL_SOCKET, opt, &one as *const _ as *const libc::c_void, std::mem::size_of::<libc::c_int>() as libc::socklen_t) < 0 {
                let e = std::io::Error::last_os_error();
                libc::close(fd);
                return Err(e);
            }
        }
        let mut addr: libc::sockaddr_in = std::mem::zeroed();
        addr.sin_family = libc::AF_INET as libc::sa_family_t;
        #[cfg(target_vendor = "apple")]
        {
            addr.sin_len = std::mem::size_of::<libc::sockaddr_in>() as u8;
        }
        addr.sin_port = port.to_be();
        addr.sin_addr.s_addr = 0;
        if libc::bind(fd, &addr as *const _ as *const libc::sockaddr, std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t) < 0 {
            let e = std::io::Error::last_os_error();
            libc::close(fd);
            return Err(e);
        }
        Ok(UdpSocket::from_raw_fd(fd))
    }
}

pub struct Browser {
    game: Option<String>,
    sock: Option<UdpSocket>,
    pub error: String,
    found: Vec<FoundGame>,
    tailscale: Option<crate::tailscale::Finder>,
    ts_hosts: Vec<crate::tailscale::Peer>,
    ts_port: i64,
}

impl Browser {
    pub fn new(game: Option<&str>) -> Browser {
        let (sock, error) = match shared_bind(PORT).and_then(|s| s.set_nonblocking(true).map(|_| s)) {
            Ok(s) => (Some(s), String::new()),
            Err(e) => (None, format!("cannot listen on UDP port {PORT} ({e})")),
        };
        Browser { game: game.map(String::from), sock, error, found: vec![], tailscale: None, ts_hosts: vec![], ts_port: 0 }
    }

    pub fn on_port(game: Option<&str>, port: u16) -> Browser {
        let (sock, error) = match shared_bind(port).and_then(|s| s.set_nonblocking(true).map(|_| s)) {
            Ok(s) => (Some(s), String::new()),
            Err(e) => (None, format!("cannot listen on UDP port {port} ({e})")),
        };
        Browser { game: game.map(String::from), sock, error, found: vec![], tailscale: None, ts_hosts: vec![], ts_port: 0 }
    }

    pub fn with_tailscale(mut self, port: i64) -> Browser {
        self.tailscale = Some(crate::tailscale::Finder::start(port));
        self.ts_port = port;
        self
    }

    pub fn set_tailscale_hosts(&mut self, hosts: Vec<crate::tailscale::Peer>, port: i64) {
        self.ts_hosts = hosts;
        self.ts_port = port;
    }

    pub fn silent(game: Option<&str>) -> Browser {
        Browser { game: game.map(String::from), sock: None, error: String::new(), found: vec![], tailscale: None, ts_hosts: vec![], ts_port: 0 }
    }

    pub fn poll(&mut self, now: Instant) -> bool {
        let mut changed = false;
        let mut buf = vec![0u8; 65535];
        while let Some((n, from)) = self.sock.as_ref().and_then(|s| s.recv_from(&mut buf).ok()) {
            if let Some(g) = self.parse(&buf[..n], &from.ip().to_string(), now) {
                changed |= self.insert(g);
            }
        }
        if let Some(v) = self.tailscale.as_ref().and_then(|f| f.poll()) {
            self.ts_hosts = v;
        }
        for p in self.ts_hosts.clone() {
            let g = FoundGame { address: p.addr, port: self.ts_port, game: self.game.clone().unwrap_or_default(), name: p.host, title: "Tailscale".into(), joined: None, free: None, seen: now, colours: vec![], release: None, locked: false };
            changed |= self.insert(g);
        }
        changed |= self.expire(now);
        changed
    }

    pub fn parse(&self, data: &[u8], addr: &str, now: Instant) -> Option<FoundGame> {
        let v: Value = serde_json::from_slice(data).ok()?;
        let m = v.as_object()?;
        let game = m.get("game").and_then(Value::as_str).unwrap_or("").to_string();
        if self.game.as_deref().is_some_and(|g| g != game) {
            return None;
        }
        let port = m.get("port").and_then(Value::as_i64)?;
        let s = |k: &str| m.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let addr = addr.strip_prefix("::ffff:").unwrap_or(addr).to_string();
        Some(FoundGame { address: addr, port, game, name: s("name"), title: s("title"), joined: m.get("joined").and_then(Value::as_i64), free: m.get("free").and_then(Value::as_i64), seen: now, colours: m.get("colours").and_then(Value::as_array).map(|a| a.iter().filter_map(|c| c.as_str().map(str::to_string)).collect()).unwrap_or_default(), release: Some(s("release")), locked: m.get("locked").and_then(Value::as_bool).unwrap_or(false) })
    }

    pub fn insert(&mut self, g: FoundGame) -> bool {
        let same = |f: &FoundGame| f.game == g.game && f.address == g.address && f.port == g.port;
        let changed = match self.found.iter().position(same) {
            None => true,
            Some(i) => {
                let f = &self.found[i];
                f.name != g.name || f.joined != g.joined || f.free != g.free || f.title != g.title || f.locked != g.locked
            }
        };
        self.found.retain(|f| !same(f));
        self.found.push(g);
        if changed {
            self.collapse_self();
        }
        changed
    }

    fn collapse_self(&mut self) {
        let mine: Vec<String> = addresses().into_iter().map(|a| a.0).collect();
        let loops: Vec<FoundGame> = self.found.iter().filter(|f| f.address == "127.0.0.1").cloned().collect();
        for l in loops {
            if self.found.iter().any(|f| f.game == l.game && f.port == l.port && mine.contains(&f.address)) {
                self.found.retain(|f| !(f.address == "127.0.0.1" && f.game == l.game && f.port == l.port));
            }
        }
    }

    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.found.len();
        self.found.retain(|f| now.saturating_duration_since(f.seen) <= FORGET);
        before != self.found.len()
    }

    pub fn games(&self) -> Vec<FoundGame> {
        let mut v = self.found.clone();
        v.sort_by_key(|f| std::cmp::Reverse(f.seen));
        v
    }
}

pub fn classify(ip: &str, ifname: &str) -> String {
    let octets: Vec<u32> = ip.split('.').filter_map(|p| p.parse().ok()).collect();
    if octets.len() != 4 {
        return format!("other ({ifname})");
    }
    let virt = iq_lobby::addr::is_virtual(ifname);
    let tailscale = octets[0] == 100 && (64..128).contains(&octets[1]) && (!virt || ifname.starts_with("utun"));
    let private = octets[0] == 10 || (octets[0] == 172 && (16..32).contains(&octets[1])) || (octets[0] == 192 && octets[1] == 168);
    if tailscale || ifname.starts_with("tailscale") {
        "Tailscale".to_string()
    } else if private && !virt {
        "local network".to_string()
    } else {
        format!("other ({ifname})")
    }
}

pub fn addresses() -> Vec<(String, String)> {
    #[cfg(windows)]
    let text = crate::winsock::ip_addr_lines();
    #[cfg(target_vendor = "apple")]
    let text = crate::ifaddrs::ip_addr_lines();
    #[cfg(not(any(windows, target_vendor = "apple")))]
    let text = Command::new("ip").args(["-4", "-o", "addr", "show", "up"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    addresses_from(&text)
}

pub fn room_addresses() -> Vec<(String, String)> {
    with_tailscale_name(addresses(), crate::tailscale::self_info())
}

pub fn with_tailscale_name(mut addrs: Vec<(String, String)>, me: Option<crate::tailscale::SelfInfo>) -> Vec<(String, String)> {
    if let Some(me) = me {
        if !addrs.iter().any(|(a, _)| *a == me.addr) {
            addrs.insert(0, (me.addr.clone(), "Tailscale".into()));
        }
        let n = me.name();
        if !n.is_empty() {
            let at = addrs.iter().position(|(a, _)| *a == me.addr).unwrap_or(0);
            addrs.insert(at, (n, "Tailscale name".into()));
        }
    }
    addrs
}

pub use iq_lobby::addr::{addr_kind, share_lines, AddrKind};

pub fn addresses_from(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 4 || f[2] != "inet" {
            continue;
        }
        let name = f[1].trim_end_matches(':');
        let ip = f[3].split('/').next().unwrap_or("");
        if name == "lo" || ip.starts_with("127.") {
            continue;
        }
        out.push((ip.to_string(), classify(ip, name)));
    }
    let rank = |w: &str| match w {
        "Tailscale" => 0,
        "local network" => 1,
        _ => 2,
    };
    out.sort_by_key(|(_, w)| rank(w));
    out
}

#[cfg(test)]
mod share_tests {
    use super::*;

    #[test]
    fn the_tailscale_name_comes_before_its_address() {
        let me = crate::tailscale::SelfInfo { host: "my-desk".into(), dns: String::new(), addr: "100.101.102.103".into() };
        let a = with_tailscale_name(vec![("192.168.1.5".into(), "local network".into())], Some(me.clone()));
        assert_eq!(a, [("my-desk".to_string(), "Tailscale name".to_string()), ("100.101.102.103".into(), "Tailscale".into()), ("192.168.1.5".into(), "local network".into())]);
        assert_eq!(with_tailscale_name(vec![("100.101.102.103".into(), "Tailscale".into())], Some(me)).len(), 2);
        assert!(with_tailscale_name(vec![], None).is_empty());
    }

    #[test]
    fn both_addresses_are_shared_labelled() {
        let me = crate::tailscale::SelfInfo { host: "my-desk".into(), dns: String::new(), addr: "100.101.102.103".into() };
        let a = with_tailscale_name(vec![("192.168.1.14".into(), "local network".into())], Some(me));
        assert_eq!(share_lines(&a, None, ""), ["On this local network: 192.168.1.14", "Over Tailscale: 100.101.102.103 (my-desk)"]);
        assert_eq!(share_lines(&a, None, ":47070"), ["On this local network: 192.168.1.14:47070", "Over Tailscale: 100.101.102.103:47070 (my-desk)"]);
        let plain = addresses_from("2: eno1    inet 192.168.1.14/24 brd 192.168.1.255 scope global\n3: tailscale0    inet 100.88.10.20/32 scope global\n4: wg0    inet 10.8.0.2/24 scope global");
        assert_eq!(share_lines(&plain, Some("box"), ""), ["On this local network: 192.168.1.14", "Over Tailscale: 100.88.10.20 (box)"], "(PO 12-20: a VPN's adapter is not offered)");
        assert_eq!(share_lines(&plain[..1], None, ""), ["Over Tailscale: 100.88.10.20"], "(Tailscale first in the list)");
        assert!(share_lines(&[], None, "").is_empty());
    }

    #[test]
    fn a_vpn_adapter_is_not_offered_to_the_joiners() {
        let a = addresses_from("2: eno1    inet 192.168.1.14/24 brd 192.168.1.255 scope global\n3: tailscale0    inet 100.101.102.103/32 scope global\n4: proton0    inet 10.2.0.2/32 scope global\n5: docker0    inet 172.17.0.1/16 scope global\n6: wg1    inet 100.80.0.2/32 scope global\n7: utun3    inet 100.90.1.2/32 scope global");
        assert_eq!(classify("10.2.0.2", "proton0"), "other (proton0)");
        assert_eq!(classify("100.80.0.2", "wg1"), "other (wg1)");
        assert_eq!(classify("100.90.1.2", "utun3"), "Tailscale");
        assert_eq!(classify("192.168.56.1", "virtual-ethernet-3"), "other (virtual-ethernet-3)");
        let l = share_lines(&a, Some("d"), ":47700");
        assert_eq!(l, ["On this local network: 192.168.1.14:47700", "Over Tailscale: 100.101.102.103:47700 (d)", "Over Tailscale: 100.90.1.2:47700 (d)"]);
        assert!(l.iter().all(|x| !x.contains("proton") && !x.contains("10.2.0.2") && !x.contains("172.17.")), "{l:?}");
    }

    #[test]
    fn two_listeners_share_one_port() {
        let probe = UdpSocket::bind("0.0.0.0:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let a = shared_bind(port).expect("first listener");
        let b = shared_bind(port).expect("second listener");
        drop((a, b));
    }

    #[test]
    fn a_full_game_is_listed_full() {
        let g = |free| FoundGame { address: "192.0.2.20".into(), port: 47700, game: "racer".into(), name: "Ann".into(), title: "Sim Racing".into(), joined: Some(1), free, seen: Instant::now(), colours: vec![], release: None, locked: false };
        assert_eq!(g(Some(0)).line(), "Sim Racing · hosted by Ann · full · 192.0.2.20:47700");
        assert_eq!(g(Some(2)).line(), "Sim Racing · hosted by Ann · 2 seats free · 192.0.2.20:47700");
    }
}
