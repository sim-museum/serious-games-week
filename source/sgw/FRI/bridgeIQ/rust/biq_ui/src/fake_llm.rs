// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub struct Stub {
    pub base_url: String,
    pub prompts: Arc<Mutex<Vec<String>>>,
    pub chats: Arc<AtomicUsize>,
}

pub fn serve(replies: Vec<String>, delay_ms: u64) -> Stub {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind stub server");
    let port = l.local_addr().expect("addr").port();
    let prompts = Arc::new(Mutex::new(Vec::new()));
    let chats = Arc::new(AtomicUsize::new(0));
    let (p2, c2) = (prompts.clone(), chats.clone());
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let (replies, prompts, chats) = (replies.clone(), p2.clone(), c2.clone());
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 8192];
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
                let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).unwrap_or(0);
                while buf.len() < head_end + len {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                }
                let body = if path.ends_with("chat/completions") {
                    let req: serde_json::Value = serde_json::from_slice(&buf[head_end..]).unwrap_or_default();
                    let last = req["messages"].as_array().and_then(|m| m.last()).and_then(|m| m["content"].as_str()).unwrap_or("").to_string();
                    prompts.lock().unwrap().push(last);
                    let n = chats.fetch_add(1, Ordering::SeqCst);
                    if delay_ms > 0 {
                        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
                    }
                    let answer = replies.get(n).or(replies.last()).cloned().unwrap_or_default();
                    serde_json::json!({"choices":[{"message":{"role":"assistant","content":answer},"finish_reason":"stop"}]})
                } else {
                    serde_json::json!({"object":"list","data":[{"id":"stub-model"}]})
                };
                let text = body.to_string();
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len());
            });
        }
    });
    Stub { base_url: format!("http://127.0.0.1:{port}/v1"), prompts, chats }
}

pub const DEAD_URL: &str = "http://127.0.0.1:9/v1";

pub fn test_config(base_url: &str) -> iq_llm::Config {
    assert!(!base_url.contains("11435"), "a test must never point at the real model server");
    iq_llm::Config { base_url: base_url.to_string(), keep_warm: false, timeout_secs: 20, ..iq_llm::Config::default() }
}
