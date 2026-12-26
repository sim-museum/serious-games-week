// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::dds;
use biq_core::game::Phase;
use biq_core::models::*;
use biq_core::play::dd_cards;
use biq_ui::{after, headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    if !ok {
        println!("FAIL {what}");
        fails.push(what.to_string());
    } else {
        println!("ok   {what}");
    }
}

fn badges(m: slint::ModelRc<biq_ui::CardV>) -> Vec<(u8, String, bool, i32)> {
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|c| (c.code as u8, c.badge.to_string(), c.lost, c.bkind)).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1280u32, 800u32);
    let board = std::env::var("BIQ_TEST_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(3);
    let logdir = std::env::temp_dir().join(format!("biq_after_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&logdir);
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", &logdir);
        std::env::set_var("XDG_DATA_HOME", logdir.join("xdg"));
        std::env::remove_var("SGW_HOME");
    }
    let _adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let env = paths::find_env();
    let ctl = Ctl::new(&win, env, board);
    let mut fails = vec![];
    ctl.start();
    win.invoke_autoplay();

    let mut timed_out = false;
    for attempt in 0..8 {
        let flag = Rc::new(RefCell::new(false));
        let t0 = Instant::now();
        let timer = Timer::default();
        {
            let (flag, ctl) = (flag.clone(), ctl.clone());
            timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
                if t0.elapsed() > Duration::from_secs(1500) {
                    *flag.borrow_mut() = true;
                    let _ = slint::quit_event_loop();
                    return;
                }
                let ready = {
                    let s = ctl.shared.lock().unwrap();
                    s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.after.dd.is_some() && s.after.steps.is_some()
                };
                if ready {
                    let _ = slint::quit_event_loop();
                }
            });
        }
        slint::run_event_loop().expect("event loop");
        drop(timer);
        timed_out = *flag.borrow();
        let n_lost = ctl.shared.lock().unwrap().after.steps.as_ref().map(|st| st.lost.len()).unwrap_or(0);
        let has_contract = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.contract.is_some()).unwrap_or(false);
        println!("board {}: contract {has_contract}, {n_lost} cards lost tricks", ctl.shared.lock().unwrap().board_no);
        if timed_out || (has_contract && n_lost > 0) || attempt == 7 {
            break;
        }
        ctl.new_deal();
        win.invoke_autoplay();
    }
    check(!timed_out, "the board finished and the double-dummy worker answered before the time limit", &mut fails);

    let (g, after_data) = {
        let s = ctl.shared.lock().unwrap();
        (s.game.clone().unwrap(), s.after.clone())
    };
    let c = g.contract;
    check(c.is_some(), "the test board has a contract (try BIQ_TEST_BOARD=N otherwise)", &mut fails);
    let c = c.unwrap();
    let trump = Some(c.suit);
    let hands: [Option<Hand>; 4] = [0, 1, 2, 3].map(|s| Some(Hand { cards: g.original[s].clone() }));
    let tricks = g.board.tricks.clone();
    let a = g.board.auction.len();
    let n_cards: usize = tricks.iter().map(|t| t.cards.len()).sum();
    check(n_cards == 52, "52 cards were played", &mut fails);

    check(win.get_score_open(), "the Playing finished dialog is open at the end of the board", &mut fails);
    check(win.get_score_banner().starts_with("playing finished: "), "its banner", &mut fails);
    check(win.get_score_contract().contains(&format!(" by {}", seat_to_char(c.declarer))), "it names the contract and declarer", &mut fails);
    let pbn = after::deal_pbn(&g.original);
    let table = dds::solve_dd_table(&pbn).expect("independent table");
    let cells = win.get_dd_cells();
    check(cells.row_count() == 20, "the double-dummy table has 20 cells (4 declarers x NT S H D C)", &mut fails);
    let mut table_ok = true;
    for seat in 0..4 {
        for (col, strain) in [4usize, 0, 1, 2, 3].into_iter().enumerate() {
            let shown = cells.row_data(seat * 5 + col).map(|s| s.to_string()).unwrap_or_default();
            if Some(shown.clone()) != table[seat][strain].map(|n| n.to_string()) {
                println!("  cell seat {seat} strain {strain}: window {shown}, solver {:?}", table[seat][strain]);
                table_ok = false;
            }
        }
    }
    check(table_ok, "every double-dummy cell equals an independent solve of the deal", &mut fails);
    let hi = win.get_dd_hi();
    check(hi == c.declarer as i32 * 5 + if c.suit == NOTRUMP { 0 } else { c.suit as i32 + 1 }, "the contract's cell is the highlighted one", &mut fails);
    let par = dds::solve_dd_tables_par(&[pbn.as_str()], after::vul_mode(g.board.vul())).expect("par")[0].1;
    let par_shown = win.get_par_text().to_string();
    let raw = dds::solve_dd_table_par_text(&pbn, after::vul_mode(g.board.vul())).expect("par text");
    println!("  par text: {par_shown:?} (N/S par score {par}); libdds says {:?} / {:?}", raw.1, raw.2);
    check(!par_shown.is_empty() && par_shown != "...", "par is shown", &mut fails);
    check(par == 0 || par_shown.contains(&par.abs().to_string()), "the par text carries the solver's par score", &mut fails);

    println!("  log text: {:?}; files in the log folder: {:?}", win.get_log_text().to_string(), std::fs::read_dir(&logdir).map(|d| d.filter_map(|e| e.ok().map(|e| e.file_name())).collect::<Vec<_>>()).unwrap_or_default());
    let sgw = logdir.join("log-001.sgw");
    let sgw_text = std::fs::read_to_string(&sgw).unwrap_or_default();
    check(sgw_text.starts_with("DOCTYPE: SGW 0.5") && sgw_text.contains(&format!("  Deal code: {}", biq_core::pavlicek::deal_id(&g.original))), "the board was written to log-001.sgw with its deal code", &mut fails);
    check(std::fs::metadata(logdir.join("log-001.ppl")).map(|m| m.len() == 774).unwrap_or(false), "log-001.ppl is 774 bytes", &mut fails);
    check(std::fs::read_to_string(logdir.join("log-001.pbn")).map(|t| t.contains("[Board \"")).unwrap_or(false), "log-001.pbn has the board", &mut fails);
    check(win.get_log_text().contains("log-001.sgw"), "the dialog says where the board was logged", &mut fails);

    win.invoke_dd_review();
    check(win.get_review_open() && win.get_rv_dd() && !win.get_score_open(), "DD review opens the stepping review (numbers on) and closes the dialog", &mut fails);
    let lost = dd_cards::tricks_lost(&hands, &tricks, trump);
    let first_lost = lost.first().map(|d| a + d.step as usize);
    check(
        lost.is_empty() || Some(win.get_rv_pos().to_string()) == first_lost.map(|p| format!("Position: {p} / {}", a + 52)),
        "it opens at the first card that lost tricks",
        &mut fails,
    );
    println!("  {} cards lost tricks double dummy", lost.len());
    let list_rows = (0..win.get_rv_rows().row_count()).filter_map(|i| win.get_rv_rows().row_data(i)).filter(|r| r.text.starts_with("Trick ") && r.text.contains("(best ")).count();
    check(list_rows == lost.len(), "the review's list holds every card that lost tricks", &mut fails);
    win.invoke_rv_nav(0);
    check(win.get_rv_pos().to_string() == format!("Position: 0 / {}", a + 52), "|< goes to the start", &mut fails);
    let mut bad = vec![];
    let mut cards_checked = 0usize;
    let mut numbers_checked = 0usize;
    for pos in 0..=(a + 52) {
        let want = format!("Position: {pos} / {}", a + 52);
        if win.get_rv_pos().to_string() != want {
            bad.push(format!("position text at {pos}: {}", win.get_rv_pos()));
            break;
        }
        if pos >= a {
            let step = pos - a;
            if step > 0 {
                let ti = (step - 1) / 4;
                let t = &tricks[ti];
                let k = (step - ti * 4).min(4);
                let slots = win.get_trick();
                for j in 0..k {
                    let seat = (t.leader as usize + j) % 4;
                    let card = t.cards[j];
                    let (tp, list) = dd_cards::card_tricks(&hands, &tricks, (ti * 4 + j) as i64, trump).expect("position");
                    assert_eq!(tp as usize, seat);
                    let top = list.iter().map(|(_, v)| *v).max().unwrap();
                    let v = list.iter().find(|(c, _)| *c == card).map(|(_, v)| *v);
                    let s = slots.row_data(seat).unwrap();
                    let (want_badge, want_lost, cost) = match v {
                        None => (String::new(), false, 0),
                        Some(v) if top > v => (format!("-{}", top - v), true, top - v),
                        Some(_) => ("0".to_string(), false, 0),
                    };
                    cards_checked += 1;
                    if !s.filled || s.badge.to_string() != want_badge || s.lost != want_lost {
                        bad.push(format!("step {step}: trick {} card {j} ({}): window badge {:?} lost {}, biq_core cost {cost}", ti + 1, card.to_str(), s.badge, s.lost));
                    }
                }
                let shown = (0..4).filter(|i| slots.row_data(*i).map(|s| s.filled).unwrap_or(false)).count();
                if shown != k {
                    bad.push(format!("step {step}: {shown} cards on the table, expected {k}"));
                }
            }
            if step < 52 {
                let (tp, list) = dd_cards::card_tricks(&hands, &tricks, step as i64, trump).expect("position");
                let top = list.iter().map(|(_, v)| *v).max().unwrap();
                for (seat, m) in [(NORTH, win.get_north()), (EAST, win.get_east()), (SOUTH, win.get_south()), (WEST, win.get_west())] {
                    for (code, badge, _lost, kind) in badges(m) {
                        let card = Card::from_code52(code);
                        if seat == tp {
                            match list.iter().find(|(c, _)| *c == card).map(|(_, v)| *v) {
                                Some(v) => {
                                    numbers_checked += 1;
                                    if badge != v.to_string() || kind != if v == top { 1 } else { 2 } {
                                        bad.push(format!("step {step}: {} {} number {badge:?} kind {kind}, biq_core {v} (best {top})", seat_to_char(seat), card.to_str()));
                                    }
                                }
                                None => {
                                    if !badge.is_empty() {
                                        bad.push(format!("step {step}: {} {} has a number but libdds gave none", seat_to_char(seat), card.to_str()));
                                    }
                                }
                            }
                        } else if !badge.is_empty() {
                            bad.push(format!("step {step}: {} {} has a number but is not to play", seat_to_char(seat), card.to_str()));
                        }
                    }
                }
            } else {
                for m in [win.get_north(), win.get_east(), win.get_south(), win.get_west()] {
                    if m.row_count() != 0 {
                        bad.push("cards left in a hand after the last card".into());
                    }
                }
            }
            let played_by = |seat: usize| tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, _)| (t.leader as usize + i) % 4)).take(step).filter(|s| *s == seat).count();
            for (seat, m) in [(0usize, win.get_north()), (1, win.get_east()), (2, win.get_south()), (3, win.get_west())] {
                if m.row_count() != 13 - played_by(seat) {
                    bad.push(format!("step {step}: seat {seat} shows {} cards, expected {}", m.row_count(), 13 - played_by(seat)));
                }
            }
        }
        if pos < a + 52 {
            win.invoke_rv_nav(3);
        }
    }
    check(bad.is_empty(), &format!("{cards_checked} played cards' costs and {numbers_checked} numbers on cards match biq_core at every position (>)"), &mut fails);
    for b in bad.iter().take(8) {
        println!("  {b}");
    }
    check(!win.get_rv_can_next(), "at the end > and >| are off", &mut fails);
    win.invoke_rv_nav(0);
    win.invoke_rv_nav(4);
    check(win.get_rv_pos().to_string() == format!("Position: {} / {}", (a + 4).min(a + 52), a + 52), ">> from the start goes to the end of trick 1", &mut fails);
    win.invoke_rv_nav(1);
    check(win.get_rv_pos().to_string() == format!("Position: {a} / {}", a + 52), "<< goes back to the start of the play", &mut fails);
    win.invoke_rv_nav(6);
    if let Some(d) = lost.iter().find(|d| d.step > 0) {
        check(win.get_rv_pos().to_string() == format!("Position: {} / {}", a + d.step as usize, a + 52), "Next DD error jumps to the next losing card", &mut fails);
    }
    win.invoke_rv_nav(5);
    win.invoke_rv_nav(2);
    check(win.get_rv_pos().to_string() == format!("Position: {} / {}", a + 51, a + 52), ">| then < is one card back", &mut fails);
    win.invoke_rv_toggle_dd();
    check(!win.get_rv_dd(), "DD numbers can be switched off", &mut fails);
    win.invoke_rv_close();
    check(!win.get_review_open(), "Close leaves the review", &mut fails);
    win.invoke_evaluate();
    check(win.get_eval_open(), "the Evaluate button opens its dialog", &mut fails);
    win.invoke_eval_own();
    check(!win.get_eval_open(), "Own Hand closes the dialog and starts the evaluation", &mut fails);
    let t1 = Instant::now();
    let timer = Timer::default();
    {
        let w = win.as_weak();
        timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
            let Some(win) = w.upgrade() else { return };
            if win.get_overlay_open() || t1.elapsed() > Duration::from_secs(120) {
                let _ = slint::quit_event_loop();
            }
        });
    }
    slint::run_event_loop().expect("event loop");
    drop(timer);
    let text = win.get_overlay_text().to_string();
    check(win.get_overlay_open() && win.get_overlay_title().contains("South's evaluation of South's hand"), "the answer comes up with the Bidround title", &mut fails);
    let south_hcp: i32 = g.original[SOUTH as usize].iter().map(|c| c.hcp()).sum();
    check(text.contains(&format!("min - exp - max:  {:.1}", south_hcp as f64)), &format!("South's own hand is evaluated exactly (HP {south_hcp})"), &mut fails);
    println!("{text}");
    let _ = std::fs::remove_dir_all(&logdir);
    println!("{}", if fails.is_empty() { "AFTER-BOARD TEST PASSED".to_string() } else { format!("AFTER-BOARD TEST FAILED: {fails:?}") });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
