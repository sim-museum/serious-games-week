// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::{START_FEN, from_fen, to_fen, uci_of};
use crate::rules::*;

pub const CAP: i32 = 1000;

pub fn cap(cp: i32) -> i32 {
    cp.clamp(-CAP, CAP)
}

pub fn find(b: &Board, turn: Color, ep: Option<u8>, u: &str) -> Option<Move> {
    legal_moves(b, turn, ep).into_iter().find(|m| uci_of(m) == u)
}

pub struct Pos {
    pub board: Board,
    pub turn: Color,
    pub ep: Option<u8>,
    pub half: u32,
    pub full: u32,
}

pub fn replay(moves: &[String], start: &str) -> Result<Pos, String> {
    let (mut b, mut turn, mut ep, mut half, mut full) = from_fen(start)?;
    for u in moves {
        let m = find(&b, turn, ep, u).ok_or_else(|| format!("illegal move {u}"))?;
        let pawn = b[m.frm as usize].map(|p| p.kind == Kind::P).unwrap_or(false);
        half = if pawn || m.kind != MoveKind::Move { 0 } else { half + 1 };
        if turn == Color::B {
            full += 1;
        }
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
    }
    Ok(Pos { board: b, turn, ep, half, full })
}

pub fn replay_start(moves: &[String]) -> Result<Pos, String> {
    replay(moves, START_FEN)
}

pub fn fen_of(p: &Pos) -> String {
    to_fen(&p.board, p.turn, p.ep, p.half, p.full)
}

fn parse_sq(s: &[u8]) -> Option<usize> {
    if s.len() < 2 || !(b'a'..=b'h').contains(&s[0]) || !(b'1'..=b'8').contains(&s[1]) {
        return None;
    }
    Some((8 - (s[1] - b'0') as usize) * 8 + (s[0] - b'a') as usize)
}

pub fn is_self_capture(b: &Board, turn: Color, u: &str) -> bool {
    let u = u.as_bytes();
    let (Some(frm), Some(to)) = (parse_sq(u), u.get(2..).and_then(parse_sq)) else { return false };
    matches!((b[frm], b[to]), (Some(_), Some(t)) if t.color == turn)
}

fn nonpawn(b: &Board) -> i32 {
    b.iter()
        .flatten()
        .map(|p| match p.kind {
            Kind::N | Kind::B => 3,
            Kind::R => 5,
            Kind::Q => 9,
            _ => 0,
        })
        .sum()
}

const KN: [(i32, i32); 8] = [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)];
const KG: [(i32, i32); 8] = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];
const DIAG: [(i32, i32); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
const ORTH: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn inb(r: i32, c: i32) -> bool {
    (0..8).contains(&r) && (0..8).contains(&c)
}

fn reaches_zone(b: &Board, sq: usize, color: Color) -> bool {
    let Some(ks) = king_sq(b, color.opp()) else { return false };
    let in_zone = |t: usize| {
        let (tr, tc, kr, kc) = ((t >> 3) as i32, (t & 7) as i32, (ks >> 3) as i32, (ks & 7) as i32);
        t == ks || (tr - kr).abs().max((tc - kc).abs()) == 1
    };
    let p = b[sq].expect("piece on square");
    let (r, c) = ((sq >> 3) as i32, (sq & 7) as i32);
    match p.kind {
        Kind::N | Kind::K | Kind::P => {
            let hits: Vec<usize> = if p.kind == Kind::P {
                let d = if color == Color::W { -1 } else { 1 };
                [-1, 1].iter().filter(|&&dc| inb(r + d, c + dc)).map(|&dc| ((r + d) * 8 + c + dc) as usize).collect()
            } else {
                let ds: &[(i32, i32)] = if p.kind == Kind::N { &KN } else { &KG };
                ds.iter().filter(|&&(dr, dc)| inb(r + dr, c + dc)).map(|&(dr, dc)| ((r + dr) * 8 + c + dc) as usize).collect()
            };
            hits.into_iter().any(in_zone)
        }
        k => {
            let dirs: Vec<(i32, i32)> = match k {
                Kind::B => DIAG.to_vec(),
                Kind::R => ORTH.to_vec(),
                _ => DIAG.iter().chain(ORTH.iter()).copied().collect(),
            };
            for (dr, dc) in dirs {
                let (mut rr, mut cc) = (r + dr, c + dc);
                while inb(rr, cc) {
                    let s = (rr * 8 + cc) as usize;
                    if in_zone(s) {
                        return true;
                    }
                    if let Some(q) = b[s] {
                        if q.color != color {
                            break;
                        }
                    }
                    rr += dr;
                    cc += dc;
                }
            }
            false
        }
    }
}

fn ordinary(b: &Board, color: Color, ep: Option<u8>) -> i32 {
    legal_moves(b, color, ep).iter().filter(|m| m.kind != MoveKind::SelfCap).count() as i32
}

pub fn motif(b: &Board, turn: Color, ep: Option<u8>, m: &Move) -> &'static str {
    let piece = b[m.frm as usize].expect("mover").kind;
    let nb = apply_move(b, m);
    let last_rank = if turn == Color::W { 7 } else { 2 };
    if piece == Kind::P && (m.promo.is_some() || 8 - (m.to as i32 >> 3) == last_rank) {
        return "promotion";
    }
    if piece == Kind::K {
        if in_check(b, turn) {
            return "escape";
        }
        return if nonpawn(b) <= 26 { "king-walk" } else { "king-other" };
    }
    if in_check(&nb, turn.opp()) {
        return "check";
    }
    if reaches_zone(&nb, m.to as usize, turn) {
        return "attack";
    }
    if ordinary(&nb, turn, None) - ordinary(b, turn, ep) >= 2 {
        return "activation";
    }
    "reposition"
}
