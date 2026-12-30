// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::Game;
use crate::insight::{analyse, AnalyseArgs, Insight, Played, Stones};
use crate::pyset::Pt;
use crate::sgf::{Colour, Move, NodeId};
use std::collections::HashSet;

pub const SHAPES_FOR: usize = 400;

#[derive(Debug, Clone, Default)]
pub struct AdviceCtx {
    pub human_b: bool,
    pub human_w: bool,
    pub learn_start: Option<NodeId>,
    pub problem_region: Option<[i32; 4]>,
}

fn col(c: Colour) -> char {
    if c == Colour::B { 'B' } else { 'W' }
}

pub fn advice_player(game: &Game, ctx: &AdviceCtx) -> char {
    let humans: Vec<char> = [('B', ctx.human_b), ('W', ctx.human_w)].iter().filter(|(_, h)| *h).map(|(c, _)| *c).collect();
    if humans.len() == 1 { humans[0] } else { col(game.tree.next_player(game.current)) }
}

pub fn open_problem(game: &Game, ctx: &AdviceCtx) -> Option<NodeId> {
    let start = ctx.learn_start?;
    ctx.problem_region?;
    if game.tree.nodes_from_root(game.current).contains(&start) { Some(start) } else { None }
}

pub fn game_history(game: &Game, node: NodeId, start: Option<NodeId>, use_engine: bool) -> Vec<Played> {
    let t = &game.tree;
    let mut nodes = t.nodes_from_root(node);
    if let Some(s) = start {
        if let Some(ix) = nodes.iter().position(|n| *n == s) {
            nodes = nodes[ix + 1..].to_vec();
        }
    }
    let mut out: Vec<Played> = vec![];
    for (i, &n) in nodes.iter().enumerate() {
        let Ok(Some(m)) = t.single_move(n) else { continue };
        let mut lost: Option<f64> = None;
        let mut best: Option<Pt> = None;
        if use_engine {
            lost = t.points_lost(n).ok().flatten();
            if let Some(par) = t.node(n).parent {
                if t.analysis_exists(par) {
                    if let Ok(cands) = t.candidate_moves(par) {
                        if let Some(c0) = cands.first() {
                            let g = c0.get("move").and_then(|v| v.as_str()).unwrap_or("");
                            best = Move::from_gtp(g, m.player.unwrap_or(Colour::B)).and_then(|bm| bm.coords);
                        }
                    }
                }
            }
        }
        let mut shape = None;
        if !m.is_pass() && (i + SHAPES_FOR >= nodes.len() || lost.is_some_and(|l| l >= 2.5)) {
            shape = t.shape_name(n);
        }
        let number = if start.is_none() { t.depth(n).unwrap_or(0) as i64 } else { out.len() as i64 + 1 };
        out.push(Played { number, player: m.player.map(col).unwrap_or('W'), coords: m.coords, shape, lost, best });
    }
    out
}

pub fn position_insight(game: &Game, ctx: &AdviceCtx, use_engine: bool) -> Insight {
    let t = &game.tree;
    let node = game.current;
    let (w, h) = t.board_size().unwrap();
    let mut stones: Stones = game.stones().iter().filter_map(|m| m.coords.map(|c| (c, col(m.player.unwrap())))).collect();
    let problem = open_problem(game, ctx);
    if let Some(pn) = problem {
        let [x1, x2, y1, y2] = ctx.problem_region.unwrap();
        let frame: HashSet<Pt> = if pn != crate::sgf::Tree::ROOT {
            let root_pl: HashSet<Pt> = t.placements(crate::sgf::Tree::ROOT).unwrap_or_default().iter().filter_map(|m| m.coords).collect();
            t.placements(pn).unwrap_or_default().iter().filter_map(|m| m.coords).filter(|c| !root_pl.contains(c)).collect()
        } else {
            HashSet::new()
        };
        stones.retain(|p, _| x1 <= p.0 && p.0 <= x2 && y1 <= p.1 && p.1 <= y2 && !frame.contains(p));
    }
    let mut grid: Option<Vec<Vec<f64>>> = None;
    let mut score = None;
    if use_engine {
        if let Some(own) = t.node(node).analysis.ownership.as_ref() {
            if !own.is_empty() && own.len() as i32 == w * h {
                let mut g = vec![vec![0.0; w as usize]; h as usize];
                for y in 0..h {
                    for x in 0..w {
                        g[y as usize][x as usize] = own[((h - 1 - y) * w + x) as usize].as_f64().unwrap_or(0.0);
                    }
                }
                grid = Some(g);
            }
        }
        score = if t.analysis_exists(node) { t.score(node) } else { None };
    }
    let mv = t.single_move(node).ok().flatten();
    let last = mv.filter(|m| !m.is_pass()).and_then(|m| m.coords);
    let captured: Vec<Pt> = game.last_capture.iter().filter_map(|m| m.coords).collect();
    let history = game_history(game, node, problem, use_engine);
    let shape = if last.is_some() { t.shape_name(node) } else { None };
    analyse(&AnalyseArgs {
        stones: &stones,
        size: (w, h),
        to_play: col(t.next_player(node)),
        ownership: grid.as_ref(),
        score,
        last,
        last_player: mv.and_then(|m| m.player).map(col),
        last_shape: shape.as_deref(),
        captured: &captured,
        move_number: t.depth(node).unwrap_or(0) as i64,
        perspective: Some(advice_player(game, ctx)),
        history: &history,
        problem: problem.is_some(),
    })
}
