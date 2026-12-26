// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct Fake {
    pub base_url: String,
    pub log: Arc<Mutex<Vec<(String, Value)>>>,
}

pub fn serve<F>(handler: F) -> Fake
where
    F: Fn(&str, &Value, usize) -> (u16, Value) + Send + Sync + 'static,
{
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let log: Arc<Mutex<Vec<(String, Value)>>> = Arc::default();
    let h = Arc::new(handler);
    let lg = log.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let (h, lg) = (h.clone(), lg.clone());
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                let head_end = loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        break p + 4;
                    }
                };
                let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
                let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
                let len = head
                    .lines()
                    .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                    .unwrap_or(0);
                while buf.len() < head_end + len {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                }
                let body: Value = serde_json::from_slice(&buf[head_end..]).unwrap_or(Value::Null);
                let idx = {
                    let mut g = lg.lock().unwrap();
                    g.push((path.clone(), body.clone()));
                    g.iter().filter(|(p, _)| p.ends_with("chat/completions")).count().saturating_sub(1)
                };
                let (status, out) = h(&path, &body, idx);
                let text = out.to_string();
                let _ = write!(
                    s,
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
            });
        }
    });
    Fake { base_url: format!("http://127.0.0.1:{port}/v1"), log }
}

pub fn models(ids: &[&str]) -> Value {
    json!({"object":"list","data": ids.iter().map(|i| json!({"id":i})).collect::<Vec<_>>()})
}

pub fn reply(content: &str) -> Value {
    json!({"choices":[{"message":{"role":"assistant","content":content,"reasoning":"hidden thoughts"}}]})
}

pub fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
