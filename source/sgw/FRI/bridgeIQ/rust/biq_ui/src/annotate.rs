// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::pavlicek;
use biq_core::play::dd_cards::Lost;
use biq_core::scoring::diff_to_imps;
use biq_core::sgw::{self, PairConventions, Section, SgwBoard, SgwFile};
use std::collections::BTreeMap;

pub const LABEL_COMPARISON: &str = "AI comparison";
pub const LABEL_ANALYSIS: &str = "AI analysis";
pub const LABEL_PLAN: &str = "Strategy plan";
pub const PROGRAM: &str = "Serious Games Week Bridge";
const SEAT_WORDS: [&str; 4] = ["North", "East", "South", "West"];
const SYM: [char; 4] = ['\u{2660}', '\u{2665}', '\u{2666}', '\u{2663}'];

#[derive(Clone, Debug, PartialEq)]
pub struct Signal {
    pub seat: Seat,
    pub trick: usize,
    pub card: Card,
    pub meaning: String,
    pub honest: Option<bool>,
    pub expected: Option<Card>,
}

#[derive(Clone, Debug, Default)]
pub struct Room {
    pub players: [String; 4],
    pub auction: Vec<Bid>,
    pub tricks: Vec<Trick>,
    pub contract: Option<Contract>,
    pub declarer_tricks: i64,
    pub ns_score: i64,
    pub ns_system: String,
    pub ew_system: String,
    pub lost: Option<Vec<Lost>>,
    pub signals: Vec<Signal>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AiText {
    pub kind: String,
    pub writer: String,
    pub text: String,
    pub made_for: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dd {
    pub table: [[Option<i32>; 5]; 4],
    pub par_score: String,
    pub par_contracts: String,
}

#[derive(Clone, Debug)]
pub struct Facts {
    pub board: i64,
    pub dealer: Seat,
    pub vul: Vulnerability,
    pub hands: [Vec<Card>; 4],
    pub when: [i32; 5],
    pub event: String,
    pub scoring: String,
    pub human: Seat,
    pub human_name: String,
    pub conventions: [PairConventions; 2],
    pub open: Room,
    pub closed: Option<Room>,
    pub dd: Option<Dd>,
    pub ai: Vec<AiText>,
    pub table_notes: Vec<String>,
    pub variations: Vec<crate::variations::Variation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    Trick(usize),
    Call(usize),
    Other(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub n: usize,
    pub who: Option<Seat>,
    pub when: When,
    pub closed: bool,
    pub played: String,
    pub better: String,
    pub cost: String,
    pub why: String,
}

impl Point {
    pub fn head(&self) -> String {
        let who = self.who.map(|s| SEAT_WORDS[s as usize].to_string()).unwrap_or_else(|| "?".into());
        let when = match &self.when {
            When::Trick(t) => format!("trick {t}"),
            When::Call(c) => format!("call {c}"),
            When::Other(o) => o.clone(),
        };
        format!("{}. {who}, {when} ({} room)", self.n, if self.closed { "closed" } else { "open" })
    }
    pub fn body(&self) -> String {
        let mut v = vec![];
        for (k, t) in [("Played", &self.played), ("Better", &self.better), ("Cost", &self.cost), ("Why", &self.why)] {
            if !t.trim().is_empty() {
                v.push(format!("{k}: {}", t.trim()));
            }
        }
        v.join(" ")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parsed {
    pub verdict: String,
    pub points: Vec<Point>,
    pub takeaway: String,
    pub writer: String,
    pub other: Vec<String>,
}

fn parse_head(line: &str) -> Option<Point> {
    let (n, rest) = line.split_once(". ")?;
    let n: usize = n.trim().parse().ok()?;
    let (who, rest) = rest.split_once(", ")?;
    let (when, room) = rest.rsplit_once(" (")?;
    let room = room.strip_suffix(')')?.trim().to_ascii_lowercase();
    let who = who.trim().chars().next().and_then(seat_from_char);
    let when = when.trim();
    let when = if let Some(t) = when.strip_prefix("trick ").and_then(|t| t.trim().parse().ok()) {
        When::Trick(t)
    } else if let Some(c) = when.strip_prefix("call #").or_else(|| when.strip_prefix("call ")).and_then(|c| c.trim().parse().ok()) {
        When::Call(c)
    } else {
        When::Other(when.to_string())
    };
    Some(Point { n, who, when, closed: room.starts_with("closed"), played: String::new(), better: String::new(), cost: String::new(), why: String::new() })
}

pub fn parse_ai(text: &str) -> Parsed {
    let mut p = Parsed::default();
    let mut field: u8 = 0;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            field = 0;
            continue;
        }
        if let Some(v) = line.strip_prefix("Verdict:") {
            p.verdict = v.trim().to_string();
            field = 1;
        } else if let Some(v) = line.strip_prefix("Takeaway:") {
            p.takeaway = v.trim().to_string();
            field = 2;
        } else if let Some(v) = line.strip_prefix("written by:") {
            p.writer = v.trim().to_string();
            field = 0;
        } else if let Some(pt) = parse_head(line).filter(|_| raw.starts_with(|c: char| c.is_ascii_digit())) {
            p.points.push(pt);
            field = 0;
        } else if let (Some(pt), Some((k0, _))) = (p.points.last_mut(), line.split_once(':').filter(|(k, _)| ["Played", "Better", "Cost", "Why"].contains(&k.trim()))) {
            let segs: Vec<&str> = if k0.trim() == "Why" { vec![line] } else { line.split(crate::ai::SEP).collect() };
            for seg in segs {
                let Some((k, v)) = seg.split_once(':').filter(|(k, _)| ["Played", "Better", "Cost", "Why"].contains(&k.trim())) else {
                    continue;
                };
                let v = v.trim().to_string();
                match k.trim() {
                    "Played" => (pt.played, field) = (v, 3),
                    "Better" => (pt.better, field) = (v, 4),
                    "Cost" => (pt.cost, field) = (v, 5),
                    _ => (pt.why, field) = (v, 6),
                }
            }
        } else {
            let add = |s: &mut String| {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(line);
            };
            match (field, p.points.last_mut()) {
                (1, _) => add(&mut p.verdict),
                (2, _) => add(&mut p.takeaway),
                (3, Some(pt)) => add(&mut pt.played),
                (4, Some(pt)) => add(&mut pt.better),
                (5, Some(pt)) => add(&mut pt.cost),
                (6, Some(pt)) => add(&mut pt.why),
                _ => p.other.push(line.to_string()),
            }
        }
    }
    p
}

pub fn seat_word(s: Seat) -> &'static str {
    SEAT_WORDS[s as usize & 3]
}

pub fn card_sym(c: Card) -> String {
    let r = rank_to_char(c.rank);
    format!("{}{}", SYM[c.suit as usize & 3], if r == 'T' { "10".to_string() } else { r.to_string() })
}

pub fn call_sym(b: &Bid) -> String {
    if b.is_pass {
        "Pass".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        let s = b.suit.unwrap_or(NOTRUMP);
        format!("{}{}", b.level, if s == NOTRUMP { "NT".to_string() } else { SYM[s as usize].to_string() })
    }
}

pub fn contract_sym(c: &Contract) -> String {
    let s = if c.suit == NOTRUMP { "NT".to_string() } else { SYM[c.suit as usize].to_string() };
    format!("{}{s}{}", c.level, if c.redoubled { "XX" } else if c.doubled { "X" } else { "" })
}

fn signed(n: i64) -> String {
    if n > 0 { format!("+{n}") } else { n.to_string() }
}

pub fn result_text(r: &Room) -> String {
    match r.contract {
        Some(c) => {
            let d = r.declarer_tricks - c.target_tricks() as i64;
            let how = if d == 0 { "=".to_string() } else { signed(d) };
            format!("{} by {}, {} tricks ({how}), N/S {}", contract_sym(&c), seat_word(c.declarer), r.declarer_tricks, signed(r.ns_score))
        }
        None => "Passed out, N/S 0".into(),
    }
}

pub fn lost_text(l: &Lost) -> String {
    let best: Vec<String> = l.best.iter().map(|c| card_sym(*c)).collect();
    format!(
        "Double dummy: {} cost {} trick{}; double dummy preferred {}.",
        card_sym(l.card),
        l.lost,
        if l.lost == 1 { "" } else { "s" },
        if best.is_empty() { "another card".to_string() } else { best.join(" or ") }
    )
}

pub fn signal_text(s: &Signal) -> String {
    let mut t = format!("Signal: {} {} - {}", seat_word(s.seat), card_sym(s.card), s.meaning);
    if s.honest == Some(false) {
        t += &match s.expected {
            Some(e) => format!(" (not as agreed: the agreement asks for {})", card_sym(e)),
            None => " (not as agreed)".to_string(),
        };
    }
    t + "."
}

impl Facts {
    pub fn ns_imps(&self) -> Option<i64> {
        self.closed.as_ref().map(|c| diff_to_imps(self.open.ns_score - c.ns_score) as i64)
    }

    pub fn my_imps(&self) -> Option<i64> {
        self.ns_imps().map(|i| if seat_is_ns(self.human) { i } else { -i })
    }

    pub fn deal_code(&self) -> String {
        pavlicek::deal_id(&self.hands)
    }

    pub fn date_pbn(&self) -> String {
        format!("{:04}.{:02}.{:02}", self.when[0], self.when[1], self.when[2])
    }

    pub fn ai_of(&self, kind: &str) -> Vec<&AiText> {
        self.ai.iter().filter(|a| a.kind == kind).collect()
    }

    pub fn points(&self) -> Vec<(String, Point)> {
        let mut v = vec![];
        for kind in [LABEL_COMPARISON, LABEL_ANALYSIS] {
            if let Some(a) = self.ai_of(kind).last() {
                for p in parse_ai(&a.text).points {
                    v.push((kind.to_string(), p));
                }
            }
        }
        v
    }

    pub fn imp_line(&self) -> Option<String> {
        let ns = self.ns_imps()?;
        let me_ns = seat_is_ns(self.human);
        let mine = if me_ns { ns } else { -ns };
        Some(format!("Swing: {} IMP for {} (your side).", signed(mine), if me_ns { "N/S" } else { "E/W" }))
    }

    pub fn summary(&self) -> Vec<String> {
        let mut v = vec![];
        let you = if self.human_name.trim().is_empty() { "you".to_string() } else { self.human_name.trim().to_string() };
        v.push(format!(
            "Board {}, {} scoring. Open room: {you} ({}) against the computer. {}",
            self.board,
            if self.scoring == "IMP" { "IMP" } else { &self.scoring },
            seat_word(self.human),
            if self.closed.is_some() { "Closed room: the computer at all four seats, the same deal." } else { "No closed room was played." }
        ));
        v.push(format!("Open room: {}.", result_text(&self.open)));
        if let Some(c) = &self.closed {
            v.push(format!("Closed room: {}.", result_text(c)));
        }
        if let Some(l) = self.imp_line() {
            v.push(l);
        }
        let parsed: Vec<(String, Parsed, String)> = [LABEL_COMPARISON, LABEL_ANALYSIS]
            .iter()
            .filter_map(|k| self.ai_of(k).last().map(|a| (k.to_string(), parse_ai(&a.text), a.writer.clone())))
            .collect();
        for (k, p, w) in &parsed {
            if !p.verdict.is_empty() {
                v.push(format!("{k} (written by: {w}): Verdict: {}.", p.verdict.trim_end_matches('.')));
            }
            if !p.takeaway.is_empty() {
                v.push(format!("{k}: Takeaway: {}", p.takeaway));
            }
        }
        if parsed.is_empty() && self.ai_of(LABEL_PLAN).is_empty() {
            v.push("No language-model text: the review is the game's own (the double-dummy solver and the signal reads).".into());
        }
        if let Some(d) = &self.dd {
            if !d.par_score.is_empty() {
                v.push(format!("Par: {}{}.", d.par_score.trim(), if d.par_contracts.trim().is_empty() { String::new() } else { format!(" ({})", d.par_contracts.trim()) }));
            }
        }
        v
    }

    pub fn notes(&self, closed: bool) -> Notes {
        let mut n = Notes::default();
        let room = if closed { self.closed.as_ref() } else { Some(&self.open) };
        let Some(room) = room else { return n };
        for (kind, p) in self.points() {
            if p.closed != closed {
                continue;
            }
            let text = format!("{kind} {}: {}", p.n, p.body());
            match (&p.when, p.who) {
                (When::Trick(t), Some(who)) if *t >= 1 && *t <= room.tricks.len() => n.cards.entry((*t, who)).or_default().push(text),
                (When::Call(c), _) if *c >= 1 && *c <= room.auction.len() => n.calls.entry(c - 1).or_default().push(text),
                _ => n.loose.push(format!("{kind} {}", p.head()) + ": " + &p.body()),
            }
        }
        for l in room.lost.iter().flatten() {
            n.cards.entry((l.trick as usize, l.seat)).or_default().push(lost_text(l));
        }
        for s in &room.signals {
            n.cards.entry((s.trick, s.seat)).or_default().push(signal_text(s));
        }
        n
    }
}

#[derive(Clone, Debug, Default)]
pub struct Notes {
    pub calls: BTreeMap<usize, Vec<String>>,
    pub cards: BTreeMap<(usize, Seat), Vec<String>>,
    pub loose: Vec<String>,
}

pub fn ascii(s: &str, suits: bool) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\u{2660}' | '\u{2664}' => o.push_str(if suits { "\\S" } else { "S" }),
            '\u{2665}' | '\u{2661}' => o.push_str(if suits { "\\H" } else { "H" }),
            '\u{2666}' | '\u{2662}' => o.push_str(if suits { "\\D" } else { "D" }),
            '\u{2663}' | '\u{2667}' => o.push_str(if suits { "\\C" } else { "C" }),
            '\t' | '\r' | '\n' => o.push(' '),
            ' '..='~' => o.push(c),
            '\u{2018}' | '\u{2019}' | '\u{b4}' => o.push('\''),
            '\u{201c}' | '\u{201d}' => o.push('"'),
            '\u{2013}' | '\u{2014}' | '\u{2212}' => o.push('-'),
            '\u{2026}' => o.push_str("..."),
            '\u{2192}' => o.push_str("->"),
            '\u{2190}' => o.push_str("<-"),
            '\u{2264}' => o.push_str("<="),
            '\u{2265}' => o.push_str(">="),
            '\u{d7}' => o.push('x'),
            '\u{b7}' | '\u{2022}' => o.push('-'),
            '\u{a0}' | '\u{2009}' | '\u{202f}' => o.push(' '),
            _ => {
                let base = fold(c);
                if base.is_empty() { o.push('?') } else { o.push_str(base) }
            }
        }
    }
    o
}

fn fold(c: char) -> &'static str {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' => "A",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => "e",
        'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ė' | 'Ę' | 'Ě' => "E",
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => "i",
        'Ì' | 'Í' | 'Î' | 'Ï' | 'Ī' | 'Į' | 'İ' => "I",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => "o",
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ő' => "O",
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' => "u",
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ū' | 'Ů' | 'Ű' | 'Ų' => "U",
        'ç' | 'ć' | 'č' => "c",
        'Ç' | 'Ć' | 'Č' => "C",
        'ñ' | 'ń' | 'ň' => "n",
        'Ñ' | 'Ń' | 'Ň' => "N",
        'ý' | 'ÿ' => "y",
        'Ý' | 'Ÿ' => "Y",
        'ś' | 'š' | 'ş' | 'ș' => "s",
        'Ś' | 'Š' | 'Ş' | 'Ș' => "S",
        'ź' | 'ż' | 'ž' => "z",
        'Ź' | 'Ż' | 'Ž' => "Z",
        'ł' => "l",
        'Ł' => "L",
        'ř' => "r",
        'Ř' => "R",
        'ď' | 'đ' => "d",
        'Ď' | 'Đ' => "D",
        'ť' | 'ț' | 'ţ' => "t",
        'Ť' | 'Ț' | 'Ţ' => "T",
        'ğ' => "g",
        'Ğ' => "G",
        'ß' => "ss",
        'æ' => "ae",
        'Æ' => "AE",
        'œ' => "oe",
        'Œ' => "OE",
        _ => "",
    }
}

pub fn tag_value(s: &str) -> String {
    ascii(s, false).replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn tag(k: &str, v: &str) -> String {
    format!("[{k} \"{}\"]", tag_value(v))
}

fn pieces(w: &str, width: usize) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut last_bar = None;
    for c in w.chars() {
        cur.push(c);
        if c == '|' {
            last_bar = Some(cur.len());
        }
        if cur.len() >= width {
            let at = last_bar.filter(|&b| b > width / 2).unwrap_or(cur.len());
            let rest = cur.split_off(at);
            out.push(std::mem::replace(&mut cur, rest));
            last_bar = cur.rfind('|').map(|i| i + 1);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut out = vec![];
    let mut line = String::new();
    let words: Vec<String> = s.split_whitespace().flat_map(|w| if w.len() > width { pieces(w, width) } else { vec![w.to_string()] }).collect();
    for w in &words {
        if !line.is_empty() && line.len() + 1 + w.len() > width {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

pub fn comment(s: &str) -> String {
    let t = ascii(s, true).replace('{', "(").replace('}', ")");
    format!("{{{}}}", wrap(&t, 78).join("\n"))
}

fn pbn_card(c: Card) -> String {
    format!("{}{}", suit_to_char(c.suit), rank_to_char(c.rank))
}

pub fn pbn_card_text(c: Card) -> String {
    pbn_card(c)
}

fn pbn_call(b: &Bid) -> String {
    let s = if b.is_pass {
        "Pass".to_string()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        let su = b.suit.unwrap_or(NOTRUMP);
        format!("{}{}", b.level, if su == NOTRUMP { "NT".to_string() } else { suit_to_char(su).to_string() })
    };
    if b.alert { s + "!" } else { s }
}

pub fn pbn_hand(h: &[Card]) -> String {
    let mut parts = vec![];
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        let mut cs: Vec<Card> = h.iter().copied().filter(|c| c.suit == su).collect();
        cs.sort_by_key(|c| c.rank);
        parts.push(cs.iter().map(|c| rank_to_char(c.rank)).collect::<String>());
    }
    parts.join(".")
}

pub fn pbn_deal(hands: &[Vec<Card>; 4]) -> String {
    format!("N:{}", (0..4).map(|s| pbn_hand(&hands[s])).collect::<Vec<_>>().join(" "))
}

fn vul_pbn(v: Vulnerability) -> &'static str {
    match v {
        Vulnerability::None => "None",
        Vulnerability::NS => "NS",
        Vulnerability::EW => "EW",
        Vulnerability::Both => "All",
    }
}

fn score_value(ns: i64) -> String {
    if ns >= 0 { format!("NS {ns}") } else { format!("EW {}", -ns) }
}

fn par_ns(s: &str) -> Option<i64> {
    let t: Vec<&str> = s.split_whitespace().collect();
    match t.as_slice() {
        ["NS", n] => n.parse().ok(),
        ["EW", n] => n.parse::<i64>().ok().map(|x| -x),
        [n] => n.parse().ok(),
        _ => None,
    }
}

pub fn dd_tricks(t: &[[Option<i32>; 5]; 4]) -> Option<String> {
    let mut s = String::new();
    for seat in [NORTH, SOUTH, EAST, WEST] {
        for strain in [4usize, 0, 1, 2, 3] {
            let n = t[seat as usize][strain]?;
            s.push(std::char::from_digit(n.clamp(0, 13) as u32, 16)?);
        }
    }
    Some(s)
}

fn pbn_game(f: &Facts, room: &Room, closed: bool, head: &[String]) -> String {
    let mut l: Vec<String> = vec![];
    for h in head {
        l.push(comment(h));
    }
    l.push(tag("Event", &f.event));
    l.push(tag("Site", "?"));
    l.push(tag("Date", &f.date_pbn()));
    l.push(tag("Board", &f.board.to_string()));
    for s in [WEST, NORTH, EAST, SOUTH] {
        let name = room.players[s as usize].trim();
        l.push(tag(seat_word(s), if name.is_empty() { "?" } else { name }));
    }
    l.push(tag("Dealer", &seat_to_char(f.dealer).to_string()));
    l.push(tag("Vulnerable", vul_pbn(f.vul)));
    l.push(tag("Deal", &pbn_deal(&f.hands)));
    l.push(tag("Scoring", &f.scoring));
    match room.contract {
        Some(c) => {
            l.push(tag("Declarer", &seat_to_char(c.declarer).to_string()));
            l.push(tag("Contract", &c.to_str()));
            l.push(tag("Result", &room.declarer_tricks.to_string()));
        }
        None => {
            l.push(tag("Declarer", ""));
            l.push(tag("Contract", "Pass"));
            l.push(tag("Result", ""));
        }
    }
    let notes = f.notes(closed);
    let rn = if closed { 1 } else { 0 };
    let vars: Vec<(usize, &crate::variations::Variation)> = f.variations.iter().enumerate().filter(|(_, v)| v.room == rn).map(|(i, v)| (i + 1, v)).collect();
    let var_text = |n: usize, v: &crate::variations::Variation| comment(&v.text(n, f.dealer));
    if !room.auction.is_empty() {
        l.push(tag("Auction", &seat_to_char(f.dealer).to_string()));
        let mut note_tags: Vec<String> = vec![];
        let mut line: Vec<String> = vec![];
        for (i, b) in room.auction.iter().enumerate() {
            let mut tok = pbn_call(b);
            if !b.explanation.trim().is_empty() && note_tags.len() < 32 {
                note_tags.push(format!("{}:{}", note_tags.len() + 1, ascii(b.explanation.trim(), true)));
                tok = format!("{tok} ={}=", note_tags.len());
            }
            line.push(tok);
            let here: Vec<String> = vars.iter().filter(|(_, v)| v.from_call == Some(i)).map(|(n, v)| var_text(*n, v)).collect();
            if notes.calls.get(&i).is_some() || !here.is_empty() {
                l.push(line.join(" "));
                line.clear();
                for c in notes.calls.get(&i).into_iter().flatten() {
                    l.push(comment(c));
                }
                l.extend(here);
            } else if (i + 1) % 4 == 0 {
                l.push(line.join(" "));
                line.clear();
            }
        }
        if !line.is_empty() {
            l.push(line.join(" "));
        }
        l.extend(vars.iter().filter(|(_, v)| v.from_call.is_some_and(|k| k >= room.auction.len())).map(|(n, v)| var_text(*n, v)));
        for n in note_tags {
            l.push(format!("[Note \"{}\"]", n.replace('\\', "\\\\").replace('"', "\\\"")));
        }
    }
    if let (Some(c), false) = (room.contract, room.tricks.is_empty()) {
        let first = seat_next(c.declarer);
        l.push(tag("Play", &seat_to_char(first).to_string()));
        for (ti, t) in room.tricks.iter().enumerate() {
            let mut cells: [(String, Vec<String>); 4] = Default::default();
            for (j, card) in t.cards.iter().enumerate() {
                let seat = ((t.leader as usize + j) % 4) as Seat;
                let col = (seat as usize + 4 - first as usize) % 4;
                cells[col].0 = pbn_card(*card);
                if let Some(cs) = notes.cards.get(&(ti + 1, seat)) {
                    cells[col].1 = cs.clone();
                }
            }
            let mut line: Vec<String> = vec![];
            for (card, cs) in cells.iter() {
                line.push(if card.is_empty() { "-".to_string() } else { card.clone() });
                if !cs.is_empty() {
                    l.push(line.join(" "));
                    line.clear();
                    for c in cs {
                        l.push(comment(c));
                    }
                }
            }
            if !line.is_empty() {
                l.push(line.join(" "));
            }
            l.extend(vars.iter().filter(|(_, v)| v.from_call.is_none() && v.from_card / 4 == ti).map(|(n, v)| var_text(*n, v)));
        }
        l.extend(vars.iter().filter(|(_, v)| v.from_call.is_none() && v.from_card / 4 >= room.tricks.len()).map(|(n, v)| var_text(*n, v)));
        if room.tricks.len() < 13 {
            l.push("*".into());
        }
    } else {
        l.extend(vars.iter().filter(|(_, v)| v.from_call.is_none()).map(|(n, v)| var_text(*n, v)));
    }
    let writers: Vec<String> = f.ai.iter().map(|a| a.writer.clone()).fold(vec![], |mut v, w| {
        if !v.contains(&w) {
            v.push(w);
        }
        v
    });
    let annotator = std::iter::once(format!("{PROGRAM} (double-dummy review, signal reads)")).chain(writers).collect::<Vec<_>>().join(";");
    l.push(tag("Annotator", &annotator));
    l.push(tag("DealId", &f.deal_code()));
    if let Some(d) = &f.dd {
        if let Some(s) = dd_tricks(&d.table) {
            l.push(tag("DoubleDummyTricks", &s));
            l.push(tag("OptimumResultTable", "Declarer;Denomination\\2R;Result\\2R"));
            for seat in [NORTH, SOUTH, EAST, WEST] {
                for (strain, w) in [(4usize, "NT"), (0, "S"), (1, "H"), (2, "D"), (3, "C")] {
                    l.push(format!("{} {w:<2} {}", seat_to_char(seat), d.table[seat as usize][strain].unwrap_or(0)));
                }
            }
        }
        if let Some(p) = par_ns(&d.par_score) {
            l.push(tag("OptimumScore", &format!("NS {p}")));
        }
        if !d.par_contracts.trim().is_empty() {
            l.push(tag("ParContract", d.par_contracts.trim()));
        }
    }
    if f.closed.is_some() {
        l.push(tag("Room", if closed { "Closed" } else { "Open" }));
    }
    l.push(tag("Score", &score_value(room.ns_score)));
    if let Some(i) = f.ns_imps() {
        l.push(tag("ScoreIMP", &score_value(if closed { -i } else { i })));
    }
    l.join("\n") + "\n"
}

pub fn head_texts(f: &Facts) -> Vec<String> {
    let mut v = vec![format!("Commentary: {}", f.summary().join(" "))];
    if !f.table_notes.is_empty() {
        v.push(format!("At the table: {}", f.table_notes.join(" ")));
    }
    for kind in [LABEL_COMPARISON, LABEL_ANALYSIS, LABEL_PLAN] {
        for a in f.ai_of(kind) {
            let made = if a.made_for.trim().is_empty() { String::new() } else { format!(" ({})", a.made_for.trim().trim_end_matches('.')) };
            let body = a.text.lines().map(str::trim).filter(|x| !x.is_empty() && !x.starts_with("written by:")).collect::<Vec<_>>().join(" / ");
            v.push(format!("{kind}: {body} (written by: {}){made}.", a.writer));
        }
    }
    v.push(format!("Hand string: deal code {} (the whole deal in one string: Deal > Enter Deal reads it).", f.deal_code()));
    v.push(format!("LIN: {}", lin(f, false)));
    v
}

pub fn pbn(f: &Facts) -> String {
    let mut out = String::from("% PBN 2.1\n% EXPORT\n");
    out += &format!("% Annotated board from {PROGRAM}, {}\n", f.date_pbn());
    out.push('\n');
    out += &pbn_game(f, &f.open, false, &head_texts(f));
    if let Some(c) = &f.closed {
        out.push('\n');
        let head = vec![format!("Commentary: Closed room of board {}: the computer at all four seats. {}.", f.board, result_text(c))];
        out += &pbn_game(f, c, true, &head);
    }
    out
}

fn lin_hand(h: &[Card]) -> String {
    let mut s = String::new();
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        s.push(suit_to_char(su));
        let mut cs: Vec<Card> = h.iter().copied().filter(|c| c.suit == su).collect();
        cs.sort_by_key(|c| c.rank);
        s.extend(cs.iter().map(|c| rank_to_char(c.rank)));
    }
    s
}

fn lin_text(s: &str) -> String {
    ascii(s, false).replace(['|', ','], "/")
}

pub fn lin(f: &Facts, closed: bool) -> String {
    let room = if closed { f.closed.as_ref().unwrap_or(&f.open) } else { &f.open };
    let digit = match f.dealer {
        SOUTH => '1',
        WEST => '2',
        NORTH => '3',
        _ => '4',
    };
    let names: Vec<String> = [SOUTH, WEST, NORTH, EAST].iter().map(|&s| lin_text(&room.players[s as usize])).collect();
    let hands: Vec<String> = [SOUTH, WEST, NORTH, EAST].iter().map(|&s| lin_hand(&f.hands[s as usize])).collect();
    let sv = match f.vul {
        Vulnerability::None => "o",
        Vulnerability::NS => "n",
        Vulnerability::EW => "e",
        Vulnerability::Both => "b",
    };
    let mut s = format!("qx|{}{}|pn|{}|st||md|{digit}{}|rh||ah|Board {}|sv|{sv}|", if closed { 'c' } else { 'o' }, f.board, names.join(","), hands.join(","), f.board);
    for b in &room.auction {
        let call = if b.is_pass {
            "p".to_string()
        } else if b.is_double {
            "d".into()
        } else if b.is_redouble {
            "r".into()
        } else {
            let su = b.suit.unwrap_or(NOTRUMP);
            format!("{}{}", b.level, if su == NOTRUMP { 'N' } else { suit_to_char(su) })
        };
        s += &format!("mb|{call}{}|", if b.alert { "!" } else { "" });
        if !b.explanation.trim().is_empty() {
            s += &format!("an|{}|", lin_text(b.explanation.trim()));
        }
    }
    for t in &room.tricks {
        for c in &t.cards {
            s += &format!("pc|{}|", pbn_card(*c));
        }
    }
    if room.contract.is_some() && room.tricks.len() < 13 {
        s += &format!("mc|{}|", room.declarer_tricks);
    }
    s
}

fn section(label: &str, paragraphs: Vec<String>) -> Option<Section> {
    let p: Vec<String> = paragraphs.into_iter().filter(|p| !p.trim().is_empty()).collect();
    (!p.is_empty()).then(|| Section { label: label.into(), paragraphs: p })
}

fn room_board(f: &Facts, room: &Room, closed: bool, bdl: bool) -> SgwBoard {
    let mut b = SgwBoard {
        number: f.board,
        title: if closed { "closed room: the computer at all four seats".into() } else { String::new() },
        room: if f.closed.is_some() { if closed { "Closed" } else { "Open" }.into() } else { String::new() },
        players: room.players.clone(),
        dealer: f.dealer,
        vul: f.vul,
        deal_code: f.deal_code(),
        hands: f.hands.clone(),
        auction: room.auction.clone(),
        contract: room.contract,
        tricks: room.tricks.clone(),
        declarer_tricks: room.contract.map(|_| room.declarer_tricks),
        ns_score: Some(room.ns_score),
        sections: vec![],
    };
    for h in b.hands.iter_mut() {
        h.sort_by_key(|c| (c.suit, c.rank));
    }
    let notes = f.notes(closed);
    let mut secs: Vec<Option<Section>> = vec![];
    if bdl {
        if !closed {
            secs.push(section(sgw::VERDICT, f.summary()));
        } else {
            secs.push(section(sgw::VERDICT, vec![format!("Closed room: {}.", result_text(room))]));
        }
        let mut dd = vec![];
        for ((t, seat), cs) in &notes.cards {
            for c in cs {
                dd.push(format!("Trick {t}, {}: {c}", seat_word(*seat)));
            }
        }
        secs.push(section("Notes on the play", dd));
        secs.push(section("Hand string", vec![format!("Deal code: {}. LIN: {}", f.deal_code(), lin(f, closed))]));
        if !room.auction.is_empty() {
            let mut cells: Vec<String> = vec!["-".into(); (f.dealer as usize + 1) % 4];
            cells.extend(room.auction.iter().map(|b| call_sym(b) + if b.alert { "*" } else { "" }));
            let rows: Vec<String> = cells.chunks(4).map(|r| r.join(" ")).collect();
            secs.push(section("Auction", vec![format!("West North East South: {}", rows.join(" / "))]));
        }
        for p in crate::variations::room_paragraphs(f, closed) {
            if let Some((label, rest)) = p.split_once(": ") {
                secs.push(section(label, vec![rest.to_string()]));
            }
        }
        b.sections = secs.into_iter().flatten().collect();
        return b;
    }
    if !closed {
        secs.push(section(sgw::VERDICT, f.summary()));
        secs.push(section("At the table", f.table_notes.clone()));
        for kind in [LABEL_COMPARISON, LABEL_ANALYSIS] {
            if let Some(a) = f.ai_of(kind).last() {
                let p = parse_ai(&a.text);
                let mut paras = vec![];
                if !p.verdict.is_empty() {
                    paras.push(format!("Verdict: {}", p.verdict));
                }
                for pt in &p.points {
                    paras.push(format!("{}. {}", pt.head(), pt.body()));
                }
                if !p.takeaway.is_empty() {
                    paras.push(format!("Takeaway: {}", p.takeaway));
                }
                paras.extend(p.other.iter().cloned());
                paras.push(format!("Written by: {}.", a.writer));
                secs.push(section(kind, paras));
            }
        }
        for a in f.ai_of(LABEL_PLAN) {
            let mut paras = vec![];
            if !a.made_for.is_empty() {
                paras.push(a.made_for.clone());
            }
            paras.extend(a.text.split("\n\n").map(|p| p.trim().to_string()));
            paras.push(format!("Written by: {}.", a.writer));
            secs.push(section(LABEL_PLAN, paras));
        }
    } else {
        secs.push(section(sgw::VERDICT, vec![format!("Closed room: {}.", result_text(room))]));
    }
    let mut dd = vec![];
    for (i, cs) in &notes.calls {
        let who = ((f.dealer as usize + i) % 4) as Seat;
        for c in cs {
            dd.push(format!("Call {} ({} {}): {c}", i + 1, seat_word(who), call_sym(&room.auction[*i])));
        }
    }
    for ((t, seat), cs) in &notes.cards {
        let card = room.tricks.get(t - 1).and_then(|tr| (0..tr.cards.len()).find(|j| (tr.leader as usize + j) % 4 == *seat as usize).map(|j| tr.cards[j]));
        for c in cs {
            dd.push(format!("Trick {t}, {}{}: {c}", seat_word(*seat), card.map(|c| format!(" {}", card_sym(c))).unwrap_or_default()));
        }
    }
    dd.extend(notes.loose.iter().cloned());
    secs.push(section("Notes on the play", dd));
    if bdl && !room.auction.is_empty() {
        let mut cells: Vec<String> = vec!["-".into(); (f.dealer as usize + 1) % 4];
        cells.extend(room.auction.iter().map(|b| call_sym(b) + if b.alert { "*" } else { "" }));
        let rows: Vec<String> = cells.chunks(4).map(|r| r.join(" ")).collect();
        secs.push(section("Auction", vec![format!("West North East South: {}", rows.join(" / "))]));
    }
    if !closed {
        secs.push(section("Hand string", vec![format!("Deal code: {} (the whole deal in one string; Deal > Enter Deal reads it).", f.deal_code()), format!("LIN: {}", lin(f, false))]));
    } else {
        secs.push(section("Hand string", vec![format!("LIN: {}", lin(f, true))]));
    }
    b.sections = secs.into_iter().flatten().collect();
    b
}

pub fn sgw_file(f: &Facts, bdl: bool) -> SgwFile {
    let mut boards = vec![room_board(f, &f.open, false, bdl)];
    if let Some(c) = &f.closed {
        boards.push(room_board(f, c, true, bdl));
    }
    SgwFile { description: format!("{PROGRAM}: board {} annotated, {}", f.board, f.date_pbn()), scoring: f.scoring.clone(), conventions: f.conventions.clone(), boards }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub pbn: std::path::PathBuf,
    pub pdf: std::path::PathBuf,
    pub sgw: std::path::PathBuf,
    pub bdl: std::path::PathBuf,
    pub deal_code: String,
    pub lin: String,
}

impl Saved {
    pub fn folder(&self) -> std::path::PathBuf {
        self.pbn.parent().map(|p| p.to_path_buf()).unwrap_or_default()
    }
    pub fn all(&self) -> [&std::path::Path; 4] {
        [&self.pbn, &self.pdf, &self.sgw, &self.bdl]
    }
    pub fn status(&self) -> String {
        format!("Saved the annotated board: {}", self.all().iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "))
    }
}

pub fn base_in(folder: &std::path::Path, when: [i32; 6], board: i64) -> std::path::PathBuf {
    let stem = format!("bridge_{:04}{:02}{:02}_{:02}{:02}{:02}_board{board}_annotated", when[0], when[1], when[2], when[3], when[4], when[5]);
    let taken = |b: &std::path::Path| ["pbn", "pdf", "sgw", "bdl"].iter().any(|e| b.with_extension(e).exists());
    let mut base = folder.join(&stem);
    let mut k = 2;
    while taken(&base) {
        base = folder.join(format!("{stem}_{k}"));
        k += 1;
    }
    base
}

pub fn write_all(f: &Facts, base: &std::path::Path, pdf: &[u8]) -> Result<Saved, String> {
    if let Some(d) = base.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let s = Saved {
        pbn: base.with_extension("pbn"),
        pdf: base.with_extension("pdf"),
        sgw: base.with_extension("sgw"),
        bdl: base.with_extension("bdl"),
        deal_code: f.deal_code(),
        lin: lin(f, false),
    };
    let w = |p: &std::path::Path, b: &[u8]| std::fs::write(p, b).map_err(|e| format!("{}: {e}", p.display()));
    w(&s.pbn, pbn(f).as_bytes())?;
    w(&s.sgw, sgw::write_sgw(&sgw_file(f, false)).as_bytes())?;
    w(&s.bdl, sgw::write_bdl(&sgw_file(f, true)).as_bytes())?;
    w(&s.pdf, pdf)?;
    Ok(s)
}
