// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Config {
    pub base_url: String,
    pub model: Option<String>,
    pub api_key: Option<String>,
    pub timeout_secs: u64,
    pub max_tokens: u32,
    pub temperature: f32,
    pub context_tokens: usize,
    pub reasoning_effort: Option<String>,
    pub keep_warm: bool,
    #[serde(skip)]
    pub backend: Backend,
    #[serde(skip)]
    pub online_url: String,
    #[serde(skip)]
    pub key_dir: Option<PathBuf>,
    #[serde(skip)]
    pub key_env: Option<String>,
    #[serde(skip)]
    pub backend_from_setting: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Backend {
    #[default]
    Local,
    Online,
    None,
}

impl Backend {
    pub fn word(self) -> &'static str {
        match self {
            Backend::Local => "local",
            Backend::Online => "online",
            Backend::None => "none",
        }
    }
    pub fn parse(s: &str) -> Option<Backend> {
        match s.trim().to_ascii_lowercase().as_str() {
            "local" => Some(Backend::Local),
            "online" => Some(Backend::Online),
            "none" | "off" => Some(Backend::None),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Backend::Local => "Local model (this PC)",
            Backend::Online => "Online model",
            Backend::None => "None (no language model)",
        }
    }
    pub fn writer(self) -> &'static str {
        match self {
            Backend::Local => "local model",
            Backend::Online => "online model",
            Backend::None => "game's built-in text",
        }
    }
    pub const ALL: [Backend; 3] = [Backend::Online, Backend::Local, Backend::None];
    pub fn setting_line(self) -> String {
        format!("Language model: {}. Change it in the week menu: Global settings, AI analysis.", self.label())
    }
}

pub const ONLINE_URL: &str = "https://api.anthropic.com";
pub const KEY_FILE: &str = "online_api_key";
pub const SETTING_FILE: &str = "analysis.toml";

impl Default for Config {
    fn default() -> Self {
        Config {
            base_url: "http://127.0.0.1:11435/v1".into(),
            model: None,
            api_key: None,
            timeout_secs: 600,
            max_tokens: 4096,
            temperature: 0.2,
            context_tokens: 32768,
            reasoning_effort: Some("none".into()),
            keep_warm: true,
            backend: Backend::Local,
            online_url: ONLINE_URL.into(),
            key_dir: None,
            key_env: None,
            backend_from_setting: false,
        }
    }
}

impl Config {
    pub fn load() -> Config {
        Config::load_with(|k| std::env::var(k).ok())
    }

    pub fn load_with(env: impl Fn(&str) -> Option<String>) -> Config {
        let mut cfg = Config::default();
        if let Some(path) = Config::path_with(&env) {
            if let Ok(text) = std::fs::read_to_string(&path) {
                match toml::from_str::<Config>(&text) {
                    Ok(c) => cfg = c,
                    Err(e) => eprintln!("iq_llm: ignoring {}: {e}", path.display()),
                }
            }
        }
        if let Some(v) = env("IQ_LLM_BASE_URL").filter(|v| !v.is_empty()) {
            cfg.base_url = v;
        }
        if let Some(v) = env("IQ_LLM_MODEL").filter(|v| !v.is_empty()) {
            cfg.model = Some(v);
        }
        if let Some(v) = env("IQ_LLM_KEEP_WARM").filter(|v| !v.is_empty()) {
            cfg.keep_warm = !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "false" | "off" | "no");
        }
        let dir = Config::path_with(&env).and_then(|p| p.parent().map(PathBuf::from));
        let forced = env("SGW_LLM").and_then(|v| Backend::parse(&v));
        cfg.backend_from_setting = forced.is_none();
        cfg.backend = forced.or_else(|| dir.as_ref().and_then(|d| read_setting(&d.join(SETTING_FILE)))).unwrap_or(Backend::Online);
        if let Some(u) = env("SGW_LLM_ONLINE_URL").filter(|u| is_loopback_url(u)) {
            cfg.online_url = u;
        }
        cfg.key_dir = dir;
        cfg.key_env = Some("ANTHROPIC_API_KEY".into());
        cfg
    }

    pub fn with_backend(mut self, b: Backend) -> Config {
        self.backend = b;
        self.backend_from_setting = false;
        self
    }

    pub fn current_backend(&self) -> Backend {
        if !self.backend_from_setting {
            return self.backend;
        }
        self.key_dir.as_ref().and_then(|d| read_setting(&d.join(SETTING_FILE))).unwrap_or(self.backend)
    }

    pub fn saved_backend() -> Backend {
        Config::setting_path()
            .and_then(|p| read_setting(&p))
            .unwrap_or(Backend::Online)
    }

    pub fn save_backend(b: Backend) -> std::io::Result<()> {
        let p = Config::setting_path().ok_or_else(|| std::io::Error::other("no home folder"))?;
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let text = format!(
            "# Which model writes the analyses and commentary in every game: \"online\", \"local\" or \"none\".\nmodel = \"{}\"\n",
            b.word()
        );
        let tmp = p.with_extension("toml.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &p)
    }

    pub fn setting_path() -> Option<PathBuf> {
        let env = |k: &str| std::env::var(k).ok();
        Config::path_with(&env).and_then(|p| p.parent().map(|d| d.join(SETTING_FILE)))
    }

    pub fn online_key(&self) -> Option<String> {
        let from_env = self.key_env.as_deref().and_then(|k| std::env::var(k).ok());
        let from_file = || self.key_dir.as_ref().and_then(|d| std::fs::read_to_string(d.join(KEY_FILE)).ok());
        from_env
            .filter(|k| !k.trim().is_empty())
            .or_else(from_file)
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
    }

    pub fn path_with(env: &impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
        let base = match env("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            Some(x) => PathBuf::from(x),
            None => PathBuf::from(env("HOME").filter(|v| !v.is_empty())?).join(".config"),
        };
        Some(base.join("sgw").join("llm.toml"))
    }

    pub fn prompt_char_budget(&self) -> usize {
        let tokens = self.context_tokens.saturating_sub(self.max_tokens as usize);
        (tokens as f64 * crate::CHARS_PER_TOKEN) as usize
    }
}

fn read_setting(path: &std::path::Path) -> Option<Backend> {
    #[derive(Deserialize)]
    struct Setting {
        model: Option<String>,
    }
    let text = std::fs::read_to_string(path).ok()?;
    match toml::from_str::<Setting>(&text) {
        Ok(s) => s.model.and_then(|m| Backend::parse(&m)),
        Err(e) => {
            eprintln!("iq_llm: ignoring {}: {e}", path.display());
            None
        }
    }
}

fn is_loopback_url(u: &str) -> bool {
    ["http://127.0.0.1:", "http://localhost:", "http://[::1]:"].iter().any(|p| u.starts_with(p))
}

impl Config {
    pub fn plain_error(&self, e: &crate::client::LlmError) -> String {
        use crate::client::LlmError as E;
        match (self.backend, e) {
            (_, E::Cancelled) => "The request was cancelled.".into(),
            (_, E::PicturesOff) => format!("{e}."),
            (_, E::Off) => format!("{e}."),
            (Backend::Local, E::Unreachable(_)) => format!("No local language model is running ({}).", self.base_url),
            (Backend::Local, E::Timeout) => format!("The local language model at {} did not answer in time.", self.base_url),
            (Backend::Local, E::NoModel) => format!("The local language model server at {} lists no model.", self.base_url),
            (Backend::Local, other) => format!("The local language model gave no usable answer: {other}."),
            (Backend::Online, E::Unreachable(_)) => "The online model could not be reached; check the internet connection.".into(),
            (Backend::Online, E::Timeout) => "The online model did not answer in time.".into(),
            (Backend::Online, E::Http { status, .. }) => format!("The online model returned an error (HTTP {status})."),
            (Backend::Online, E::Invalid { .. } | E::EmptyReply | E::BadReply(_)) => {
                "The online model gave no usable answer.".into()
            }
            (Backend::Online, other) => format!("{other}."),
            (Backend::None, other) => format!("{other}."),
        }
    }
}
