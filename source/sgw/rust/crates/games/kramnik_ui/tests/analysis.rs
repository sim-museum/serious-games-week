// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::sync::Mutex;

use common::*;
use kramnik::coach::Prober;
use kramnik::{Color, Mode};
use kramnik_ui::aids::Sel;
use kramnik_ui::play::{Confirm, Rated};
use kramnik_ui::App;
use slint::Model;

static ENGINE: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    ENGINE.lock().unwrap_or_else(|e| e.into_inner())
}

const MIDDLEGAME: [&str; 8] = ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6", "d2d3", "f8c5"];

fn engine_children() -> Vec<u32> {
    let me = std::process::id();
    let mut out = vec![];
    for e in std::fs::read_dir("/proc").unwrap().flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else { continue };
        let after = stat.rsplit_once(')').map(|x| x.1.to_string()).unwrap_or_default();
        let f: Vec<&str> = after.split_whitespace().collect();
        if f.get(1).and_then(|p| p.parse::<u32>().ok()) == Some(me) && stat.contains("fairy-stockfish") {
            out.push(pid);
        }
    }
    out
}

fn kill_children() {
    for pid in engine_children() {
        let _ = std::process::Command::new("kill").arg("-9").arg(pid.to_string()).status();
    }
}

fn human_app(tag: &str) -> App {
    let (mut a, _dir) = app_with_engines(tag);
    a.mode_sel = 1;
    a.start_fresh();
    assert_eq!(a.game.mode, Mode::Human);
    a.two_players = false;
    a.multiplayer_aids_back();
    a
}

fn finish(a: &mut App) {
    a.close_down();
    assert!(engine_children().is_empty(), "every engine process is gone: {:?}", engine_children());
    kill_children();
}

#[test]
fn aids_start_as_the_python_app_starts_them() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("off");
    a.pump();
    assert_eq!(a.aids.on, [false, true, false, false, false, true, false, false], "Opening book and General advice");
    assert!(a.aids.coach && !a.aids.mentor_board);
    assert!(!a.aids.blunder_alert && a.aids.overlay.is_empty() && a.aids.cues.is_empty());
    assert!(a.aids.engine.is_none(), "no engine work: neither default box needs the engine");
    let d = a.decor();
    assert!(d.heat.is_empty() && d.cands.is_empty() && d.arrows.is_empty(), "no engine marks, no Mentor arrows");
}

#[test]
fn book_advice_imbalances_and_control_map_need_no_engine() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("static");
    a.set_aid("book", true);
    let rows = a.book_entries();
    assert!(rows.len() >= 3, "the start position has book moves: {}", rows.len());
    assert!(rows[0].0 == 1 && rows[0].2 >= rows[1].2, "most played first");
    let total: f64 = rows.iter().map(|r| r.3).sum();
    assert!((total - 100.0).abs() < 3.0 || rows.len() == 12, "percentages add up: {total}");
    assert!(rows[0].4.len() >= 2, "the usual continuation");
    assert!(a.book_head().0.starts_with("Grandmasters here ("));
    a.set_aid("advice", true);
    a.set_aid("rows", true);
    a.set_aid("heat", true);
    assert!(!a.aids.ideas.is_empty(), "general advice is listed");
    assert!(a.aids.rows.len() >= 6, "the imbalance table");
    assert!(a.aids.engine.is_none(), "these four aids use no engine");
    assert!(!a.decor().heat.is_empty(), "the control map is drawn");
    for i in 0..a.aids.ideas.len() {
        a.pick(Sel::Idea(i));
        let d = a.decor();
        if !d.zones.is_empty() || !d.arrows.is_empty() {
            break;
        }
    }
    let marked = (0..a.aids.ideas.len()).any(|i| {
        a.aids.selected = Some(Sel::Idea(i));
        let d = a.decor();
        !d.zones.is_empty() || !d.arrows.is_empty()
    });
    assert!(marked, "at least one idea names squares");
    assert!((0..a.aids.rows.len()).any(|i| {
        a.aids.selected = Some(Sel::Row(i));
        let d = a.decor();
        !d.zones.is_empty() || !d.arrows.is_empty()
    }), "an imbalance row marks the board");
    let st = a.ana_state(360.0);
    assert!(st.ideas.row_count() > 0 && st.imb.row_count() > 0 && st.book_rows.row_count() > 0 && st.advice_on && st.rows_on && st.book_on);
    assert!(st.reading.to_string().starts_with("Further reading: "));
    assert!(a.decor().book.is_empty());
    a.set_aid("bookboard", true);
    assert!(!a.decor().book.is_empty(), "Book on board rings the pieces that move");
    a.book_play(0);
    assert_eq!(a.game.history.len(), 1);
    for k in ["book", "bookboard", "advice", "rows", "heat"] {
        a.set_aid(k, false);
    }
    a.ana_update();
    assert!(!a.ana_state(360.0).asked);
    finish(&mut a);
}

#[test]
fn suggested_moves_evaluation_and_threat_with_the_real_engine() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("engine");
    assert!(a.env.available());
    a.aids.on = [false; 8];
    a.aids.nodes = kramnik_ui::analysis_engine::Nodes { lines: 60_000, threat: 30_000, graph: 8_000 };
    for t in MIDDLEGAME {
        assert!(a.play_token(t), "{t}");
    }
    a.set_aid("moves", true);
    a.set_aid("eval", true);
    a.set_aid("threat", true);
    assert!(a.aids.engine.is_some(), "the engine starts when a box that needs it is ticked");
    wait_for(&mut a, 60, "suggested moves", |a| !a.aids.lines.is_empty());
    assert!(a.aids.lines.len() >= 3 && a.aids.lines.len() <= 5, "MultiPV best moves: {}", a.aids.lines.len());
    assert!(a.aids.lines.windows(2).all(|w| w[0].cp >= w[1].cp), "best first");
    assert!(a.aids.lines[0].seq.len() >= 2, "each move comes with its line");
    wait_for(&mut a, 60, "the threat", |a| a.aids.threat_text.1 != "Looking for their threat…" && !a.aids.threat_text.1.is_empty());
    assert!(a.aids.threat_text.0 == "Threat:");
    wait_for(&mut a, 90, "the graph", |a| a.aids.evals.len() >= MIDDLEGAME.len());
    let st = a.ana_state(360.0);
    assert!(st.cands_on && st.cands.row_count() == a.aids.lines.len() && st.eval_on && st.threat_on);
    assert!(!st.graph_path.is_empty() && !st.eval_text.is_empty());
    let (b, t, ev, g) = a.ana_title();
    assert!(b.contains("to move") && t.is_empty() && !g, "{b}|{t}|{ev}");
    assert!(ev.contains("best: "), "{ev}");
    let d = a.decor();
    assert_eq!(d.cands.len(), a.aids.lines.len(), "a dot on each suggested move's square");
    assert!(d.cands.iter().any(|c| c.3 == 1 && c.2 == 0));
    a.cand_hover(0);
    assert!(a.decor().arrows.iter().any(|ar| ar.label == "1"));
    a.cand_hover(-1);
    let n = a.game.history.len();
    let best = a.aids.lines[0].san.clone();
    a.cand_play(0);
    assert_eq!(a.game.history.len(), n + 1);
    assert_eq!(a.game.history.last().unwrap().san, best);
    assert!(engine_children().len() <= 1, "one analysis process: {:?}", engine_children());
    a.graph_click(30.0 + 326.0 * 0.5, 360.0);
    assert!(a.review.is_some());
    for k in ["moves", "eval", "threat"] {
        a.set_aid(k, false);
    }
    assert!(a.aids.engine.is_none());
    finish(&mut a);
}

#[test]
fn the_column_suggests_the_only_good_self_capture() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("selfcap");
    a.aids.on = [false; 8];
    a.aids.nodes = kramnik_ui::analysis_engine::Nodes { lines: 20_000, threat: 5_000, graph: 2_000 };
    a.set_fen("N6k/6pp/7B/8/4B3/5p2/6q1/R3K3 w - - 0 1").unwrap();
    a.two_players = false;
    a.multiplayer_aids_back();
    a.aids.on = [false; 8];
    a.set_aid("moves", true);
    a.set_aid("eval", true);
    let settled = |a: &App| a.aids.lines.first().is_some_and(|b| b.san == "Rxa8#" && b.mate == Some(1))
        && a.aids.lines.iter().skip(1).all(|l| l.mate.is_none() && l.cp < 0);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !settled(&a) && std::time::Instant::now() < end {
        a.pump();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert!(!a.aids.lines.is_empty(), "suggested moves");
    let best = a.aids.lines[0].clone();
    assert_eq!((best.san.as_str(), best.mate), ("Rxa8#", Some(1)), "{:?}", a.aids.lines.iter().map(|l| (&l.san, l.cp, l.mate)).collect::<Vec<_>>());
    assert_eq!(best.m.kind, kramnik::MoveKind::SelfCap);
    assert!(a.aids.lines.iter().skip(1).all(|l| l.mate.is_none() && l.cp < 0), "every other move loses: {:?}", a.aids.lines.iter().map(|l| (&l.san, l.cp, l.mate)).collect::<Vec<_>>());
    a.cand_play(0);
    let h = a.game.history.last().unwrap();
    assert!(h.self_cap && h.san == "Rxa8#" && a.game.over.is_some());
    let text = a.save_pgn_text();
    assert!(text.contains("1. Rxa8# 1-0"), "{text}");
    assert_eq!(a.load_pgn_text(&text), None);
    assert!(a.game.history.len() == 1 && a.game.history[0].self_cap);
    finish(&mut a);
}

#[test]
fn suggested_moves_are_for_a_persons_move_only() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("yours");
    a.aids.nodes = kramnik_ui::analysis_engine::Nodes { lines: 30_000, threat: 10_000, graph: 5_000 };
    a.game.mode = Mode::Ai;
    a.game.human = Color::B;
    a.set_aid("moves", true);
    a.ana_update();
    assert!(!a.aids.for_human);
    let st = a.ana_state(360.0);
    assert!(st.moves_on && !st.cands_on && st.moves_label.to_string().contains("not the computer's"));
    assert!(a.decor().cands.is_empty());
    finish(&mut a);
}

#[test]
fn no_advice_for_the_computers_turn() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("noadvice");
    a.set_aid("advice", true);
    a.ana_update();
    assert!(a.aids.for_human && !a.aids.ideas.is_empty());
    assert!(a.ana_state(360.0).advice_on, "a person's turn: the advice shows");
    let (_, t, _, _) = a.ana_title();
    assert!(!t.is_empty(), "and its headline");
    a.game.mode = Mode::Ai;
    a.game.human = Color::B;
    a.ana_update();
    assert!(!a.aids.for_human);
    assert!(!a.ana_state(360.0).advice_on, "the computer's turn: no advice listed");
    let (_, t, _, _) = a.ana_title();
    assert!(t.is_empty(), "and no advice headline: {t}");
    a.game.human = Color::W;
    a.ana_update();
    assert!(a.ana_state(360.0).advice_on);
    finish(&mut a);
}

#[test]
fn a_rated_game_disables_every_aid() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("rated");
    a.set_aid("advice", true);
    a.set_aid("rows", true);
    a.ana_update();
    assert!(a.aids.allowed && !a.aids.ideas.is_empty());
    a.rated = Some(Rated { opponent: "Daniel Park".into(), rating: 1500, colour: Color::W, recorded: false, line: String::new() });
    a.ana_update();
    assert!(!a.aids.allowed && a.aids.engine.is_none());
    let st = a.ana_state(360.0);
    assert!(!st.allowed && !st.advice_on && !st.rows_on && !st.book_on && !st.eval_on && !st.cands_on && !st.threat_on);
    assert!(st.title_gray && st.title_bold.to_string().starts_with("No analysis during a rated game"));
    a.set_aid("moves", true);
    assert!(!a.aid("moves"), "a box cannot be ticked in a rated game");
    assert!(a.decor().heat.is_empty() && a.decor().cands.is_empty());
    assert!(a.book_entries().is_empty(), "no book either");
    let (txt, _) = a.book_head();
    assert!(txt.starts_with("No advice during a rated game"));
    a.aids.overlay = "danger".into();
    assert!(a.decor().zones.is_empty());
    assert!(!a.coach_on());
    finish(&mut a);
}

#[test]
fn the_coach_speaks_with_the_real_engine_and_marks_the_board() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("coach");
    a.aids.overlay = "both".into();
    assert!(!a.decor().zones.is_empty(), "danger and safe zones on the player's turn");
    a.aids.overlay = "coverage".into();
    assert!(!a.decor().zones.is_empty());
    a.aids.overlay.clear();
    a.aids.overlay.clear();
    a.set_fen("2R5/1p1P1kp1/5b2/2p1r3/7P/P4pP1/3r1P2/1K5R w - - 0 37").unwrap();
    a.aids.cues = vec!["capture".into(), "pin".into(), "check".into()];
    assert!(!a.decor().arrows.is_empty(), "the move hints are drawn as arrows");
    a.aids.pawn_hints = true;
    assert!(!a.decor().faded.is_empty(), "isolated and passed pawns drawn faint");
    a.aids.pawn_hints = false;
    a.aids.cues.clear();
    a.game.mode = Mode::Ai;
    a.aids.coach = true;
    let fens: Vec<String> = kramnik::lessons::lessons().iter().flat_map(|l| l.exercises.iter().map(|e| e.fen.clone())).collect();
    let mut said = None;
    for f in fens.iter().take(8) {
        a.set_fen(f).unwrap();
        a.game.mode = Mode::Ai;
        a.game.human = a.game.turn;
        a.maybe_coach();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while a.aids.coach_word.is_none() && std::time::Instant::now() < end && a.aids.coach_answers < 1 {
            a.pump();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        a.aids.coach_answers = 0;
        if a.aids.coach_word.is_some() {
            said = a.aids.coach_word.clone();
            break;
        }
    }
    let (kind, text) = said.expect("the coach said something about one of the self-capture positions");
    assert!(kind == "chance" || kind == "warning");
    assert!(a.coach_label().0.starts_with("Coach: "));
    assert!(engine_children().len() <= 2, "a coach look is two processes: {:?}", engine_children());
    finish(&mut a);
    let _ = text;
}

#[test]
fn the_blunder_alert_offers_a_take_back() {
    hermetic_home();
    let _g = serial();
    let mut a = human_app("blunder");
    for t in ["e2e4", "e7e5", "d1h5", "b8c6"] {
        assert!(a.play_token(t));
    }
    a.game.mode = Mode::Ai;
    a.game.human = Color::W;
    a.aids.blunder_alert = true;
    let n = a.game.history.len();
    let sq = |s: &str| kramnik::academy::square_of(s);
    a.click_square(sq("h5"));
    a.click_square(sq("e5"));
    assert!(matches!(a.confirm, Some(Confirm::Blunder(_))), "the alert asks first: {:?}", a.confirm);
    assert_eq!(a.game.history.len(), n, "the move is held back");
    let Some(Confirm::Blunder(text)) = a.confirm.clone() else { unreachable!() };
    assert!(text.contains("loses about") && text.contains("Take it back?"), "{text}");
    a.answer(0);
    assert_eq!(a.game.history.len(), n);
    assert!(a.note.contains("taken back"));
    a.click_square(sq("h5"));
    a.click_square(sq("e5"));
    assert!(matches!(a.confirm, Some(Confirm::Blunder(_))));
    a.answer(1);
    assert_eq!(a.game.history.len(), n + 1);
    a.close_down();
    kill_children();
    let _ = Prober::open;
}

#[test]
fn the_window_shows_the_column() {
    hermetic_home();
    let _g = serial();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    assert_eq!(win.get_ana().ticks.row_count(), 8);
    assert_eq!(win.get_ana().ticks.iter().collect::<Vec<_>>(), [false, true, false, false, false, true, false, false]);
    assert!(win.get_ana().asked, "the default boxes (book, advice) are asked for");
    win.invoke_ana_toggled(5, true);
    win.invoke_ana_toggled(6, true);
    win.invoke_ana_toggled(1, true);
    let a = win.get_ana();
    assert!(a.asked && a.advice_on && a.rows_on && a.book_on);
    assert!(a.ideas.row_count() > 0 && a.imb.row_count() > 0 && a.book_rows.row_count() > 0);
    assert!(st.borrow().aid("advice"));
    win.invoke_ana_toggled(7, true);
    assert!(win.get_cells().iter().any(|c| c.heat != 0.0));
    win.invoke_coach_toggled(true);
    assert!(st.borrow().aids.coach);
    st.borrow_mut().close_down();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
