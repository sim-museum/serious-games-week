// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

pub const MAX: usize = 8;

pub fn path() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config/sgw/hosts.json")
}

pub fn load() -> Vec<String> {
    let Ok(t) = std::fs::read_to_string(path()) else { return vec![] };
    let Ok(v) = serde_json::from_str::<Vec<String>>(&t) else { return vec![] };
    tidy(v)
}

fn tidy(v: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for a in v.into_iter().map(|a| a.trim().to_string()).filter(|a| !a.is_empty()) {
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&a)) {
            out.push(a);
        }
    }
    out.truncate(MAX);
    out
}

fn store(v: &[String]) {
    let p = path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(&p, serde_json::to_string_pretty(v).unwrap_or_else(|_| "[]".into()));
}

pub fn remember(addr: &str) -> Vec<String> {
    let a = addr.trim();
    if a.is_empty() {
        return load();
    }
    let mut v = vec![a.to_string()];
    v.extend(load());
    let v = tidy(v);
    store(&v);
    v
}

pub fn forget(addr: &str) -> Vec<String> {
    let v: Vec<String> = load().into_iter().filter(|a| !a.eq_ignore_ascii_case(addr.trim())).collect();
    store(&v);
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn newest_first_no_doubles_at_most_max() {
        let v = super::tidy(vec!["b".into(), " a ".into(), "B".into(), "".into()]);
        assert_eq!(v, ["b", "a"]);
        let many: Vec<String> = (0..20).map(|i| format!("h{i}")).collect();
        assert_eq!(super::tidy(many).len(), super::MAX);
    }
}
