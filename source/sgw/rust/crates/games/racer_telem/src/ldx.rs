// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LdxInfo {
    pub details: Vec<(String, String)>,
    pub beacons: Vec<f64>,
}

pub fn xml_esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' => o.push_str("&quot;"), _ => o.push(c) }
    }
    o
}

pub fn xml_unesc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut r = s;
    while let Some(c) = r.chars().next() {
        if let Some(t) = r.strip_prefix("&quot;") { o.push('"'); r = t; }
        else if let Some(t) = r.strip_prefix("&lt;") { o.push('<'); r = t; }
        else if let Some(t) = r.strip_prefix("&gt;") { o.push('>'); r = t; }
        else if let Some(t) = r.strip_prefix("&amp;") { o.push('&'); r = t; }
        else { o.push(c); r = &r[c.len_utf8()..]; }
    }
    o
}

pub fn write_ldx_string(x: &LdxInfo) -> Result<String, String> {
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\"?>\n");
    s.push_str("<LDXFile Locale=\"English_Australia.1252\" DefaultLocale=\"C\" Version=\"1.6\">\n");
    s.push_str(" <Layers>\n  <Layer>\n   <MarkerBlock>\n    <MarkerGroup Name=\"Beacons\" Index=\"3\">\n");
    for (i, t) in x.beacons.iter().enumerate() {
        let r = (t * 1e6).round_ties_even();
        if !r.is_finite() || r < -9.223372036854775808e18 || r >= 9.223372036854775808e18 {
            return Err(format!(".ldx log: beacon time {t} cannot be written"));
        }
        s.push_str(&format!("     <Marker Version=\"100\" ClassName=\"BCN\" Name=\"Manual.{}\" Flags=\"77\" Time=\"{}\"/>\n", i + 1, r as i64));
    }
    s.push_str("    </MarkerGroup>\n   </MarkerBlock>\n   <RangeBlock/>\n  </Layer>\n  <Details>\n");
    for (k, v) in &x.details {
        s.push_str(&format!("   <String Id=\"{}\" Value=\"{}\"/>\n", xml_esc(k), xml_esc(v)));
    }
    s.push_str("  </Details>\n </Layers>\n</LDXFile>\n");
    Ok(s)
}

pub fn write_ldx(path: &Path, x: &LdxInfo) -> Result<(), String> {
    let s = write_ldx_string(x)?;
    std::fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

fn is_word(c: char) -> bool { c.is_alphanumeric() || c == '_' }

fn tryparse_f64(s: &str) -> Option<f64> {
    let t = crate::strip(s);
    if t.is_empty() || t.contains(|c: char| c == '_' || c.is_whitespace()) { return None; }
    t.parse::<f64>().ok()
}

fn attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let pat = format!("{name}=\"");
    let mut from = 0;
    while let Some(p) = attrs[from..].find(&pat) {
        let at = from + p;
        let before_ok = attrs[..at].chars().next_back().map_or(true, |c| !is_word(c));
        if before_ok {
            let rest = &attrs[at + pat.len()..];
            if let Some(e) = rest.find('"') { return Some(&rest[..e]); }
            return None;
        }
        from = at + 1;
    }
    None
}

pub fn read_ldx_str(s: &str, what: &str) -> Result<LdxInfo, String> {
    if !s.contains("<LDXFile") { return Err(format!(".ldx log {what}: no LDXFile element")); }
    if !s.contains("</LDXFile>") { return Err(format!(".ldx log {what}: truncated (no closing LDXFile)")); }
    let mut beacons = Vec::new();
    let mut from = 0;
    while let Some(p) = s[from..].find("<Marker") {
        let at = from + p + "<Marker".len();
        let next = s[at..].chars().next();
        if next.map_or(true, is_word) { from = at; continue; }
        let Some(e) = s[at..].find('>') else { break };
        let attrs = &s[at..at + e];
        from = at + e + 1;
        let t = attr(attrs, "Time").ok_or_else(|| format!(".ldx log {what}: marker without a Time"))?;
        let v = tryparse_f64(t).ok_or_else(|| format!(".ldx log {what}: bad marker time \"{t}\""))?;
        beacons.push(v / 1e6);
    }
    let mut details = Vec::new();
    let mut from = 0;
    while let Some(p) = s[from..].find("<String") {
        let start = from + p;
        let mut i = start + "<String".len();
        let try_one = |i0: usize| -> Option<(String, String, usize)> {
            let r = &s[i0..];
            let r2 = r.trim_start_matches(|c: char| c.is_whitespace());
            if r2.len() == r.len() { return None; }
            let r3 = r2.strip_prefix("Id=\"")?;
            let e1 = r3.find('"')?;
            let id = &r3[..e1];
            let r4 = &r3[e1 + 1..];
            let r5 = r4.trim_start_matches(|c: char| c.is_whitespace());
            if r5.len() == r4.len() { return None; }
            let r6 = r5.strip_prefix("Value=\"")?;
            let e2 = r6.find('"')?;
            let consumed = s.len() - r6.len() + e2 + 1;
            Some((xml_unesc(id), xml_unesc(&r6[..e2]), consumed))
        };
        match try_one(i) {
            Some((k, v, end)) => { details.push((k, v)); i = end; }
            None => { i = start + 1; }
        }
        from = i;
    }
    Ok(LdxInfo { details, beacons })
}

pub fn read_ldx(path: &Path) -> Result<LdxInfo, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let s = String::from_utf8(b).map_err(|_| format!("{}: not UTF-8", path.display()))?;
    read_ldx_str(&s, &path.display().to_string())
}
