// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::{AnalysisError, ADDITIONAL_MOVE_ORDER};
use crate::game::Game;
use crate::insight::py_sum;
use crate::sgf::Colour;
use crate::utils::evaluation_class;
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct SideStats {
    pub accuracy: f64,
    pub complexity: f64,
    pub mean_ptloss: f64,
    pub weighted_ptloss: f64,
    pub ai_top_move: f64,
    pub ai_top5_move: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GameReport {
    pub stats: [Option<SideStats>; 2],
    pub histogram: Vec<[i64; 2]>,
    pub player_ptloss: [Vec<f64>; 2],
}

impl GameReport {
    pub fn to_value(&self) -> Value {
        let side = |s: &Option<SideStats>| match s {
            None => json!({}),
            Some(s) => json!({
                "accuracy": s.accuracy, "complexity": s.complexity, "mean_ptloss": s.mean_ptloss,
                "weighted_ptloss": s.weighted_ptloss, "ai_top_move": s.ai_top_move, "ai_top5_move": s.ai_top5_move,
            }),
        };
        let stats = json!({"B": side(&self.stats[0]), "W": side(&self.stats[1])});
        let hist: Vec<Value> = self.histogram.iter().map(|h| json!({"B": h[0], "W": h[1]})).collect();
        let pl = |v: &Vec<f64>| Value::Array(v.iter().map(|&x| if x == 0.0 { json!(0) } else { json!(x) }).collect());
        json!([stats, hist, {"B": pl(&self.player_ptloss[0]), "W": pl(&self.player_ptloss[1])}])
    }
}

pub fn game_report(game: &Game, thresholds: &[f64], depth_filter: Option<[f64; 2]>) -> Result<GameReport, AnalysisError> {
    let tree = &game.tree;
    let mut nodes = tree.nodes_from_root(game.current);
    let mut cn = game.current;
    while let Some(&first) = tree.nodes[cn].children.first() {
        cn = first;
        nodes.push(cn);
    }
    let (x, y) = tree.board_size()?;
    let df = depth_filter.unwrap_or([0.0, 1e9]);
    let area = (x * y) as f64;
    let depth_lo = (df[0] * area).ceil() as i64;
    let depth_hi = (df[1] * area).ceil() as i64;
    let mut sel = vec![];
    for n in nodes {
        if tree.single_move(n)?.is_some() && !tree.is_root(n) {
            let d = tree.depth(n)? as i64;
            if depth_lo <= d && d < depth_hi {
                sel.push(n);
            }
        }
    }
    let nt = thresholds.len();
    let mut histogram = vec![[0i64; 2]; nt];
    let mut top_count = [0i64; 2];
    let mut approved_count = [0i64; 2];
    let mut player_ptloss: [Vec<f64>; 2] = [vec![], vec![]];
    let mut weights: [Vec<(f64, f64)>; 2] = [vec![], vec![]];
    let side = |c: Colour| if c == Colour::B { 0 } else { 1 };

    for n in sel {
        let Some(pl) = tree.points_lost(n)? else { continue };
        let points_lost = if pl > 0.0 { pl } else { 0.0 };
        let player = side(tree.player(n));
        let bucket = nt - 1 - evaluation_class(points_lost, thresholds);
        player_ptloss[player].push(points_lost);
        histogram[bucket][player] += 1;
        let parent = tree.nodes[n].parent.ok_or_else(|| AnalysisError::Malformed("no parent".into()))?;
        let cands = tree.candidate_moves(parent)?;
        let filtered: Vec<&crate::analysis::Dict> = cands
            .iter()
            .filter(|d| d.get("order").and_then(|o| o.as_f64()).is_some_and(|o| o < ADDITIONAL_MOVE_ORDER as f64) && d.contains_key("prior"))
            .collect();
        let num = |d: &crate::analysis::Dict, k: &str| -> Result<f64, AnalysisError> {
            d.get(k).and_then(|v| v.as_f64()).ok_or_else(|| AnalysisError::Malformed(format!("KeyError: '{k}'")))
        };
        let mut lost_prior = vec![];
        let mut priors = vec![];
        for d in &filtered {
            let pl = num(d, "pointsLost")?;
            lost_prior.push((if pl >= 0.0 { pl } else { 0.0 }) * num(d, "prior")?);
            priors.push(num(d, "prior")?);
        }
        let denom = py_sum(&priors);
        let denom = if denom != 0.0 { denom } else { 1e-6 };
        let weight = (py_sum(&lost_prior) / denom).min(1.0);
        let adj_weight = 0.05f64.max((weight.max(points_lost / 4.0)).min(1.0));
        weights[player].push((weight, adj_weight));
        if tree.analysis_complete(parent) {
            let mv = tree.single_move(n)?.map(|m| m.gtp()).unwrap_or_default();
            let first = cands.first().ok_or_else(|| AnalysisError::Malformed("list index out of range".into()))?;
            top_count[player] += (first.get("move").and_then(|m| m.as_str()) == Some(mv.as_str())) as i64;
            let mut approved = false;
            for d in &filtered {
                let order = num(d, "order")?;
                if order == 0.0 || (num(d, "pointsLost")? < 0.5 && order < 5.0) {
                    approved |= d.get("move").and_then(|m| m.as_str()) == Some(mv.as_str());
                }
            }
            approved_count[player] += approved as i64;
        }
    }

    let mut stats: [Option<SideStats>; 2] = [None, None];
    for bw in 0..2 {
        let pls = &player_ptloss[bw];
        let ws = &weights[bw];
        let weighted: Vec<f64> = pls.iter().zip(ws).map(|(s, (_, aw))| s * aw).collect();
        let aw_sum = py_sum(&ws.iter().map(|(_, aw)| *aw).collect::<Vec<_>>());
        let wt_loss = py_sum(&weighted) / if aw_sum != 0.0 { aw_sum } else { 1e-6 };
        if !pls.is_empty() {
            let len = pls.len() as f64;
            stats[bw] = Some(SideStats {
                accuracy: 100.0 * 0.75f64.powf(wt_loss),
                complexity: py_sum(&ws.iter().map(|(w, _)| *w).collect::<Vec<_>>()) / len,
                mean_ptloss: py_sum(pls) / len,
                weighted_ptloss: wt_loss,
                ai_top_move: top_count[bw] as f64 / len,
                ai_top5_move: approved_count[bw] as f64 / len,
            });
        }
    }
    Ok(GameReport { stats, histogram, player_ptloss })
}
