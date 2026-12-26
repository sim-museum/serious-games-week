// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::sync::Mutex;
use std::time::{Duration, Instant};

use common::*;
use kramnik::uci_engine::EngineEnv;
use kramnik::{Color, Over};
use kramnik_ui::play::{Confirm, find_root};
use kramnik_ui::App;

static ENGINE: Mutex<()> = Mutex::new(());

fn play_ten_plies(a: &mut App) {
    let mine = ["a2a3", "h2h3", "b2b3", "g2g3", "c2c3"];
    for (n, t) in mine.iter().enumerate() {
        assert_eq!(a.game.history.len(), n * 2);
        let t0 = Instant::now();
        let ok = a.play_token(t);
        assert!(ok || { let m = a.game.legal()[0]; a.play(m); true });
        assert!(t0.elapsed() < Duration::from_millis(400), "the UI thread must not wait for the engine ({:?})", t0.elapsed());
        assert!(a.thinking, "the computer thinks after the player's move");
        wait_for(a, 60, "the computer's move", |a| a.game.history.len() >= n * 2 + 2);
    }
    assert_eq!(a.game.history.len(), 10);
}

#[test]
fn real_engine_plays_ten_plies_legally_off_the_ui_thread() {
    hermetic_home();
    let _g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    let (mut a, _dir) = app_with_engines("real");
    assert!(a.env.available(), "the real engine files are under {:?}", a.env.root);
    assert!(!a.people.is_empty(), "the opponent list is filled");
    a.opp = weakest_fsf(&a);
    a.mode_sel = 0;
    a.side_sel = 0;
    a.preset = 0;
    a.start_fresh();
    assert!(a.engine.is_some(), "the personality's engine process is running");
    assert_eq!(a.playing.as_deref(), Some(a.people[a.opp].name.as_str()));
    play_ten_plies(&mut a);
    assert_history_legal(&a);
    assert!(a.engine_moves >= 3, "the engine (not the book) answered: {} engine moves, {} book", a.engine_moves, a.book_moves);
    a.close_down();
}

#[test]
fn house_engine_plays_when_the_binary_is_missing() {
    hermetic_home();
    let mut env = EngineEnv::new(find_root());
    env.binary = "/nonexistent/none/fairy-stockfish-kramnik".into();
    assert!(!env.available());
    let mut a = App::new();
    a.set_data_dir(&temp_dir("fallback"));
    a.configure_engines(env);
    assert!(a.people.is_empty(), "no engine binary: no personalities offered");
    assert_eq!(a.who_labels(), vec!["Kramnik Chess classic (engine not built)".to_string()]);
    assert!(a.blurb().contains("own engine at full strength"));
    a.mode_sel = 0;
    a.side_sel = 0;
    a.start_fresh();
    assert!(a.engine.is_none());
    play_ten_plies(&mut a);
    assert_history_legal(&a);
    assert!(a.engine_moves >= 3, "the house engine answered: {}", a.engine_moves);
}

#[test]
fn computer_declines_an_early_draw_offer_in_the_book() {
    hermetic_home();
    let mut env = EngineEnv::new(find_root());
    env.binary = "/nonexistent/none/x".into();
    let mut a = App::new();
    a.set_data_dir(&temp_dir("draw"));
    a.configure_engines(env);
    a.mode_sel = 0;
    a.start_fresh();
    a.offer_draw();
    assert!(a.game.ai.p_offer_pending);
    assert!(a.note.starts_with("Draw offered"), "{}", a.note);
    assert!(a.play_token("e2e4"));
    wait_for(&mut a, 20, "the book reply", |a| a.game.history.len() >= 2);
    assert!(a.note.contains("declines your draw offer"), "{}", a.note);
    assert!(a.game.over.is_none());
    a.note.clear();
    a.play_token("g1f3");
    a.offer_draw();
    assert_eq!(a.note, "");
}

#[test]
fn computer_vs_computer_plays_by_itself() {
    hermetic_home();
    let mut env = EngineEnv::new(find_root());
    env.binary = "/nonexistent/none/x".into();
    let mut a = App::new();
    a.set_data_dir(&temp_dir("cvc"));
    a.configure_engines(env);
    a.mode_sel = 2;
    a.start_fresh();
    assert_eq!(a.game.mode, kramnik::Mode::SelfPlay);
    wait_for(&mut a, 40, "six plies by the computer", |a| a.game.history.len() >= 6);
    assert_history_legal(&a);
    a.offer_draw();
    assert_eq!(a.note, "You are only watching — they decide.");
}

#[test]
fn rated_game_profile_no_takebacks_adjourn_and_resume() {
    hermetic_home();
    let _g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    let (mut a, dir) = app_with_engines("rated");
    a.opp = weakest_fsf(&a);
    let opp = a.people[a.opp].clone();
    a.preset = 0;
    a.rated_box = true;
    a.mode_sel = 0;
    a.new_game();
    assert!(matches!(a.confirm, Some(Confirm::Experience(2))), "the first rated game asks about experience");
    assert!(a.blurb().contains("Your first rated game"));
    a.answer(0);
    let pr = a.profile.clone().expect("a profile was made");
    assert_eq!(pr.rating, 1500);
    assert!(dir.join("profile.json").exists(), "the profile is saved in the data folder");
    assert!(a.rated.is_some());
    assert_eq!(a.note, "Rated games are timed: 10 minutes each, plus 3 seconds a move.");
    assert!(a.clock.timed());
    let b = a.blurb();
    assert!(b.contains("loss") && b.contains("draw") && b.contains("win"), "{b}");
    assert_eq!(pr.preview(opp.rating as i64).len(), 3);
    assert!(a.play_token("a2a3"));
    assert!(a.advice_off());
    a.undo();
    assert_eq!(a.note, "No take-backs in a rated game.");
    assert_eq!(a.game.history.len(), 1);
    a.new_game();
    assert!(matches!(a.confirm, Some(Confirm::RatedUnfinished)));
    a.answer(0);
    assert!(dir.join("adjourned.json").exists());
    assert!(matches!(a.confirm, Some(Confirm::Resume(_))), "{:?}", a.confirm);
    a.answer(0);
    assert_eq!(a.game.history.len(), 1);
    assert_eq!(a.game.history[0].san, "a3");
    assert!(a.rated.as_ref().is_some_and(|r| !r.recorded && r.opponent == opp.name));
    assert!(!dir.join("adjourned.json").exists(), "the adjourned game is consumed");
    assert!(a.note.starts_with("Resumed: rated game against"));
    a.resign();
    assert!(matches!(a.game.over, Some(Over::Resign { winner: Color::B })));
    let pr = a.profile.clone().unwrap();
    assert_eq!(pr.games, 1);
    assert!(pr.rating < 1500, "{}", pr.rating);
    let again = kramnik::rating::Profile::load(Some(&dir.join("profile.json"))).unwrap();
    assert_eq!((again.games, again.rating), (pr.games, pr.rating));
    assert!(a.note.starts_with("Rated:"), "{}", a.note);
    a.close_down();
}

#[test]
fn closing_adjourns_a_rated_game_and_resign_in_the_box_is_a_loss() {
    hermetic_home();
    let _g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    let (mut a, dir) = app_with_engines("rated2");
    a.opp = weakest_fsf(&a);
    a.rated_box = true;
    a.mode_sel = 0;
    a.profile = Some(kramnik::rating::Profile::new("T", 1400, Some(dir.join("profile.json"))));
    a.profile.as_ref().unwrap().save().unwrap();
    a.start_fresh();
    assert!(a.rated.is_some());
    a.play_token("h2h3");
    a.close_down();
    assert!(dir.join("adjourned.json").exists(), "closing the window adjourns it");
    let (mut b, _) = app_with_engines("rated3");
    b.set_data_dir(&dir);
    b.opp = weakest_fsf(&b);
    b.rated_box = true;
    b.mode_sel = 0;
    b.new_game();
    assert!(matches!(b.confirm, Some(Confirm::Resume(_))));
    b.answer(0);
    assert_eq!(b.game.history.len(), 1);
    b.new_game();
    assert!(matches!(b.confirm, Some(Confirm::RatedUnfinished)));
    b.answer(1);
    assert_eq!(b.profile.as_ref().unwrap().games, 1);
    assert!(b.profile.as_ref().unwrap().rating < 1400);
    b.close_down();
}

#[test]
fn the_opponent_chooser_filters_and_shows_biographies() {
    hermetic_home();
    let (mut a, _d) = app_with_engines("chooser");
    assert!(a.people.len() >= 10, "{} opponents", a.people.len());
    a.open_chooser();
    assert_eq!(a.dialog, 3);
    let all = a.chooser.rows.len();
    assert_eq!(all, a.people.len());
    assert_eq!(a.chooser.sel, Some(a.opp), "the current opponent is highlighted");
    a.chooser.lo = 1400;
    a.chooser.hi = 1800;
    a.chooser_refill(None);
    assert!(a.chooser.rows.len() < all && !a.chooser.rows.is_empty());
    assert!(a.chooser.rows.iter().all(|&i| (1400..=1800).contains(&a.people[i].rating)));
    a.chooser.lo = 0;
    a.chooser.hi = 3000;
    let style_word = a.people.iter().find_map(|p| p.style.split_whitespace().next().map(str::to_lowercase)).unwrap();
    a.chooser.query = style_word.clone();
    a.chooser_refill(None);
    assert!(!a.chooser.rows.is_empty());
    assert!(a.chooser.rows.iter().all(|&i| a.people[i].name.to_lowercase().contains(&style_word) || a.people[i].style.to_lowercase().contains(&style_word)));
    a.chooser.query.clear();
    let grouped = !kramnik::fixes::on(kramnik::fixes::Fix::NoOpponentCategories);
    a.chooser.kind = 1;
    a.chooser_refill(None);
    if grouped {
        assert!(a.chooser.rows.iter().all(|&i| a.people[i].kansas > 0));
    } else {
        assert_eq!(a.chooser.rows.len(), all);
    }
    a.chooser.kind = 2;
    a.chooser_refill(None);
    if grouped {
        assert!(a.chooser.rows.iter().all(|&i| matches!(a.people[i].engine, kramnik::personalities::EngineKind::Leela)));
    } else {
        assert_eq!(a.chooser.rows.len(), all);
    }
    a.chooser.kind = 0;
    a.chooser_refill(None);
    let target = a.chooser.rows[0];
    a.chooser.sel = Some(target);
    a.chooser_ok();
    assert_eq!((a.opp, a.dialog), (target, 0));
    assert!(a.people.iter().all(|p| !p.bio.is_empty() || p.engine != kramnik::personalities::EngineKind::Fsf || p.rating > 0));
}

#[test]
fn the_chooser_dialog_works_on_the_real_window() {
    hermetic_home();
    use slint::{ComponentHandle, LogicalSize, Model};
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&temp_dir("chooser_win"));
        a.configure_engines(EngineEnv::new(find_root()));
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    kramnik_ui::pump_ui(&win, &st);
    win.invoke_mode_picked(0);
    assert_eq!(st.borrow().mode_sel, 0);
    win.invoke_choose_opponent();
    assert_eq!(win.get_dialog(), 3);
    let n = win.get_chooser_rows().row_count();
    assert!(n >= 10);
    assert_eq!(win.get_opponent_kinds(), !kramnik::fixes::on(kramnik::fixes::Fix::NoOpponentCategories));
    assert!(!win.get_bio_name().is_empty() && win.get_bio_rating().starts_with("Rated "));
    win.set_chooser_lo(1600);
    win.invoke_chooser_changed();
    assert!(win.get_chooser_rows().row_count() < n);
    win.invoke_chooser_pick(0);
    let name = win.get_chooser_rows().row_data(0).unwrap().name.to_string();
    win.invoke_dialog_ok();
    assert_eq!(win.get_dialog(), 0);
    assert_eq!(st.borrow().opponent().unwrap().name, name);
    assert!(win.get_who_list().row_data(win.get_who_index() as usize).unwrap().starts_with(&name));
    assert!(win.get_blurb().contains(&name));
    win.invoke_rated_toggled(true);
    assert!(win.get_blurb().contains("Your first rated game"));
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}

#[test]
fn a_fresh_install_plays_the_computer_on_a_running_10_plus_3_clock() {
    hermetic_home();
    let mut env = EngineEnv::new(find_root());
    env.binary = "/nonexistent/none/fairy-stockfish-kramnik".into();
    let mut a = App::new();
    a.set_data_dir(&temp_dir("tc"));
    a.configure_engines(env);
    a.mode_sel = 0;
    a.side_sel = 0;
    a.start_fresh();
    assert_eq!(a.clock.control, kramnik_ui::clock::Control::Fischer(10, 3));
    assert_eq!(a.clock.running(), Some(0), "White's clock runs from the first move");
    assert_eq!(a.clock.increment_ms(), 3000);
}

#[test]
fn the_computer_keeps_time_on_10_plus_3() {
    use kramnik::uci_engine::UciClock;
    use kramnik_ui::play::think_time;
    for u in [0.0, 0.5, 1.0] {
        let mut left = 600_000.0f64;
        let mut least = left;
        for mv in 0..150usize {
            let c = UciClock { wtime: left as i64, btime: 600_000, winc: 3000, binc: 3000 };
            let t = think_time(Some(c), Color::W, 2 * mv, u) * 1000.0;
            assert!(t >= 400.0 && t < left, "u {u}, move {mv}: {t} ms of {left}");
            left += 3000.0 - t;
            least = least.min(left);
        }
        assert!(least > 3000.0, "u {u}: down to {least} ms");
        if u == 0.5 {
            assert!(left > 20_000.0, "u {u}: {left} ms left after 150 moves");
        }
    }
    let c = UciClock { wtime: 600_000, btime: 600_000, winc: 3000, binc: 3000 };
    assert!(think_time(Some(c), Color::W, 0, 1.0) <= 48.0);
}
