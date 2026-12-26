// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::Game;
use crate::i18n::{trf, Arg};
use crate::query::QueryOptions;
use crate::sgf::Move;
use std::collections::HashSet;

pub const PRIORITY_SWEEP: i64 = -10;
pub const PRIORITY_ALTERNATIVES: i64 = 100;
pub const PRIORITY_EQUALIZE: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraMode {
    Sweep,
    Equalize,
    Alternative,
    Local,
}

impl ExtraMode {
    pub fn from_name(s: &str) -> Option<ExtraMode> {
        Some(match s {
            "sweep" => ExtraMode::Sweep,
            "equalize" => ExtraMode::Equalize,
            "alternative" => ExtraMode::Alternative,
            "local" => ExtraMode::Local,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Fixes {
    pub sweep_without_policy: bool,
    pub equalize_without_moves: bool,
}

impl Fixes {
    pub const ALL: Fixes = Fixes { sweep_without_policy: true, equalize_without_moves: true };
    pub const NONE: Fixes = Fixes { sweep_without_policy: false, equalize_without_moves: false };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    TypeError,
    ValueError,
}

impl PlanError {
    pub fn python_name(&self) -> &'static str {
        match self {
            PlanError::TypeError => "TypeError",
            PlanError::ValueError => "ValueError",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ExtraPlan {
    pub queries: Vec<QueryOptions>,
    pub status: Option<String>,
    pub wait: bool,
}

fn refine(mv: Move, priority: i64, visits: i64) -> QueryOptions {
    QueryOptions { priority, visits: Some(visits), next_move: Some(mv), time_limit: false, ..Default::default() }
}

pub fn plan_extra(game: &Game, mode: ExtraMode, fast_visits: i64, fixes: &Fixes) -> Result<ExtraPlan, PlanError> {
    let t = &game.tree;
    let cn = game.current;
    let stones: HashSet<(i32, i32)> = game.stones().iter().filter_map(|m| m.coords).collect();
    let player = t.next_player(cn);
    let (sx, sy) = t.board_size().unwrap_or((19, 19));
    let an = &t.node(cn).analysis;
    let mut plan = ExtraPlan::default();
    let mut visits = 0;
    let analyze_moves: Vec<Move>;
    let priority;
    match mode {
        ExtraMode::Sweep => {
            let policy = an.policy.as_ref().filter(|p| !p.is_empty());
            let cands = |ok: &dyn Fn(i32, i32) -> bool| -> Vec<Move> {
                let mut v = vec![];
                for x in 0..sx {
                    for y in 0..sy {
                        if ok(x, y) {
                            v.push(Move::new(Some((x, y)), player));
                        }
                    }
                }
                v
            };
            if t.analysis_exists(cn) {
                match policy {
                    Some(p) => {
                        let at = |x: i32, y: i32| -> Option<f64> {
                            let i = ((sy - 1 - y) * sx + x) as usize;
                            p.get(i).and_then(|v| v.as_f64())
                        };
                        let mut v = cands(&|x, y| at(x, y).is_some_and(|q| q >= 0.0));
                        v.sort_by(|a, b| {
                            let (ca, cb) = (a.coords.unwrap(), b.coords.unwrap());
                            let (pa, pb) = (at(ca.0, ca.1).unwrap(), at(cb.0, cb.1).unwrap());
                            (-pa).partial_cmp(&(-pb)).unwrap_or(std::cmp::Ordering::Equal)
                        });
                        analyze_moves = v;
                    }
                    None if fixes.sweep_without_policy => analyze_moves = cands(&|x, y| !stones.contains(&(x, y))),
                    None => return Err(PlanError::TypeError),
                }
            } else {
                analyze_moves = cands(&|x, y| !stones.contains(&(x, y)));
            }
            visits = fast_visits;
            plan.status = Some(trf("sweep analysis", &[("visits", Arg::I(visits))]));
            priority = PRIORITY_SWEEP;
        }
        ExtraMode::Equalize | ExtraMode::Alternative | ExtraMode::Local => {
            if !t.analysis_complete(cn) && mode != ExtraMode::Local {
                plan.status = Some(crate::i18n::tr("wait-before-extra-analysis"));
                plan.wait = true;
                return Ok(plan);
            }
            if mode == ExtraMode::Alternative {
                plan.status = Some(crate::i18n::tr("alternative analysis"));
                plan.queries.push(QueryOptions { priority: PRIORITY_ALTERNATIVES, time_limit: false, find_alternatives: true, ..Default::default() });
                visits = fast_visits;
            } else {
                match an.moves.values().map(|d| d.get("visits").and_then(|v| v.as_i64()).unwrap_or(0)).max() {
                    Some(m) => visits = m,
                    None if fixes.equalize_without_moves => return Ok(plan),
                    None => return Err(PlanError::ValueError),
                }
                plan.status = Some(trf("equalizing analysis", &[("visits", Arg::I(visits))]));
            }
            priority = PRIORITY_EQUALIZE;
            analyze_moves = an.moves.keys().filter_map(|g| Move::from_gtp(g, player)).collect();
        }
    }
    for mv in analyze_moves {
        let have = an.moves.get(&mv.gtp()).and_then(|d| d.get("visits")).and_then(|v| v.as_i64()).unwrap_or(0);
        if have < visits {
            plan.queries.push(refine(mv, priority, visits));
        }
    }
    Ok(plan)
}

pub fn normalize_region(r: [i32; 4], board: (i32, i32)) -> Option<[i32; 4]> {
    let [x1, x2, y1, y2] = r;
    let (xmin, xmax, ymin, ymax) = (x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2));
    if !(xmin == xmax && ymin == ymax) && !(xmax - xmin + 1 >= board.0 && ymax - ymin + 1 >= board.1) {
        Some([xmin, xmax, ymin, ymax])
    } else {
        None
    }
}

pub fn plan_more(game: &Game, max_visits: i64, region: Option<[i32; 4]>) -> (QueryOptions, String) {
    let visits = game.tree.node(game.current).analysis_visits_requested + max_visits;
    let o = QueryOptions { visits: Some(visits), priority: 100, region_of_interest: region, time_limit: false, ..Default::default() };
    (o, trf("extra analysis", &[("visits", Arg::I(visits))]))
}

pub fn off_board_move(tree: &crate::sgf::Tree) -> Option<String> {
    let (sx, sy) = tree.board_size().ok()?;
    for n in tree.nodes_in_tree() {
        let both = tree.moves(n).ok()?.into_iter().chain(tree.placements(n).ok()?);
        for m in both {
            if let Some((x, y)) = m.coords {
                if !(0..sx).contains(&x) || !(0..sy).contains(&y) {
                    return Some(format!("Move at column {}, row {} outside of board coordinates", x + 1, y + 1));
                }
            }
        }
    }
    None
}
