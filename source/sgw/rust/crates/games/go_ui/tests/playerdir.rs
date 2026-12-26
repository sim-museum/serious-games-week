// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::{ComponentHandle, LogicalSize, Model};

#[test]
fn saves_go_to_sgw_go_and_old_files_are_offered() {
    i_slint_backend_testing::init_no_event_loop();
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("go_pd_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        for k in ["SGW_PLAYER_DIR", "GO_SGF_DIR"] {
            std::env::remove_var(k);
        }
    }
    let player = home.join("sgw/Go");
    assert!(!player.exists());

    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
        a.cfg.set("general/sgf_save", serde_json::json!("./sgfout"));
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    win.invoke_board_clicked(3, 3);

    win.invoke_menu_activated(go_ui::C_SAVEAS as i32);
    assert_eq!(win.get_dialog(), 1);
    assert_eq!(win.get_fb_data().path.as_str(), player.to_string_lossy());
    win.invoke_fb_cancel();
    assert_eq!(win.get_dialog(), 0);

    win.invoke_menu_activated(go_ui::C_SAVE as i32);
    assert_eq!(win.get_dialog(), 1);
    assert_eq!(win.get_fb_data().path.as_str(), player.to_string_lossy());
    let places: Vec<_> = win.get_fb_data().places.iter().map(|p| p.label.to_string()).collect();
    assert_eq!(places[0], "SGF folder", "{places:?}");
    assert!(places.contains(&format!("Earlier games ({})", home.display())), "{places:?}");
    win.invoke_fb_name_edited("mine.sgf".into());
    win.invoke_fb_choose();
    assert_eq!(win.get_dialog(), 0, "{}", win.get_fb_data().error);
    let text = std::fs::read_to_string(player.join("mine.sgf")).expect("saved under ~/sgw/Go");
    assert!(text.starts_with("(;GM[1]"), "{text}");
    assert!(!home.join("mine.sgf").exists());

    let old = home.join("old_game.sgf");
    std::fs::write(&old, &text).unwrap();
    let before = std::fs::read(&old).unwrap();
    win.invoke_menu_activated(go_ui::C_LOAD as i32);
    assert_eq!(win.get_dialog(), 2);
    let d = win.get_fb_data();
    assert_eq!(d.path.as_str(), player.to_string_lossy());
    let at = d.places.iter().position(|p| p.label.starts_with("Earlier games")).expect("earlier place");
    win.invoke_fb_place(at as i32);
    let rows = win.get_fb_data().rows;
    let at = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().name.as_str() == "old_game.sgf").expect("old_game.sgf listed");
    win.invoke_fb_open_row(at as i32);
    assert_eq!(win.get_dialog(), 0, "{}", win.get_fb_data().error);
    assert_eq!(std::fs::read(&old).unwrap(), before, "the old file is untouched");

    drop(win);
    std::fs::remove_dir_all(&home).unwrap();
}
