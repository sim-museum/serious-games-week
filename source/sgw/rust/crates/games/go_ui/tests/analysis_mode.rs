// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};

fn click(win: &go_ui::MainWindow, x: f32, y: f32) {
    let w = win.window();
    let position = LogicalPosition::new(x, y);
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

#[test]
fn g1_the_analysis_tab_switches_the_aids_and_shows_the_move_tree() {
    hermetic_home();
    let dir = std::path::PathBuf::from(std::env::var("TEST_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().display().to_string()))
        .join(format!("go_analysis_mode_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    unsafe { std::env::set_var("GO_DATA_DIR", &dir) };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    let cfg_path = dir.join("go.toml");
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.engine_allowed = false;
        a.cfg.path = Some(cfg_path.clone());
        a.new_game(9, "6.5", 0, "japanese").unwrap();
        a.set_player(go::sgf::Colour::B, false, false, None);
        a.set_player(go::sgf::Colour::W, false, false, None);
        for (x, y) in [(2, 2), (6, 6), (2, 6)] {
            assert!(a.play_at(x, y));
        }
    }
    go_ui::refresh(&win, &st);
    assert_eq!(st.borrow().play_mode, 0);
    let play_aids = st.borrow().aids;
    assert!(!play_aids.dots && !play_aids.top && !play_aids.own, "Play starts with the fork's play aids");
    let (px, pw) = (win.get_panel_x(), win.get_panel_w());
    click(&win, px + 20.0 + (pw - 40.0) * 0.75, 14.0 + 18.0);
    go_ui::refresh(&win, &st);
    let a = st.borrow().aids;
    assert_eq!(st.borrow().play_mode, 1, "the Analysis tab selects Analysis mode");
    assert!(a.dots && a.top && a.own && a.next, "Analysis shows dots, top moves and territory: {a:?}");
    let nodes = win.get_mt_nodes().row_count();
    assert!(nodes >= 4, "the move tree in the clock's place: {nodes} nodes (root + 3 moves)");
    let ring = (0..nodes).filter(|&i| win.get_mt_nodes().row_data(i).unwrap().ring).count();
    assert_eq!(ring, 1, "the current move is ringed");
    st.borrow_mut().aids.policy = true;
    click(&win, px + 20.0 + (pw - 40.0) * 0.25, 14.0 + 18.0);
    go_ui::refresh(&win, &st);
    assert_eq!(st.borrow().play_mode, 0);
    assert_eq!(st.borrow().aids, play_aids, "Play's aids come back");
    click(&win, px + 20.0 + (pw - 40.0) * 0.75, 14.0 + 18.0);
    assert!(st.borrow().aids.policy, "Analysis keeps the policy aid ticked there");
    let saved = std::fs::read_to_string(&cfg_path).unwrap_or_default();
    assert!(saved.contains("analysis_controls"), "saved under ui_state: {saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
