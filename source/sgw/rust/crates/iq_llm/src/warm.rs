// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::config::Config;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;

pub const INTERVAL: Duration = Duration::from_secs(5 * 60);
pub const KEEP_ALIVE: &str = "20m";

pub struct KeepWarm {
    stop: mpsc::Sender<()>,
    warmed: Arc<std::sync::Mutex<Option<(String, String, Option<String>)>>>,
    sent: Arc<AtomicUsize>,
    finished: Arc<AtomicBool>,
    marker: Option<std::path::PathBuf>,
}

pub fn marker_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty())?;
    Some(std::path::PathBuf::from(home).join(".cache/sgw").join(format!("llm-keepwarm.{}", std::process::id())))
}

impl KeepWarm {
    pub fn start(cfg: &Config, game: &str) -> Option<KeepWarm> {
        KeepWarm::start_with(cfg, game, INTERVAL)
    }

    pub fn start_with(cfg: &Config, game: &str, interval: Duration) -> Option<KeepWarm> {
        if !cfg.keep_warm || matches!(cfg.current_backend(), crate::config::Backend::Online | crate::config::Backend::None) {
            return None;
        }
        let marker = marker_path();
        let (stop, rx) = mpsc::channel::<()>();
        let sent = Arc::new(AtomicUsize::new(0));
        let finished = Arc::new(AtomicBool::new(false));
        let warmed = Arc::new(std::sync::Mutex::new(None));
        let (cfg, s, f, m, g, w) = (cfg.clone(), sent.clone(), finished.clone(), marker.clone(), game.to_string(), warmed.clone());
        let spawned = std::thread::Builder::new().name("iq_llm keep-warm".into()).spawn(move || {
            run(&cfg, interval, &rx, &s, m.as_deref(), &g, &w);
            if let Some(m) = &m {
                let _ = std::fs::remove_file(m);
            }
            f.store(true, Ordering::SeqCst);
        });
        spawned.ok()?;
        Some(KeepWarm { stop, warmed, sent, finished, marker })
    }

    pub fn sent(&self) -> usize {
        self.sent.load(Ordering::SeqCst)
    }

    pub fn finished(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }
}

impl Drop for KeepWarm {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(m) = &self.marker {
            let _ = std::fs::remove_file(m);
        }
        let warmed = self.warmed.lock().ok().and_then(|w| w.clone());
        if let Some((root, model, key)) = warmed {
            let dir = self.marker.as_ref().and_then(|m| m.parent().map(std::path::Path::to_path_buf));
            if dir.is_none_or(|d| other_holders(&d).is_empty()) {
                release(&root, &model, key.as_deref());
            }
        }
    }
}

pub fn other_holders(dir: &std::path::Path) -> Vec<u32> {
    let me = std::process::id();
    let proc_fs = std::path::Path::new("/proc/self").exists();
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    rd.filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_prefix("llm-keepwarm.")).and_then(|p| p.parse::<u32>().ok()))
        .filter(|&p| p != me && (!proc_fs || std::path::Path::new(&format!("/proc/{p}")).exists()))
        .collect()
}

pub fn release_body(model: &str) -> Value {
    json!({"model": model, "keep_alive": 0})
}

fn release(root: &str, model: &str, key: Option<&str>) {
    let quick = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(2)).timeout(Duration::from_secs(10)).build();
    let mut r = quick.post(&format!("{root}/api/generate"));
    if let Some(k) = key {
        r = r.set("Authorization", &format!("Bearer {k}"));
    }
    let _ = r.send_json(release_body(model));
}

pub fn native_root(base_url: &str) -> String {
    let b = base_url.trim_end_matches('/');
    b.strip_suffix("/v1").unwrap_or(b).to_string()
}

pub fn request_body(model: &str) -> Value {
    json!({"model": model, "keep_alive": KEEP_ALIVE})
}

fn run(cfg: &Config, interval: Duration, stop: &mpsc::Receiver<()>, sent: &AtomicUsize, marker: Option<&std::path::Path>, game: &str, warmed: &std::sync::Mutex<Option<(String, String, Option<String>)>>) {
    let root = native_root(&cfg.base_url);
    let quick = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(3)).timeout(Duration::from_secs(10)).build();
    let auth = |r: ureq::Request| match &cfg.api_key {
        Some(k) => r.set("Authorization", &format!("Bearer {k}")),
        None => r,
    };
    if auth(quick.get(&format!("{root}/api/version"))).call().is_err() {
        return;
    }
    let model = match &cfg.model {
        Some(m) => m.clone(),
        None => {
            let first = auth(quick.get(&format!("{}/models", cfg.base_url.trim_end_matches('/'))))
                .call()
                .ok()
                .and_then(|r| r.into_json::<Value>().ok())
                .and_then(|v| v["data"][0]["id"].as_str().map(String::from));
            match first {
                Some(m) => m,
                None => return,
            }
        }
    };
    let slow = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(cfg.timeout_secs.max(600)))
        .build();
    if matches!(stop.try_recv(), Ok(()) | Err(mpsc::TryRecvError::Disconnected)) {
        return;
    }
    if let Some(m) = marker {
        if let Some(d) = m.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(m, format!("{game}\n"));
    }
    if let Ok(mut w) = warmed.lock() {
        *w = Some((root.clone(), model.clone(), cfg.api_key.clone()));
    }
    loop {
        if matches!(stop.try_recv(), Ok(()) | Err(mpsc::TryRecvError::Disconnected)) {
            return;
        }
        sent.fetch_add(1, Ordering::SeqCst);
        let _ = auth(slow.post(&format!("{root}/api/generate"))).send_json(request_body(&model));
        match stop.recv_timeout(interval) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => return,
        }
    }
}
