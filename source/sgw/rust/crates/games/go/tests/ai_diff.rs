// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::ai::*;
use go::game::{fnv1a, Game};
use go::query::py_json_dumps;
use go::sgf::{parse_sgf_bytes, Move};
use iq_common::pyrandom::PyRandom;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const NODES: usize = 40;

struct Case {
    game: Game,
    nodes: Vec<usize>,
    final_resp: HashMap<usize, String>,
}

fn rec_files() -> Vec<std::path::PathBuf> {
    let dir = common::tools_dir().join("responses");
    let mut v: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy().to_string();
            n.starts_with("rec_") && n.ends_with(".jsonl")
        })
        .collect();
    v.sort();
    v
}

fn load_games() -> HashMap<String, Case> {
    let mut out = HashMap::new();
    for rf in rec_files() {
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
            let mut final_resp = HashMap::new();
            for e in evs.iter().filter(|e| e["f"] == name.as_str()) {
                let idx = e["node"].as_u64().unwrap() as usize;
                let n = nodes[idx];
                let refine = e["refine"].as_str().map(|s| Move::from_gtp(s, g.tree.next_player(n)).unwrap());
                let mut resp: Value = serde_json::from_str(e["resp"].as_str().unwrap()).unwrap();
                g.tree
                    .set_analysis(n, &mut resp, refine.as_ref(), e["alt"].as_bool().unwrap(), !e["roi"].is_null(), e["partial"].as_bool().unwrap())
                    .unwrap();
                if !e["partial"].as_bool().unwrap() && e["refine"].is_null() && !e["alt"].as_bool().unwrap() && e["roi"].is_null() {
                    final_resp.insert(idx, e["resp"].as_str().unwrap().to_string());
                }
            }
            out.insert(name, Case { game: g, nodes, final_resp });
        }
    }
    out
}

fn fl(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn perturb(g: &mut Game, node: usize, mode: i64, r: &mut PyRandom) {
    let ana = &mut g.tree.nodes[node].analysis;
    let has_pol = ana.policy.as_ref().is_some_and(|p| !p.is_empty());
    if (mode == 1 || mode == 7) && has_pol {
        let pol = ana.policy.as_ref().unwrap().clone();
        ana.policy = Some(
            pol.iter()
                .map(|p| {
                    let x = fl(p);
                    if x > 0.0 { Value::from(x * (r.random() * 2.0)) } else { p.clone() }
                })
                .collect(),
        );
    }
    if mode == 2 && has_pol {
        let pol = ana.policy.as_ref().unwrap().clone();
        let mut np: Vec<Value> = pol.iter().map(|p| { let x = fl(p); if x > 0.0 { Value::from(x * 0.5) } else { p.clone() } }).collect();
        let last = np.len() - 1;
        np[last] = Value::from(0.3 + 0.4 * r.random());
        ana.policy = Some(np);
    }
    if mode == 3 || mode == 7 {
        for m in ana.moves.values_mut() {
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
        if let Some(root) = ana.root.as_mut() {
            let sl = fl(&root["scoreLead"]) + (r.random() - 0.5) * 4.0;
            root.insert("scoreLead".into(), Value::from(sl));
        }
    }
    if mode == 4 {
        ana.moves = Default::default();
    }
    if mode == 5 {
        ana.policy = None;
    }
}

fn stub_answer(resp: &str, seed: u64) -> Option<Value> {
    let mut a: Value = serde_json::from_str(resp).unwrap();
    let mut r2 = PyRandom::new(seed as u128 * 131 + 3);
    if seed % 5 == 0 {
        let mi = a["moveInfos"].as_array_mut().unwrap();
        r2.shuffle(mi);
    }
    let sl = fl(&a["rootInfo"]["scoreLead"]) + (r2.random() - 0.5) * 8.0;
    a["rootInfo"]["scoreLead"] = Value::from(sl);
    let wr = (fl(&a["rootInfo"]["winrate"]) + (r2.random() - 0.5) * 0.3).max(0.0).min(1.0);
    a["rootInfo"]["winrate"] = Value::from(wr);
    let mut hp: Vec<Value> = a["policy"].as_array().unwrap().clone();
    if seed % 7 == 0 {
        hp = hp.iter().map(|x| { let v = fl(x); if v > 0.0 { Value::from(v * (r2.random() * 2.0)) } else { x.clone() } }).collect();
    }
    a["humanPolicy"] = Value::Array(hp);
    match seed % 19 {
        0 => return None,
        1 => a["moveInfos"] = json!([]),
        2 => {
            a.as_object_mut().unwrap().shift_remove("humanPolicy");
        }
        _ => {}
    }
    Some(a)
}

fn variants() -> serde_json::Map<String, Value> {
    let text = std::fs::read_to_string(common::tools_dir().join("golden/ai_settings.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap().as_object().unwrap().clone()
}

fn backend(answer: Option<Value>, last: Rc<RefCell<Option<String>>>) -> InjectedBackend {
    InjectedBackend {
        answer: Box::new(move |req: &ExtraRequest| {
            let extra: serde_json::Map<String, Value> = req.extra_settings.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            *last.borrow_mut() = Some(py_json_dumps(&json!([Value::Object(extra), req.ownership, req.include_policy])));
            match &answer {
                Some(a) => ExtraOutcome::Analysis(a.clone()),
                None => ExtraOutcome::Error("stub failure".into()),
            }
        }),
    }
}

fn thoughts_hash(t: &str) -> String {
    fnv1a(t)
}

#[test]
fn ai_matches_python() {
    let golden = common::golden("ai.jsonl");
    let vars = variants();
    let mut cases = load_games();
    let (mut n_dec, mut n_err, mut n_play, mut n_rank, mut n_resign) = (0, 0, 0, 0, 0);
    let mut shown = 0;
    let mut bad = 0;
    let mut fail = |msg: String| {
        bad += 1;
        if shown < 25 {
            eprintln!("MISMATCH {msg}");
            shown += 1;
        }
    };
    let mut per_strategy: HashMap<String, usize> = HashMap::new();
    for r in &golden {
        match r["t"].as_str().unwrap() {
            "d" => {
                let name = r["g"].as_str().unwrap();
                let case = cases.get_mut(name).unwrap();
                let node = case.nodes[r["n"].as_u64().unwrap() as usize];
                let strat = r["s"].as_str().unwrap();
                let settings = vars[strat][r["v"].as_u64().unwrap() as usize].as_object().unwrap().clone();
                let seed = r["seed"].as_u64().unwrap();
                let pm = r["pm"].as_i64().unwrap();
                let saved = case.game.tree.nodes[node].analysis.clone();
                if pm != 0 {
                    perturb(&mut case.game, node, pm, &mut PyRandom::new(seed as u128 * 31 + 7));
                }
                let last = Rc::new(RefCell::new(None));
                let resp = &case.final_resp[&(r["n"].as_u64().unwrap() as usize)];
                let mut be = backend(stub_answer(resp, seed), last.clone());
                case.game.set_current_node(node).unwrap();
                let mut rng = PyRandom::new(seed as u128);
                let res = generate_move(&mut case.game, strat, &settings, &mut rng, &mut be);
                let next = rng.random();
                case.game.tree.nodes[node].analysis = saved;
                let id = format!("{name} node {} {strat} v{} pm{pm} seed {seed}", r["n"], r["v"]);
                n_dec += 1;
                *per_strategy.entry(strat.to_string()).or_default() += 1;
                if next.to_bits() != fl(&r["rng"]).to_bits() {
                    fail(format!("{id}: rng next {next} vs {}", r["rng"]));
                }
                let rq = last.borrow().clone();
                if rq.as_deref() != r["rq"].as_str() {
                    fail(format!("{id}: request {rq:?} vs {}", r["rq"]));
                }
                let errs: Vec<String> = match &res {
                    Ok(d) => d.errors.clone(),
                    Err(_) => vec![],
                };
                match (&res, r.get("x")) {
                    (Ok(d), None) => {
                        if d.mv.gtp() != r["mv"].as_str().unwrap() {
                            fail(format!("{id}: move {} vs {}", d.mv.gtp(), r["mv"]));
                        }
                        if thoughts_hash(&d.thoughts) != r["h"].as_str().unwrap() || d.thoughts.chars().count() as u64 != r["tl"].as_u64().unwrap() {
                            fail(format!("{id}: thoughts differ:\n rust:   {}\n python: {}", d.thoughts, r.get("th").map(|v| v.to_string()).unwrap_or_default()));
                        }
                        if let Some(t) = r.get("th") {
                            if t.as_str() != Some(d.thoughts.as_str()) {
                                fail(format!("{id}: thoughts text differs"));
                            }
                        }
                        let want: Vec<String> = r["er"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
                        if errs != want {
                            fail(format!("{id}: error log {errs:?} vs {want:?}"));
                        }
                    }
                    (Err(e), Some(x)) => {
                        n_err += 1;
                        if e.to_string() != x.as_str().unwrap() {
                            fail(format!("{id}: exception {e} vs {x}"));
                        }
                    }
                    (Ok(d), Some(x)) => fail(format!("{id}: rust played {} but python raised {x}", d.mv.gtp())),
                    (Err(e), None) => fail(format!("{id}: rust raised {e} but python played {}", r["mv"])),
                }
            }
            "p" => {
                let name = r["g"].as_str().unwrap();
                let case = cases.get_mut(name).unwrap();
                let idx = r["n"].as_u64().unwrap() as usize;
                let node = case.nodes[idx];
                let strat = r["s"].as_str().unwrap();
                let settings = vars[strat][0].as_object().unwrap().clone();
                let seed = r["seed"].as_u64().unwrap();
                let last = Rc::new(RefCell::new(None));
                let mut be = backend(stub_answer(&case.final_resp[&idx], seed), last);
                case.game.set_current_node(node).unwrap();
                let before = case.game.tree.nodes[node].children.len();
                let mut rng = PyRandom::new(seed as u128);
                let res = generate_ai_move(&mut case.game, strat, &settings, &mut rng, &mut be);
                let next = rng.random();
                let after = case.game.tree.nodes[node].children.len();
                let id = format!("play {name} node {idx} {strat}");
                n_play += 1;
                if next.to_bits() != fl(&r["rng"]).to_bits() {
                    fail(format!("{id}: rng next"));
                }
                if r["nc"] != json!([before, after]) {
                    fail(format!("{id}: children {before}->{after} vs {}", r["nc"]));
                }
                match (&res, r.get("x")) {
                    (Ok(Some((d, played))), None) => {
                        if Some(d.mv.gtp().as_str()) != r["mv"].as_str() {
                            fail(format!("{id}: move"));
                        }
                        match (played, r["pl"].as_array()) {
                            (Some(n), Some(pl)) => {
                                let depth = case.game.tree.depth(*n).unwrap() as i64;
                                let th = &case.game.tree.nodes[*n].ai_thoughts;
                                let h = if th.is_empty() { String::new() } else { fnv1a(th) };
                                let mv = case.game.tree.single_move(*n).unwrap().unwrap().gtp();
                                if pl[0].as_i64() != Some(depth) || pl[1].as_str() != Some(h.as_str()) || pl[2].as_str() != Some(mv.as_str()) {
                                    fail(format!("{id}: played node {pl:?} vs {depth} {h} {mv}"));
                                }
                                if r["cur"].as_bool() != Some(case.game.current == *n) {
                                    fail(format!("{id}: current node"));
                                }
                            }
                            (None, None) => {}
                            _ => fail(format!("{id}: played-node presence")),
                        }
                    }
                    (Err(_), Some(_)) => n_err += 1,
                    (a, b) => fail(format!("{id}: result {:?} vs {:?}", a.as_ref().map(|o| o.is_some()), b)),
                }
                case.game.set_current_node(node).unwrap();
            }
            "r" => {
                let st = r["st"].as_object().unwrap().clone();
                let got = ai_rank_estimation(r["s"].as_str().unwrap(), &st);
                n_rank += 1;
                match (got, r.get("x")) {
                    (Ok(v), None) => {
                        if v.to_bits() != fl(&r["v"]).to_bits() && !(v.is_nan() && r["v"].is_null()) {
                            fail(format!("rank {} {st:?}: {v} vs {}", r["s"], r["v"]));
                        }
                    }
                    (Err(e), Some(x)) => {
                        if e.to_string() != x.as_str().unwrap() {
                            fail(format!("rank {}: {e} vs {x}", r["s"]));
                        }
                    }
                    (a, b) => fail(format!("rank {} {st:?}: {a:?} vs {b:?}", r["s"])),
                }
            }
            "rs" => {
                let name = r["g"].as_str().unwrap();
                let res = resign_row(name);
                n_resign += 1;
                match (res, r.get("skip")) {
                    (Some(s), None) => {
                        if s != r["res"].as_str().unwrap() {
                            let first = s.chars().zip(r["res"].as_str().unwrap().chars()).position(|(a, b)| a != b);
                            fail(format!("resign {name}: differs at char {first:?}"));
                        }
                    }
                    (None, Some(_)) => {}
                    (a, b) => fail(format!("resign {name}: skip mismatch {:?} {b:?}", a.is_some())),
                }
            }
            t => panic!("row type {t}"),
        }
    }
    let mut ps: Vec<_> = per_strategy.into_iter().collect();
    ps.sort();
    eprintln!("ai: {n_dec} decisions ({n_err} exceptions incl. play rows), {n_play} played moves, {n_rank} rank estimates, {n_resign} resign games, {bad} mismatches");
    eprintln!("per strategy: {ps:?}");
    assert_eq!(bad, 0, "{bad} mismatches");
}

fn zlib_crc(name: &str) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for b in name.bytes() {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn resign_row(name: &str) -> Option<String> {
    let bytes = std::fs::read(common::tools_dir().join("corpus").join(name)).ok()?;
    let tree = parse_sgf_bytes(&bytes).ok()?;
    let mut game = Game::new(tree).ok()?;
    let mut line = vec![0usize];
    while let Some(&c) = game.tree.nodes[*line.last().unwrap()].children.first() {
        line.push(c);
    }
    let mut r = PyRandom::new(zlib_crc(name) as u128);
    let c = r.randint(5, 6.max(line.len() as i64));
    let loser = *r.choice(&['B', 'W']);
    for (k, &n) in line.iter().enumerate() {
        if r.random() < 0.05 {
            continue;
        }
        let (wr, sl);
        if k as i64 >= c && r.random() < 0.9 {
            if loser == 'B' {
                wr = r.random() * 0.05;
                sl = -(10.0 + r.random() * 30.0);
            } else {
                wr = 1.0 - r.random() * 0.05;
                sl = 10.0 + r.random() * 30.0;
            }
        } else {
            wr = 0.2 + 0.6 * r.random();
            sl = (r.random() - 0.5) * 20.0;
        }
        let root = json!({"winrate": wr, "scoreLead": sl, "visits": 10});
        game.tree.nodes[n].analysis.root = Some(root.as_object().unwrap().clone());
    }
    let mut res = String::new();
    for (k, &n) in line.iter().enumerate() {
        let a = ai_should_resign(&game, Some(n), false).ok()?;
        let b = ai_should_resign(&game, Some(n), k % 5 == 0).ok()?;
        game.current = n;
        let c2 = ai_should_resign(&game, None, false).ok()?;
        for x in [a, b, c2, position_hopeless(&game.tree, n, go::sgf::Colour::B), position_hopeless(&game.tree, n, go::sgf::Colour::W)] {
            res.push(if x { '1' } else { '0' });
        }
    }
    Some(res)
}
