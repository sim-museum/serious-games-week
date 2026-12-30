// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub w: i64,
    pub h: i64,
    pub x: i64,
    pub y: i64,
    pub primary: bool,
}

pub fn parse_listmonitors(text: &str) -> Vec<Monitor> {
    let mut out = vec![];
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 3 || !f[0].ends_with(':') {
            continue;
        }
        let primary = f[1].contains('*');
        let g = f[2];
        let Some((wpart, rest)) = g.split_once('x') else { continue };
        let w = wpart.split('/').next().and_then(|v| v.parse::<i64>().ok());
        let mut pieces = rest.split('+');
        let h = pieces.next().and_then(|v| v.split('/').next()).and_then(|v| v.parse::<i64>().ok());
        let x = pieces.next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        let y = pieces.next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        let (Some(w), Some(h)) = (w, h) else { continue };
        let name = f.get(3).map(|s| s.to_string()).unwrap_or_else(|| f[1].trim_start_matches(['+', '*']).to_string());
        out.push(Monitor { name, w, h, x, y, primary });
    }
    out
}

pub fn ordered_from(text: &str) -> Vec<Monitor> {
    let mut m = parse_listmonitors(text);
    if let Some(p) = m.iter().position(|s| s.primary) {
        let first = m.remove(p);
        m.insert(0, first);
    }
    if m.len() > 1 {
        m[1..].sort_by_key(|s| (s.x, s.y));
    }
    m
}

pub fn monitors() -> Vec<Monitor> {
    let text = std::process::Command::new("xrandr").arg("--listmonitors").output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    ordered_from(&text)
}

pub fn labels_from(text: &str) -> Vec<String> {
    let m = ordered_from(text);
    m.iter()
        .enumerate()
        .map(|(i, s)| {
            let size = format!("{}x{}", s.w, s.h);
            if s.name.is_empty() { format!("Monitor {} ({size})", i + 1) } else { format!("Monitor {} ({}, {size})", i + 1, s.name) }
        })
        .collect()
}

pub fn labels() -> Vec<String> {
    if let Some(n) = std::env::var("SGW_SCREENS").ok().and_then(|v| v.trim().parse::<i64>().ok()) {
        return (1..=n.max(1)).map(|i| format!("Monitor {i}")).collect();
    }
    let text = std::process::Command::new("xrandr").arg("--listmonitors").output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let l = labels_from(&text);
    if l.is_empty() { vec!["Monitor 1".to_string()] } else { l }
}

pub type Candidate = (String, i32, i32);

fn norm(name: &str) -> String {
    name.to_ascii_lowercase().replace("-a-", "-").replace(['-', '_', ' '], "")
}

pub fn pick(lobby: &[Monitor], screen: usize, cands: &[Candidate]) -> Option<usize> {
    if let Some(t) = lobby.get(screen) {
        if let Some(i) = cands.iter().position(|c| c.1 as i64 == t.x && c.2 as i64 == t.y) {
            return Some(i);
        }
        if !t.name.is_empty() {
            if let Some(i) = cands.iter().position(|c| norm(&c.0) == norm(&t.name)) {
                return Some(i);
            }
        }
    }
    let mut order: Vec<usize> = (0..cands.len()).collect();
    order.sort_by_key(|&i| (cands[i].1, cands[i].2));
    order.get(screen).copied()
}


