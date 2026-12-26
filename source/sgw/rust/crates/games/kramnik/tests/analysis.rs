// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use kramnik::analysis as A;
use kramnik::uci_engine::EngineEnv;
use serde_json::{Value, json};

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn ints(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap() as i32).collect()
}

#[test]
fn analysis_identical() {
    kramnik::fixes::set_all(false);
    let games: Vec<Value> = records("corpus.jsonl").into_iter().filter(|r| r["t"] == "game").collect();
    let game = |id: &Value| games.iter().find(|g| g["id"] == *id).unwrap().clone();
    let (mut n, mut bad) = (0, vec![]);
    for r in records("analysis.jsonl") {
        match r["t"].as_str().unwrap() {
            "evaluate" => {
                let log = std::env::temp_dir().join(format!("kr-an-{}", std::process::id()));
                let _ = std::fs::remove_file(&log);
                let mut env = EngineEnv::new(std::path::PathBuf::from("/nonexistent"));
                env.binary = tools("fake_uci.py").to_string_lossy().into_owned();
                env.variants = "kramnik.ini".into();
                env.extra_env = vec![("FAKE_UCI_LOG".into(), log.to_string_lossy().into_owned())];
                let mut res = vec![];
                for id in r["games"].as_array().unwrap() {
                    let ucis = strs(&game(id)["ucis"]);
                    for k in [0usize, 4, 13] {
                        if k <= ucis.len() {
                            res.push(A::evaluate_game(&env, &ucis[..k], 777, None, None).unwrap().unwrap());
                        }
                    }
                }
                for id in r["tail"].as_array().unwrap() {
                    res.push(A::evaluate_game(&env, &strs(&game(id)["ucis"]), 50000, None, None).unwrap().unwrap());
                }
                n += res.len();
                if json!(res) != r["results"] {
                    let i = res.iter().zip(r["results"].as_array().unwrap()).position(|(a, b)| json!(a) != *b);
                    bad.push(format!("evaluate_game results differ at {i:?}"));
                }
                n += 1;
                let got: Vec<String> = std::fs::read_to_string(&log).unwrap().lines().map(String::from).collect();
                if got != strs(&r["log"]) {
                    bad.push("evaluate_game engine log".into());
                }
            }
            "curve" => {
                let ev = ints(&r["evals"]);
                let sans = strs(&r["sans"]);
                let result = r["result"].as_f64().unwrap();
                let bl: Vec<Value> = A::blunders(&ev).into_iter().map(|(p, l)| json!([p, l])).collect();
                let (kind, text) = A::summary(&ev, result, &sans, "Wanda", "Bruno");
                n += 3;
                for (what, a, b) in [("blunders", &r["blunders"], json!(bl)), ("classify", &r["classify"], json!(A::classify(&ev, result))), ("summary", &r["summary"], json!([kind, text]))] {
                    if *a != b {
                        bad.push(format!("{what}: python {a} rust {b}"));
                    }
                }
            }
            "gm" => {
                n += 1;
                let v = A::gm_plies(&strs(&r["sans"]));
                if json!(v) != r["v"] {
                    bad.push(format!("gm_plies {}: rust {v}", r["sans"]));
                }
            }
            "suggest" => {
                n += 1;
                let people: Vec<(String, i64)> = r["people"].as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().to_string(), p[1].as_i64().unwrap())).collect();
                let v = A::suggest_opponent(&people, r["cur"].as_str().unwrap(), r["my"].as_i64().unwrap(), r["score"].as_f64().unwrap());
                if json!(v.map(|i| people[i].0.clone())) != r["v"] {
                    bad.push(format!("suggest {r}"));
                }
            }
            "comment" => {
                n += 2;
                let (my, opp) = (r["my"].as_i64().unwrap(), r["opp"].as_i64().unwrap());
                if json!(A::band(my, opp)) != r["band"] {
                    bad.push(format!("band {my} {opp}"));
                }
                let v = A::comment(r["kind"].as_str().unwrap(), r["score"].as_f64().unwrap(), my, opp, "Opp {X}", &strs(&r["sans"]));
                if json!(v) != r["v"] {
                    bad.push(format!("comment {} {}: python {} rust {v}", r["kind"], r["score"], r["v"]));
                }
            }
            t => panic!("{t}"),
        }
    }
    println!("analysis: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

#[test]
fn crc32_matches_zlib() {
    assert_eq!(A::crc32(b"123456789"), 0xCBF43926);
    assert_eq!(A::crc32(b""), 0);
}
