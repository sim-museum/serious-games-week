// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use kramnik::kansas::Moment;
use kramnik::postgame as P;
use kramnik::rating::Profile;
use kramnik::{Color, Mode};
use serde_json::{Value, json};

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn ints(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap() as i32).collect()
}

fn col(s: &str) -> Color {
    if s == "w" { Color::W } else { Color::B }
}

#[test]
fn postgame_identical() {
    kramnik::fixes::set_all(false);
    unsafe { std::env::set_var("TZ", "UTC") };
    let people: Vec<(String, i64)> = [("Ada", 1100), ("Bo", 1300), ("Cy", 1450), ("Di", 1500), ("Ed", 1500), ("Flo", 1650), ("Gus", 1900), ("Hal", 2300), ("Ida", 950)].iter().map(|(n, r)| (n.to_string(), *r)).collect();
    let (mut n, mut bad) = (0usize, vec![]);
    let mut chk = |bad: &mut Vec<String>, what: &str, py: &Value, rs: Value| {
        n += 1;
        if !num_eq(py, &rs) {
            bad.push(format!("{what}: python {py} rust {rs}"));
        }
    };
    for r in records("postgame.jsonl") {
        match r["t"].as_str().unwrap() {
            "chart" => {
                let (ev, sans) = (ints(&r["evals"]), strs(&r["sans"]));
                let (w, h) = (r["w"].as_i64().unwrap() as i32, r["h"].as_i64().unwrap() as i32);
                let pts: Vec<Value> = ev.iter().enumerate().map(|(i, &v)| { let p = P::chart_pt(w, h, ev.len(), i, v); json!([p.0, p.1]) }).collect();
                chk(&mut bad, "chart points", &r["pts"], Value::Array(pts));
                let desc: Vec<Value> = (0..ev.len()).map(|i| json!(P::describe_eval(&ev, &sans, i))).collect();
                chk(&mut bad, "chart describe", &r["desc"], Value::Array(desc));
                let hov: Vec<Value> = r["hover"].as_array().unwrap().iter().map(|x| json!([x[0], P::chart_hover_index(x[0].as_f64().unwrap(), w, ev.len())])).collect();
                chk(&mut bad, "chart hover", &r["hover"], Value::Array(hov));
            }
            "show" => {
                let (ev, sans) = (ints(&r["evals"]), strs(&r["sans"]));
                let s = P::show(&ev, r["result"].as_f64().unwrap(), &sans, "Wanda", "Bruno", &people, r["current"].as_str().unwrap(), r["my"].as_i64().unwrap(), col(r["human"].as_str().unwrap()), r["line"].as_str().unwrap());
                chk(&mut bad, "show head", &r["head"], json!(s.head));
                chk(&mut bad, "show kind", &r["kind"], json!(s.kind));
                chk(&mut bad, "show suggested", &r["suggested"], json!(s.suggested.map(|i| people[i].0.clone())));
                chk(&mut bad, "show button", &r["button"], json!([s.suggest_button, s.suggest_button.is_some()]));
            }
            "kansas" => {
                let ms: Vec<Moment> = r["moments"].as_array().unwrap().iter().map(|m| Moment::from_json(m).unwrap()).collect();
                let human = r["human"].as_str().map(col);
                let mode = match r["mode"].as_str().unwrap() { "ai" => Mode::Ai, "human" => Mode::Human, "net" => Mode::Net, _ => Mode::SelfPlay };
                chk(&mut bad, "kansas head", &r["head"], json!(P::kansas_head(&ms)));
                let items: Vec<Value> = P::moment_rows(&ms, human, "Wanda", "Bruno").iter().map(|x| json!([x.text, x.ply])).collect();
                chk(&mut bad, "kansas items", &r["items"], Value::Array(items));
                chk(&mut bad, "kansas shown", &r["shown"], json!(!ms.is_empty()));
                let cnt = if ms.is_empty() { 0 } else { P::practice_for(&ms, human, mode).len() };
                let txt = P::practice_button(cnt);
                chk(&mut bad, "kansas practise", &r["practise"], json!([txt, txt.is_some()]));
            }
            "rating" => {
                let mut p = Profile::new(r["name"].as_str().unwrap(), r["rating"].as_i64().unwrap(), Some(std::env::temp_dir().join("kr-unused-profile.json")));
                p.games = r["games"].as_i64().unwrap();
                p.history = r["history"].as_array().unwrap().clone();
                chk(&mut bad, "rating header", &r["header"], json!(P::rating_header(&p)));
                let pts = P::rating_points(&p);
                chk(&mut bad, "rating points", &r["points"], json!(pts));
                chk(&mut bad, "rating rows", &r["cells"], json!(P::rating_rows(&p.history)));
                let c = r["chart"].as_array().unwrap();
                if !c.is_empty() {
                    let (w, h) = (c[0].as_i64().unwrap() as i32, c[1].as_i64().unwrap() as i32);
                    let got: Vec<Value> = pts.iter().enumerate().map(|(i, &v)| { let q = P::rating_chart_pt(&pts, w, h, i, v); json!([q.0, q.1]) }).collect();
                    chk(&mut bad, "rating chart", &Value::Array(c[2..].to_vec()), Value::Array(got));
                }
            }
            "progress" => {
                for x in r["v"].as_array().unwrap() {
                    chk(&mut bad, "progress text", &x[2], json!(P::analysing_text(x[0].as_u64().unwrap() as usize, x[1].as_u64().unwrap() as usize)));
                }
            }
            t => panic!("{t}"),
        }
    }
    println!("postgame: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:#?}", bad.len(), &bad[..bad.len().min(4)]);
}
