// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::line_purpose::{accept, lines, looks_like_move, position_text, region, render, request, Candidate};
use go::sgf::{Colour, Move};
use serde_json::json;

fn st(gtp: &str, c: Colour) -> Move {
    Move::from_gtp(gtp, c).unwrap()
}

fn cand(pv: &[&str], lead: f64) -> Candidate {
    Candidate { pv: pv.iter().map(|s| s.to_string()).collect(), score_lead: lead }
}

#[test]
fn facts_and_computed_descriptions_of_katagos_lines() {
    let stones = vec![st("E5", Colour::W), st("D5", Colour::B), st("F5", Colour::B), st("E6", Colour::B), st("J9", Colour::W)];
    let cands = vec![cand(&["E4", "C3"], 5.0), cand(&["H9", "J8"], 2.0), cand(&["pass"], -1.0), cand(&["A1"], 0.0)];
    let ls = lines((9, 9), &stones, Colour::B, Some(3.0), &cands);
    assert_eq!(ls.len(), 3, "at most three lines");
    assert_eq!(ls[0].moves, vec!["B E4", "W C3"]);
    assert_eq!(ls[0].score, "B+5.0");
    assert!(ls[0].brief.facts[0].contains("Black plays E4 in the centre, capturing one stone"), "{:?}", ls[0].brief.facts);
    assert!(ls[0].computed.starts_with("Black starts in the centre at E4, capturing one stone."), "{}", ls[0].computed);
    assert!(ls[0].brief.facts.iter().any(|f| f.contains("now Black is ahead by about three points; after this line Black is ahead by about five points")), "{:?}", ls[0].brief.facts);
    assert!(ls[1].brief.facts[0].contains("Black plays H9 in the upper right corner, putting one white stone in atari"), "{:?}", ls[1].brief.facts);
    assert!(ls[1].computed.contains("No stones are captured."), "{}", ls[1].computed);
    assert_eq!(ls[2].computed, "Black starts by passing. No stones are captured. The score estimate after it: W+1.0.");
    let cut = lines((9, 9), &stones, Colour::B, None, &[cand(&["C3", "C3"], 1.0)]);
    assert_eq!(cut[0].moves, vec!["B C3"]);
    assert_eq!(region(0, 0, 19, 19), "the lower left corner");
    assert_eq!(region(9, 9, 19, 19), "the centre");
    assert_eq!(region(9, 18, 19, 19), "the upper side");
    let r = request(&position_text((9, 9), Colour::B, 6, (0, 0)), &ls);
    assert!(r.prompt.contains("Game: Go.") && r.prompt.contains("Line 1: B E4 W C3"), "{}", r.prompt);
    assert!(r.prompt.contains("9x9 board, Black to play, move 6."), "{}", r.prompt);
}

#[test]
fn a_models_description_passes_only_within_its_line() {
    let stones = vec![st("E5", Colour::W), st("D5", Colour::B), st("F5", Colour::B), st("E6", Colour::B)];
    let ls = lines((9, 9), &stones, Colour::B, Some(3.0), &[cand(&["E4", "C3"], 5.0), cand(&["C7"], 2.0)]);
    let ans = json!({"lines": [
        {"line": 1, "purpose": "Black captures the white stone with e4, and White answers in the lower left at C3."},
        {"line": 2, "purpose": "Black should play D4 here."}
    ]});
    let got = accept(&ans, &ls);
    assert!(got[0].as_deref().is_some_and(|t| t.starts_with("Black captures the white stone")), "{got:?}");
    assert_eq!(got[1], None);
    let shown = render(&ls, &got);
    assert!(shown.starts_with("Line 1 (B+5.0): B E4 W C3\nBlack captures"), "{shown}");
    assert!(shown.contains("Line 2 (B+2.0): B C7\nBlack starts in the upper left corner at C7. No stones are captured.") && shown.contains("(computed)"), "{shown}");
    for w in ["D4", "q16", "T19", "a1"] {
        assert!(looks_like_move(w), "{w}");
    }
    for w in ["I5", "Z3", "the", "B", "U2", "16"] {
        assert!(!looks_like_move(w), "{w}");
    }
}
