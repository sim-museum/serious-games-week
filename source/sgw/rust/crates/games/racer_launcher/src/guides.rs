// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::val::rnd;

pub const LOR: [(&str, &str); 5] = [("nurburgring", "Nuerburgring"), ("watglen", "WatkinsGlen"), ("monza", "Monza"), ("spa", "Spa"), ("zandvoort", "Zandvoort")];
pub const FS: [(&str, &str); 5] = [("nurburgring", "nurburgring"), ("watglen", "watkinsGlen"), ("monza", "monza"), ("spa", "spa67"), ("zandvoort", "zandvort")];
const RING: [(&str, bool); 23] = [
    ("S\u{fc}dkehre", true), ("Nordkehre", true), ("Hatzenbach", true), ("Flugplatz", true), ("Schwedenkreuz", true), ("Aremberg", true),
    ("Fuchsr\u{f6}hre", true), ("Adenauer Forst", true), ("Metzgesfeld", true), ("Kallenhard", true), ("Wehrseifen", true), ("Ex-M\u{fc}hle", true),
    ("Bergwerk", true), ("Kesselchen", true), ("Karussell", true), ("Hohe Acht", true), ("Wippermann", true), ("Br\u{fc}nnchen", true),
    ("Pflanzgarten I", true), ("Schwalbenschwanz", true), ("D\u{f6}ttinger H\u{f6}he", true), ("Antoniusbuche", false), ("Tiergarten", true),
];
const FIELDS: [(&str, &str); 5] = [("entry", "Entrance speed"), ("through", "Speed through the corner"), ("arrive", "Arrival time at the corner"), ("negotiate", "Time to negotiate the corner"), ("exit", "Exit time of the corner")];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub title: String,
    pub advice: String,
    pub anchor: bool,
    pub section: Option<String>,
    pub entry: Option<f64>,
    pub through: Option<f64>,
    pub arrive: Option<f64>,
    pub negotiate: Option<f64>,
    pub exit: Option<f64>,
    pub s_arrive: Option<f64>,
    pub s_exit: Option<f64>,
    pub you_entry: Option<f64>,
    pub you_min: Option<f64>,
    pub you_time: Option<f64>,
}

pub fn norm(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let f: &str = match c {
            'a'..='z' | '0'..='9' => { out.push(c); continue; }
            'A'..='Z' => { out.push(c.to_ascii_lowercase()); continue; }
            '\u{c0}'..='\u{c5}' | '\u{e0}'..='\u{e5}' | '\u{100}'..='\u{105}' => "a",
            '\u{c7}' | '\u{e7}' | '\u{106}'..='\u{10d}' => "c",
            '\u{10e}' | '\u{10f}' => "d",
            '\u{c8}'..='\u{cb}' | '\u{e8}'..='\u{eb}' | '\u{112}'..='\u{11b}' => "e",
            '\u{11c}'..='\u{123}' => "g",
            '\u{cc}'..='\u{cf}' | '\u{ec}'..='\u{ef}' | '\u{128}'..='\u{130}' => "i",
            '\u{139}' | '\u{13a}' | '\u{13d}' | '\u{13e}' => "l",
            '\u{d1}' | '\u{f1}' | '\u{143}'..='\u{148}' => "n",
            '\u{d2}'..='\u{d6}' | '\u{f2}'..='\u{f6}' | '\u{14c}'..='\u{151}' => "o",
            '\u{154}'..='\u{159}' => "r",
            '\u{15a}'..='\u{161}' => "s",
            '\u{162}'..='\u{165}' => "t",
            '\u{d9}'..='\u{dc}' | '\u{f9}'..='\u{fc}' | '\u{168}'..='\u{173}' => "u",
            '\u{dd}' | '\u{fd}' | '\u{ff}' | '\u{176}'..='\u{178}' => "y",
            '\u{179}'..='\u{17e}' => "z",
            '\u{fb00}' => "ff",
            '\u{fb01}' => "fi",
            '\u{fb02}' => "fl",
            '\u{fb03}' => "ffi",
            '\u{fb04}' => "ffl",
            _ => "",
        };
        out.push_str(f);
    }
    out
}

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

pub fn kph(txt: &str) -> Option<f64> {
    if let Some(m) = re(r"\[(\d+)(?:\s*-\s*(\d+))?\s*kph\]").captures(txt) {
        let a: f64 = m[1].parse().unwrap();
        let b: f64 = m.get(2).map_or(a, |x| x.as_str().parse().unwrap());
        return Some((a + b) / 2.0);
    }
    if let Some(m) = re(r"(\d+)(?:\s*-\s*(\d+))?\s*mph").captures(txt) {
        let a: f64 = m[1].parse().unwrap();
        let b: f64 = m.get(2).map_or(a, |x| x.as_str().parse().unwrap());
        return Some(1.609344 * (a + b) / 2.0);
    }
    None
}
pub fn secs(txt: &str) -> Option<f64> {
    let m = re(r"(?:(\d+)\s*(?::|minutes?)\s*)?(\d+(?:\.\d+)?)\s*sec").captures(txt)?;
    let mins: f64 = m.get(1).map_or(0.0, |x| x.as_str().parse().unwrap());
    Some(60.0 * mins + m[2].parse::<f64>().unwrap())
}

fn strip_the(s: String) -> String {
    if s.starts_with("the") && s.len() > 4 { s[3..].to_string() } else { s }
}
pub fn section_of(title: &str, names: &[String]) -> Option<String> {
    let t = strip_the(norm(title));
    if t == "theloop" || t == "loop" {
        return Some("Carousel".into());
    }
    for n in names {
        let k = strip_the(norm(n));
        let stem = if k.ends_with('s') && k.len() > 4 { &k[..k.len() - 1] } else { &k[..] };
        if !k.is_empty() && (t == k || t.starts_with(&k) || t.contains(&k) || (stem.len() >= 4 && t.contains(stem))) {
            return Some(n.clone());
        }
    }
    None
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

pub fn parse_lor(text: &str, names: &[String], track: Option<&str>) -> Vec<Entry> {
    let text = text.replace('\u{c}', "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let first = re(r"^\s*Entrance speed\s*:");
    let idx: Vec<usize> = (0..lines.len()).filter(|i| first.is_match(lines[*i])).collect();
    let groups: Option<&[(&str, bool)]> = if track == Some("nurburgring") { Some(&RING) } else { None };
    let mut g: i64 = -1;
    let mut section: Option<String> = None;
    let known: BTreeSet<String> = names.iter().map(|n| norm(n)).chain(names.iter().map(|n| norm(&format!("the {n}")))).collect();
    let mut heads: Vec<(usize, String)> = vec![];
    for (i, ln) in lines.iter().enumerate() {
        let s = ln.trim().trim_end_matches(':');
        let n = s.chars().count();
        if n > 2 && n <= 40 && !s.ends_with('.') {
            if let Some(sec) = section_of(s, names) {
                if known.contains(&norm(s)) {
                    heads.push((i, sec));
                }
            }
        }
    }
    let field_re: Vec<(String, Regex)> = FIELDS.iter().map(|(k, p)| (k.to_string(), re(&format!(r"^\s*{p}\s*:")))).collect();
    let corner = re("CORNER");
    let first_corner = re(r"^(FIRST (CORNER|TURN)|THE MAIN STRAIGHT)");
    let this_is_when = re(r"^\*?This is when");
    let mut out = vec![];
    for (q, &i) in idx.iter().enumerate() {
        let mut e = Entry::default();
        let mut j = i as i64 - 1;
        while j >= 0 && (lines[j as usize].trim().is_empty() || is_digits(lines[j as usize].trim())) {
            j -= 1;
        }
        let title = if j >= 0 { lines[j as usize].trim().trim_end_matches(':').to_string() } else { String::new() };
        e.title = title.clone();
        if let Some(gr) = groups {
            if first_corner.is_match(&title) && ((g + 1) as usize) < gr.len() {
                g += 1;
                section = Some(gr[g as usize].0.to_string());
                e.anchor = gr[g as usize].1;
            }
        } else {
            let prev = section.clone();
            for (h, s) in &heads {
                if (*h as i64) <= j {
                    section = Some(s.clone());
                }
            }
            let sec = section_of(&title, names);
            if sec.is_some() && !corner.is_match(&title) {
                section = sec;
            }
            e.anchor = section.is_some() && section != prev;
        }
        e.section = section.clone();
        let mut k = i;
        for (key, r) in &field_re {
            while k < lines.len().min(i + 12) && !r.is_match(lines[k]) {
                k += 1;
            }
            let v = if k < lines.len() && r.is_match(lines[k]) {
                let val = lines[k].split_once(':').unwrap().1;
                k += 1;
                Some(val)
            } else {
                None
            };
            let num = v.and_then(|val| if key == "entry" || key == "through" { kph(val) } else { secs(val) });
            match key.as_str() {
                "entry" => e.entry = num,
                "through" => e.through = num,
                "arrive" => e.arrive = num,
                "negotiate" => e.negotiate = num,
                _ => e.exit = num,
            }
        }
        let nxt = if q + 1 < idx.len() { idx[q + 1] } else { lines.len() };
        let mut stop = nxt as i64 - 1;
        while stop > k as i64 && (lines[stop as usize].trim().is_empty() || is_digits(lines[stop as usize].trim())) {
            stop -= 1;
        }
        let body: Vec<&str> = if (k as i64) < stop { lines[k..stop as usize].iter().map(|l| l.trim()).collect() } else { vec![] };
        let body: Vec<&str> = body.into_iter().filter(|b| !b.is_empty() && !b.starts_with("Click here") && !b.starts_with("LOR - ") && !this_is_when.is_match(b) && !is_digits(b)).collect();
        e.advice = body.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        out.push(e);
    }
    out
}

pub fn current_sections(jl: &Path, track: &str, laplen: f64, fallback: &[(f64, String)]) -> Vec<(f64, String)> {
    let Ok(src) = std::fs::read_to_string(jl) else { return fallback.to_vec() };
    let pat = format!(r#"(?s)"{}"\s*=>\s*\(lap\s*=\s*([\d.]+),\s*secs\s*=\s*\[(.*?)\]\)"#, regex::escape(track));
    let Some(m) = re(&pat).captures(&src) else { return fallback.to_vec() };
    let k = laplen / m[1].parse::<f64>().unwrap();
    re(r#"(?s)\(([\d.]+),\s*"((?:[^"\\]|\\.)*)"\)"#).captures_iter(&m[2]).map(|c| (c[1].parse::<f64>().unwrap() * k, c[2].replace("\\\"", "\""))).collect()
}

pub struct Lap {
    pub dist: Vec<f64>,
    pub time: Vec<f64>,
    pub kmh: Vec<f64>,
}

pub fn place(entries: &mut [Entry], lap: &Lap, sections: &[(f64, String)], guide_lap: Option<f64>) {
    let start: HashMap<&str, f64> = sections.iter().map(|(s, n)| (n.as_str(), *s)).collect();
    let (t, d) = (&lap.time, &lap.dist);
    let dm = if d.len() > 1 { d[1] - d[0] } else { 1.0 };
    let t_at = |s: f64| t[(rnd(s / dm) as i64).max(0).min(t.len() as i64 - 1) as usize];
    let s_at = |tt: f64| {
        for k in 1..t.len() {
            if t[k] >= tt {
                let f = if t[k] > t[k - 1] { (tt - t[k - 1]) / (t[k] - t[k - 1]) } else { 0.0 };
                return d[k - 1] + f * (d[k] - d[k - 1]);
            }
        }
        *d.last().unwrap()
    };
    let last = entries.iter().map(|e| e.exit.unwrap_or(0.0)).fold(f64::NEG_INFINITY, f64::max);
    let last = if entries.is_empty() { 0.0 } else { last };
    let gl = match guide_lap { Some(g) if g != 0.0 => g, _ => last + 2.0 };
    let mut pins = vec![(0.0, 0.0)];
    for e in entries.iter() {
        if e.anchor && e.arrive.is_some() {
            if let Some(&st) = e.section.as_deref().and_then(|s| start.get(s)) {
                if st > 1.0 {
                    pins.push((e.arrive.unwrap(), t_at(st)));
                }
            }
        }
    }
    pins.push((gl, *t.last().unwrap()));
    let mut mono = vec![pins[0]];
    for p in &pins[1..] {
        if p.0 > mono.last().unwrap().0 && p.1 > mono.last().unwrap().1 {
            mono.push(*p);
        }
    }
    let drv = |g: f64| {
        for w in mono.windows(2) {
            let ((g0, t0), (g1, t1)) = (w[0], w[1]);
            if g <= g1 {
                return t0 + (g - g0) / (g1 - g0) * (t1 - t0);
            }
        }
        mono.last().unwrap().1
    };
    for e in entries.iter_mut() {
        e.s_arrive = e.arrive.map(|g| s_at(drv(g)));
        e.s_exit = e.exit.map(|g| s_at(drv(g)));
    }
}

pub fn compare(entries: &[Entry], lap: &Lap) -> Vec<Entry> {
    let (v, t) = (&lap.kmh, &lap.time);
    let dm = lap.dist[1] - lap.dist[0];
    entries
        .iter()
        .map(|e| {
            let mut r = e.clone();
            let (Some(a), Some(b)) = (e.s_arrive, e.s_exit) else { return r };
            let ka0 = (a / dm) as i64;
            let kb = ((b / dm) as i64).max(ka0 + 1).min(v.len() as i64 - 1);
            let ka = ka0.min(kb - 1);
            let lo = (ka - (250.0 / dm) as i64).max(0);
            let pre = &v[lo as usize..((ka + 1) as usize).min(v.len())];
            r.you_entry = pre.iter().cloned().fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x))));
            r.you_min = v[ka as usize..=kb as usize].iter().cloned().fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))));
            r.you_time = Some(t[kb as usize] - t[ka as usize]);
            r
        })
        .collect()
}

pub fn guide_lap(text: &str) -> Option<f64> {
    let m = re(r"replay is (\d+):(\d+\.\d+)").captures(text)?;
    Some(60.0 * m[1].parse::<f64>().unwrap() + m[2].parse::<f64>().unwrap())
}
pub fn replay_lap_text(text: &str) -> Option<String> {
    re(r"replay is (\d+:\d+\.\d+)").captures(text).map(|m| m[1].to_string())
}

pub fn pdf_text(path: &Path) -> Option<String> {
    let out = std::process::Command::new("pdftotext").args(["-layout"]).arg(path).arg("-").output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}
pub fn guide_paths(docs: &Path, track: &str) -> (Option<PathBuf>, Option<PathBuf>) {
    let lor = LOR.iter().find(|x| x.0 == track).map(|x| docs.join("trackGuidesAndSetups_LOR").join(format!("CLASSIC_trackguide_{}_by_LOR.pdf", x.1))).filter(|p| p.is_file());
    let fs = FS.iter().find(|x| x.0 == track).map(|x| docs.join("trackGuides_fs").join(format!("fs_{}TrackGuide.pdf", x.1))).filter(|p| p.is_file());
    (lor, fs)
}
pub fn fs_prose(text: &str) -> String {
    let dt = re(r"\d+/\d+/\d+, \d+:\d+");
    let pg = re(r"^\d+ of \d+");
    let body: Vec<&str> = text
        .split('\n')
        .filter(|l| !l.trim().is_empty() && !l.contains("translate.google") && !pg.is_match(l) && !dt.is_match(l) && l.trim() != "back" && l.trim() != "Home")
        .map(|l| l.trim())
        .collect();
    body.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}
