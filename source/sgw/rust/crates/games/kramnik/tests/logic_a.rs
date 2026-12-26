// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::clock::{self, Clock};
use kramnik::personalities::*;
use kramnik::pyjson::dumps;
use kramnik::rating::{self, Profile};
use kramnik::rules::Color;
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;

fn records() -> Vec<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/kramnik/logic_a.jsonl");
    std::fs::read_to_string(p).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn veq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| veq(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| veq(v, w))),
        _ => a == b,
    }
}

struct Tally {
    n: usize,
    bad: Vec<String>,
}
impl Tally {
    fn check(&mut self, what: &str, a: &Value, b: &Value) {
        self.n += 1;
        if !veq(a, b) {
            if self.bad.len() < 15 {
                self.bad.push(format!("{what}: python {a} rust {b}"));
            }
            self.bad.push(String::new());
        }
    }
}

fn col(c: Option<Color>) -> Value {
    c.map(|c| json!(c.ch().to_string())).unwrap_or(Value::Null)
}
fn cc(s: &str) -> Color {
    if s == "w" { Color::W } else { Color::B }
}

#[test]
fn logic_a_identical() {
    kramnik::fixes::set_all(false);
    let roots = Roots::from_env();
    unsafe { iq_common::test_support::scratch_home("kramnik_logic_a") };
    let gpu = || true;
    let no_maia = |v: Vec<Personality>| -> Vec<Personality> { v.into_iter().filter(|p| !p.name.starts_with("Maia") && !p.net_name.starts_with("Maia")).collect() };
    let roster_py = no_maia(roster(&roots, &gpu));
    let pool_py = pool_from(roster_py.clone());
    let mut all = indexmap::IndexMap::new();
    for p in roster_own().into_iter().chain(specialists()).chain(pool_py.clone()) {
        all.insert(p.name.clone(), p);
    }
    for p in no_maia(leela_roster(&roots, &gpu)) {
        all.insert(p.name.clone(), p);
    }
    let mut t = Tally { n: 0, bad: vec![] };
    let dir = std::env::temp_dir().join(format!("kramnik_logic_a_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for r in records() {
        let kind = r["t"].as_str().unwrap();
        match kind {
            "ladder" => {
                let x = r["rating"].as_f64().unwrap();
                let (n, noise) = level_for(x);
                let (a, b) = noise_for(x);
                t.check("level_for", &r["level_for"], &json!([n, noise]));
                t.check("noise_for", &r["noise_for"], &json!([a, b]));
                t.check(&format!("blunder_for({x})"), &r["blunder_for"], &json!(blunder_for(x)));
            }
            "maia" => t.check("maia", &r["rating"], &json!(maia_rating(r["band"].as_i64().unwrap() as i32))),
            "names" => {
                let taken: Vec<String> = r["taken"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect();
                let got = contest_names(r["n"].as_u64().unwrap() as usize, &taken, r["seed"].as_u64().unwrap() as u128);
                t.check("names", &r["names"], &json!(got));
            }
            "pool" => {
                let got: Vec<Value> = pool_py.iter().map(|p| json!([p.name, p.rating])).collect();
                t.check("pool", &r["names"], &Value::Array(got));
            }
            "roster" => {
                let got: Vec<Value> = roster_py
                    .iter()
                    .map(|p| json!([p.name, p.rating, p.net, p.net_name, p.style, p.bio]))
                    .collect();
                t.check("roster", &r["names"], &Value::Array(got));
            }
            "p" => {
                let name = r["name"].as_str().unwrap();
                let Some(p) = all.get(name) else {
                    t.check(&format!("missing personality {name}"), &json!(1), &json!(0));
                    continue;
                };
                let (pos, mat) = p.weights();
                let wj = |names: &[&str], w: [(i64, i64); 5]| -> Value {
                    Value::Object(names.iter().enumerate().map(|(i, n)| (n.to_string(), json!([w[i].0, w[i].1]))).collect())
                };
                let opts: Vec<Value> = p.engine_options().iter().map(|(k, v)| json!([k, v])).collect();
                let f = p.style_features();
                let got = json!({"rating": p.rating, "style": p.style, "bio": p.bio,
                    "engine": if p.engine == EngineKind::Fsf { "fsf" } else { "leela" }, "net": p.net,
                    "nodes": p.nodes, "net_name": p.net_name, "randomness": p.randomness, "kansas": p.kansas,
                    "motif": p.motif, "adjust": p.adjust, "reach": p.reach,
                    "weights": [wj(&TERMS, pos), wj(&PIECES, mat)], "opts": opts, "eff": p.effective_rating(),
                    "search_nodes": p.search_nodes(), "total_randomness": p.total_randomness(),
                    "search_noise": p.search_noise(), "blunder_rate": p.blunder_rate(), "style_cost": p.style_cost(),
                    "features": f.to_vec()});
                for (k, v) in got.as_object().unwrap() {
                    t.check(&format!("{name}.{k}"), &r[k], v);
                }
            }
            "chg" => {
                let c = rating::change(r["r"].as_i64().unwrap(), r["opp"].as_i64().unwrap(), r["games"].as_i64().unwrap(),
                    r["score"].as_f64().unwrap(), r["og"].as_i64().unwrap());
                t.check("change", &r["change"], &json!(c));
            }
            "chgs" => {
                let (rr, opp, g, og) = (r["r"].as_i64().unwrap(), r["opp"].as_i64().unwrap(), r["games"].as_i64().unwrap(), r["og"].as_i64().unwrap());
                t.check("changes", &r["changes"], &json!(rating::changes(rr, opp, g, og)));
                t.check("expected", &r["expected"], &json!(rating::expected(rr as f64, opp as f64)));
                t.check("k", &r["k"], &json!(rating::k_factor(og)));
            }
            "profile" => {
                let path = dir.join("profile.json");
                let _ = std::fs::remove_file(&path);
                let mut prof = Profile::new("Player", r["start"].as_i64().unwrap(), Some(path.clone()));
                let mut outs = vec![];
                for (i, st) in r["steps"].as_array().unwrap().iter().enumerate() {
                    let prev = prof.preview(st[1].as_i64().unwrap());
                    let ch = prof.record_at(st[0].as_str().unwrap(), st[1].as_i64().unwrap(), st[2].as_f64().unwrap(),
                        st[3].as_str().unwrap(), st[4].as_i64().unwrap(), st[5].as_str().unwrap(), 1000 + 17 * (i as i64 + 1));
                    outs.push(json!([prev, ch, prof.rating, prof.games, prof.provisional()]));
                }
                t.check("profile out", &r["out"], &Value::Array(outs));
                let text = std::fs::read_to_string(&path).ok();
                t.check("profile text", &r["text"], &json!(text));
                if let Some(l) = Profile::load(Some(&path)) {
                    t.check("profile load", &json!([prof.rating, prof.games, prof.history.len()]), &json!([l.rating, l.games, l.history.len()]));
                }
            }
            "adjourned" => {
                let profile = dir.join("profile.json");
                rating::save_adjourned(&profile, r["state"].as_object().unwrap()).unwrap();
                let text = std::fs::read_to_string(dir.join("adjourned.json")).unwrap();
                t.check("adjourned text", &r["text"], &json!(text));
                t.check("adjourned load", &r["loaded"], &rating::load_adjourned(&profile).unwrap());
                rating::clear_adjourned(&profile);
                t.check("adjourned clear", &r["after_clear"], &json!(rating::load_adjourned(&profile)));
            }
            "clock" => {
                let now = Rc::new(Cell::new(0.0f64));
                let n2 = now.clone();
                let args: Vec<i64> = r["args"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
                let mut clk = Clock::new(r["kind"].as_str().unwrap(), &args, Some(Rc::new(move || n2.get())));
                for (op, out) in r["ops"].as_array().unwrap().iter().zip(r["outs"].as_array().unwrap()) {
                    let arg = &op[1];
                    let res: Value = match op[0].as_str().unwrap() {
                        "adv" => {
                            now.set(now.get() + arg.as_f64().unwrap());
                            Value::Null
                        }
                        "start" => {
                            clk.start(cc(arg.as_str().unwrap()));
                            Value::Null
                        }
                        "stop" => {
                            clk.stop();
                            Value::Null
                        }
                        "moved" => col(clk.moved(cc(arg.as_str().unwrap()))),
                        "flag" => col(clk.check_flag()),
                        "rem" => json!([clk.remaining(Color::W), clk.remaining(Color::B)]),
                        "uci" => match clk.uci() {
                            Some(u) if clk.timed() => json!({"wtime": u.wtime, "btime": u.btime, "winc": u.winc, "binc": u.binc}),
                            _ => Value::Null,
                        },
                        o => panic!("{o}"),
                    };
                    let got = json!([res, [clk.left[0], clk.left[1]], clk.moves, col(clk.running), col(clk.flagged),
                        clock::fmt(clk.remaining(Color::W)), clock::fmt(clk.remaining(Color::B))]);
                    t.check("clock op", out, &got);
                }
            }
            "fmt" => t.check("fmt", &r["text"], &json!(clock::fmt(r["ms"].as_f64()))),
            o => panic!("unknown record {o}"),
        }
    }
    let _ = dumps(&json!(null), None);
    println!("logic_a: {} comparisons, {} mismatches", t.n, t.bad.iter().filter(|s| s.is_empty()).count());
    assert!(t.bad.iter().all(|s| s.is_empty()), "{}", t.bad.join("\n"));
}
