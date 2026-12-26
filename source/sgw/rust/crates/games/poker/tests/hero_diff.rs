// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::hero_outs::{cell_keys, update_outs};
use serde_json::Value;

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}
fn fl(v: &Value) -> f64 {
    let x = v.as_str().unwrap();
    f64::from_bits(u64::from_str_radix(&x[2..], 16).unwrap())
}

#[test]
fn hero_outs_match_python() {
    let path = std::env::var("OUTS_CORPUS").unwrap_or_else(|_| format!("{}/../../../tools/poker/outs_corpus.jsonl", env!("CARGO_MANIFEST_DIR")));
    let text = std::fs::read_to_string(path).unwrap();
    let keys = cell_keys();
    let (mut n, mut bad, mut with_outs) = (0, 0, 0);
    for line in text.lines() {
        let r: Value = serde_json::from_str(line).unwrap();
        let hero = if r["hero"].is_null() { vec![] } else { strs(&r["hero"]) };
        let board = strs(&r["board"]);
        let dead = strs(&r["dead"]);
        let eq = if r["eq"].is_null() { None } else { Some(fl(&r["eq"])) };
        let v = update_outs(&hero, &board, &dead, r["pot"].as_i64(), r["tc"].as_i64(), r["stk"].as_i64(), eq);
        let code = |role: poker::hero_outs::Role| match role.name() {
            "unknown" => 'u',
            "hole" => 'h',
            "board" => 'b',
            "out" => 'o',
            _ => 'd',
        };
        let roles: String = keys.iter().map(|k| code(v.roles.iter().find(|(kk, _)| kk == k).unwrap().1)).collect();
        let c = r["c"].as_array().unwrap();
        let commit = [&v.commit.ratio, &v.commit.spr, &v.commit.equity, &v.commit.math];
        let ok = v.made_label == r["made"].as_str().unwrap()
            && v.outs_count == r["count"].as_str().unwrap()
            && v.outs_text == r["text"].as_str().unwrap()
            && roles == r["roles"].as_str().unwrap()
            && commit.iter().zip(c).all(|(a, b)| a.as_str() == b.as_str().unwrap());
        n += 1;
        if !v.outs.is_empty() {
            with_outs += 1;
        }
        if !ok {
            bad += 1;
            if bad <= 5 {
                eprintln!(
                    "MISMATCH hero {hero:?} board {board:?} dead {dead:?}\n py {} | {} | {} | {}\n rs {} | {} | {} | {}",
                    r["made"], r["count"], r["text"], r["roles"], v.made_label, v.outs_count, v.outs_text, roles
                );
                for (a, b) in commit.iter().zip(c) {
                    if a.as_str() != b.as_str().unwrap() {
                        eprintln!("   commit py {b}\n   commit rs {a:?}");
                    }
                }
            }
        }
    }
    eprintln!("hero outs states {n} (with outs {with_outs}), mismatches {bad}");
    assert_eq!(bad, 0);
}
