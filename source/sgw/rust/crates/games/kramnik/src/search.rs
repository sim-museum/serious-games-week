// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::Game;
use crate::rules::*;
use std::time::{Duration, Instant};

pub const MATE: f64 = 1000000.0;
pub const THINK_S: f64 = 1.8;
pub const MAX_DEPTH: i32 = 12;
const SELFCAP_LEAD: f64 = 200.0;
const SELFCAP_BASE: f64 = 60.0;
const SELFCAP_SLOPE: f64 = 0.5;
const SELFCAP_CAP: f64 = 250.0;
const SELFCAP_MIN_PHASE: i32 = 10;

pub fn val(k: Kind) -> i32 {
    match k {
        Kind::P => 100,
        Kind::N => 320,
        Kind::B => 330,
        Kind::R => 500,
        Kind::Q => 900,
        Kind::K => 0,
    }
}

fn phase_of(k: Kind) -> i32 {
    match k {
        Kind::N | Kind::B => 1,
        Kind::R => 2,
        Kind::Q => 4,
        _ => 0,
    }
}

const PST_P: [i32; 64] = [0, 0, 0, 0, 0, 0, 0, 0, 50, 50, 50, 50, 50, 50, 50, 50, 10, 10, 20, 30, 30, 20, 10, 10,
    5, 5, 10, 25, 25, 10, 5, 5, 0, 0, 0, 20, 20, 0, 0, 0, 5, -5, -10, 0, 0, -10, -5, 5,
    5, 10, 10, -20, -20, 10, 10, 5, 0, 0, 0, 0, 0, 0, 0, 0];
const PST_N: [i32; 64] = [-50, -40, -30, -30, -30, -30, -40, -50, -40, -20, 0, 0, 0, 0, -20, -40, -30, 0, 10, 15, 15, 10, 0, -30,
    -30, 5, 15, 20, 20, 15, 5, -30, -30, 0, 15, 20, 20, 15, 0, -30, -30, 5, 10, 15, 15, 10, 5, -30,
    -40, -20, 0, 5, 5, 0, -20, -40, -50, -40, -30, -30, -30, -30, -40, -50];
const PST_B: [i32; 64] = [-20, -10, -10, -10, -10, -10, -10, -20, -10, 0, 0, 0, 0, 0, 0, -10, -10, 0, 5, 10, 10, 5, 0, -10,
    -10, 5, 5, 10, 10, 5, 5, -10, -10, 0, 10, 10, 10, 10, 0, -10, -10, 10, 10, 10, 10, 10, 10, -10,
    -10, 5, 0, 0, 0, 0, 5, -10, -20, -10, -10, -10, -10, -10, -10, -20];
const PST_R: [i32; 64] = [0, 0, 0, 0, 0, 0, 0, 0, 5, 10, 10, 10, 10, 10, 10, 5, -5, 0, 0, 0, 0, 0, 0, -5,
    -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0, -5,
    -5, 0, 0, 0, 0, 0, 0, -5, 0, 0, 0, 5, 5, 0, 0, 0];
const PST_Q: [i32; 64] = [-20, -10, -10, -5, -5, -10, -10, -20, -10, 0, 0, 0, 0, 0, 0, -10, -10, 0, 5, 5, 5, 5, 0, -10,
    -5, 0, 5, 5, 5, 5, 0, -5, 0, 0, 5, 5, 5, 5, 0, -5, -10, 5, 5, 5, 5, 5, 0, -10,
    -10, 0, 5, 0, 0, 0, 0, -10, -20, -10, -10, -5, -5, -10, -10, -20];
const PST_K: [i32; 64] = [-30, -40, -40, -50, -50, -40, -40, -30, -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30, -30, -40, -40, -50, -50, -40, -40, -30,
    -20, -30, -30, -40, -40, -30, -30, -20, -10, -20, -20, -20, -20, -20, -20, -10,
    20, 20, 0, 0, 0, 0, 20, 20, 20, 30, 10, 0, 0, 10, 30, 20];
const KING_EG: [i32; 64] = [-50, -40, -30, -20, -20, -30, -40, -50, -30, -20, -10, 0, 0, -10, -20, -30,
    -30, -10, 20, 30, 30, 20, -10, -30, -30, -10, 30, 40, 40, 30, -10, -30,
    -30, -10, 30, 40, 40, 30, -10, -30, -30, -10, 20, 30, 30, 20, -10, -30,
    -30, -30, 0, 0, 0, 0, -30, -30, -50, -30, -30, -30, -30, -30, -30, -50];

fn pst(k: Kind) -> &'static [i32; 64] {
    match k {
        Kind::P => &PST_P,
        Kind::N => &PST_N,
        Kind::B => &PST_B,
        Kind::R => &PST_R,
        Kind::Q => &PST_Q,
        Kind::K => &PST_K,
    }
}

pub fn evaluate(b: &Board) -> f64 {
    let (mut s, mut phase) = (0.0f64, 0);
    let mut kings: Vec<(usize, Color)> = vec![];
    for i in 0..64 {
        let Some(p) = b[i] else { continue };
        if p.kind == Kind::K {
            kings.push((i, p.color));
            continue;
        }
        s += if p.color == Color::W {
            (val(p.kind) + pst(p.kind)[i]) as f64
        } else {
            -((val(p.kind) + pst(p.kind)[i ^ 56]) as f64)
        };
        phase += phase_of(p.kind);
    }
    let mg = (phase as f64 / 24.0).min(1.0);
    for (i, c) in kings {
        let ti = if c == Color::W { i } else { i ^ 56 };
        let v = PST_K[ti] as f64 * mg + KING_EG[ti] as f64 * (1.0 - mg);
        s += if c == Color::W { v } else { -v };
    }
    s
}

pub struct Search {
    pub nodes: u64,
    deadline: Instant,
    stop: bool,
    bias: Option<(Color, f64)>,
    cancel: Option<Box<dyn Fn() -> bool>>,
}

fn sort_by_s(moves: &mut [Move], s: &[i64]) {
    let mut idx: Vec<usize> = (0..moves.len()).collect();
    idx.sort_by_key(|&i| -s[i]);
    let sorted: Vec<Move> = idx.iter().map(|&i| moves[i]).collect();
    moves.copy_from_slice(&sorted);
}

impl Search {
    pub fn new() -> Search {
        Search { nodes: 0, deadline: Instant::now(), stop: false, bias: None, cancel: None }
    }

    fn score_move(&self, b: &Board, m: &Move) -> i64 {
        let mover = b[m.frm as usize].expect("mover");
        if m.kind == MoveKind::Enemy || m.kind == MoveKind::Ep {
            let sq = if m.kind == MoveKind::Ep { m.ep.unwrap() } else { m.to } as usize;
            let v = b[sq].map(|p| val(p.kind)).unwrap_or(100);
            return 100000 + v as i64 * 10 - val(mover.kind) as i64;
        }
        if let Some(k) = m.promo {
            return 90000 + val(k) as i64;
        }
        if m.kind == MoveKind::SelfCap {
            let base = if self.bias.is_some_and(|(c, _)| c == mover.color) { 80000 } else { -50000 };
            return base - val(b[m.to as usize].expect("victim").kind) as i64;
        }
        let idx = if mover.color == Color::W { m.to as usize } else { m.to as usize ^ 56 };
        pst(mover.kind)[idx] as i64
    }

    fn order(&self, b: &Board, moves: &mut [Move], pv: Option<&Move>) {
        let s: Vec<i64> = moves
            .iter()
            .map(|m| if pv.is_some_and(|p| m.same(p)) { 1_000_000_000 } else { self.score_move(b, m) })
            .collect();
        sort_by_s(moves, &s);
    }

    fn quiesce(&mut self, b: &Board, color: Color, ep: Option<u8>, mut alpha: f64, beta: f64, self_done: bool) -> f64 {
        self.nodes += 1;
        let mut stand = if color == Color::W { evaluate(b) } else { -evaluate(b) };
        if let (Some((bc, bonus)), true) = (self.bias, self_done) {
            stand += if color == bc { bonus } else { -bonus };
        }
        if stand >= beta {
            return beta;
        }
        if stand > alpha {
            alpha = stand;
        }
        let mut caps: Vec<Move> = legal_moves(b, color, ep)
            .into_iter()
            .filter(|m| m.kind == MoveKind::Enemy || m.kind == MoveKind::Ep || m.promo.is_some())
            .collect();
        self.order(b, &mut caps, None);
        for m in caps {
            let sd = self_done || self.bias.is_some_and(|(c, _)| color == c) && m.kind == MoveKind::SelfCap;
            let v = -self.quiesce(&apply_move(b, &m), color.opp(), m.dbl, -beta, -alpha, sd);
            if v >= beta {
                return beta;
            }
            if v > alpha {
                alpha = v;
            }
        }
        alpha
    }

    #[allow(clippy::too_many_arguments)]
    fn negamax(&mut self, b: &Board, color: Color, ep: Option<u8>, mut depth: i32, mut alpha: f64, beta: f64, ply: i32,
               self_done: bool) -> f64 {
        let n = self.nodes;
        self.nodes += 1;
        if n & 2047 == 0 && (Instant::now() > self.deadline || self.cancel.as_ref().is_some_and(|c| c())) {
            self.stop = true;
        }
        if self.stop {
            return alpha;
        }
        let checked = in_check(b, color);
        if checked {
            depth += 1;
        }
        let mut moves = legal_moves(b, color, ep);
        if moves.is_empty() {
            return if checked { -(MATE - ply as f64) } else { 0.0 };
        }
        if depth <= 0 {
            return self.quiesce(b, color, ep, alpha, beta, self_done);
        }
        self.order(b, &mut moves, None);
        let mut best = f64::NEG_INFINITY;
        for m in moves {
            let sd = self_done || self.bias.is_some_and(|(c, _)| color == c) && m.kind == MoveKind::SelfCap;
            let v = -self.negamax(&apply_move(b, &m), color.opp(), m.dbl, depth - 1, -beta, -alpha, ply + 1, sd);
            if v > best {
                best = v;
            }
            if best > alpha {
                alpha = best;
            }
            if alpha >= beta {
                break;
            }
        }
        best
    }
}

pub fn look_ahead(b: &Board, color: Color, ep: Option<u8>, plies: i32) -> Vec<(Move, f64)> {
    let mut se = Search::new();
    se.deadline = Instant::now() + Duration::from_secs(3600);
    legal_moves(b, color, ep)
        .into_iter()
        .map(|m| {
            let v = -se.negamax(&apply_move(b, &m), color.opp(), m.dbl, plies.max(1) - 1, f64::NEG_INFINITY, f64::INFINITY, 1, false);
            (m, v)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SacGain {
    Check,
    Tempo,
    Lines,
}

pub const SAC_LINES: usize = 2;

pub fn self_capture_gain(b: &Board, color: Color, ep: Option<u8>, m: &Move) -> Option<SacGain> {
    if m.kind != MoveKind::SelfCap {
        return None;
    }
    let after = apply_move(b, m);
    if in_check(&after, color.opp()) {
        return Some(SacGain::Check);
    }
    let targets = |bd: &Board| -> Vec<usize> {
        (0..64)
            .filter(|&i| matches!(bd[i], Some(p) if p.color == color.opp() && p.kind != Kind::P && p.kind != Kind::K))
            .filter(|&i| attacked(bd, i, color))
            .collect()
    };
    let before_t = targets(b);
    if targets(&after).iter().any(|i| !before_t.contains(i)) {
        return Some(SacGain::Tempo);
    }
    let own = |bd: &Board, e: Option<u8>| pseudo_moves(bd, color, e).iter().filter(|x| x.kind != MoveKind::SelfCap).count();
    if own(&after, None) >= own(b, ep) + SAC_LINES {
        return Some(SacGain::Lines);
    }
    None
}

#[derive(Clone, Copy, Debug)]
pub struct Chosen {
    pub m: Move,
    pub v: Option<f64>,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Stats {
    pub nodes: u64,
    pub depth: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn best_move(b: &Board, color: Color, ep: Option<u8>, t: f64, d: i32, banned: &[String],
                 cancel: Option<Box<dyn Fn() -> bool>>, stats: Option<&mut Stats>, drive: bool) -> Option<Chosen> {
    let mut root = legal_moves(b, color, ep);
    if root.is_empty() {
        return None;
    }
    if root.len() == 1 {
        return Some(Chosen { m: root[0], v: None });
    }
    let mut se = Search::new();
    se.cancel = cancel;
    let (mut mat, mut phase) = (0i32, 0i32);
    for p in b.iter().flatten() {
        if p.kind == Kind::K {
            continue;
        }
        mat += if p.color == color { val(p.kind) } else { -val(p.kind) };
        phase += phase_of(p.kind);
    }
    if drive && mat as f64 > SELFCAP_LEAD && phase >= SELFCAP_MIN_PHASE {
        se.bias = Some((color, SELFCAP_CAP.min(SELFCAP_BASE + mat as f64 * SELFCAP_SLOPE)));
    }
    se.deadline = Instant::now() + Duration::from_secs_f64(t.max(0.0));
    let mut scored: Option<Vec<(Move, f64)>> = None;
    let mut pv: Option<Move> = None;
    let mut depth_done = 0;
    for depth in 1..=d {
        se.order(b, &mut root, pv.as_ref());
        let mut res: Vec<(Move, f64)> = vec![];
        for m in root.iter() {
            let sd = se.bias.is_some() && m.kind == MoveKind::SelfCap;
            let v = -se.negamax(&apply_move(b, m), color.opp(), m.dbl, depth - 1, f64::NEG_INFINITY, f64::INFINITY, 1, sd);
            if se.stop {
                break;
            }
            res.push((*m, v));
        }
        if se.stop {
            break;
        }
        let mut bv = f64::NEG_INFINITY;
        for (m, v) in &res {
            if *v > bv {
                bv = *v;
                pv = Some(*m);
            }
        }
        scored = Some(res);
        depth_done = depth;
        if bv >= MATE - 1000.0 {
            break;
        }
        if Instant::now() > se.deadline {
            break;
        }
    }
    if let Some(s) = stats {
        *s = Stats { nodes: se.nodes, depth: depth_done };
    }
    let Some(scored) = scored.filter(|s| !s.is_empty()) else {
        return Some(Chosen { m: pv.unwrap_or(root[0]), v: None });
    };
    let (mut best, mut best_m) = (f64::NEG_INFINITY, root[0]);
    for (m, v) in &scored {
        if *v > best {
            best = *v;
            best_m = *m;
        }
    }
    if best >= MATE - 1000.0 {
        for (m, v) in &scored {
            if m.kind == MoveKind::SelfCap && *v >= MATE - 1000.0 {
                return Some(Chosen { m: *m, v: Some(*v) });
            }
        }
        return Some(Chosen { m: best_m, v: Some(best) });
    }
    if !banned.is_empty() && best > 50.0 {
        let repeats = |m: &Move| banned.contains(&pos_key(&apply_move(b, m), color.opp(), m.dbl));
        if repeats(&best_m) {
            let (mut alt, mut alt_v) = (None, f64::NEG_INFINITY);
            for (m, v) in &scored {
                if *v > alt_v && !repeats(m) {
                    alt = Some(*m);
                    alt_v = *v;
                }
            }
            if let Some(a) = alt {
                return Some(Chosen { m: a, v: Some(alt_v) });
            }
        }
    }
    Some(Chosen { m: best_m, v: Some(best) })
}

impl Game {
    pub fn banned_keys(&self) -> Vec<String> {
        let mut seen: Vec<(String, u32)> = vec![];
        for k in &self.keys {
            match seen.iter_mut().find(|(s, _)| s == k) {
                Some(e) => e.1 += 1,
                None => seen.push((k.clone(), 1)),
            }
        }
        seen.into_iter().filter(|(_, n)| *n >= 2).map(|(k, _)| k).collect()
    }

    pub fn think(&self, cancel: Option<Box<dyn Fn() -> bool>>, t: f64, d: i32) -> Option<Chosen> {
        best_move(&self.board, self.turn, self.ep, t, d, &self.banned_keys(), cancel, None, false)
    }

    pub fn resign_value(&self, t: f64, d: i32) -> Option<f64> {
        if !self.resign_asked() {
            return None;
        }
        best_move(&self.board, self.turn, self.ep, t, d, &[], None, None, false).and_then(|c| c.v)
    }
}
