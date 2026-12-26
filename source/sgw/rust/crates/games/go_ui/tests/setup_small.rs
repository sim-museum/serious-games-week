// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::engine;
use slint::{ComponentHandle, LogicalSize};
use std::time::{Duration, Instant};

fn run(size: i32, until: i32, adv: f64) {
    let data = std::env::temp_dir().join(format!("go_ui_setup_small_{}_{size}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = engine::discover(false) {
        eprintln!("SKIP setup_small: {e}");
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
        a.new_game(size, "6.5", 0, "japanese").unwrap();
        a.set_player(go::sgf::Colour::B, false, false, None);
        a.set_player(go::sgf::Colour::W, true, false, None);
        a.selfplay_setup(until, adv);
    }
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(300) {
        go_ui::tick(&win, &st);
        std::thread::sleep(Duration::from_millis(100));
        let a = st.borrow();
        if a.selfplay.is_none() && !a.ai_thinking() && a.next_player() == go::sgf::Colour::B && t0.elapsed() > Duration::from_secs(3) {
            break;
        }
    }
    let t1 = Instant::now();
    while t1.elapsed() < Duration::from_secs(60) && !st.borrow().game.tree.analysis_exists(st.borrow().game.current) {
        go_ui::tick(&win, &st);
        std::thread::sleep(Duration::from_millis(100));
    }
    let a = st.borrow();
    let depth = a.game.tree.depth(a.game.current).unwrap_or(0);
    eprintln!("size {size}: depth {depth} next {:?} end {:?} status {:?}", a.next_player(), a.end_result(), a.status);
    assert!(a.game.tree.analysis_exists(a.game.current), "the current position is analysed");
    assert!(a.selfplay.is_none(), "the setup finished");
    assert!(depth <= 15, "the setup stopped at its scaled move number (+1 AI reply): {depth}");
    assert_eq!(a.next_player(), go::sgf::Colour::B, "the human's move");
    assert!(a.end_result().is_none(), "the game is still open: {:?}", a.end_result());
    let cur = a.game.current;
    assert!(!a.game.tree.is_pass(cur).unwrap_or(false), "the position does not end on a pass");
    drop(a);
    if let Some(an) = st.borrow_mut().analyzer.take() {
        an.stop();
    }
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn setup_move_scales_with_the_board() {
    hermetic_home();
    assert_eq!(go_ui::pvplay::setup_until(100, (19, 19)), 100);
    assert_eq!(go_ui::pvplay::setup_until(100, (7, 7)), 14);
    assert_eq!(go_ui::pvplay::setup_until(100, (9, 9)), 22);
    assert_eq!(go_ui::pvplay::setup_until(50, (2, 2)), 2);
}

#[test]
fn setup_on_7x7_leaves_a_playable_game() {
    hermetic_home();
    run(7, 100, 20.0);
}

fn start(size: i32, tag: &str) -> Option<(go_ui::MainWindow, std::rc::Rc<std::cell::RefCell<go_ui::App>>, std::path::PathBuf)> {
    let data = std::env::temp_dir().join(format!("go_ui_small_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = engine::discover(false) {
        eprintln!("SKIP {tag}: {e}");
        return None;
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
        a.new_game(size, "6.5", 0, "japanese").unwrap();
    }
    Some((win, st, data))
}

fn tick_until(win: &go_ui::MainWindow, st: &std::rc::Rc<std::cell::RefCell<go_ui::App>>, secs: u64, done: impl Fn(&go_ui::App) -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(secs) {
        go_ui::tick(win, st);
        if done(&st.borrow()) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

fn stop(st: &std::rc::Rc<std::cell::RefCell<go_ui::App>>, data: &std::path::Path) {
    if let Some(an) = st.borrow_mut().analyzer.take() {
        an.stop();
    }
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn passes_on_7x7_give_a_score() {
    hermetic_home();
    let Some((win, st, data)) = start(7, "score") else { return };
    for (x, y) in [(3, 3), (2, 2), (4, 2), (2, 4), (4, 4)] {
        assert!(st.borrow_mut().play_at(x, y));
        go_ui::tick(&win, &st);
    }
    assert!(st.borrow_mut().pass());
    let p1 = st.borrow().game.current;
    tick_until(&win, &st, 30, |a| a.game.tree.analysis_exists(p1));
    assert!(st.borrow_mut().pass());
    let scored = |a: &go_ui::App| a.end_result().is_some_and(|r| r.starts_with("B+") || r.starts_with("W+"));
    let ok = tick_until(&win, &st, 120, scored);
    let a = st.borrow();
    eprintln!("7x7 passes: end {:?} status {:?}", a.end_result(), a.status);
    let t = &a.game.tree;
    let cur = a.game.current;
    for n in [Some(cur), t.node(cur).parent] .into_iter().flatten() {
        let an = &t.node(n).analysis;
        eprintln!("  node {n}: exists {} complete {} own {:?} score {:?}", t.analysis_exists(n), t.analysis_complete(n), an.ownership.as_ref().map(|o| o.len()), t.score(n));
    }
    assert!(ok, "a score after two passes: {:?}", a.end_result());
    assert!(a.status.starts_with("Game ended: B+") || a.status.starts_with("Game ended: W+"), "the status shows it: {:?}", a.status);
    drop(a);
    stop(&st, &data);
}

#[test]
fn human_like_ai_plays_on_7x7() {
    hermetic_home();
    let Some((win, st, data)) = start(7, "human") else { return };
    {
        let mut a = st.borrow_mut();
        a.set_player(go::sgf::Colour::B, false, false, None);
        a.set_player(go::sgf::Colour::W, true, false, Some("ai:human"));
        assert!(a.play_at(3, 3));
    }
    let replied = |a: &go_ui::App| a.next_player() == go::sgf::Colour::B && !a.ai_thinking();
    let ok = tick_until(&win, &st, 180, replied);
    let analysed = tick_until(&win, &st, 60, |a| a.game.tree.analysis_exists(a.game.current));
    let a = st.borrow();
    eprintln!("7x7 human-like AI: depth {:?} status {:?}", a.game.tree.depth(a.game.current), a.status);
    assert!(ok, "the human-like AI answered: {:?}", a.status);
    assert!(!a.status.contains("Human policy length"), "no 19x19 warning on 7x7: {:?}", a.status);
    assert_eq!(a.game.tree.depth(a.game.current).unwrap_or(0), 2);
    assert!(analysed, "the position after its move is analysed");
    drop(a);
    stop(&st, &data);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
