// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::{ComponentHandle, LogicalSize};
use std::time::{Duration, Instant};

#[test]
fn g2_teaching_undo_says_the_points_lost() {
    hermetic_home();
    let msg = go::i18n::trf("teaching undo message", &[("move", go::i18n::Arg::S("A1".into())), ("points_lost", go::i18n::Arg::F(4.25))]);
    eprintln!("message: {msg}");
    assert!(msg.contains("A1") && msg.contains("4.2") || msg.contains("4.3"), "the message names the move and the loss: {msg}");
    let data = std::path::PathBuf::from(std::env::var("TEST_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().display().to_string()))
        .join(format!("go_teaching_undo_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = go_ui::engine::discover(false) {
        eprintln!("SKIP teaching_undo: {e}");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.visits = 64;
        a.cfg.path = None;
        a.new_game(7, "7.5", 0, "japanese").unwrap();
        a.set_player(go::sgf::Colour::B, false, true, None);
        a.set_player(go::sgf::Colour::W, true, false, None);
        a.start_engine();
    }
    assert!(st.borrow_mut().play_at(0, 0));
    let t0 = Instant::now();
    let mut status = String::new();
    while t0.elapsed() < Duration::from_secs(120) {
        go_ui::tick(&win, &st);
        std::thread::sleep(Duration::from_millis(100));
        status = st.borrow().status.clone();
        if status.contains("Undid") || st.borrow().game.tree.node(st.borrow().game.current).children.len() > 0 {
            break;
        }
        if st.borrow().game.current == go::sgf::Tree::ROOT && t0.elapsed() > Duration::from_secs(1) {
            go_ui::refresh(&win, &st);
        }
    }
    let cur = st.borrow().game.current;
    eprintln!("after {:.1} s: current {cur}, status {status:?}, window status {:?}", t0.elapsed().as_secs_f64(), win.get_status().to_string());
    assert!(status.contains("Undid move A1") || status.contains("Undid move"), "the take-back is explained: {status:?}");
    assert!(win.get_status().contains("points"), "and shown in the window: {:?}", win.get_status().to_string());
    assert!(st.borrow_mut().play_at(3, 3));
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(120) {
        go_ui::tick(&win, &st);
        std::thread::sleep(Duration::from_millis(100));
        let a = st.borrow();
        if a.next_player() == go::sgf::Colour::B && !a.ai_thinking() && a.game.current != go::sgf::Tree::ROOT {
            break;
        }
    }
    st.borrow_mut().undo();
    go_ui::refresh(&win, &st);
    let s = st.borrow().status.clone();
    eprintln!("after Undo: {s:?}");
    assert!(s.starts_with("Took back D4: it lost ") && s.ends_with(" points."), "Undo says what the move lost: {s:?}");
    assert_eq!(st.borrow().game.current, go::sgf::Tree::ROOT, "both moves taken back");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
