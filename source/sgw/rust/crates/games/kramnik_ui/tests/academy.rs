// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use common::*;
use kramnik::academy::{self, square_of};
use kramnik::rating::Profile;
use kramnik::{Color, Mode, Over};
use kramnik_ui::dialogs::{ACADEMY, PRACTICE, PUZZLES, TOUR};
use kramnik_ui::App;
use slint::Model;

static LOCK: Mutex<()> = Mutex::new(());
static HOME: OnceLock<PathBuf> = OnceLock::new();

fn serial() -> (std::sync::MutexGuard<'static, ()>, PathBuf) {
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = HOME
        .get_or_init(|| {
            let d = temp_dir("academy_home");
            unsafe { std::env::set_var("KRAMNIK_HOME", &d) };
            d
        })
        .clone();
    (g, home)
}

fn reset(home: &PathBuf) {
    for f in ["academy.json", "puzzle_ratings.json", "profile.json"] {
        let _ = std::fs::remove_file(home.join(f));
    }
}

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

fn click(a: &mut App, kind: usize, sq: usize) {
    let orient = match kind {
        ACADEMY => a.dlg.academy.as_ref().unwrap().view.orient,
        PUZZLES => a.dlg.puzzles.as_ref().unwrap().view.orient,
        PRACTICE => a.dlg.practice.as_ref().unwrap().view.orient,
        _ => a.dlg.tour.as_ref().unwrap().view.orient,
    };
    a.dlg_board(kind, if orient == Color::W { sq } else { 63 - sq });
}

fn play_uci(a: &mut App, kind: usize, u: &str) {
    click(a, kind, square_of(&u[0..2]));
    click(a, kind, square_of(&u[2..4]));
}

fn human_app(tag: &str) -> App {
    let (mut a, _d) = app_with_engines(tag);
    a.mode_sel = 1;
    a.start_fresh();
    a
}

#[test]
fn first_launch_offers_the_tour_and_the_state_stays_in_the_data_dir() {
    hermetic_home();
    let (_g, home) = serial();
    reset(&home);
    assert!(academy::progress_path().starts_with(&home), "{:?}", academy::progress_path());
    let mut a = human_app("welcome");
    assert!(a.profile.is_none() && academy::load_state().is_empty());
    a.welcome();
    assert!(a.dlg.tour.is_some() && a.dlg.show[TOUR], "the tour is offered on first launch");
    assert!(a.note.starts_with("New to Kramnik chess?"));
    let n = a.dlg.tour.as_ref().unwrap().steps.len();
    assert!(n >= 6, "{n} steps");
    assert_eq!(a.dlg.tour.as_ref().unwrap().step, 0);
    a.dlg_next(TOUR);
    assert_eq!(a.dlg.tour.as_ref().unwrap().step, 1);
    assert!(!a.dlg.tour.as_ref().unwrap().next_enabled, "solve the board, or press Show, first");
    a.dlg_next(TOUR);
    assert_eq!(a.dlg.tour.as_ref().unwrap().step, 1, "Next does nothing before the board is solved");
    let sol = {
        let t = a.dlg.tour.as_ref().unwrap();
        match &t.steps[1] {
            academy::TourStep::Ex(e) => e.solutions[0].clone(),
            _ => panic!("step 1 is a board"),
        }
    };
    play_uci(&mut a, TOUR, &sol);
    assert!(a.dlg.tour.as_ref().unwrap().view.solved && a.dlg.tour.as_ref().unwrap().view.feedback.contains("yes!"));
    assert!(a.dlg.tour.as_ref().unwrap().next_enabled);
    for _ in 1..n - 1 {
        if matches!(a.dlg.tour.as_ref().unwrap().steps[a.dlg.tour.as_ref().unwrap().step], academy::TourStep::Ex(_)) {
            a.dlg_show(TOUR);
        }
        a.dlg_next(TOUR);
    }
    let end = a.dlg.tour.as_ref().unwrap().step;
    assert_eq!(end, n - 1, "the end page");
    let st = academy::load_state();
    assert_eq!(st["tour_step"], n as i64 - 1);
    a.dlg_play(TOUR);
    assert!(a.aids.coach, "the coach is on for the first game");
    assert_eq!(a.mode_sel, 0);
    assert!(!a.rated_box);
    let (first, rating) = a.first.clone().flatten().expect("a first-game opponent");
    assert_eq!((first.as_str(), rating), ("Daniel Park", 1500), "his engine starts on this PC");
    assert_eq!(a.opp_name(), first);
    assert!(a.first_game);
    assert!(a.dlg.hide[TOUR]);
    let st = academy::load_state();
    assert_eq!(st["tour_done"], true);
    assert_eq!(st["tour_step"], 0);
    let mut b = human_app("welcome2");
    b.welcome();
    assert!(b.dlg.tour.is_none(), "a player who has started the tour is not pestered");
    a.close_down();
    b.close_down();
    kill_children();
    assert!(home.join("academy.json").exists());
}

#[test]
fn lessons_are_solved_on_the_board_and_end_in_a_game_against_the_specialist() {
    hermetic_home();
    let (_g, home) = serial();
    reset(&home);
    let mut a = human_app("lessons");
    a.open_academy();
    {
        let ac = a.dlg.academy.as_ref().unwrap();
        assert_eq!(ac.list_items().len(), kramnik::lessons::lessons().len());
        assert!(ac.list_items()[0].contains("Two new rules"));
        assert!(!ac.list_items()[0].starts_with('\u{2713}'));
    }
    play_uci(&mut a, ACADEMY, "g1g2");
    {
        let ac = a.dlg.academy.as_ref().unwrap();
        assert!(ac.view.solved && ac.view.feedback.contains("yes!"));
        assert!(ac.list_items()[0].starts_with('\u{2713}'), "the lesson is ticked once its last position is solved");
    }
    a.dlg_list(2);
    a.dlg_next(ACADEMY);
    play_uci(&mut a, ACADEMY, "d7d8");
    {
        let v = &a.dlg.academy.as_ref().unwrap().view;
        assert!(!v.solved && v.feedback.contains("is not it"), "{}", v.feedback);
    }
    play_uci(&mut a, ACADEMY, "d7c8");
    {
        let ac = a.dlg.academy.as_ref().unwrap();
        assert!(ac.view.solved && ac.view.feedback.contains("yes!"));
        assert_eq!(ac.view.tries, 2, "the wrong try counted");
    }
    let saved = std::fs::read_to_string(home.join("academy.json")).unwrap();
    assert!(saved.contains("\"rules\""), "{saved}");
    a.dlg_list(1);
    assert!(a.dlg.academy.as_ref().unwrap().html.contains("escape"), "{}", a.dlg.academy.as_ref().unwrap().html);
    assert_eq!(a.dlg.academy.as_ref().unwrap().index, 0);
    a.dlg_next(ACADEMY);
    assert_eq!(a.dlg.academy.as_ref().unwrap().index, 1);
    a.dlg_prev(ACADEMY);
    assert_eq!(a.dlg.academy.as_ref().unwrap().index, 0);
    a.dlg_show(ACADEMY);
    assert!(a.dlg.academy.as_ref().unwrap().view.solved);
    let who = a.dlg.academy.as_ref().unwrap().opponent();
    assert!(!who.is_empty());
    a.rated_box = true;
    a.dlg_play(ACADEMY);
    assert_eq!(a.opp_name(), who);
    assert_eq!(a.game.mode, Mode::Ai);
    assert!(!a.rated_box, "unrated");
    a.close_down();
    kill_children();
}

#[test]
fn puzzles_move_your_rating_and_the_puzzles_own() {
    hermetic_home();
    let (_g, home) = serial();
    reset(&home);
    let mut a = human_app("puzzles");
    a.open_puzzles();
    let (id, r0, sol) = {
        let p = a.dlg.puzzles.as_ref().unwrap();
        assert!(p.head.contains("Your puzzle rating:"), "{}", p.head);
        let c = p.current.clone().unwrap();
        (c.id, p.rating, c.solution[0].clone())
    };
    play_uci(&mut a, PUZZLES, &sol);
    let p = a.dlg.puzzles.as_ref().unwrap();
    assert!(p.view.solved && p.view.feedback.contains("yes!"));
    assert!(p.rating > r0, "a first-try solution raises the rating: {} -> {}", r0, p.rating);
    assert!(p.seen.contains(&id) && p.solved_ids.contains(&id));
    let st = academy::load_state();
    assert_eq!(st["puzzle_rating"], p.rating);
    assert!(home.join("puzzle_ratings.json").exists(), "the puzzle's own rating moved");
    let r1 = p.rating;
    a.dlg_next(PUZZLES);
    let id2 = a.dlg.puzzles.as_ref().unwrap().current.as_ref().unwrap().id;
    assert_ne!(id2, id);
    a.dlg_show(PUZZLES);
    let p = a.dlg.puzzles.as_ref().unwrap();
    assert!(p.rating < r1, "Show counts as a miss: {} -> {}", r1, p.rating);
    assert!(!p.specialist.is_empty() && p.play_button.starts_with("Play "));
    a.dlg_play(PUZZLES);
    assert!(a.opp_name() == a.dlg.puzzles.as_ref().unwrap().specialist || a.people.is_empty());
    a.close_down();
    kill_children();
}

#[test]
fn practice_positions_come_from_your_own_game() {
    hermetic_home();
    let (_g, _home) = serial();
    let mut a = human_app("practice");
    let ex = kramnik::lessons::Exercise::new("6k1/8/8/8/8/8/5PPP/4r1K1 w - - 0 1", "Find the move.", vec!["g1g2".into()], "The king takes its pawn.");
    let ex2 = kramnik::lessons::Exercise::new("6k1/8/8/8/8/8/5PPP/4r1K1 w - - 0 1", "Again.", vec!["g1f2".into()], "Same.");
    a.open_practice(vec![ex, ex2]);
    let p = a.dlg.practice.as_ref().unwrap();
    assert!(p.view.counter.starts_with("Position 1 of 2"), "{}", p.view.counter);
    assert!(p.next_enabled);
    play_uci(&mut a, PRACTICE, "g1g2");
    assert!(a.dlg.practice.as_ref().unwrap().view.solved);
    a.dlg_next(PRACTICE);
    assert!(a.dlg.practice.as_ref().unwrap().view.counter.starts_with("Position 2 of 2"));
    assert!(!a.dlg.practice.as_ref().unwrap().next_enabled);
}

#[test]
fn the_post_game_analysis_and_the_rating_history() {
    hermetic_home();
    let (_g, home) = serial();
    reset(&home);
    let (mut a, _d) = app_with_engines("post");
    a.mode_sel = 1;
    a.start_fresh();
    a.aids.nodes = kramnik_ui::analysis_engine::Nodes::default();
    for t in ["e2e4", "e7e5", "d1d2", "g8f6", "d2d3", "f8c5"] {
        assert!(a.play_token(t), "{t}");
    }
    a.game.mode = Mode::Ai;
    a.game.human = Color::W;
    a.game.over = Some(Over::Resign { winner: Color::B });
    a.start_postgame();
    assert!(a.dlg.post.is_some() && a.dlg.show_post);
    assert!(a.dlg.post.as_ref().unwrap().head.starts_with("Analysing the game"));
    wait_for(&mut a, 120, "the evaluations", |a| a.dlg.post.as_ref().unwrap().evals.is_some());
    {
        let p = a.dlg.post.as_ref().unwrap();
        assert_eq!(p.evals.as_ref().unwrap().len(), 7, "one value for the start and after each of six moves");
        assert!(p.head.contains("Suggested opponent:") || p.shown.as_ref().unwrap().suggested.is_none(), "{}", p.head);
        assert!(p.shown.is_some());
    }
    wait_for(&mut a, 120, "the self-capture moments", |a| a.dlg.post.as_ref().unwrap().moments.is_some());
    let (rows, n_ply) = {
        let p = a.dlg.post.as_ref().unwrap();
        assert!(p.kansas.starts_with("Self-capture moments"), "{}", p.kansas);
        assert!(!p.rows.is_empty(), "the queen's self-capture is a moment: {}", p.kansas);
        (p.rows.len(), p.rows[0].ply)
    };
    assert!(rows >= 1);
    a.post_hover(100.0);
    assert!(a.dlg.post.as_ref().unwrap().hover.is_some());
    a.post_moment(0);
    let after = if n_ply + 1 >= a.game.history.len() { None } else { Some(n_ply + 1) };
    assert_eq!(a.review, after, "a click on a moment shows the position after its move");
    a.profile = None;
    a.open_rating();
    assert!(!a.dlg.rating_open && a.note.contains("No rated games yet"));
    let mut pr = Profile::new("Player", 1500, Some(home.join("profile.json")));
    pr.record_at("Daniel Park", 1500, 1.0, "w", 40, "", 1_700_000_000);
    pr.record_at("Grace Liu", 1700, 0.0, "b", 30, "", 1_700_100_000);
    a.profile = Some(pr);
    a.open_rating();
    assert!(a.dlg.rating_open && a.dlg.show_rating);
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    {
        let mut b = st.borrow_mut();
        std::mem::swap(&mut *b, &mut a);
    }
    kramnik_ui::refresh(&win, &st);
    let ok = kramnik_ui::dialogs::with_post_window(|w| {
        assert!(w.get_chart_on() && !w.get_chart_line().is_empty());
        assert_eq!(w.get_moments().row_count(), rows);
        assert!(w.get_head().to_string().len() > 20);
        w.invoke_chart_hover(100.0);
        w.invoke_chart_clicked(100.0);
        assert!(st.borrow().review.is_some(), "the graph click did not move the board");
        w.invoke_moment_picked(0);
        true
    });
    let m1 = kramnik_ui::dialogs::with_post_window(|w| w.get_moments()).unwrap();
    for _ in 0..3 {
        kramnik_ui::refresh(&win, &st);
    }
    let m2 = kramnik_ui::dialogs::with_post_window(|w| w.get_moments()).unwrap();
    assert!(m1 == m2, "a refresh rebuilt the moments list");
    let ok = kramnik_ui::dialogs::with_post_window(|w| {
        w.invoke_text_move(3);
        true
    });
    assert_eq!(ok, Some(true));
    assert_eq!(st.borrow().review, Some(3), "the text's move was not shown");
    {
        let b = st.borrow();
        if let Some(f) = b.dlg.post.as_ref().and_then(|p| p.facts.as_ref()) {
            let (played, best) = b.walkthrough_arrows().expect("a walkthrough arrow at ply 3");
            let u = &f.moves[3].uci;
            assert_eq!(kramnik::sqname(played.0) + &kramnik::sqname(played.1), u[..4]);
            assert_eq!(best.is_some(), f.moves[3].best_move_uci.as_deref().is_some_and(|x| x != u));
        }
    }
    assert_eq!(ok, Some(true));
    let ok = kramnik_ui::dialogs::with_rating_window(|w| {
        assert_eq!(w.get_rows().row_count(), 2);
        assert_eq!(w.get_dots().row_count(), 3, "the start and one point per rated game");
        assert!(w.get_head().to_string().contains("Player"));
        true
    });
    assert_eq!(ok, Some(true));
    let press = |n: &str| {
        kramnik_ui::padlayer::run(&win, &st, vec![("/dev/pad1".to_string(), n.to_string(), false)]);
        kramnik_ui::refresh(&win, &st);
    };
    let points = || kramnik_ui::dialogs::with_post_window(|w| iq_ui::dialogpad::dialog(w, "post", None).points).unwrap();
    let focused = || -> String {
        let id = st.borrow().pads.first().and_then(|(_, d)| d.dialog_focus.id.clone());
        points().into_iter().find(|p| Some(&p.id) == id.as_ref()).map(|p| p.label).unwrap_or_default()
    };
    let pad_to = |label: &str| {
        for _ in 0..60 {
            if focused() == label {
                return;
            }
            press("rb");
        }
        panic!("the pad never reached {label}: {:?}", points().iter().map(|p| p.label.clone()).collect::<Vec<_>>());
    };
    let labels: Vec<String> = points().into_iter().map(|p| p.label).collect();
    for want in ["Game summary", "Close"] {
        assert!(labels.iter().any(|l| l == want), "{want} is a point: {labels:?}");
    }
    assert!(labels.len() > rows, "the moments are points too: {labels:?}");
    press("rb");
    assert_eq!(kramnik_ui::dialogs::with_post_window(|w| w.get_pad_rings().row_count()), Some(1), "the ring is drawn in the window");
    assert_eq!(win.get_pad_rings().row_count(), 0, "and not on the board behind it");
    pad_to("Game summary");
    press("a");
    let labels: Vec<String> = points().into_iter().map(|p| p.label).collect();
    assert!(labels.iter().any(|l| l == "Back to analysis"), "A pressed Game summary: {labels:?}");
    pad_to("Back to analysis");
    press("a");
    assert!(points().iter().any(|p| p.label == "Game summary"), "back to the analysis");
    press("b");
    assert!(!st.borrow().dlg.show_post, "B closed the window");
    st.borrow_mut().close_post();
    let end = Instant::now() + Duration::from_secs(30);
    while !engine_children().is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(50));
    }
    st.borrow_mut().close_down();
    assert!(engine_children().is_empty(), "no engine process is left: {:?}", engine_children());
    kill_children();
}

#[test]
fn the_academy_window_solves_an_exercise_by_clicks() {
    hermetic_home();
    let (_g, home) = serial();
    reset(&home);
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    st.borrow_mut().open_academy();
    kramnik_ui::refresh(&win, &st);
    let ok = kramnik_ui::dialogs::with_academy_window(ACADEMY, |w| {
        assert_eq!(w.get_list().row_count(), kramnik::lessons::lessons().len());
        assert_eq!(w.get_cells().row_count(), 64);
        assert!(w.get_counter().to_string().contains("Find the move"), "{}", w.get_counter());
        assert!(w.get_text().to_string().contains("Two new rules"));
        w.invoke_board_pressed(6, 7);
        w.invoke_board_pressed(6, 6);
        true
    });
    assert_eq!(ok, Some(true));
    let fb = kramnik_ui::dialogs::with_academy_window(ACADEMY, |w| w.get_fb_lead().to_string()).unwrap();
    assert!(fb.contains("yes!"), "{fb}");
    st.borrow_mut().close_down();
    kill_children();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
