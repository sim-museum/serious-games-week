// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::engine;
use slint::{ComponentHandle, LogicalSize, Model};
use std::time::{Duration, Instant};

#[test]
fn real_katago_hints_and_advice() {
    hermetic_home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
    }
    let data = std::env::temp_dir().join(format!("go_ui_engine_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_DATA_DIR", &data);
    }
    let paths = match engine::discover(false) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("SKIP real_katago_hints_and_advice: {e}");
            return;
        }
    };
    assert!(!paths.opencl, "the test uses the CPU build");

    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.visits = 12;
        assert!(a.analyzer.is_none(), "nothing started before an aid is ticked");
    }
    win.invoke_board_clicked(15, 3);
    assert!(st.borrow().analyzer.is_some(), "a move starts KataGo: every position is analysed");
    win.invoke_toggle(3);
    assert!(st.borrow().analyzer.is_some());
    assert!(win.get_aid_top());
    let t0 = Instant::now();
    let mut got = false;
    while t0.elapsed() < Duration::from_secs(180) {
        go_ui::tick(&win, &st);
        if win.get_hints().row_count() > 0 && st.borrow().game.tree.analysis_complete(st.borrow().game.current) {
            got = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let err = st.borrow().status.clone();
    assert!(got, "no hints after 180 s; status: {err}");
    let hints: Vec<_> = (0..win.get_hints().row_count()).map(|i| win.get_hints().row_data(i).unwrap()).collect();
    assert!(hints.iter().any(|h| h.best), "one hint is KataGo's best move");
    assert!(hints.iter().all(|h| (0..19).contains(&h.x) && (0..19).contains(&h.y)));
    assert_ne!(win.get_st_winrate().as_str(), "...", "winrate shown");
    assert_ne!(win.get_st_score().as_str(), "...", "score shown");
    win.set_info_tab(3);
    win.invoke_toggle(2);
    assert!(win.get_info_rows().row_count() >= 2);
    let an = st.borrow_mut().analyzer.take().unwrap();
    assert!(an.engine.check_alive());
    an.stop();
    assert!(!an.engine.check_alive(), "KataGo was terminated");
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn real_katago_equalize_and_region() {
    hermetic_home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
    }
    let data = std::env::temp_dir().join(format!("go_ui_engine_eq_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = engine::discover(false) {
        eprintln!("SKIP real_katago_equalize_and_region: {e}");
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
    }
    win.invoke_board_clicked(15, 3);
    win.invoke_toggle(3);
    let wait = |until: &dyn Fn() -> bool| {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(180) {
            go_ui::tick(&win, &st);
            if until() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        false
    };
    let complete = || st.borrow().game.tree.analysis_complete(st.borrow().game.current);
    assert!(wait(&complete), "no analysis; status: {}", st.borrow().status);
    let best = |st: &std::rc::Rc<std::cell::RefCell<go_ui::App>>| {
        let a = st.borrow();
        let m = &a.game.tree.node(a.game.current).analysis.moves;
        let v: Vec<i64> = m.values().filter_map(|d| d.get("visits").and_then(|v| v.as_i64())).collect();
        (v.iter().copied().max().unwrap_or(0), v.iter().copied().min().unwrap_or(0))
    };
    let (max0, _) = best(&st);
    let n = st.borrow_mut().analyze_mode(go::extra::ExtraMode::Equalize);
    assert!(st.borrow().status.contains(&max0.to_string()), "status names the visit target {max0}: {}", st.borrow().status);
    assert!(wait(&|| !st.borrow().analyzer.as_ref().unwrap().busy()), "equalize ({n} requests) did not finish; status: {}", st.borrow().status);
    let (max1, min1) = best(&st);
    assert!(max1 >= max0 && min1 * 2 >= max0, "candidates equalized: visits {min1}..{max1}, target {max0}");
    st.borrow_mut().set_roi([12, 16, 0, 5]);
    assert_eq!(st.borrow().query_region(), (Some([12, 16, 0, 5]), false));
    st.borrow_mut().analyze_extra();
    assert!(wait(&|| !st.borrow().analyzer.as_ref().unwrap().busy()), "the region query did not finish");
    let an = st.borrow_mut().analyzer.take().unwrap();
    an.stop();
    assert!(!an.engine.check_alive(), "KataGo was terminated");
    let _ = std::fs::remove_dir_all(&data);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
