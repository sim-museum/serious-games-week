// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use kramnik::kansas as K;
use kramnik::net::sha256_hex;
use kramnik::uci_engine::EngineEnv;
use kramnik::{from_fen, uci_of};
use serde_json::{Value, json};

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn opt(o: Option<String>) -> Value {
    json!(o)
}

#[test]
fn kansas_identical() {
    kramnik::fixes::set_all(false);
    let games: Vec<Value> = records("corpus.jsonl").into_iter().filter(|r| r["t"] == "game").collect();
    let log = std::env::temp_dir().join(format!("kr-ks-{}", std::process::id()));
    let _ = std::fs::remove_file(&log);
    let mut env = EngineEnv::new(std::path::PathBuf::from("/nonexistent"));
    env.binary = tools("fake_uci.py").to_string_lossy().into_owned();
    env.variants = "kramnik.ini".into();
    env.extra_env = vec![("FAKE_UCI_SALT".into(), "1".into()), ("FAKE_UCI_LOG".into(), log.to_string_lossy().into_owned())];
    let mut rs = None;
    let (mut n, mut bad) = (0, vec![]);
    let mut kinds: std::collections::BTreeMap<&str, i64> = Default::default();
    for r in records("kansas.jsonl") {
        match r["t"].as_str().unwrap() {
            "phrase" => {
                n += 1;
                let (m, p, v) = (r["m"].as_str().unwrap(), r["piece"].as_str().unwrap().chars().next().unwrap(), r["victim"].as_str().unwrap().chars().next().unwrap());
                if json!(K::phrase(m, p, v)) != r["v"] {
                    bad.push(format!("phrase {m} {p} {v}"));
                }
            }
            "pv" => {
                let (b, turn, ep, ..) = from_fen(r["fen"].as_str().unwrap()).unwrap();
                let pv = strs(&r["pv"]);
                let san: Vec<Value> = [1usize, 4, 9].iter().map(|&k| json!(K::san_line(&b, turn, ep, &pv, k))).collect();
                let sc: Vec<Value> = [1usize, 3, 8].iter().map(|&k| opt(K::sc_line(&b, turn, ep, &pv, k))).collect();
                n += 2;
                if r["san"] != Value::Array(san) || r["sc"] != Value::Array(sc) {
                    bad.push(format!("pv {} {}", r["fen"], r["pv"]));
                }
            }
            "moments" => {
                let rs = rs.get_or_insert_with(|| K::RuleSwitch::new(&env.binary, &env.variants, 1000, &env.extra_env).unwrap());
                let g = games.iter().find(|g| g["id"] == r["id"]).unwrap();
                let ucis: Vec<String> = strs(&g["ucis"]).into_iter().take(36).collect();
                let ms = K::moments(&ucis, rs, kramnik::START_FEN, None, None).unwrap().unwrap();
                let desc: Vec<String> = ms.iter().map(K::describe).collect();
                let js: Vec<Value> = ms.iter().map(|m| m.to_json()).collect();
                for m in &ms {
                    *kinds.entry(m.kind).or_default() += 1;
                }
                n += 1 + js.len();
                if json!(ms.len()) != r["count"] || sha(&json!([js, desc])) != r["h"].as_str().unwrap() {
                    let w = r.get("full").map(|f| format!("{}", num_eq(&f[0], &Value::Array(js.clone())) as u8 * 10 + (f[1] == json!(desc)) as u8));
                    bad.push(format!("moments game {} ({w:?})", r["id"]));
                }
                if let Some(f) = r.get("full") {
                    n += 1;
                    if !num_eq(&f[0], &Value::Array(js)) || f[1] != json!(desc) {
                        bad.push(format!("moments full game {}", r["id"]));
                    }
                }
            }
            "coach" => {
                let rs = rs.as_mut().unwrap();
                for c in r["results"].as_array().unwrap() {
                    n += 1;
                    let got = K::coach(c[0].as_str().unwrap(), rs).unwrap();
                    if json!(got.map(|(k, t)| json!([k, t]))) != c[1] {
                        bad.push(format!("coach {}", c[0]));
                    }
                }
            }
            "log" => {
                rs.take().unwrap().close();
                let mut lines: Vec<String> = std::fs::read_to_string(&log).unwrap().lines().map(String::from).collect();
                lines.sort();
                n += 1;
                if json!(lines.len()) != r["n"] || sha256_hex(canon(&json!(lines)).as_bytes()) != r["h"].as_str().unwrap() {
                    bad.push(format!("engine log: {} lines (python {})", lines.len(), r["n"]));
                }
            }
            "kinds" => {
                n += 1;
                let want: std::collections::BTreeMap<String, i64> = serde_json::from_value(r["kinds"].clone()).unwrap();
                let got: std::collections::BTreeMap<String, i64> = kinds.iter().map(|(k, v)| (k.to_string(), *v)).collect();
                if want != got {
                    bad.push(format!("moment kinds: python {want:?} rust {got:?}"));
                }
            }
            t => panic!("{t}"),
        }
    }
    println!("kansas: {n} comparisons, {} mismatches; kinds {kinds:?}", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
    let _ = uci_of;
}
