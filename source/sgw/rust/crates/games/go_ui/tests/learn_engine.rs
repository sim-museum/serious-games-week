// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Move;
use go_ui::engine;
use go_ui::forms::FormId;
use slint::{ComponentHandle, LogicalSize};
use std::sync::Mutex;
use std::time::{Duration, Instant};

static ONE_ENGINE: Mutex<()> = Mutex::new(());

fn pid_alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

fn env(name: &str) -> Option<std::path::PathBuf> {
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
    }
    let data = std::env::temp_dir().join(format!("go_ui_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_DATA_DIR", &data);
    }
    match engine::discover(false) {
        Ok(_) => Some(data),
        Err(e) => {
            eprintln!("SKIP {name}: {e}");
            None
        }
    }
}

fn wait_until(secs: u64, mut f: impl FnMut() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(secs) {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

#[test]
fn solved_message_without_an_engine() {
    hermetic_home();
    if go_ui::learn_dir().is_none() {
        eprintln!("SKIP: no Learn files");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    let mut a = st.borrow_mut();
    a.engine_allowed = false;
    a.cfg.path = None;
    a.learn_open_problem("easy", 0, false).unwrap();
    let [xmin, xmax, ymin, ymax] = a.learn_region().expect("the problem has a region");
    let start = a.learn_start_node().expect("framed start");
    let solver = a.game.tree.next_player(start);
    let (x, y) = (xmin..=xmax).flat_map(|x| (ymin..=ymax).map(move |y| (x, y))).find(|&(x, y)| a.game.board[y as usize][x as usize] < 0).expect("an empty point in the region");
    assert!(a.play_at(x, y), "the solver's move is accepted");
    a.game.play(Move::pass(solver.opponent()), false).unwrap();
    a.learn_after_ai_move();
    assert!(a.status.starts_with("Solved"), "a pass with no points lost is a solved problem: {}", a.status);
}

#[test]
fn engine_problem_policy_ai_stays_in_region_and_solved_flow() {
    hermetic_home();
    let _g = ONE_ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(data) = env("learn_engine") else { return };
    if go_ui::learn_dir().is_none() {
        eprintln!("SKIP: no Learn files");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.cfg.path = None;
        a.visits = 12;
        a.cfg.set("engine/max_visits", serde_json::json!(12));
        a.learn_open_problem("easy", 0, false).unwrap();
    }
    assert!(wait_until(60, || {
        go_ui::tick(&win, &st);

        st.borrow().learn_reading_done()
    }), "KataGo read the problem: status {:?}, engine {}, start {:?}, complete {:?}, visits {:?}, error {:?}, stderr {:?}, queries {:?}, next {:?}", st.borrow().status, st.borrow().engine_state(), st.borrow().learn_start_node(), st.borrow().learn_start_node().map(|n| st.borrow().game.tree.analysis_complete(n)), st.borrow().learn_start_node().map(|n| st.borrow().game.tree.root_visits(n)), st.borrow().engine_error, st.borrow().analyzer.as_ref().map(|a| a.engine.stderr_tail().iter().rev().take(6).cloned().collect::<Vec<_>>()), st.borrow().analyzer.as_ref().map(|a| a.engine.outstanding_queries()), st.borrow().next_player());
    let (region, start, line, solver) = {
        let a = st.borrow();
        let start = a.learn_start_node().unwrap();
        (a.learn_region().unwrap(), start, a.learn_solution_line(), a.game.tree.next_player(start))
    };
    assert!(!line.is_empty(), "KaTrain has a line for the problem");
    let [xmin, xmax, ymin, ymax] = region;
    st.borrow_mut().set_player(solver.opponent(), true, false, Some("ai:policy"));
    let mut passed = false;
    let mut to_play = solver;
    let mut moves_done = 0;
    for (i, g) in line.iter().enumerate() {
        if i % 2 != 0 {
            continue;
        }
        let mv = Move::from_gtp(g, to_play).unwrap();
        let (x, y) = mv.coords.unwrap();
        let before = st.borrow().game.current;
        assert!(st.borrow_mut().play_at(x, y), "the solver plays {g}: {}", st.borrow().status);
        assert!(wait_until(180, || {
            go_ui::tick(&win, &st);
            let a = st.borrow();
            a.game.current != before && a.game.tree.player(a.game.current) == solver.opponent()
        }), "the AI answered {g}: {}", st.borrow().status);
        moves_done += 1;
        let a = st.borrow();
        let reply = a.game.tree.single_move(a.game.current).unwrap().unwrap();
        match reply.coords {
            Some((rx, ry)) => assert!((xmin..=xmax).contains(&rx) && (ymin..=ymax).contains(&ry), "the policy AI played {} outside the region {region:?}", reply.gtp()),
            None => {
                passed = true;
            }
        }
        drop(a);
        to_play = solver;
        if passed {
            break;
        }
    }
    assert!(moves_done >= 1);
    if passed {
        let s = st.borrow().status.clone();
        assert!(s.starts_with("Solved") || s.starts_with("KaTrain passes"), "{s}");
    } else {
        eprintln!("note: KaTrain did not pass within its own {}-move line ({} solver moves played)", line.len(), moves_done);
    }
    let pid = st.borrow().analyzer.as_ref().and_then(|a| a.pid);
    st.borrow_mut().shutdown();
    if let Some(p) = pid {
        assert!(!pid_alive(p), "KataGo is gone");
    }
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn engine_killed_recovery_popup_and_retry() {
    hermetic_home();
    let _g = ONE_ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(data) = env("recovery") else { return };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.cfg.path = None;
        a.visits = 12;
        a.cfg.set("engine/max_visits", serde_json::json!(12));
    }
    win.invoke_board_clicked(15, 3);
    win.invoke_toggle(3);
    assert!(wait_until(180, || {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        a.game.tree.analysis_complete(a.game.current)
    }), "engine answered: {}", st.borrow().status);
    let pid = st.borrow().analyzer.as_ref().and_then(|a| a.pid).expect("engine pid");
    assert!(pid_alive(pid));
    let ok = std::process::Command::new("kill").arg("-9").arg(pid.to_string()).status().unwrap().success();
    assert!(ok);
    assert!(wait_until(30, || {
        go_ui::tick(&win, &st);
        st.borrow_mut().form_open() == Some(FormId::Recovery)
    }), "the recovery popup opens; status: {}", st.borrow().status);
    assert_eq!(win.get_form_title().as_str(), go::i18n::tr("engine recovery"));
    assert_eq!(st.borrow().recovery_code(), "-9", "the popup names the exit code (killed by signal 9)");
    assert_eq!(win.get_engine_state().as_str(), "error");
    win.invoke_form_button(0);
    assert!(st.borrow().engine_error.is_none());
    win.invoke_board_clicked(3, 15);
    assert!(wait_until(180, || {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        a.analyzer.is_some() && a.game.tree.analysis_complete(a.game.current)
    }), "the restarted engine answers: {}", st.borrow().status);
    let new_pid = st.borrow().analyzer.as_ref().and_then(|a| a.pid).expect("new pid");
    assert_ne!(new_pid, pid, "a new process");
    st.borrow_mut().shutdown();
    assert!(!pid_alive(new_pid), "KataGo is gone");
    let _ = std::fs::remove_dir_all(&data);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
