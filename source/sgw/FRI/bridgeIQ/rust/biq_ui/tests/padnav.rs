// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::{headless, pad, paths, Ctl, MainWindow};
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

fn keys(win: &MainWindow) -> Vec<(String, bool)> {
    win.get_pad_keys().iter().chain(win.get_pad_keys2().iter()).map(|k| (format!("{} {}", k.key, k.text), k.lit)).collect()
}

fn lit_cards(win: &MainWindow) -> Vec<i32> {
    let mut v: Vec<i32> = vec![];
    for h in [win.get_south(), win.get_north()] {
        v.extend((0..h.row_count()).filter_map(|i| h.row_data(i)).filter(|c| c.sel).map(|c| c.code));
    }
    v
}

#[derive(Default)]
struct St {
    stage: usize,
    fails: Vec<String>,
    auction_before: usize,
    lit: Option<i32>,
    plays: usize,
    tricks_before: usize,
    boards: i64,
    t0: Option<Instant>,
    note: String,
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_padnav_log_{}", std::process::id())));
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pads.plug("p9", "Pad nine");
    pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.set_seating(biq_core::models::SOUTH, true);
    ctl.pad_attach("p1");
    use slint::platform::WindowEvent;
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    ctl.start();

    let st = Rc::new(RefCell::new(St { t0: Some(Instant::now()), ..Default::default() }));
    let timer = Timer::default();
    let (w, c, p, s2, sh, ad) = (win.as_weak(), ctl.clone(), pads.clone(), st.clone(), shots.clone(), adapter.clone());
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        let mut st = s2.borrow_mut();
        let press = |who: &str, name: &str| {
            p.press(who, name);
            c.pad_tick(Instant::now());
        };
        let shot = |name: &str| {
            if let Some(d) = &sh {
                let _ = headless::render_png(&ad, size.0, size.1, &d.join(format!("u6c_padnav_{name}.png")));
            }
        };
        let (phase, tricks, thinking) = c.info();
        if st.t0.unwrap().elapsed() > Duration::from_secs(600) {
            st.fails.push("timed out".into());
            let _ = slint::quit_event_loop();
            return;
        }
        let f = &mut st.fails.clone();
        let mut done_checks = |ok: bool, what: &str| {
            check(ok, what, f);
        };
        match st.stage {
            0 if phase == Some(Phase::Bidding) && win.get_bidding_open() && win.get_can_pass() && !thinking => {
                done_checks(win.get_pad_level() == 1 && win.get_pad_col() == 0, "the frame starts on 1 clubs");
                let k = keys(&win);
                done_checks(k.iter().any(|(t, _)| t.contains("bid 1\u{2663}")) && k.iter().any(|(t, _)| t.starts_with("X Pass")) && k.iter().any(|(t, _)| t.starts_with("Y Double")), &format!("the key bar lists A / X / Y for the auction ({k:?})"));
                press("p9", "right");
                done_checks(win.get_pad_col() == 0, "a pad that is not this window's moves nothing");
                press("p1", "right");
                press("p1", "down");
                done_checks(win.get_pad_level() == 2 && win.get_pad_col() == 1, "right then down: the frame is on 2 diamonds");
                done_checks(keys(&win).iter().any(|(t, lit)| t.starts_with("D-pad") && *lit), "the key bar lights the d-pad after a direction");
                press("p1", "up");
                press("p1", "up");
                done_checks(win.get_pad_level() == 0 && win.get_pad_col() == 1, "up twice: the Double of the Pass / Double / Redouble row");
                shot("frame_on_double");
                press("p1", "left");
                done_checks(win.get_pad_level() == 0 && win.get_pad_col() == 0, "left: Pass");
                press("p1", "left");
                done_checks(win.get_pad_level() == -1 && win.get_pad_focus() >= 0, "left past the edge: the buttons are pointed at (the frame is off)");
                shot("pointing_buttons");
                press("p1", "b");
                done_checks(win.get_pad_focus() == -1 && win.get_pad_level() == 0, "B goes back to the bidding box");
                press("p1", "down");
                for _ in 0..6 {
                    press("p1", "down");
                }
                for _ in 0..4 {
                    press("p1", "right");
                }
                done_checks(win.get_pad_level() == 7 && win.get_pad_col() == 4, "the frame reaches 7 NT");
                press("p1", "right");
                done_checks(win.get_pad_focus() >= 0, "right past 7 NT: the buttons");
                press("p1", "right");
                done_checks(win.get_pad_focus() >= 0, "right steps along the buttons");
                press("p1", "up");
                done_checks(win.get_pad_focus() == -1 && win.get_pad_level() == 7 && win.get_pad_col() == 4, "up from the buttons: back on 7 NT in the bidding box");
                press("p1", "start");
                done_checks(win.get_palette_open(), "Start opens the command palette");
                press("p1", "down");
                press("p1", "b");
                done_checks(!win.get_palette_open(), "B closes the palette");
                st.auction_before = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                shot("mid_auction_frame_on_7nt");
                press("p1", "a");
                let after = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                done_checks(after > st.auction_before, &format!("A bids the framed call (auction {} -> {after})", st.auction_before));
                st.stage = 1;
            }
            1 if phase == Some(Phase::Bidding) && win.get_bidding_open() && win.get_can_pass() && !thinking => {
                let before = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                press("p1", "y");
                let mid = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                if mid == before {
                    press("p1", "x");
                }
                let after = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                if after <= before {
                    st.note = "X and Y did not call".into();
                }
            }
            1 if phase == Some(Phase::Play) => st.stage = 2,
            2 if phase == Some(Phase::Play) && (win.get_play_south() || win.get_play_north()) && !win.get_can_next_card() && !thinking => {
                let any_lit = !lit_cards(&win).is_empty();
                done_checks(!any_lit, "no card is lit before the pad picks one");
                press("p1", "right");
                let l1 = lit_cards(&win);
                done_checks(l1.len() == 1, "right: one card is lit");
                press("p1", "right");
                let l2 = lit_cards(&win);
                done_checks(l2.len() == 1 && l2 != l1 || {
                    let h = if win.get_play_south() { win.get_south() } else { win.get_north() };
                    (0..h.row_count()).filter_map(|i| h.row_data(i)).filter(|c| c.legal).count() <= 1
                }, "right again: the next legal card is lit");
                press("p1", "left");
                let l3 = lit_cards(&win);
                done_checks(l3 == l1, "left: back to the first card");
                done_checks(keys(&win).iter().any(|(t, _)| t.starts_with("A play it")), "the key bar says A plays the card");
                shot("mid_play_card_lit");
                st.lit = l3.first().copied();
                st.tricks_before = tricks;
                press("p1", "a");
                st.plays += 1;
                st.stage = 3;
            }
            3 if phase == Some(Phase::Play) && !thinking => {
                if win.get_can_next_card() {
                    press("p1", "a");
                } else if win.get_play_south() || win.get_play_north() {
                    press("p1", "right");
                    press("p1", "a");
                    st.plays += 1;
                }
            }
            3 if phase == Some(Phase::Done) => {
                done_checks(st.plays >= 3, &format!("the person played {} cards by pad", st.plays));
                done_checks(c.shared.lock().unwrap().game.as_ref().map(|g| g.board.tricks.len()) == Some(13), "all 13 tricks were played");
                done_checks(keys(&win).iter().any(|(t, _)| t.contains("next board")), "the key bar offers the next board");
                press("p1", "rb");
                done_checks(win.get_an_open(), "RB opens the analysis board");
                press("p1", "right");
                press("p1", "left");
                press("p1", "b");
                done_checks(!win.get_an_open(), "B closes the analysis board");
                press("p1", "rb");
                press("p1", "lb");
                done_checks(!win.get_an_open(), "RB then LB return to the table");
                st.boards = c.shared.lock().unwrap().board_no;
                press("p1", "back");
                st.stage = 4;
            }
            4 if phase == Some(Phase::Bidding) => {
                let now = c.shared.lock().unwrap().board_no;
                done_checks(now == st.boards + 1, &format!("Back deals the next board ({} -> {now})", st.boards));
                st.stage = 5;
                let _ = tricks;
                let _ = slint::quit_event_loop();
            }
            _ => {}
        }
        let new_fails = std::mem::take(f);
        st.fails = new_fails;
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    let st = st.borrow();
    let mut fails = st.fails.clone();
    check(st.stage == 5, &format!("the whole script ran (stage {}, {})", st.stage, st.note), &mut fails);
    println!("{}", if fails.is_empty() { "PAD NAVIGATION TEST PASSED" } else { "PAD NAVIGATION TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
