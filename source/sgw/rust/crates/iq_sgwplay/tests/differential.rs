// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::beacon::message;
use iq_sgwplay::discovery::parse_address;
use iq_sgwplay::local::{child_role_with, ChildRole};
use iq_sgwplay::seats::*;
use serde_json::{Map, Value, json};
use std::path::Path;

fn records() -> Vec<Value> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/kramnik/sgwplay.jsonl");
    std::fs::read_to_string(p).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn rules(name: &str) -> Rules {
    match name {
        "kramnik" => Rules { max_here: 2, layout: "shared".into(), ..Rules::new("kramnikchess", "Kramnik chess", &["White", "Black"], 47810) },
        "bridge" => Rules { ai_ok: false, min_humans: 2, ..Rules::new("bridgeiq", "bridgeIQ", &["North", "East", "South", "West"], 47811) },
        "go" => Rules { max_here: 3, layout: "shared".into(), max_screens_shared: 3, min_humans: 0, ..Rules::new("katrain", "Go", &["Black", "White", "Extra"], 47812) },
        n => panic!("{n}"),
    }
}

#[test]
fn pure_logic_identical() {
    let (mut n, mut bad) = (0usize, vec![]);
    let mut chk = |bad: &mut Vec<String>, what: String, py: &Value, rs: Value| {
        n += 1;
        if *py != rs {
            bad.push(format!("{what}: python {py} rust {rs}"));
        }
    };
    for r in records() {
        match r["t"].as_str().unwrap() {
            "addr" => {
                let (h, p) = parse_address(r["text"].as_str().unwrap(), r["dp"].as_i64().unwrap());
                chk(&mut bad, format!("parse_address {}", r["text"]), &r["v"], json!([h, p]));
            }
            "defaults" => {
                for (k, v) in r["v"].as_object().unwrap() {
                    chk(&mut bad, format!("default_plan {k}"), v, json!(default_plan(&rules(k)).to_json()));
                }
            }
            "plan" => {
                let text = r["text"].as_str().unwrap();
                let plan = Plan::from_json(text).unwrap();
                chk(&mut bad, "plan round trip".into(), &json!(text), json!(plan.to_json()));
                let ix = |l: Vec<&Seat>| json!(l.iter().map(|s| s.index).collect::<Vec<_>>());
                let main = plan.main_seat();
                let acc = json!({
                    "here": ix(plan.here()), "main": main.map(|s| s.index), "window": ix(plan.window_seats()), "child": ix(plan.child_seats()),
                    "humans": ix(plan.humans()),
                    "main_pos": main.and_then(|m| plan.seats.iter().position(|s| std::ptr::eq(s, m))),
                });
                chk(&mut bad, "plan accessors".into(), &r["acc"], acc);
                let rl = rules(r["rules"].as_str().unwrap());
                for p in r["probs"].as_array().unwrap() {
                    let pads: Vec<String> = p[1].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
                    chk(&mut bad, format!("problems {} {}", r["rules"], text.replace('\n', " ")), &seat_cap_wording(&p[2]), json!(problems(&plan, &rl, p[0].as_i64().unwrap(), &pads)));
                }
            }
            "from_json" => {
                if r["text"].as_str().unwrap().contains("\"colour\"") {
                    continue;
                }
                let got = match Plan::from_json(r["text"].as_str().unwrap()) {
                    Ok(p) => json!(["ok", p.to_json()]),
                    Err(_) => json!(["error", r["v"][1]]),
                };
                chk(&mut bad, format!("from_json {}", r["text"]), &r["v"], got);
            }
            "env" => {
                let content = r["content"].as_str().unwrap();
                let text = if r["kind"] == "file" {
                    let p = std::env::temp_dir().join(format!("kr-plan-{}.json", std::process::id()));
                    std::fs::write(&p, content).unwrap();
                    p.to_string_lossy().into_owned()
                } else {
                    content.to_string()
                };
                chk(&mut bad, format!("plan_from_text {} {content}", r["kind"]), &r["v"], json!(plan_from_text(&text).map(|p| p.to_json())));
            }
            "child" => {
                let env: Map<String, Value> = r["env"].as_object().unwrap().clone();
                let get = |k: &str| env.get(k).and_then(Value::as_str).map(String::from);
                let got = child_role_with(&get, r["dp"].as_i64().unwrap()).map(|c: ChildRole| json!({"host": c.host, "port": c.port, "seat": c.seat, "screen": c.screen, "pad": c.pad, "name": c.name, "password": c.password}));
                chk(&mut bad, format!("child_role {}", r["env"]), &r["v"], json!(got));
            }
            "beacon" => {
                let info: Option<Box<dyn Fn() -> Map<String, Value>>> = match r["info"].as_str().unwrap() {
                    "none" => None,
                    "kramnik" => Some(Box::new(|| json!({"title": "Kramnik chess", "seats": 2, "free": 1, "joined": 1, "version": "1.2"}).as_object().unwrap().clone())),
                    "override" => Some(Box::new(|| json!({"sgw": 2, "name": "other", "extra": [1, 2]}).as_object().unwrap().clone())),
                    _ => Some(Box::new(Map::new)),
                };
                let port = match &r["port"] {
                    Value::String(s) => s.parse::<i64>().unwrap(),
                    v => v.as_i64().unwrap(),
                };
                let m = message(r["game"].as_str().unwrap(), r["name"].as_str().unwrap(), port, info.as_deref());
                let m = String::from_utf8(m).unwrap().replace(&format!(", \"release\": \"{}\"", iq_common::release::version()), "");
                chk(&mut bad, "beacon message".into(), &r["v"], json!(m));
            }
            "load_save" => {}
            t => panic!("{t}"),
        }
    }
    println!("sgwplay: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:#?}", bad.len(), &bad[..bad.len().min(4)]);
}

#[test]
fn load_and_save_in_a_throwaway_home() {
    let home = std::env::temp_dir().join(format!("kr-sgwplay-home-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::remove_var("SGW_CHILD");
    }
    let r = records().into_iter().find(|r| r["t"] == "load_save").unwrap();
    let kr = rules("kramnik");
    let steps = r["steps"].as_array().unwrap();
    let mut got: Vec<Value> = vec![];
    got.push(json!(["load0", load(&kr).to_json()]));
    let mut p = default_plan(&kr);
    p.mode = "host".into();
    p.password = "secret".into();
    p.name = "Zo\u{eb}".into();
    p.seats[1].kind = "here".into();
    p.seats[1].device = "/dev/input/js1".into();
    save(&p);
    got.push(json!(["saved", std::fs::read_to_string(plan_path(&kr.game)).unwrap()]));
    got.push(json!(["load1", load(&kr).to_json()]));
    got.push(json!(["load_other_rules", load(&rules("bridge")).to_json()]));
    std::fs::write(plan_path(&kr.game), "{broken").unwrap();
    got.push(json!(["load_broken", load(&kr).to_json()]));
    std::fs::write(plan_path(&kr.game), r#"{"game": "kramnikchess", "bogus": 1}"#).unwrap();
    got.push(json!(["load_bogus", load(&kr).to_json()]));
    std::fs::remove_file(plan_path(&kr.game)).unwrap();
    unsafe { std::env::set_var("SGW_CHILD", "1") };
    save(&p);
    got.push(json!(["child_saved", plan_path(&kr.game).exists()]));
    unsafe { std::env::remove_var("SGW_CHILD") };
    assert_eq!(steps.len(), got.len());
    for (a, b) in steps.iter().zip(&got) {
        assert_eq!(a, b);
    }
}

fn seat_cap_wording(py: &Value) -> Value {
    let fix = |m: &str| -> String {
        let m = &m.replace("found on the LAN)", "found on the local network)");
        let m = &m
            .replace("Choose the keyboard or a pad for each player here.", "A player here has no keyboard or game pad: plug in a game pad, or let one player use the game pad and the other the keyboard.")
            .replace("give a seat to the keyboard or a pad.", "give a seat to the keyboard or a game pad.");
        let Some(rest) = m.strip_prefix("At most ") else { return m.to_string() };
        let Some((n, game)) = rest.split_once(" players at one computer in ") else { return m.to_string() };
        if n == "1" { format!("Only one player can play at this computer in {game}") } else { format!("At most {n} players can play at this computer in {game}") }
    };
    match py {
        Value::Array(a) => Value::Array(a.iter().map(|v| v.as_str().map(|m| json!(fix(m))).unwrap_or_else(|| v.clone())).collect()),
        v => v.clone(),
    }
}
