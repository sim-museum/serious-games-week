// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::json::dumps;
use serde_json::{Map, Value, json};
use std::net::UdpSocket;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const PORT: u16 = 47071;

pub fn message(game: &str, name: &str, port: i64, info: Option<&dyn Fn() -> Map<String, Value>>) -> Vec<u8> {
    let mut msg = Map::new();
    msg.insert("game".into(), json!(game));
    msg.insert("name".into(), json!(name));
    msg.insert("port".into(), json!(port));
    msg.insert("joined".into(), json!(0));
    msg.insert("sgw".into(), json!(1));
    msg.insert("release".into(), json!(iq_common::release::version()));
    if let Some(f) = info {
        for (k, v) in f() {
            msg.insert(k, v);
        }
    }
    dumps(&Value::Object(msg), None).into_bytes()
}

pub fn broadcast_addresses(extra: &[String]) -> Vec<String> {
    let mut d: Vec<String> = vec!["255.255.255.255".into(), "127.0.0.1".into()];
    d.extend(local_broadcasts());
    d.extend(extra.iter().cloned());
    d.sort();
    d.dedup();
    d
}

pub fn local_broadcasts() -> Vec<String> {
    #[cfg(windows)]
    {
        crate::winsock::local_broadcasts()
    }
    #[cfg(target_vendor = "apple")]
    {
        broadcasts_from(&crate::ifaddrs::ip_addr_lines())
    }
    #[cfg(not(any(windows, target_vendor = "apple")))]
    {
        let text = std::process::Command::new("ip").args(["-4", "-o", "addr", "show", "up"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        broadcasts_from(&text)
    }
}

pub fn broadcasts_from(text: &str) -> Vec<String> {
    let mut out = vec![];
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.get(1).is_some_and(|n| n.trim_end_matches(':') == "lo") { continue; }
        if let Some(i) = f.iter().position(|w| *w == "brd") {
            if let Some(b) = f.get(i + 1).filter(|b| b.parse::<std::net::Ipv4Addr>().is_ok()) { out.push(b.to_string()); }
        }
    }
    out
}

#[cfg(test)]
mod brd_tests {
    #[test]
    fn each_network_gets_its_own_broadcast() {
        let t = "1: lo    inet 127.0.0.1/8 scope host lo\\\n2: eno1    inet 192.168.1.207/24 brd 192.168.1.255 scope global eno1\n3: tun0    inet 10.8.0.2/32 scope global tun0\n4: wlp2s0    inet 10.0.0.5/24 brd 10.0.0.255 scope global wlp2s0\n";
        assert_eq!(super::broadcasts_from(t), ["192.168.1.255", "10.0.0.255"]);
        let all = super::broadcast_addresses(&[]);
        assert!(all.contains(&"255.255.255.255".to_string()) && all.contains(&"127.0.0.1".to_string()));
    }
}

pub struct Beacon {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Beacon {
    pub fn start(game: &str, name: &str, port: i64, info: Option<Box<dyn Fn() -> Map<String, Value> + Send>>, dests: Vec<String>, dest_port: u16, every: Duration) -> std::io::Result<Beacon> {
        let sock = UdpSocket::bind("0.0.0.0:0")?;
        sock.set_broadcast(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let (flag, game, name) = (stop.clone(), game.to_string(), name.to_string());
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                let f = info.as_ref().map(|b| &**b as &dyn Fn() -> Map<String, Value>);
                let data = message(&game, &name, port, f);
                for d in &dests {
                    let _ = sock.send_to(&data, (d.as_str(), dest_port));
                }
                let mut waited = Duration::ZERO;
                while waited < every && !flag.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(10));
                    waited += Duration::from_millis(10);
                }
            }
        });
        Ok(Beacon { stop, thread: Some(thread) })
    }

    pub fn running(&self) -> bool {
        !self.stop.load(Ordering::Relaxed)
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Beacon {
    fn drop(&mut self) {
        self.stop();
    }
}
