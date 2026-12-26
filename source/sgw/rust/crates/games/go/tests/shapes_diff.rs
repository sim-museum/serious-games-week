// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::analysis::CommentOpts;
use go::game::Game;
use go::shapes::name_move;
use go::sgf::{parse_sgf_bytes, Move};
use serde_json::Value;

#[test]
fn boardmatcher_fixture() {
    let text = std::fs::read_to_string(common::tools_dir().join("fixtures/boardmatcher_cases.json")).unwrap();
    let fix: Value = serde_json::from_str(&text).unwrap();
    let boards: std::collections::HashMap<String, Vec<Vec<i32>>> = fix["boards"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|c| c.as_i64().unwrap() as i32).collect()).collect()))
        .collect();
    let (mut n, mut bad) = (0, 0);
    for c in fix["cases"].as_array().unwrap() {
        let (b, s, v, want) = (c[0].as_str().unwrap(), c[1].as_i64().unwrap() as i32, &c[2], &c[3]);
        let vertex = Some((v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32));
        let got = name_move(&boards[b], s, vertex);
        n += 1;
        let want_s = want.as_str().map(|s| s.to_string());
        if got != want_s {
            bad += 1;
            if bad < 10 {
                eprintln!("MISMATCH {b} {s} {v}: rust {got:?} sabaki {want}");
            }
        }
    }
    eprintln!("boardmatcher: {n} cases, {bad} mismatches");
    assert_eq!(bad, 0);
}

#[test]
fn shapes_match_python() {
    let rows = common::golden("shapes.jsonl");
    let (mut games, mut names, mut comments, mut mism) = (0, 0, 0, 0);
    let mut shown = 0;
    let mut bad = |m: String| {
        if shown < 15 {
            eprintln!("MISMATCH {m}");
            shown += 1;
        }
    };
    for r in rows.iter().filter(|r| r["t"] == "names") {
        let f = r["f"].as_str().unwrap();
        let game = parse_sgf_bytes(&common::corpus_bytes(f)).map_err(Into::into).and_then(Game::new);
        if r.get("err").is_some() {
            if game.is_ok() {
                mism += 1;
                bad(format!("{f}: python failed to build the game, rust did"));
            }
            continue;
        }
        let g = game.unwrap();
        games += 1;
        let want = r["names"].as_array().unwrap();
        for (i, n) in g.tree.nodes_in_tree().into_iter().enumerate() {
            names += 1;
            let got = if g.tree.single_move(n).is_err() { Some("EXC".to_string()) } else { g.tree.shape_name(n) };
            if got.as_deref() != want[i].as_str() {
                mism += 1;
                bad(format!("{f} node {i}: rust {got:?} python {}", want[i]));
            }
        }
    }
    let mut by_game: std::collections::HashMap<String, Game> = Default::default();
    for rf in ["rec_a", "rec_b", "rec_c"] {
        let path = common::tools_dir().join("responses").join(format!("{rf}.jsonl"));
        let evs: Vec<Value> = std::fs::read_to_string(path).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        for e in &evs {
            let f = e["f"].as_str().unwrap().to_string();
            let g = by_game.entry(f.clone()).or_insert_with(|| Game::new(parse_sgf_bytes(&common::corpus_bytes(&f)).unwrap()).unwrap());
            let n = g.tree.nodes_in_tree()[e["node"].as_u64().unwrap() as usize];
            let refine = e["refine"].as_str().map(|s| Move::from_gtp(s, g.tree.next_player(n)).unwrap());
            let mut resp: Value = serde_json::from_str(e["resp"].as_str().unwrap()).unwrap();
            g.tree.set_analysis(n, &mut resp, refine.as_ref(), e["alt"].as_bool().unwrap(), !e["roi"].is_null(), e["partial"].as_bool().unwrap()).unwrap();
        }
    }
    for r in rows.iter().filter(|r| r["t"] == "comment") {
        let f = r["f"].as_str().unwrap();
        let g = &by_game[f];
        let n = g.tree.nodes_in_tree()[r["n"].as_u64().unwrap() as usize];
        let shape = g.tree.shape_name(n);
        let o = |sgf, teach, details, interactive| CommentOpts { sgf, teach, details, interactive };
        let got = [
            ("c_def", g.tree.comment(n, &CommentOpts::default(), shape.as_deref())),
            ("c_det", g.tree.comment(n, &o(false, false, true, false), shape.as_deref())),
            ("c_teach", g.tree.comment(n, &o(false, true, false, true), shape.as_deref())),
            ("c_sgf", g.tree.comment(n, &o(true, false, false, false), shape.as_deref())),
        ];
        for (k, v) in got {
            comments += 1;
            if Some(v.unwrap().as_str()) != r[k].as_str() {
                mism += 1;
                bad(format!("{f} node {} {k}", r["n"]));
            }
        }
    }
    eprintln!("shapes: {games} games, {names} node names, {comments} comments compared, {mism} mismatches");
    assert_eq!(mism, 0);
}
