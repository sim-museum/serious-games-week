// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai::{Book, strip_checks};
use crate::rules::*;
use indexmap::IndexMap;
use std::path::{Path, PathBuf};

fn square(s: usize) -> u8 {
    ((7 - s / 8) * 8 + s % 8) as u8
}

fn header(data: &[u8]) -> Option<(usize, usize)> {
    match data.get(..4)? {
        b"BOO!" => Some((u32::from_le_bytes(data.get(4..8)?.try_into().ok()?) as usize, 12)),
        b"UGWS" => Some((u16::from_le_bytes(data.get(4..6)?.try_into().ok()?) as usize, 8)),
        _ => None,
    }
}

#[derive(Clone)]
struct Cur {
    board: Board,
    turn: Color,
    ep: Option<u8>,
    line: Vec<(String, i64)>,
    dead: bool,
}

fn step(cur: &Cur, b0: u8, b1: u8, max_plies: usize) -> Cur {
    let (frm, to) = (square((b0 & 63) as usize), square((b1 & 63) as usize));
    if !cur.dead && cur.line.len() < max_plies {
        let m = legal_moves(&cur.board, cur.turn, cur.ep)
            .into_iter()
            .find(|m| m.frm == frm && m.to == to && m.kind != MoveKind::SelfCap && matches!(m.promo, None | Some(Kind::Q)));
        match m {
            None => Cur { dead: true, ..cur.clone() },
            Some(m) => {
                let san = strip_checks(&san_of(&cur.board, &m, cur.ep));
                let mut line = cur.line.clone();
                line.push((san, (b1 >> 6) as i64));
                Cur { board: apply_move(&cur.board, &m), turn: cur.turn.opp(), ep: ep_after(&m), line, dead: false }
            }
        }
    } else {
        Cur { dead: true, ..cur.clone() }
    }
}

pub fn read_obk(data: &[u8], max_plies: usize) -> Option<Book> {
    let (n, off) = header(data)?;
    if off + 2 * n > data.len() {
        return None;
    }
    let mut book: Book = IndexMap::new();
    let mut cur = Cur { board: init_board(), turn: Color::W, ep: None, line: vec![], dead: false };
    let mut pending: Vec<Cur> = vec![];
    for i in 0..n {
        let (b0, b1) = (data[off + 2 * i], data[off + 1 + 2 * i]);
        if b0 & 0x40 == 0 {
            pending.push(cur.clone());
        }
        cur = step(&cur, b0, b1, max_plies);
        if b0 & 0x80 != 0 {
            for k in 0..cur.line.len() {
                let key = cur.line[..k].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" ");
                let (san, w) = &cur.line[k];
                *book.entry(key).or_default().entry(san.clone()).or_insert(0) += w;
            }
            match pending.pop() {
                None => break,
                Some(p) => cur = p,
            }
        }
    }
    Some(book)
}

pub fn find_book(directory: &Path, name: &str) -> Option<PathBuf> {
    let d = directory.join("Data").join("Opening Books");
    if name.is_empty() || !d.is_dir() {
        return None;
    }
    std::fs::read_dir(&d)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().to_lowercase() == name.to_lowercase())
        .map(|e| e.path())
}

fn cm_square(name: &[char]) -> Option<usize> {
    if name.len() == 2 && ('a'..='h').contains(&name[0]) && ('1'..='8').contains(&name[1]) {
        return Some((8 - name[1].to_digit(10).unwrap() as usize) * 8 + (name[0] as usize - 'a' as usize));
    }
    None
}

pub fn markup(text: &str) -> (String, Vec<usize>, Vec<(usize, usize)>) {
    let t: Vec<char> = text.chars().collect();
    let (mut squares, mut arrows) = (vec![], vec![]);
    let mut i = 0;
    while i < t.len() {
        if t[i] == '{' && i + 1 < t.len() && t[i + 1].is_ascii_uppercase() {
            let mut s = i + 2;
            if s < t.len() && t[s] == ':' {
                s += 1;
            }
            let Some(e) = t[s..].iter().position(|&c| c == '}').map(|p| p + s) else { break };
            let (kind, body) = (t[i + 1], &t[s..e]);
            if kind == 'H' {
                let mut k = 0;
                while k + 1 < body.len() {
                    if let Some(sq) = cm_square(&body[k..k + 2]) {
                        squares.push(sq);
                    }
                    k += 2;
                }
            } else if kind == 'S' || kind == 'A' {
                let mut sq: Vec<[char; 2]> = vec![];
                let mut k = 0;
                while k + 1 < body.len() {
                    if ('a'..='h').contains(&body[k]) && ('1'..='8').contains(&body[k + 1]) {
                        sq.push([body[k], body[k + 1]]);
                        k += 2;
                    } else {
                        k += 1;
                    }
                }
                if sq.len() >= 2 {
                    if let (Some(a), Some(b)) = (cm_square(&sq[0]), cm_square(&sq[1])) {
                        arrows.push((a, b));
                    }
                }
            }
            i = e + 1;
        } else {
            i += 1;
        }
    }
    let mut plain = String::new();
    let mut i = 0;
    while i < t.len() {
        if t[i] == '{' {
            if let Some(e) = t[i..].iter().position(|&c| c == '}').map(|p| p + i) {
                plain.push(' ');
                i = e + 1;
                if i < t.len() && t[i] == ':' {
                    i += 1;
                }
                continue;
            }
        }
        plain.push(t[i]);
        i += 1;
    }
    let collapsed = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let c = collapsed.trim();
    let c = c.strip_prefix(':').map(str::trim).unwrap_or(c);
    (c.to_string(), squares, arrows)
}

const CP1252: [char; 32] = [
    '\u{20ac}', '\u{fffd}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}',
    '\u{160}', '\u{2039}', '\u{152}', '\u{fffd}', '\u{17d}', '\u{fffd}', '\u{fffd}', '\u{2018}', '\u{2019}', '\u{201c}',
    '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{fffd}',
    '\u{17e}', '\u{178}',
];

fn cp1252(b: &[u8]) -> String {
    b.iter().map(|&c| if (0x80..0xa0).contains(&c) { CP1252[(c - 0x80) as usize] } else { c as char }).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    pub eco: String,
    pub name: String,
    pub text: String,
    pub squares: Vec<usize>,
    pub arrows: Vec<(usize, usize)>,
}

pub fn read_comments(data: &[u8], max_plies: usize) -> Option<IndexMap<String, Comment>> {
    let (n, off) = header(data)?;
    let mut lines: IndexMap<usize, String> = IndexMap::new();
    let mut cur = Cur { board: init_board(), turn: Color::W, ep: None, line: vec![], dead: false };
    let mut pending: Vec<Cur> = vec![];
    for i in 0..n.min((data.len() - off.min(data.len())) / 2) {
        let (b0, b1) = (data[off + 2 * i], data[off + 1 + 2 * i]);
        if b0 & 0x40 == 0 {
            pending.push(cur.clone());
        }
        let was_dead = cur.dead || cur.line.len() >= max_plies;
        cur = step(&cur, b0, b1, max_plies);
        if !was_dead && !cur.dead {
            lines.insert(i + 1, cur.line.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" "));
        }
        if b0 & 0x80 != 0 {
            match pending.pop() {
                None => break,
                Some(p) => cur = p,
            }
        }
    }
    struct Rec {
        eco: String,
        name: String,
        raw: String,
    }
    let mut recs: IndexMap<u32, Rec> = IndexMap::new();
    let mut p = off + 2 * n;
    while p + 6 <= data.len() {
        let idx = u32::from_le_bytes(data[p..p + 4].try_into().unwrap());
        let head = u16::from_le_bytes(data[p + 4..p + 6].try_into().unwrap());
        if head & 0x8000 == 0 {
            break;
        }
        let (size, kind) = ((head & 0xFF) as usize, (head >> 8) & 0x7F);
        let chunk = cp1252(&data[p + 6..(p + 6 + size).min(data.len())]);
        p += 6 + size;
        let r = recs.entry(idx).or_insert(Rec { eco: String::new(), name: String::new(), raw: String::new() });
        match kind {
            2 => r.eco = chunk.trim().to_string(),
            0 => r.name = markup(&chunk).0.trim().trim_end_matches('.').trim().to_string(),
            1 => r.raw.push_str(&chunk),
            _ => {}
        }
    }
    let mut out = IndexMap::new();
    for (idx, r) in recs {
        let Some(key) = lines.get(&(idx as usize)) else { continue };
        let (text, squares, arrows) = markup(&r.raw);
        out.insert(key.clone(), Comment { eco: r.eco, name: r.name, text, squares, arrows });
    }
    Some(out)
}
