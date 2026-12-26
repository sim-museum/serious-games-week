// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Colour;
use go_ui::engine;
use slint::{ComponentHandle, LogicalSize};
use std::time::{Duration, Instant};

#[cfg(not(windows))]
fn pid_alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}
#[cfg(windows)]
fn pid_alive(pid: u32) -> bool {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn GetExitCodeProcess(h: *mut c_void, code: *mut u32) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    unsafe {
        let h = OpenProcess(0x1000, 0, pid);
        if h.is_null() {
            return false;
        }
        let mut code = 0u32;
        let ok = GetExitCodeProcess(h, &mut code);
        CloseHandle(h);
        ok != 0 && code == 259
    }
}

#[test]
fn six_moves_against_an_ai_strategy() {
    hermetic_home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
    }
    let data = std::env::temp_dir().join(format!("go_ui_ai_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = engine::discover(false) {
        eprintln!("SKIP six_moves_against_an_ai_strategy: {e}");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.visits = 12;
        a.new_game(9, "7", 0, "japanese").unwrap();
        a.set_player(Colour::W, true, false, Some("ai:default"));
        assert!(a.player(Colour::W).ai && !a.player(Colour::B).ai);
        assert!(a.analyzer.is_some(), "choosing an AI starts the engine");
    }
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_name_w().as_str(), "AI", "the player box shows the type");
    let an = st.borrow().analyzer.clone().unwrap();
    let pid = an.pid.expect("the engine's PID");
    assert!(pid_alive(pid));

    {
        let mut a = st.borrow_mut();
        a.new_game(13, "7", 0, "japanese").unwrap();
        a.set_player(Colour::W, true, false, Some("ai:default"));
        a.request_analysis();
        a.new_game(9, "7", 0, "japanese").unwrap();
        a.set_player(Colour::W, false, false, None);
    }
    win.invoke_board_clicked(4, 4);
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(4) {
        go_ui::tick(&win, &st);
        std::thread::sleep(Duration::from_millis(100));
    }
    {
        let a = st.borrow();
        for n in [0, 1] {
            if let Some(o) = &a.game.tree.node(n).analysis.ownership {
                assert_eq!(o.len(), 81, "an answer of the earlier game was applied to the new one (node {n})");
            }
        }
    }

    {
        let mut a = st.borrow_mut();
        a.new_game(9, "7", 0, "japanese").unwrap();
        a.set_player(Colour::W, true, false, Some("ai:default"));
    }
    let points = [(4, 4), (2, 2), (6, 6), (2, 6), (6, 2), (4, 6), (4, 2), (1, 4), (7, 4)];
    let mut humans = 0;
    for (x, y) in points {
        if humans == 6 {
            break;
        }
        let before = st.borrow().game.tree.nodes.len();
        let t = Instant::now();
        win.invoke_board_clicked(x, y);
        assert!(t.elapsed() < Duration::from_millis(900), "the click returned at once (the AI thinks on a worker)");
        if st.borrow().game.tree.nodes.len() == before {
            continue;
        }
        humans += 1;
        assert!(st.borrow().ai_thinking() || st.borrow().game.current != 0, "the AI was asked");
        let t0 = Instant::now();
        loop {
            go_ui::tick(&win, &st);
            let a = st.borrow();
            if a.game.tree.nodes.len() >= before + 2 && !a.ai_thinking() {
                break;
            }
            assert!(!a.status.starts_with("AI move failed"), "{}", a.status);
            assert!(t0.elapsed() < Duration::from_secs(240), "no AI reply after 240 s; status: {}", a.status);
            drop(a);
            std::thread::sleep(Duration::from_millis(100));
        }
        let a = st.borrow();
        let reply = a.game.current;
        assert_eq!(a.game.tree.player(reply), Colour::W, "the reply is White's");
        let mv = a.game.tree.single_move(reply).unwrap().expect("a move");
        assert!(mv.is_pass() || a.game.board_size().is_ok_and(|(bx, by)| mv.coords.is_some_and(|(cx, cy)| cx < bx && cy < by)));
    }
    assert_eq!(humans, 6);
    assert_eq!(st.borrow().game.tree.depth(st.borrow().game.current).unwrap(), 12, "6 human + 6 AI moves");

    st.borrow_mut().shutdown();
    assert!(!an.engine.check_alive(), "KataGo was terminated");
    let t0 = Instant::now();
    while pid_alive(pid) && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!pid_alive(pid), "KataGo process {pid} is gone");
}

#[test]
fn teaching_mode_takes_back_a_bad_move() {
    hermetic_home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
    }
    let data = std::env::temp_dir().join(format!("go_ui_ai_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = engine::discover(false) {
        eprintln!("SKIP teaching test: {e}");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.visits = 12;
        a.new_game(9, "7", 0, "japanese").unwrap();
        a.set_player(Colour::B, false, true, None);
        a.set_player(Colour::W, true, false, Some("ai:default"));
    }
    let an = st.borrow().analyzer.clone().expect("teaching starts the engine");
    win.invoke_board_clicked(0, 0);
    assert_eq!(st.borrow().game.current, 1);
    let t0 = Instant::now();
    loop {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        if a.game.current == 0 {
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(240), "the bad move was not taken back; status: {}", a.status);
        drop(a);
        std::thread::sleep(Duration::from_millis(100));
    }
    {
        let a = st.borrow();
        assert_eq!(a.game.tree.node(1).auto_undo, Some(true), "marked as undone");
        assert!(a.status.starts_with("Undid move"), "status: {}", a.status);
        assert!(!a.ai_thinking(), "the taken-back move is not answered");
        assert!(a.end_result().is_none(), "no resignation in the opening");
    }
    st.borrow_mut().shutdown();
    assert!(!an.engine.check_alive());
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
