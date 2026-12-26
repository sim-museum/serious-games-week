// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::{AnalysisRequest, Backend, Config};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub const DIR_ENV: &str = "SGW_ANALYSIS_CACHE";

pub fn hash_parts(parts: &[&str]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u64).to_le_bytes());
        h.update(p.as_bytes());
    }
    h.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn model_id(cfg: &Config) -> String {
    match cfg.current_backend() {
        Backend::Online => format!("online:{}@{}", iq_llm::online::MODEL, cfg.online_url),
        Backend::Local => format!("local:{}@{}", cfg.model.as_deref().unwrap_or(""), cfg.base_url),
        Backend::None => "none".into(),
    }
}

pub fn key(req: &AnalysisRequest, book_hash: &str, prompt_version: &str, cfg: &Config) -> String {
    let qs: Vec<String> = req.questions.iter().map(|q| format!("{}\u{1f}{}\u{1f}{}", q.id, q.text, q.answer_schema)).collect();
    hash_parts(&[&req.system_role, &req.transcript.render(), &qs.join("\u{1e}"), book_hash, prompt_version, &model_id(cfg)])
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cache {
    pub dir: PathBuf,
}

impl Cache {
    pub fn at(dir: impl Into<PathBuf>) -> Cache {
        Cache { dir: dir.into() }
    }

    pub fn for_game(game: &str) -> Option<Cache> {
        Cache::for_game_with(game, &|k| std::env::var(k).ok())
    }

    pub fn for_game_with(game: &str, env: &dyn Fn(&str) -> Option<String>) -> Option<Cache> {
        let get = |k: &str| env(k).filter(|v| !v.is_empty());
        let base = match (get(DIR_ENV), get("XDG_CACHE_HOME"), get("HOME")) {
            (Some(d), _, _) => PathBuf::from(d),
            (None, Some(x), _) => PathBuf::from(x).join("sgw/analysis"),
            (None, None, Some(h)) => PathBuf::from(h).join(".cache/sgw/analysis"),
            _ => return None,
        };
        Some(Cache::at(base.join(game)))
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.json"))
    }

    pub fn load(&self, key: &str) -> Option<Value> {
        serde_json::from_str(&std::fs::read_to_string(self.path(key)).ok()?).ok()
    }

    pub fn store(&self, key: &str, answer: &Value) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let p = self.path(key);
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(answer).unwrap_or_default())?;
        std::fs::rename(&tmp, &p)
    }
}

pub fn ask_cached<E>(cache: Option<&Cache>, key: &str, ask: impl FnOnce() -> Result<Value, E>) -> (Result<Value, E>, bool) {
    if let Some(v) = cache.and_then(|c| c.load(key)) {
        return (Ok(v), true);
    }
    let r = ask();
    if let (Some(c), Ok(v)) = (cache, &r) {
        let _ = c.store(key, v);
    }
    (r, false)
}
