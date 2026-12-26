// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

pub const EVERY: Duration = Duration::from_secs(5);
pub const PROBE: Duration = Duration::from_millis(300);

#[derive(Clone, Debug, PartialEq)]
pub struct Peer {
    pub host: String,
    pub dns: String,
    pub addr: String,
    pub online: bool,
}

pub fn parse_status(json: &str) -> Vec<Peer> {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return vec![] };
    if v.get("BackendState").and_then(Value::as_str).is_some_and(|s| s != "Running") {
        return vec![];
    }
    let Some(peers) = v.get("Peer").and_then(Value::as_object) else { return vec![] };
    let mut out: Vec<Peer> = peers
        .values()
        .filter_map(|p| {
            let addr = p.get("TailscaleIPs")?.as_array()?.iter().filter_map(Value::as_str).find(|a| a.parse::<std::net::Ipv4Addr>().is_ok())?.to_string();
            let s = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            Some(Peer { host: s("HostName"), dns: s("DNSName").trim_end_matches('.').to_string(), addr, online: p.get("Online").and_then(Value::as_bool).unwrap_or(false) })
        })
        .collect();
    out.sort_by(|a, b| a.host.cmp(&b.host).then(a.addr.cmp(&b.addr)));
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelfInfo {
    pub host: String,
    pub dns: String,
    pub addr: String,
}

impl SelfInfo {
    pub fn name(&self) -> String {
        if !self.host.is_empty() {
            self.host.clone()
        } else {
            self.dns.split('.').next().unwrap_or("").to_string()
        }
    }

    pub fn tell(&self) -> String {
        let n = self.name();
        if n.is_empty() || n == self.addr { self.addr.clone() } else { format!("{n} (or {})", self.addr) }
    }
}

pub fn parse_self(json: &str) -> Option<SelfInfo> {
    let v = serde_json::from_str::<Value>(json).ok()?;
    if v.get("BackendState").and_then(Value::as_str).is_some_and(|s| s != "Running") {
        return None;
    }
    let me = v.get("Self")?;
    let addr = me.get("TailscaleIPs")?.as_array()?.iter().filter_map(Value::as_str).find(|a| a.parse::<std::net::Ipv4Addr>().is_ok())?.to_string();
    let s = |k: &str| me.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Some(SelfInfo { host: s("HostName"), dns: s("DNSName").trim_end_matches('.').to_string(), addr })
}

pub fn self_info() -> Option<SelfInfo> {
    status_json().and_then(|j| parse_self(&j))
}

pub fn status_json() -> Option<String> {
    if let Ok(f) = std::env::var("SGW_TAILSCALE_STATUS") {
        return if f == "none" { None } else { std::fs::read_to_string(f).ok() };
    }
    let mut cmd = Command::new("tailscale");
    cmd.args(["status", "--json"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().ok()?;
    let t0 = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) if st.success() => break,
            Ok(Some(_)) | Err(_) => return None,
            Ok(None) if t0.elapsed() > Duration::from_secs(2) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    let mut s = String::new();
    std::io::Read::read_to_string(child.stdout.as_mut()?, &mut s).ok()?;
    Some(s)
}

pub fn answers(addr: &str, port: i64) -> bool {
    let Ok(a) = format!("{addr}:{port}").parse::<SocketAddr>() else { return false };
    TcpStream::connect_timeout(&a, PROBE).is_ok()
}

pub fn hosts(status: &str, port: i64, probe: &(dyn Fn(&str, i64) -> bool + Sync)) -> Vec<Peer> {
    let online: Vec<Peer> = parse_status(status).into_iter().filter(|p| p.online).collect();
    std::thread::scope(|s| {
        let jobs: Vec<_> = online.iter().map(|p| s.spawn(move || probe(&p.addr, port))).collect();
        jobs.into_iter().zip(online.iter()).filter_map(|(j, p)| j.join().unwrap_or(false).then(|| p.clone())).collect()
    })
}

pub struct Finder {
    rx: Receiver<Vec<Peer>>,
    stop: Arc<AtomicBool>,
}

impl Finder {
    pub fn start(port: i64) -> Finder {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let halt = stop.clone();
        std::thread::spawn(move || {
            while !halt.load(Ordering::Relaxed) {
                let found = status_json().map(|j| hosts(&j, port, &answers)).unwrap_or_default();
                if tx.send(found).is_err() {
                    break;
                }
                let t0 = std::time::Instant::now();
                while t0.elapsed() < EVERY && !halt.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        });
        Finder { rx, stop }
    }

    pub fn poll(&self) -> Option<Vec<Peer>> {
        self.rx.try_iter().last()
    }
}

impl Drop for Finder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUS: &str = r#"{
      "BackendState": "Running",
      "Self": {"HostName": "this-pc", "TailscaleIPs": ["100.64.0.1"], "Online": true},
      "Peer": {
        "nodekey:a": {"HostName": "laptop", "DNSName": "laptop.tail1234.ts.net.", "TailscaleIPs": ["100.101.102.103", "fd7a:115c:a1e0::1"], "Online": true},
        "nodekey:b": {"HostName": "phone", "DNSName": "phone.tail1234.ts.net.", "TailscaleIPs": ["100.80.1.2"], "Online": false},
        "nodekey:c": {"HostName": "den", "DNSName": "", "TailscaleIPs": ["100.99.0.7"], "Online": true}
      }
    }"#;

    #[test]
    fn peers_come_from_the_status_without_this_computer() {
        let p = parse_status(STATUS);
        assert_eq!(p.iter().map(|x| x.host.as_str()).collect::<Vec<_>>(), ["den", "laptop", "phone"]);
        let l = &p[1];
        assert_eq!((l.dns.as_str(), l.addr.as_str(), l.online), ("laptop.tail1234.ts.net", "100.101.102.103", true));
    }

    #[test]
    fn this_computer_is_read_from_self() {
        let me = parse_self(STATUS).unwrap();
        assert_eq!((me.host.as_str(), me.addr.as_str()), ("this-pc", "100.64.0.1"));
        assert_eq!(me.tell(), "this-pc (or 100.64.0.1)");
        assert!(parse_self(r#"{"BackendState": "Stopped", "Self": {"TailscaleIPs": ["100.64.0.1"]}}"#).is_none());
        let bare = SelfInfo { addr: "100.64.0.9".into(), ..Default::default() };
        assert_eq!(bare.tell(), "100.64.0.9");
    }

    #[test]
    fn a_stopped_tailscale_or_junk_gives_no_peers() {
        assert!(parse_status(r#"{"BackendState": "Stopped", "Peer": {}}"#).is_empty());
        assert!(parse_status("not json").is_empty());
    }

    #[test]
    fn hosts_are_the_online_peers_whose_port_answers() {
        let probe = |addr: &str, port: i64| addr == "100.101.102.103" && port == 7778;
        let h = hosts(STATUS, 7778, &probe);
        assert_eq!(h.iter().map(|p| p.host.as_str()).collect::<Vec<_>>(), ["laptop"]);
        assert!(hosts(STATUS, 7779, &probe).is_empty());
    }

    #[test]
    fn a_port_with_nothing_on_it_does_not_answer() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port() as i64;
        assert!(answers("127.0.0.1", port));
        drop(l);
        assert!(!answers("127.0.0.1", port));
        assert!(!answers("not an address", 1));
    }
}
