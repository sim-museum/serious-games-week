// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use base64::Engine;
use go::analysis::*;
use go::game::{fnv1a, Game};
use go::query::py_json_dumps;
use go::sgf::{parse_sgf_bytes, Move};
use serde_json::{json, Value};
use std::collections::HashMap;

const NODES: usize = 40;

pub fn rec_files() -> Vec<std::path::PathBuf> {
    let dir = common::tools_dir().join("responses");
    let mut v: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy().to_string();
            n.starts_with("rec_") && n.ends_with(".jsonl")
        })
        .collect();
    v.sort();
    v
}

fn jd(v: &Value) -> String {
    py_json_dumps(v)
}

fn opt_arr(v: &Option<Vec<Value>>) -> Value {
    v.clone().map(Value::Array).unwrap_or(Value::Null)
}

fn ana_text(g: &Game, n: usize) -> String {
    let a = &g.tree.node(n).analysis;
    jd(&json!([
        Value::Object(a.moves.clone()),
        a.root.clone().map(Value::Object).unwrap_or(Value::Null),
        opt_arr(&a.ownership),
        opt_arr(&a.policy),
        a.completed
    ]))
}

fn jnum(x: Option<f64>) -> String {
    jd(&x.map(Value::from).unwrap_or(Value::Null))
}

fn pr_json(pr: &[(f64, Move)]) -> Value {
    Value::Array(pr.iter().map(|(p, m)| json!([p, m.gtp()])).collect())
}

#[test]
fn analysis_matches_python() {
    let golden = common::golden("analysis.jsonl");
    let mut gmap: HashMap<(String, String, i64), &Value> = HashMap::new();
    for r in &golden {
        let n = r.get("n").and_then(|n| n.as_i64()).unwrap_or(-1);
        gmap.insert((r["t"].as_str().unwrap().into(), r["f"].as_str().unwrap().into(), n), r);
    }
    let (mut events, mut nodes_cmp, mut fields, mut mism) = (0, 0, 0, 0);
    let mut shown = 0;
    let mut bad = |msg: String| {
        if shown < 20 {
            eprintln!("MISMATCH {msg}");
            shown += 1;
        }
    };
    let mut kt_checked = 0;
    for rf in rec_files() {
        let evs: Vec<Value> = std::fs::read_to_string(&rf).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let mut names: Vec<String> = vec![];
        for e in &evs {
            let f = e["f"].as_str().unwrap().to_string();
            if !names.contains(&f) {
                names.push(f);
            }
        }
        for name in names {
            let mut g = Game::new(parse_sgf_bytes(&common::corpus_bytes(&name)).unwrap()).unwrap();
            let nodes: Vec<usize> = g.tree.nodes_in_tree().into_iter().take(NODES).collect();
            let mut hashes = vec![];
            for e in evs.iter().filter(|e| e["f"] == name.as_str()) {
                let n = nodes[e["node"].as_u64().unwrap() as usize];
                let refine = e["refine"].as_str().map(|s| Move::from_gtp(s, g.tree.next_player(n)).unwrap());
                let mut resp: Value = serde_json::from_str(e["resp"].as_str().unwrap()).unwrap();
                g.tree
                    .set_analysis(n, &mut resp, refine.as_ref(), e["alt"].as_bool().unwrap(), !e["roi"].is_null(), e["partial"].as_bool().unwrap())
                    .unwrap();
                hashes.push(Value::String(fnv1a(&ana_text(&g, n))));
                events += 1;
            }
            let want = gmap[&("ev".to_string(), name.clone(), -1)];
            fields += 1;
            if want["h"] != Value::Array(hashes.clone()) {
                let first = hashes.iter().zip(want["h"].as_array().unwrap()).position(|(a, b)| a != b);
                mism += 1;
                bad(format!("{name}: per-event analysis hashes differ, first at event {first:?}"));
            }
            for (i, &n) in nodes.iter().enumerate() {
                let w = gmap[&("node".to_string(), name.clone(), i as i64)];
                nodes_cmp += 1;
                let t = &g.tree;
                let mut chk = |what: &str, got: Value| {
                    fields += 1;
                    if w[what] != got {
                        mism += 1;
                        bad(format!("{name} node {i} {what}:\n rust:   {}\n python: {}", got.to_string().chars().take(500).collect::<String>(), w[what].to_string().chars().take(500).collect::<String>()));
                    }
                };
                chk("exists", json!(t.analysis_exists(n)));
                chk("complete", json!(t.analysis_complete(n)));
                chk("ana", json!(fnv1a(&ana_text(&g, n))));
                chk("visits", json!(t.root_visits(n)));
                chk("req", json!(t.node(n).analysis_visits_requested));
                let cands = t.candidate_moves(n).unwrap();
                let cv = Value::Array(cands.iter().cloned().map(Value::Object).collect());
                chk("cand", json!(fnv1a(&jd(&cv))));
                chk("cand_n", json!(cands.len()));
                chk("cand0", cands.first().map(|c| json!(jd(&Value::Object(c.clone())))).unwrap_or(Value::Null));
                let pr = t.policy_ranking(n).unwrap();
                chk("pol", pr.as_ref().map(|p| json!(fnv1a(&jd(&pr_json(p))))).unwrap_or(Value::Null));
                chk("pol3", pr.as_ref().map(|p| json!(jd(&pr_json(&p[..3])))).unwrap_or(Value::Null));
                chk("pl", json!(jnum(t.points_lost(n).unwrap())));
                chk("ppl", json!(jnum(t.parent_realized_points_lost(n).unwrap())));
                chk("score", json!(jnum(t.score(n))));
                chk("wr", json!(jnum(t.winrate(n))));
                chk("fscore", json!(t.format_score(n, None)));
                chk("fwr", json!(t.format_winrate(n, None)));
                let (rank, prob, ranking) = t.move_policy_stats(n).unwrap();
                chk("mps", json!(jd(&json!([rank, prob, ranking.len()]))));
                let o = |sgf, teach, details, interactive| CommentOpts { sgf, teach, details, interactive };
                chk("c_sgf", json!(t.comment(n, &o(true, false, false, false), None).unwrap()));
                chk("c_det", json!(t.comment(n, &o(false, false, true, false), None).unwrap()));
                chk("c_teach", json!(t.comment(n, &o(false, true, false, true), None).unwrap()));
                chk("c_def", json!(t.comment(n, &CommentOpts::default(), None).unwrap()));
                if t.analysis_exists(n) {
                    let kt = t.analysis_dumps(n, 0).unwrap();
                    chk("kt", json!(kt.iter().map(|x| fnv1a(x)).collect::<Vec<_>>()));
                    chk("kt_len", json!(kt.iter().map(|x| x.len()).collect::<Vec<_>>()));
                    let before = ana_text(&g, n);
                    let saved = g.tree.node(n).analysis.clone();
                    g.tree.nodes[n].analysis_from_sgf = Some(kt.to_vec());
                    g.tree.clear_analysis(n);
                    let ok = g.tree.load_analysis(n);
                    let a = &g.tree.node(n).analysis;
                    let loaded = jd(&json!([Value::Object(a.moves.clone()), a.root.clone().map(Value::Object).unwrap_or(Value::Null), opt_arr(&a.ownership), opt_arr(&a.policy), a.completed]));
                    g.tree.nodes[n].analysis = saved;
                    assert_eq!(before, ana_text(&g, n));
                    let t = &g.tree;
                    let _ = t;
                    fields += 1;
                    kt_checked += 1;
                    if w["kt_load"] != json!([ok, fnv1a(&loaded)]) {
                        mism += 1;
                        bad(format!("{name} node {i} kt_load: rust {ok} {} vs python {}", fnv1a(&loaded), w["kt_load"]));
                    }
                    let raw = base64::engine::general_purpose::STANDARD.decode(&kt[2]).unwrap();
                    assert!(gzip_decompress(&raw).unwrap().starts_with(b"{\"moves\""));
                }
            }
        }
    }
    eprintln!("analysis: {events} events replayed, {nodes_cmp} nodes, {fields} fields compared ({kt_checked} KT round trips), {mism} mismatches");
    assert_eq!(mism, 0);
}
