// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::client::{strip_think, Client, LlmError, Result};
use crate::config::Backend;
use crate::json::{extract_json, validate};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PictureReading {
    Off,
    Local,
    #[default]
    Online,
}

impl PictureReading {
    pub fn word(self) -> &'static str {
        match self {
            PictureReading::Off => "off",
            PictureReading::Local => "local",
            PictureReading::Online => "online",
        }
    }
    pub fn parse(s: &str) -> Option<PictureReading> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" | "" => Some(PictureReading::Off),
            "local" => Some(PictureReading::Local),
            "online" => Some(PictureReading::Online),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PictureSetting {
    pub reading: PictureReading,
}

pub const FILE: &str = "pictures.toml";

impl PictureSetting {
    pub fn path_with(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
        let base = match env("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            Some(x) => PathBuf::from(x),
            None => PathBuf::from(env("HOME").filter(|v| !v.is_empty())?).join(".config"),
        };
        Some(base.join("sgw").join(FILE))
    }
    pub fn load_with(env: &dyn Fn(&str) -> Option<String>) -> PictureSetting {
        Self::path_with(env).map(|p| Self::read(&p)).unwrap_or_default()
    }
    pub fn load() -> PictureSetting {
        Self::load_with(&|k| std::env::var(k).ok())
    }
    pub fn read(path: &Path) -> PictureSetting {
        let reading = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| t.parse::<toml::Table>().ok())
            .and_then(|t| t.get("reading").and_then(|v| v.as_str()).and_then(PictureReading::parse))
            .unwrap_or_default();
        PictureSetting { reading }
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(path, format!("# Picture reading by a model: off, local or online\nreading = \"{}\"\n", self.reading.word()))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PictureRequest {
    pub system: Option<String>,
    pub prompt: String,
    pub pictures: Vec<Vec<u8>>,
    pub schema: Value,
    pub max_retries: u32,
}

impl PictureRequest {
    pub fn new(prompt: impl Into<String>, pictures: Vec<Vec<u8>>, schema: Value) -> Self {
        PictureRequest { system: None, prompt: prompt.into(), pictures, schema, max_retries: 1 }
    }
    pub fn with_system(mut self, s: impl Into<String>) -> Self {
        self.system = Some(s.into());
        self
    }
}

pub fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

pub fn local_content(prompt: &str, pictures: &[Vec<u8>]) -> Value {
    let mut parts = vec![json!({"type": "text", "text": prompt})];
    for p in pictures {
        parts.push(json!({"type": "image_url", "image_url": {"url": format!("data:image/png;base64,{}", base64(p))}}));
    }
    Value::Array(parts)
}

pub fn online_content(prompt: &str, pictures: &[Vec<u8>]) -> Value {
    let mut parts: Vec<Value> = pictures
        .iter()
        .map(|p| json!({"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": base64(p)}}))
        .collect();
    parts.push(json!({"type": "text", "text": prompt}));
    Value::Array(parts)
}

impl Client {
    pub fn ask_json_pictures(&self, req: &PictureRequest, setting: &PictureSetting) -> Result<Value> {
        if self.config().current_backend() == Backend::None {
            return Err(LlmError::Off);
        }
        let backend = match setting.reading {
            PictureReading::Off => return Err(LlmError::PicturesOff),
            PictureReading::Local => Backend::Local,
            PictureReading::Online => Backend::Online,
        };
        if req.pictures.iter().any(|p| !p.starts_with(PNG_SIGNATURE)) {
            return Err(LlmError::BadReply("a picture is not a PNG".into()));
        }
        let schema_text = serde_json::to_string_pretty(&req.schema).unwrap_or_default();
        let prompt = format!(
            "{}\n\nReply with ONLY one JSON value that matches this JSON schema, with no commentary:\n{}",
            req.prompt, schema_text
        );
        let first = match backend {
            Backend::Local => local_content(&prompt, &req.pictures),
            Backend::Online | Backend::None => online_content(&prompt, &req.pictures),
        };
        let mut turns: Vec<Value> = Vec::new();
        if backend == Backend::Local
            && let Some(s) = &req.system
        {
            turns.push(json!({"role": "system", "content": s}));
        }
        turns.push(json!({"role": "user", "content": first}));
        let rf = json!({"type": "json_schema", "json_schema": {"name": "answer", "strict": true, "schema": req.schema}});
        let attempts = req.max_retries + 1;
        let (mut reason, mut last) = (String::new(), String::new());
        for _ in 0..attempts {
            let reply = match backend {
                Backend::Local => {
                    let effort = self.config().reasoning_effort.clone().filter(|e| !e.is_empty());
                    let (text, _) = self.post_chat(Value::Array(turns.clone()), Some(rf.clone()), effort.as_deref())?;
                    let text = strip_think(&text);
                    if text.is_empty() {
                        return Err(LlmError::EmptyReply);
                    }
                    text
                }
                Backend::None => return Err(LlmError::Off),
                Backend::Online => {
                    let body = crate::online::request_body_turns(req.system.as_deref(), Value::Array(turns.clone()));
                    crate::online::complete_body(self.agent(), self.config(), body)?.text
                }
            };
            let problem = match extract_json(&reply) {
                None => "the reply contained no parsable JSON".to_string(),
                Some(v) => match validate(&v, &req.schema) {
                    Ok(()) => return Ok(v),
                    Err(e) => e,
                },
            };
            turns.push(json!({"role": "assistant", "content": reply.clone()}));
            turns.push(json!({"role": "user", "content": format!("Your answer was rejected: {problem}. Reply again with ONLY the corrected JSON.")}));
            reason = problem;
            last = reply;
        }
        Err(LlmError::Invalid { attempts, reason, last_reply: last })
    }
}
