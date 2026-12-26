// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("go_fb_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn key(win: &go_ui::MainWindow, text: impl Into<SharedString>) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn special(win: &go_ui::MainWindow, k: Key) {
    key(win, char::from(k).to_string());
}

#[test]
fn load_and_save_sgf_through_the_file_browser() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let root = scratch("all");
    std::fs::create_dir_all(root.join("games/sub")).unwrap();
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/tree_game.sgf");
    std::fs::copy(sample, root.join("games/sub/tree_game.sgf")).unwrap();
    std::fs::write(root.join("games/sub/readme.txt"), "not listed").unwrap();
    let want_nodes = go::sgf::parse_sgf_bytes(&std::fs::read(sample).unwrap()).unwrap().nodes_in_tree().len();

    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
        a.sgf_dir = Some(root.display().to_string());
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();

    win.invoke_menu_activated(go_ui::C_LOAD as i32);
    assert!(win.get_fb_open());
    assert_eq!(win.get_fb_data().title.as_str(), "Load SGF");
    assert_eq!(win.get_fb_data().ok_text.as_str(), "Open");
    assert!(win.get_load_rewind() && !win.get_load_fast(), "the two Load options are there");
    let rows: Vec<_> = win.get_fb_data().rows.iter().map(|r| (r.name.to_string(), r.is_dir)).collect();
    assert_eq!(rows, [("games".to_string(), true)]);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    let names: Vec<_> = win.get_fb_data().rows.iter().map(|r| r.name.to_string()).collect();
    assert_eq!(names, ["tree_game.sgf"], "readme.txt is filtered out");
    assert!(win.get_fb_data().path.as_str().ends_with("games/sub"));
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    assert_eq!(win.get_dialog(), 0, "{}", win.get_fb_data().error);
    assert_eq!(st.borrow().game.tree.nodes_in_tree().len(), want_nodes, "the game was loaded");
    assert!(st.borrow().recent_folders().iter().any(|d| d.ends_with("games/sub")));

    win.invoke_menu_activated(go_ui::C_SAVE as i32);
    assert_eq!(win.get_fb_data().title.as_str(), "Save SGF");
    assert_eq!(win.get_fb_data().name.as_str(), "tree_game.sgf");
    for c in "copy".chars() {
        key(&win, c.to_string());
    }
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    let saved = root.join("games/sub/copy.sgf");
    assert!(std::fs::read_to_string(&saved).expect("copy.sgf written").starts_with("(;"));
    std::fs::write(&saved, "OLD").unwrap();
    win.invoke_menu_activated(go_ui::C_SAVE as i32);
    for c in "copy".chars() {
        key(&win, c.to_string());
    }
    special(&win, Key::Return);
    assert!(win.get_fb_open(), "the overwrite question is up");
    assert_eq!(win.get_fb_data().confirm.as_str(), "copy.sgf already exists. Replace it?");
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "OLD");
    special(&win, Key::Escape);
    assert!(win.get_fb_open() && win.get_fb_data().confirm.is_empty());
    special(&win, Key::Return);
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    assert!(std::fs::read_to_string(&saved).unwrap().starts_with("(;"));

    drop(win);
    std::fs::remove_dir_all(&root).unwrap();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
