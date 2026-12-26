// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Actor};
use biq_core::models::*;
use biq_ui::analysis::board_from_json;
use biq_ui::blunder;
use biq_ui::{headless, paths, Ctl, MainWindow};
use serde_json::Value;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn logic(fails: &mut Vec<String>) -> (Option<blunder::Warn>, Option<blunder::Warn>) {
    let env = paths::find_env().expect("env");
    let st = game::Settings::default();
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/analysis_fixture.json")).expect("fixture");
    let pos: Vec<Value> = serde_json::from_str(&text).unwrap();

    let mut tested = 0;
    let (mut own_clean, mut other_warned) = (true, true);
    let mut sample: Option<blunder::Warn> = None;
    for p in pos.iter().filter(|p| p["auction"].as_array().unwrap().len() >= 5).take(4) {
        let (board0, _, _, _) = board_from_json(p);
        let n = 2.min(board0.auction.len());
        let mut board = board0.clone();
        board.auction.truncate(n);
        board.tricks.clear();
        board.current_trick = None;
        let seat = ((board.dealer as usize + n) % 4) as Seat;
        if board.hand(seat).is_none() {
            continue;
        }
        let (eng, _) = game::computer_call(&env, &st, &board, seat);
        own_clean &= blunder::check_call(&env, &st, &board, seat, &eng).is_none();
        let mut cands: Vec<Bid> = vec![Bid { is_pass: true, ..Default::default() }, Bid { is_double: true, ..Default::default() }];
        for level in 1..=7i64 {
            for suit in [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP] {
                cands.push(Bid { level, suit: Some(suit), ..Default::default() });
            }
        }
        let other = cands.into_iter().filter(|c| game::call_is_legal(&board.auction, board.dealer, c)).find(|c| !blunder::bids_match(c, &eng));
        if let Some(o) = other {
            let w = blunder::check_call(&env, &st, &board, seat, &o);
            other_warned &= w.is_some();
            if sample.is_none() {
                sample = w;
            }
        }
        tested += 1;
    }
    check(tested > 0 && own_clean, &format!("the computer's own call is never warned ({tested} auctions)"), fails);
    check(tested > 0 && other_warned, "another legal call is warned", fails);
    let real_call = sample.clone();
    if let Some(w) = sample {
        check(w.title == "Possible bidding blunder" && w.text.contains("the native bidder would call") && w.sim.is_some(), &format!("the call's box names the computer's call and offers the simulation ({})", w.text.lines().next().unwrap_or("")), fails);
    }

    let (mut seen, mut own_ok, mut warned_any) = (0, true, 0);
    let mut real_card: Option<blunder::Warn> = None;
    let late: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/blunder_fixture.json")).expect("late fixture")).unwrap();
    for p in late.iter().take(24) {
        let (board, _, _, _) = board_from_json(p);
        let cur = board.current_trick.clone().unwrap();
        let seat = ((cur.leader as usize + cur.cards.len()) % 4) as Seat;
        let Some(hand) = board.hand(seat) else { continue };
        let legal = game::legal_cards(&hand.cards, cur.cards.first().map(|c| c.suit));
        if legal.len() < 2 {
            continue;
        }
        let Some((biq, _)) = game::card_hint(&env, &st, &board, seat) else { continue };
        seen += 1;
        own_ok &= blunder::check_card(&env, &st, &board, seat, biq).is_none();
        for c in legal {
            if let Some(w) = blunder::check_card(&env, &st, &board, seat, c) {
                warned_any += 1;
                if real_card.is_none() {
                    real_card = Some(w.clone());
                }
                own_ok &= c != biq && w.text.contains("looks like a blunder") && w.text.contains("trick");
            }
        }
    }
    check(seen > 0 && own_ok, &format!("the computer's own card is never warned; every warning names the loss ({seen} positions)"), fails);
    println!("     ({warned_any} cards warned over {seen} positions)");
    check(warned_any > 0, "the Monte-Carlo + double-dummy check flags some weak cards", fails);
    (real_call, real_card)
}

fn dd_logic(fails: &mut Vec<String>) -> String {
    let env = paths::find_env().expect("env");
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/blunder_fixture.json")).expect("late fixture");
    let pos: Vec<Value> = serde_json::from_str(&text).unwrap();
    let mut out = String::new();
    let (mut n, mut ok) = (0, true);
    for p in pos.iter().filter(|p| p["plays"].as_array().unwrap().len() % 4 == 0).take(4) {
        let (board, _, _, _) = board_from_json(p);
        let Some(t) = game::engine(&env).analyze_double_dummy(&board) else {
            ok = false;
            continue;
        };
        n += 1;
        let left = board.hand(0).map_or(0, |h| h.cards.len()) as i32;
        ok &= t.iter().all(|r| r.iter().all(|v| v.is_some_and(|x| (0..=13).contains(&x))));
        ok &= left >= 1;
        if out.is_empty() {
            out = biq_ui::ddmid::table_text(&t);
        }
    }
    check(n > 0 && ok, &format!("the double-dummy table of {n} mid-hand positions (between tricks) solves, every number a trick count"), fails);
    let lines: Vec<&str> = out.lines().collect();
    check(lines.len() == 5 && lines[0].contains("NT") && lines[1].starts_with("North") && lines[3].starts_with("South"), "the table is worded as the dialog: NT S H D C by North / East / South / West", fails);
    out
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let home = std::env::temp_dir().join(format!("biq_blunder_home_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", home.join("log"));
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let fails = Rc::new(RefCell::new(vec![]));
    let (real_call, real_card) = logic(&mut fails.borrow_mut());
    let dd_text = dd_logic(&mut fails.borrow_mut());

    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let hook = {
        let (win, ctl, fails, adapter, shots) = (win.as_weak(), ctl.clone(), fails.clone(), adapter.clone(), shots.clone());
        let dd_text = dd_text.clone();
        let (real_card, real_call) = (real_card.clone(), real_call.clone());
        move |busy: Rc<Cell<bool>>| {
            let win = win.upgrade().unwrap();
            let shot = {
                let (adapter, shots, size) = (adapter.clone(), shots.clone(), size);
                move |name: &str| {
                    if let Some(d) = &shots {
                        let _ = std::fs::create_dir_all(d);
                        let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("{name}.png")));
                    }
                }
            };
            let played = |ctl: &Ctl| -> usize {
                let s = ctl.shared.lock().unwrap();
                s.game.as_ref().map(|g| g.board.tricks.iter().map(|t| t.cards.len()).sum::<usize>() + g.board.current_trick.as_ref().map_or(0, |t| t.cards.len())).unwrap_or(0)
            };
            let card = {
                let s = ctl.shared.lock().unwrap();
                let g = s.game.as_ref().unwrap();
                assert!(matches!(g.actor(), Actor::Human(_)));
                g.legal_plays().first().copied().unwrap()
            };
            let code = card.code52();
            unsafe {
                std::env::set_var("BIQ_BLUNDER_CHECK", "1");
                std::env::set_var("BIQ_BLUNDER_FORCE", "card");
            }
            let before = played(&ctl);
            ctl.human_card(code);
            let step = Rc::new(Cell::new(0usize));
            let t0 = Instant::now();
            let timer = Timer::default();
            let (w2, ctl2, fails2, busy2, step2) = (win.as_weak(), ctl.clone(), fails.clone(), busy.clone(), step.clone());
            let dd_sizes2: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(vec![]));
            let dd_text2 = dd_text.clone();
            let played2 = played.clone();
            let (real_card2, real_call2) = (real_card.clone(), real_call.clone());
            timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
                let win = w2.upgrade().unwrap();
                let mut f = fails2.borrow_mut();
                let f = &mut *f;
                if t0.elapsed() > Duration::from_secs(60) {
                    check(false, "the blunder flow finished in time", f);
                    busy2.set(false);
                    return;
                }
                match step2.get() {
                    0 if win.get_bl_open() => {
                        check(played2(&ctl2) == before, "the click is held: no card was played", f);
                        check(win.get_bl_title().as_str() == "Possible blunder" && !win.get_bl_sim(), "the box says Possible blunder (no simulation for a card)", f);
                        shot("u8c_rust_blunder_card");
                        if let Some(w) = &real_card2 {
                            win.set_bl_title(w.title.clone().into());
                            win.set_bl_text(w.text.clone().into());
                            shot("u8d_rust_blunder_card_real");
                            println!("REAL CARD BOX: {} | {}", w.title, w.text.replace('\n', " / "));
                        }
                        ctl2.blunder_act(2);
                        check(!win.get_bl_open() && played2(&ctl2) == before, "Cancel closes the box and plays nothing", f);
                        ctl2.human_card(code);
                        step2.set(1);
                    }
                    1 if played2(&ctl2) > before => {
                        check(true, "the same card clicked again is played", f);
                        unsafe { std::env::set_var("BIQ_BLUNDER_FORCE", "card") };
                        ctl2.blunder_toggle();
                        let saved = std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
                        check(saved.contains("[teaching]") && saved.contains("check_user_actions = false"), "Check User Actions off is kept in bridge.toml", f);
                        if let Some(w) = &real_call2 {
                            win.set_bl_title(w.title.clone().into());
                            win.set_bl_text(w.text.clone().into());
                            win.set_bl_sim(true);
                            win.set_bl_open(true);
                            shot("u8d_rust_blunder_call_real");
                            println!("REAL CALL BOX: {} | {}", w.title, w.text.replace('\n', " / "));
                        }
                        win.set_bl_title("Possible bidding blunder".into());
                        win.set_bl_text("From S the native bidder would call 1\u{2660}, not 1NT.\nGet a hint (full explanation) or cancel and re-bid? Clicking the same call again after dismissing this box makes your original call.\nWhy (Precision90M): 12+ points, 5+ spades.".into());
                        win.set_bl_sim(true);
                        win.set_bl_open(true);
                        shot("u8c_rust_blunder_call");
                        win.set_bl_open(false);
                        let s = ctl2.shared.lock().unwrap();
                        let off = !blunder::enabled(&s);
                        drop(s);
                        check(off, "the menu's switch reads off", f);
                        let sizes: Vec<usize> = {
                            let s = ctl2.shared.lock().unwrap();
                            let g = s.game.as_ref().unwrap();
                            (0..4u8).map(|x| g.board.hand(x).map_or(0, |h| h.cards.len())).collect()
                        };
                        win.set_overlay_open(false);
                        ctl2.dd_analysis();
                        step2.set(2);
                        let _ = sizes.len();
                        *dd_sizes2.borrow_mut() = sizes;
                    }
                    2 if win.get_overlay_open() && !win.get_overlay_text().starts_with("Running") => {
                        let text = win.get_overlay_text().to_string();
                        let sizes = dd_sizes2.borrow().clone();
                        if sizes.iter().all(|&n| n == sizes[0]) {
                            let rows: Vec<&str> = text.lines().collect();
                            check(win.get_overlay_title().as_str() == "Double Dummy Analysis" && rows.len() == 5 && rows[0].contains("NT") && rows[1].starts_with("North") && rows[4].starts_with("West"), &format!("the DD table has a header and a row per seat ({} lines)", rows.len()), f);
                            let nums_ok = rows[1..].iter().all(|r| r[8..].split_whitespace().count() == 5 && r[8..].split_whitespace().all(|v| v.parse::<i32>().map(|n| (0..=13).contains(&n)).unwrap_or(v == "-")));
                            check(nums_ok, "five numbers a row, each a trick count", f);
                        } else {
                            check(text.contains("Finish the trick"), "a trick in progress: the window says to finish it (PyQt's process dies there)", f);
                        }
                        win.set_overlay_title("Double Dummy Analysis".into());
                        win.set_overlay_text(dd_text2.clone().into());
                        win.set_overlay_mono(true);
                        win.set_overlay_open(true);
                        shot("u8c_rust_dd_mid_hand");
                        win.set_overlay_open(false);
                        busy2.set(false);
                        step2.set(3);
                    }
                    _ => {}
                }
            });
            std::mem::forget(timer);
        }
    };
    let _ = headless::play_board_hooked(&win, &ctl, adapter.clone(), size, None, Duration::from_secs(600), false, Some(Rc::new(hook)));
    let n = fails.borrow().len();
    println!("{}", if n == 0 { "blunder_u8c: all ok".to_string() } else { format!("blunder_u8c: {n} FAIL") });
    let _ = std::fs::remove_dir_all(&home);
    biq_core::game::exit_clean(if n == 0 { 0 } else { 1 });
}
