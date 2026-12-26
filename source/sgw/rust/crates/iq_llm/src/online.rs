// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::client::{LlmError, Message, Result};
use crate::config::Config;
use serde_json::{json, Value};
use std::time::Duration;

pub const MODEL: &str = "claude-opus-5-5";
pub const API_VERSION: &str = "2026-10-21";
pub const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
pub const MAX_TOKENS: u32 = 16000;
pub const EFFORT: &str = "high";
pub const TRIES: u32 = 3;

pub fn request_body(messages: &[Message]) -> Value {
    let system: Vec<&str> = messages.iter().filter(|m| m.role == "system").map(|m| m.content.as_str()).collect();
    let turns: Vec<Value> = messages
        .iter()
        .filter(|m| m.role != "system")
        .map(|m| json!({"role": if m.role == "assistant" { "assistant" } else { "user" }, "content": m.content}))
        .collect();
    let mut body = json!({
        "model": MODEL,
        "max_tokens": MAX_TOKENS,
        "messages": turns,
        "output_config": {"effort": EFFORT},
        "fallbacks": "default",
    });
    if !system.is_empty() {
        body["system"] = json!(system.join("\n\n"));
    }
    body
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub text: String,
    pub fallback: bool,
}

pub fn parse_reply(v: &Value) -> Result<Reply> {
    match v["stop_reason"].as_str() {
        Some("refusal") => return Err(LlmError::Refused),
        Some("max_tokens") => return Err(LlmError::Truncated),
        _ => {}
    }
    let blocks = v["content"].as_array().ok_or_else(|| LlmError::BadReply("the reply has no content".into()))?;
    let text: Vec<&str> =
        blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect();
    let text = text.join("").trim().to_string();
    if text.is_empty() {
        return Err(LlmError::EmptyReply);
    }
    let fallback = blocks.iter().any(|b| b["type"] == "fallback")
        || v["usage"]["iterations"]
            .as_array()
            .is_some_and(|it| it.iter().any(|i| i["type"] == "fallback_message"));
    Ok(Reply { text, fallback })
}

fn backoff(retry_after: Option<&str>, attempt: u32) -> Duration {
    retry_after
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|s| s.is_finite() && *s >= 0.0)
        .map(|s| Duration::from_secs_f64(s.min(60.0)))
        .unwrap_or(Duration::from_secs(if attempt == 1 { 2 } else { 6 }))
}

pub fn complete(agent: &ureq::Agent, cfg: &Config, messages: &[Message]) -> Result<Reply> {
    complete_body(agent, cfg, request_body(messages))
}

pub fn request_body_turns(system: Option<&str>, turns: Value) -> Value {
    let mut body = json!({
        "model": MODEL,
        "max_tokens": MAX_TOKENS,
        "messages": turns,
        "output_config": {"effort": EFFORT},
        "fallbacks": "default",
    });
    if let Some(s) = system.filter(|s| !s.is_empty()) {
        body["system"] = json!(s);
    }
    body
}

pub fn complete_body(agent: &ureq::Agent, cfg: &Config, body: Value) -> Result<Reply> {
    let key = cfg.online_key().ok_or(LlmError::NoKey)?;
    let url = format!("{}/v1/messages", cfg.online_url.trim_end_matches('/'));
    let mut attempt = 0;
    loop {
        attempt += 1;
        let r = agent
            .post(&url)
            .set("x-api-key", &key)
            .set("anthropic-version", API_VERSION)
            .set("anthropic-beta", FALLBACK_BETA)
            .send_json(body.clone());
        match r {
            Ok(resp) => {
                let v: Value = resp.into_json().map_err(|e| LlmError::BadReply(e.to_string()))?;
                return parse_reply(&v);
            }
            Err(ureq::Error::Status(status, resp)) => {
                let retry_after = resp.header("retry-after").map(String::from);
                let text = resp.into_string().unwrap_or_default();
                let err: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                let message = err["error"]["message"].as_str().unwrap_or("").chars().take(300).collect::<String>();
                match status {
                    401 | 403 => return Err(LlmError::KeyRejected),
                    429 if retry_after.is_none() => return Err(LlmError::Limit(message)),
                    429 | 500..=599 if attempt < TRIES => {
                        std::thread::sleep(backoff(retry_after.as_deref(), attempt));
                        continue;
                    }
                    429 | 529 => return Err(LlmError::Busy),
                    _ => {
                        let body = if message.is_empty() { text.chars().take(300).collect() } else { message };
                        return Err(LlmError::Http { status, body });
                    }
                }
            }
            Err(ureq::Error::Transport(t)) => {
                let msg = t.to_string();
                let timed_out = msg.contains("timed out");
                if attempt < TRIES && t.kind() != ureq::ErrorKind::Dns && !timed_out {
                    std::thread::sleep(backoff(None, attempt));
                    continue;
                }
                return Err(if timed_out { LlmError::Timeout } else { LlmError::Unreachable(msg) });
            }
        }
    }
}
