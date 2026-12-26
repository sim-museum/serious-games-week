// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Phase};
use biq_ui::{headless, pad, paths, Ctl, MainWindow, PadPtr};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn keys(win: &MainWindow) -> Vec<String> {
    win.get_pad_keys().iter().chain(win.get_pad_keys2().iter()).map(|k| format!("{} {}", k.key, k.text)).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let home = std::env::temp_dir().join(format!("biq_padbox_{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", home.join("log"));
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.set_seating(biq_core::models::SOUTH, true);
    ctl.pad_attach("p1");
    use slint::platform::WindowEvent;
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    ctl.start();
    let mut fails: Vec<String> = vec![];
    let shot = |name: &str| {
        if let Some(d) = &shots {
            let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("u7d_pad_{name}.png")));
        }
    };
    let press = |name: &str| {
        pads.press("p1", name);
        ctl.pad_tick(Instant::now());
    };
    let ptr = || win.global::<PadPtr>().get_ptr();

    for n in ["a.pbn", "b.pbn", "c.pbn"] {
        std::fs::write(home.join(n), "[Event \"x\"]\n").unwrap();
    }
    ctl.open_match_control();
    check(win.get_mc_open() && ptr() == 117, "Match control opens with the frame on Ok", &mut fails);
    press("up");
    check(ptr() == 115, &format!("up: the number of boards box (frame {})", ptr()), &mut fails);
    press("up");
    check(ptr() == 112, &format!("up: Closed room (the \"Results of file\" is greyed with a deal number source; frame {})", ptr()), &mut fails);
    press("right");
    check(ptr() == 114, &format!("right: skips the greyed Results of file, on None or later (frame {})", ptr()), &mut fails);
    press("up");
    check(ptr() == 109, &format!("up: the scoring row (the file row is greyed and skipped; frame {})", ptr()), &mut fails);
    press("left");
    check(ptr() == 108, &format!("left: Rubber (frame {})", ptr()), &mut fails);
    press("a");
    check(win.get_mc_scoring() == 0 && !win.get_mc_en_closed() && !win.get_mc_en_boards(), "A on Rubber picks it; Closed room and the number of boards are greyed (PyQt's dependencies)", &mut fails);
    press("down");
    check(ptr() == 114, &format!("down: the comparison row (Closed room is greyed now; frame {})", ptr()), &mut fails);
    press("down");
    check(ptr() == 116, &format!("down: the number of boards box is skipped now it is greyed ({})", ptr()), &mut fails);
    shot("match_dialog");
    for _ in 0..8 {
        press("up");
    }
    check(ptr() >= 100 && ptr() <= 102, &format!("up to the top: the source row ({})", ptr()), &mut fails);
    for _ in 0..4 {
        if ptr() != 101 {
            press(if ptr() < 101 { "right" } else { "left" });
        }
    }
    press("a");
    check(win.get_mc_source() == 1 && win.get_mc_en_file() && !win.get_mc_en_start(), "A on Deal file: the file controls are on, the starting number is off", &mut fails);
    press("down");
    check(ptr() == 105 || ptr() == 107, &format!("down: the file row (the start box is greyed and skipped; frame {})", ptr()), &mut fails);
    if ptr() != 105 {
        press("left");
    }
    check(ptr() == 105, "left: the file button (Clear is greyed until a file is chosen)", &mut fails);
    press("a");
    check(win.get_fb_open(), "A on the file button opens the file browser", &mut fails);
    check(ptr() == 301, &format!("the frame is on the browser's list (frame {})", ptr()), &mut fails);
    shot("files_list");
    let before = win.get_fb_data().selected;
    press("down");
    let after = win.get_fb_data().selected;
    check(win.get_fb_data().rows.row_count() < 2 || after == before + 1, &format!("down walks the list rows ({before} -> {after})"), &mut fails);
    for _ in 0..win.get_fb_data().rows.row_count() + 2 {
        press("up");
    }
    check(ptr() != 301 && ptr() >= 300, &format!("past the first row the frame moves on (frame {})", ptr()), &mut fails);
    shot("files_frame_off_list");
    for _ in 0..12 {
        if ptr() != 303 {
            press("down");
        }
    }
    shot("files_open_button");
    while ptr() != 300 {
        press("up");
    }
    let path0 = win.get_fb_data().path.to_string();
    press("a");
    let path1 = win.get_fb_data().path.to_string();
    check(path1 != path0 && path0.starts_with(&path1), &format!("A on Up goes up ({path0} -> {path1})"), &mut fails);
    press("b");
    check(!win.get_fb_open() && win.get_mc_open(), "B cancels the browser, the match dialog stays", &mut fails);
    press("b");
    check(!win.get_mc_open() && ptr() == -1, "B closes Match control", &mut fails);

    ctl.open_match_end();
    check(win.get_me_open() && ptr() == 403, "the match panel opens with the frame on Close", &mut fails);
    press("left");
    check(ptr() == 401, &format!("left: Match control (New match is greyed without a match; frame {})", ptr()), &mut fails);
    shot("match_end");
    press("left");
    check(ptr() == 400, "left: Scoring table", &mut fails);
    press("a");

    check(!win.get_me_open() && win.get_scores_open(), "A on Scoring table closes the panel and opens the table", &mut fails);
    press("b");
    check(!win.get_scores_open(), "B closes the table", &mut fails);

    ctl.open_eval();
    check(win.get_eval_open() && ptr() == 216, "Evaluate opens with the frame on Ok", &mut fails);
    press("up");
    check(ptr() == 203, &format!("up: the grid's bottom row, first column (frame {})", ptr()), &mut fails);
    press("right");
    press("up");
    check(ptr() == 206, &format!("right, up: East asked about South (frame {})", ptr()), &mut fails);
    press("a");
    check(win.get_eval_sel() == 6, &format!("A chooses that cell ({})", win.get_eval_sel()), &mut fails);
    shot("eval");
    press("b");
    check(!win.get_eval_open(), "B closes Evaluate", &mut fails);

    ctl.open_deal_entry();
    check(win.get_de_open() && ptr() == 510, "Enter Deal opens with the frame on Ok", &mut fails);
    press("up");
    check(ptr() == 508, &format!("up: the deal's text box (frame {})", ptr()), &mut fails);
    press("up");
    check(ptr() == 504, &format!("up: the vulnerability row (frame {})", ptr()), &mut fails);
    press("right");
    press("right");
    press("a");
    check(ptr() == 506 && win.get_de_vul() == 2, &format!("right, right, A: E/W vulnerable ({})", win.get_de_vul()), &mut fails);
    press("up");
    check(ptr() == 502, &format!("up: the dealer row, same column: South (frame {})", ptr()), &mut fails);
    press("a");
    check(win.get_de_dealer() == 2, "A: South deals", &mut fails);
    shot("enter_deal");
    press("b");
    check(!win.get_de_open() && ptr() == -1, "B closes Enter Deal", &mut fails);

    let st = Rc::new(RefCell::new((0usize, Instant::now())));
    let timer = Timer::default();
    let (w, c, p, s2) = (win.as_weak(), ctl.clone(), pads.clone(), st.clone());
    let fails_cell = Rc::new(RefCell::new(fails));
    let f2 = fails_cell.clone();
    let shots2 = shots.clone();
    let ad = adapter.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        let mut st = s2.borrow_mut();
        let (phase, _, thinking) = c.info();
        let mut f = f2.borrow_mut();
        if st.1.elapsed() > Duration::from_secs(300) {
            f.push("timed out waiting for the person's turn to bid".into());
            let _ = slint::quit_event_loop();
            return;
        }
        if st.0 == 0 && phase == Some(Phase::Bidding) && win.get_bidding_open() && win.get_can_pass() && !thinking {
            {
                let mut s = c.shared.lock().unwrap();
                let g = s.game.as_mut().unwrap();
                g.board.auction.clear();
                g.board.auction.push(game::level_bid(2, biq_core::models::SPADES));
            }
            c.show();
            check(win.get_pad_level() == 1 && win.get_pad_col() == 0 && !win.get_pad_ok(), "the frame rests on 1 clubs, greyed after 2 spades: the frame is red", &mut f);
            let k = keys(&win);
            check(k.iter().any(|t| t.contains("not allowed now")), &format!("the key bar says the call is not allowed now ({k:?})"), &mut f);
            p.press("p1", "a");
            c.pad_tick(Instant::now());
            let note = win.get_status_text().to_string();
            check(note.contains("not a legal call"), &format!("A refuses with a message ({note})"), &mut f);
            check(c.shared.lock().unwrap().game.as_ref().unwrap().board.auction.len() == 1, "and no call was made", &mut f);
            if let Some(d) = &shots2 {
                let _ = headless::render_png(&ad, size.0, size.1, &d.join("u7d_pad_bid_illegal.png"));
            }
            st.0 = 1;
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().unwrap();
    let fails = fails_cell.borrow().clone();
    let _ = std::fs::remove_dir_all(&home);
    println!("{}", if fails.is_empty() { "PADBOX TEST PASSED" } else { "PADBOX TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
