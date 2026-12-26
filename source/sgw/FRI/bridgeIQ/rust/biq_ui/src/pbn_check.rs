// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct Game {
    pub tags: Vec<(String, String)>,
    pub calls: Vec<String>,
    pub play: Vec<Vec<String>>,
    pub comments: Vec<String>,
}

impl Game {
    pub fn tag(&self, k: &str) -> Option<&str> {
        self.tags.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }
}

const MANDATORY: [&str; 15] = ["Event", "Site", "Date", "Board", "West", "North", "East", "South", "Dealer", "Vulnerable", "Deal", "Scoring", "Declarer", "Contract", "Result"];
const SEATS: &str = "NESW";
const RANKS: &str = "AKQJT98765432";
const SUITS: &str = "SHDC";

#[derive(Debug)]
enum Tok {
    Tag(String, String),
    Comment(String),
    Word(String),
}

fn tokens(text: &str, errs: &mut Vec<String>, g: usize) -> Vec<Tok> {
    let ch: Vec<char> = text.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '{' => {
                let s = i + 1;
                i += 1;
                while i < ch.len() && ch[i] != '}' {
                    if ch[i] == '{' {
                        errs.push(format!("game {g}: a brace inside a comment"));
                    }
                    i += 1;
                }
                if i >= ch.len() {
                    errs.push(format!("game {g}: a comment is not closed"));
                }
                out.push(Tok::Comment(ch[s..i.min(ch.len())].iter().collect()));
                i += 1;
            }
            ';' => {
                let s = i + 1;
                while i < ch.len() && ch[i] != '\n' {
                    i += 1;
                }
                out.push(Tok::Comment(ch[s..i].iter().collect()));
            }
            '[' => {
                let mut j = i + 1;
                let s = j;
                while j < ch.len() && (ch[j].is_ascii_alphanumeric() || ch[j] == '_') {
                    j += 1;
                }
                let name: String = ch[s..j].iter().collect();
                if name.is_empty() {
                    errs.push(format!("game {g}: a tag without a name"));
                }
                if j >= ch.len() || ch[j] != ' ' || ch.get(j + 1) != Some(&'"') {
                    errs.push(format!("game {g}: tag {name}: the export format wants one space, then the quoted value"));
                }
                while j < ch.len() && ch[j] != '"' && ch[j] != ']' {
                    j += 1;
                }
                let mut value = String::new();
                if j < ch.len() && ch[j] == '"' {
                    j += 1;
                    loop {
                        match ch.get(j) {
                            None | Some('\n') => {
                                errs.push(format!("game {g}: tag {name}: the value is not closed"));
                                break;
                            }
                            Some('"') => {
                                j += 1;
                                break;
                            }
                            Some('\\') => match ch.get(j + 1) {
                                Some(&e) if e == '\\' || e == '"' => {
                                    value.push(e);
                                    j += 2;
                                }
                                _ => {
                                    errs.push(format!("game {g}: tag {name}: a backslash that escapes nothing"));
                                    j += 1;
                                }
                            },
                            Some(&x) => {
                                value.push(x);
                                j += 1;
                            }
                        }
                    }
                }
                if ch.get(j) != Some(&']') {
                    errs.push(format!("game {g}: tag {name}: no ']' right after the value"));
                    while j < ch.len() && ch[j] != ']' {
                        j += 1;
                    }
                }
                out.push(Tok::Tag(name, value));
                i = j + 1;
            }
            _ => {
                let s = i;
                while i < ch.len() && !ch[i].is_whitespace() && !"{[;".contains(ch[i]) {
                    i += 1;
                }
                out.push(Tok::Word(ch[s..i].iter().collect()));
            }
        }
    }
    out
}

fn card_of(t: &str) -> Option<(usize, usize)> {
    let b: Vec<char> = t.chars().collect();
    if b.len() != 2 {
        return None;
    }
    Some((SUITS.find(b[0])?, RANKS.find(b[1])?))
}

fn seat_of(s: &str) -> Option<usize> {
    if s.len() == 1 { SEATS.find(s) } else { None }
}

fn deal(v: &str, errs: &mut Vec<String>, g: usize) -> Option<[Vec<(usize, usize)>; 4]> {
    let (first, rest) = v.split_once(':')?;
    let first = seat_of(first)?;
    let hands: Vec<&str> = rest.split(' ').collect();
    if hands.len() != 4 {
        errs.push(format!("game {g}: Deal must give four hands"));
        return None;
    }
    let mut out: [Vec<(usize, usize)>; 4] = Default::default();
    let mut seen = BTreeSet::new();
    for (k, h) in hands.iter().enumerate() {
        let suits: Vec<&str> = h.split('.').collect();
        if suits.len() != 4 {
            errs.push(format!("game {g}: Deal: hand {h:?} is not four suits"));
            return None;
        }
        let seat = (first + k) % 4;
        for (su, ranks) in suits.iter().enumerate() {
            let mut last = None;
            for r in ranks.chars() {
                let Some(ri) = RANKS.find(r) else {
                    errs.push(format!("game {g}: Deal: {r:?} is no rank"));
                    return None;
                };
                if last.is_some_and(|l| ri <= l) {
                    errs.push(format!("game {g}: Deal: the ranks of {ranks:?} are not high to low"));
                }
                last = Some(ri);
                if !seen.insert((su, ri)) {
                    errs.push(format!("game {g}: Deal: a card twice"));
                }
                out[seat].push((su, ri));
            }
        }
        if out[seat].len() != 13 {
            errs.push(format!("game {g}: Deal: {} holds {} cards", &SEATS[seat..seat + 1], out[seat].len()));
        }
    }
    Some(out)
}

fn score_like(v: &str) -> bool {
    let t: Vec<&str> = v.split_whitespace().collect();
    let num = |s: &str| s.parse::<f64>().is_ok();
    match t.as_slice() {
        [n] => num(n),
        [a, n] => (*a == "NS" || *a == "EW") && num(n),
        [a, n, b, m] => ((*a == "NS" && *b == "EW") || (*a == "EW" && *b == "NS")) && num(n) && num(m),
        _ => false,
    }
}

fn call(t: &str) -> Option<(u8, usize)> {
    let t = t.trim_end_matches(['!', '?']);
    match t {
        "Pass" => Some((0, 0)),
        "X" => Some((1, 0)),
        "XX" => Some((2, 0)),
        _ => {
            let level = t.chars().next()?.to_digit(10)? as usize;
            if !(1..=7).contains(&level) {
                return None;
            }
            let strain = ["C", "D", "H", "S", "NT"].iter().position(|s| *s == &t[1..])?;
            Some((3, (level - 1) * 5 + strain))
        }
    }
}

fn check_game(g: usize, text: &str, errs: &mut Vec<String>) -> Game {
    let mut game = Game::default();
    let toks = tokens(text, errs, g);
    let mut sections: Vec<(String, String, Vec<String>)> = vec![];
    for t in toks {
        match t {
            Tok::Tag(k, v) => sections.push((k, v, vec![])),
            Tok::Comment(c) => game.comments.push(c),
            Tok::Word(w) => match sections.last_mut() {
                Some(s) => s.2.push(w),
                None => errs.push(format!("game {g}: {w:?} before the first tag")),
            },
        }
    }
    game.tags = sections.iter().map(|(k, v, _)| (k.clone(), v.clone())).collect();
    let names: Vec<&str> = sections.iter().map(|s| s.0.as_str()).collect();
    if names.len() < 15 || names[..15] != MANDATORY {
        errs.push(format!("game {g}: the 15 mandatory tags must come first, in their order: {:?}", &names[..names.len().min(15)]));
    }
    let mut stage = 0u8;
    let mut last_sup: Option<&str> = None;
    let mut prev: &str = "";
    for n in names.iter().skip(15) {
        match *n {
            "Note" => {
                if prev != "Auction" && prev != "Play" && prev != "Note" {
                    errs.push(format!("game {g}: a Note tag away from the auction or play section"));
                }
                continue;
            }
            "Auction" if stage == 0 => stage = 1,
            "Play" if stage <= 1 => stage = 2,
            "Auction" | "Play" => errs.push(format!("game {g}: {n} out of its place")),
            _ => {
                stage = 2;
                if let Some(l) = last_sup {
                    if *n <= l {
                        errs.push(format!("game {g}: the supplemental tags are not sorted by name ({l} then {n})"));
                    }
                }
                last_sup = Some(n);
            }
        }
        prev = n;
    }
    for (k, _, data) in &sections {
        if !data.is_empty() && !["Auction", "Play", "OptimumResultTable"].contains(&k.as_str()) {
            errs.push(format!("game {g}: data after tag {k}: {:?}", data));
        }
    }
    let tag = |k: &str| game.tag(k).map(str::to_string);
    if let Some(d) = tag("Date") {
        let ok = d.len() == 10 && d.chars().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == '.' } else { c.is_ascii_digit() || c == '?' });
        if !ok {
            errs.push(format!("game {g}: Date {d:?}"));
        }
    }
    if tag("Board").is_none_or(|b| b.parse::<u32>().is_err()) {
        errs.push(format!("game {g}: Board must be a number"));
    }
    let dealer = tag("Dealer").and_then(|d| seat_of(&d));
    if dealer.is_none() {
        errs.push(format!("game {g}: Dealer"));
    }
    if !tag("Vulnerable").is_some_and(|v| ["None", "NS", "EW", "All"].contains(&v.as_str())) {
        errs.push(format!("game {g}: Vulnerable"));
    }
    let hands = tag("Deal").and_then(|d| deal(&d, errs, g));
    if hands.is_none() {
        errs.push(format!("game {g}: Deal"));
    }
    let contract = tag("Contract").unwrap_or_default();
    let declarer = tag("Declarer").unwrap_or_default();
    let passed = contract == "Pass";
    let c_parsed = if passed {
        None
    } else {
        let x = contract.strip_suffix("XX").map(|c| (c, 2)).or_else(|| contract.strip_suffix('X').map(|c| (c, 1))).unwrap_or((&contract, 0));
        match call(x.0) {
            Some((3, b)) => Some((b, x.1)),
            _ => {
                errs.push(format!("game {g}: Contract {contract:?}"));
                None
            }
        }
    };
    let decl = seat_of(&declarer);
    if passed != declarer.is_empty() || (!passed && decl.is_none()) {
        errs.push(format!("game {g}: Declarer {declarer:?} with Contract {contract:?}"));
    }
    let result = tag("Result").unwrap_or_default();
    let result_n: Option<usize> = result.parse().ok().filter(|n| *n <= 13);
    if passed != result.is_empty() || (!passed && result_n.is_none()) {
        errs.push(format!("game {g}: Result {result:?}"));
    }
    if let Some(r) = tag("Room") {
        if r != "Open" && r != "Closed" {
            errs.push(format!("game {g}: Room {r:?}"));
        }
    }
    for k in ["Score", "ScoreIMP", "OptimumScore"] {
        if let Some(v) = tag(k) {
            if !score_like(&v) {
                errs.push(format!("game {g}: {k} {v:?}"));
            }
        }
    }
    if let Some(v) = tag("DoubleDummyTricks") {
        if v.len() != 20 || !v.chars().all(|c| c.is_ascii_hexdigit() && c.to_digit(16).unwrap() <= 13) {
            errs.push(format!("game {g}: DoubleDummyTricks {v:?}"));
        }
    }
    if let Some((_, _, d)) = sections.iter().find(|s| s.0 == "OptimumResultTable") {
        let ok = d.len() == 60 && d.chunks(3).all(|r| seat_of(&r[0]).is_some() && ["S", "H", "D", "C", "NT"].contains(&r[1].as_str()) && r[2].parse::<u8>().is_ok_and(|n| n <= 13));
        if !ok {
            errs.push(format!("game {g}: the optimum result table must have 20 rows of seat, strain, tricks"));
        }
    }
    let mut notes: BTreeMap<(usize, usize), ()> = BTreeMap::new();
    let mut sec = 0usize;
    for (k, v, _) in &sections {
        match k.as_str() {
            "Auction" => sec = 0,
            "Play" => sec = 1,
            "Note" => match v.split_once(':').and_then(|(n, _)| n.parse::<usize>().ok()) {
                Some(n) if (1..=32).contains(&n) => {
                    if notes.insert((sec, n), ()).is_some() {
                        errs.push(format!("game {g}: Note {n} twice"));
                    }
                }
                _ => errs.push(format!("game {g}: Note {v:?} must be \"n:text\", n from 1 to 32")),
            },
            _ => {}
        }
    }
    let mut used: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut derived: Option<(usize, usize, usize)> = None;
    if let Some((_, v, data)) = sections.iter().find(|s| s.0 == "Auction") {
        if seat_of(v) != dealer {
            errs.push(format!("game {g}: the auction must start with the dealer"));
        }
        let start = seat_of(v).unwrap_or(0);
        let mut calls: Vec<(usize, u8, usize)> = vec![];
        let mut ended = false;
        for w in data {
            if let Some(n) = w.strip_prefix('=').and_then(|x| x.strip_suffix('=')) {
                match n.parse::<usize>() {
                    Ok(n) if notes.contains_key(&(0, n)) => {
                        used.insert((0, n));
                    }
                    _ => errs.push(format!("game {g}: note reference {w} has no Note")),
                }
                continue;
            }
            if w.starts_with('$') {
                continue;
            }
            if ended {
                errs.push(format!("game {g}: {w:?} after the auction ended"));
                continue;
            }
            if w == "AP" {
                for _ in 0..3 {
                    calls.push(((start + calls.len()) % 4, 0, 0));
                }
                ended = true;
                continue;
            }
            if w == "*" {
                ended = true;
                continue;
            }
            let Some((kind, bid)) = call(w) else {
                errs.push(format!("game {g}: {w:?} is no call"));
                continue;
            };
            game.calls.push(w.clone());
            let seat = (start + calls.len()) % 4;
            let last_bid = calls.iter().rev().find(|c| c.1 == 3).copied();
            let last_non_pass = calls.iter().rev().find(|c| c.1 != 0).copied();
            let opp = |a: usize, b: usize| a % 2 != b % 2;
            match kind {
                3 if last_bid.is_some_and(|l| bid <= l.2) => errs.push(format!("game {g}: {w} is not sufficient")),
                1 if !last_non_pass.is_some_and(|l| l.1 == 3 && opp(l.0, seat)) => errs.push(format!("game {g}: double of no opponents' bid")),
                2 if !last_non_pass.is_some_and(|l| l.1 == 1 && opp(l.0, seat)) => errs.push(format!("game {g}: redouble of no opponents' double")),
                _ => {}
            }
            calls.push((seat, kind, bid));
            let n = calls.len();
            let tail_passes = calls.iter().rev().take_while(|c| c.1 == 0).count();
            if (last_bid.is_some() || kind == 3) && tail_passes == 3 && n >= 4 || n == 4 && tail_passes == 4 {
                ended = true;
            }
        }
        if !ended {
            errs.push(format!("game {g}: the auction does not end"));
        }
        if let Some(lb) = calls.iter().rev().find(|c| c.1 == 3).copied() {
            let strain = lb.2 % 5;
            let side = lb.0 % 2;
            let first = calls.iter().find(|c| c.1 == 3 && c.2 % 5 == strain && c.0 % 2 == side).map(|c| c.0).unwrap_or(lb.0);
            let after: Vec<u8> = calls.iter().skip_while(|c| !(c.1 == 3 && c.2 == lb.2)).filter(|c| c.1 == 1 || c.1 == 2).map(|c| c.1).collect();
            derived = Some((lb.2, after.last().copied().unwrap_or(0) as usize, first));
        }
        match (derived, c_parsed, decl) {
            (Some((b, x, d)), Some((cb, cx)), Some(dd)) => {
                if b != cb || x != cx || d != dd {
                    errs.push(format!("game {g}: the auction does not give the Contract and Declarer tags"));
                }
            }
            (None, None, _) => {}
            _ => errs.push(format!("game {g}: the auction and the Contract tag disagree")),
        }
    }
    if let Some((_, v, data)) = sections.iter().find(|s| s.0 == "Play") {
        let (Some(hands), Some(d), Some((cb, _))) = (hands.as_ref(), decl, c_parsed) else {
            errs.push(format!("game {g}: a play section needs Deal, Declarer and Contract"));
            return game;
        };
        let first = (d + 1) % 4;
        if seat_of(v) != Some(first) {
            errs.push(format!("game {g}: the play must start with declarer's left-hand opponent"));
        }
        let trump = match cb % 5 {
            0 => Some(3),
            1 => Some(2),
            2 => Some(1),
            3 => Some(0),
            _ => None,
        };
        let mut held: [BTreeSet<(usize, usize)>; 4] = Default::default();
        for s in 0..4 {
            held[s] = hands[s].iter().copied().collect();
        }
        let mut row: Vec<String> = vec![];
        let mut rows: Vec<Vec<String>> = vec![];
        let mut star = false;
        for w in data {
            if let Some(n) = w.strip_prefix('=').and_then(|x| x.strip_suffix('=')) {
                match n.parse::<usize>() {
                    Ok(n) if notes.contains_key(&(1, n)) => {
                        used.insert((1, n));
                    }
                    _ => errs.push(format!("game {g}: note reference {w} has no Note")),
                }
                continue;
            }
            if w.starts_with('$') {
                continue;
            }
            if w == "*" {
                star = true;
                continue;
            }
            if star {
                errs.push(format!("game {g}: {w:?} after the '*'"));
            }
            let w = w.trim_end_matches(['!', '?']).to_string();
            if w != "-" && card_of(&w).is_none() {
                errs.push(format!("game {g}: {w:?} is no card"));
            }
            row.push(w);
            if row.len() == 4 {
                rows.push(std::mem::take(&mut row));
            }
        }
        if !row.is_empty() {
            errs.push(format!("game {g}: a trick line without four cards"));
        }
        let mut leader = first;
        let mut decl_tricks = 0usize;
        let mut complete = 0usize;
        for (ti, r) in rows.iter().enumerate() {
            let by_seat: Vec<Option<(usize, usize)>> = (0..4).map(|s| card_of(&r[(s + 4 - first) % 4])).collect();
            if by_seat.iter().any(|c| c.is_none()) {
                if ti + 1 != rows.len() || !star {
                    errs.push(format!("game {g}: trick {}: a '-' in a trick that is not the last before a claim", ti + 1));
                }
                continue;
            }
            let led = by_seat[leader].unwrap();
            let mut best = leader;
            for k in 0..4 {
                let s = (leader + k) % 4;
                let c = by_seat[s].unwrap();
                if !held[s].remove(&c) {
                    errs.push(format!("game {g}: trick {}: {} does not hold {}", ti + 1, &SEATS[s..s + 1], r[(s + 4 - first) % 4]));
                }
                if c.0 != led.0 && held[s].iter().any(|h| h.0 == led.0) {
                    errs.push(format!("game {g}: trick {}: {} did not follow suit", ti + 1, &SEATS[s..s + 1]));
                }
                let b = by_seat[best].unwrap();
                let beats = if c.0 == b.0 { c.1 < b.1 } else { Some(c.0) == trump };
                if k > 0 && beats {
                    best = s;
                }
            }
            if best % 2 == d % 2 {
                decl_tricks += 1;
            }
            complete += 1;
            leader = best;
        }
        game.play = rows;
        if let Some(rn) = result_n {
            if complete == 13 && rn != decl_tricks {
                errs.push(format!("game {g}: Result {rn} but declarer took {decl_tricks} tricks"));
            }
            if complete < 13 && (rn < decl_tricks || rn > decl_tricks + 13 - complete) {
                errs.push(format!("game {g}: Result {rn} cannot follow {decl_tricks} tricks of {complete}"));
            }
        }
        if complete < 13 && !star {
            errs.push(format!("game {g}: fewer than 13 tricks and no '*'"));
        }
    }
    for k in notes.keys() {
        if !used.contains(k) {
            errs.push(format!("game {g}: Note {} is not referred to", k.1));
        }
    }
    game
}

pub fn check(text: &str) -> Result<Vec<Game>, Vec<String>> {
    let mut errs: Vec<String> = vec![];
    for (i, line) in text.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.len() > 255 {
            errs.push(format!("line {}: {} characters (at most 255)", i + 1, line.len()));
        }
        if let Some(c) = line.chars().find(|c| !(' '..='~').contains(c)) {
            errs.push(format!("line {}: the character {c:?} (tab, control or not ASCII)", i + 1));
        }
    }
    let lines: Vec<&str> = text.lines().collect();
    if lines.first() != Some(&"% PBN 2.1") || lines.get(1) != Some(&"% EXPORT") {
        errs.push("the file must start with \"% PBN 2.1\" and \"% EXPORT\"".into());
    }
    let mut games: Vec<String> = vec![];
    let mut cur = String::new();
    for l in &lines {
        if l.starts_with('%') && cur.is_empty() {
            continue;
        }
        if l.trim().is_empty() {
            if !cur.is_empty() {
                games.push(std::mem::take(&mut cur));
            }
            continue;
        }
        cur.push_str(l);
        cur.push('\n');
    }
    if !cur.is_empty() {
        games.push(cur);
    }
    if games.is_empty() {
        errs.push("no game".into());
    }
    let out: Vec<Game> = games.iter().enumerate().map(|(i, t)| check_game(i + 1, t, &mut errs)).collect();
    if errs.is_empty() { Ok(out) } else { Err(errs) }
}
