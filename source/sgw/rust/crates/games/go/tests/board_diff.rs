// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::game::{Game, GameError, UndoSteps};
use go::sgf::{parse_sgf_bytes, Colour, Move, Tree};
use serde_json::Value;

fn colour(s: &str) -> Colour {
    if s == "B" { Colour::B } else { Colour::W }
}

#[test]
fn board_after_every_node_matches_python() {
    let rows = common::golden("board.jsonl");
    let (mut games, mut nodes, mut mism, mut errs) = (0, 0, 0, 0);
    let mut shown = 0;
    let mut bad = |msg: String| {
        if shown < 15 {
            eprintln!("MISMATCH {msg}");
            shown += 1;
        }
    };
    for r in &rows {
        let f = r["f"].as_str().unwrap();
        games += 1;
        let parsed = parse_sgf_bytes(&common::corpus_bytes(f));
        let game = parsed.map_err(|e| GameError::from(e)).and_then(Game::new);
        if !r["err"].is_null() {
            if game.is_ok() {
                mism += 1;
                bad(format!("{f}: python errored ({}), rust built the game", r["err"]));
            }
            errs += 1;
            continue;
        }
        let mut g = match game {
            Ok(g) => g,
            Err(e) => {
                mism += 1;
                bad(format!("{f}: rust error {e}"));
                continue;
            }
        };
        let mut ab: Vec<String> = g.tree.node(0).get_list("AB").to_vec();
        ab.sort();
        let want_ab: Vec<String> = r["ab"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        if ab != want_ab {
            mism += 1;
            bad(format!("{f}: AB {ab:?} vs {want_ab:?}"));
        }
        if g.tree.node(0).get("RU") != r["ru"].as_str() {
            mism += 1;
            bad(format!("{f}: RU"));
        }
        let ids = g.tree.nodes_in_tree();
        let want = r["nodes"].as_array().unwrap();
        assert_eq!(ids.len(), want.len(), "{f}: node count");
        for (id, w) in ids.iter().zip(want) {
            nodes += 1;
            let res = g.set_current_node(*id);
            if w.get("err").is_some() {
                errs += 1;
                if res.is_ok() {
                    mism += 1;
                    bad(format!("{f} node {}: python error {}, rust ok", w["i"], w["err"]));
                }
                continue;
            }
            if let Err(e) = res {
                mism += 1;
                bad(format!("{f} node {}: rust error {e}", w["i"]));
                continue;
            }
            let t = &g.tree;
            let (b, wh) = g.prisoner_count();
            let ok = t.depth(*id).unwrap() as i64 == w["d"].as_i64().unwrap()
                && t.next_player(*id).str() == w["np"].as_str().unwrap()
                && t.player(*id).str() == w["pl"].as_str().unwrap()
                && t.is_pass(*id).unwrap() == w["ip"].as_bool().unwrap()
                && g.state_hash() == w["h"].as_str().unwrap()
                && [b as i64, wh as i64] == [w["pc"][0].as_i64().unwrap(), w["pc"][1].as_i64().unwrap()];
            if !ok {
                mism += 1;
                bad(format!("{f} node {}: state differs\n{}", w["i"], g.canon_state()));
            }
        }
    }
    eprintln!("board: {games} games, {nodes} nodes compared, {mism} mismatches ({errs} expected errors)");
    assert_eq!(mism, 0);
}

#[test]
fn synth_replay_matches_python() {
    go::sgf::set_python_header(true);
    let rows = common::golden("synth_play.jsonl");
    let (mut games, mut ops_n, mut mism, mut kinds) = (0, 0, 0, std::collections::BTreeMap::<String, usize>::new());
    let mut shown = 0;
    let mut bad = |msg: String| {
        if shown < 15 {
            eprintln!("MISMATCH {msg}");
            shown += 1;
        }
    };
    for r in &rows {
        let f = r["f"].as_str().unwrap();
        games += 1;
        let mut tree = Tree::new();
        for (k, vs) in r["init"].as_object().unwrap() {
            let vs: Vec<String> = vs.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
            tree.set_property(0, k, vs);
        }
        let mut g = Game::new(tree).unwrap();
        if let Some(sab) = r["start_ab"].as_array() {
            let mut ab = g.tree.node(0).get_list("AB").to_vec();
            ab.sort();
            let mut want: Vec<String> = sab.iter().map(|v| v.as_str().unwrap().to_string()).collect();
            want.sort();
            if ab != want {
                mism += 1;
                bad(format!("{f}: handicap AB {ab:?} vs {want:?}"));
            }
        }
        for (i, op) in r["ops"].as_array().unwrap().iter().enumerate() {
            ops_n += 1;
            let kind = op["op"].as_str().unwrap();
            let want_res = op["res"].as_str().unwrap();
            let got: String = match kind {
                "play" => {
                    let pl = colour(op["pl"].as_str().unwrap());
                    let mv = if op["x"].is_null() {
                        Move::pass(pl)
                    } else {
                        Move::new(Some((op["x"].as_i64().unwrap() as i32, op["y"].as_i64().unwrap() as i32)), pl)
                    };
                    match g.play(mv, op["ik"].as_bool().unwrap()) {
                        Ok(_) => "ok".into(),
                        Err(GameError::Illegal(e)) => e.kind().into(),
                        Err(e) => format!("other:{e}"),
                    }
                }
                "undo" => {
                    let steps = match &op["n"] {
                        Value::String(s) if s == "branch" => UndoSteps::Branch,
                        Value::String(_) => UndoSteps::MainBranch,
                        n => UndoSteps::N(n.as_u64().unwrap() as usize),
                    };
                    g.undo(steps).map(|_| "ok".to_string()).unwrap_or_else(|e| format!("other:{e}"))
                }
                "redo" => g.redo(op["n"].as_u64().unwrap() as usize).map(|_| "ok".to_string()).unwrap_or_else(|e| format!("other:{e}")),
                "take_back" => g.take_back(op["n"].as_u64().unwrap() as usize).map(|_| "ok".to_string()).unwrap_or_else(|e| format!("other:{e}")),
                "setup" => {
                    let pts: Vec<String> = op["pts"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
                    g.add_setup_node(op["key"].as_str().unwrap(), pts).map(|_| "ok".to_string()).unwrap_or_else(|e| format!("other:{e}"))
                }
                k => panic!("op {k}"),
            };
            *kinds.entry(format!("{kind}/{got}")).or_default() += 1;
            let cur = g.current;
            let same = got == want_res
                && g.state_hash() == op["h"].as_str().unwrap()
                && g.tree.depth(cur).unwrap() as i64 == op["d"].as_i64().unwrap()
                && g.tree.next_player(cur).str() == op["np"].as_str().unwrap();
            if !same {
                mism += 1;
                bad(format!("{f} op {i} {op}: got {got}"));
                break;
            }
        }
        if r["start_ab"].is_null() {
            let s = g.tree.to_sgf().unwrap();
            if s != r["final"].as_str().unwrap() {
                mism += 1;
                bad(format!("{f}: final sgf differs"));
            }
        }
    }
    eprintln!("synth replay: {games} games, {ops_n} ops compared, {mism} mismatches; {kinds:?}");
    assert_eq!(mism, 0);
}
