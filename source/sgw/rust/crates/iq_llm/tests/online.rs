// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::{Backend, Client, Config, KeepWarm, LlmError, Message};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
struct Seen {
    path: String,
    headers: Vec<(String, String)>,
    body: Value,
}
impl Seen {
    fn header(&self, k: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
    }
}

fn serve<F>(handler: F) -> (String, Arc<Mutex<Vec<Seen>>>)
where
    F: Fn(usize) -> (u16, Vec<(&'static str, &'static str)>, Value) + Send + Sync + 'static,
{
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let log: Arc<Mutex<Vec<Seen>>> = Arc::default();
    let (h, lg) = (Arc::new(handler), log.clone());
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let (h, lg) = (h.clone(), lg.clone());
            std::thread::spawn(move || {
                let (mut buf, mut tmp) = (Vec::new(), [0u8; 4096]);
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
                let headers: Vec<(String, String)> = head
                    .lines()
                    .skip(1)
                    .filter_map(|l| l.split_once(':').map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string())))
                    .collect();
                let len = headers.iter().find(|(k, _)| k == "content-length").map(|(_, v)| v.parse().unwrap()).unwrap_or(0);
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
                    g.push(Seen { path, headers, body });
                    g.len() - 1
                };
                let (status, extra, reply) = h(idx);
                let text = reply.to_string();
                let mut out = format!(
                    "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n",
                    text.len()
                );
                for (k, v) in extra {
                    out.push_str(&format!("{k}: {v}\r\n"));
                }
                out.push_str("\r\n");
                out.push_str(&text);
                let _ = s.write_all(out.as_bytes());
            });
        }
    });
    (url, log)
}

fn ok_reply(text: &str) -> Value {
    json!({"type": "message", "role": "assistant", "model": "m", "stop_reason": "end_turn",
        "content": [{"type": "thinking", "thinking": "", "signature": "x"}, {"type": "text", "text": text}]})
}

fn key_dir(key: Option<&str>) -> PathBuf {
    let d = std::env::temp_dir().join(format!("iq_llm_online_{}_{}", std::process::id(), rand_tag()));
    std::fs::create_dir_all(&d).unwrap();
    if let Some(k) = key {
        std::fs::write(d.join("online_api_key"), format!("{k}\n")).unwrap();
    }
    d
}

fn rand_tag() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
}

fn cfg(url: &str, key: Option<&str>) -> Config {
    Config {
        backend: Backend::Online,
        online_url: url.into(),
        key_dir: Some(key_dir(key)),
        key_env: None,
        timeout_secs: 10,
        ..Config::default()
    }
}

#[test]
fn request_shape_and_text_only() {
    let (url, log) = serve(|_| (200, vec![], ok_reply("  The move was fine.  ")));
    let c = Client::new(cfg(&url, Some("test-key-1")));
    let out = c.chat(&[Message::system("You coach."), Message::user("Analyse e4.")]).unwrap();
    assert_eq!(out, "The move was fine.");
    assert_eq!(c.writer(), "online model");
    let seen = log.lock().unwrap()[0].clone();
    assert_eq!(seen.path, "/v1/messages");
    assert_eq!(seen.header("x-api-key"), Some("test-key-1"));
    assert_eq!(seen.header("anthropic-version"), Some("2026-10-21"));
    assert_eq!(seen.header("anthropic-beta"), Some("server-side-fallback-2026-07-01"));
    assert!(seen.header("authorization").is_none());
    let b = &seen.body;
    assert_eq!(b["model"], "claude-opus-5-5");
    assert_eq!(b["max_tokens"], 16000);
    assert_eq!(b["output_config"]["effort"], "high");
    assert_eq!(b["fallbacks"], "default");
    assert_eq!(b["system"], "You coach.");
    assert_eq!(b["messages"], json!([{"role": "user", "content": "Analyse e4."}]));
    for absent in ["temperature", "top_p", "thinking", "response_format", "stream", "reasoning_effort"] {
        assert!(b.get(absent).is_none(), "{absent} must not be sent");
    }
}

#[test]
fn ask_json_validates_and_retries_without_prefill() {
    let (url, log) = serve(|i| (200, vec![], ok_reply(if i == 0 { "{\"score\": \"high\"}" } else { "{\"score\": 3}" })));
    let c = Client::new(cfg(&url, Some("k")));
    let schema = json!({"type": "object", "properties": {"score": {"type": "integer"}}, "required": ["score"]});
    let v = c.ask_json(&iq_llm::Request::new("Rate it.", schema)).unwrap();
    assert_eq!(v["score"], 3);
    let log = log.lock().unwrap();
    assert_eq!(log.len(), 2);
    let msgs = log[1].body["messages"].as_array().unwrap();
    assert_eq!(msgs.last().unwrap()["role"], "user", "the last turn is the user's: no prefill");
}

#[test]
fn refusal_truncation_and_fallback() {
    let (url, _) = serve(|_| (200, vec![], json!({"stop_reason": "refusal", "content": []})));
    assert_eq!(Client::new(cfg(&url, Some("k"))).chat(&[Message::user("x")]), Err(LlmError::Refused));
    let (url, _) = serve(|_| (200, vec![], json!({"stop_reason": "max_tokens", "content": [{"type": "text", "text": "half"}]})));
    assert_eq!(Client::new(cfg(&url, Some("k"))).chat(&[Message::user("x")]), Err(LlmError::Truncated));
    let (url, _) = serve(|_| {
        (200, vec![], json!({"stop_reason": "end_turn", "content": [
            {"type": "fallback", "from": {"model": "a"}, "to": {"model": "b"}}, {"type": "text", "text": "ok"}]}))
    });
    let c = Client::new(cfg(&url, Some("k")));
    assert_eq!(c.chat(&[Message::user("x")]).unwrap(), "ok");
    assert_eq!(c.writer(), "online model (fallback)");
}

#[test]
fn retries_busy_then_answers_and_honours_retry_after() {
    let (url, log) = serve(|i| match i {
        0 => (529, vec![], json!({"type": "error", "error": {"type": "overloaded_error", "message": "busy"}})),
        1 => (429, vec![("retry-after", "0")], json!({"type": "error", "error": {"type": "rate_limit_error", "message": "slow"}})),
        _ => (200, vec![], ok_reply("done")),
    });
    let t = std::time::Instant::now();
    assert_eq!(Client::new(cfg(&url, Some("k"))).chat(&[Message::user("x")]).unwrap(), "done");
    assert_eq!(log.lock().unwrap().len(), 3);
    let s = t.elapsed().as_secs_f64();
    assert!((1.5..5.0).contains(&s), "2 s backoff after 529, none after retry-after 0: {s}");
}

#[test]
fn errors_in_plain_words_and_no_retry_where_useless() {
    let (url, log) = serve(|_| (401, vec![], json!({"type": "error", "error": {"type": "authentication_error", "message": "bad"}})));
    assert_eq!(Client::new(cfg(&url, Some("k"))).chat(&[Message::user("x")]), Err(LlmError::KeyRejected));
    assert_eq!(log.lock().unwrap().len(), 1);
    let (url, log) = serve(|_| (429, vec![], json!({"type": "error", "error": {"type": "rate_limit_error", "message": "spend limit"}})));
    let e = Client::new(cfg(&url, Some("k"))).chat(&[Message::user("x")]).unwrap_err();
    assert_eq!(e, LlmError::Limit("spend limit".into()));
    assert_eq!(log.lock().unwrap().len(), 1, "a 429 without retry-after is not retried");
    let (url, _) = serve(|_| (400, vec![], json!({"type": "error", "error": {"type": "invalid_request_error", "message": "nope"}})));
    assert_eq!(Client::new(cfg(&url, Some("k"))).chat(&[Message::user("x")]), Err(LlmError::Http { status: 400, body: "nope".into() }));
}

#[test]
fn no_key_says_so_and_sends_nothing() {
    let (url, log) = serve(|_| (200, vec![], ok_reply("x")));
    let c = Client::new(cfg(&url, None));
    let e = c.chat(&[Message::user("x")]).unwrap_err();
    assert_eq!(e, LlmError::NoKey);
    assert!(e.to_string().contains("No online model key"));
    assert!(e.to_string().contains("choose Local or None"), "{e}");
    assert!(log.lock().unwrap().is_empty());
    let st = c.status();
    assert!(!st.reachable);
    assert!(st.error.unwrap().contains("No online model key"));
}

#[test]
fn setting_file_env_override_and_default() {
    let home = key_dir(None);
    let h = home.to_str().unwrap().to_string();
    let load = |extra: &[(&str, &str)]| {
        let mut kv: Vec<(String, String)> = vec![("HOME".into(), h.clone())];
        kv.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        Config::load_with(move |k| kv.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()))
    };
    assert_eq!(load(&[]).backend, Backend::Online, "online by default (PO 12-04)");
    std::fs::create_dir_all(home.join(".config/sgw")).unwrap();
    std::fs::write(home.join(".config/sgw/analysis.toml"), "model = \"local\"\n").unwrap();
    assert_eq!(load(&[]).backend, Backend::Local);
    assert_eq!(load(&[("SGW_LLM", "online")]).backend, Backend::Online);
    let c = load(&[("SGW_LLM_ONLINE_URL", "https://elsewhere.example")]);
    assert_eq!(c.online_url, "https://api.anthropic.com", "the key never goes to another host");
    let c = load(&[("SGW_LLM_ONLINE_URL", "http://127.0.0.1:9")]);
    assert_eq!(c.online_url, "http://127.0.0.1:9");
    assert_eq!(c.key_dir.as_deref(), Some(home.join(".config/sgw").as_path()));
    assert!(!format!("{c:?}").contains("key="), "Config holds no key");
}

#[test]
fn online_needs_no_local_warmup() {
    let c = Config { backend: Backend::Online, keep_warm: true, ..Config::default() };
    assert!(KeepWarm::start(&c, "test").is_none());
}

#[test]
fn plain_error_names_the_model_asked() {
    let on = Config { backend: Backend::Online, ..Config::default() };
    let off = Config::default();
    assert_eq!(on.plain_error(&LlmError::Timeout), "The online model did not answer in time.");
    assert!(off.plain_error(&LlmError::Timeout).starts_with("The local language model at http://127.0.0.1:11435/v1"));
    assert!(on.plain_error(&LlmError::NoKey).starts_with("No online model key"));
    assert_eq!(on.plain_error(&LlmError::Refused), "The online model declined to analyse this.");
    assert!(!on.plain_error(&LlmError::Unreachable("dns error: api host".into())).contains("dns"));
}
