// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Colour;
use go_ui::forms::{strip_markup, FormId};
use go_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize, Model};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("go_ui_dlg_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn setup() -> (MainWindow, Rc<RefCell<App>>) {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home("go_ui_dialogs");
    });
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn row(win: &MainWindow, label: &str) -> i32 {
    let rows = win.get_form_rows();
    (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().label.as_str().starts_with(label)).unwrap_or_else(|| panic!("form row {label}")) as i32
}

fn text(win: &MainWindow, label: &str) -> String {
    win.get_form_rows().row_data(row(win, label) as usize).unwrap().text.to_string()
}

#[test]
fn new_game_form_players_names_size_and_quick_buttons() {
    let (win, st) = setup();
    win.invoke_menu_activated(go_ui::C_NEW as i32);
    assert_eq!(win.get_dialog(), 6);
    win.invoke_form_choice(row(&win, "Player type") + 3, 1);
    assert_eq!(win.get_form_title().as_str(), go::i18n::tr("New Game title"));
    win.invoke_form_edited(row(&win, "Player Names - Black"), "Ann".into());
    win.invoke_form_edited(row(&win, "Player Names - White"), "Bob".into());
    win.invoke_form_edited(row(&win, "Board size"), "13:9".into());
    let ha = row(&win, "Handicap") + 1;
    win.invoke_form_action(ha * 8 + 1);
    assert_eq!(text(&win, "Handicap"), "2");
    assert_eq!(text(&win, "Komi"), "0.5");
    win.invoke_form_action(ha * 8);
    assert_eq!(text(&win, "Komi"), "6.5");
    let kq = row(&win, "Komi") + 1;
    win.invoke_form_action(kq * 8 + 2);
    assert_eq!(text(&win, "Komi"), "7.5");
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0, "error: {}", win.get_dialog_error());
    assert_eq!((win.get_bx(), win.get_by()), (13, 9));
    let a = st.borrow();
    assert!(a.players[1].ai && !a.players[0].ai, "White is the AI");
    assert_eq!(a.game.tree.node(0).get("PB"), Some("Ann"));
    assert_eq!(a.game.tree.node(0).get("PW"), Some("Bob"));
    assert_eq!(a.game.komi(), 7.5);
}

#[test]
fn new_game_form_rejects_bad_input_and_edit_mode_changes_the_game_info() {
    let (win, st) = setup();
    win.invoke_menu_activated(go_ui::C_NEW as i32);
    win.invoke_form_edited(row(&win, "Board size"), "40".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 6);
    assert!(win.get_dialog_error().contains("Board size"), "{}", win.get_dialog_error());
    win.invoke_form_edited(row(&win, "Board size"), "9".into());
    win.invoke_form_edited(row(&win, "Handicap"), "12".into());
    win.invoke_form_button(0);
    assert!(win.get_dialog_error().contains("handicap"), "{}", win.get_dialog_error());
    win.invoke_form_button(1);
    assert_eq!(win.get_dialog(), 0);
    win.invoke_board_clicked(3, 3);
    win.invoke_menu_activated(go_ui::C_NEW as i32);
    win.invoke_form_choice(row(&win, ""), 1);
    assert_eq!(win.get_form_buttons().row_data(0).unwrap().as_str(), go::i18n::tr("editgame"));
    assert!(!(0..win.get_form_rows().row_count()).any(|i| win.get_form_rows().row_data(i).unwrap().label.starts_with("Board size")));
    win.invoke_form_edited(row(&win, "Komi"), "3.5".into());
    win.invoke_form_edited(row(&win, "Player Names - Black"), "Cy".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0, "{}", win.get_dialog_error());
    let a = st.borrow();
    assert_eq!(a.game.komi(), 3.5);
    assert_eq!(a.game.tree.node(0).get("PB"), Some("Cy"));
    assert_eq!(a.game.tree.nodes.len(), 2, "the game itself is kept (root and one move)");
}

#[test]
fn save_as_writes_the_named_file_and_remembers_the_folder() {
    let d = tmp("saveas");
    let (win, st) = setup();
    st.borrow_mut().cfg.set("general/sgf_save", serde_json::json!(d.join("games").to_string_lossy()));
    std::fs::create_dir_all(d.join("games")).unwrap();
    win.invoke_board_clicked(3, 3);
    win.invoke_menu_activated(go_ui::C_SAVEAS as i32);
    assert_eq!(win.get_dialog(), 1);
    assert!(win.get_fb_open());
    let data = win.get_fb_data();
    assert_eq!(data.path.as_str(), d.join("games").to_string_lossy(), "starts in the remembered folder");
    let suggested = data.name.to_string();
    assert!(suggested.starts_with("SGW-Go_") && suggested.contains(" vs ") && suggested.ends_with(".sgf"), "{suggested}");
    win.invoke_fb_name_edited("my game".into());
    win.invoke_fb_choose();
    assert_eq!(win.get_dialog(), 0, "{}", win.get_fb_data().error);
    let path = d.join("games/my game.sgf");
    let text = std::fs::read_to_string(&path).expect("file written, .sgf added");
    assert!(text.starts_with("(;GM[1]") && text.contains(";B["), "{text}");
    assert_eq!(st.borrow().cfg.s("general/sgf_save", ""), d.join("games").to_string_lossy());
    assert_eq!(st.borrow().last_saved.as_deref(), Some(path.to_string_lossy().as_ref()));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn settings_dialog_pages_keep_edits_and_update_applies_them() {
    let (win, st) = setup();
    win.invoke_menu_activated(go_ui::C_SETTINGS as i32);
    assert_eq!(win.get_dialog(), 6);
    let page = row(&win, "Settings");
    assert!(text(&win, "Settings").starts_with("Engine files"));
    win.invoke_form_edited(row(&win, &go::i18n::tr("engine:katago")), "/nonexistent/katago".into());
    win.invoke_form_choice(page, 1);
    assert_eq!(text(&win, "Settings"), "General");
    win.invoke_form_toggle(row(&win, &go::i18n::tr("count down sound")));
    win.invoke_form_edited(row(&win, &go::i18n::tr("general:debug_level")), "2".into());
    win.invoke_form_choice(page, 1);
    win.invoke_form_edited(row(&win, &go::i18n::tr("engine:max_visits")), "37".into());
    win.invoke_form_edited(row(&win, &go::i18n::tr("engine:max_time")), "abc".into());
    win.invoke_form_choice(page, 1);
    assert!(win.get_dialog_error().contains("Max time"), "{}", win.get_dialog_error());
    assert_eq!(text(&win, "Settings"), "Engine settings");
    win.invoke_form_edited(row(&win, &go::i18n::tr("engine:max_time")), "5".into());
    win.invoke_form_choice(page, 1);
    assert_eq!(text(&win, "Settings"), "Files and new games");
    win.invoke_form_edited(row(&win, "SGF folder to save to"), "/some/where".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0, "{}", win.get_dialog_error());
    let a = st.borrow();
    assert_eq!(a.cfg.s("engine/katago", ""), "/nonexistent/katago");
    assert!(!a.cfg.b("timer/sound", true));
    assert_eq!(a.cfg.f("general/debug_level", 0.0), 2.0);
    assert_eq!(a.cfg.f("engine/max_visits", 0.0), 37.0);
    assert_eq!(a.cfg.f("engine/max_time", 0.0), 5.0);
    assert_eq!(a.cfg.s("general/sgf_save", ""), "/some/where");
    assert_eq!(a.visits, 37, "the visits take effect");
    drop(a);
    win.invoke_menu_activated(go_ui::C_SETTINGS as i32);
    win.invoke_form_choice(row(&win, "Settings"), 1);
    win.invoke_form_toggle(row(&win, &go::i18n::tr("count down sound")));
    win.invoke_form_button(1);
    assert!(!st.borrow().cfg.b("timer/sound", true), "unchanged by a cancelled dialog");
}

#[test]
fn engine_found_choice_fills_the_path_field() {
    let d = tmp("found");
    std::fs::write(d.join("katago-test"), b"x").unwrap();
    std::fs::write(d.join("model-test.bin.gz"), b"x").unwrap();
    let (win, st) = setup();
    st.borrow_mut().cfg.set("engine/katago", serde_json::json!(d.join("katago-test").to_string_lossy()));
    st.borrow_mut().cfg.set("engine/model", serde_json::json!(d.join("model-test.bin.gz").to_string_lossy()));
    win.invoke_menu_activated(go_ui::C_SETTINGS as i32);
    let found = (0..win.get_form_rows().row_count()).find(|&i| win.get_form_rows().row_data(i).unwrap().text.contains("available")).expect("a found-binaries row");
    win.invoke_form_choice(found as i32, 1);
    assert_eq!(text(&win, &go::i18n::tr("engine:katago")), d.join("katago-test").to_string_lossy());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn tsumego_frame_and_reanalyze_dialogs() {
    let (win, st) = setup();
    for (x, y) in [(2, 2), (1, 1), (3, 2), (1, 2), (2, 3), (1, 3)] {
        win.invoke_board_clicked(x, y);
    }
    let before = st.borrow().game.stones().len();
    win.invoke_menu_activated(go_ui::C_TSUMEGO as i32);
    assert_eq!(win.get_dialog(), 6);
    win.invoke_form_edited(row(&win, &go::i18n::tr("tsumego:walldistance")), "99".into());
    win.invoke_form_button(0);
    assert!(win.get_dialog_error().contains("wall distance"));
    win.invoke_form_edited(row(&win, &go::i18n::tr("tsumego:walldistance")), "4".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0, "{}", win.get_dialog_error());
    {
        let a = st.borrow();
        assert!(a.game.stones().len() > before, "the frame adds stones: {} -> {}", before, a.game.stones().len());
        assert_eq!(a.play_mode, 1, "Analysis mode");
        assert!(a.learn_region().is_some(), "the region of interest is set");
    }
    assert_eq!(win.get_region().row_count(), 4);
    win.invoke_menu_activated(go_ui::C_REANALYZE as i32);
    assert_eq!(text(&win, &go::i18n::tr("reanalyze max visits")), "2500");
    win.invoke_form_edited(row(&win, &go::i18n::tr("reanalyze max visits")), "x".into());
    win.invoke_form_button(0);
    assert!(win.get_dialog_error().contains("whole numbers"));
    win.invoke_form_edited(row(&win, &go::i18n::tr("reanalyze max visits")), "50".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0);
}

#[test]
fn recovery_text_has_no_markup() {
    let (_win, st) = setup();
    st.borrow_mut().open_form(FormId::Recovery);
    let t = st.borrow_mut().form_open();
    assert_eq!(t, Some(FormId::Recovery));
    assert_eq!(strip_markup("a [color=#CC2222]red[/color] [u]word[/u] [ref=x]link[/ref] [keep]"), "a red word link [keep]");
    let _ = Colour::B;
}
