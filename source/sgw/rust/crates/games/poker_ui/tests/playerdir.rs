// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::{ComponentHandle, LogicalSize, Model};

#[test]
fn saves_go_to_sgw_poker_and_old_files_are_offered() {
    i_slint_backend_testing::init_no_event_loop();
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("poker_pd_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        for k in ["SGW_PLAYER_DIR", "POKERIQ_LOG_DIR", "POKERIQ_SHOT_FILES"] {
            std::env::remove_var(k);
        }
    }
    let player = home.join("sgw/Poker");
    assert!(!player.exists());
    assert_eq!(poker_ui::session::log_dir(), player.join("logs"));

    let (win, st) = poker_ui::build_seeded(20261201);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    st.borrow_mut().new_hand();

    win.invoke_key("s".into(), true, false, false, false, false, false);
    assert!(win.get_fb_open());
    assert_eq!(win.get_fb_data().path.as_str(), player.to_string_lossy());
    let places: Vec<_> = win.get_fb_data().places.iter().map(|p| p.label.to_string()).collect();
    assert_eq!(places[0], "Poker games", "{places:?}");
    assert!(places.contains(&format!("Earlier games ({})", home.display())), "{places:?}");
    win.invoke_fb_choose();
    assert!(!win.get_fb_open());
    let note = st.borrow().hub.as_ref().unwrap().note.clone();
    assert!(note.starts_with("Game saved"), "{note}");
    let saved: Vec<_> = std::fs::read_dir(&player).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert!(saved[0].starts_with("pokerIQ_game_") && saved[0].ends_with(".json"));
    assert!(std::fs::read_dir(&home).unwrap().flatten().all(|e| e.file_name() == "sgw"), "nothing in the home folder");

    let old = home.join("old_game.json");
    std::fs::copy(player.join(&saved[0]), &old).unwrap();
    let before = std::fs::read(&old).unwrap();
    win.invoke_key("o".into(), true, false, false, false, false, false);
    assert!(win.get_fb_open());
    let d = win.get_fb_data();
    let names: Vec<_> = d.rows.iter().map(|r| r.name.to_string()).collect();
    assert_eq!(names, [saved[0].clone()], "starts in the player folder");
    let at = d.places.iter().position(|p| p.label.starts_with("Earlier games")).expect("earlier place");
    win.invoke_fb_place(at as i32);
    let rows = win.get_fb_data().rows;
    let at = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().name.as_str() == "old_game.json").expect("old_game.json listed");
    win.invoke_fb_open_row(at as i32);
    assert!(!win.get_fb_open());
    let note = st.borrow().hub.as_ref().unwrap().note.clone();
    assert!(note.starts_with("Loaded game"), "{note}");
    assert_eq!(std::fs::read(&old).unwrap(), before, "the old file is untouched");

    drop(win);
    std::fs::remove_dir_all(&home).unwrap();
}
