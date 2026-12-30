// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    W,
    B,
}

impl Color {
    pub fn opp(self) -> Color {
        match self {
            Color::W => Color::B,
            Color::B => Color::W,
        }
    }
    pub fn ch(self) -> char {
        match self {
            Color::W => 'w',
            Color::B => 'b',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    P,
    N,
    B,
    R,
    Q,
    K,
}

impl Kind {
    pub fn ch(self) -> char {
        match self {
            Kind::P => 'p',
            Kind::N => 'n',
            Kind::B => 'b',
            Kind::R => 'r',
            Kind::Q => 'q',
            Kind::K => 'k',
        }
    }
    pub fn from_ch(c: char) -> Option<Kind> {
        Some(match c.to_ascii_lowercase() {
            'p' => Kind::P,
            'n' => Kind::N,
            'b' => Kind::B,
            'r' => Kind::R,
            'q' => Kind::Q,
            'k' => Kind::K,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub color: Color,
    pub kind: Kind,
}

pub type Board = [Option<Piece>; 64];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Move,
    Enemy,
    SelfCap,
    Ep,
}

impl MoveKind {
    pub fn name(self) -> &'static str {
        match self {
            MoveKind::Move => "move",
            MoveKind::Enemy => "enemy",
            MoveKind::SelfCap => "self",
            MoveKind::Ep => "ep",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub frm: u8,
    pub to: u8,
    pub kind: MoveKind,
    pub promo: Option<Kind>,
    pub ep: Option<u8>,
    pub dbl: Option<u8>,
}

impl Move {
    fn new(frm: usize, to: usize, kind: MoveKind) -> Move {
        Move { frm: frm as u8, to: to as u8, kind, promo: None, ep: None, dbl: None }
    }
    pub fn same(&self, o: &Move) -> bool {
        self.frm == o.frm && self.to == o.to && self.promo == o.promo
    }
}

const FILES: &[u8; 8] = b"abcdefgh";

pub fn sqname(i: usize) -> String {
    format!("{}{}", FILES[i & 7] as char, 8 - (i >> 3))
}

const KN: [(i32, i32); 8] = [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)];
const KG: [(i32, i32); 8] = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];
const DIAG: [(i32, i32); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
const ORTH: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn inb(r: i32, c: i32) -> bool {
    (0..8).contains(&r) && (0..8).contains(&c)
}

fn ray(sq: usize, dr: i32, dc: i32) -> Vec<u8> {
    let (mut r, mut c) = ((sq >> 3) as i32 + dr, (sq & 7) as i32 + dc);
    let mut out = Vec::new();
    while inb(r, c) {
        out.push((r * 8 + c) as u8);
        r += dr;
        c += dc;
    }
    out
}

fn jumps(sq: usize, deltas: &[(i32, i32)]) -> Vec<u8> {
    let (r, c) = ((sq >> 3) as i32, (sq & 7) as i32);
    deltas.iter().filter(|(dr, dc)| inb(r + dr, c + dc)).map(|(dr, dc)| ((r + dr) * 8 + c + dc) as u8).collect()
}

pub struct Geo {
    pub diag: Vec<Vec<Vec<u8>>>,
    pub orth: Vec<Vec<Vec<u8>>>,
    pub queen: Vec<Vec<Vec<u8>>>,
    pub knight: Vec<Vec<u8>>,
    pub king: Vec<Vec<u8>>,
    pub pawn_from_w: Vec<Vec<u8>>,
    pub pawn_from_b: Vec<Vec<u8>>,
}

pub fn geo() -> &'static Geo {
    static G: OnceLock<Geo> = OnceLock::new();
    G.get_or_init(|| {
        let diag: Vec<Vec<Vec<u8>>> = (0..64).map(|s| DIAG.iter().map(|&(dr, dc)| ray(s, dr, dc)).collect()).collect();
        let orth: Vec<Vec<Vec<u8>>> = (0..64).map(|s| ORTH.iter().map(|&(dr, dc)| ray(s, dr, dc)).collect()).collect();
        let queen = (0..64).map(|s| [diag[s].clone(), orth[s].clone()].concat()).collect();
        Geo {
            diag,
            orth,
            queen,
            knight: (0..64).map(|s| jumps(s, &KN)).collect(),
            king: (0..64).map(|s| jumps(s, &KG)).collect(),
            pawn_from_w: (0..64).map(|s| jumps(s, &[(1, -1), (1, 1)])).collect(),
            pawn_from_b: (0..64).map(|s| jumps(s, &[(-1, -1), (-1, 1)])).collect(),
        }
    })
}

pub fn init_board() -> Board {
    let mut b: Board = [None; 64];
    let back = [Kind::R, Kind::N, Kind::B, Kind::Q, Kind::K, Kind::B, Kind::N, Kind::R];
    for c in 0..8 {
        b[c] = Some(Piece { color: Color::B, kind: back[c] });
        b[8 + c] = Some(Piece { color: Color::B, kind: Kind::P });
        b[48 + c] = Some(Piece { color: Color::W, kind: Kind::P });
        b[56 + c] = Some(Piece { color: Color::W, kind: back[c] });
    }
    b
}

fn is(b: &Board, sq: usize, color: Color, kind: Kind) -> bool {
    matches!(b[sq], Some(p) if p.color == color && p.kind == kind)
}

pub fn attacked(b: &Board, sq: usize, by: Color) -> bool {
    let g = geo();
    let pf = if by == Color::W { &g.pawn_from_w } else { &g.pawn_from_b };
    if pf[sq].iter().any(|&f| is(b, f as usize, by, Kind::P)) {
        return true;
    }
    if g.knight[sq].iter().any(|&f| is(b, f as usize, by, Kind::N)) {
        return true;
    }
    if g.king[sq].iter().any(|&f| is(b, f as usize, by, Kind::K)) {
        return true;
    }
    for r in &g.diag[sq] {
        for &f in r {
            if let Some(q) = b[f as usize] {
                if q.color == by && (q.kind == Kind::B || q.kind == Kind::Q) {
                    return true;
                }
                break;
            }
        }
    }
    for r in &g.orth[sq] {
        for &f in r {
            if let Some(q) = b[f as usize] {
                if q.color == by && (q.kind == Kind::R || q.kind == Kind::Q) {
                    return true;
                }
                break;
            }
        }
    }
    false
}

pub fn king_sq(b: &Board, color: Color) -> Option<usize> {
    (0..64).find(|&i| is(b, i, color, Kind::K))
}

pub fn in_check(b: &Board, color: Color) -> bool {
    match king_sq(b, color) {
        Some(k) => attacked(b, k, color.opp()),
        None => false,
    }
}

pub fn pos_key(b: &Board, turn: Color, ep: Option<u8>) -> String {
    let mut s = String::new();
    s.push(turn.ch());
    if let Some(ep) = ep {
        let (r, c) = ((ep >> 3) as i32, (ep & 7) as i32);
        let pr = if turn == Color::W { r + 1 } else { r - 1 };
        for dc in [-1, 1] {
            if inb(pr, c + dc) && is(b, (pr * 8 + c + dc) as usize, turn, Kind::P) {
                s.push_str(&ep.to_string());
                break;
            }
        }
    }
    for p in b.iter() {
        match p {
            Some(p) => {
                s.push(p.color.ch());
                s.push(p.kind.ch());
            }
            None => s.push('-'),
        }
    }
    s
}

pub fn insufficient_material(b: &Board) -> bool {
    let mut minors: [Vec<i32>; 2] = [vec![], vec![]];
    for i in 0..64usize {
        let Some(p) = b[i] else { continue };
        let side = if p.color == Color::W { 0 } else { 1 };
        match p.kind {
            Kind::K => {}
            Kind::N => minors[side].push(-1),
            Kind::B => minors[side].push((((i >> 3) + (i & 7)) & 1) as i32),
            _ => return false,
        }
    }
    let n = minors[0].len() + minors[1].len();
    if n <= 1 {
        return true;
    }
    minors[0].len() == 1 && minors[1].len() == 1 && minors[0][0] >= 0 && minors[1][0] >= 0 && minors[0][0] == minors[1][0]
}

fn push_pawn(moves: &mut Vec<Move>, frm: usize, to: usize, promo: bool, kind: MoveKind) {
    if promo {
        for t in [Kind::Q, Kind::R, Kind::B, Kind::N] {
            let mut m = Move::new(frm, to, kind);
            m.promo = Some(t);
            moves.push(m);
        }
    } else {
        moves.push(Move::new(frm, to, kind));
    }
}

fn target(moves: &mut Vec<Move>, b: &Board, color: Color, frm: usize, to: usize) -> bool {
    match b[to] {
        None => {
            moves.push(Move::new(frm, to, MoveKind::Move));
            false
        }
        Some(t) => {
            if t.color != color {
                moves.push(Move::new(frm, to, MoveKind::Enemy));
            } else if t.kind != Kind::K {
                moves.push(Move::new(frm, to, MoveKind::SelfCap));
            }
            true
        }
    }
}

pub fn pseudo_moves(b: &Board, color: Color, ep: Option<u8>) -> Vec<Move> {
    let g = geo();
    let mut moves = Vec::with_capacity(48);
    for frm in 0..64usize {
        let Some(p) = b[frm] else { continue };
        if p.color != color {
            continue;
        }
        let (r, c) = ((frm >> 3) as i32, (frm & 7) as i32);
        match p.kind {
            Kind::P => {
                let d = if color == Color::W { -1 } else { 1 };
                let (start_r, promo_r) = if color == Color::W { (6, 0) } else { (1, 7) };
                if inb(r + d, c) && b[((r + d) * 8 + c) as usize].is_none() {
                    push_pawn(&mut moves, frm, ((r + d) * 8 + c) as usize, r + d == promo_r, MoveKind::Move);
                    if r == start_r && b[((r + 2 * d) * 8 + c) as usize].is_none() {
                        let mut m = Move::new(frm, ((r + 2 * d) * 8 + c) as usize, MoveKind::Move);
                        m.dbl = Some(((r + d) * 8 + c) as u8);
                        moves.push(m);
                    }
                }
                for dc in [-1, 1] {
                    if !inb(r + d, c + dc) {
                        continue;
                    }
                    let to = ((r + d) * 8 + c + dc) as usize;
                    match b[to] {
                        Some(q) => {
                            if q.color != color {
                                push_pawn(&mut moves, frm, to, r + d == promo_r, MoveKind::Enemy);
                            } else if q.kind != Kind::K {
                                push_pawn(&mut moves, frm, to, r + d == promo_r, MoveKind::SelfCap);
                            }
                        }
                        None => {
                            if ep == Some(to as u8) {
                                let mut m = Move::new(frm, to, MoveKind::Ep);
                                m.ep = Some((r * 8 + c + dc) as u8);
                                moves.push(m);
                            }
                        }
                    }
                }
            }
            Kind::N => {
                for &to in &g.knight[frm] {
                    target(&mut moves, b, color, frm, to as usize);
                }
            }
            Kind::K => {
                for &to in &g.king[frm] {
                    target(&mut moves, b, color, frm, to as usize);
                }
            }
            Kind::B | Kind::R | Kind::Q => {
                let table = match p.kind {
                    Kind::B => &g.diag,
                    Kind::R => &g.orth,
                    _ => &g.queen,
                };
                for r in &table[frm] {
                    for &to in r {
                        if target(&mut moves, b, color, frm, to as usize) {
                            break;
                        }
                    }
                }
            }
        }
    }
    moves
}

pub fn apply_move(b: &Board, m: &Move) -> Board {
    let mut nb = *b;
    let p = nb[m.frm as usize].expect("piece on from square");
    nb[m.to as usize] = Some(match m.promo {
        Some(k) => Piece { color: p.color, kind: k },
        None => p,
    });
    nb[m.frm as usize] = None;
    if m.kind == MoveKind::Ep {
        nb[m.ep.unwrap() as usize] = None;
    }
    nb
}

pub fn ep_after(m: &Move) -> Option<u8> {
    m.dbl
}

fn pinned(b: &Board, ks: usize, color: Color) -> Vec<usize> {
    let g = geo();
    let mut out = Vec::new();
    for (table, kinds) in [(&g.diag, [Kind::B, Kind::Q]), (&g.orth, [Kind::R, Kind::Q])] {
        for r in &table[ks] {
            let mut mine: i32 = -1;
            for &f in r {
                let Some(q) = b[f as usize] else { continue };
                if q.color == color {
                    if mine >= 0 {
                        break;
                    }
                    mine = f as i32;
                } else {
                    if mine >= 0 && kinds.contains(&q.kind) {
                        out.push(mine as usize);
                    }
                    break;
                }
            }
        }
    }
    out
}

pub fn legal_moves(b: &Board, color: Color, ep: Option<u8>) -> Vec<Move> {
    let Some(ks) = king_sq(b, color) else { return pseudo_moves(b, color, ep) };
    let them = color.opp();
    let moves = pseudo_moves(b, color, ep);
    if attacked(b, ks, them) {
        return moves
            .into_iter()
            .filter(|m| !attacked(&apply_move(b, m), if m.frm as usize == ks { m.to as usize } else { ks }, them))
            .collect();
    }
    let pins = pinned(b, ks, color);
    let mut out = Vec::with_capacity(moves.len());
    for m in moves {
        if m.frm as usize == ks {
            if !attacked(&apply_move(b, &m), m.to as usize, them) {
                out.push(m);
            }
        } else if pins.contains(&(m.frm as usize)) || m.kind == MoveKind::Ep {
            if !attacked(&apply_move(b, &m), ks, them) {
                out.push(m);
            }
        } else {
            out.push(m);
        }
    }
    out
}

pub type San = String;

pub fn san_of(b: &Board, m: &Move, ep: Option<u8>) -> San {
    let p = b[m.frm as usize].expect("piece on from square");
    let cap = m.kind != MoveKind::Move;
    let mut s = String::new();
    if p.kind == Kind::P {
        if cap {
            s.push(FILES[(m.frm & 7) as usize] as char);
            s.push('x');
        }
        s.push_str(&sqname(m.to as usize));
        if let Some(k) = m.promo {
            s.push('=');
            s.push(k.ch().to_ascii_uppercase());
        }
    } else {
        let (mut amb, mut same_file, mut same_rank) = (false, false, false);
        for o in legal_moves(b, p.color, ep) {
            if o.to != m.to || o.frm == m.frm || b[o.frm as usize] != Some(p) {
                continue;
            }
            amb = true;
            if (o.frm & 7) == (m.frm & 7) {
                same_file = true;
            }
            if (o.frm >> 3) == (m.frm >> 3) {
                same_rank = true;
            }
        }
        let mut dis = String::new();
        if amb {
            if !same_file {
                dis.push(FILES[(m.frm & 7) as usize] as char);
            } else if !same_rank {
                dis.push_str(&(8 - (m.frm >> 3)).to_string());
            } else {
                dis = sqname(m.frm as usize);
            }
        }
        s.push(p.kind.ch().to_ascii_uppercase());
        s.push_str(&dis);
        if cap {
            s.push('x');
        }
        s.push_str(&sqname(m.to as usize));
    }
    let nb = apply_move(b, m);
    let enemy = p.color.opp();
    if in_check(&nb, enemy) {
        s.push(if legal_moves(&nb, enemy, ep_after(m)).is_empty() { '#' } else { '+' });
    }
    s
}

pub fn perft(b: &Board, turn: Color, ep: Option<u8>, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let ms = legal_moves(b, turn, ep);
    if depth == 1 {
        return ms.len() as u64;
    }
    ms.iter().map(|m| perft(&apply_move(b, m), turn.opp(), ep_after(m), depth - 1)).sum()
}
