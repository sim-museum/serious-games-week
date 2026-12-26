// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub level: usize,
    pub heading: String,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

pub fn parse(md: &str) -> Vec<Section> {
    let mut heads: Vec<(usize, usize, String)> = vec![];
    let mut off = 0;
    for line in md.split_inclusive('\n') {
        let t = line.trim_end();
        let level = if t.starts_with("### ") { 3 } else if t.starts_with("## ") { 2 } else if t.starts_with("# ") { 1 } else { 0 };
        if level > 0 {
            heads.push((level, off, t.trim_start_matches('#').trim().to_string()));
        }
        off += line.len();
    }
    let mut out = vec![];
    for (i, (level, start, heading)) in heads.iter().enumerate() {
        if *level < 2 {
            continue;
        }
        let end = heads[i + 1..].iter().find(|h| h.0 <= *level).map_or(md.len(), |h| h.1);
        out.push(Section { level: *level, heading: heading.clone(), text: md[*start..end].trim_end().to_string(), start: *start, end });
    }
    out
}

fn overlaps(a: &Section, b: &Section) -> bool {
    a.start < b.end && b.start < a.end
}

pub fn pick<'a>(sections: &'a [Section], keys: &[String], cap_chars: usize) -> Vec<&'a Section> {
    let mut out: Vec<&Section> = vec![];
    let mut used = 0;
    for k in keys {
        let k = k.to_lowercase();
        let Some(s) = sections.iter().find(|s| s.heading.to_lowercase().contains(&k) && !out.iter().any(|o| overlaps(o, s))) else {
            continue;
        };
        if used + s.text.len() + 2 > cap_chars {
            continue;
        }
        used += s.text.len() + 2;
        out.push(s);
    }
    out
}

pub fn in_document_order<'a>(picked: &[&'a Section]) -> Vec<&'a Section> {
    let mut v = picked.to_vec();
    v.sort_by_key(|s| s.start);
    v
}
