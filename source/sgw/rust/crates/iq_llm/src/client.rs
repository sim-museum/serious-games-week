// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::config::{Backend, Config};
use crate::json::{extract_json, validate};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum LlmError {
    Unreachable(String),
    Timeout,
    Http { status: u16, body: String },
    BadReply(String),
    NoModel,
    EmptyReply,
    Invalid { attempts: u32, reason: String, last_reply: String },
    Cancelled,
    NoKey,
    KeyRejected,
    Refused,
    Truncated,
    Limit(String),
    Busy,
    PicturesOff,
    Off,
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LlmError::Unreachable(e) => write!(f, "LLM server unreachable: {e}"),
            LlmError::Timeout => write!(f, "LLM request timed out"),
            LlmError::Http { status, body } => write!(f, "LLM server returned HTTP {status}: {body}"),
            LlmError::BadReply(e) => write!(f, "unexpected LLM reply: {e}"),
            LlmError::NoModel => write!(f, "the LLM server lists no model"),
            LlmError::EmptyReply => write!(f, "the LLM returned no content"),
            LlmError::Invalid { attempts, reason, .. } => {
                write!(f, "no valid structured answer after {attempts} attempt(s): {reason}")
            }
            LlmError::Cancelled => write!(f, "request cancelled"),
            LlmError::NoKey => write!(
                f,
                "No online model key: put the key in ~/.config/sgw/{} (see the Serious Games Week notes), or choose Local or None in the week menu's Global settings",
                crate::config::KEY_FILE
            ),
            LlmError::KeyRejected => write!(f, "The online model did not accept the key in ~/.config/sgw/{}: check it, or choose Local or None in the week menu's Global settings", crate::config::KEY_FILE),
            LlmError::Refused => write!(f, "The online model declined to analyse this"),
            LlmError::Truncated => write!(f, "The online model's answer was cut off at its length limit"),
            LlmError::Limit(m) if m.is_empty() => write!(f, "The online model account has reached its limit"),
            LlmError::Limit(m) => write!(f, "The online model account has reached its limit: {m}"),
            LlmError::Busy => write!(f, "The online model is busy; try again in a minute"),
            LlmError::PicturesOff => write!(f, "Picture reading is switched off in the settings"),
            LlmError::Off => write!(f, "No language model is used (the week menu's Global settings say None), so the game's own text is shown"),
        }
    }
}
impl std::error::Error for LlmError {}

pub type Result<T> = std::result::Result<T, LlmError>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}
impl Message {
    pub fn system(c: impl Into<String>) -> Self {
        Message { role: "system".into(), content: c.into() }
    }
    pub fn user(c: impl Into<String>) -> Self {
        Message { role: "user".into(), content: c.into() }
    }
    pub fn assistant(c: impl Into<String>) -> Self {
        Message { role: "assistant".into(), content: c.into() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub system: Option<String>,
    pub prompt: String,
    pub schema: Value,
    pub max_retries: u32,
}
impl Request {
    pub fn new(prompt: impl Into<String>, schema: Value) -> Self {
        Request { system: None, prompt: prompt.into(), schema, max_retries: 2 }
    }
    pub fn with_system(mut self, s: impl Into<String>) -> Self {
        self.system = Some(s.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub base_url: String,
    pub reachable: bool,
    pub models: Vec<String>,
    pub chosen_model: Option<String>,
    pub error: Option<String>,
}

pub fn strip_think(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    if let (Some(close), open) = (rest.find("</think>"), rest.find("<think>")) {
        if open.is_none_or(|o| o > close) {
            rest = &rest[close + 8..];
        }
    }
    while let Some(i) = rest.find("<think>") {
        out.push_str(&rest[..i]);
        match rest[i..].find("</think>") {
            Some(j) => rest = &rest[i + j + 8..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

pub struct Client {
    cfg: Config,
    agent: ureq::Agent,
    chosen: Mutex<Option<String>>,
    fallback: Mutex<bool>,
}

impl Client {
    pub fn new(cfg: Config) -> Client {
        let total = Duration::from_secs(cfg.timeout_secs.max(1));
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(total.min(Duration::from_secs(10)))
            .timeout(total)
            .build();
        Client { cfg, agent, chosen: Mutex::new(None), fallback: Mutex::new(false) }
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.cfg.base_url.trim_end_matches('/'), path)
    }

    fn map_err(e: ureq::Error) -> LlmError {
        match e {
            ureq::Error::Status(status, resp) => {
                let body = resp.into_string().unwrap_or_default();
                LlmError::Http { status, body: body.chars().take(500).collect() }
            }
            ureq::Error::Transport(t) => {
                let msg = t.to_string();
                let io_kind = std::error::Error::source(&t)
                    .and_then(|s| s.downcast_ref::<std::io::Error>())
                    .map(|e| e.kind());
                if t.kind() == ureq::ErrorKind::ConnectionFailed {
                    LlmError::Unreachable(msg)
                } else if matches!(io_kind, Some(std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock))
                    || msg.contains("timed out")
                {
                    LlmError::Timeout
                } else {
                    LlmError::Unreachable(msg)
                }
            }
        }
    }

    fn get(&self, path: &str) -> Result<Value> {
        if self.cfg.current_backend() == Backend::None {
            return Err(LlmError::Off);
        }
        let mut r = self.agent.get(&self.url(path));
        if let Some(k) = &self.cfg.api_key {
            r = r.set("Authorization", &format!("Bearer {k}"));
        }
        r.call().map_err(Self::map_err)?.into_json().map_err(|e| LlmError::BadReply(e.to_string()))
    }

    pub fn writer(&self) -> String {
        match self.cfg.current_backend() {
            Backend::Online if *self.fallback.lock().unwrap() => "online model (fallback)".into(),
            b => b.writer().into(),
        }
    }

    pub fn status(&self) -> Status {
        if self.cfg.current_backend() == Backend::None {
            return Status { base_url: "none".into(), reachable: false, models: vec![], chosen_model: None, error: Some(LlmError::Off.to_string()) };
        }
        if self.cfg.current_backend() == Backend::Online {
            let key = self.cfg.online_key().is_some();
            return Status {
                base_url: "online model".into(),
                reachable: key,
                models: vec![],
                chosen_model: Some("online model".into()),
                error: (!key).then(|| LlmError::NoKey.to_string()),
            };
        }
        let mut st = Status {
            base_url: self.cfg.base_url.clone(),
            reachable: false,
            models: vec![],
            chosen_model: self.cfg.model.clone(),
            error: None,
        };
        match self.get("models") {
            Ok(v) => {
                st.reachable = true;
                st.models = v["data"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect())
                    .unwrap_or_default();
                if st.chosen_model.is_none() {
                    st.chosen_model = st.models.first().cloned();
                }
                if st.chosen_model.is_none() {
                    st.error = Some(LlmError::NoModel.to_string());
                }
            }
            Err(e) => st.error = Some(e.to_string()),
        }
        st
    }

    pub(crate) fn agent(&self) -> &ureq::Agent {
        &self.agent
    }

    fn model(&self) -> Result<String> {
        if let Some(m) = &self.cfg.model {
            return Ok(m.clone());
        }
        if let Some(m) = self.chosen.lock().unwrap().clone() {
            return Ok(m);
        }
        let v = self.get("models")?;
        let m = v["data"][0]["id"].as_str().map(String::from).ok_or(LlmError::NoModel)?;
        *self.chosen.lock().unwrap() = Some(m.clone());
        Ok(m)
    }

    fn complete(&self, messages: &[Message], response_format: Option<Value>) -> Result<String> {
        if self.cfg.current_backend() == Backend::None {
            return Err(LlmError::Off);
        }
        if self.cfg.current_backend() == Backend::Online {
            let r = crate::online::complete(&self.agent, &self.cfg, messages)?;
            *self.fallback.lock().unwrap() = r.fallback;
            return Ok(r.text);
        }
        let effort = self.cfg.reasoning_effort.clone().filter(|e| !e.is_empty());
        match self.complete_with(messages, response_format.clone(), effort.as_deref()) {
            (Err(LlmError::EmptyReply), true) if effort.as_deref() != Some("none") => {
                self.complete_with(messages, response_format, Some("none")).0
            }
            (r, _) => r,
        }
    }

    fn complete_with(&self, messages: &[Message], response_format: Option<Value>, effort: Option<&str>) -> (Result<String>, bool) {
        let r = self.complete_raw(messages, response_format, effort);
        match r {
            Ok((text, cut)) => (if text.is_empty() { Err(LlmError::EmptyReply) } else { Ok(text) }, cut),
            Err(e) => (Err(e), false),
        }
    }

    fn complete_raw(&self, messages: &[Message], response_format: Option<Value>, effort: Option<&str>) -> Result<(String, bool)> {
        self.post_chat(json!(messages), response_format, effort)
    }

    pub(crate) fn post_chat(&self, messages: Value, response_format: Option<Value>, effort: Option<&str>) -> Result<(String, bool)> {
        if self.cfg.current_backend() == Backend::None {
            return Err(LlmError::Off);
        }
        let mut body = json!({
            "model": self.model()?,
            "messages": messages,
            "max_tokens": self.cfg.max_tokens,
            "temperature": self.cfg.temperature,
            "stream": false,
        });
        if let Some(rf) = response_format {
            body["response_format"] = rf;
        }
        if let Some(e) = effort {
            body["reasoning_effort"] = json!(e);
        }
        let mut r = self.agent.post(&self.url("chat/completions"));
        if let Some(k) = &self.cfg.api_key {
            r = r.set("Authorization", &format!("Bearer {k}"));
        }
        let v: Value = r
            .send_json(body)
            .map_err(Self::map_err)?
            .into_json()
            .map_err(|e| LlmError::BadReply(e.to_string()))?;
        let cut = v["choices"][0]["finish_reason"].as_str() == Some("length");
        let content = v["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| LlmError::BadReply("missing choices[0].message.content".into()))?;
        Ok((strip_think(content), cut))
    }

    pub fn chat(&self, messages: &[Message]) -> Result<String> {
        self.complete(messages, None)
    }

    pub fn ask_json(&self, req: &Request) -> Result<Value> {
        let schema_text = serde_json::to_string_pretty(&req.schema).unwrap_or_default();
        let mut msgs = Vec::new();
        if let Some(s) = &req.system {
            msgs.push(Message::system(s.clone()));
        }
        msgs.push(Message::user(format!(
            "{}\n\nReply with ONLY one JSON value that matches this JSON schema, with no commentary:\n{}",
            req.prompt, schema_text
        )));
        let rf = json!({"type": "json_schema", "json_schema": {
            "name": "answer", "strict": true, "schema": req.schema }});
        let attempts = req.max_retries + 1;
        let mut reason = String::new();
        let mut last = String::new();
        for n in 1..=attempts {
            let reply = self.complete(&msgs, Some(rf.clone()))?;
            let problem = match extract_json(&reply) {
                None => "the reply contained no parsable JSON".to_string(),
                Some(v) => match validate(&v, &req.schema) {
                    Ok(()) => return Ok(v),
                    Err(e) => e,
                },
            };
            msgs.push(Message::assistant(reply.clone()));
            msgs.push(Message::user(format!(
                "Your answer was rejected: {problem}. Reply again with ONLY the corrected JSON."
            )));
            reason = problem;
            last = reply;
            let _ = n;
        }
        Err(LlmError::Invalid { attempts, reason, last_reply: last })
    }
}

#[cfg(test)]
mod tests {
    use super::strip_think;

    #[test]
    fn think_variants() {
        assert_eq!(strip_think("<think>a\nb</think>\n\nhi"), "hi");
        assert_eq!(strip_think("x<think>a</think>y<think>b</think>z"), "xyz");
        assert_eq!(strip_think("ok<think>never closed"), "ok");
        assert_eq!(strip_think("reasoning</think>answer"), "answer");
        assert_eq!(strip_think("plain"), "plain");
    }
}
