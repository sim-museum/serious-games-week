// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::Rules;
use crate::sgf::{Move, NodeId, SgfError, Tree};
use indexmap::IndexMap;
use serde_json::{json, Map, Value};

pub const PRIORITY_DEFAULT: i64 = 1000;
pub const REPORT_DT: i64 = 1;

pub use iq_engine::katago::{EngineConfig, PONDER_KEY};
pub use iq_engine::pyjson::{py_float_repr, py_json_dumps};

#[derive(Debug, Clone)]
pub struct QueryOptions {
    pub priority: i64,
    pub visits: Option<i64>,
    pub analyze_fast: bool,
    pub time_limit: bool,
    pub find_alternatives: bool,
    pub known_moves: Vec<String>,
    pub region_of_interest: Option<[i32; 4]>,
    pub problem_region: bool,
    pub ownership: Option<bool>,
    pub next_move: Option<Move>,
    pub extra_settings: IndexMap<String, Value>,
    pub include_policy: bool,
    pub report_every: Option<Value>,
    pub ponder: bool,
}

impl Default for QueryOptions {
    fn default() -> Self {
        QueryOptions {
            priority: PRIORITY_DEFAULT,
            visits: None,
            analyze_fast: false,
            time_limit: true,
            find_alternatives: false,
            known_moves: vec![],
            region_of_interest: None,
            problem_region: false,
            ownership: None,
            next_move: None,
            extra_settings: IndexMap::new(),
            include_policy: true,
            report_every: Some(json!(REPORT_DT)),
            ponder: false,
        }
    }
}

pub fn build_query(tree: &Tree, node: NodeId, cfg: &EngineConfig, opts: &QueryOptions) -> Result<Option<Value>, SgfError> {
    let nodes = tree.nodes_from_root(node);
    let mut moves: Vec<Move> = vec![];
    let mut initial_stones: Vec<Move> = vec![];
    let mut clear = false;
    for &n in &nodes {
        moves.extend(tree.moves(n)?);
    }
    for &n in &nodes {
        initial_stones.extend(tree.placements(n)?);
    }
    for &n in &nodes {
        clear |= !tree.clear_placements(n)?.is_empty();
    }
    if clear {
        return Ok(None);
    }
    if let Some(m) = opts.next_move {
        moves.push(m);
    }
    let ownership = opts.ownership.unwrap_or(cfg.enable_ownership && opts.next_move.is_none());
    let visits = match opts.visits {
        Some(v) => v,
        None => {
            if opts.analyze_fast && cfg.fast_visits.is_some_and(|f| f != 0) {
                cfg.fast_visits.unwrap()
            } else {
                cfg.max_visits
            }
        }
    };
    let (size_x, size_y) = tree.board_size()?;

    let avoid: Vec<Value> = if opts.find_alternatives {
        vec![json!({
            "moves": opts.known_moves,
            "player": tree.next_player(node).str(),
            "untilDepth": 1,
        })]
    } else if let Some([xmin, xmax, ymin, ymax]) = opts.region_of_interest {
        ["B", "W"]
            .iter()
            .map(|player| {
                let mut mv = vec![];
                for x in 0..size_x {
                    for y in 0..size_y {
                        if x < xmin || x > xmax || y < ymin || y > ymax {
                            mv.push(Move { coords: Some((x, y)), player: None }.gtp());
                        }
                    }
                }
                json!({"moves": mv, "player": player, "untilDepth": 1})
            })
            .collect()
    } else {
        vec![]
    };

    let mut settings: IndexMap<String, Value> = IndexMap::new();
    settings.insert("reportAnalysisWinratesAs".into(), json!("BLACK"));
    settings.insert("wideRootNoise".into(), json!(cfg.wide_root_noise));
    if opts.time_limit {
        settings.insert("maxTime".into(), json!(cfg.max_time));
    }
    for (k, v) in &opts.extra_settings {
        settings.insert(k.clone(), v.clone());
    }
    let settings: Map<String, Value> = settings.into_iter().collect();

    let pm = |m: &Move| json!([m.player.map(|p| p.str()).unwrap_or(""), m.gtp()]);
    let mut q = Map::new();
    q.insert("rules".into(), Rules::from_ruleset(&tree.ruleset()).to_json());
    q.insert("priority".into(), json!(cfg.base_priority + opts.priority));
    q.insert("analyzeTurns".into(), json!([moves.len()]));
    q.insert("maxVisits".into(), json!(visits));
    q.insert("komi".into(), json!(tree.komi()));
    q.insert("boardXSize".into(), json!(size_x));
    q.insert("boardYSize".into(), json!(size_y));
    q.insert("includeOwnership".into(), json!(ownership && opts.next_move.is_none()));
    q.insert("includeMovesOwnership".into(), json!(ownership && opts.next_move.is_none()));
    q.insert("includePolicy".into(), json!(opts.include_policy));
    q.insert("initialStones".into(), Value::Array(initial_stones.iter().map(pm).collect()));
    q.insert("initialPlayer".into(), json!(tree.initial_player(node).str()));
    q.insert("moves".into(), Value::Array(moves.iter().map(pm).collect()));
    q.insert("overrideSettings".into(), Value::Object(settings));
    q.insert(PONDER_KEY.into(), json!(opts.ponder));
    if let Some(r) = &opts.report_every {
        q.insert("reportDuringSearchEvery".into(), r.clone());
    }
    if !avoid.is_empty() {
        q.insert("avoidMoves".into(), Value::Array(avoid));
    }
    Ok(Some(Value::Object(q)))
}

pub fn wire_text(query: &Value, id: &str) -> String {
    let mut m = query.as_object().cloned().unwrap_or_default();
    m.insert("id".into(), json!(id));
    m.shift_remove(PONDER_KEY);
    py_json_dumps(&Value::Object(m))
}

