// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("poker_fb_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn key(win: &poker_ui::MainWindow, text: impl Into<SharedString>) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn special(win: &poker_ui::MainWindow, k: Key) {
    key(win, char::from(k).to_string());
}

#[test]
fn save_and_load_through_the_file_browser() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let root = scratch("all");
    std::fs::create_dir_all(root.join("saves")).unwrap();
    let (win, st) = poker_ui::build_seeded(20261201);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.files_dir = Some(root.clone());
        a.new_hand();
    }
    let saved = root.join("saves/mine.json");

    win.invoke_key("s".into(), true, false, false, false, false, false);
    assert!(win.get_fb_open(), "Ctrl+S opens the browser");
    assert!(!win.get_hub_open(), "the File dialog waits behind it");
    let d = win.get_fb_data();
    assert_eq!(d.title.as_str(), "Save game");
    assert_eq!(d.ok_text.as_str(), "Save");
    assert!(d.name.as_str().starts_with("pokerIQ_game_") && d.name.as_str().ends_with(".json"));
    assert_eq!(d.rows.row_count(), 1);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    assert!(win.get_fb_data().path.as_str().ends_with("saves"));
    for c in "mine".chars() {
        key(&win, c.to_string());
    }
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    let note = st.borrow().hub.as_ref().unwrap().note.clone();
    assert!(note.starts_with("Game saved"), "{note}");
    let text = std::fs::read_to_string(&saved).expect("mine.json written under the scratch folder");
    assert!(text.contains("\"pokerIQ_save_version\": 1"));

    std::fs::write(&saved, "OLD").unwrap();
    win.invoke_key("s".into(), true, false, false, false, false, false);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    for c in "mine".chars() {
        key(&win, c.to_string());
    }
    special(&win, Key::Return);
    assert!(win.get_fb_open(), "the overwrite question is up");
    assert_eq!(win.get_fb_data().confirm.as_str(), "mine.json already exists. Replace it?");
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "OLD", "nothing written before the answer");
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    assert!(std::fs::read_to_string(&saved).unwrap().contains("pokerIQ_save_version"));

    win.invoke_key("o".into(), true, false, false, false, false, false);
    assert!(win.get_fb_open());
    assert_eq!(win.get_fb_data().title.as_str(), "Load game");
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    let names: Vec<_> = win.get_fb_data().rows.iter().map(|r| r.name.to_string()).collect();
    assert_eq!(names, ["mine.json"]);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    assert!(!win.get_fb_open());
    let note = st.borrow().hub.as_ref().unwrap().note.clone();
    assert!(note.starts_with("Loaded game"), "{note}");

    win.invoke_key("o".into(), true, false, false, false, false, false);
    assert!(win.get_fb_open());
    special(&win, Key::Escape);
    assert!(!win.get_fb_open() && !win.get_hub_open());
    assert!(st.borrow().hub.is_none());

    drop(win);
    std::fs::remove_dir_all(&root).unwrap();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
