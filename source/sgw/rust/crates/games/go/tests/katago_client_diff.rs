// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::analysis::*;
use go::game::{fnv1a, Game};
use go::katago::*;
use go::query::{py_json_dumps, EngineConfig, QueryOptions};
use go::sgf::{parse_sgf_bytes, Move};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn temp_file(tag: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("go_client_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_file(&p);
    p
}

fn analysis_hash(g: &Game, n: usize) -> String {
    let a = &g.tree.node(n).analysis;
    let opt = |v: &Option<Vec<Value>>| v.clone().map(Value::Array).unwrap_or(Value::Null);
    let mut m = serde_json::Map::new();
    m.insert("moves".into(), Value::Object(a.moves.clone()));
    m.insert("root".into(), a.root.clone().map(Value::Object).unwrap_or(Value::Null));
    m.insert("ownership".into(), opt(&a.ownership));
    m.insert("policy".into(), opt(&a.policy));
    m.insert("completed".into(), json!(a.completed));
    fnv1a(&py_json_dumps(&Value::Object(m)))
}

fn cfg(max_visits: i64, fast: i64) -> EngineConfig {
    EngineConfig { max_visits, fast_visits: Some(fast), max_time: 8.0, wide_root_noise: 0.04, enable_ownership: true, base_priority: 0 }
}

#[test]
fn scripted_session_matches_python() {
    let golden = std::fs::read_to_string(common::tools_dir().join("golden/client_session.json")).unwrap();
    let want: Value = serde_json::from_str(&golden).unwrap();
    let stdin_log = temp_file("fake_stdin");
    let fake = common::tools_dir().join("fake_katago.py");
    let command = KataGoCommand::custom(&format!("exec python3 {} {}", fake.display(), stdin_log.display()));
    let engine = KataGoEngine::new(command, cfg(50, 5)).unwrap();
    let mut g = Game::new(parse_sgf_bytes(&common::corpus_bytes("repo/tests_data_ogs.sgf")).unwrap()).unwrap();
    let nodes: Vec<usize> = g.tree.nodes_in_tree().into_iter().take(8).collect();
    let mut events: Vec<String> = vec![];

    let mut collect = |engine: &KataGoEngine, g: &mut Game, events: &mut Vec<String>| {
        for e in engine.poll_events() {
            match &e {
                Event::Analysis { id, pending, analysis, partial } => {
                    e.apply(&mut g.tree).unwrap();
                    let i = nodes.iter().position(|n| Some(*n) == pending.node).unwrap();
                    let visits = analysis["rootInfo"]["visits"].as_i64().unwrap();
                    events.push(format!("{i}|{id}|{}|{visits}", if *partial { "True" } else { "False" }));
                }
                Event::QueryError { id, pending, error } => {
                    let i = nodes.iter().position(|n| Some(*n) == pending.node).unwrap();
                    events.push(format!("{i}|ERR|{id}|{}", error["error"].as_str().unwrap()));
                }
                _ => {}
            }
        }
    };
    let pause = || std::thread::sleep(Duration::from_millis(500));
    let mut request = |g: &mut Game, events: &mut Vec<String>, i: usize, f: &dyn Fn(&mut QueryOptions, &Game)| {
        let mut o = QueryOptions { priority: 100, report_every: Some(json!(1)), ..Default::default() };
        f(&mut o, g);
        engine.request_analysis(&mut g.tree, nodes[i], &o).unwrap();
        pause();
        collect(&engine, g, events);
    };
    let none = |_: &mut QueryOptions, _: &Game| {};
    let ponder = |o: &mut QueryOptions, _: &Game| o.ponder = true;
    request(&mut g, &mut events, 0, &none);
    request(&mut g, &mut events, 5, &none);
    request(&mut g, &mut events, 6, &none);
    request(&mut g, &mut events, 3, &ponder);
    request(&mut g, &mut events, 3, &ponder);
    request(&mut g, &mut events, 4, &ponder);
    engine.stop_pondering();
    pause();
    request(&mut g, &mut events, 2, &none);
    request(&mut g, &mut events, 7, &ponder);
    engine.terminate_queries(None);
    pause();
    engine.on_new_game();
    request(&mut g, &mut events, 1, &none);
    engine.restart().unwrap();
    pause();
    request(&mut g, &mut events, 2, &none);
    let n2 = nodes[2];
    request(&mut g, &mut events, 2, &|o, g| o.next_move = Some(Move::new(Some((3, 3)), g.tree.next_player(n2))));
    request(&mut g, &mut events, 0, &|o, _| o.find_alternatives = true);
    request(&mut g, &mut events, 1, &|o, _| o.analyze_fast = true);
    pause();
    collect(&engine, &mut g, &mut events);

    let stats = json!({
        "queries": engine.outstanding_queries(),
        "idle": engine.is_idle(),
        "ponder": engine.has_ponder_query(),
        "counter": engine.query_counter(),
        "base_priority": engine.base_priority(),
        "generation": engine.query_generation(),
        "visits_requested": nodes.iter().map(|&n| g.tree.node(n).analysis_visits_requested).collect::<Vec<_>>(),
        "ana": nodes.iter().map(|&n| analysis_hash(&g, n)).collect::<Vec<_>>(),
    });
    engine.shutdown();
    let stdin = std::fs::read_to_string(&stdin_log).unwrap();
    let _ = std::fs::remove_file(&stdin_log);

    let mut mism = 0;
    if stdin != want["stdin"].as_str().unwrap() {
        mism += 1;
        let (a, b): (Vec<&str>, Vec<&str>) = (stdin.lines().collect(), want["stdin"].as_str().unwrap().lines().collect());
        for (i, (x, y)) in a.iter().zip(&b).enumerate() {
            if x != y {
                eprintln!("MISMATCH stdin line {i}:\n rust:   {x}\n python: {y}");
                break;
            }
        }
        eprintln!("stdin lines: rust {} python {}", a.len(), b.len());
    }
    if json!(events) != want["events"] {
        mism += 1;
        eprintln!("MISMATCH events\n rust:   {events:?}\n python: {}", want["events"]);
    }
    if stats != want["stats"] {
        mism += 1;
        eprintln!("MISMATCH stats\n rust:   {stats}\n python: {}", want["stats"]);
    }
    eprintln!("client session: {} stdin lines, {} events, 3 comparisons, {mism} mismatches", stdin.lines().count(), events.len());
    assert_eq!(mism, 0);
}

#[test]
fn recorded_sessions_send_what_python_sent() {
    use std::collections::HashMap;
    let (mut total_lines, mut mism) = (0, 0);
    for rf in ["rec_a", "rec_b", "rec_c"] {
        let dir = common::tools_dir().join("responses");
        let evs: Vec<Value> = std::fs::read_to_string(dir.join(format!("{rf}.jsonl"))).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let want = std::fs::read_to_string(dir.join(format!("{rf}.stdin"))).unwrap();
        let log = temp_file(rf);
        let engine = KataGoEngine::new(KataGoCommand::custom(&format!("exec cat >> {}", log.display())), cfg(12, 5)).unwrap();
        let mut names: Vec<String> = vec![];
        let mut by_key: HashMap<(String, u64, String), Vec<&Value>> = HashMap::new();
        for e in &evs {
            let f = e["f"].as_str().unwrap().to_string();
            if !names.contains(&f) {
                names.push(f.clone());
            }
            by_key.entry((f, e["node"].as_u64().unwrap(), e["variant"].as_str().unwrap().to_string())).or_default().push(e);
        }
        for name in names {
            let mut g = Game::new(parse_sgf_bytes(&common::corpus_bytes(&name)).unwrap()).unwrap();
            let nodes: Vec<usize> = g.tree.nodes_in_tree().into_iter().take(40).collect();
            let mut run = |g: &mut Game, i: usize, variant: &str| {
                let n = nodes[i];
                let mut o = QueryOptions { priority: 100, report_every: Some(json!(1)), ..Default::default() };
                match variant {
                    "fast" => o.analyze_fast = true,
                    "region" => o.region_of_interest = Some([1, 6, 2, 7]),
                    "refine" => o.next_move = Some(Move::new(Some((3, 3)), g.tree.next_player(n))),
                    "alt" => o.find_alternatives = true,
                    _ => {}
                }
                engine.request_analysis(&mut g.tree, n, &o).unwrap();
                for e in by_key.get(&(name.clone(), i as u64, variant.to_string())).into_iter().flatten() {
                    let mut resp: Value = serde_json::from_str(e["resp"].as_str().unwrap()).unwrap();
                    let refine = e["refine"].as_str().map(|s| Move::from_gtp(s, g.tree.next_player(n)).unwrap());
                    g.tree.set_analysis(n, &mut resp, refine.as_ref(), e["alt"].as_bool().unwrap(), !e["roi"].is_null(), e["partial"].as_bool().unwrap()).unwrap();
                }
            };
            for i in 0..nodes.len() {
                run(&mut g, i, "default");
            }
            for i in 0..nodes.len() {
                match i % 5 {
                    1 => run(&mut g, i, "fast"),
                    2 => run(&mut g, i, "region"),
                    3 => run(&mut g, i, "refine"),
                    4 => run(&mut g, i, "alt"),
                    _ => {}
                }
            }
        }
        let t0 = Instant::now();
        while !engine.write_queue_empty() && t0.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(50));
        }
        std::thread::sleep(Duration::from_millis(300));
        engine.shutdown();
        let got = std::fs::read_to_string(&log).unwrap();
        let _ = std::fs::remove_file(&log);
        total_lines += want.lines().count();
        if got != want {
            mism += 1;
            let (a, b): (Vec<&str>, Vec<&str>) = (got.lines().collect(), want.lines().collect());
            for (i, (x, y)) in a.iter().zip(&b).enumerate() {
                if x != y {
                    eprintln!("MISMATCH {rf} line {i}:\n rust:   {x}\n python: {y}");
                    break;
                }
            }
            eprintln!("{rf}: lines rust {} python {}", a.len(), b.len());
        }
    }
    eprintln!("recorded sessions: 3 sessions, {total_lines} query lines compared byte for byte, {mism} mismatches");
    assert_eq!(mism, 0);
}

fn katago_paths() -> Option<(String, String, String, Option<String>)> {
    let base = "/home/user/sgw/THU";
    let exe = format!("{base}/katago-cpu/katago");
    let model = format!("{base}/katago/main_model.bin.gz");
    let cfgf = format!("{base}/katago/analysis_example.cfg");
    let human = format!("{base}/katago/b18c384nbt-humanv0.bin.gz");
    if std::path::Path::new(&exe).exists() && std::path::Path::new(&model).exists() && std::path::Path::new(&cfgf).exists() {
        Some((exe, model, cfgf, std::path::Path::new(&human).exists().then_some(human)))
    } else {
        None
    }
}

fn wait_until(engine: &KataGoEngine, g: &mut Game, secs: u64, mut done: impl FnMut(&Game, &[Event]) -> bool) -> Vec<Event> {
    let t0 = Instant::now();
    let mut all = vec![];
    while t0.elapsed() < Duration::from_secs(secs) {
        if let Some(e) = engine.recv_event(Duration::from_millis(200)) {
            e.apply(&mut g.tree).unwrap();
            all.push(e);
            if done(g, &all) {
                break;
            }
        }
    }
    all
}

#[test]
fn real_katago_end_to_end() {
    let Some((exe, model, cfgsrc, human)) = katago_paths() else {
        eprintln!("SKIP: KataGo CPU build not found");
        return;
    };
    let dir = std::env::temp_dir().join(format!("go_katago_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let cfgtxt = std::fs::read_to_string(&cfgsrc).unwrap().replace("logDir = analysis_logs", &format!("logDir = {}/logs", dir.display()));
    std::fs::write(dir.join("analysis.cfg"), cfgtxt).unwrap();
    let command = KataGoCommand::local(&exe, &model, &dir.join("analysis.cfg").to_string_lossy(), human.as_deref(), &dir.join("home").to_string_lossy());
    assert_eq!(command.argv[1], "analysis");
    let engine = KataGoEngine::new(command, cfg(8, 4)).unwrap();
    let games = ["repo/tests_data_ogs.sgf", "repo/tests_data_panda1.sgf", "synth/synth000.sgf"];
    let mut results = 0;
    for name in games {
        let mut g = Game::new(parse_sgf_bytes(&common::corpus_bytes(name)).unwrap()).unwrap();
        let nodes: Vec<usize> = g.tree.nodes_in_tree().into_iter().take(6).collect();
        for &n in &nodes {
            let o = QueryOptions { priority: 100, ..Default::default() };
            assert!(engine.request_analysis(&mut g.tree, n, &o).unwrap());
        }
        let ns = nodes.clone();
        let evs = wait_until(&engine, &mut g, 240, |g, _| ns.iter().all(|&n| g.tree.analysis_complete(n)));
        for &n in &nodes {
            assert!(g.tree.analysis_complete(n), "{name}: node {n} not analysed; events: {}", evs.len());
            let cands = g.tree.candidate_moves(n).unwrap();
            assert!(!cands.is_empty());
            assert!(g.tree.root_visits(n) >= 1);
            let comment = g.tree.comment(n, &CommentOpts { sgf: true, interactive: false, ..Default::default() }, None).unwrap();
            assert!(!comment.is_empty());
            let kt = g.tree.analysis_dumps(n, 0).unwrap();
            let before = g.tree.node(n).analysis.clone();
            g.tree.nodes[n].analysis_from_sgf = Some(kt.to_vec());
            g.tree.clear_analysis(n);
            assert!(g.tree.load_analysis(n));
            let mut stripped = before.moves.clone();
            for d in stripped.values_mut() {
                d.as_object_mut().unwrap().shift_remove("ownership");
            }
            assert_eq!(g.tree.node(n).analysis.moves, stripped);
            g.tree.nodes[n].analysis = before;
            results += 1;
        }
        assert!(evs.iter().any(|e| matches!(e, Event::Analysis { partial: true, .. })) || evs.len() >= nodes.len());
        assert!(engine.is_idle(), "{name}: engine not idle after all results");
    }
    let mut g = Game::new(parse_sgf_bytes(&common::corpus_bytes("repo/tests_data_ogs.sgf")).unwrap()).unwrap();
    let n = g.tree.nodes_in_tree()[3];
    engine.request_analysis(&mut g.tree, n, &QueryOptions { ponder: true, ..Default::default() }).unwrap();
    let evs = wait_until(&engine, &mut g, 60, |_, e| e.iter().filter(|x| matches!(x, Event::Analysis { partial: true, .. })).count() >= 2);
    assert!(evs.iter().filter(|x| matches!(x, Event::Analysis { partial: true, .. })).count() >= 2, "no ponder results");
    assert!(engine.has_ponder_query());
    engine.stop_pondering();
    assert!(!engine.has_ponder_query());
    std::thread::sleep(Duration::from_millis(1500));
    let _ = engine.poll_events();
    let o = QueryOptions { next_move: Some(Move::new(Some((0, 0)), g.tree.next_player(n))), ..Default::default() };
    let occupied = g.tree.moves(g.tree.nodes_from_root(n)[1]).unwrap()[0];
    let o2 = QueryOptions { next_move: Some(Move::new(occupied.coords, g.tree.next_player(n))), ..o };
    engine.request_analysis(&mut g.tree, n, &o2).unwrap();
    let evs = wait_until(&engine, &mut g, 60, |_, e| e.iter().any(|x| matches!(x, Event::QueryError { .. })));
    assert!(evs.iter().any(|x| matches!(x, Event::QueryError { error, .. } if error["error"].as_str().unwrap().contains("Illegal move"))));
    engine.restart().unwrap();
    g.tree.clear_analysis(n);
    engine.request_analysis(&mut g.tree, n, &QueryOptions::default()).unwrap();
    wait_until(&engine, &mut g, 240, |g, _| g.tree.analysis_complete(n));
    assert!(g.tree.analysis_complete(n), "no answer after restart");
    assert!(!engine.stderr_tail().is_empty(), "stderr reader saw nothing");
    assert!(engine.check_alive());
    engine.shutdown();
    assert!(!engine.check_alive());
    let _ = std::fs::remove_dir_all(&dir);
    eprintln!("real KataGo: 3 games, {results} nodes analysed, ponder/terminate/error/restart ok");
}
