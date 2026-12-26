// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::game::{fnv1a, Game};
use go::query::*;
use go::sgf::{parse_sgf_bytes, Move};
use indexmap::IndexMap;
use serde_json::{json, Value};

const VARIANTS: [&str; 6] = ["default", "fast", "region", "refine", "opts", "alt"];

#[test]
fn queries_match_python() {
    let rows = common::golden("query.jsonl");
    let cfg = EngineConfig::default();
    let (mut files, mut compared, mut mism, mut nulls, mut errs, mut exact) = (0, 0, 0, 0, 0, 0);
    let mut shown = 0;
    let mut bad = |msg: String| {
        if shown < 15 {
            eprintln!("MISMATCH {msg}");
            shown += 1;
        }
    };
    for r in &rows {
        let f = r["f"].as_str().unwrap();
        files += 1;
        let game = parse_sgf_bytes(&common::corpus_bytes(f)).map_err(Into::into).and_then(Game::new);
        if !r["err"].is_null() {
            if game.is_ok() {
                mism += 1;
                bad(format!("{f}: python errored, rust built the game"));
            }
            continue;
        }
        let g = game.unwrap();
        let q = r["q"].as_object().unwrap();
        let mut counter = 0;
        for (i, node) in g.tree.nodes_in_tree().into_iter().enumerate() {
            for v in VARIANTS {
                let Some(list) = q.get(v) else { continue };
                let want = &list[i];
                let mut o = QueryOptions::default();
                match v {
                    "fast" => o.analyze_fast = true,
                    "region" => o.region_of_interest = Some([1, 4, 2, 6]),
                    "refine" => o.next_move = Some(Move::new(Some((2, 2)), g.tree.next_player(node))),
                    "opts" => {
                        o.visits = Some(77);
                        o.time_limit = false;
                        o.ownership = Some(false);
                        o.include_policy = false;
                        o.report_every = None;
                        o.priority = 5;
                        let mut ex = IndexMap::new();
                        ex.insert("maxTime".to_string(), json!(3));
                        ex.insert("extra".to_string(), json!([1, 2]));
                        o.extra_settings = ex;
                    }
                    "alt" => {
                        o.find_alternatives = true;
                        o.known_moves = vec!["D4".into(), "pass".into(), "Q16".into()];
                    }
                    _ => {}
                }
                compared += 1;
                let got = build_query(&g.tree, node, &cfg, &o);
                if want.get("e").is_some() {
                    errs += 1;
                    if got.is_ok() {
                        mism += 1;
                        bad(format!("{f} node {i} {v}: python error {want}, rust built a query"));
                    }
                    continue;
                }
                match (got, want) {
                    (Ok(None), Value::Null) => nulls += 1,
                    (Ok(Some(mut qv)), Value::String(w)) => {
                        counter += 1;
                        if r["unordered"].as_bool().unwrap() {
                            let stones = qv["initialStones"].as_array_mut().unwrap();
                            stones.sort_by_key(|s| (s[0].as_str().unwrap().to_string(), s[1].as_str().unwrap().to_string()));
                        }
                        let text = wire_text(&qv, &format!("QUERY:{counter}"));
                        let ok = if w.starts_with('{') {
                            exact += 1;
                            &text == w
                        } else {
                            &fnv1a(&text) == w
                        };
                        if !ok {
                            mism += 1;
                            bad(format!("{f} node {i} {v}:\n rust:   {}\n python: {}", &text[..text.len().min(700)], &w[..w.len().min(700)]));
                        }
                    }
                    (got, want) => {
                        mism += 1;
                        bad(format!("{f} node {i} {v}: rust {got:?} vs python {want}"));
                    }
                }
            }
        }
    }
    eprintln!("query: {files} games, {compared} queries compared ({exact} by exact text, {nulls} skipped for AE, {errs} expected errors), {mism} mismatches");
    assert_eq!(mism, 0);
}
