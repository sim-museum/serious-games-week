// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub use iq_engine::katago::*;

use crate::analysis::AnalysisError;
use crate::query::{build_query, QueryOptions};
use crate::sgf::{Colour, Move, NodeId, Tree};

fn refine_to_move(r: (Option<(i32, i32)>, Option<bool>)) -> Move {
    Move { coords: r.0, player: r.1.map(|b| if b { Colour::B } else { Colour::W }) }
}

fn move_to_refine(m: Move) -> (Option<(i32, i32)>, Option<bool>) {
    (m.coords, m.player.map(|c| c == Colour::B))
}

pub trait EventExt {
    fn apply(&self, tree: &mut Tree) -> Result<bool, AnalysisError>;
}

impl EventExt for Event {
    fn apply(&self, tree: &mut Tree) -> Result<bool, AnalysisError> {
        if let Event::Analysis { pending, analysis, partial, .. } = self {
            if let Some(n) = pending.node {
                let mut a = analysis.clone();
                let rm = pending.refine_move.map(refine_to_move);
                tree.set_analysis(n, &mut a, rm.as_ref(), pending.find_alternatives, pending.region_of_interest, *partial)?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

pub trait KataGoEngineExt {
    fn request_analysis(&self, tree: &mut Tree, node: NodeId, opts: &QueryOptions) -> Result<bool, AnalysisError>;
}

impl KataGoEngineExt for KataGoEngine {
    fn request_analysis(&self, tree: &mut Tree, node: NodeId, opts: &QueryOptions) -> Result<bool, AnalysisError> {
        let mut opts = opts.clone();
        if opts.find_alternatives {
            opts.known_moves = tree.node(node).analysis.moves.keys().cloned().collect();
        }
        let mut cfg = self.config.clone();
        cfg.base_priority = self.base_priority();
        let Some(query) = build_query(tree, node, &cfg, &opts)? else { return Ok(false) };
        let visits = query.get("maxVisits").and_then(|v| v.as_i64()).unwrap_or(0);
        let pending = Pending {
            node: Some(node),
            refine_move: opts.next_move.map(move_to_refine),
            find_alternatives: opts.find_alternatives,
            region_of_interest: opts.region_of_interest.is_some() && !opts.problem_region,
        };
        self.send_query(query, Some(pending));
        let n = &mut tree.nodes[node];
        n.analysis_visits_requested = n.analysis_visits_requested.max(visits);
        Ok(true)
    }
}
