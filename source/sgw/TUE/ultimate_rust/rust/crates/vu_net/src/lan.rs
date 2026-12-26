// SPDX-License-Identifier: MPL-2.0

use iq_sgwplay::beacon::{self, Beacon};
use serde_json::{json, Map, Value};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub fn discover_port() -> u16 {
    std::env::var("VU_DISCOVER_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(beacon::PORT)
}

pub fn start_beacon(game: &str, name: &str, port: u16, build: &str, free: usize, joined: Arc<AtomicUsize>, colours: Arc<Mutex<Vec<String>>>, locked: bool) -> std::io::Result<Beacon> {
    let build = build.to_string();
    let info: Box<dyn Fn() -> Map<String, Value> + Send> = Box::new(move || {
        let mut m = Map::new();
        m.insert("joined".into(), json!(joined.load(Ordering::Relaxed)));
        m.insert("build".into(), json!(build));
        m.insert("release".into(), json!(build));
        m.insert("title".into(), json!("Ultimate"));
        if locked {
            m.insert("locked".into(), json!(true));
        }
        m.insert("free".into(), json!(free.saturating_sub(joined.load(Ordering::Relaxed))));
        m.insert("colours".into(), json!(colours.lock().map(|c| c.clone()).unwrap_or_default()));
        m
    });
    Beacon::start(game, name, port as i64, Some(info), beacon::broadcast_addresses(&[]), discover_port(), Duration::from_secs(1))
}

pub fn local_addresses() -> Vec<String> {
    let mut v: Vec<String> = vec![];
    if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
        if s.connect("192.0.2.1:9").is_ok() {
            if let Ok(a) = s.local_addr() {
                if !a.ip().is_unspecified() && !a.ip().is_loopback() {
                    v.push(a.ip().to_string());
                }
            }
        }
    }
    if let Ok(o) = std::process::Command::new("ip").args(["-4", "-o", "addr", "show"]).output() {
        for line in String::from_utf8_lossy(&o.stdout).lines() {
            if let Some(ip) = line.split_whitespace().skip_while(|w| *w != "inet").nth(1) {
                let ip = ip.split('/').next().unwrap_or("").to_string();
                if !ip.is_empty() && !ip.starts_with("127.") && !ip.starts_with("172.17.") && !v.contains(&ip) {
                    v.push(ip);
                }
            }
        }
    }
    v
}
