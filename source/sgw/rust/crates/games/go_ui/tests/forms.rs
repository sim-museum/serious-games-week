// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Colour;
use go_ui::forms::FormId;
use go_ui::settings::Config;
use go_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize, Model};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("go_ui_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn setup() -> (MainWindow, Rc<RefCell<App>>) {
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    st.borrow_mut().engine_allowed = false;
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn row_index(win: &MainWindow, label: &str) -> i32 {
    let rows = win.get_form_rows();
    (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().label.as_str() == label).unwrap_or_else(|| panic!("form row {label}")) as i32
}

#[test]
fn two_passes_end_the_game_and_resigning_ends_it() {
    hermetic_home();
    let (win, st) = setup();
    win.invoke_pass();
    assert!(st.borrow().end_result().is_none());
    win.invoke_pass();
    {
        let a = st.borrow();
        assert!(a.end_result().is_some(), "two passes end the game");
        assert!(a.status.starts_with("Game ended"), "status: {}", a.status);
        assert!(a.timer.paused);
    }
    win.invoke_menu_activated(go_ui::C_NEW as i32);
    win.invoke_form_button(0);
    win.invoke_board_clicked(3, 3);
    win.invoke_board_clicked(15, 15);
    win.invoke_resign();
    let mut a = st.borrow_mut();
    assert_eq!(a.end_result().as_deref(), Some("W+R"));
    let sgf = a.save_sgf_text().unwrap();
    assert!(sgf.contains("RE[W+R]"), "{sgf}");
    assert!(sgf.contains("PB[") && sgf.contains("Human"), "player names are written: {sgf}");
}

#[test]
fn settings_first_run_import_is_read_only_and_round_trips() {
    hermetic_home();
    let d = tmp("settings");
    let kt = d.join("config.json");
    let json = r#"{"timer": {"main_time": 7, "byo_length": 20, "byo_periods": 3, "minimal_use": 0, "sound": false},
        "ai": {"ai:p:rank": {"kyu_rank": 5, "opening_moves": 10.0}}, "engine": {"katago": "/nonexistent"}, "game": {"komi": 0.5}}"#;
    std::fs::write(&kt, json).unwrap();
    let before = std::fs::read(&kt).unwrap();
    let toml_path = d.join("cfg/sgw/go.toml");
    let c = Config::first_run(&toml_path, Some(&kt));
    assert_eq!(c.f("timer/main_time", 0.0), 7.0);
    assert_eq!(c.f("game/komi", 6.5), 0.5);
    assert_eq!(c.ai("ai:p:rank").get("kyu_rank").and_then(|v| v.as_i64()), Some(5), "int stays an int");
    assert_eq!(c.s("engine/katago", "x"), "", "the engine section is not imported, only its defaults are there");
    assert!(toml_path.is_file(), "go.toml was written");
    assert_eq!(std::fs::read(&kt).unwrap(), before, "the fork's file was not touched");
    std::fs::write(&kt, "{}").unwrap();
    let mut c2 = Config::first_run(&toml_path, Some(&kt));
    assert_eq!(c2.f("timer/main_time", 0.0), 7.0);
    c2.set("timer/main_time", serde_json::json!(12));
    c2.save().unwrap();
    let c3 = Config::load(&toml_path);
    assert_eq!(c3.f("timer/main_time", 0.0), 12.0);
    assert_eq!(c3.ai("ai:p:rank").get("opening_moves").and_then(|v| v.as_f64()), Some(10.0), "float stays a float");
    assert!(c3.ai("ai:default").is_empty() && c3.ai("ai:scoreloss").contains_key("strength"), "defaults fill the rest");
    let a = App::new();
    assert!(a.cfg.path.is_none());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn player_setup_ai_settings_clock_dialogs() {
    hermetic_home();
    let d = tmp("dialogs");
    let (win, st) = setup();
    st.borrow_mut().cfg.path = Some(d.join("go.toml"));
    win.invoke_player_clicked(1);
    assert_eq!(win.get_dialog(), 6);
    assert_eq!(win.get_form_title().as_str(), "Player Setup");
    let rows = win.get_form_rows();
    let white_type = (0..rows.row_count() as i32).rev().find(|&i| rows.row_data(i as usize).unwrap().label.as_str() == "Player type").unwrap();
    win.invoke_form_choice(white_type, 1);
    assert!(st.borrow().player(Colour::W).ai, "White is the AI now");
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_name_w().as_str(), "AI");
    assert!(win.get_sub_w().contains("ai:") || !win.get_sub_w().is_empty());
    win.invoke_dialog_cancel();
    assert_eq!(win.get_dialog(), 0);

    st.borrow_mut().open_form(FormId::Ai);
    go_ui::refresh(&win, &st);
    let strat = row_index(&win, "Select AI");
    let mut guard = 0;
    while !win.get_form_rows().row_data(strat as usize).unwrap().text.as_str().to_lowercase().contains("rank") && guard < 20 {
        win.invoke_form_choice(strat, 1);
        guard += 1;
    }
    let kyu = row_index(&win, "kyu_rank");
    win.invoke_form_edited(kyu, "3".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0, "saved: {}", win.get_dialog_error());
    let saved = Config::load(&d.join("go.toml"));
    let rank_settings = saved.ai("ai:p:rank");
    assert_eq!(rank_settings.get("kyu_rank").and_then(|v| v.as_f64()), Some(3.0));
    st.borrow_mut().open_form(FormId::Ai);
    go_ui::refresh(&win, &st);
    let kyu = row_index(&win, "kyu_rank");
    win.invoke_form_edited(kyu, "abc".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 6, "the form stays open on a bad value");
    assert!(win.get_dialog_error().contains("kyu_rank"));
    win.invoke_dialog_cancel();

    st.borrow_mut().open_form(FormId::Clock);
    go_ui::refresh(&win, &st);
    win.invoke_form_edited(row_index(&win, "Main time (minutes)"), "5".into());
    win.invoke_form_button(0);
    assert_eq!(st.borrow().cfg.f("timer/main_time", 0.0), 5.0);
    {
        let mut a = st.borrow_mut();
        a.timer.paused = false;
        a.step();
        a.step();
        assert!(a.timer.text().starts_with("5:"), "main time counts from 5:00, got {}", a.timer.text());
        assert_eq!(a.timer.periods_text(), "", "no periods while main time runs");
    }
    st.borrow_mut().open_form(FormId::Teacher);
    go_ui::refresh(&win, &st);
    win.invoke_form_edited(row_index(&win, "Point loss thresholds"), "1, 2".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 6);
    win.invoke_dialog_cancel();
    st.borrow_mut().open_form(FormId::Report);
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_dialog(), 6);
    win.invoke_dialog_cancel();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn learn_lesson_and_problem_open() {
    hermetic_home();
    let Some(dir) = go_ui::learn_dir() else {
        eprintln!("SKIP learn_lesson_and_problem_open: no learn folder");
        return;
    };
    let _ = dir;
    let (win, st) = setup();
    let mut a = st.borrow_mut();
    a.learn_open_lesson(0).unwrap();
    assert!(a.status.starts_with("Lesson 1 of"), "{}", a.status);
    assert!(a.game.tree.nodes.len() > 5, "the lesson's steps are in the tree");
    assert!(!a.player(Colour::B).ai && !a.player(Colour::W).ai);
    a.learn_open_problem("easy", 0, false).unwrap();
    assert!(a.status.contains("problem 1 of"), "{}", a.status);
    let start = a.learn_start_node().expect("the framed start node");
    assert_ne!(start, 0, "a corner problem is walled off by the frame");
    assert_eq!(a.game.current, start);
    let to_play = a.game.tree.initial_player(0);
    assert!(a.player(to_play).teaching && !a.player(to_play).ai, "the solver is taught");
    assert!(a.player(to_play.opponent()).ai, "KaTrain answers");
    assert!(a.learn_region().is_some());
    a.learn_open_problem("easy", 0, true).unwrap();
    assert!(a.game.tree.nodes.len() > 3, "the book solution has its variations");
    drop(a);
    win.invoke_menu_activated(go_ui::C_LEARN as i32);
    assert_eq!(win.get_dialog(), 6);
    assert!(win.get_form_rows().row_count() > 10);
    win.invoke_dialog_cancel();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
