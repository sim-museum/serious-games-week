// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(windows)]

use go_ui::gpu;
use slint::{ComponentHandle, LogicalSize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn files(root: &Path) -> Vec<(PathBuf, u64)> {
    let mut out = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push((p, e.metadata().map(|m| m.len()).unwrap_or(0)));
            }
        }
    }
    out.sort();
    out
}

fn fresh_local(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("go_ui_gpu_wine_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("XDG_DATA_HOME", &d);
        std::env::remove_var("GO_DATA_DIR");
        std::env::remove_var("GO_KATAGO_BUILD");
    }
    d
}

fn wanted(v: &str) -> bool {
    std::env::var("GO_GPU_WINE").is_ok_and(|x| x == v)
}

#[test]
fn card_tested_in_background_then_used() {
    if !wanted("1") {
        eprintln!("SKIP: GO_GPU_WINE=1 not set");
        return;
    }
    let local = fresh_local("ok");
    let root = PathBuf::from(std::env::var("SGW_ROOT").expect("SGW_ROOT"));
    let before = files(&root);
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    let t0 = Instant::now();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.new_game(19, "6.5", 0, "japanese").unwrap();
        a.request_analysis();
        let an = a.analyzer.clone().expect("the engine starts");
        assert!(!an.paths.opencl, "the processor plays while the card is tested: {:?}", an.paths);
        eprintln!("start: {} | {}", an.paths.exe, an.paths.why);
        assert_eq!(a.status, gpu::TUNING_MSG);
        assert!(gpu::probe_running());
    }
    {
        let mut a = st.borrow_mut();
        a.set_player(go::sgf::Colour::W, true, false, Some("ai:default"));
    }
    win.invoke_board_clicked(3, 3);
    let mut ai_reply_s = None;
    let mut switched_s = None;
    let mut saw_tuning_msg_during_wait = false;
    let mut statuses: Vec<String> = vec![];
    while t0.elapsed() < Duration::from_secs(480) {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        if ai_reply_s.is_none() && a.game.tree.nodes.len() >= 3 {
            ai_reply_s = Some(t0.elapsed().as_secs_f64());
            eprintln!("computer's reply at {:.1} s (card on: {})", ai_reply_s.unwrap(), a.analyzer.as_ref().is_some_and(|x| x.paths.opencl));
        }
        if a.status == gpu::TUNING_MSG {
            saw_tuning_msg_during_wait = true;
        }
        if statuses.last() != Some(&a.status) {
            eprintln!("{:6.1} s status: {:?}", t0.elapsed().as_secs_f64(), a.status);
            statuses.push(a.status.clone());
        }
        if a.analyzer.as_ref().is_some_and(|x| x.paths.opencl) {
            switched_s = Some(t0.elapsed().as_secs_f64());
            eprintln!("switched at {:.1} s: status {:?}", switched_s.unwrap(), a.status);
            assert!(a.status.starts_with("Go now uses the graphics card"), "{}", a.status);
            break;
        }
        drop(a);
        std::thread::sleep(Duration::from_millis(150));
    }
    assert!(saw_tuning_msg_during_wait);
    assert!(switched_s.is_some(), "no switch to the card within 480 s; status {:?}", st.borrow().status);
    assert!(ai_reply_s.is_some(), "the computer did not move while the card was tested");
    let cache = std::fs::read_to_string(gpu::cache_path()).expect("the test is remembered");
    eprintln!("cache {}:\n{cache}", gpu::cache_path().display());
    assert!(gpu::cache_path().starts_with(&local));
    assert!(gpu::tuned_in(&gpu::katago_home()), "the tuning file is under %LOCALAPPDATA%");
    let t1 = Instant::now();
    {
        let mut a = st.borrow_mut();
        a.set_player(go::sgf::Colour::W, false, false, None);
        a.restart_engine();
        a.new_game(19, "6.5", 0, "japanese").unwrap();
        a.request_analysis();
    }
    {
        let a = st.borrow();
        let an = a.analyzer.as_ref().unwrap();
        assert!(an.paths.opencl && an.paths.gpu_auto, "{:?}", an.paths);
        eprintln!("restart: {} | {}", an.paths.exe, an.paths.why);
    }
    let mut answered = false;
    while t1.elapsed() < Duration::from_secs(60) {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        if a.game.tree.analysis_exists(a.game.current) {
            answered = true;
            break;
        }
        drop(a);
        std::thread::sleep(Duration::from_millis(100));
    }
    eprintln!("analysis on the card after restart: {answered} in {:.1} s", t1.elapsed().as_secs_f64());
    assert!(answered);
    let log = st.borrow().analyzer.as_ref().unwrap().engine.stderr_tail();
    assert!(!log.iter().any(|l| l.contains("Performing autotuning")), "tuned again at a later start");
    st.borrow_mut().shutdown();
    let after = files(&root);
    assert_eq!(before, after, "nothing is written into the release folder");
}

#[test]
fn failing_card_stays_on_the_processor() {
    if !wanted("fail") {
        eprintln!("SKIP: GO_GPU_WINE=fail not set");
        return;
    }
    fresh_local("fail");
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.show().unwrap();
    let t0 = Instant::now();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.new_game(19, "6.5", 0, "japanese").unwrap();
        a.request_analysis();
        assert_eq!(a.status, gpu::TUNING_MSG);
    }
    let mut done = false;
    while t0.elapsed() < Duration::from_secs(400) {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        if a.status.starts_with("Go stays on the processor") {
            eprintln!("after {:.1} s: {}", t0.elapsed().as_secs_f64(), a.status);
            assert!(!a.status_bad, "no error look");
            assert!(!a.analyzer.as_ref().unwrap().paths.opencl);
            done = true;
            break;
        }
        drop(a);
        std::thread::sleep(Duration::from_millis(150));
    }
    assert!(done, "status {:?}", st.borrow().status);
    let cache = std::fs::read_to_string(gpu::cache_path()).unwrap();
    eprintln!("cache:\n{cache}");
    assert!(cache.contains("\"opencl_ok\": false"));
    st.borrow_mut().restart_engine();
    let a = st.borrow();
    let an = a.analyzer.as_ref().unwrap();
    eprintln!("restart: {}", an.paths.why);
    assert!(!an.paths.opencl && an.paths.probe_gpu.is_none());
    drop(a);
    st.borrow_mut().shutdown();
}

#[test]
fn dying_card_falls_back_without_popup() {
    if !wanted("dies") {
        eprintln!("SKIP: GO_GPU_WINE=dies not set");
        return;
    }
    fresh_local("dies");
    let root = PathBuf::from(std::env::var("SGW_ROOT").expect("SGW_ROOT"));
    let gpu_exe = root.join("THU").join("katago").join("katago.exe");
    let key = gpu::cache_key(&gpu_exe, &gpu::opencl_dll()).unwrap();
    gpu::save(&gpu::cache_path(), &gpu::ProbeResult { key, opencl_ok: true, device: "Card".into(), gpu_vps: 200.0, cpu_vps: 20.0, ..Default::default() });
    let tune = gpu::katago_home().join("opencltuning");
    std::fs::create_dir_all(&tune).unwrap();
    std::fs::write(tune.join("tune11_gpuCard_x19_y19_c384_mv14.txt"), "fake").unwrap();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.new_game(19, "6.5", 0, "japanese").unwrap();
        a.request_analysis();
        let an = a.analyzer.as_ref().unwrap();
        assert!(an.paths.opencl && an.paths.gpu_auto, "{:?}", an.paths);
    }
    let t0 = Instant::now();
    let mut back = false;
    while t0.elapsed() < Duration::from_secs(60) {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        assert!(a.form.is_none(), "the engine-error popup opened: {:?}", a.status);
        if a.analyzer.as_ref().is_some_and(|x| !x.paths.opencl) {
            eprintln!("after {:.1} s: {} | {}", t0.elapsed().as_secs_f64(), a.status, a.analyzer.as_ref().unwrap().paths.why);
            assert!(a.status.starts_with("The graphics card stopped working"), "{}", a.status);
            back = true;
            break;
        }
        drop(a);
        std::thread::sleep(Duration::from_millis(150));
    }
    assert!(back, "still on the card: {:?}", st.borrow().status);
    let mut answered = false;
    while t0.elapsed() < Duration::from_secs(120) {
        go_ui::tick(&win, &st);
        if st.borrow().game.tree.analysis_exists(st.borrow().game.current) {
            answered = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    assert!(answered && st.borrow().form.is_none());
    assert!(std::fs::read_to_string(gpu::cache_path()).unwrap().contains("\"opencl_ok\": false"));
    st.borrow_mut().shutdown();
}

#[test]
fn forced_card_says_it_tunes() {
    if !wanted("forced") {
        eprintln!("SKIP: GO_GPU_WINE=forced not set");
        return;
    }
    fresh_local("forced");
    unsafe { std::env::set_var("GO_KATAGO_BUILD", "opencl") };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.new_game(19, "6.5", 0, "japanese").unwrap();
        a.request_analysis();
        let an = a.analyzer.as_ref().unwrap();
        assert!(an.paths.opencl && !an.paths.gpu_auto && an.paths.probe_gpu.is_none(), "{:?}", an.paths);
        eprintln!("why: {}", an.paths.why);
    }
    let t0 = Instant::now();
    let (mut said, mut answered) = (None, None);
    while t0.elapsed() < Duration::from_secs(300) {
        go_ui::tick(&win, &st);
        let a = st.borrow();
        if said.is_none() && a.status == gpu::TUNING_WAIT_MSG {
            said = Some(t0.elapsed().as_secs_f64());
        }
        if a.game.tree.analysis_exists(a.game.current) {
            answered = Some(t0.elapsed().as_secs_f64());
            break;
        }
        drop(a);
        std::thread::sleep(Duration::from_millis(150));
    }
    eprintln!("tuning message at {said:?} s, first answer at {answered:?} s");
    assert!(said.is_some() && answered.is_some());
    assert!(gpu::tuned_in(&gpu::katago_home()));
    st.borrow_mut().shutdown();
}
