// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::analysis::Analysis;
use go::game::{fnv1a, Game};
use go::insight::*;
use go::sgf::{parse_sgf_bytes, Colour, Move, NodeId, Tree};
use go::story::*;
use serde_json::{json, Value};
use std::collections::HashMap;

fn ser(ins: &Insight) -> Value {
    json!({
        "summary": ins.summary,
        "ideas": ins.ideas.iter().map(|i| json!({
            "title": i.title, "text": i.text, "concepts": i.concepts,
            "points": i.points.iter().map(|(p, v)| json!([p.0, p.1, v])).collect::<Vec<_>>()
        })).collect::<Vec<_>>()
    })
}

fn first_diff(a: &Value, b: &Value) -> String {
    if a["summary"] != b["summary"] {
        return format!("summary\n rust:   {}\n python: {}", a["summary"], b["summary"]);
    }
    let (ia, ib) = (a["ideas"].as_array().unwrap(), b["ideas"].as_array().unwrap());
    for (i, (x, y)) in ia.iter().zip(ib).enumerate() {
        if x != y {
            for k in ["title", "text", "concepts", "points"] {
                if x[k] != y[k] {
                    let (sx, sy) = (x[k].to_string(), y[k].to_string());
                    return format!("idea {i} {k}\n rust:   {}\n python: {}", &sx[..sx.len().min(400)], &sy[..sy.len().min(400)]);
                }
            }
        }
    }
    format!("idea count rust {} python {}", ia.len(), ib.len())
}

struct Lcg(i64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = (self.0.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7FFF_FFFF;
        self.0 as f64 / 2147483648.0
    }
}

fn fl3(v: f64) -> f64 {
    (v * 1000.0).floor() / 1000.0
}

fn synth_analysis(tree: &mut Tree, node: NodeId, seed: i64, w: i32, h: i32) {
    let mut r = Lcg(seed & 0x7FFF_FFFF);
    let score = fl3((r.next() - 0.5) * 40.0);
    let wr = fl3(r.next());
    let mut own = vec![];
    for _ in 0..w * h {
        let v = r.next() * 2.0 - 1.0;
        let v = (v.abs() * 1.6).min(1.0).copysign(v);
        own.push(Value::from(fl3(v)));
    }
    let mut moves = serde_json::Map::new();
    for order in 0..2 {
        let x = (r.next() * w as f64) as i32;
        let y = (r.next() * h as f64) as i32;
        let g = Move::new(Some((x, y)), Colour::B).gtp();
        let mut d = serde_json::Map::new();
        d.insert("move".into(), json!(g));
        d.insert("order".into(), json!(order));
        d.insert("visits".into(), json!(50 - order));
        d.insert("scoreLead".into(), json!(fl3(score + (r.next() - 0.5) * 3.0)));
        d.insert("winrate".into(), json!(fl3(r.next())));
        d.insert("pv".into(), json!([g]));
        moves.insert(g, Value::Object(d));
    }
    let mut root = serde_json::Map::new();
    root.insert("scoreLead".into(), json!(score));
    root.insert("winrate".into(), json!(wr));
    root.insert("visits".into(), json!(100));
    tree.nodes[node].analysis = Analysis { moves, root: Some(root), ownership: Some(own), policy: None, completed: true };
}

fn pt(v: &Value) -> Option<(i32, i32)> {
    if v.is_null() { None } else { Some((v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32)) }
}

fn ch(v: &Value) -> char {
    v.as_str().unwrap().chars().next().unwrap()
}

#[test]
fn fixtures_match_python() {
    let rows = common::golden("insight.jsonl");
    let (mut n, mut bad) = (0, 0);
    for r in rows.iter().filter(|r| r["t"] == "fixture") {
        let stones: Stones = r["stones"].as_array().unwrap().iter().map(|s| ((s[0].as_i64().unwrap() as i32, s[1].as_i64().unwrap() as i32), ch(&s[2]))).collect();
        let own: Option<Vec<Vec<f64>>> = r["ownership"].as_array().map(|g| g.iter().map(|row| row.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()).collect());
        let history: Vec<Played> = r["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| Played { number: m["number"].as_i64().unwrap(), player: ch(&m["player"]), coords: pt(&m["coords"]), shape: m["shape"].as_str().map(|s| s.to_string()), lost: m["lost"].as_f64(), best: pt(&m["best"]) })
            .collect();
        let captured: Vec<(i32, i32)> = r.get("captured").and_then(|c| c.as_array()).map(|c| c.iter().filter_map(pt).collect()).unwrap_or_default();
        let ins = analyse(&AnalyseArgs {
            stones: &stones,
            size: (r["size"][0].as_i64().unwrap() as i32, r["size"][1].as_i64().unwrap() as i32),
            to_play: ch(&r["to_play"]),
            ownership: own.as_ref(),
            score: r.get("score").and_then(|s| s.as_f64()),
            last: r.get("last").and_then(pt),
            last_player: r.get("last_player").and_then(|c| c.as_str()).map(|s| s.chars().next().unwrap()),
            last_shape: r.get("last_shape").and_then(|s| s.as_str()),
            captured: &captured,
            move_number: r.get("move_number").and_then(|m| m.as_i64()).unwrap_or(0),
            perspective: r.get("perspective").and_then(|c| c.as_str()).map(|s| s.chars().next().unwrap()),
            history: &history,
            problem: r.get("problem").and_then(|p| p.as_bool()).unwrap_or(false),
        });
        n += 1;
        let got = ser(&ins);
        if got != r["out"] {
            bad += 1;
            eprintln!("MISMATCH fixture {}: {}", r["i"], first_diff(&got, &r["out"]));
        }
    }
    eprintln!("insight fixtures: {n} analyse() calls from the repo's tests, {bad} mismatches");
    assert_eq!(bad, 0);
}

fn corpus_order() -> Vec<String> {
    let mut v = vec![];
    for sub in ["repo", "edge", "synth"] {
        let mut names: Vec<String> = std::fs::read_dir(common::tools_dir().join("corpus").join(sub))
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string()))
            .filter(|n| n.ends_with(".sgf"))
            .collect();
        names.sort();
        v.extend(names.into_iter().map(|n| format!("{sub}/{n}")));
    }
    v
}

#[test]
fn stones_order_and_positions_match_python() {
    let rows = common::golden("insight.jsonl");
    let unordered: std::collections::HashSet<String> =
        common::golden("query.jsonl").iter().filter(|r| r["unordered"].as_bool() == Some(true)).map(|r| r["f"].as_str().unwrap().to_string()).collect();
    let mut skipped = 0;
    let order = corpus_order();
    let fi_of: HashMap<&str, usize> = order.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let mut games: HashMap<String, Game> = HashMap::new();
    let (mut stones_rows, mut pos_rows, mut mism) = (0, 0, 0);
    let mut shown = 0;
    let mut bad = |m: String| {
        if shown < 12 {
            eprintln!("MISMATCH {m}");
            shown += 1;
        }
    };
    let mut recorded: HashMap<String, Vec<Value>> = HashMap::new();
    for rf in ["rec_a", "rec_b", "rec_c"] {
        let path = common::tools_dir().join("responses").join(format!("{rf}.jsonl"));
        for l in std::fs::read_to_string(path).unwrap().lines() {
            let e: Value = serde_json::from_str(l).unwrap();
            recorded.entry(e["f"].as_str().unwrap().to_string()).or_default().push(e);
        }
    }
    let mut real_done: std::collections::HashSet<String> = Default::default();
    for r in rows.iter().filter(|r| r["t"] == "stones" || r["t"] == "pos") {
        let f = r["f"].as_str().unwrap().to_string();
        let g = games.entry(f.clone()).or_insert_with(|| Game::new(parse_sgf_bytes(&common::corpus_bytes(&f)).unwrap()).unwrap());
        let nodes = g.tree.nodes_in_tree();
        if r["t"] == "stones" {
            if unordered.contains(&f) {
                skipped += 1;
                continue;
            }
            stones_rows += 1;
            let want = r["h"].as_array().unwrap();
            for (i, &n) in nodes.iter().take(60).enumerate() {
                let got = match g.set_current_node(n) {
                    Ok(_) => fnv1a(&g.stones().iter().map(|m| format!("{}{},{}", m.player.unwrap().ch(), m.coords.unwrap().0, m.coords.unwrap().1)).collect::<Vec<_>>().join(";")),
                    Err(_) => "EXC".to_string(),
                };
                if want[i] != json!(got) {
                    mism += 1;
                    bad(format!("{f} node {i}: game.stones order differs"));
                    break;
                }
            }
            continue;
        }
        pos_rows += 1;
        let mode = r["mode"].as_str().unwrap();
        let ni = r["n"].as_u64().unwrap() as usize;
        let node = nodes[ni];
        if mode == "real" && real_done.insert(f.clone()) {
            for e in &recorded[&f] {
                let n = nodes[e["node"].as_u64().unwrap() as usize];
                let refine = e["refine"].as_str().map(|s| Move::from_gtp(s, g.tree.next_player(n)).unwrap());
                let mut resp: Value = serde_json::from_str(e["resp"].as_str().unwrap()).unwrap();
                g.tree.set_analysis(n, &mut resp, refine.as_ref(), e["alt"].as_bool().unwrap(), !e["roi"].is_null(), e["partial"].as_bool().unwrap()).unwrap();
            }
        }
        g.set_current_node(node).unwrap();
        let (w, h) = g.tree.board_size().unwrap();
        let mut ctx = AdviceCtx { human_b: true, human_w: false, learn_start: None, problem_region: None };
        let mut use_engine = false;
        let mut path = vec![];
        match mode {
            "both" => ctx.human_w = true,
            "problem" => {
                let pl = g.tree.placements(Tree::ROOT).unwrap();
                let xs: Vec<i32> = pl.iter().filter_map(|m| m.coords.map(|c| c.0)).collect();
                let ys: Vec<i32> = pl.iter().filter_map(|m| m.coords.map(|c| c.1)).collect();
                ctx.problem_region = Some([(xs.iter().min().unwrap() - 2).max(0), (xs.iter().max().unwrap() + 2).min(w - 1), (ys.iter().min().unwrap() - 2).max(0), (ys.iter().max().unwrap() + 2).min(h - 1)]);
                ctx.learn_start = Some(Tree::ROOT);
            }
            "synth" => {
                use_engine = true;
                let fi = fi_of[f.as_str()] as i64;
                path = g.tree.nodes_from_root(node);
                for &pn in &path {
                    let idx = nodes.iter().position(|x| *x == pn).unwrap() as i64;
                    synth_analysis(&mut g.tree, pn, 1000 * fi + idx + 7, w, h);
                }
            }
            "real" => use_engine = true,
            _ => {}
        }
        let ins = position_insight(g, &ctx, use_engine);
        for pn in path {
            g.tree.clear_analysis(pn);
        }
        let got = ser(&ins);
        if r.get("out") != Some(&got) {
            mism += 1;
            bad(format!("{f} node {ni} mode {mode}: {}", first_diff(&got, &r["out"])));
        }
    }
    eprintln!("insight: {stones_rows} games' stone orders ({skipped} skipped: Python's own order is random there), {pos_rows} position insights compared, {mism} mismatches");
    assert_eq!(mism, 0);
}
