// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_ui::{evalactions, headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::rc::Rc;
use std::time::{Duration, Instant};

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

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn rows(w: &MainWindow) -> Vec<(String, String, i32)> {
    let m = w.get_ea_rows();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| (r.label.to_string(), r.detail.to_string(), r.kind)).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let board = std::env::var("BIQ_TEST_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(3);
    let out = std::env::var("BIQ_TEST_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/u9_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let home = biq_ui::testenv::scratch_home().unwrap();
    unsafe {
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), board);
    ctl.start();
    win.invoke_autoplay();
    for attempt in 0..8 {
        let c2 = ctl.clone();
        let done = wait_until(Duration::from_secs(900), move || {
            let s = c2.shared.lock().unwrap();
            s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.after.steps.is_some()
        });
        check(done, "the board finished and the double-dummy worker answered", &mut fails);
        let (has_contract, n_lost) = {
            let s = ctl.shared.lock().unwrap();
            (s.game.as_ref().map(|g| g.contract.is_some()).unwrap_or(false), s.after.steps.as_ref().map(|st| st.lost.len()).unwrap_or(0))
        };
        if !done || (has_contract && n_lost > 0) || attempt == 7 {
            break;
        }
        ctl.new_deal();
        win.invoke_autoplay();
    }
    let (fb, env, settings, lost) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (biq_ui::ai::FinishedBoard::from_game(g), s.env.clone().unwrap(), s.settings.clone(), s.after.steps.as_ref().unwrap().lost.clone())
    };
    let c = fb.contract.expect("a contract");
    println!("board {}: contract {}{} by {}, {} cards lost tricks", fb.board.board_number, c.level, suit_to_char(c.suit), seat_to_char(c.declarer), lost.len());

    ctl.open_review(true);
    win.invoke_rv_analysis();
    check(win.get_ea_open() && win.get_ea_page() == 0, "Analysis opens the setup page", &mut fails);
    check(win.get_ea_cards() && !win.get_ea_auction() && win.get_ea_seat() == SOUTH as i32, "as PyQt opens it: card play ticked, auction not, South", &mut fails);
    shot("u9_rust_eval_setup.png");

    win.invoke_ea_start();
    let w2 = win.as_weak();
    let got = wait_until(Duration::from_secs(120), move || w2.upgrade().map(|w| w.get_ea_page() == 1).unwrap_or(false));
    check(got, "Start shows the list", &mut fails);
    let r = rows(&win);
    let want = evalactions::evaluate(&fb, &env, &settings, Some(&lost), evalactions::Opts { auction: false, cards: true, seat: SOUTH });
    let south_side = c.declarer == SOUTH || seat_partner(c.declarer) == SOUTH;
    check(r.len() == want.len() && r.len() == if south_side { 26 } else { 13 }, &format!("{} card rows ({})", r.len(), if south_side { "South's side declares: both hands" } else { "South's own 13 cards" }), &mut fails);
    check(r.iter().zip(&want).all(|(a, b)| a.0 == b.label && a.1 == b.detail), "the rows are evalactions::evaluate's", &mut fails);
    let bad_rows = r.iter().filter(|x| x.2 == 1).count();
    let want_bad = want.iter().filter(|x| x.status == evalactions::Status::Bad).count();
    let lost_for: usize = lost.iter().filter(|d| if south_side { d.seat == c.declarer || d.seat == seat_partner(c.declarer) } else { d.seat == SOUTH }).count();
    check(bad_rows == want_bad && bad_rows == lost_for, &format!("{bad_rows} red rows = the solver's cards that lost tricks for that seat"), &mut fails);
    check(r.iter().filter(|x| x.2 == 1).all(|x| x.1.starts_with("DD \u{2212}")), "a red row names the cost (DD -n) and the best cards", &mut fails);
    check(r.iter().filter(|x| x.2 == 0).all(|x| x.1.contains("optimal")), "a green row says the card was double-dummy optimal", &mut fails);
    check(r[0].0.starts_with("#01.") && r[0].0.contains(' '), "labels are #trick.position  seat card", &mut fails);
    shot("u9_rust_eval_cards.png");

    win.invoke_ea_back();
    win.invoke_ea_toggle(0);
    win.invoke_ea_toggle(1);
    win.invoke_ea_pick_seat(WEST as i32);
    check(win.get_ea_page() == 0 && win.get_ea_auction() && !win.get_ea_cards() && win.get_ea_seat() == WEST as i32, "the setup keeps the ticks and the seat", &mut fails);
    win.invoke_ea_start();
    let w2 = win.as_weak();
    wait_until(Duration::from_secs(120), move || w2.upgrade().map(|w| w.get_ea_page() == 1).unwrap_or(false));
    let r = rows(&win);
    let want = evalactions::evaluate(&fb, &env, &settings, Some(&lost), evalactions::Opts { auction: true, cards: false, seat: WEST });
    println!("West's calls: {:?}", r);
    check(!r.is_empty() && r.len() == want.len() && r.iter().zip(&want).all(|(a, b)| a.0 == b.label && a.1 == b.detail), &format!("{} call rows for West, as evaluate gives them", r.len()), &mut fails);
    check(r.iter().all(|x| x.0.contains("  bid  ")), "labels are #NN  bid  call", &mut fails);
    check(r.iter().all(|x| if x.1.starts_with("System: ") { x.2 == 2 } else { x.2 == 0 || x.2 == 2 }), "a call that differs from the system's says System: first (amber)", &mut fails);
    shot("u9_rust_eval_calls.png");
    win.invoke_ea_back();
    win.invoke_ea_toggle(1);
    win.invoke_ea_start();
    let w2 = win.as_weak();
    wait_until(Duration::from_secs(120), move || w2.upgrade().map(|w| w.get_ea_page() == 1).unwrap_or(false));
    let r = rows(&win);
    let want = evalactions::evaluate(&fb, &env, &settings, Some(&lost), evalactions::Opts { auction: true, cards: true, seat: WEST });
    check(r.len() == want.len() && r.iter().take_while(|x| x.0.contains("bid")).count() > 0, "auction and card play together: the calls first, then the cards", &mut fails);
    win.invoke_ea_close();
    check(!win.get_ea_open(), "Close shuts the window", &mut fails);

    println!("{} FAIL", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
