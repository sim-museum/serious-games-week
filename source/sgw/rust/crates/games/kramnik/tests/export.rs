// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::analysis::MATE;
use kramnik::export::{native_pgn, standard_pgn};
use kramnik::summary::{build_facts, Meta, PosSearch};

fn ps(eval: i32, best: &str, pv: &[&str]) -> PosSearch {
    PosSearch { eval, best: Some(best.into()), pv: pv.iter().map(|s| s.to_string()).collect() }
}

fn facts() -> kramnik::summary::Facts {
    let moves: Vec<String> = "g1e2 e7e5 e2g3 d7d5 g3e4 a8a7 e4f6".split(' ').map(String::from).collect();
    let s = vec![
        ps(30, "g1f3", &["g1f3"]),
        ps(25, "e7e5", &["e7e5"]),
        ps(30, "e2c3", &["e2c3", "b8c6"]),
        ps(-150, "d7d5", &["d7d5"]),
        ps(40, "h1h2", &["h1h2", "a8a7"]),
        ps(-200, "a8a7", &["a8a7"]),
        ps(-180, "e4f6", &["e4f6"]),
        ps(-170, "e8e7", &["e8e7"]),
    ];
    let meta = Meta { white: "Ann".into(), black: "Ben".into(), result: "0-1".into(), site: "local".into(), date: "2026.12.07".into() };
    build_facts(&meta, &moves, &s, &[], 1000).unwrap()
}

#[test]
fn standard_pgn_is_split_at_self_captures() {
    let f = facts();
    let p = standard_pgn(&f);
    let flat = p.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(p.matches("[Event ").count(), 3, "{p}");
    assert_eq!(p.matches("[SetUp \"1\"]").count(), 2, "{p}");
    assert_eq!(p.matches("[FEN ").count(), 2);
    assert!(!p.contains("[Variant"), "no variant tag");
    assert!(!p.contains("Fairy") && !p.contains("Stockfish"), "plain names");
    assert!(flat.contains("a self-capture (legal only in Kramnik Chess)"));
    assert!(flat.contains("(2. Nec3 Nc6"), "{p}");
    assert!(flat.contains("Better (contains a self-capture"), "{p}");
    assert!(!flat.contains("(3. Rxh2"), "the self-capture line is not a variation");
    assert!(flat.contains("Ne4?"), "{p}");
    assert!(flat.contains("[%eval -1.50]"), "{p}");
    let outside: String = {
        let mut depth = 0;
        p.chars().filter(|c| { if *c == '{' { depth += 1; } let keep = depth == 0; if *c == '}' { depth -= 1; } keep }).collect()
    };
    assert!(!outside.contains("Nxe2") && !outside.contains("Rxa7"), "{outside}");
    let mut in_tags = true;
    for l in p.lines() {
        if l.is_empty() { in_tags = false; continue; }
        if l.starts_with("[Event") { in_tags = true; }
        if !in_tags { assert!(!l.starts_with('['), "{l}"); assert!(l.chars().count() <= 80); }
    }
    assert!(p.trim_end().ends_with("0-1"));
    let _ = MATE;
}

#[test]
fn native_pgn_names_the_writer_and_no_engine() {
    let mut f = facts();
    let n = native_pgn(&f);
    assert!(!n.contains("Fairy-Stockfish"), "{n}");
    assert!(n.contains("[Annotator \"Kramnik Chess analysis engine\"]"));
    assert!(!n.contains("[Variant "), "{n}");
    f.coach = Some(kramnik::coach_notes::CoachNotes { level: "club".into(), notes: vec![], summary: None });
    f.writer = Some("local model".into());
    assert!(native_pgn(&f).contains("notes written by the local model"));
    assert!(standard_pgn(&f).contains("notes written by the local model"));
}
