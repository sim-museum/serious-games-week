// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "sections_data.rs"]
mod data;

pub fn show_secs() -> f64 {
    std::env::var("RV_SEGNAME_SECS").or_else(|_| std::env::var("JM_SEGNAME_SECS")).ok().and_then(|v| v.parse().ok()).unwrap_or(6.0)
}
pub fn forced() -> Option<String> { std::env::var("RV_SEGNAME_FORCE").or_else(|_| std::env::var("JM_SEGNAME_FORCE")).ok().filter(|s| !s.is_empty()) }

pub fn label(n: &str) -> String {
    if std::env::var("JM_SEGNAME_EN").map_or(false, |v| v == "0") { return n.to_string(); }
    match data::ENGLISH.iter().find(|(a, _)| *a == n) { Some((_, e)) => format!("{n} ({e})"), None => n.to_string() }
}

fn key(track: &str) -> &str {
    match track { "nurburg" => "nurburgring", "spa67" => "spa", "zandvort" => "zandvoort", t => t }
}

pub fn track_sections(track: &str, laplen: f64) -> Vec<(f64, String)> {
    let Some((_, lap, secs)) = data::SECTIONS.iter().find(|(t, _, _)| *t == key(track)) else { return Vec::new() };
    let k = laplen / lap;
    let mut v: Vec<(f64, String)> = secs.iter().map(|(s, n)| (s * k, label(n))).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

pub fn section_at(secs: &[(f64, String)], s: f64, laplen: f64) -> usize {
    if secs.is_empty() { return 0; }
    let s = s.rem_euclid(laplen);
    let i = secs.partition_point(|e| e.0 <= s);
    if i == 0 { secs.len() } else { i }
}

#[derive(Clone, Debug)]
pub struct Banner { pub cur: usize, pub text: String, pub t0: f64, secs: Vec<(f64, String)>, laplen: f64, track: String }
impl Banner {
    pub fn new(track: &str) -> Banner { Banner { cur: 0, text: String::new(), t0: -1.0e9, secs: Vec::new(), laplen: 0.0, track: track.to_string() } }
    pub fn step(&mut self, s: f64, laplen: f64, t: f64) {
        if laplen > 0.0 && (self.laplen - laplen).abs() > 1e-6 { self.secs = track_sections(&self.track, laplen); self.laplen = laplen; }
        if self.secs.is_empty() { return; }
        let i = section_at(&self.secs, s, laplen);
        if self.cur == 0 { self.cur = i; return; }
        if i == self.cur || section_at(&self.secs, s - 3.0, laplen) != i { return; }
        self.cur = i; self.text = self.secs[i - 1].1.clone(); self.t0 = t;
    }
    pub fn showing(&self, t: f64) -> Option<&str> {
        if let Some(_f) = forced() { return None; }
        let secs = show_secs();
        (!self.secs.is_empty() && secs > 0.0 && (0.0..secs).contains(&(t - self.t0))).then_some(self.text.as_str())
    }
}

