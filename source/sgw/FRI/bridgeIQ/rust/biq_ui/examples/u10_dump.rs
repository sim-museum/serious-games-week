// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidding_systems::BiddingSystem;
use biq_core::game::Env;
use biq_ui::u10;
use serde_json::{json, Value};

fn main() {
    biq_ui::testenv::isolate();
    let a: Vec<String> = std::env::args().collect();
    let (cmd, inp, out) = (a[1].as_str(), &a[2], &a[3]);
    let input: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(inp).unwrap_or_else(|_| "[]".into())).unwrap_or_default();
    let env: Env = biq_ui::paths::find_env().expect("data folder");
    let mut res: Vec<Value> = vec![];
    match cmd {
        "catalog" => {
            for e in u10::catalog(&env) {
                res.push(json!({"key": e.key, "name": e.name, "short": e.short, "description": e.description, "conventions": e.conventions}));
            }
        }
        "sumlab" => {
            for d in &input {
                let mut s = BiddingSystem::new(d["name"].as_str().unwrap());
                s.description = d["description"].as_str().unwrap().to_string();
                let f = &d["fields"];
                s.one_nt_min_hcp = f["one_nt_min_hcp"].as_i64().unwrap();
                s.one_nt_max_hcp = f["one_nt_max_hcp"].as_i64().unwrap();
                s.two_nt_min_hcp = f["two_nt_min_hcp"].as_i64().unwrap();
                s.two_nt_max_hcp = f["two_nt_max_hcp"].as_i64().unwrap();
                s.strong_open_call = f["strong_open_call"].as_str().unwrap().to_string();
                s.strong_open_min_hcp = f["strong_open_min_hcp"].as_i64().unwrap();
                s.one_major_card_min = f["one_major_card_min"].as_i64().unwrap();
                s.two_over_one_min_hcp = f["two_over_one_min_hcp"].as_i64().unwrap();
                s.rkc_variant = f["rkc_variant"].as_str().unwrap().to_string();
                for c in d["conventions"].as_array().unwrap() {
                    s.conventions.insert(c.as_str().unwrap().to_string());
                }
                res.push(json!({"description": u10::system_summary(&s), "conventions": u10::convention_labels(&s)}));
            }
        }
        "infer" => {
            for d in &input {
                res.push(biq_ui::infer::dump_case(&env, d));
            }
        }
        "deck" => {
            for d in &input {
                res.push(biq_ui::lessondeck::dump_case(d));
            }
        }
        _ => panic!("unknown command"),
    }
    std::fs::write(out, serde_json::to_string(&res).unwrap()).unwrap();
    biq_core::game::exit_clean(0);
}
