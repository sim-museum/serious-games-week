// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::academy as A;
use kramnik::kansas::Moment;
use kramnik::kansas_core::{find, is_self_capture};
use kramnik::lessons::lessons;
use kramnik::personalities::{roster_own, specialists};
use kramnik::{START_FEN, from_fen};
use serde_json::json;

#[test]
fn every_exercise_is_legal_and_every_opponent_exists() {
    let mut people = roster_own();
    people.extend(specialists());
    for l in lessons() {
        let p = people.iter().find(|p| p.name == l.opponent).unwrap_or_else(|| panic!("{} missing", l.opponent));
        assert!(p.kansas > 0, "{}", l.opponent);
        assert!(!l.exercises.is_empty(), "{}", l.key);
        for ex in &l.exercises {
            let (b, turn, ep, ..) = from_fen(&ex.fen).unwrap();
            for u in &ex.solutions {
                assert!(find(&b, turn, ep, u).is_some(), "{} {u}", l.key);
            }
        }
    }
}

#[test]
fn levels_run_from_beginner_to_advanced() {
    let order = ["Beginner", "Intermediate", "Advanced"];
    let idx: Vec<usize> = lessons().iter().map(|l| order.iter().position(|o| *o == l.level).unwrap()).collect();
    assert!(idx.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn the_shipped_puzzles_are_legal() {
    let ps = A::load_puzzles();
    assert!(ps.len() > 20);
    for p in &ps {
        let (b, turn, ep, ..) = from_fen(&p.fen).unwrap();
        assert!(find(&b, turn, ep, &p.solution[0]).is_some(), "{}", p.id);
        A::puzzle_text(&p.kind);
    }
    let mut ids: Vec<i64> = ps.iter().map(|p| p.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), ps.len());
}

#[test]
fn a_record_against_an_older_shipped_rating_is_ignored() {
    let p = A::Puzzle { id: 1, fen: "8/3P1p1k/3R4/6R1/p6P/5Pp1/6P1/1r4K1 w - - 1 41".into(), solution: vec!["g1g2".into()], kind: "self-capture".into(), motif: Some("escape".into()), explain: "Kxg2!".into(), rating: 1163 };
    let mut adj = serde_json::Map::new();
    adj.insert("1".into(), json!({"r": 900, "n": 30, "base": 1100, "fen": p.fen}));
    assert_eq!(A::puzzle_rating(&p, &adj), 1163);
    adj.insert("1".into(), json!({"r": 900, "n": 30, "base": 1163, "fen": p.fen}));
    assert_eq!(A::puzzle_rating(&p, &adj), 900);
    assert_eq!([0, 10, 40, 1000].map(A::puzzle_k), [40, 20, 8, 8]);
}

fn trap(side: &str) -> Moment {
    Moment::from_json(&json!({"kind": "trap", "ply": 36, "side": side, "san": "Qc8+", "best": "Be3", "best_uci": "c1e3", "loss": 203,
        "why": "Kxf7 (takes its own pawn)", "fen": "4kb1r/1Qp2p2/p4nnp/2q1p1p1/4P3/2P2NNP/PP3PK1/R1B4r w - - 0 19"})).unwrap()
}

#[test]
fn only_your_missed_and_trapped_moments() {
    let played = Moment::from_json(&json!({"kind": "played", "ply": 5, "side": "w", "san": "Qxe2", "motif": "attack", "piece": "q", "victim": "b", "loss": 300, "fen": START_FEN, "best_uci": "e2e4"})).unwrap();
    let exs = A::practice_exercises(&[trap("w"), played, trap("b")], Some(kramnik::Color::W));
    assert_eq!(exs.len(), 1);
    assert_eq!(exs[0].solutions, vec!["c1e3".to_string()]);
    assert!(exs[0].prompt.contains("19.Qc8+"));
    assert_eq!(A::practice_exercises(&[trap("w"), trap("b")], None).len(), 2);
    let mut v = A::ExerciseView::new();
    v.load(&exs[0], "");
    for sq in ["c1", "e3"] {
        v.on_square(A::square_of(sq));
    }
    assert!(v.solved && v.feedback.contains("yes!"));
}

#[test]
fn the_tour_boards_are_self_captures_easiest_first() {
    let steps = A::tour_steps(&A::load_puzzles());
    let kinds: Vec<&str> = steps.iter().map(|s| match s { A::TourStep::Text(_) => "text", A::TourStep::Ex(_) => "ex", A::TourStep::End(_) => "end" }).collect();
    assert_eq!(kinds, ["text", "ex", "ex", "ex", "text", "end"]);
    let exs: Vec<_> = steps.iter().filter_map(|s| if let A::TourStep::Ex(e) = s { Some(e) } else { None }).collect();
    for ex in &exs {
        let (b, turn, ..) = from_fen(&ex.fen).unwrap();
        for u in &ex.solutions {
            assert!(is_self_capture(&b, turn, u), "{} {u}", ex.fen);
        }
    }
    assert!(exs[1].prompt.contains("in check"));
    assert!(exs[2].prompt.contains("Mate in one"));
}
