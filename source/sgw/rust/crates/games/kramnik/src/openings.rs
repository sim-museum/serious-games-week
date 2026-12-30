// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai::{BOOK_PLIES, book, strip_checks};
use crate::rules::*;

fn find(board: &Board, turn: Color, ep: Option<u8>, san: &str) -> Option<Move> {
    legal_moves(board, turn, ep).into_iter().find(|m| strip_checks(&san_of(board, m, ep)) == san)
}

pub fn line(board: &Board, turn: Color, ep: Option<u8>, key: &str, first: &str, plies: usize) -> Vec<(Move, String)> {
    let mut out = vec![];
    let (mut b, mut t, mut e, mut k) = (*board, turn, ep, key.to_string());
    let mut san: Option<String> = Some(first.to_string());
    let bk = book();
    while let Some(s) = san.clone() {
        if s.is_empty() || out.len() >= plies {
            break;
        }
        let Some(m) = find(&b, t, e, &s) else { break };
        out.push((m, s.clone()));
        b = apply_move(&b, &m);
        e = ep_after(&m);
        t = t.opp();
        k = format!("{k} {s}").trim().to_string();
        if k.split_whitespace().count() >= BOOK_PLIES {
            break;
        }
        san = bk.get(&k).filter(|n| !n.is_empty()).map(|n| {
            let mut best: Option<(&String, &i64)> = None;
            for kv in n.iter() {
                if best.is_none_or(|b| kv.1 > b.1) {
                    best = Some(kv);
                }
            }
            best.unwrap().0.clone()
        });
    }
    out
}

pub fn ranked(stats: &[(String, i64, f64)]) -> Vec<(usize, String, i64, f64)> {
    stats.iter().enumerate().map(|(i, (san, n, pct))| ((i + 1).min(3), san.clone(), *n, *pct)).collect()
}

pub fn line_text(moves: &[(Move, String)], ply: usize) -> String {
    let mut parts = vec![];
    for (j, (_m, san)) in moves.iter().enumerate() {
        let p = ply + j;
        if p % 2 == 0 {
            parts.push(format!("{}.{}", p / 2 + 1, san));
        } else if j == 0 {
            parts.push(format!("{}...{}", p / 2 + 1, san));
        } else {
            parts.push(san.clone());
        }
    }
    parts.join(" ")
}
