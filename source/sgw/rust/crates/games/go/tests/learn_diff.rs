// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::analysis::Analysis;
use go::learn::*;
use go::sgf::{Colour, NodeId, Tree};
use serde_json::{json, Map, Value};

fn synth(tree: &mut Tree, node: NodeId, variant: &str) -> bool {
    let Some(kid) = tree.node(node).children.iter().find_map(|&c| tree.single_move(c).ok().flatten()) else { return false };
    let sign: i64 = if tree.next_player(node) == Colour::B { 1 } else { -1 };
    let g = kid.gtp();
    let other = if g != "Q16" { "Q16".to_string() } else { "D4".to_string() };
    let mv = |m: &str, order: i64, lost: f64| -> (String, Value) {
        let d = json!({"move": m, "order": order, "visits": 10, "scoreLead": (-sign) as f64 * lost, "winrate": 0.5, "pv": [m, "C3", "D3", "E3", "F3", "G3", "H3"]});
        (m.to_string(), d)
    };
    let list = match variant {
        "agree" => vec![mv(&g, 0, 0.0), mv(&other, 1, 1.0)],
        "lost" => vec![mv(&other, 0, 0.0), mv(&g, 1, 3.25)],
        "close" => vec![mv(&other, 0, 0.0), mv(&g, 1, 0.25)],
        "unread" => vec![mv(&other, 0, 0.0)],
        _ => vec![mv("pass", 0, 0.0), mv(&g, 1, 2.0)],
    };
    let mut moves = Map::new();
    for (k, v) in list {
        moves.insert(k, v);
    }
    let mut root = Map::new();
    root.insert("scoreLead".into(), json!(0.0));
    root.insert("winrate".into(), json!(0.5));
    root.insert("visits".into(), json!(10));
    tree.nodes[node].analysis = Analysis { moves, root: Some(root), ownership: None, policy: None, completed: true };
    true
}

#[test]
fn learn_matches_python() {
    let rows = common::golden("learn.jsonl");
    let (mut n, mut mism) = (0, 0);
    let mut shown = 0;
    let mut bad = |m: String| {
        if shown < 12 {
            eprintln!("MISMATCH {m}");
            shown += 1;
        }
    };
    let mut trees: std::collections::HashMap<String, Tree> = Default::default();
    for r in &rows {
        match r["t"].as_str().unwrap() {
            "local" => {
                n += 1;
                let got = local_comment(r["text"].as_str().unwrap());
                if Some(got.as_str()) != r["out"].as_str() {
                    mism += 1;
                    bad(format!("local_comment {:?}: rust {got:?} python {}", r["text"], r["out"]));
                }
            }
            "files" => {
                let dir = std::path::PathBuf::from(r["learn_dir"].as_str().unwrap());
                if dir.join("problems").is_dir() {
                    for (sid, _) in PROBLEM_SETS {
                        n += 1;
                        let got: Vec<String> = problem_files(&dir, sid).iter().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).collect();
                        if json!(got) != r["sets"][sid] {
                            mism += 1;
                            bad(format!("problem_files {sid}"));
                        }
                    }
                } else {
                    eprintln!("SKIP problem_files: {} not found", dir.display());
                }
            }
            "tree" => {
                let f = r["f"].as_str().unwrap();
                let bytes = common::corpus_bytes(f);
                let t = problem_tree(&bytes, false);
                let full = problem_tree(&bytes, true);
                if r.get("err").is_some() {
                    n += 1;
                    if t.is_ok() {
                        mism += 1;
                        bad(format!("{f}: python failed, rust parsed"));
                    }
                    continue;
                }
                let (t, full) = (t.unwrap(), full.unwrap());
                n += 1;
                let mut props = Map::new();
                for (k, v) in &t.node(0).properties {
                    props.insert(k.clone(), json!(v));
                }
                let notes: Vec<String> = full.nodes_in_tree().into_iter().map(|x| full.node(x).note.clone()).collect();
                let got = json!({"note": t.node(0).note, "pl": t.node(0).get("PL"), "kids": t.node(0).children.len(), "side": side_to_move_text(&t), "notes": notes});
                let want = json!({"note": r["note"], "pl": r["pl"], "kids": r["kids"], "side": r["side"], "notes": r["notes"]});
                let want_props: Value = serde_json::from_str(r["props"].as_str().unwrap()).unwrap();
                if got != want || Value::Object(props) != want_props {
                    mism += 1;
                    bad(format!("{f}: problem tree differs"));
                }
                trees.insert(f.to_string(), full);
            }
            "note" => {
                let f = r["f"].as_str().unwrap();
                let Some(tree) = trees.get_mut(f) else { continue };
                let node = tree.nodes_in_tree()[r["n"].as_u64().unwrap() as usize];
                let v = r["v"].as_str().unwrap();
                if v == "none" {
                    tree.clear_analysis(node);
                } else {
                    assert!(synth(tree, node, v));
                }
                n += 1;
                let got = lesson_note(tree, node);
                if Some(got.as_str()) != r["out"].as_str() {
                    mism += 1;
                    bad(format!("{f} node {} {v}: rust {got:?} python {}", r["n"], r["out"]));
                }
            }
            _ => {}
        }
    }
    eprintln!("learn: {n} comparisons (trees, comments, lesson notes, file order), {mism} mismatches");
    assert_eq!(mism, 0);
}
