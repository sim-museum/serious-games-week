// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use common::{app_with_engines, wait_for};
use kramnik::viewer::{Cursor, Viewer};
use kramnik_ui::App;

fn cur(a: &App) -> Cursor {
    a.dlg.viewer.as_ref().expect("the viewer is open").cur
}

fn fast(a: &mut App) {
    let s = a.dlg.viewer.as_mut().unwrap();
    s.nodes = 20_000;
    s.pause_ms = 0;
}

fn shown(v: &Viewer) -> Vec<String> {
    let mut out: Vec<String> = v
        .moves
        .iter()
        .map(|m| format!("{} {}{} [{}] {} | {:?} {:?}", m.ply, m.san, m.mark, m.eval, m.comment, m.var.as_ref().map(|x| &x.ucis), m.var.as_ref().map(|x| (&x.texts, x.selfcap))))
        .collect();
    out.push(format!("intro {}", v.intro.split_whitespace().collect::<Vec<_>>().join(" ")));
    out.push(format!("own {:?}", v.own.as_ref().map(|o| (o.from, &o.ucis, &o.texts, &o.selfcaps, &o.engine))));
    out
}

#[test]
fn a_game_with_marks_better_lines_and_a_long_auto_play_line_round_trips() {
    let (mut a, dir) = app_with_engines("viewer_lines");
    let pgn = "[Event \"Casual\"]\n[White \"A\"]\n[Black \"B\"]\n\n1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7# 1-0\n";
    assert_eq!(a.load_pgn_text(pgn), None);
    assert!(a.save_pgn_lines_text().is_none(), "no viewer work yet");
    a.open_viewer_any();
    wait_for(&mut a, 150, "the analysis and the viewer", |a| a.viewer_active());
    fast(&mut a);
    let v = a.dlg.viewer.as_ref().unwrap().v.clone();
    assert!(v.moves.iter().any(|m| m.mark == "??"), "the analysis marks a blunder: {:?}", shown(&v));
    assert!(v.moves.iter().any(|m| m.var.is_some()), "and a better line");
    a.viewer_pick(3);
    assert_eq!(cur(&a), Cursor::Main(3));
    a.viewer_square(14);
    a.viewer_square(22);
    assert_eq!(cur(&a), Cursor::Own(1));
    a.viewer_auto_toggle();
    wait_for(&mut a, 300, "40 engine moves", |a| matches!(cur(a), Cursor::Own(k) if k >= 41) || !a.viewer_auto_on());
    a.viewer_auto_toggle();
    let own = a.dlg.viewer.as_ref().unwrap().v.own.clone().unwrap();
    assert!(own.ucis.len() >= 41, "auto-play went on for 40 moves: {}", own.ucis.len());
    assert_eq!(own.engine[0], "", "the first move is the player's");
    assert!(own.engine[1..].iter().all(|e| !e.is_empty()), "the engine's moves carry their scores");
    let before = shown(&a.dlg.viewer.as_ref().unwrap().v);
    let text = a.save_pgn_lines_text().expect("the viewer has lines");
    std::fs::write(dir.join("lines.pgn"), &text).unwrap();
    assert!(text.contains("[Variant \"Capture-anything / No-castling\"]"), "{text}");
    assert!(text.contains(" $4 ") || text.contains(" $2 "), "a NAG: {text}");
    assert!(text.contains("[%eval "), "{text}");
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("( {Better line, score "), "{text}");
    assert!(flat.contains("( {Own line} 2... g6 "), "{text}");
    assert!(text.contains("{engine "), "{text}");
    assert!(text.lines().all(|l| l.chars().count() <= 80), "lines wrap at 80");
    assert_eq!(text.matches('(').count(), text.matches(')').count());
    let plain = a.save_pgn_text();
    assert!(plain.contains("{Own line}") && !plain.contains("Better line") && !plain.contains("$4"), "{plain}");
    a.close_viewer();
    a.load_pgn_text("[Event \"x\"]\n\n1. d4 d5 *\n");
    assert!(a.save_pgn_lines_text().is_none());
    assert_eq!(a.load_pgn_text(&text), None);
    assert_eq!(a.game.history.len(), 7);
    a.open_viewer_any();
    assert!(a.viewer_active(), "the viewer opens on the file's lines without an analysis");
    let after = shown(&a.dlg.viewer.as_ref().unwrap().v);
    assert_eq!(after, before);
    a.viewer_pick_own();
    for _ in 1..own.ucis.len() {
        a.viewer_next();
    }
    assert_eq!(cur(&a), Cursor::Own(own.ucis.len()));
    assert_eq!(a.save_pgn_lines_text().unwrap(), text);
    a.close_viewer();
    a.open_save_pgn();
    assert!(a.save_lines_offer && a.save_lines && !a.fb_in_viewer);
    a.fb_close();
    a.open_viewer_any();
    a.viewer_save();
    assert!(a.fb_in_viewer && a.save_lines);
    a.close_viewer();
    assert!(!a.fb_in_viewer && a.dialog == 0);
}

#[test]
fn a_set_up_game_with_a_self_capture_line_round_trips() {
    let (mut a, _dir) = app_with_engines("viewer_lines_fen");
    let fen = "N6k/6pp/8/6B1/4B3/5p2/7q/R3K3 w - - 0 1";
    a.set_fen(fen).unwrap();
    for t in ["g5h6", "h2g2"] {
        assert!(a.play_token(t), "{t}");
    }
    a.open_viewer_any();
    wait_for(&mut a, 150, "the analysis and the viewer", |a| a.viewer_active());
    fast(&mut a);
    a.viewer_last();
    a.viewer_engine_move();
    wait_for(&mut a, 60, "the engine's move", |a| !a.dlg.viewer.as_ref().unwrap().engine_busy());
    let o = a.dlg.viewer.as_ref().unwrap().v.own.clone().unwrap();
    assert_eq!((o.ucis.clone(), o.selfcaps.clone(), o.engine.clone()), (vec!["a1a8".to_string()], vec![true], vec!["+M1".to_string()]));
    let before = shown(&a.dlg.viewer.as_ref().unwrap().v);
    let text = a.save_pgn_lines_text().unwrap();
    assert!(text.contains(&format!("[SetUp \"1\"]\n[FEN \"{fen}\"]")), "{text}");
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("( {Own line} 1... Qg2 2. Rxa8# {engine +M1} )"), "the self-capture as a capture: {text}");
    assert!(flat.contains(", with a self-capture} 1. Rxa8+ )"), "the better line's self-capture: {text}");
    a.close_viewer();
    a.load_pgn_text("[Event \"x\"]\n\n1. e4 e5 *\n");
    assert_eq!(a.load_pgn_text(&text), None);
    assert_eq!(a.game.start_fen().as_deref(), Some(fen));
    a.open_viewer_any();
    assert!(a.viewer_active());
    assert_eq!(shown(&a.dlg.viewer.as_ref().unwrap().v), before);
    assert_eq!(a.save_pgn_lines_text().unwrap(), text);
    a.close_viewer();
}

#[test]
fn notes_written_by_hand_and_by_other_programs_read_back() {
    let text = "[Event \"x\"]\n[Variant \"Capture-anything / No-castling\"]\n\n{Opening words.} 1. e4 {[%eval +0.30] good start} e5 2. Qh5?! $6 {[%eval #-3]} ( {Better line, score +0.25} 2. Nf3 Nc6 ( 2... d6 ) 3. Bb5 ) ( 2. d4 ) Nc6 $1 *\n";
    let (g, bad) = kramnik::load_pgn(text, None);
    assert_eq!((g.history.len(), bad), (4, None));
    let n = kramnik::pgn_viewer_notes(text, &g);
    assert!(n.has_work());
    assert_eq!(n.intro, "Opening words.");
    assert_eq!((n.moves[0].eval, n.moves[0].comment.as_str()), (Some(30), "good start"));
    assert_eq!((n.moves[2].mark.as_str(), n.moves[2].eval), ("?!", Some(-(10000 - 3))));
    assert_eq!(n.moves[3].mark, "!");
    assert_eq!(n.lines.len(), 2);
    assert_eq!((n.lines[0].0.as_str(), n.lines[0].1.ply, n.lines[0].1.ucis.clone()), ("Better line, score +0.25", 2, vec!["g1f3".to_string(), "b8c6".into(), "f1b5".into()]));
    assert_eq!((n.lines[1].0.as_str(), n.lines[1].1.ucis.clone()), ("Line", vec!["d2d4".to_string()]));
    let v = kramnik::viewer::from_notes(&g, &n);
    assert_eq!(v.moves[2].mark, "?!");
    assert_eq!(v.moves[2].eval, "-M3");
    assert_eq!(v.moves[2].cp_before, 25, "the better line's score");
    assert_eq!(v.moves[2].var.as_ref().unwrap().texts, vec!["2. Nf3", "Nc6", "3. Bb5"]);
    assert!(v.moves[1].var.is_none());
    let old = "[Event \"x\"]\n\n1. e4 e5 2. Nf3 ( {Own line} 2. d4 ) *\n";
    let (g, _) = kramnik::load_pgn(old, None);
    assert!(!kramnik::pgn_viewer_notes(old, &g).has_work());
}
