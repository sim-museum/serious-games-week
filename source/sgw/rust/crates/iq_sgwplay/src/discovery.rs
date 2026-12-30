// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::py_int;

pub fn parse_address(text: &str, default_port: i64) -> (Option<String>, Option<i64>) {
    let fixed = dotted_slips(text.trim());
    let text = fixed.as_str();
    if text.is_empty() {
        return (None, None);
    }
    let (host, port): (String, String) = if let Some(rest) = text.strip_prefix('[') {
        match rest.split_once(']') {
            Some((h, r)) => (h.to_string(), r.strip_prefix(':').unwrap_or("").to_string()),
            None => (rest.to_string(), String::new()),
        }
    } else if text.matches(':').count() == 1 {
        let (h, p) = text.split_once(':').unwrap();
        (h.to_string(), p.to_string())
    } else {
        (text.to_string(), String::new())
    };
    if port.is_empty() {
        return (Some(host), Some(default_port));
    }
    match py_int(&port) {
        Some(p) if 0 < p && p < 65536 => (Some(host), Some(p)),
        _ => (None, None),
    }
}

pub fn dotted_slips(text: &str) -> String {
    let (host, port) = match text.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') && !h.starts_with('[') => (h, Some(p)),
        _ => (text, None),
    };
    let groups: Vec<&str> = host.split(|c: char| c == '.' || c == ',' || c == ' ').filter(|g| !g.is_empty()).collect();
    let slip = host.contains(',') || host.trim().contains(' ');
    if !slip || groups.len() != 4 || !groups.iter().all(|g| g.len() <= 3 && g.chars().all(|c| c.is_ascii_digit())) {
        return text.to_string();
    }
    let host = groups.join(".");
    match port {
        Some(p) => format!("{host}:{}", p.trim()),
        None => host,
    }
}

