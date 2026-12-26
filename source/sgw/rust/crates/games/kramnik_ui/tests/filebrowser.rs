// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("kramnik_fb_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn key(win: &kramnik_ui::MainWindow, text: impl Into<SharedString>) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn special(win: &kramnik_ui::MainWindow, k: Key) {
    key(win, char::from(k).to_string());
}

fn type_text(win: &kramnik_ui::MainWindow, s: &str) {
    for c in s.chars() {
        key(win, c.to_string());
    }
}

const GAME: &str = "[Event \"Test\"]\n[White \"Ann\"]\n[Black \"Bob\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n";

#[test]
fn load_and_save_pgn_through_the_file_browser() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let root = scratch("all");
    let data = root.join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(root.join("games/sub")).unwrap();
    std::fs::write(root.join("games/sub/bad.pgn"), "hello, this is not a game\n").unwrap();
    std::fs::write(root.join("games/sub/game1.pgn"), GAME).unwrap();
    std::fs::write(root.join("games/sub/notes.doc"), "hidden by the filter").unwrap();
    unsafe { std::env::set_var("KRAMNIK_PGN_DIR", &root) };

    let (win, st) = kramnik_ui::build();
    st.borrow_mut().set_data_dir(&data);
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    kramnik_ui::pump_ui(&win, &st);

    win.invoke_load_pgn();
    assert!(win.get_fb_open());
    assert_eq!(win.get_fb_data().title.as_str(), "Load PGN");
    assert_eq!(win.get_fb_data().ok_text.as_str(), "Open");
    let rows: Vec<_> = win.get_fb_data().rows.iter().map(|r| (r.name.to_string(), r.is_dir)).collect();
    assert_eq!(rows, [("data".to_string(), true), ("games".to_string(), true)], "folders first, the folder given by KRAMNIK_PGN_DIR");
    special(&win, Key::DownArrow);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    let names: Vec<_> = win.get_fb_data().rows.iter().map(|r| r.name.to_string()).collect();
    assert_eq!(names, ["bad.pgn", "game1.pgn"], "notes.doc is filtered out");
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    assert!(win.get_fb_open(), "a file that is no game keeps the browser open");
    assert_eq!(win.get_fb_data().error.as_str(), "Could not read bad.pgn as a game.");
    assert!(st.borrow().game.history.is_empty());
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    assert_eq!(st.borrow().dialog, 0);
    assert_eq!(st.borrow().game.history.len(), 4, "the game was loaded");
    win.invoke_load_pgn();
    let places: Vec<_> = win.get_fb_data().places.iter().map(|p| p.label.to_string()).collect();
    assert!(places.contains(&"sub".to_string()), "{places:?}");
    special(&win, Key::Escape);
    assert!(!win.get_fb_open(), "Esc closes the browser");
    assert_eq!(st.borrow().dialog, 0);

    win.invoke_save_pgn();
    assert_eq!(win.get_fb_data().title.as_str(), "Save PGN");
    assert!(win.get_fb_data().name.as_str().starts_with("kramnik_") && win.get_fb_data().name.as_str().ends_with(".pgn"));
    type_text(&win, "mine");
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    let saved = root.join("mine.pgn");
    let text = std::fs::read_to_string(&saved).expect("mine.pgn written under the scratch folder");
    assert!(text.contains("e4") && text.contains("[White"), "{text}");
    std::fs::write(&saved, "OLD").unwrap();
    win.invoke_save_pgn();
    type_text(&win, "mine");
    special(&win, Key::Return);
    assert!(win.get_fb_open(), "the overwrite question is up");
    assert_eq!(win.get_fb_data().confirm.as_str(), "mine.pgn already exists. Replace it?");
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "OLD", "nothing written before the answer");
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    assert!(std::fs::read_to_string(&saved).unwrap().contains("[White"));

    drop(win);
    std::fs::remove_dir_all(&root).unwrap();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
