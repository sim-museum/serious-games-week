// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::analysis::Analysis;
use go::game::{fnv1a, Game};
use go::query::py_json_dumps;
use go::report::game_report;
use go::sgf::{parse_sgf_bytes, parse_sgf, Move, SgfWriteOptions};
use iq_common::pyrandom::PyRandom;
use serde_json::Value;

const NODES: usize = 40;
const THRESHOLDS: [&[f64]; 3] = [&[12.0, 6.0, 3.0, 1.5, 0.5, 0.0], &[10.0, 5.0, 2.0, 1.0, 0.5, 0.0], &[8.0, 4.0, 1.0, 0.0]];
const DEPTH_FILTERS: [Option<[f64; 2]>; 4] = [None, Some([0.0, 0.3]), Some([0.02, 0.5]), Some([0.0, 0.1])];

struct Trainer {
    feedback: [bool; 6],
    thresholds: [f64; 6],
    analysis: bool,
    marks: bool,
    show: [bool; 2],
}

fn trainers() -> Vec<Trainer> {
    let t1 = [12.0, 6.0, 3.0, 1.5, 0.5, 0.0];
    let t2 = [10.0, 5.0, 2.0, 1.0, 0.5, 0.0];
    vec![
        Trainer { feedback: [true, true, true, true, false, false], thresholds: t1, analysis: false, marks: false, show: [true, true] },
        Trainer { feedback: [true, true, true, true, false, false], thresholds: t1, analysis: true, marks: false, show: [true, true] },
        Trainer { feedback: [true; 6], thresholds: t1, analysis: true, marks: true, show: [true, true] },
        Trainer { feedback: [false, false, true, true, true, true], thresholds: t2, analysis: false, marks: true, show: [true, false] },
        Trainer { feedback: [true; 6], thresholds: t1, analysis: true, marks: false, show: [false, true] },
    ]
}

fn fl(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn perturb3(a: &mut Analysis, r: &mut PyRandom) {
    for m in a.moves.values_mut() {
        let m = m.as_object_mut().unwrap();
        let sl = fl(&m["scoreLead"]) + (r.random() - 0.5) * 6.0;
        m.insert("scoreLead".into(), Value::from(sl));
        let wr = (fl(&m["winrate"]) + (r.random() - 0.5) * 0.2).max(0.0).min(1.0);
        m.insert("winrate".into(), Value::from(wr));
        m.insert("visits".into(), Value::from((r.random() * 20.0) as i64 + 1));
        if r.random() < 0.1 && m.contains_key("ownership") {
            m.shift_remove("ownership");
        }
    }
    if let Some(root) = a.root.as_mut() {
        let sl = fl(&root["scoreLead"]) + (r.random() - 0.5) * 4.0;
        root.insert("scoreLead".into(), Value::from(sl));
    }
}

fn games_with_analysis() -> Vec<(String, Game, Vec<usize>)> {
    let dir = common::tools_dir().join("responses");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy().to_string();
            n.starts_with("rec_") && n.ends_with(".jsonl")
        })
        .collect();
    files.sort();
    let mut out = vec![];
    for rf in files {
        let evs: Vec<Value> = std::fs::read_to_string(&rf).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let mut names: Vec<String> = vec![];
        for e in &evs {
            let f = e["f"].as_str().unwrap().to_string();
            if !names.contains(&f) {
                names.push(f);
            }
        }
        for name in names {
            let mut g = Game::new(parse_sgf_bytes(&common::corpus_bytes(&name)).unwrap()).unwrap();
            let nodes: Vec<usize> = g.tree.nodes_in_tree().into_iter().take(NODES).collect();
            for e in evs.iter().filter(|e| e["f"] == name.as_str()) {
                let n = nodes[e["node"].as_u64().unwrap() as usize];
                let refine = e["refine"].as_str().map(|s| Move::from_gtp(s, g.tree.next_player(n)).unwrap());
                let mut resp: Value = serde_json::from_str(e["resp"].as_str().unwrap()).unwrap();
                g.tree.set_analysis(n, &mut resp, refine.as_ref(), e["alt"].as_bool().unwrap(), !e["roi"].is_null(), e["partial"].as_bool().unwrap()).unwrap();
            }
            out.push((name, g, nodes));
        }
    }
    let name = "edge/kt_prop.sgf".to_string();
    let mut g = Game::new(parse_sgf_bytes(&common::corpus_bytes(&name)).unwrap()).unwrap();
    let nodes = g.tree.nodes_in_tree();
    for &n in &nodes {
        g.tree.load_analysis(n);
    }
    out.push((name, g, nodes));
    out
}

fn report_text(g: &Game, th: &[f64], df: Option<[f64; 2]>) -> String {
    py_json_dumps(&game_report(g, th, df).unwrap().to_value())
}

#[test]
fn report_and_sgf_match_python() {
    go::sgf::set_python_header(true);
    let golden = common::golden("report.jsonl");
    let mut want = golden.iter();
    let (mut n_rep, mut n_sgf, mut n_rt, mut bad, mut shown) = (0, 0, 0, 0, 0);
    let mut fail = |msg: String| {
        bad += 1;
        if shown < 20 {
            eprintln!("MISMATCH {msg}");
            shown += 1;
        }
    };
    let trainers = trainers();
    for (gi, (name, mut game, nodes)) in games_with_analysis().into_iter().enumerate() {
        for variant in 0..4i64 {
            let mut r = PyRandom::new((gi as i64 * 100 + variant) as u128);
            let saved: Vec<_> = nodes.iter().map(|&n| (game.tree.nodes[n].analysis.clone(), game.tree.nodes[n].note.clone(), game.tree.nodes[n].taken_back)).collect();
            if variant != 0 {
                for &n in &nodes {
                    let node = &mut game.tree.nodes[n];
                    if node.analysis.root.is_some() && !node.analysis.moves.is_empty() {
                        perturb3(&mut node.analysis, &mut r);
                    }
                    if r.random() < 0.12 {
                        node.note = format!("note {variant} ] \\ x\n");
                    }
                }
                if nodes.len() > 5 && variant == 3 {
                    game.tree.nodes[nodes[3]].taken_back = true;
                }
            }
            for ci in 0..3usize {
                game.current = nodes[(nodes.len() - 1).min([0, 12, 39][ci])];
                for (ti, th) in THRESHOLDS.iter().enumerate() {
                    for (di, df) in DEPTH_FILTERS.iter().enumerate() {
                        if (ti + di + ci + variant as usize) % 3 != 0 {
                            continue;
                        }
                        let w = want.next().expect("golden exhausted");
                        let got = report_text(&game, th, *df);
                        n_rep += 1;
                        if w["t"] != "rep" || w["g"] != name.as_str() || w["v"] != variant || w["cur"] != ci || w["th"] != ti || w["df"] != di {
                            fail(format!("row order at {name} v{variant} cur{ci} th{ti} df{di}: {}", w));
                            continue;
                        }
                        if w["r"].as_str().unwrap() != got {
                            fail(format!("{name} v{variant} cur{ci} th{ti} df{di}:\n rust:   {got}\n python: {}", w["r"]));
                        }
                    }
                }
            }
            for (ti, tr) in trainers.iter().enumerate() {
                let opts = SgfWriteOptions {
                    save_comments_player: Some(tr.show),
                    save_comments_class: Some(tr.feedback.to_vec()),
                    eval_thresholds: Some(tr.thresholds.to_vec()),
                    save_analysis: tr.analysis,
                    save_marks: tr.marks,
                    kt_mtime: Some(0),
                };
                let text = game.tree.to_sgf_with(&opts).unwrap();
                let w = want.next().expect("golden exhausted");
                n_sgf += 1;
                if w["t"] != "sgf" || w["g"] != name.as_str() || w["v"] != variant || w["tr"] != ti {
                    fail(format!("sgf row order at {name} v{variant} tr{ti}: {w}"));
                    continue;
                }
                if w["h"].as_str().unwrap() != fnv1a(&text) || w["len"].as_u64().unwrap() != text.chars().count() as u64 || w["kt"].as_u64().unwrap() != text.matches("KT[").count() as u64 {
                    let first = w.get("text").and_then(|t| t.as_str()).map(|t| t.chars().zip(text.chars()).position(|(a, b)| a != b));
                    fail(format!("{name} v{variant} tr{ti}: written SGF differs (len {} vs {}, first diff {first:?})", text.chars().count(), w["len"]));
                }
                if let Some(t) = w.get("text").and_then(|t| t.as_str()) {
                    if t != text {
                        fail(format!("{name} v{variant} tr{ti}: SGF text differs"));
                    }
                }
                if tr.analysis && variant < 2 {
                    let w = want.next().expect("golden exhausted");
                    n_rt += 1;
                    let mut g2 = Game::new(parse_sgf(&text).unwrap()).unwrap();
                    let n2 = g2.tree.nodes_in_tree();
                    for &n in &n2 {
                        g2.tree.load_analysis(n);
                    }
                    g2.current = n2[(n2.len() - 1).min(12)];
                    let got = report_text(&g2, THRESHOLDS[0], None);
                    let an = n2.iter().filter(|&&n| g2.tree.analysis_exists(n)).count();
                    if w["t"] != "rt" || w["r"].as_str().unwrap() != got || w["an"].as_u64().unwrap() != an as u64 {
                        fail(format!("{name} v{variant} tr{ti}: round trip differs ({an} analysed vs {}):\n rust:   {got}\n python: {}", w["an"], w["r"]));
                    }
                }
            }
            for (&n, (a, note, tb)) in nodes.iter().zip(saved) {
                let node = &mut game.tree.nodes[n];
                node.analysis = a;
                node.note = note;
                node.taken_back = tb;
            }
        }
    }
    assert!(want.next().is_none(), "golden has more rows");
    eprintln!("report: {n_rep} reports, {n_sgf} written SGFs, {n_rt} round trips, {bad} mismatches");
    assert_eq!(bad, 0);
}
