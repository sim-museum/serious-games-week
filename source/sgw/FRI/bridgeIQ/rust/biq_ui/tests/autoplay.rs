// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1280u32, 800u32);
    let board = std::env::var("BIQ_TEST_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(3);
    let _adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_test_log_{}", std::process::id())));
    }
    let ctl = Ctl::new(&win, paths::find_env(), board);
    let mut fails = vec![];
    ctl.start();
    win.invoke_autoplay();
    check(win.get_autoplay_on(), "the Autoplay button shows it is on", &mut fails);
    let done = Rc::new(RefCell::new(false));
    let timed_out = Rc::new(RefCell::new(false));
    let waited = Rc::new(RefCell::new(0usize));
    let t0 = Instant::now();
    let timer = Timer::default();
    {
        let (done, timed_out, waited, ctl) = (done.clone(), timed_out.clone(), waited.clone(), ctl.clone());
        timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
            if t0.elapsed() > Duration::from_secs(1500) {
                *timed_out.borrow_mut() = true;
                let _ = slint::quit_event_loop();
                return;
            }
            if ctl.shared.lock().unwrap().waiting_next {
                *waited.borrow_mut() += 1;
            }
            if ctl.info().0 == Some(Phase::Done) {
                *done.borrow_mut() = true;
                let _ = slint::quit_event_loop();
            }
        });
    }
    slint::run_event_loop().expect("event loop");
    drop(timer);
    check(!*timed_out.borrow(), "the board finished before the time limit", &mut fails);
    check(*done.borrow(), "the score screen was reached with no click on a call or a card", &mut fails);
    check(*waited.borrow() == 0, "Autoplay never stopped at a finished trick", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.outcome.is_some(), "the board has a result", &mut fails);
        if g.contract.is_some() {
            check(g.board.tricks.len() == 13, "13 tricks were played", &mut fails);
            let all: usize = g.board.tricks.iter().map(|t| t.cards.len()).sum();
            check(all == 52, "52 cards were played", &mut fails);
        }
        check(s.autoplay, "Autoplay is still on at the end of the board", &mut fails);
    }
    ctl.new_deal();
    check(!ctl.shared.lock().unwrap().autoplay && !win.get_autoplay_on(), "Next deal switches Autoplay off", &mut fails);
    println!("{}", if fails.is_empty() { "AUTOPLAY TEST PASSED".to_string() } else { format!("AUTOPLAY TEST FAILED: {fails:?}") });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
