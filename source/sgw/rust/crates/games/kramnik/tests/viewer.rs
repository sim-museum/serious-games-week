// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::summary::{build_facts, Meta, PosSearch};
use kramnik::viewer::{build, uci_squares, var_position, Cursor};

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
fn stepping_walks_the_main_line_and_the_variations() {
    let f = facts();
    let v = build(&f);
    assert_eq!(v.len(), 7);
    assert_eq!(v.next(Cursor::Main(7)), Cursor::Main(7));
    assert_eq!(v.prev(Cursor::Main(0)), Cursor::Main(0));
    let q = v.moves.iter().position(|m| m.var.as_ref().is_some_and(|x| x.ucis.len() == 2)).expect("a two-move line");
    let c = v.enter(Cursor::Main(q));
    assert_eq!(c, Cursor::Var(q + 1, 1));
    assert_eq!(v.next(v.next(c)), Cursor::Var(q + 1, 2), "the line ends after two moves");
    assert_eq!(v.prev(c), Cursor::Main(q));
    assert_eq!(v.leave(c), Cursor::Main(q));
    let none = v.moves.iter().position(|m| m.var.is_none()).unwrap();
    assert_eq!(v.enter(Cursor::Main(none)), Cursor::Main(none));
    let p = q;
    assert_eq!(v.next(c), Cursor::Var(p + 1, 2));
    assert_eq!(v.prev(Cursor::Var(p + 1, 2)), c);
    assert!(v.valid(Cursor::Var(p + 1, 2)) && !v.valid(Cursor::Var(p + 1, 3)));
    assert_eq!(v.list_ply(c), p + 1);
}

#[test]
fn a_variation_with_a_self_capture_is_steppable() {
    let f = facts();
    let v = build(&f);
    let m = v.moves.iter().find(|m| m.var.as_ref().is_some_and(|x| x.selfcap)).expect("a line with a self-capture");
    let var = m.var.as_ref().unwrap();
    let (b0, _) = var_position(var, 0).unwrap();
    let (b2, last) = var_position(var, var.ucis.len()).expect("the self-capture replays");
    assert_ne!(b0, b2);
    assert!(last.is_some());
    let text = v.comment(Cursor::Var(m.ply, 1));
    assert!(text.contains("self-capture"), "{text}");
}

#[test]
fn marks_comments_and_squares() {
    let f = facts();
    let v = build(&f);
    assert!(v.moves.iter().any(|m| m.mark == "??" || m.mark == "?" || m.mark == "?!"));
    assert_eq!(uci_squares("e2e4"), Some((52, 36)));
    assert_eq!(uci_squares("zz"), None);
    assert!(v.comment(Cursor::Main(0)).contains("Lessons of the game") || v.comment(Cursor::Main(0)).contains("No theme"));
    let c = v.comment(Cursor::Main(1));
    assert!(c.starts_with("1.") && !c.contains("[%eval"), "{c}");
    let (played, best) = v.arrows(&f, Cursor::Main(0)).unwrap();
    assert_eq!(played, uci_squares("g1e2").unwrap());
    assert_eq!(best, uci_squares("g1f3"));
    assert!(v.arrows(&f, Cursor::Main(7)).is_none());
    assert!(v.arrows(&f, Cursor::Var(1, 1)).is_none());
}

use kramnik::viewer::{graph_ply, ListRow};

#[test]
fn every_place_has_a_position() {
    let f = facts();
    let v = build(&f);
    let start = v.position(Cursor::Main(0)).unwrap();
    assert_eq!(start.turn, kramnik::Color::W);
    assert!(start.last.is_none());
    for p in 1..=v.len() {
        let pos = v.position(Cursor::Main(p)).unwrap();
        assert_eq!(pos.last, uci_squares(&v.moves[p - 1].uci), "ply {p}");
        assert_eq!(pos.turn == kramnik::Color::W, p % 2 == 0);
    }
    let q = v.moves.iter().position(|m| m.var.is_some()).unwrap();
    let var = v.moves[q].var.as_ref().unwrap();
    assert_eq!(v.position(Cursor::Var(q + 1, 1)).unwrap().board, var_position(var, 1).unwrap().0);
    assert!(v.position(Cursor::Main(v.len() + 1)).is_none());
    assert!(v.position(Cursor::Own(1)).is_none(), "no own line yet");
}

#[test]
fn the_player_plays_out_an_own_line_and_comes_back() {
    let f = facts();
    let mut v = build(&f);
    assert_eq!(v.play(Cursor::Main(0), "g1e2"), Some(Cursor::Main(1)));
    assert!(v.own.is_none());
    assert_eq!(v.play(Cursor::Main(0), "e2e5"), None);
    assert_eq!(v.play(Cursor::Main(0), "e7e5"), None, "not Black's turn");
    let c = v.play(Cursor::Main(0), "d2d4").unwrap();
    assert_eq!(c, Cursor::Own(1));
    let c = v.play(c, "d7d5").unwrap();
    assert_eq!(c, Cursor::Own(2));
    assert_eq!(v.own.as_ref().unwrap().texts, vec!["1. d4", "d5"]);
    assert_eq!(v.ply_at(c), 2);
    let pos = v.position(c).unwrap();
    assert_eq!(pos.turn, kramnik::Color::W);
    assert_eq!(pos.last, uci_squares("d7d5"));
    let text = v.comment(c);
    assert!(text.contains("Your own line from the start: 1. d4 d5"), "{text}");
    assert_eq!(v.prev(c), Cursor::Own(1));
    assert_eq!(v.prev(Cursor::Own(1)), Cursor::Main(0));
    assert_eq!(v.next(Cursor::Own(1)), Cursor::Own(2));
    assert_eq!(v.next(Cursor::Own(2)), Cursor::Own(2));
    assert_eq!(v.leave(c), Cursor::Main(0));
    assert_eq!(v.enter(c), c);
    assert_eq!(v.play(Cursor::Own(1), "d7d5"), Some(Cursor::Own(2)));
    assert_eq!(v.play(Cursor::Own(1), "g8f6"), Some(Cursor::Own(2)));
    assert_eq!(v.own.as_ref().unwrap().texts, vec!["1. d4", "Nf6"]);
    let c = v.play(Cursor::Main(1), "b8c6").unwrap();
    assert_eq!(c, Cursor::Own(1));
    assert_eq!(v.own.as_ref().unwrap().texts, vec!["1... Nc6"]);
    assert_eq!(v.leave(c), Cursor::Main(1));
    assert_eq!(v.list_ply(c), 2, "the list marks the move the line replaces");
}

#[test]
fn an_own_line_may_hold_a_self_capture_and_branch_off_a_better_line() {
    let f = facts();
    let mut v = build(&f);
    let c = v.play(Cursor::Main(4), "h1h2");
    let c = match c {
        Some(Cursor::Own(1)) => Cursor::Own(1),
        Some(Cursor::Var(5, 1)) => {
            let c = v.play(Cursor::Var(5, 1), "a8a7").expect("the line's next move");
            assert_eq!(c, Cursor::Var(5, 2));
            let c = v.play(Cursor::Var(5, 1), "b8c6").expect("a legal move inside the better line");
            assert_eq!(c, Cursor::Own(1));
            assert_eq!(v.leave(c), Cursor::Var(5, 1));
            assert!(v.comment(c).contains("better line"), "{}", v.comment(c));
            let c = v.play(Cursor::Main(4), "h2h3").expect("h3");
            let c = v.play(c, "a8a7").expect("Black's rook takes its own pawn");
            assert!(v.own.as_ref().unwrap().selfcaps[1]);
            assert!(v.comment(c).contains("self-capture"), "{}", v.comment(c));
            c
        }
        other => panic!("unexpected {other:?}"),
    };
    assert!(v.valid(c));
}

#[test]
fn the_engine_line_and_score_at_every_position() {
    let f = facts();
    let v = build(&f);
    for p in 0..v.len() {
        let (line, eval) = v.engine_at(Cursor::Main(p)).unwrap_or_else(|| panic!("no engine line at ply {p}"));
        assert!(!line.texts.is_empty() && !eval.is_empty());
    }
    let (line, _) = v.engine_at(Cursor::Main(0)).unwrap();
    assert_eq!(line.texts[0], "1. Nf3");
    assert!(v.engine_at(Cursor::Main(v.len())).is_none(), "no position after the last move was searched");
    assert!(v.engine_at(Cursor::Var(1, 1)).is_none());
}

#[test]
fn notes_stand_in_place_in_the_move_list() {
    let f = facts();
    let mut v = build(&f);
    let rows = v.list_rows();
    let plies: Vec<usize> = rows
        .iter()
        .flat_map(|r| match r {
            ListRow::Moves { white, black, .. } => vec![*white, *black],
            _ => vec![],
        })
        .flatten()
        .collect();
    assert_eq!(plies, (1..=v.len()).collect::<Vec<_>>());
    let cm = v.moves.iter().find(|m| !m.comment.is_empty()).expect("a comment").clone();
    let i = rows.iter().position(|r| matches!(r, ListRow::Comment { ply, .. } if *ply == cm.ply)).unwrap();
    assert!(matches!(&rows[i - 1], ListRow::Moves { white, black, .. } if *white == Some(cm.ply) || *black == Some(cm.ply)));
    let bm = v.moves.iter().find(|m| m.var.is_some()).unwrap().clone();
    let better = rows.iter().find_map(|r| match r {
        ListRow::Better { ply, text } if *ply == bm.ply => Some(text.clone()),
        _ => None,
    });
    assert!(better.as_ref().is_some_and(|t| t.starts_with("(better: ") && t.contains(&bm.var.as_ref().unwrap().texts[0])), "{better:?}");
    if let Some(w) = v.moves.iter().find(|m| m.white && (!m.comment.is_empty() || m.var.is_some()) && m.ply < v.len()) {
        assert!(rows.iter().any(|r| matches!(r, ListRow::Moves { white: None, black: Some(b), .. } if *b == w.ply + 1)));
    }
    v.play(Cursor::Main(1), "b8c6").unwrap();
    let rows = v.list_rows();
    let i = rows.iter().position(|r| matches!(r, ListRow::Own { ply: 2, text } if text == "(your line: 1... Nc6)")).expect("own row");
    assert!(i > 0);
}

#[test]
fn jumps_to_marked_moves_and_the_graph() {
    let f = facts();
    let v = build(&f);
    let marked: Vec<usize> = v.moves.iter().filter(|m| !m.mark.is_empty()).map(|m| m.ply).collect();
    assert!(!marked.is_empty());
    assert_eq!(v.next_marked(Cursor::Main(0)), Cursor::Main(marked[0]));
    let last = *marked.last().unwrap();
    assert_eq!(v.next_marked(Cursor::Main(last)), Cursor::Main(last), "no marked move after the last one");
    let before_end = (1..v.len()).rev().find(|&q| !v.moves[q - 1].mark.is_empty()).unwrap();
    assert_eq!(v.prev_marked(Cursor::Main(v.len())), Cursor::Main(before_end));
    assert_eq!(v.prev_marked(Cursor::Main(marked[0])), Cursor::Main(marked[0]), "nothing before the first");
    let path = v.graph_path();
    assert_eq!(path.matches(['M', 'L']).count(), v.len() + 1, "{path}");
    assert_eq!(graph_ply(0.0, 7), 0);
    assert_eq!(graph_ply(1.0, 7), 7);
    assert_eq!(graph_ply(0.5, 8), 4);
    assert_eq!(graph_ply(2.0, 7), 7);
}

#[test]
fn engine_moves_extend_the_line_and_mix_with_the_players_moves() {
    let f = facts();
    let mut v = build(&f);
    assert_eq!(v.play_engine(Cursor::Main(0), "g1e2", "+0.30"), Some(Cursor::Main(1)));
    assert!(v.own.is_none());
    let c = v.play_engine(Cursor::Main(0), "d2d4", "+0.25").unwrap();
    assert_eq!(c, Cursor::Own(1));
    assert_eq!(v.own.as_ref().unwrap().engine, vec!["+0.25"]);
    assert!(v.comment(c).contains("The engine chose this move; its score after it: +0.25."), "{}", v.comment(c));
    let c = v.play(c, "g8f6").unwrap();
    assert!(v.comment(c).contains("this one is yours"), "{}", v.comment(c));
    let c = v.play_engine(c, "c2c4", "+0.40").unwrap();
    assert_eq!(c, Cursor::Own(3));
    assert_eq!(v.own.as_ref().unwrap().texts, vec!["1. d4", "Nf6", "2. c4"]);
    assert_eq!(v.own.as_ref().unwrap().engine, vec!["+0.25", "", "+0.40"]);
    assert_eq!(v.prev(c), Cursor::Own(2));
    assert_eq!(v.next(Cursor::Own(2)), Cursor::Own(3));
    assert_eq!(v.leave(c), Cursor::Main(0));
    assert_eq!(v.play_engine(Cursor::Own(1), "d7d5", "+0.20"), Some(Cursor::Own(2)));
    assert_eq!(v.own.as_ref().unwrap().engine, vec!["+0.25", "+0.20"]);
    assert_eq!(v.play_engine(Cursor::Own(2), "e7e5", "+0.1"), None, "not Black's turn");
    assert_eq!(v.fen_at(Cursor::Own(2)).unwrap(), "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w - d6 0 1");
    assert!(!v.line_over(Cursor::Own(2)));
    assert_eq!(v.play_engine(Cursor::Main(0), "h1h2", "-0.50"), Some(Cursor::Own(1)));
    assert_eq!(v.own.as_ref().unwrap().selfcaps, vec![true]);
    assert!(v.comment(Cursor::Own(1)).contains("self-capture"));
}
