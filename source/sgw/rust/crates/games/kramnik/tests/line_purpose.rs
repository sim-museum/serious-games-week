// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::line_purpose::{accept, lines, looks_like_move, position_text, render, request};
use kramnik::{from_fen, START_FEN};
use serde_json::json;

fn l(pv: &str, cp: i32) -> (Vec<String>, i32, Option<i32>) {
    (pv.split(' ').map(String::from).collect(), cp, None)
}

#[test]
fn facts_and_computed_descriptions_of_the_engines_lines() {
    let (b, turn, ep, _, _) = from_fen(START_FEN).unwrap();
    let found = vec![l("e2e4 e7e5 g1f3 b8c6", 30), l("d2d4 d7d5 c2c4 d5c4", 20), l("h1h2", -50), l("a2a3", 0)];
    let ls = lines(&b, turn, ep, 1, &found);
    assert_eq!(ls.len(), 3, "at most three lines");
    assert_eq!(ls[0].texts, vec!["1. e4", "e5", "2. Nf3", "Nc6"]);
    assert_eq!(ls[0].score, "+0.30");
    assert!(ls[0].brief.facts[2].contains("White's knight goes from g1 to f3"), "{:?}", ls[0].brief.facts);
    assert!(ls[0].computed.starts_with("White starts with a pawn move to e4 in the centre."), "{}", ls[0].computed);
    assert!(ls[1].brief.facts[3].contains("Black's pawn on d5 takes the white pawn on c4"), "{:?}", ls[1].brief.facts);
    assert!(ls[1].computed.contains("Black has gained material worth one pawn"), "{}", ls[1].computed);
    assert!(ls[2].brief.facts[0].contains("removes its own pawn on h2 (a self-capture"), "{:?}", ls[2].brief.facts);
    assert!(ls[2].computed.starts_with("White starts with a self-capture"), "{}", ls[2].computed);
    assert_eq!(ls[2].score, "-0.50");
    let cut = lines(&b, turn, ep, 1, &[l("e2e4 e2e4", 10)]);
    assert_eq!(cut[0].texts, vec!["1. e4"]);
    let (b2, t2, ep2, _, _) = from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b - e3 0 1").unwrap();
    let ls2 = lines(&b2, t2, ep2, 2, &[l("e7e5", 25)]);
    assert_eq!((ls2[0].texts[0].as_str(), ls2[0].score.as_str()), ("1... e5", "-0.25"));
    let r = request(&position_text(&b, turn, 1), &ls);
    assert!(r.prompt.contains("Line 1: 1. e4 e5 2. Nf3 Nc6"), "{}", r.prompt);
    assert!(r.prompt.contains("White to move, move 1."), "{}", r.prompt);
    assert!(r.prompt.contains("- Move 1, 1. e4: White's pawn goes from e2 to e4."), "{}", r.prompt);
    assert!(r.system.as_deref().unwrap().contains("do not name any move or square that is not in that line"));
}

#[test]
fn a_models_description_passes_only_within_its_line() {
    let (b, turn, ep, _, _) = from_fen(START_FEN).unwrap();
    let ls = lines(&b, turn, ep, 1, &[l("e2e4 e7e5 g1f3 b8c6", 30), l("d2d4 d7d5", 20), l("c2c4", 10)]);
    let ans = json!({"lines": [
        {"line": 1, "purpose": "White takes space with e4 and brings the knight to f3 to attack the pawn on e5."},
        {"line": 2, "purpose": "White plays d4 and then Nc3."},
        {"line": 3, "purpose": "This is the best line for White."},
        {"line": 9, "purpose": "No such line."}
    ]});
    let got = accept(&ans, &ls);
    assert_eq!(got[0].as_deref(), Some("White takes space with e4 and brings the knight to f3 to attack the pawn on e5."));
    assert_eq!(got[1], None, "Nc3 is not in the line");
    assert_eq!(got[2], None, "judging");
    let shown = render(&ls, &got);
    assert!(shown.starts_with("Line 1 (+0.30): 1. e4 e5 2. Nf3 Nc6\nWhite takes space"), "{shown}");
    assert!(shown.contains("Line 2 (+0.20): 1. d4 d5\nWhite starts with a pawn move to d4 in the centre."), "{shown}");
    assert!(shown.contains("(computed)"), "{shown}");
    assert!(!render(&ls, &[None, None, None]).contains("(computed)"));
    for w in ["e4", "Nf3", "exd5", "Qxe5+", "e8=Q", "O-O", "Nbd7", "h1"] {
        assert!(looks_like_move(w), "{w}");
    }
    for w in ["the", "knight", "a", "move", "12", "Bb"] {
        assert!(!looks_like_move(w), "{w}");
    }
}
