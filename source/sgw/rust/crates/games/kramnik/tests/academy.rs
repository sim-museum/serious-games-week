// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use kramnik::academy as A;
use kramnik::kansas::Moment;
use kramnik::lessons::{Exercise, lessons};
use kramnik::rating::Profile;
use kramnik::rules::*;
use kramnik::{from_fen, to_fen};
use serde_json::{Map, Value, json};
use std::path::PathBuf;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("KRAMNIK_HOME").unwrap())
}

fn wipe() {
    for e in std::fs::read_dir(home()).unwrap() {
        std::fs::remove_file(e.unwrap().path()).unwrap();
    }
}

fn files() -> Value {
    let mut m = Map::new();
    for name in ["academy.json", "puzzle_ratings.json", "profile.json"] {
        if let Ok(t) = std::fs::read_to_string(home().join(name)) {
            m.insert(name.into(), json!(t));
        }
    }
    Value::Object(m)
}

fn ex_of(v: &Value) -> Exercise {
    Exercise {
        fen: v["fen"].as_str().unwrap().into(),
        prompt: v["prompt"].as_str().unwrap().into(),
        solutions: v["solutions"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect(),
        explain: v["explain"].as_str().unwrap().into(),
        source: v["source"].as_str().unwrap_or("").into(),
        quiz: v["quiz"].as_bool().unwrap(),
    }
}

fn snap(v: &A::ExerciseView) -> Value {
    json!({
        "sel": v.selected, "nt": v.targets.len(), "solved": v.solved, "tries": v.tries, "fb": v.feedback, "counter": v.counter,
        "prompt": v.prompt, "orient": v.orient.ch().to_string(),
        "fen": to_fen(&v.board, Color::W, None, 0, 1).split(' ').next().unwrap(),
        "last": v.last.map(|m| json!([m.frm, m.to])),
    })
}

fn sol_clicks(ex: &Exercise) -> Vec<usize> {
    let (b, turn, ep, ..) = from_fen(&ex.fen).unwrap();
    let m = kramnik::kansas_core::find(&b, turn, ep, &ex.solutions[0]).unwrap();
    vec![m.frm as usize, m.to as usize]
}

fn bad_if(bad: &mut Vec<String>, n: &mut usize, what: &str, py: &Value, rs: &Value) {
    *n += 1;
    if !num_eq(py, rs) {
        let (a, b) = (py.to_string(), rs.to_string());
        let at = a.chars().zip(b.chars()).position(|(x, y)| x != y).unwrap_or(0);
        let ctx = |s: &str| s.chars().skip(at.saturating_sub(40)).take(120).collect::<String>();
        bad.push(format!("{what}: python ...{}... rust ...{}...", ctx(&a), ctx(&b)));
    }
}

#[test]
fn academy_identical() {
    kramnik::fixes::set_all(false);
    let dir = std::env::temp_dir().join(format!("kr-acad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    unsafe { std::env::set_var("KRAMNIK_HOME", &dir) };
    let (mut n, mut bad) = (0usize, vec![]);
    for r in records("academy.jsonl") {
        match r["t"].as_str().unwrap() {
            "lessons" => {
                let rs = Value::Array(lessons().iter().map(|l| l.to_json()).collect());
                bad_if(&mut bad, &mut n, "lessons", &r["lessons"], &rs);
            }
            "puzzles" => {
                let raw: Value = serde_json::from_str(include_str!("../data/puzzles.json")).unwrap();
                let ps = A::load_puzzles();
                bad_if(&mut bad, &mut n, "puzzles count", &r["n"], &json!(ps.len()));
                bad_if(&mut bad, &mut n, "puzzles sha", &r["h"], &json!(sha(&raw)));
                let ratings: Vec<Value> = ps.iter().map(|p| json!([p.id, A::puzzle_rating(p, &Map::new())])).collect();
                bad_if(&mut bad, &mut n, "puzzle ratings", &r["ratings"], &Value::Array(ratings));
            }
            "puzzle_k" => {
                let v: Vec<Value> = r["v"].as_array().unwrap().iter().map(|p| json!([p[0], A::puzzle_k(p[0].as_i64().unwrap())])).collect();
                bad_if(&mut bad, &mut n, "puzzle_k", &r["v"], &Value::Array(v));
            }
            "record" => {
                let adj = r["adj"].as_object().unwrap().clone();
                for c in r["cases"].as_array().unwrap() {
                    let p = A::Puzzle { id: c[0]["id"].as_i64().unwrap(), fen: c[0]["fen"].as_str().unwrap().into(), solution: vec![], kind: String::new(), motif: None, explain: String::new(), rating: c[0]["rating"].as_i64().unwrap() };
                    bad_if(&mut bad, &mut n, "puzzle_rating(adj)", &c[1], &json!(A::puzzle_rating(&p, &adj)));
                }
            }
            "view" => {
                let ex = ex_of(&r["ex"]);
                let mut v = A::ExerciseView::new();
                v.load(&ex, r["counter"].as_str().unwrap());
                let (mut snaps, mut fin) = (vec![snap(&v)], vec![]);
                for a in r["actions"].as_array().unwrap() {
                    let f = if a[0] == "click" { v.on_square(a[1].as_u64().unwrap() as usize) } else { v.reveal() };
                    if let Some(first) = f {
                        fin.push(json!(first));
                    }
                    snaps.push(snap(&v));
                }
                let got = json!([snaps, fin]);
                n += 1;
                if sha(&got) != r["h"].as_str().unwrap() {
                    let which = r.get("full").map(|f| f[0].as_array().unwrap().iter().zip(&snaps).position(|(a, b)| !num_eq(a, b)));
                    bad.push(format!("view {} {}: first differing snapshot {which:?}", r["name"], r["seq"]));
                }
            }
            "academy" => {
                wipe();
                let mut a = A::Academy::new();
                let mut t = r["trace"].as_array().unwrap().iter();
                let first = t.next().unwrap();
                let items = json!(a.list_items());
                bad_if(&mut bad, &mut n, "academy items", &first["items"], &items);
                bad_if(&mut bad, &mut n, "academy first", &json!([first["index"], first["prev"], first["next"], first["counter"]]), &json!([a.index, a.prev_enabled, a.next_enabled, a.view.counter]));
                for (row, step) in t.by_ref().take(lessons().len()).enumerate() {
                    if row > 0 {
                        a.open_lesson(row);
                    }
                    let l = &lessons()[row];
                    bad_if(&mut bad, &mut n, "academy row head", &json!([step["play"], step["play_visible"], step["counter"], step["prev"], step["next"]]), &json!([a.play_button, a.play_visible, a.view.counter, a.prev_enabled, a.next_enabled]));
                    a.go(-5);
                    let lo = json!([a.index, a.prev_enabled, a.next_enabled]);
                    a.go(99);
                    let hi = json!([a.index, a.prev_enabled, a.next_enabled]);
                    a.go(0);
                    bad_if(&mut bad, &mut n, "academy go bounds", &json!([step["go_lo"], step["go_hi"]]), &json!([lo, hi]));
                    let mut fb = vec![];
                    for (i, ex) in l.exercises.iter().enumerate() {
                        a.go(i as i64);
                        if row == 2 && i == 0 {
                            a.reveal();
                        } else {
                            for sq in sol_clicks(ex) {
                                a.on_square(sq);
                            }
                        }
                        fb.push(json!([a.view.solved, a.view.feedback, a.index]));
                    }
                    bad_if(&mut bad, &mut n, "academy feedback", &step["fb"], &Value::Array(fb));
                    bad_if(&mut bad, &mut n, "academy items after", &step["items"], &json!(a.list_items()));
                    bad_if(&mut bad, &mut n, "academy files", &step["files"], &files());
                }
                let reopened = t.next().unwrap();
                let a2 = A::Academy::new();
                bad_if(&mut bad, &mut n, "academy reopened", &reopened["items"], &json!(a2.list_items()));
                let mut a3 = A::Academy::new();
                let html: Vec<Value> = (0..lessons().len()).map(|row| { let (h, p) = a3.open_lesson(row).unwrap(); json!([h, p]) }).collect();
                bad_if(&mut bad, &mut n, "lesson html", &r["lesson_html"], &Value::Array(html));
            }
            "profile" => {
                wipe();
                let mut p = Profile::new("Pat", 1710, None);
                p.path = home().join("profile.json");
                p.save().unwrap();
                bad_if(&mut bad, &mut n, "profile file", &r["files"], &files());
            }
            "puzzle_window" => {
                let trace = r["trace"].as_array().unwrap();
                let mut w = A::PuzzleSession::new(11);
                let cur = |w: &A::PuzzleSession| w.current.as_ref().unwrap().id;
                bad_if(&mut bad, &mut n, "puzzle start", &json!([trace[0]["rating"], trace[0]["head"], trace[0]["counter"], trace[0]["specialist"], trace[0]["play"], trace[0]["cur"]]), &json!([w.rating, w.head, w.view.counter, w.specialist, w.play_button, cur(&w)]));
                for step in &trace[1..46] {
                    let p = w.current.clone().unwrap();
                    let ex = Exercise::new(&p.fen, A::puzzle_text(&p.kind), p.solution.clone(), &p.explain);
                    let (b, turn, ep, ..) = from_fen(&ex.fen).unwrap();
                    let wrong = legal_moves(&b, turn, ep).into_iter().find(|m| !ex.solutions.contains(&kramnik::uci_of(m))).unwrap();
                    let how = ["right", "wrong", "show"][step["i"].as_u64().unwrap() as usize % 3];
                    match how {
                        "right" => {
                            for sq in sol_clicks(&ex) {
                                w.on_square(sq);
                            }
                        }
                        "wrong" => {
                            w.on_square(wrong.frm as usize);
                            w.on_square(wrong.to as usize);
                            w.reveal();
                        }
                        _ => w.reveal(),
                    }
                    let sorted = |s: &std::collections::BTreeSet<i64>| json!(s.iter().collect::<Vec<_>>());
                    bad_if(&mut bad, &mut n, "puzzle step", &json!([step["id"], step["rating"], step["head"], step["solved"], step["files"], step["seen"], step["solved_ids"]]), &json!([p.id, w.rating, w.head, w.view.solved, files(), sorted(&w.seen), sorted(&w.solved_ids)]));
                    w.next_puzzle();
                    bad_if(&mut bad, &mut n, "puzzle next", &json!([step["next_id"], step["counter"], step["specialist"], step["play"], step["head2"]]), &json!([cur(&w), w.view.counter, w.specialist, w.play_button, w.head]));
                }
                let resumed = &trace[46];
                let mut w2 = A::PuzzleSession::new(12);
                bad_if(&mut bad, &mut n, "puzzle resumed", &json!([resumed["rating"], resumed["head"], resumed["cur"], resumed["seen"], resumed["counter"], resumed["adj"]]), &json!([w2.rating, w2.head, cur(&w2), json!(w2.seen.iter().collect::<Vec<_>>()), w2.view.counter, Value::Object(w2.adj.clone())]));
                w2.on_finished(true);
                bad_if(&mut bad, &mut n, "puzzle again", &json!([trace[47]["rating"], trace[47]["files"]]), &json!([w2.rating, files()]));
            }
            "practice" => {
                for c in r["cases"].as_array().unwrap() {
                    let ms: Vec<Moment> = c["moments"].as_array().unwrap().iter().map(|m| Moment::from_json(m).unwrap()).collect();
                    let side = c["side"].as_str().map(|s| if s == "w" { Color::W } else { Color::B });
                    let exs: Vec<Value> = A::practice_exercises(&ms, side).iter().map(|e| e.to_json()).collect();
                    bad_if(&mut bad, &mut n, "practice_exercises", &c["exs"], &Value::Array(exs));
                }
                let ms: Vec<Moment> = r["cases"][2]["moments"].as_array().unwrap().iter().take(2).map(|m| Moment::from_json(m).unwrap()).collect();
                let mut p = A::Practice::new(A::practice_exercises(&ms, None));
                let mut got = vec![];
                for i in [0i64, 1, 5, -3] {
                    p.go(i);
                    got.push(json!([p.index, p.next_enabled, p.view.counter, p.view.prompt]));
                }
                bad_if(&mut bad, &mut n, "practice dialog", &r["practice"], &Value::Array(got));
            }
            "tour_steps" => {
                wipe();
                let steps: Vec<Value> = A::tour_steps(&A::load_puzzles())
                    .iter()
                    .map(|s| match s {
                        A::TourStep::Text(h) => json!(["text", h]),
                        A::TourStep::End(h) => json!(["end", h]),
                        A::TourStep::Ex(e) => json!(["ex", {"fen": e.fen, "prompt": e.prompt, "solutions": e.solutions, "explain": e.explain, "quiz": e.quiz}]),
                    })
                    .collect();
                bad_if(&mut bad, &mut n, "tour steps", &r["steps"], &Value::Array(steps));
            }
            "tour" => {
                let puzzles = A::load_puzzles();
                let page = |t: &A::Tour, p: &A::TourPage| json!({
                    "step": t.step, "head": p.head, "text_hidden": !p.text_visible, "view_hidden": !p.view_visible,
                    "show_hidden": !p.show_visible, "next_hidden": !p.next_visible, "play_hidden": !p.play_visible,
                    "next_enabled": p.next_enabled, "play": "Play Daniel Park now",
                });
                let cur_page = |t: &mut A::Tour| { let i = t.step; t.go(i) };
                let mut tr = r["trace"].as_array().unwrap().iter();
                let mut t = A::Tour::new(&puzzles);
                let p0 = cur_page(&mut t);
                bad_if(&mut bad, &mut n, "tour page 0", tr.next().unwrap(), &page(&t, &p0));
                while t.step < 3 {
                    if let A::TourStep::Ex(ex) = t.steps[t.step].clone() {
                        for sq in sol_clicks(&ex) {
                            t.on_square(sq);
                        }
                        bad_if(&mut bad, &mut n, "tour solved", tr.next().unwrap(), &json!({"solved": t.view.solved, "next_enabled": t.next_enabled, "fb": t.view.feedback}));
                    }
                    let pg = t.go(t.step + 1);
                    bad_if(&mut bad, &mut n, "tour page", tr.next().unwrap(), &page(&t, &pg));
                }
                bad_if(&mut bad, &mut n, "tour files", tr.next().unwrap(), &json!({"files": files()}));
                let mut t2 = A::Tour::new(&puzzles);
                let p = cur_page(&mut t2);
                bad_if(&mut bad, &mut n, "tour resumed page", tr.next().unwrap(), &page(&t2, &p));
                while t2.step < t2.steps.len() - 1 {
                    if matches!(t2.steps[t2.step], A::TourStep::Ex(_)) {
                        t2.reveal();
                        bad_if(&mut bad, &mut n, "tour revealed", tr.next().unwrap(), &json!({"solved": t2.view.solved, "next_enabled": t2.next_enabled, "fb": t2.view.feedback}));
                    }
                    let pg = t2.go(t2.step + 1);
                    bad_if(&mut bad, &mut n, "tour page", tr.next().unwrap(), &page(&t2, &pg));
                }
                bad_if(&mut bad, &mut n, "tour files end", tr.next().unwrap(), &json!({"files": files()}));
                assert_eq!(t2.play(), "Daniel Park");
                bad_if(&mut bad, &mut n, "tour files done", tr.next().unwrap(), &json!({"files": files()}));
                let mut t3 = A::Tour::new(&puzzles);
                let p = cur_page(&mut t3);
                bad_if(&mut bad, &mut n, "tour after done", tr.next().unwrap(), &page(&t3, &p));
            }
            t => panic!("{t}"),
        }
    }
    println!("academy: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:#?}", bad.len(), &bad[..bad.len().min(4)]);
}
