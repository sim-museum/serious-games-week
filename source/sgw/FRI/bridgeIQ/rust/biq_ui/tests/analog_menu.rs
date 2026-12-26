// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/analog_synth.rs"]
mod synth;

use biq_core::game::Phase;
use biq_ui::{commands_extra, headless, mnemonics, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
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

fn main() {
    biq_ui::testenv::isolate();
    let dir = synth::scratch("menu");
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", dir.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let session = dir.join("session");
    std::fs::create_dir_all(&session).unwrap();
    let hands = synth::deal(8);
    let plan = synth::planned(&hands, 23);
    let truth = synth::write_session(&session, &hands, &plan, 4);

    let _adapter = headless::install(1400, 900);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();

    let menus = win.get_menus();
    let fi = menus.iter().position(|d| d.title == "File").expect("File menu");
    let item = menus.row_data(fi).unwrap().items.iter().find(|it| it.text.starts_with("Analog table"));
    check(item.is_some(), "File has an Analog table item", &mut fails);
    let item = item.unwrap();
    println!("     File > {} (letter {})", item.text, item.mn);
    check(item.enabled && !item.mn.is_empty(), "it is enabled and has its own letter", &mut fails);
    let others = menus.row_data(fi).unwrap().items.iter().filter(|it| !it.separator && it.mn.to_lowercase() == item.mn.to_lowercase()).count();
    check(others == 1, "no other File item shares its letter", &mut fails);
    check(mnemonics::item_of_letter(&ctl.menu_bar(), fi, &item.mn) == Some(commands_extra::C_ANALOG), "its letter reaches it", &mut fails);
    check(win.invoke_menu_letter(fi as i32, item.mn.clone()), "the letter runs it", &mut fails);
    check(ctl.shared.lock().unwrap().scores.fb.is_some(), "the file browser opens for the session", &mut fails);

    {
        let mut s = ctl.shared.lock().unwrap();
        s.scores.fb = None;
        check(commands_extra::chosen(&mut s, commands_extra::FB_ANALOG, &session.join("frames").join("0000.png")).is_err(), "a file outside a session folder is refused", &mut fails);
        check(commands_extra::chosen(&mut s, commands_extra::FB_ANALOG, &session.join("session.txt")).is_ok(), "session.txt is taken", &mut fails);
    }
    ctl.extra_after();
    let c2 = ctl.clone();
    let done = wait_until(Duration::from_secs(900), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) && s.score_open && s.after.steps.is_some() && s.after.dd.is_some()
    });
    check(done, "the recorded board ends on the table with the after-board analysis", &mut fails);
    let (status, log_text, tricks, outcome) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (s.note.status.clone(), s.log_text.clone(), g.board.tricks.clone(), g.outcome.clone())
    };
    println!("     status: {status}\n     log: {log_text}");
    check(tricks == truth.board.tricks && outcome == truth.outcome, "the board is the one played", &mut fails);
    let logged = log_text.strip_prefix("Logged to ").map(std::path::PathBuf::from);
    let f = logged.as_ref().and_then(|p| biq_core::sgw::read_file(p).ok());
    check(f.as_ref().is_some_and(|f| f.boards.last().is_some_and(|b| b.tricks == truth.board.tricks && b.hands.iter().all(|h| h.len() == 13))), "it is logged with the existing writer", &mut fails);
    println!("{}", if fails.is_empty() { "analog_menu: all ok".to_string() } else { format!("analog_menu: {} FAIL", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
