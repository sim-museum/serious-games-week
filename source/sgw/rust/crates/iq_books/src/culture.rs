// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub tags: Vec<String>,
    pub text: String,
}

fn tags_of(line: &str) -> Option<Vec<String>> {
    let list = if let Some(ti) = line.find("`tags:") {
        let after = &line[ti + 6..];
        &after[..after.find('`')?]
    } else {
        let lower = line.to_lowercase();
        let mut from = 0;
        let ti = loop {
            let i = from + lower[from..].find("tags:")?;
            if lower[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric()) {
                break i;
            }
            from = i + 5;
        };
        let after = &line[ti + 5..];
        let end = after.find(['.', '`']).unwrap_or(after.len());
        &after[..end]
    };
    let tags: Vec<String> = list.split([',', ';']).map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
    (!tags.is_empty()).then_some(tags)
}

pub fn parse(md: &str) -> Vec<Entry> {
    let mut out = Vec::new();
    for line in md.lines() {
        let t = line.trim_start();
        let digits = t.trim_start_matches(|c: char| c.is_ascii_digit());
        let body = if digits.len() < t.len() {
            match digits.strip_prefix('.') {
                Some(b) => b.trim_start(),
                None => continue,
            }
        } else if let Some(b) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            b.trim_start()
        } else if t.starts_with("**") {
            t
        } else {
            continue;
        };
        let Some(rest) = body.strip_prefix("**") else { continue };
        let Some(end) = rest.find("**") else { continue };
        let name = rest[..end].trim().to_string();
        let Some(tags) = tags_of(line) else { continue };
        if name.is_empty() {
            continue;
        }
        out.push(Entry { name, tags, text: body.trim().to_string() });
    }
    out
}

pub fn rules_of_use(md: &str) -> String {
    crate::reference::parse(md)
        .into_iter()
        .find(|s| s.level == 2 && s.heading.to_lowercase().contains("rules of use"))
        .map(|s| s.text.lines().skip(1).collect::<Vec<_>>().join("\n").trim().to_string())
        .unwrap_or_default()
}

pub fn contains_word(hay: &str, needle: &str) -> bool {
    let (h, n) = (hay.to_lowercase(), needle.to_lowercase());
    if n.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(i) = h[from..].find(&n) {
        let s = from + i;
        let e = s + n.len();
        let before = h[..s].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = h[e..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return true;
        }
        from = s + n.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    false
}

pub fn tag_matches(entry_tag: &str, wanted: &str) -> bool {
    entry_tag == wanted || contains_word(entry_tag, wanted) || contains_word(wanted, entry_tag)
}

pub fn select<'a>(entries: &'a [Entry], tags: &[String], recent: &[String], max: usize) -> (Vec<&'a Entry>, Vec<String>) {
    let score = |e: &Entry| tags.iter().filter(|w| e.tags.iter().any(|t| tag_matches(t, w))).count();
    let mut fresh: Vec<(usize, usize, &Entry)> = vec![];
    let mut old: Vec<(usize, usize, &Entry)> = vec![];
    for (i, e) in entries.iter().enumerate() {
        let sc = score(e);
        if sc == 0 {
            continue;
        }
        match recent.iter().position(|r| r == &e.name) {
            Some(p) => old.push((p, i, e)),
            None => fresh.push((sc, i, e)),
        }
    }
    fresh.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut chosen: Vec<&Entry> = fresh.into_iter().map(|x| x.2).take(max).collect();
    if chosen.is_empty() && max > 0 {
        old.sort_by_key(|x| x.0);
        chosen.extend(old.first().map(|x| x.2));
    }
    let mut matched: Vec<String> = vec![];
    for w in tags {
        if chosen.iter().any(|e| e.tags.iter().any(|t| tag_matches(t, w))) && !matched.contains(w) {
            matched.push(w.clone());
        }
    }
    (chosen, matched)
}

pub const RECENT_CAP: usize = 12;

static RECENT: Mutex<Option<HashMap<String, Vec<String>>>> = Mutex::new(None);

pub fn recent(topic: &str) -> Vec<String> {
    RECENT.lock().ok().and_then(|g| g.as_ref().and_then(|m| m.get(topic).cloned())).unwrap_or_default()
}

pub fn record(topic: &str, names: &[String]) {
    if let Ok(mut g) = RECENT.lock() {
        let list = g.get_or_insert_with(HashMap::new).entry(topic.to_string()).or_default();
        push_recent(list, names);
    }
}

pub fn push_recent(list: &mut Vec<String>, names: &[String]) {
    list.retain(|u| !names.contains(u));
    list.extend(names.iter().cloned());
    if list.len() > RECENT_CAP {
        list.drain(..list.len() - RECENT_CAP);
    }
}
