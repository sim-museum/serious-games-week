// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::rules::*;
use crate::uci_engine::EngineEnv;
use indexmap::IndexMap;
use iq_engine::UciProc;
use std::collections::HashSet;

pub const DECIDED: i32 = 500;
pub const THRESHOLD: i32 = 300;
pub const CUES: [&str; 3] = ["capture", "pin", "check"];

pub fn value(k: Kind) -> i32 {
    match k {
        Kind::P => 1,
        Kind::N | Kind::B => 3,
        Kind::R => 5,
        Kind::Q => 9,
        Kind::K => 100,
    }
}

fn see(b: &Board, turn: Color, ep: Option<u8>, sq: usize) -> i32 {
    let Some(target) = b[sq] else { return 0 };
    if target.color == turn {
        return 0;
    }
    let caps: Vec<Move> = legal_moves(b, turn, ep).into_iter().filter(|m| m.to as usize == sq).collect();
    if caps.is_empty() {
        return 0;
    }
    let key = |m: &Move| (value(b[m.frm as usize].unwrap().kind), !matches!(m.promo, None | Some(Kind::Q)));
    let mut best = caps[0];
    for m in &caps[1..] {
        if key(m) < key(&best) {
            best = *m;
        }
    }
    (value(target.kind) - see(&apply_move(b, &best), turn.opp(), ep_after(&best), sq)).max(0)
}

pub fn move_outcome(b: &Board, turn: Color, ep: Option<u8>, m: &Move) -> i32 {
    let mut gained = match b[m.to as usize] {
        Some(v) if v.color != turn && m.kind != MoveKind::SelfCap => value(v.kind),
        _ => 0,
    };
    if m.kind == MoveKind::Ep {
        gained = 1;
    }
    let after = apply_move(b, m);
    gained - see(&after, turn.opp(), ep_after(m), m.to as usize)
}

pub fn zones(b: &Board, turn: Color, ep: Option<u8>, moves: &[Move]) -> IndexMap<usize, &'static str> {
    let mut best: IndexMap<usize, i32> = IndexMap::new();
    for m in moves {
        let v = move_outcome(b, turn, ep, m);
        let e = best.entry(m.to as usize).or_insert(v);
        *e = (*e).max(v);
    }
    best.into_iter().map(|(sq, v)| (sq, if v < 0 { "danger" } else { "safe" })).collect()
}

pub fn naive_zones(b: &Board, turn: Color, moves: &[Move]) -> IndexMap<usize, &'static str> {
    let mut out = IndexMap::new();
    for m in moves {
        out.insert(m.to as usize, if attacked(b, m.to as usize, turn.opp()) { "danger" } else { "safe" });
    }
    out
}

pub fn alert(expected: &str, played: &str, before: i32, after: i32, threshold: i32, forced: bool) -> i32 {
    if forced || played == expected || before.abs() >= DECIDED {
        return 0;
    }
    let loss = before - after;
    if loss > threshold { loss } else { 0 }
}

pub struct Prober {
    pub nodes: u32,
    p: UciProc,
}

impl Prober {
    pub fn new(binary: &str, variants: &str, nodes: u32, env: &[(String, String)]) -> Result<Prober, String> {
        let mut p = UciProc::spawn(binary, &[], env).map_err(|e| e.to_string())?;
        for c in ["uci".to_string(), format!("setoption name VariantPath value {variants}"), "setoption name UCI_Variant value kramnik".to_string(), "isready".to_string()] {
            p.send(&c).map_err(|e| e.to_string())?;
        }
        p.wait("readyok").map_err(|_| "analysis engine ended".to_string())?;
        Ok(Prober { nodes, p })
    }

    pub fn open(env: &EngineEnv) -> Option<Prober> {
        if !env.available() {
            return None;
        }
        Prober::new(&env.binary, &env.variants, 40000, &env.extra_env).ok()
    }

    pub fn probe(&mut self, moves: &[String]) -> Result<(String, i32), String> {
        let pos = if moves.is_empty() { "position startpos".to_string() } else { format!("position startpos moves {}", moves.join(" ")) };
        self.p.send(&pos).map_err(|e| e.to_string())?;
        self.p.send(&format!("go nodes {}", self.nodes)).map_err(|e| e.to_string())?;
        let mut score = 0;
        while let Some(line) = self.p.read_line() {
            if line.starts_with("info") && line.contains(" score ") {
                let t: Vec<&str> = line.split_whitespace().collect();
                let k = t.iter().position(|x| *x == "score").unwrap();
                let n: i32 = t.get(k + 2).and_then(|x| x.parse().ok()).unwrap_or(0);
                score = if t.get(k + 1) == Some(&"cp") { n } else if n > 0 { 10000 } else { -10000 };
            } else if line.starts_with("bestmove") {
                return Ok((line.split_whitespace().nth(1).unwrap_or("").to_string(), score));
            }
        }
        Err("analysis engine ended".into())
    }

    pub fn close(&mut self) {
        self.p.quit(3);
    }
}

fn line_pairs(b: &Board, sq: usize, color: Color) -> HashSet<(usize, usize)> {
    let g = geo();
    let mut out = HashSet::new();
    let Some(piece) = b[sq] else { return out };
    let rays: Vec<&Vec<u8>> = match piece.kind {
        Kind::B => g.diag[sq].iter().collect(),
        Kind::R => g.orth[sq].iter().collect(),
        Kind::Q => g.queen[sq].iter().collect(),
        _ => return out,
    };
    for ray in rays {
        let mut front: Option<usize> = None;
        for &f in ray {
            let Some(q) = b[f as usize] else { continue };
            if q.color == color {
                break;
            }
            let Some(fr) = front else {
                front = Some(f as usize);
                continue;
            };
            let fk = b[fr].unwrap().kind;
            if value(fk) != value(q.kind) && (fk != Kind::P || matches!(q.kind, Kind::K | Kind::Q)) {
                out.insert((fr, f as usize));
            }
            break;
        }
    }
    out
}

pub fn cues(b: &Board, turn: Color, ep: Option<u8>, kinds: &[&str]) -> Vec<(usize, usize, &'static str, &'static str)> {
    let them = turn.opp();
    let mut out = vec![];
    let mut seen: HashSet<(usize, usize, &'static str)> = HashSet::new();
    let mut add = |frm: usize, to: usize, kind: &'static str, weight: &'static str| {
        if seen.insert((frm, to, kind)) {
            out.push((frm, to, kind, weight));
        }
    };
    let moves = legal_moves(b, turn, ep);
    let has = |k: &str| kinds.contains(&k);
    if has("capture") {
        for m in &moves {
            if matches!(m.kind, MoveKind::Enemy | MoveKind::Ep) {
                let v = move_outcome(b, turn, ep, m);
                if v >= 0 {
                    add(m.frm as usize, m.to as usize, "capture", if v > 0 { "fat" } else { "thin" });
                }
            }
        }
        for m in pseudo_moves(b, turn, ep) {
            if m.kind == MoveKind::SelfCap && attacked(b, m.to as usize, them) {
                add(m.frm as usize, m.to as usize, "defend", "thin");
            }
        }
    }
    if has("pin") || has("check") {
        for m in &moves {
            let after = apply_move(b, m);
            if has("check") && in_check(&after, them) {
                let mate = legal_moves(&after, them, ep_after(m)).is_empty();
                add(m.frm as usize, m.to as usize, "check", if mate { "fat" } else { "thin" });
            }
            if has("pin") && m.kind != MoveKind::SelfCap {
                let new_pairs = line_pairs(&after, m.to as usize, turn);
                let old = line_pairs(b, m.frm as usize, turn);
                if new_pairs.difference(&old).next().is_some() && move_outcome(b, turn, ep, m) >= 0 {
                    add(m.frm as usize, m.to as usize, "pin", "thin");
                }
            }
        }
    }
    out
}

pub fn pawn_hints(b: &Board) -> IndexMap<usize, &'static str> {
    let mut files = [HashSet::new(), HashSet::new()];
    for (i, p) in b.iter().enumerate() {
        if let Some(p) = p {
            if p.kind == Kind::P {
                files[(p.color == Color::B) as usize].insert((i & 7) as i32);
            }
        }
    }
    let mut out = IndexMap::new();
    for (i, p) in b.iter().enumerate() {
        let Some(p) = p else { continue };
        if p.kind != Kind::P {
            continue;
        }
        let (r, c) = ((i >> 3) as i32, (i & 7) as i32);
        let fl = &files[(p.color == Color::B) as usize];
        let isolated = !(fl.contains(&(c - 1)) || fl.contains(&(c + 1)));
        let ahead: Vec<i32> = if p.color == Color::W { (0..r).rev().collect() } else { (r + 1..8).collect() };
        let enemy = p.color.opp();
        let passed = !ahead.iter().any(|&rr| [c - 1, c, c + 1].iter().any(|&cc| (0..8).contains(&cc) && matches!(b[(rr * 8 + cc) as usize], Some(q) if q.color == enemy && q.kind == Kind::P)));
        if isolated || passed {
            out.insert(i, if isolated && passed { "both" } else if isolated { "isolated" } else { "passed" });
        }
    }
    out
}

pub fn coverage(b: &Board, turn: Color) -> IndexMap<usize, &'static str> {
    let mut out = IndexMap::new();
    for sq in 0..64 {
        let (mine, theirs) = (attacked(b, sq, turn), attacked(b, sq, turn.opp()));
        if mine || theirs {
            out.insert(sq, if mine && theirs { "contested" } else if mine { "own" } else { "opp" });
        }
    }
    out
}
