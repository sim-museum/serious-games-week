// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::analysis::Analysis;
use go::extra::*;
use go::game::{fnv1a, Game};
use go::query::*;
use go::sgf::{parse_sgf_bytes, Move};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

const VARIANTS: [&str; 5] = ["none", "full", "nopolicy", "incomplete", "emptymoves"];

struct Lcg(i64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = (self.0.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7FFF_FFFF;
        self.0 as f64 / 2147483648.0
    }
}

fn synth(game: &mut Game, node: usize, variant: &str, seed: i64, sx: i32, sy: i32, occupied: &[(i32, i32)]) {
    game.tree.clear_analysis(node);
    game.tree.nodes[node].analysis_visits_requested = (seed * 37) % 300;
    if variant == "none" {
        return;
    }
    let mut r = Lcg(seed & 0x7FFF_FFFF);
    let mut policy = vec![];
    for k in 0..sx * sy {
        let (ry, x) = (k / sx, k % sx);
        let y = sy - 1 - ry;
        policy.push(if occupied.contains(&(x, y)) { json!(-1.0) } else { json!((r.next() * 20.0) as i64 as f64 / 1000.0) });
    }
    policy.push(json!((r.next() * 20.0) as i64 as f64 / 1000.0));
    let mut moves = Map::new();
    if variant != "emptymoves" {
        for _ in 0..6 {
            let x = (r.next() * sx as f64) as i32;
            let y = (r.next() * sy as f64) as i32;
            let g = Move { coords: Some((x, y)), player: None }.gtp();
            let v = (r.next() * 60.0) as i64;
            if !moves.contains_key(&g) {
                moves.insert(g.clone(), json!({"move": g, "visits": v}));
            }
        }
    }
    let mut root = Map::new();
    root.insert("visits".into(), json!(100));
    root.insert("scoreLead".into(), json!(0.5));
    root.insert("winrate".into(), json!(0.5));
    game.tree.nodes[node].analysis = Analysis {
        moves,
        root: Some(root),
        ownership: None,
        policy: if variant == "nopolicy" { None } else { Some(policy) },
        completed: variant != "incomplete",
    };
}

fn wire_all(game: &Game, queries: &[QueryOptions], cfg: &EngineConfig, unordered: bool) -> Vec<String> {
    let cn = game.current;
    let mut out = vec![];
    for o in queries {
        let mut o = o.clone();
        if o.find_alternatives {
            o.known_moves = game.tree.node(cn).analysis.moves.keys().cloned().collect();
        }
        if let Some(mut q) = build_query(&game.tree, cn, cfg, &o).unwrap() {
            if unordered {
                let stones = q["initialStones"].as_array_mut().unwrap();
                stones.sort_by_key(|s| (s[0].as_str().unwrap().to_string(), s[1].as_str().unwrap().to_string()));
            }
            out.push(wire_text(&q, &format!("QUERY:{}", out.len() + 1)));
        }
    }
    out
}

#[test]
fn extra_queries_match_python() {
    let rows = common::golden("extra.jsonl");
    let mut by_file: HashMap<String, Vec<&Value>> = HashMap::new();
    for r in &rows {
        by_file.entry(r["f"].as_str().unwrap().to_string()).or_default().push(r);
    }
    let cfg = EngineConfig::default();
    let (mut cases, mut queries, mut errs, mut mism) = (0, 0usize, 0, 0);
    let mut shown = 0;
    let mut files: Vec<_> = by_file.keys().cloned().collect();
    files.sort();
    for f in files {
        let Ok(mut g) = parse_sgf_bytes(&common::corpus_bytes(&f)).map_err(go::game::GameError::from).and_then(Game::new) else {
            mism += by_file[&f].len();
            continue;
        };
        let (sx, sy) = g.tree.board_size().unwrap();
        let nodes = g.tree.nodes_in_tree();
        for r in &by_file[&f] {
            let ni = r["n"].as_u64().unwrap() as usize;
            assert!(ni < nodes.len(), "{f}: node {ni} of {}", nodes.len());
            let node = nodes[ni];
            g.set_current_node(node).unwrap_or_else(|e| panic!("{f} node {ni}: {e:?}"));
            let occupied: Vec<(i32, i32)> = g.stones().iter().filter_map(|m| m.coords).collect();
            let v = r["v"].as_str().unwrap();
            let vi = VARIANTS.iter().position(|x| *x == v).unwrap() as i64;
            let m = r["m"].as_str().unwrap();
            let unordered = r["u"].as_bool().unwrap();
            synth(&mut g, node, v, ni as i64 * 7919 + vi, sx, sy, &occupied);
            cases += 1;
            let got: Result<(Vec<String>, Option<String>), String> = if m == "extra" {
                let (o, s) = plan_more(&g, cfg.max_visits, None);
                Ok((wire_all(&g, &[o], &cfg, unordered), Some(s)))
            } else {
                plan_extra(&g, ExtraMode::from_name(m).unwrap(), cfg.fast_visits.unwrap(), &Fixes::NONE)
                    .map(|p| (wire_all(&g, &p.queries, &cfg, unordered), p.status))
                    .map_err(|e| e.python_name().to_string())
            };
            let ok = match (&got, r.get("e")) {
                (Err(e), Some(w)) => w.as_str() == Some(e),
                (Ok((texts, status)), None) => {
                    queries += texts.len();
                    r["q"] != Value::Null
                        && texts.len() as u64 == r["q"].as_u64().unwrap_or(u64::MAX)
                        && fnv1a(&texts.join("\n")) == r["h"].as_str().unwrap()
                        && status.as_deref() == r["s"].as_str()
                }
                _ => false,
            };
            if r.get("e").is_some() {
                errs += 1;
            }
            if !ok {
                mism += 1;
                if shown < 10 {
                    shown += 1;
                    eprintln!("MISMATCH {f} node {ni} {v} {m}: rust {:?} python {}", got.as_ref().map(|(t, s)| (t.len(), s.clone())), r);
                }
            }
        }
    }
    eprintln!("extra: {cases} cases, {queries} queries compared, {errs} expected Python errors, {mism} mismatches");
    assert!(cases > 10_000, "the golden is missing");
    assert_eq!(mism, 0);
}

#[test]
fn fixed_sweep_without_policy_and_empty_equalize() {
    let mut g = Game::new(parse_sgf_bytes(b"(;SZ[9];B[aa];W[bb];B[cc])").unwrap()).unwrap();
    let node = *g.tree.nodes_in_tree().last().unwrap();
    g.set_current_node(node).unwrap();
    let (sx, sy) = g.tree.board_size().unwrap();
    let occupied: Vec<(i32, i32)> = g.stones().iter().filter_map(|m| m.coords).collect();
    synth(&mut g, node, "nopolicy", 11, sx, sy, &occupied);
    assert_eq!(plan_extra(&g, ExtraMode::Sweep, 25, &Fixes::NONE).unwrap_err(), PlanError::TypeError);
    let p = plan_extra(&g, ExtraMode::Sweep, 25, &Fixes::ALL).unwrap();
    let pts: Vec<(i32, i32)> = p.queries.iter().map(|q| q.next_move.unwrap().coords.unwrap()).collect();
    assert!(!pts.is_empty() && pts.iter().all(|c| !occupied.contains(c)), "empty points only");
    assert!(pts.windows(2).all(|w| w[0] < w[1]), "board order, no policy to rank by");
    synth(&mut g, node, "emptymoves", 12, sx, sy, &occupied);
    assert_eq!(plan_extra(&g, ExtraMode::Equalize, 25, &Fixes::NONE).unwrap_err(), PlanError::ValueError);
    let p = plan_extra(&g, ExtraMode::Equalize, 25, &Fixes::ALL).unwrap();
    assert!(p.queries.is_empty() && !p.wait);
}

#[test]
fn region_normalisation_matches_set_region_of_interest() {
    assert_eq!(normalize_region([5, 2, 7, 3], (19, 19)), Some([2, 5, 3, 7]));
    assert_eq!(normalize_region([4, 4, 4, 4], (19, 19)), None, "one point clears");
    assert_eq!(normalize_region([0, 18, 0, 18], (19, 19)), None, "the whole board clears");
    assert_eq!(normalize_region([0, 18, 3, 4], (19, 19)), Some([0, 18, 3, 4]));
}

#[test]
fn fixed_off_board_moves_are_found() {
    let find = |t: &str| off_board_move(&parse_sgf_bytes(t.as_bytes()).unwrap());
    assert_eq!(find("(;SZ[9];B[aa];W[ai])"), None);
    assert!(find("(;SZ[9];B[aj])").unwrap().contains("outside of board coordinates"), "row -1 (Python wraps it to the top row)");
    assert!(find("(;SZ[9];B[ja])").is_some(), "column 9 (Python: IndexError)");
    assert!(find("(;SZ[9];B[aa];W[ab](;B[jj]))").is_some(), "in a variation");
    assert!(find("(;SZ[9]AW[aj])").is_some(), "a setup stone");
    assert_eq!(find("(;SZ[13:7];B[aa];W[mg])"), None, "a non-square board");
    assert!(find("(;SZ[13:7];B[ah])").is_some(), "past the short side");
}
