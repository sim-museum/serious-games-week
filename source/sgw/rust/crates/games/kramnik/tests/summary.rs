// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::kansas::{self, RuleSwitch};
use kramnik::summary::*;
use kramnik::uci_engine::EngineEnv;
use serde_json::Value;

fn ps(eval: i32, best: Option<&str>, pv: &[&str]) -> PosSearch {
    PosSearch { eval, best: best.map(String::from), pv: pv.iter().map(|s| s.to_string()).collect() }
}

#[test]
fn class_thresholds() {
    assert_eq!(classify_move(0, -300, true, false), (300, "blunder", false));
    assert_eq!(classify_move(0, -299, true, false).1, "mistake");
    assert_eq!(classify_move(0, -100, true, false).1, "mistake");
    assert_eq!(classify_move(0, -99, true, false).1, "inaccuracy");
    assert_eq!(classify_move(0, -50, true, false).1, "inaccuracy");
    assert_eq!(classify_move(0, -49, true, false).1, "good");
    assert_eq!(classify_move(0, 300, false, false).1, "blunder");
    assert_eq!(classify_move(0, -300, false, false), (0, "good", false));
    assert_eq!(classify_move(0, -400, true, true).1, "best");
    assert_eq!(classify_move(-100, 50, true, false), (0, "good", false));
}

#[test]
fn decided_positions_lose_nothing() {
    assert_eq!(classify_move(1200, 1100, true, false), (0, "good", true));
    assert_eq!(classify_move(9990, 9995, false, false), (0, "good", true));
    assert_eq!(classify_move(1100, 500, true, false).0, 500);
    let (loss, class, decided) = classify_move(1500, -1500, true, false);
    assert_eq!((loss, class, decided), (2000, "blunder", false));
}

#[test]
fn phases() {
    assert_eq!(phase(62, 1), "opening");
    assert_eq!(phase(50, 10), "opening");
    assert_eq!(phase(50, 11), "middlegame");
    assert_eq!(phase(49, 5), "middlegame");
    assert_eq!(phase(27, 30), "middlegame");
    assert_eq!(phase(26, 30), "endgame");
    assert_eq!(phase(0, 2), "endgame");
    let b = kramnik::rules::init_board();
    assert_eq!(piece_material(&b), 62);
    assert_eq!(material_balance(&b), 0);
}

#[test]
fn eval_text() {
    assert_eq!(fmt_eval(35), "+0.35");
    assert_eq!(fmt_eval(-120), "-1.20");
    assert_eq!(fmt_eval(0), "+0.00");
    assert_eq!(fmt_eval(9997), "+M3");
    assert_eq!(fmt_eval(-9998), "-M2");
}

fn fake_game() -> (Meta, Vec<String>, Vec<PosSearch>) {
    let moves: Vec<String> = "e2e4 e7e5 d1h5 b8c6 h5e5".split(' ').map(String::from).collect();
    let searches = vec![
        ps(30, Some("e2e4"), &["e2e4", "e7e5"]),
        ps(25, Some("e7e5"), &["e7e5"]),
        ps(30, Some("g1f3"), &["g1f3", "b8c6", "f1c4"]),
        ps(-20, Some("b8c6"), &["b8c6"]),
        ps(40, Some("g1f3"), &["g1f3", "g8f6"]),
        ps(-500, Some("c6e5"), &["c6e5"]),
    ];
    let meta = Meta { white: "Ann".into(), black: "Ben".into(), result: "*".into(), site: "test".into(), date: "2026.12.01".into() };
    (meta, moves, searches)
}

#[test]
fn facts_and_pgn_format() {
    let (meta, moves, searches) = fake_game();
    let f = build_facts(&meta, &moves, &searches, &[], 1234).unwrap();
    assert_eq!(f.plies, 5);
    assert_eq!(f.moves[0].class, "best");
    assert_eq!(f.moves[0].san, "e4");
    assert_eq!(f.moves[0].phase, "opening");
    assert_eq!(f.moves[2].class, "inaccuracy");
    assert_eq!(f.moves[2].recommended.as_ref().unwrap().line_san, vec!["Nf3", "Nc6", "Bc4"]);
    let last = &f.moves[4];
    assert_eq!((last.class.as_str(), last.loss), ("blunder", 540));
    assert!(last.themes.contains(&"capture".to_string()));
    assert_eq!(last.material_swing, 1);
    assert_eq!(f.white_counts.blunders, 1);
    assert_eq!(f.white_counts.inaccuracies, 1);
    assert_eq!(f.black_counts.moves, 2);
    assert_eq!(f.turning_points.len(), 1);
    assert_eq!(f.turning_points[0].ply, 5);
    assert!(last.turning_point);

    let pgn = annotated_pgn(&f);
    assert!(pgn.starts_with("[Event \"Kramnik Chess Variant\"]\n"));
    assert!(pgn.contains("[White \"Ann\"]\n"));
    assert!(pgn.contains("[PlyCount \"5\"]"));
    let flat = pgn.replace('\n', " ");
    assert!(flat.contains("{ Engine summary (Kramnik Chess analysis engine, 1234 nodes per position). White: 1 blunder, 0 mistakes, 1 inaccuracy, 1 best of 3 moves."), "{pgn}");
    assert!(flat.contains("2. Qh5?! { [%eval -0.20] } (2. Nf3 Nc6 3. Bc4 { [%eval +0.30] }) 2... Nc6 { [%eval +0.40] } 3. Qxe5+?? { [%eval -5.00] }"), "{pgn}");
    assert!(!flat.contains("it lost") && !flat.contains("Better was"), "{pgn}");
    assert!(pgn.trim_end().ends_with(" *") || pgn.trim_end().ends_with("\n*"));
    assert!(pgn.lines().all(|l| l.chars().count() <= 80 || l.starts_with('[')));
    assert_eq!(pgn, annotated_pgn(&build_facts(&meta, &moves, &searches, &[], 1234).unwrap()));
    let v: Value = serde_json::from_str(&facts_json(&f)).unwrap();
    assert_eq!(v["moves"].as_array().unwrap().len(), 5);
    assert_eq!(v["moves"][4]["class"], "blunder");
    assert!(flat.contains("2... Nc6"));
}

#[test]
fn one_search_per_position() {
    let (meta, moves, mut searches) = fake_game();
    searches.pop();
    assert!(build_facts(&meta, &moves, &searches, &[], 1).is_err());
}

const GAMES: [&str; 3] = ["game_a", "game_b", "game_c"];
const NODES: u32 = 50000;

fn corpus_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/kramnik/summary_corpus")
}

fn game_moves(name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(corpus_dir().join(format!("{name}.moves.json"))).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    v.as_array().unwrap().iter().map(|u| u.as_str().unwrap().to_string()).collect()
}

fn produce(env: &EngineEnv, name: &str, moves: &[String]) -> (String, String) {
    let meta = Meta { white: "Corpus White".into(), black: "Corpus Black".into(), result: "*".into(), site: name.into(), date: "????.??.??".into() };
    let mut rs = RuleSwitch::new(&env.binary, &env.variants, kramnik::postgame::KANSAS_NODES, &env.extra_env).unwrap();
    let ms = kansas::moments_from_start(moves, &mut rs).unwrap().unwrap();
    rs.close();
    let f = summarize(env, &meta, moves, &ms, NODES).unwrap();
    (annotated_pgn(&f), facts_json(&f))
}

#[test]
fn frozen_corpus_is_byte_identical_and_deterministic() {
    let env = EngineEnv::from_env();
    if !env.available() {
        eprintln!("real engine not available; skipped");
        return;
    }
    let regen = std::env::var("KRAMNIK_SUMMARY_REGEN").map_or(false, |v| v == "1");
    let dir = corpus_dir();
    for name in GAMES {
        let moves = game_moves(name);
        let (pgn, json) = produce(&env, name, &moves);
        let (pgn2, json2) = produce(&env, name, &moves);
        assert_eq!(pgn, pgn2, "{name}: PGN differs between two runs");
        assert_eq!(json, json2, "{name}: JSON differs between two runs");
        let (pp, jp) = (dir.join(format!("{name}.pgn")), dir.join(format!("{name}.json")));
        if regen {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&pp, &pgn).unwrap();
            std::fs::write(&jp, &json).unwrap();
            continue;
        }
        assert_eq!(pgn, std::fs::read_to_string(&pp).unwrap(), "{name}: PGN differs from the frozen corpus");
        assert_eq!(json, std::fs::read_to_string(&jp).unwrap(), "{name}: JSON differs from the frozen corpus");
    }
}
