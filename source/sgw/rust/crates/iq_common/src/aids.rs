// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AidDef {
    pub id: &'static str,
    pub label: &'static str,
}

pub const NOT_TOLD: &str = "?";
pub const NOT_TOLD_TEXT: &str = "not told (an older version)";

pub const MAX_IDS: usize = 24;
pub const MAX_ID: usize = 24;

pub fn encode<'a>(ids: impl IntoIterator<Item = &'a String>) -> String {
    let set: BTreeSet<&String> = ids.into_iter().collect();
    set.into_iter().map(|s| s.as_str()).collect::<Vec<_>>().join(",")
}

pub fn decode(line: &str) -> BTreeSet<String> {
    clean(line.split(','))
}

pub fn clean<'a>(ids: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    ids.into_iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty() && s.len() <= MAX_ID && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .take(MAX_IDS)
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    Unknown,
    Ids(BTreeSet<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AidSeat {
    pub key: String,
    pub name: String,
    pub colour: [u8; 3],
    pub told: Told,
    pub derived: BTreeSet<String>,
}

impl AidSeat {
    pub fn on(&self) -> BTreeSet<String> {
        let mut s = self.derived.clone();
        if let Told::Ids(t) = &self.told {
            s.extend(t.iter().cloned());
        }
        s
    }

    pub fn unknown(&self) -> bool {
        self.told == Told::Unknown
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Badge {
    pub aid: String,
    pub label: String,
    pub key: String,
    pub name: String,
    pub colour: [u8; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct StripRow {
    pub key: String,
    pub name: String,
    pub colour: [u8; 3],
    pub text: String,
    pub any: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Span {
    key: String,
    aid: String,
    from: u64,
    to: Option<u64>,
    from_at: String,
    to_at: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AidVisibility {
    #[default]
    Live,
    AfterGame,
}

#[derive(Clone, Debug, Default)]
pub struct AidBoard {
    defs: Vec<AidDef>,
    visibility: AidVisibility,
    seats: Vec<AidSeat>,
    spans: Vec<Span>,
    now: u64,
    start: u64,
    moment: String,
    gone: Vec<AidSeat>,
    host_off: bool,
    rule: Vec<(bool, u64, String)>,
}

pub const RULE_KEY: &str = "*";
pub const RULE_TEXT: &str = "aids off for everyone";

impl AidBoard {
    pub fn new(defs: &[AidDef]) -> AidBoard {
        AidBoard { defs: defs.to_vec(), ..Default::default() }
    }

    pub fn defs(&self) -> &[AidDef] {
        &self.defs
    }

    pub fn with_visibility(mut self, v: AidVisibility) -> AidBoard {
        self.visibility = v;
        self
    }

    pub fn set_visibility(&mut self, v: AidVisibility) {
        self.visibility = v;
    }

    pub fn visibility(&self) -> AidVisibility {
        self.visibility
    }

    pub fn live(&self) -> bool {
        self.visibility == AidVisibility::Live
    }

    pub fn label(&self, id: &str) -> String {
        if id == NOT_TOLD {
            return NOT_TOLD_TEXT.into();
        }
        self.defs.iter().find(|d| d.id == id).map(|d| d.label.to_string()).unwrap_or_else(|| id.replace('_', " "))
    }

    pub fn restart(&mut self, now: u64) {
        self.spans.clear();
        self.gone.clear();
        self.rule.clear();
        if self.host_off {
            self.rule.push((true, now, self.moment.clone()));
        }
        self.now = now;
        self.start = now;
        let open: Vec<(String, String)> = self.seats.iter().flat_map(|s| Self::shown(s).into_iter().map(move |a| (s.key.clone(), a))).collect();
        for (key, aid) in open {
            self.spans.push(Span { key, aid, from: now, to: None, from_at: self.moment.clone(), to_at: None });
        }
    }

    pub fn set_moment(&mut self, now: u64, moment: &str) {
        self.set_now(now);
        self.moment = moment.to_string();
    }

    pub fn moment(&self) -> &str {
        &self.moment
    }

    pub fn set_host_off(&mut self, off: bool) -> bool {
        if self.host_off == off {
            return false;
        }
        self.host_off = off;
        self.rule.push((off, self.now, self.moment.clone()));
        true
    }

    pub fn host_off(&self) -> bool {
        self.host_off
    }

    pub fn breaking_rule(&self) -> Vec<&AidSeat> {
        if !self.host_off {
            return vec![];
        }
        self.seats.iter().filter(|s| !Self::shown(s).is_empty()).collect()
    }

    pub fn set_now(&mut self, now: u64) {
        self.now = now.max(self.start);
    }

    pub fn now(&self) -> u64 {
        self.now
    }

    pub fn seats(&self) -> &[AidSeat] {
        &self.seats
    }

    pub fn seat(&self, key: &str) -> Option<&AidSeat> {
        self.seats.iter().find(|s| s.key == key)
    }

    pub fn set_seat(&mut self, key: &str, name: &str, colour: [u8; 3]) {
        match self.seats.iter_mut().find(|s| s.key == key) {
            Some(s) => {
                s.name = name.to_string();
                s.colour = colour;
            }
            None => {
                self.gone.retain(|g| g.key != key);
                let s = AidSeat { key: key.to_string(), name: name.to_string(), colour, told: Told::Unknown, derived: BTreeSet::new() };
                self.open_spans(&s);
                self.seats.push(s);
            }
        }
    }

    pub fn remove_seat(&mut self, key: &str) {
        if let Some(i) = self.seats.iter().position(|s| s.key == key) {
            let s = self.seats.remove(i);
            self.close_spans(key, &BTreeSet::new());
            self.gone.push(s);
        }
    }

    pub fn keep_seats(&mut self, keys: &[&str]) {
        let gone: Vec<String> = self.seats.iter().filter(|s| !keys.contains(&s.key.as_str())).map(|s| s.key.clone()).collect();
        for k in gone {
            self.remove_seat(&k);
        }
    }

    pub fn tell(&mut self, key: &str, ids: Option<BTreeSet<String>>) -> bool {
        let told = match ids {
            Some(ids) => Told::Ids(ids),
            None => Told::Unknown,
        };
        self.update(key, |s| s.told = told)
    }

    pub fn derive(&mut self, key: &str, ids: BTreeSet<String>) -> bool {
        self.update(key, |s| s.derived = ids)
    }

    pub fn shown_of(&self, key: &str) -> BTreeSet<String> {
        self.seat(key).map(Self::shown).unwrap_or_default()
    }

    fn shown(s: &AidSeat) -> BTreeSet<String> {
        let mut v = s.on();
        if s.unknown() {
            v.insert(NOT_TOLD.to_string());
        }
        v
    }

    fn update(&mut self, key: &str, f: impl FnOnce(&mut AidSeat)) -> bool {
        let Some(s) = self.seats.iter_mut().find(|s| s.key == key) else { return false };
        let before = Self::shown(s);
        f(s);
        let after = Self::shown(s);
        if before == after {
            return false;
        }
        let s = s.clone();
        self.close_spans(key, &after);
        self.open_spans(&s);
        true
    }

    fn open_spans(&mut self, s: &AidSeat) {
        for aid in Self::shown(s) {
            if !self.spans.iter().any(|p| p.key == s.key && p.aid == aid && p.to.is_none()) {
                self.spans.push(Span { key: s.key.clone(), aid, from: self.now, to: None, from_at: self.moment.clone(), to_at: None });
            }
        }
    }

    fn close_spans(&mut self, key: &str, keep: &BTreeSet<String>) {
        let now = self.now;
        let at = self.moment.clone();
        for p in self.spans.iter_mut().filter(|p| p.key == key && p.to.is_none() && !keep.contains(&p.aid)) {
            p.to = Some(now);
            p.to_at = Some(at.clone());
        }
    }

    pub fn badges(&self, viewer: &str) -> Vec<Badge> {
        let mut v = vec![];
        if !self.live() {
            return v;
        }
        for s in self.seats.iter().filter(|s| s.key != viewer) {
            for aid in self.ordered(&Self::shown(s)) {
                v.push(Badge { label: self.label(&aid), aid, key: s.key.clone(), name: s.name.clone(), colour: s.colour });
            }
        }
        v
    }

    fn ordered(&self, set: &BTreeSet<String>) -> Vec<String> {
        let mut v: Vec<String> = self.defs.iter().filter(|d| set.contains(d.id)).map(|d| d.id.to_string()).collect();
        v.extend(set.iter().filter(|a| a.as_str() != NOT_TOLD && !self.defs.iter().any(|d| d.id == a.as_str())).cloned());
        if set.contains(NOT_TOLD) {
            v.push(NOT_TOLD.into());
        }
        v
    }

    pub fn text_of(&self, key: &str) -> String {
        let Some(s) = self.seat(key) else { return String::new() };
        let shown = Self::shown(s);
        if shown.is_empty() {
            return "none".into();
        }
        self.ordered(&shown).iter().map(|a| self.label(a)).collect::<Vec<_>>().join(", ")
    }

    pub fn strip(&self, viewer: &str) -> Vec<StripRow> {
        let mut v: Vec<StripRow> = vec![];
        if self.host_off && !self.seats.is_empty() {
            v.push(StripRow { key: RULE_KEY.into(), name: "Host".into(), colour: [150, 150, 150], text: RULE_TEXT.into(), any: false });
        }
        if !self.live() {
            return v;
        }
        v.extend(self.seats.iter().filter(|s| s.key != viewer).map(|s| {
            let any = !Self::shown(s).is_empty();
            let text = if self.host_off && any { format!("against the host's rule: {}", self.text_of(&s.key)) } else { self.text_of(&s.key) };
            StripRow { key: s.key.clone(), name: s.name.clone(), colour: s.colour, text, any }
        }));
        v
    }

    pub fn any_for(&self, viewer: &str) -> bool {
        self.live() && self.seats.iter().any(|s| s.key != viewer && !Self::shown(s).is_empty())
    }

    pub fn used_between(&self, key: &str, from: u64, to: u64) -> Vec<String> {
        let set: BTreeSet<String> = self
            .spans
            .iter()
            .filter(|p| p.key == key && p.from <= to && p.to.unwrap_or(u64::MAX) >= from)
            .map(|p| p.aid.clone())
            .collect();
        self.ordered(&set).iter().map(|a| self.label(a)).collect()
    }

    pub fn ticks_on(&self, key: &str, aid: &str, end: u64) -> u64 {
        let mut r: Vec<(u64, u64)> = self
            .spans
            .iter()
            .filter(|p| p.key == key && p.aid == aid)
            .filter(|p| !(p.aid == NOT_TOLD && p.to == Some(p.from)))
            .map(|p| (p.from.max(self.start), p.to.unwrap_or(end).min(end)))
            .filter(|(a, b)| a <= b)
            .collect();
        r.sort();
        let (mut n, mut upto): (u64, Option<u64>) = (0, None);
        for (a, b) in r {
            let a = match upto {
                Some(u) if a <= u => u + 1,
                _ => a,
            };
            if a <= b {
                n += b - a + 1;
                upto = Some(b);
            }
        }
        n
    }

    fn everyone(&self) -> Vec<&AidSeat> {
        self.seats.iter().chain(self.gone.iter()).collect()
    }

    pub fn report(&self, end: u64, unit: &str) -> Vec<ReportLine> {
        let total = end.saturating_sub(self.start) + 1;
        self.everyone()
            .into_iter()
            .map(|s| {
                let ids: BTreeSet<String> = self.spans.iter().filter(|p| p.key == s.key).map(|p| p.aid.clone()).collect();
                let uses: Vec<(String, u64)> = self.ordered(&ids).into_iter().map(|a| (self.label(&a), self.ticks_on(&s.key, &a, end))).filter(|(_, n)| *n > 0).collect();
                let text = if uses.is_empty() {
                    "no aids".to_string()
                } else {
                    uses.iter().map(|(l, n)| format!("{l} {}", share_text(*n, total, unit))).collect::<Vec<_>>().join("; ")
                };
                ReportLine { key: s.key.clone(), name: s.name.clone(), colour: s.colour, uses, total, text }
            })
            .collect()
    }

    pub fn timeline(&self) -> Vec<TimelineLine> {
        let mut v: Vec<&Span> = self.spans.iter().filter(|p| !(p.aid == NOT_TOLD && p.to == Some(p.from))).collect();
        v.sort_by_key(|p| p.from);
        let name = |k: &str| self.everyone().into_iter().find(|s| s.key == k).map(|s| (s.name.clone(), s.colour)).unwrap_or_default();
        let rule: Vec<TimelineLine> = self
            .rule
            .iter()
            .map(|(off, t, at)| {
                let at = if at.is_empty() { "the start".to_string() } else { at.clone() };
                let text = if *off { format!("The host turned aids off for everyone at {at}") } else { format!("The host allowed aids again at {at}") };
                TimelineLine { key: RULE_KEY.into(), name: "Host".into(), colour: [150, 150, 150], aid: String::new(), label: String::new(), from: *t, to: None, from_at: at, to_at: None, text }
            })
            .collect();
        let mut out: Vec<TimelineLine> = v
            .into_iter()
            .map(|p| {
                let (who, colour) = name(&p.key);
                let from = if p.from_at.is_empty() { "the start".to_string() } else { p.from_at.clone() };
                let to = match &p.to_at {
                    Some(t) if t == &p.from_at && !t.is_empty() => String::new(),
                    Some(t) if !t.is_empty() => t.clone(),
                    _ => "the end".to_string(),
                };
                let text = if p.aid == NOT_TOLD {
                    if to.is_empty() { format!("{who}'s computer did not tell its aids at {from}") } else { format!("{who}'s computer did not tell its aids from {from} to {to}") }
                } else if to.is_empty() {
                    format!("{who} had {} on at {from}", self.label(&p.aid))
                } else {
                    format!("{who} had {} on from {from} to {to}", self.label(&p.aid))
                };
                TimelineLine { key: p.key.clone(), name: who, colour, aid: p.aid.clone(), label: self.label(&p.aid), from: p.from, to: p.to, from_at: p.from_at.clone(), to_at: p.to_at.clone(), text }
            })
            .collect();
        out.extend(rule);
        out.sort_by_key(|l| l.from);
        out
    }

    pub fn on_now(&self, key: &str) -> Vec<String> {
        let Some(s) = self.seat(key) else { return vec![] };
        self.ordered(&s.on()).iter().map(|a| self.label(a)).collect()
    }

    pub fn report_lines(&self, end: u64, unit: &str) -> Vec<String> {
        self.report(end, unit).into_iter().map(|r| format!("{}: {}", r.name, r.text)).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportLine {
    pub key: String,
    pub name: String,
    pub colour: [u8; 3],
    pub uses: Vec<(String, u64)>,
    pub total: u64,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineLine {
    pub key: String,
    pub name: String,
    pub colour: [u8; 3],
    pub aid: String,
    pub label: String,
    pub from: u64,
    pub to: Option<u64>,
    pub from_at: String,
    pub to_at: Option<String>,
    pub text: String,
}

pub fn share_text(n: u64, total: u64, unit: &str) -> String {
    let unit = if total == 1 { unit.strip_suffix('s').unwrap_or(unit) } else { unit };
    if n >= total {
        return format!("throughout ({total} {unit})");
    }
    let pct = (n as f64 * 100.0 / total.max(1) as f64).round() as u64;
    format!("in {n} of {total} {unit} ({pct}%)")
}

pub fn colour_of(name: &str) -> [u8; 3] {
    match name.to_ascii_lowercase().as_str() {
        "red" => [0xe0, 0x3a, 0x3a],
        "green" => [0x2e, 0xb8, 0x4a],
        "blue" => [0x3a, 0x7b, 0xf0],
        "yellow" => [0xf0, 0xc8, 0x20],
        "orange" => [0xf0, 0x8a, 0x20],
        "purple" => [0x9a, 0x4a, 0xe0],
        "cyan" => [0x20, 0xc8, 0xd8],
        "pink" => [0xf0, 0x6a, 0xb8],
        "white" => [0xf0, 0xf0, 0xf0],
        "black" => [0x30, 0x30, 0x30],
        s if s.starts_with('#') && s.len() == 7 => {
            let h = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0x80);
            [h(1), h(3), h(5)]
        }
        _ => [0x3a, 0x7b, 0xf0],
    }
}

