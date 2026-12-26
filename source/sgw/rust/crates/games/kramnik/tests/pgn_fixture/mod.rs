// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]

use kramnik::summary::{build_facts, Facts, Meta, PosSearch};
use serde_json::Value;

pub fn corpus(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/kramnik/summary_corpus").join(name)
}

pub fn po_game() -> Facts {
    po_game_from("po_game_1211.json", "2026.12.11")
}

pub fn po_game_1214() -> Facts {
    po_game_from("po_game_1214.json", "2026.12.14")
}

fn po_game_from(file: &str, date: &str) -> Facts {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(corpus(file)).unwrap()).unwrap();
    let strs = |x: &Value| -> Vec<String> { x.as_array().unwrap().iter().map(|u| u.as_str().unwrap().to_string()).collect() };
    let moves = strs(&v["moves"]);
    let evals: Vec<i32> = v["evals"].as_array().unwrap().iter().map(|e| e.as_i64().unwrap() as i32).collect();
    let mut s: Vec<PosSearch> = (0..moves.len())
        .map(|i| PosSearch { eval: evals[i], best: v["best"][i].as_str().map(String::from), pv: strs(&v["pv"][i]) })
        .collect();
    s.push(PosSearch { eval: evals[moves.len()], best: None, pv: vec![] });
    let meta = Meta { white: "You".into(), black: "Opponent".into(), result: v["result"].as_str().unwrap().into(), site: "local".into(), date: date.into() };
    build_facts(&meta, &moves, &s, &[], v["nodes"].as_u64().unwrap() as u32).unwrap()
}

pub fn facts(moves: &str, evals: &[i32], pvs: &[&str], result: &str) -> Facts {
    let moves: Vec<String> = moves.split_whitespace().map(String::from).collect();
    assert_eq!(evals.len(), moves.len() + 1);
    assert_eq!(pvs.len(), moves.len());
    let mut s: Vec<PosSearch> = pvs
        .iter()
        .zip(evals)
        .map(|(pv, &e)| {
            let pv: Vec<String> = pv.split_whitespace().map(String::from).collect();
            PosSearch { eval: e, best: pv.first().cloned(), pv }
        })
        .collect();
    s.push(PosSearch { eval: *evals.last().unwrap(), best: None, pv: vec![] });
    let meta = Meta { white: "Ann".into(), black: "Ben".into(), result: result.into(), site: "local".into(), date: "2026.12.11".into() };
    build_facts(&meta, &moves, &s, &[], 1000).unwrap()
}
