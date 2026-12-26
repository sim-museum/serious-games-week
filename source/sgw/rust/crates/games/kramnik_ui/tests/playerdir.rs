// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::{ComponentHandle, LogicalSize, Model};

const GAME: &str = "[Event \"Test\"]\n[White \"Ann\"]\n[Black \"Bob\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n";

#[test]
fn saves_go_to_sgw_kramnik_chess_and_old_files_are_offered() {
    i_slint_backend_testing::init_no_event_loop();
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("kramnik_pd_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(home.join("data")).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        for k in ["SGW_PLAYER_DIR", "KRAMNIK_PGN_DIR"] {
            std::env::remove_var(k);
        }
    }
    let player = home.join("sgw/Kramnik Chess");
    assert!(!player.exists());
    let old = home.join("old_game.pgn");
    std::fs::write(&old, GAME).unwrap();

    let (win, st) = kramnik_ui::build();
    st.borrow_mut().set_data_dir(&home.join("data"));
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    kramnik_ui::pump_ui(&win, &st);

    win.invoke_load_pgn();
    assert!(win.get_fb_open());
    assert_eq!(win.get_fb_data().path.as_str(), player.to_string_lossy());
    assert!(player.is_dir());
    let d = win.get_fb_data();
    let places: Vec<_> = d.places.iter().map(|p| p.label.to_string()).collect();
    assert_eq!(places[0], "Kramnik games", "{places:?}");
    let at = d.places.iter().position(|p| p.label.as_str() == format!("Earlier games ({})", home.display())).expect("earlier place");
    win.invoke_fb_place(at as i32);
    let rows = win.get_fb_data().rows;
    let at = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().name.as_str() == "old_game.pgn").expect("old_game.pgn listed");
    win.invoke_fb_open_row(at as i32);
    assert!(!win.get_fb_open());
    assert_eq!(st.borrow().game.history.len(), 4, "the old game loaded");
    assert_eq!(std::fs::read_to_string(&old).unwrap(), GAME, "the old file is untouched");

    win.invoke_save_pgn();
    assert_eq!(win.get_fb_data().path.as_str(), player.to_string_lossy());
    win.invoke_fb_name_edited("mine".into());
    win.invoke_fb_choose();
    assert!(!win.get_fb_open());
    let text = std::fs::read_to_string(player.join("mine.pgn")).expect("saved under ~/sgw/Kramnik Chess");
    assert!(text.contains("e4"), "{text}");
    assert!(!home.join("mine.pgn").exists());
    assert_eq!(std::fs::read_to_string(&old).unwrap(), GAME);

    drop(win);
    std::fs::remove_dir_all(&home).unwrap();
}
