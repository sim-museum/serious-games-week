// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::annotate::{self, AiText, Facts, Room, Signal};
use biq_core::models::*;
use biq_core::sgw;
use std::path::{Path, PathBuf};

pub const LABEL_VARIATION: &str = "Variation";

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Variation {
    pub room: u8,
    pub from_call: Option<usize>,
    pub calls: Vec<Bid>,
    pub from_card: usize,
    pub cards: Vec<(Seat, Card)>,
    pub contract: Option<Contract>,
    pub tricks: Option<i32>,
    pub dd: bool,
    pub ns_score: Option<i64>,
}

const SEATS: [&str; 4] = ["North", "East", "South", "West"];

fn room_word(r: u8) -> &'static str {
    if r == 0 { "open" } else { "closed" }
}

pub fn plain_call(b: &Bid) -> Bid {
    Bid { explanation: String::new(), rule_reason: String::new(), ..b.clone() }
}

pub fn call_code(b: &Bid) -> String {
    if b.is_pass {
        "P".into()
    } else if b.is_redouble {
        "XX".into()
    } else if b.is_double {
        "X".into()
    } else {
        let s = match b.suit {
            Some(s) if s != NOTRUMP => suit_to_char(s).to_string(),
            _ => "NT".into(),
        };
        format!("{}{s}", b.level)
    }
}

fn contract_code(c: &Option<Contract>) -> String {
    match c {
        Some(c) => format!("{} {}", c.to_str(), seat_to_char(c.declarer)),
        None => "-".into(),
    }
}

fn parse_contract(t: &str) -> Option<Contract> {
    let mut it = t.split_whitespace();
    let c = it.next()?;
    let decl = it.next().and_then(|d| d.chars().next()).and_then(seat_from_char)?;
    let level = c.chars().next()?.to_digit(10)? as u8;
    let rest = &c[1..];
    let (strain, dbl) = if let Some(r) = rest.strip_prefix("NT") {
        (NOTRUMP, r)
    } else if let Some(r) = rest.strip_prefix('N') {
        (NOTRUMP, r)
    } else {
        let ch = rest.chars().next()?;
        (suit_from_char(ch)?, &rest[1..])
    };
    Some(Contract { level, suit: strain, doubled: dbl == "X", redoubled: dbl == "XX", declarer: decl })
}

impl Variation {
    fn first_caller(&self, dealer: Seat) -> Seat {
        ((dealer as usize + self.from_call.unwrap_or(0)) % 4) as Seat
    }

    pub fn text(&self, n: usize, dealer: Seat) -> String {
        self.text_upto(n, dealer, usize::MAX)
    }

    pub fn line(&self, n: usize, dealer: Seat) -> String {
        let full = self.text_upto(n, dealer, 8);
        let (head, rest) = full.split_once(": ").unwrap_or((&full, ""));
        let mut parts: Vec<&str> = rest.trim_end_matches('.').split("; ").collect();
        let k = parts.iter().position(|p| !p.starts_with("other calls") && !p.starts_with("the play")).unwrap_or(parts.len());
        parts.rotate_left(k);
        format!("{head}: {}.", parts.join("; "))
    }

    fn text_upto(&self, n: usize, dealer: Seat, most: usize) -> String {
        let cut = |v: Vec<String>| -> String {
            let more = v.len().saturating_sub(most);
            let mut t = v.into_iter().take(most).collect::<Vec<_>>().join(" ");
            if more > 0 {
                t += &format!(" ... ({more} more)");
            }
            t
        };
        let mut parts: Vec<String> = vec![];
        if let Some(k) = self.from_call {
            let who = SEATS[self.first_caller(dealer) as usize];
            let calls: Vec<String> = self.calls.iter().map(annotate::call_sym).collect();
            parts.push(format!("other calls from call {} ({who}): {}", k + 1, if calls.is_empty() { "none yet".into() } else { cut(calls) }));
        }
        if !self.cards.is_empty() {
            let cards: Vec<String> = self.cards.iter().map(|(_, c)| annotate::card_sym(*c)).collect();
            let who = SEATS[self.cards[0].0 as usize];
            let at = if self.from_card == 0 { "from the opening lead".to_string() } else { format!("from trick {}, card {}", self.from_card / 4 + 1, self.from_card % 4 + 1) };
            parts.push(format!("the play {at} ({who}): {}", cut(cards)));
        }
        let res = match (&self.contract, self.tricks) {
            (None, _) if self.from_call.is_some() => "passed out".to_string(),
            (Some(c), Some(t)) => format!("{} by {}, {t} trick{}{}", annotate::contract_sym(c), SEATS[c.declarer as usize], if t == 1 { "" } else { "s" }, if self.dd { " (double dummy)" } else { "" }),
            (Some(c), None) => format!("{} by {}", annotate::contract_sym(c), SEATS[c.declarer as usize]),
            (None, _) => String::new(),
        };
        if !res.is_empty() {
            parts.push(res);
        }
        if let Some(ns) = self.ns_score {
            parts.push(format!("N/S {}", if ns > 0 { format!("+{ns}") } else { ns.to_string() }));
        }
        format!("Variation {n}, {} room: {}.", room_word(self.room), parts.join("; "))
    }

    pub fn bdl(&self, n: usize) -> String {
        let mut f = vec![format!("{LABEL_VARIATION}: {n}"), format!("room {}", room_word(self.room))];
        if let Some(k) = self.from_call {
            f.push(format!("calls-from {k}"));
            f.push(format!("calls {}", if self.calls.is_empty() { "-".into() } else { self.calls.iter().map(|b| call_code(b) + if b.alert { "*" } else { "" }).collect::<Vec<_>>().join(" ") }));
        }
        f.push(format!("cards-from {}", self.from_card));
        f.push(format!("cards {}", if self.cards.is_empty() { "-".into() } else { self.cards.iter().map(|(s, c)| format!("{}:{}", seat_to_char(*s), c.to_str())).collect::<Vec<_>>().join(" ") }));
        f.push(format!("contract {}", contract_code(&self.contract)));
        f.push(format!("tricks {}{}", self.tricks.map(|t| t.to_string()).unwrap_or_else(|| "-".into()), if self.dd { " dd" } else { "" }));
        f.push(format!("ns {}", self.ns_score.map(|s| s.to_string()).unwrap_or_else(|| "-".into())));
        f.join("; ")
    }

    pub fn from_bdl(p: &str) -> Option<(usize, Variation)> {
        let p = sgw::symbols_to_letters(p);
        let rest = p.strip_prefix(LABEL_VARIATION)?.trim_start().strip_prefix(':')?;
        let mut fields = rest.split(';').map(str::trim);
        let n: usize = fields.next()?.parse().ok()?;
        let mut v = Variation::default();
        for f in fields {
            let (k, val) = f.split_once(' ').unwrap_or((f, ""));
            let val = val.trim();
            match k {
                "room" => v.room = if val == "closed" { 1 } else { 0 },
                "calls-from" => v.from_call = val.parse().ok(),
                "calls" => v.calls = if val == "-" { vec![] } else { val.split_whitespace().map(sgw::parse_call).collect::<Option<Vec<_>>>()? },
                "cards-from" => v.from_card = val.parse().ok()?,
                "cards" => {
                    v.cards = if val == "-" {
                        vec![]
                    } else {
                        val.split_whitespace()
                            .map(|t| {
                                let (s, c) = t.split_once(':')?;
                                Some((seat_from_char(s.chars().next()?)?, sgw::parse_card(c).or_else(|| Card::from_str(c))?))
                            })
                            .collect::<Option<Vec<_>>>()?
                    }
                }
                "contract" => v.contract = if val == "-" { None } else { Some(parse_contract(val)?) },
                "tricks" => {
                    let mut t = val.split_whitespace();
                    v.tricks = t.next().and_then(|x| x.parse().ok());
                    v.dd = t.next() == Some("dd");
                }
                "ns" => v.ns_score = val.parse().ok(),
                _ => {}
            }
        }
        Some((n, v))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Kept {
    pub key: String,
    pub list: Vec<Variation>,
    pub loaded: Option<Facts>,
    pub saved: Option<PathBuf>,
}

impl Kept {
    pub fn add(&mut self, key: &str, v: Variation) -> usize {
        self.for_board(key);
        if let Some(i) = self.list.iter().position(|x| *x == v) {
            return i + 1;
        }
        self.list.push(v);
        self.list.len()
    }

    pub fn for_board(&mut self, key: &str) {
        if self.key != key {
            *self = Kept { key: key.to_string(), ..Default::default() };
        }
    }

    pub fn of(&self, key: &str) -> &[Variation] {
        if self.key == key { &self.list } else { &[] }
    }
}

pub fn key_of(board: i64, hands: &[Vec<Card>; 4]) -> String {
    format!("{board}:{}", annotate::pbn_deal(hands))
}

fn players_text(r: &Room) -> String {
    let w = |s: Seat| if r.players[s as usize].trim().is_empty() { "?".to_string() } else { r.players[s as usize].trim().replace('/', "-") };
    format!("Players: West {} / North {} / East {} / South {}", w(WEST), w(NORTH), w(EAST), w(SOUTH))
}

fn signal_text(s: &Signal) -> String {
    format!(
        "Signal: {}; {}; {}; {}; {}; {}",
        s.trick,
        seat_to_char(s.seat),
        s.card.to_str(),
        match s.honest {
            Some(true) => "yes",
            Some(false) => "no",
            None => "?",
        },
        s.expected.map(|c| c.to_str()).unwrap_or_else(|| "-".into()),
        s.meaning.replace(['\n', ';'], ",")
    )
}

pub fn room_paragraphs(f: &Facts, closed: bool) -> Vec<String> {
    let room = if closed { f.closed.as_ref() } else { Some(&f.open) };
    let Some(room) = room else { return vec![] };
    let mut v = vec![players_text(room), format!("Systems: N/S {} / E/W {}", room.ns_system.trim().replace('/', "-"), room.ew_system.trim().replace('/', "-"))];
    if !closed {
        let [y, mo, d, hh, mm] = f.when;
        v.push(format!("Saved: {y:04}-{mo:02}-{d:02} {hh:02}:{mm:02}"));
        v.push(format!("Player seat: {} {}", seat_to_char(f.human), f.human_name.trim()));
        for n in &f.table_notes {
            v.push(format!("At the table: {n}"));
        }
        for (i, a) in f.ai.iter().enumerate() {
            let k = i + 1;
            let mut lines = a.text.lines().map(str::trim).filter(|l| !l.is_empty());
            v.push(format!("AI text ({k}, {}, {}): {}", a.kind, a.writer, lines.next().unwrap_or("-")));
            for l in lines {
                v.push(format!("AI text ({k}): {l}"));
            }
            if !a.made_for.trim().is_empty() {
                v.push(format!("AI text ({k}, made for): {}", a.made_for.trim()));
            }
        }
    }
    let r = if closed { 1 } else { 0 };
    for (i, x) in f.variations.iter().enumerate().filter(|(_, x)| x.room == r) {
        v.push(x.bdl(i + 1));
    }
    for (i, b) in room.auction.iter().enumerate() {
        if !b.explanation.trim().is_empty() {
            v.push(format!("Call note: {}; {}", i + 1, b.explanation.trim().replace('\n', " ")));
        }
    }
    v.extend(room.signals.iter().map(signal_text));
    v
}

pub const BDL_LABELS: [&str; 10] = ["Variation", "Players", "Systems", "Saved", "Player seat", "At the table", "AI text", "Call note", "Signal", "Auction"];

fn kind_of(label: &str) -> Option<&'static str> {
    BDL_LABELS.iter().copied().find(|l| label.starts_with(l) && label[l.len()..].trim_start().starts_with([':', '(']))
}

fn items(b: &sgw::SgwBoard) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut live = false;
    for s in &b.sections {
        for (i, p) in s.paragraphs.iter().enumerate() {
            let p = if i == 0 && s.label != sgw::COMMENTARY && !BDL_LABELS.contains(&s.label.as_str()) && kind_of(p).is_none() { format!("{}: {p}", s.label) } else { p.clone() };
            match kind_of(&p) {
                Some(_) => {
                    out.push(p);
                    live = true;
                }
                None if sgw_label(&p) => live = false,
                None => {
                    if live {
                        if let Some(l) = out.last_mut() {
                            l.push(' ');
                            l.push_str(&p);
                        }
                    }
                }
            }
        }
    }
    out
}

fn sgw_label(p: &str) -> bool {
    let head: String = p.chars().take(40).collect();
    head.find(": ").is_some_and(|i| head[..i].chars().all(|c| c.is_alphabetic() || c == ' ') && head[..i].chars().next().is_some_and(char::is_uppercase))
}

fn parse_auction(p: &str) -> Option<Vec<Bid>> {
    let p = sgw::symbols_to_letters(p);
    let rest = p.strip_prefix("Auction:")?.trim();
    let rest = rest.split_once(':').map(|(_, r)| r).unwrap_or(rest);
    let mut v = vec![];
    for tok in rest.split_whitespace() {
        if tok == "/" || tok == "-" {
            continue;
        }
        v.push(sgw::parse_call(tok)?);
    }
    Some(v)
}

fn split_pair(p: &str, a: &str, b: &str) -> (String, String) {
    let t = p.split_once(':').map(|(_, r)| r).unwrap_or("").trim();
    match t.split_once(" / ") {
        Some((x, y)) => (x.trim().strip_prefix(a).unwrap_or(x).trim().to_string(), y.trim().strip_prefix(b).unwrap_or(y).trim().to_string()),
        None => (t.to_string(), String::new()),
    }
}

fn room_of(b: &sgw::SgwBoard, items: &[String]) -> Room {
    let mut r = crate::annotate_pdf::column::facts_from_boards(b, None, "IMP").open;
    for p in items {
        match kind_of(p) {
            Some("Players") => {
                let t = p.split_once(':').map(|(_, r)| r).unwrap_or("");
                for part in t.split(" / ") {
                    let part = part.trim();
                    let Some((w, name)) = part.split_once(' ') else { continue };
                    if let Some(i) = SEATS.iter().position(|s| *s == w) {
                        r.players[i] = if name.trim() == "?" { String::new() } else { name.trim().to_string() };
                    }
                }
            }
            Some("Systems") => {
                let (ns, ew) = split_pair(p, "N/S ", "E/W ");
                r.ns_system = ns;
                r.ew_system = ew;
            }
            Some("Auction") => {
                if let Some(a) = parse_auction(p) {
                    r.auction = a;
                }
            }
            _ => {}
        }
    }
    for p in items {
        if kind_of(p) == Some("Call note") {
            let t = p.split_once(':').map(|(_, r)| r).unwrap_or("").trim();
            if let Some((k, note)) = t.split_once(';') {
                if let Some(b) = k.trim().parse::<usize>().ok().and_then(|k| r.auction.get_mut(k.wrapping_sub(1))) {
                    b.explanation = note.trim().to_string();
                }
            }
        } else if kind_of(p) == Some("Signal") {
            let t = sgw::symbols_to_letters(p.split_once(':').map(|(_, r)| r).unwrap_or(""));
            let f: Vec<&str> = t.splitn(6, ';').map(str::trim).collect();
            if f.len() == 6 {
                let (Some(trick), Some(seat), Some(card)) = (f[0].parse().ok(), f[1].chars().next().and_then(seat_from_char), sgw::parse_card(f[2]).or_else(|| Card::from_str(f[2]))) else { continue };
                let honest = match f[3] {
                    "yes" => Some(true),
                    "no" => Some(false),
                    _ => None,
                };
                let expected = if f[4] == "-" { None } else { sgw::parse_card(f[4]).or_else(|| Card::from_str(f[4])) };
                r.signals.push(Signal { seat, trick, card, meaning: sgw::letters_to_symbols(f[5]), honest, expected });
            }
        }
    }
    r
}

pub fn facts_from_bdl(text: &str) -> Result<Facts, String> {
    let file = sgw::parse_bdl(text)?;
    let open_b = file.boards.iter().find(|b| b.room == "Open").or_else(|| file.boards.first()).ok_or("The file holds no board.")?;
    if open_b.hands.iter().any(|h| h.len() != 13) {
        return Err("The board's four hands are not all in the file.".into());
    }
    let closed_b = file.boards.iter().find(|b| b.room == "Closed" && b.number == open_b.number);
    let oi = items(open_b);
    let mut f = crate::annotate_pdf::column::facts_from_boards(open_b, closed_b, &file.scoring);
    f.conventions = file.conventions.clone();
    f.open = room_of(open_b, &oi);
    if let Some(c) = closed_b {
        f.closed = Some(room_of(c, &items(c)));
    }
    let mut vars: Vec<(usize, Variation)> = vec![];
    let mut ai: Vec<(usize, AiText)> = vec![];
    f.table_notes.clear();
    for p in &oi {
        match kind_of(p) {
            Some("Variation") => {
                if let Some(x) = Variation::from_bdl(p) {
                    vars.push(x);
                }
            }
            Some("Saved") => {
                let t = p.split_once(':').map(|(_, r)| r).unwrap_or("").trim();
                let n: Vec<i32> = t.split(['-', ' ', ':']).filter_map(|x| x.parse().ok()).collect();
                if n.len() == 5 {
                    f.when = [n[0], n[1], n[2], n[3], n[4]];
                }
            }
            Some("Player seat") => {
                let t = p.split_once(':').map(|(_, r)| r).unwrap_or("").trim();
                let (s, name) = t.split_once(' ').unwrap_or((t, ""));
                if let Some(seat) = s.chars().next().and_then(seat_from_char) {
                    f.human = seat;
                }
                f.human_name = name.trim().to_string();
            }
            Some("At the table") => f.table_notes.push(p.split_once(':').map(|(_, r)| r).unwrap_or("").trim().to_string()),
            Some("AI text") => {
                let Some((head, body)) = p.split_once("):") else { continue };
                let inner = head.trim_start_matches("AI text").trim().trim_start_matches('(');
                let parts: Vec<&str> = inner.splitn(3, ',').map(str::trim).collect();
                let Ok(k) = parts[0].parse::<usize>() else { continue };
                let body = body.trim().to_string();
                let at = match ai.iter().position(|(n, _)| *n == k) {
                    Some(i) => i,
                    None => {
                        ai.push((k, AiText { kind: String::new(), writer: String::new(), text: String::new(), made_for: String::new() }));
                        ai.len() - 1
                    }
                };
                let a = &mut ai[at].1;
                match parts.len() {
                    3 => {
                        a.kind = parts[1].to_string();
                        a.writer = parts[2].to_string();
                        a.text = if body == "-" { String::new() } else { body };
                    }
                    2 if parts[1] == "made for" => a.made_for = body,
                    _ => {
                        if !a.text.is_empty() {
                            a.text.push('\n');
                        }
                        a.text.push_str(&body);
                    }
                }
            }
            _ => {}
        }
    }
    let mut all: Vec<(usize, Variation)> = vars;
    if let Some(c) = closed_b {
        for p in items(c) {
            if let Some((n, mut v)) = Variation::from_bdl(&p).filter(|_| kind_of(&p) == Some("Variation")) {
                v.room = 1;
                all.push((n, v));
            }
        }
    }
    all.sort_by_key(|(n, _)| *n);
    f.variations = all.into_iter().map(|(_, v)| v).collect();
    f.ai = ai.into_iter().map(|(_, a)| a).collect();
    Ok(f)
}

pub fn save(f: &Facts, base: &Path, cfg: Option<&iq_llm::Config>) -> Result<[PathBuf; 3], String> {
    if let Some(d) = base.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let paths = [base.with_extension("bdl"), base.with_extension("pbn"), base.with_extension("pdf")];
    let bdl = sgw::write_bdl(&annotate::sgw_file(f, true));
    std::fs::write(&paths[0], bdl.as_bytes()).map_err(|e| format!("{}: {e}", paths[0].display()))?;
    let mut g = facts_from_bdl(&bdl).map_err(|e| format!("the .bdl just written could not be read back: {e}"))?;
    g.dd = f.dd.clone();
    g.open.lost = f.open.lost.clone();
    if let (Some(a), Some(b)) = (g.closed.as_mut(), f.closed.as_ref()) {
        a.lost = b.lost.clone();
    }
    crate::annotate_ui::complete(&mut g);
    std::fs::write(&paths[1], annotate::pbn(&g).as_bytes()).map_err(|e| format!("{}: {e}", paths[1].display()))?;
    let col = crate::annotate_ui::column_of(&g, cfg);
    std::fs::write(&paths[2], crate::annotate_pdf::report_with(&g, &col).to_bytes()).map_err(|e| format!("{}: {e}", paths[2].display()))?;
    Ok(paths)
}

pub fn base_in(folder: &Path, when: [i32; 6], board: i64) -> PathBuf {
    let stem = format!("bridge_{:04}{:02}{:02}_{:02}{:02}{:02}_board{board}_compare", when[0], when[1], when[2], when[3], when[4], when[5]);
    let taken = |b: &Path| ["bdl", "pbn", "pdf"].iter().any(|e| b.with_extension(e).exists());
    let mut base = folder.join(&stem);
    let mut k = 2;
    while taken(&base) {
        base = folder.join(format!("{stem}_{k}"));
        k += 1;
    }
    base
}

pub fn run_of_room(f: &Facts, r: &Room, closed: bool) -> crate::rooms::BoardRun {
    crate::rooms::BoardRun {
        table: if closed { "closed" } else { "open" }.into(),
        board_number: f.board,
        pavlicek_id: String::new(),
        hands: f.hands.clone(),
        auction: r.auction.clone(),
        tricks: r.tricks.clone(),
        contract: r.contract,
        declarer_tricks: r.declarer_tricks,
        ns_score: r.ns_score,
        ew_score: -r.ns_score,
        played: r.contract.is_some() && r.tricks.len() == 13,
        ns_system: r.ns_system.clone(),
        ew_system: r.ew_system.clone(),
        vulnerability: Some(f.vul),
    }
}

pub fn facts_of_runs(open: &crate::rooms::BoardRun, closed: Option<&crate::rooms::BoardRun>, dealer: Seat) -> Facts {
    let room = |r: &crate::rooms::BoardRun, computer: bool| Room {
        players: if computer { ["Computer"; 4].map(String::from) } else { Default::default() },
        auction: r.auction.clone(),
        tricks: r.tricks.iter().filter(|t| t.cards.len() == 4).cloned().collect(),
        contract: r.contract,
        declarer_tricks: r.declarer_tricks,
        ns_score: r.ns_score,
        ns_system: r.ns_system.clone(),
        ew_system: r.ew_system.clone(),
        lost: None,
        signals: vec![],
    };
    Facts {
        board: open.board_number,
        dealer,
        vul: open.vulnerability.unwrap_or(Vulnerability::None),
        hands: open.hands.clone(),
        when: crate::annotate_ui::when_now(),
        event: annotate::PROGRAM.into(),
        scoring: "IMP".into(),
        human: SOUTH,
        human_name: String::new(),
        conventions: Default::default(),
        open: room(open, false),
        closed: closed.map(|c| room(c, true)),
        dd: None,
        ai: vec![],
        table_notes: vec![],
        variations: vec![],
    }
}

pub fn compare_lines(s: &crate::State, open: &crate::rooms::BoardRun, dealer: Seat) -> (String, Vec<String>) {
    let key = key_of(open.board_number, &open.hands);
    let list = s.vars.of(&key);
    let note = if list.is_empty() {
        "Variations: step either room to a point (the arrows, or a card in the lists), then Play on or Other call below. Each line you play is kept here and saved with the board.".to_string()
    } else {
        format!("Your variations ({}): kept with the board (Save board writes them into the .bdl, .pbn and .pdf). More: step to a point, then Play on or Other call.", list.len())
    };
    (note, list.iter().enumerate().map(|(i, v)| v.line(i + 1, dealer)).collect())
}

impl crate::Ctl {
    pub fn cmp_save(&self) {
        let job = {
            let s = self.shared.lock().unwrap();
            let Some((open, closed, dealer)) = Self::both_runs(&s) else { return };
            let key = key_of(open.board_number, &open.hands);
            let mut f = match (&s.vars.loaded, s.rooms.cmp.is_some()) {
                (Some(l), true) if s.vars.key == key => l.clone(),
                (_, false) => crate::annotate_ui::facts_of(&s).unwrap_or_else(|| facts_of_runs(&open, closed.as_ref(), dealer)),
                _ => facts_of_runs(&open, closed.as_ref(), dealer),
            };
            f.variations = s.vars.of(&key).to_vec();
            f.when = crate::annotate_ui::when_now();
            let base = base_in(&crate::annotate_ui::folder(), iq_common::localtime::local_now(), f.board);
            let cfg = s.ai.as_ref().map(|a| a.config().clone());
            (f, base, cfg, s.annot.sync)
        };
        let (mut f, base, cfg, sync) = job;
        let me = self.clone();
        let mut work = move || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::annotate_ui::complete(&mut f);
                save(&f, &base, cfg.as_ref())
            }))
            .unwrap_or_else(|_| Err("the board's files could not be made".into()))
        };
        self.shared.lock().unwrap().note.status = "Saving the board with its variations ...".into();
        self.show();
        if sync {
            let r = work();
            self.cmp_saved(r);
            return;
        }
        std::thread::spawn(move || {
            let r = work();
            let _ = slint::invoke_from_event_loop(move || me.cmp_saved(r));
        });
    }

    fn cmp_saved(&self, r: Result<[PathBuf; 3], String>) {
        let text = match &r {
            Ok(p) => {
                let mut s = self.shared.lock().unwrap();
                s.vars.saved = Some(p[0].clone());
                s.note.status = format!("Saved {} .pbn .pdf", p[0].display());
                format!(
                    "Saved the board, both rooms and your variations:\n\n  {}  (the board's own file: Load .bdl in Compare opens it again, with the variations)\n  {}  (Portable Bridge Notation, the variations and the AI analysis as comments)\n  {}  (to read and print)",
                    p[0].display(),
                    p[1].display(),
                    p[2].display()
                )
            }
            Err(e) => {
                let msg = format!("The board could not be saved in {}: {e}", crate::annotate_ui::folder().display());
                self.shared.lock().unwrap().note.status = msg.clone();
                msg
            }
        };
        self.open_overlay("Save board", &text);
    }

    pub fn cmp_load(&self) {
        self.scores_browse(crate::scores::Purpose::Extra(crate::commands_extra::FB_CMP_LOAD));
    }
}

pub fn load_into(s: &mut crate::State, path: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let f = facts_from_bdl(&text).map_err(|e| format!("This file could not be read as a board: {e}"))?;
    let open = run_of_room(&f, &f.open, false);
    let closed = f.closed.as_ref().map(|c| run_of_room(&f, c, true));
    let key = key_of(f.board, &f.hands);
    s.vars = Kept { key, list: f.variations.clone(), loaded: Some(f.clone()), saved: Some(path.to_path_buf()) };
    s.rooms.cmp = Some((open, closed, f.dealer));
    s.rooms.compare = Some(0);
    s.rooms.compare_closed = None;
    s.score_open = false;
    s.review = None;
    s.note.status = format!("Loaded {}: board {}, {} variation{}.", path.display(), f.board, f.variations.len(), if f.variations.len() == 1 { "" } else { "s" });
    Ok(())
}
