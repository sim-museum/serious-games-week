// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::kansas_core as K;
use kramnik::rules::*;
use kramnik::search::{Stats, best_move, evaluate};
use kramnik::{Game, Mode, from_fen, uci_of};
use serde_json::{Value, json};
use std::path::Path;

fn records() -> Vec<Value> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/kramnik/logic_d.jsonl");
    std::fs::read_to_string(p).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn num_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}

#[test]
fn logic_d_identical() {
    kramnik::fixes::set_all(false);
    let (mut n, mut bad) = (0, vec![]);
    let mut chk = |what: &str, a: &Value, b: Value| {
        n += 1;
        if !num_eq(a, &b) {
            bad.push(format!("{what}: python {a} rust {b}"));
        }
    };
    for r in records() {
        match r["t"].as_str().unwrap() {
            "eval" => {
                let (b, ..) = from_fen(r["fen"].as_str().unwrap()).unwrap();
                chk("eval", &r["v"], json!(evaluate(&b)));
            }
            "best" => {
                let (b, turn, ep, ..) = from_fen(r["fen"].as_str().unwrap()).unwrap();
                let banned: Vec<String> = r["banned"].as_array().unwrap().iter().map(|k| k.as_str().unwrap().into()).collect();
                let mut st = Stats::default();
                let c = best_move(&b, turn, ep, 1000.0, r["d"].as_i64().unwrap() as i32, &banned, None, Some(&mut st), r["drive"].as_bool().unwrap());
                let fen = r["fen"].as_str().unwrap();
                chk(&format!("best {fen} move"), &r["move"], json!(c.as_ref().map(|c| uci_of(&c.m))));
                chk(&format!("best {fen} v"), &r["v"], json!(c.as_ref().and_then(|c| c.v)));
                let untouched = st.nodes == 0 && st.depth == 0;
                chk(&format!("best {fen} nodes"), &r["nodes"], if untouched { Value::Null } else { json!(st.nodes) });
                chk(&format!("best {fen} depth"), &r["depth"], if untouched { Value::Null } else { json!(st.depth) });
            }
            "resign_value" | "think" => {
                let mut g = Game::new(Mode::Ai, Color::W);
                for u in r["ucis"].as_array().unwrap() {
                    let m = K::find(&g.board, g.turn, g.ep, u.as_str().unwrap()).unwrap();
                    g.do_move(m);
                }
                if r["t"] == "resign_value" {
                    chk("asked", &r["asked"], json!(g.resign_asked()));
                    chk("resign_value", &r["v"], json!(g.resign_value(1000.0, 3)));
                } else {
                    let c = g.think(None, 1000.0, 3);
                    chk("think move", &r["move"], json!(c.as_ref().map(|c| uci_of(&c.m))));
                    chk("think v", &r["v"], json!(c.as_ref().and_then(|c| c.v)));
                    chk("banned_keys", &r["banned"], json!(g.banned_keys()));
                }
            }
            o => panic!("{o}"),
        }
    }
    println!("logic_d: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(12)].join("\n"));
}
