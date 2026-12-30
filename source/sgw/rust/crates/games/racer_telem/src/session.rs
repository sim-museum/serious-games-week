// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{lstrip, rstrip, strip};
use std::path::Path;

pub const SESSION_FORMAT: &str = "julia-racer-session 1";

pub type Sections = Vec<(String, Vec<(String, String)>)>;

pub fn write_session_string(sections: &Sections, title: &str) -> Result<String, String> {
    let mut s = format!("# {title}\nformat = {SESSION_FORMAT}\n");
    for (sec, es) in sections {
        s.push_str(&format!("\n[{sec}]\n"));
        let mut seen: Vec<&str> = Vec::new();
        for (k, v) in es {
            if v.contains('\n') || k.contains('=') || k.is_empty() || seen.contains(&k.as_str()) {
                return Err(format!("session text: bad entry [{sec}] {k}"));
            }
            seen.push(k);
            s.push_str(&format!("{k} = {v}\n"));
        }
    }
    Ok(s)
}

pub fn write_session_text(path: &Path, sections: &Sections, title: &str) -> Result<(), String> {
    let s = write_session_string(sections, title)?;
    std::fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn parse_session_text(text: &str, source: &str) -> Result<Sections, String> {
    let mut out: Sections = Vec::new();
    let mut fmt = false;
    let mut seen: Vec<String> = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let ln = i + 1;
        let s = line.trim_end_matches('\r');
        if strip(s).is_empty() || lstrip(s).starts_with('#') { continue; }
        if s.starts_with('[') {
            if !s.ends_with(']') { return Err(format!("{source}:{ln}: section header without ']'")); }
            let name = &s[1..s.len() - 1];
            if out.iter().any(|p| p.0 == name) { return Err(format!("{source}:{ln}: section [{name}] twice")); }
            out.push((name.to_string(), Vec::new()));
            seen.clear();
            continue;
        }
        let (k, v) = match s.find(" = ") {
            None => {
                let s2 = rstrip(s);
                if !s2.ends_with(" =") { return Err(format!("{source}:{ln}: no ' = '")); }
                (&s2[..s2.len() - 2], "")
            }
            Some(p) => (&s[..p], &s[p + 3..]),
        };
        if out.is_empty() {
            if k != "format" { return Err(format!("{source}:{ln}: '{k}' before the first section")); }
            if v != SESSION_FORMAT { return Err(format!("{source}:{ln}: unknown format '{v}'")); }
            fmt = true;
            continue;
        }
        if seen.iter().any(|x| x == k) { return Err(format!("{source}:{ln}: key '{k}' twice")); }
        seen.push(k.to_string());
        out.last_mut().unwrap().1.push((k.to_string(), v.to_string()));
    }
    if !fmt { return Err(format!("{source}: no 'format = {SESSION_FORMAT}' line")); }
    Ok(out)
}

pub fn read_session_text(path: &Path) -> Result<Sections, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let s = String::from_utf8(b).map_err(|_| format!("{}: not UTF-8", path.display()))?;
    parse_session_text(&s, &path.display().to_string())
}
