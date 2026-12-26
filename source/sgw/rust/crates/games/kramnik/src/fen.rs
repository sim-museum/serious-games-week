// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::rules::*;

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1";

pub fn uci_of(m: &Move) -> String {
    let mut s = sqname(m.frm as usize) + &sqname(m.to as usize);
    if let Some(k) = m.promo {
        s.push(k.ch());
    }
    s
}

pub fn to_fen(b: &Board, turn: Color, ep: Option<u8>, half: u32, full: u32) -> String {
    let mut rows = Vec::new();
    for r in 0..8 {
        let (mut s, mut gap) = (String::new(), 0);
        for c in 0..8 {
            match b[r * 8 + c] {
                None => gap += 1,
                Some(p) => {
                    if gap > 0 {
                        s.push_str(&gap.to_string());
                        gap = 0;
                    }
                    s.push(if p.color == Color::W { p.kind.ch().to_ascii_uppercase() } else { p.kind.ch() });
                }
            }
        }
        if gap > 0 {
            s.push_str(&gap.to_string());
        }
        rows.push(s);
    }
    format!(
        "{} {} - {} {} {}",
        rows.join("/"),
        turn.ch(),
        ep.map(|e| sqname(e as usize)).unwrap_or_else(|| "-".to_string()),
        half,
        full
    )
}

fn parse_sq(s: &str) -> Option<u8> {
    let b = s.as_bytes();
    if b.len() < 2 || !(b'a'..=b'h').contains(&b[0]) || !(b'1'..=b'8').contains(&b[1]) {
        return None;
    }
    Some((8 - (b[1] - b'0')) * 8 + (b[0] - b'a'))
}

pub fn from_fen(fen: &str) -> Result<(Board, Color, Option<u8>, u32, u32), String> {
    let f: Vec<&str> = fen.split_whitespace().collect();
    if f.len() < 2 {
        return Err("short FEN".into());
    }
    let mut b: Board = [None; 64];
    let mut i = 0usize;
    for ch in f[0].chars() {
        if ch == '/' {
            continue;
        }
        if let Some(d) = ch.to_digit(10) {
            i += d as usize;
        } else {
            let kind = Kind::from_ch(ch).ok_or_else(|| format!("bad piece {ch}"))?;
            if i >= 64 {
                return Err("FEN too long".into());
            }
            b[i] = Some(Piece { color: if ch.is_ascii_uppercase() { Color::W } else { Color::B }, kind });
            i += 1;
        }
    }
    let turn = if f[1] == "w" { Color::W } else { Color::B };
    let ep = if f.len() < 4 || f[3] == "-" { None } else { Some(parse_sq(f[3]).ok_or("bad ep square")?) };
    let half = f.get(4).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
    let full = f.get(5).map(|s| s.parse().unwrap_or(1)).unwrap_or(1);
    Ok((b, turn, ep, half, full))
}
