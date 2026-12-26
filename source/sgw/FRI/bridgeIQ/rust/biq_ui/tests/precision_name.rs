// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::bidding_systems::{display_name, display_text};
use biq_core::game::Phase;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::rc::Rc;
use std::time::{Duration, Instant};

const BAD: &str = "Precision90M";

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
        } else if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn leaks(win: &MainWindow) -> Vec<String> {
    let mut bad: Vec<String> = walk::texts(win).into_iter().filter(|t| t.contains(BAD)).collect();
    let menus = win.get_menus();
    for i in 0..menus.row_count() {
        let Some(m) = menus.row_data(i) else { continue };
        if m.title.contains(BAD) {
            bad.push(m.title.to_string());
        }
        for j in 0..m.items.row_count() {
            if let Some(e) = m.items.row_data(j) {
                if e.text.contains(BAD) || e.key.contains(BAD) {
                    bad.push(format!("menu item: {}", e.text));
                }
            }
        }
    }
    for s in [win.get_systems_text(), win.get_system_name(), win.get_overlay_text(), win.get_overlay_title(), win.get_fm_title()] {
        if s.contains(BAD) {
            bad.push(s.to_string());
        }
    }
    bad
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let tmp = std::env::temp_dir().join(format!("biq_fria_b9_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];

    check(display_name("Precision90M") == "Precision" && display_name("SAYC") == "SAYC" && display_name("TwoOverOne") == "TwoOverOne", "display_name: Precision90M reads Precision, other ids are unchanged", &mut fails);
    check(display_text("N/S Precision90M, E/W SAYC; Precision90M") == "N/S Precision, E/W SAYC; Precision", "display_text replaces the id inside a sentence", &mut fails);

    let _adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    {
        let s = ctl.shared.lock().unwrap();
        let (ns, ew) = s.settings.side_names();
        check(ns == BAD && ew == BAD, "the settings still hold the id (Precision90M) for both sides", &mut fails);
    }
    let l = leaks(&win);
    check(l.is_empty(), &format!("the board (bidding): no id on the window {l:?}"), &mut fails);
    check(walk::texts(&win).iter().any(|t| t == "Precision" || t.contains("Precision")), "the board shows the name Precision (status / bidding panel)", &mut fails);

    let dialogs: [(usize, &str); 16] = [
        (10, "Preferences"),
        (11, "Keys"),
        (113, "Bidding Systems"),
        (112, "Hand Log"),
        (114, "Show auction inferences"),
        (63, "Bidding Information"),
        (126, "Record"),
        (102, "Print Current Hand"),
        (145, "Deciding on an Opening Bid"),
        (148, "Bid meanings"),
        (101, "Players"),
        (170, "About"),
        (22, "Scores"),
        (16, "Interpret the auction"),
        (100, "Deal Filter"),
        (120, "Dealer and vulnerability"),
    ];
    for (id, name) in dialogs {
        ctl.run_command(id);
        let l = leaks(&win);
        check(l.is_empty(), &format!("dialog {name} (command {id}): no id on the window {l:?}"), &mut fails);
        for _ in 0..2 {
            headless::press(&win, "\u{1b}");
        }
    }

    win.invoke_autoplay();
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(900), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    check(ok, "the board finished and the closed room came in", &mut fails);
    let l = leaks(&win);
    check(l.is_empty(), &format!("the finished board and its dialog: no id on the window {l:?}"), &mut fails);
    for (id, name) in [(22usize, "Scores"), (126, "Record"), (102, "Print Current Hand"), (112, "Hand Log"), (63, "Bidding Information")] {
        ctl.run_command(id);
        let l = leaks(&win);
        check(l.is_empty(), &format!("after the board, {name}: no id on the window {l:?}"), &mut fails);
        for _ in 0..2 {
            headless::press(&win, "\u{1b}");
        }
    }
    win.invoke_compare();
    check(win.get_cmp_open(), "Compare opens", &mut fails);
    let l = leaks(&win);
    check(l.is_empty(), &format!("the Compare screen: no id on the window (headers, systems line) {l:?}"), &mut fails);
    check(walk::texts(&win).iter().any(|t| t.contains("N/S Precision")), "the Compare header names the system Precision", &mut fails);
    headless::press(&win, "\u{1b}");

    {
        let s = ctl.shared.lock().unwrap();
        let (ns, _) = s.settings.side_names();
        check(ns == BAD, "after the board the settings still hold the id", &mut fails);
    }
    let _ = std::fs::remove_dir_all(&tmp);
    println!("{}", if fails.is_empty() { "precision_name: all ok".to_string() } else { format!("precision_name: {} FAIL", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
