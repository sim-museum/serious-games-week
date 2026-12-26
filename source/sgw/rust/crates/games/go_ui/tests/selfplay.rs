// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::engine;
use slint::{ComponentHandle, LogicalSize};
use std::time::{Duration, Instant};

#[test]
fn real_katago_plays_a_few_moves_to_the_end() {
    hermetic_home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
    }
    let data = std::env::temp_dir().join(format!("go_ui_selfplay_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = engine::discover(false) {
        eprintln!("SKIP real_katago_plays_a_few_moves_to_the_end: {e}");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.visits = 8;
        a.cfg.path = None;
    }
    win.invoke_menu_activated(go_ui::C_PLAYTOEND as i32);
    assert!(st.borrow().selfplay.is_some());
    let start = st.borrow().game.current;
    let depth_of_tip = |st: &std::rc::Rc<std::cell::RefCell<go_ui::App>>| {
        let a = st.borrow();
        let t = &a.game.tree;
        let mut n = start;
        let mut d = 0;
        while let Some(&c) = t.node(n).children.first() {
            n = c;
            d += 1;
        }
        d
    };
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(240) && depth_of_tip(&st) < 4 {
        go_ui::tick(&win, &st);
        std::thread::sleep(Duration::from_millis(100));
    }
    let d = depth_of_tip(&st);
    let status = st.borrow().status.clone();
    win.invoke_menu_activated(go_ui::C_STOP as i32);
    assert!(st.borrow().selfplay.is_none());
    let an = st.borrow_mut().analyzer.take();
    if let Some(an) = &an {
        an.stop();
        assert!(!an.engine.check_alive(), "KataGo was terminated");
    }
    let _ = std::fs::remove_dir_all(&data);
    assert!(d >= 4, "self-play made {d} moves in 240 s; status: {status}");
    assert_eq!(st.borrow().game.current, start, "the board stays where it was");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
