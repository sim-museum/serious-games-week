// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Store {
    pub map: BTreeMap<String, String>,
}

pub fn conf_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("juliaRacer").join("launcher.conf")
}

fn decode(v: &str) -> String {
    let v = v.trim();
    let inner = match v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
        Some(i) if v.len() >= 2 => i,
        _ => v,
    };
    let mut out = String::new();
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(o) => out.push(o),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn encode(v: &str) -> String {
    let special = v.chars().any(|c| matches!(c, ',' | ';' | '=' | '"' | '\\' | '\n' | '\t')) || v.trim() != v;
    if !special {
        return v.to_string();
    }
    let mut out = String::from("\"");
    for c in v.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl Store {
    pub fn parse(text: &str) -> Store {
        let mut map = BTreeMap::new();
        let mut section = String::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(s) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = s.to_string();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let k = k.trim().replace('\\', "/");
            let key = if section.is_empty() || section == "General" { k } else { format!("{section}/{k}") };
            map.insert(key, decode(v));
        }
        Store { map }
    }

    pub fn render(&self) -> String {
        let mut by: BTreeMap<&str, Vec<(String, &String)>> = BTreeMap::new();
        for (k, v) in &self.map {
            match k.split_once('/') {
                Some((s, rest)) => by.entry(s).or_default().push((rest.replace('/', "\\"), v)),
                None => by.entry("General").or_default().push((k.clone(), v)),
            }
        }
        let mut out = String::new();
        for (s, kv) in by {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("[{s}]\n"));
            for (k, v) in kv {
                out.push_str(&format!("{k}={}\n", encode(v)));
            }
        }
        out
    }

    pub fn load(path: &Path) -> Store {
        std::fs::read_to_string(path).map(|t| Store::parse(&t)).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("conf.tmp");
        std::fs::write(&tmp, self.render())?;
        std::fs::rename(tmp, path)
    }

    pub fn get(&self, k: &str) -> Option<&str> {
        self.map.get(k).map(|s| s.as_str())
    }
    pub fn str_or(&self, k: &str, d: &str) -> String {
        self.get(k).unwrap_or(d).to_string()
    }
    pub fn int_or(&self, k: &str, d: i64) -> i64 {
        self.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d)
    }
    pub fn float_or(&self, k: &str, d: f64) -> f64 {
        self.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d)
    }
    pub fn flag(&self, k: &str, d: bool) -> bool {
        self.get(k).map_or(d, |v| v == "true")
    }
    pub fn set(&mut self, k: &str, v: impl ToString) {
        self.map.insert(k.to_string(), v.to_string());
    }
    pub fn set_flag(&mut self, k: &str, on: bool) {
        self.set(k, if on { "true" } else { "false" });
    }
    pub fn remove(&mut self, k: &str) {
        self.map.remove(k);
    }
}
