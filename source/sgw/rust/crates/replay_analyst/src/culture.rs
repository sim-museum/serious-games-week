// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::{json, Value};
use std::path::Path;

pub use iq_books::culture::{contains_word, parse, Entry};

pub fn aircraft_keys(a: &str) -> Vec<String> {
    let toks: Vec<&str> = a.split_whitespace().collect();
    let mut keys = Vec::new();
    if let Some(first) = toks.first() {
        if toks.len() > 1 && toks[1].chars().next().is_some_and(|c| c.is_ascii_digit()) {
            let digits: String = toks[1].chars().take_while(|c| c.is_ascii_digit()).collect();
            keys.push(format!("{} {}", first.to_lowercase(), digits));
        } else if first.chars().count() >= 5 {
            keys.push(first.to_lowercase());
        }
    }
    keys
}

use iq_books::culture::tag_matches;

pub fn score(e: &Entry, sides: &[String], aircraft: &[String], situation: &[String]) -> u32 {
    let mut s = 0;
    for side in sides {
        if contains_word(&e.text, side) {
            s += 3;
        }
    }
    for a in aircraft {
        if aircraft_keys(a).iter().any(|k| contains_word(&e.text, k)) {
            s += 3;
        }
    }
    for w in situation {
        if e.tags.iter().any(|t| tag_matches(t, w)) {
            s += 2;
        }
    }
    s
}

pub fn select<'a>(entries: &'a [Entry], sides: &[String], aircraft: &[String], situation: &[String], recent: &[String], max: usize) -> Vec<&'a Entry> {
    let mut fresh: Vec<(u32, usize, &Entry)> = Vec::new();
    let mut old: Vec<(u32, usize, &Entry)> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let sc = score(e, sides, aircraft, situation);
        if sc == 0 {
            continue;
        }
        if recent.iter().any(|r| r == &e.name) {
            old.push((sc, i, e));
        } else {
            fresh.push((sc, i, e));
        }
    }
    let key = |a: &(u32, usize, &Entry), b: &(u32, usize, &Entry)| b.0.cmp(&a.0).then(a.1.cmp(&b.1));
    fresh.sort_by(key);
    old.sort_by(key);
    let mut out: Vec<&Entry> = fresh.into_iter().map(|x| x.2).take(max).collect();
    for x in old {
        if out.len() >= 3.min(max) {
            break;
        }
        out.push(x.2);
    }
    out
}

const USED_FILE: &str = "replay_analyst_used.json";
const USED_CAP: usize = 18;

pub fn used_path(dir: &Path) -> std::path::PathBuf {
    dir.join(USED_FILE)
}

pub fn load_used(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(used_path(dir))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.get("used").and_then(|u| u.as_array()).map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()))
        .unwrap_or_default()
}

pub fn record_used(dir: &Path, names: &[String]) -> std::io::Result<()> {
    let mut used = load_used(dir);
    used.retain(|u| !names.contains(u));
    used.extend(names.iter().cloned());
    if used.len() > USED_CAP {
        used.drain(..used.len() - USED_CAP);
    }
    let p = used_path(dir);
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&json!({ "used": used })).unwrap_or_default())?;
    std::fs::rename(&tmp, &p)
}
