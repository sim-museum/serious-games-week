// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Phase, Settings};
use biq_core::models::*;
use biq_ui::analysis::board_from_json;
use biq_ui::whatif::{controlled_seats, Line, Who, BIQ, DD};
use biq_ui::whatif_ui::{self, BidLine};
use biq_ui::{headless, paths, Ctl, MainWindow};
use serde_json::Value;
use slint::platform::Key;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn hands_of(p: &Value) -> [Vec<Card>; 4] {
    std::array::from_fn(|s| Hand::from_pbn(p["hands"]["NESW".chars().nth(s).unwrap().to_string().as_str()].as_str().unwrap()).unwrap().cards)
}

fn line_at(p: &Value, step: usize, others: u8) -> Line {
    let (board, contract, _, _) = board_from_json(p);
    let ctr = contract.unwrap();
    let mut rec = board.tricks.clone();
    if let Some(ct) = &board.current_trick {
        if !ct.cards.is_empty() {
            rec.push(ct.clone());
        }
    }
    Line::new(&hands_of(p), ctr, &board.auction, &rec, step, controlled_seats(Some(&ctr), &[SOUTH]), board.board_number, board.dealer, board.vulnerability, others).unwrap()
}

fn logic(fails: &mut Vec<String>) {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/analysis_fixture.json")).expect("fixture");
    let pos: Vec<Value> = serde_json::from_str(&text).unwrap();
    let (mut n, mut bad) = (0, 0);
    for p in &pos {
        let Some(wi) = p.get("wi") else { continue };
        let n_played = p["plays"].as_array().unwrap().len();
        let l = line_at(p, n_played, DD);
        let tp = l.to_play().map(|s| s as i64);
        let mut cards: Vec<(i64, i64)> = l.dd().map(|(_, v)| v.iter().map(|(c, t)| (c.code52() as i64, *t as i64)).collect()).unwrap_or_default();
        cards.sort();
        let got = serde_json::json!({
            "to_play": tp, "start_dd": l.start_dd.map(|v| v as i64),
            "cards": cards.iter().map(|(c, t)| serde_json::json!([c, t])).collect::<Vec<_>>(),
            "dd_card": if tp.is_some() { l.dd_card().map(|c| c.code52() as i64) } else { None },
        });
        n += 1;
        if &got != wi {
            bad += 1;
            println!("  position {}: python {wi}\n               rust   {got}", p["id"]);
        }
    }
    check(n > 0 && bad == 0, &format!("the what-if line's double-dummy numbers equal the Python WhatIfLine on {n} fixed positions ({bad} differ)"), fails);

    let mut tested = 0;
    let mut ok_all = true;
    for p in pos.iter().filter(|p| p["plays"].as_array().unwrap().len() <= 40).take(6) {
        let n_played = p["plays"].as_array().unwrap().len();
        let mut l = line_at(p, n_played, DD);
        let start = l.start_dd.unwrap();
        while !l.finished() {
            let c = l.dd_card().unwrap();
            l.play(c, Who::Dd).unwrap();
        }
        let got = l.tricks_won().0 as i32;
        tested += 1;
        if got != start {
            ok_all = false;
            println!("  position {}: double dummy {start}, the DD line made {got}", p["id"]);
        }
    }
    check(tested > 0 && ok_all, &format!("a play-on with the double-dummy card at all four seats from {tested} fixed positions ends at exactly the branch's double-dummy value"), fails);

    let p = &pos[0];
    let mut l = line_at(p, 0, DD);
    let start = l.start_dd.unwrap();
    let (seat, tr) = l.dd().unwrap();
    let top = tr.iter().map(|(_, v)| *v).max().unwrap();
    let worst = tr.iter().min_by_key(|(_, v)| *v).map(|(c, v)| (*c, *v)).unwrap();
    check(top == if seat_is_ns(seat) == seat_is_ns(l.contract.declarer) { start } else { 13 - start }, "the best card's number is the branch value (opening lead)", fails);
    l.play(worst.0, Who::You).unwrap();
    while !l.finished() {
        let c = l.dd_card().unwrap();
        l.play(c, Who::Dd).unwrap();
    }
    let leader_side_ns = seat_is_ns(seat);
    let decl_ns = seat_is_ns(l.contract.declarer);
    let leader_tricks = if leader_side_ns == decl_ns { l.tricks_won().0 } else { l.tricks_won().1 };
    check(leader_tricks as i32 == worst.1, &format!("a worse opening card ({}) makes exactly its double-dummy number ({} tricks) when both sides then play double dummy", worst.0.to_str(), worst.1), fails);
    check(l.undo(), "Undo takes back the person's card (and what followed)", fails);
    check(l.played.len() == l.start && l.to_play() == Some(seat), "after Undo the line is at the branch again", fails);

    let env = paths::find_env().expect("env");
    let mut st = Settings::default();
    st.sim_bidding = false;
    st.apply_process();
    let p = pos.iter().find(|p| p["auction"].as_array().unwrap().len() >= 6).unwrap();
    let (board, _, _, _) = board_from_json(p);
    let mut controlled = [false; 4];
    controlled[SOUTH as usize] = true;
    let steps = whatif_ui::user_call_steps(&board.auction, board.dealer, &controlled);
    let step = *steps.first().expect("South calls in the record");
    let mut b = BidLine::new(&hands_of(p), board.dealer, board.vulnerability, &board.auction, step, controlled, "", "", board.board_number).unwrap();
    check(b.calls.len() == step && b.calls.iter().all(|c| c.who == Who::Record) && b.bids() == board.auction[..step].to_vec(), "the auction before the branch is the record's", fails);
    check(b.user_to_call(), "the person is to call at the branch", fails);
    b.call(game_pass(), Who::You, "").unwrap();
    let mut guard = 0;
    while !b.finished() && guard < 40 {
        guard += 1;
        if b.user_to_call() {
            b.call(game_pass(), Who::You, "").unwrap();
        } else {
            let (bid, _) = b.biq_call(&env, &st);
            b.call(bid.unwrap(), Who::Biq, "").unwrap();
        }
    }
    check(b.finished() && b.calls.len() >= step + 1, &format!("the re-run auction ends ({} calls, the record had {})", b.calls.len(), board.auction.len()), fails);
    let contract = b.contract();
    let res = b.result().unwrap();
    check(res.contract == contract && (contract.is_none() || (res.tricks.is_some() && res.ns.is_some())), &format!("the new contract is scored double dummy ({:?} -> {:?} tricks, N/S {:?})", contract.map(|c| c.to_str()), res.tricks, res.ns), fails);
    check(b.undo(), "Undo takes back the person's last call", fails);
    while b.undo() {}
    check(b.calls.len() == step && !b.finished(), "after Undo of every call of the branch the auction is at the branch again", fails);
    let rec = b.record_result().unwrap();
    check(rec.contract.map(|c| c.to_str()) == contract_of_record(&board), "the record's own contract is scored the same way", fails);
}

fn contract_of_record(board: &BoardState) -> Option<String> {
    board.contract.map(|c| c.to_str())
}

fn game_pass() -> Bid {
    biq_core::game::pass()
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

fn key(win: &MainWindow, t: &str) {
    win.invoke_key(t.into(), false, false, false, false, false, false);
}

fn named(k: Key) -> String {
    String::from(char::from(k))
}

fn window(fails: &mut Vec<String>) {
    let size = (1400u32, 860u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let shot = |name: &str| {
        if let Some(d) = &shots {
            let _ = std::fs::create_dir_all(d);
            let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("{name}.png")));
        }
    };
    ctl.start();
    win.invoke_autoplay();
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(1500), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) && s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    check(ok, "a board was played by Autoplay and the closed room came in", fails);
    if !ok {
        return;
    }
    ctl.open_compare();
    let has_contract = ctl.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.contract.is_some());
    check(win.get_cmp_open() && has_contract, "Compare is open on a board with a contract", fails);
    for _ in 0..9 {
        key(&win, &named(Key::RightArrow));
    }
    key(&win, "o");
    check(win.get_wi_open(), "O opens the what-if screen", fails);
    let c3 = ctl.clone();
    let w3 = win.as_weak();
    let ok = wait_until(Duration::from_secs(300), move || {
        let _ = &w3;
        let s = c3.shared.lock().unwrap();
        s.wi.as_ref().is_some_and(|w| !w.busy && w.line.as_ref().is_some_and(|l| l.user_to_play() || l.finished()))
    });
    check(ok, "the computer plays until the person's turn", fails);
    let d = win.get_wi();
    let nb = d.buttons.row_count();
    let finished0 = ctl.shared.lock().unwrap().wi.as_ref().unwrap().line.as_ref().unwrap().finished();
    check(nb > 0 || finished0, &format!("the person's legal cards are buttons ({nb})"), fails);
    if nb > 0 {
        let notes: Vec<String> = (0..nb).map(|i| d.buttons.row_data(i).unwrap().note.to_string()).collect();
        check(notes.iter().all(|n| n.parse::<i32>().is_ok()), &format!("every card carries its double-dummy number {notes:?}"), fails);
        check(d.status.to_string().starts_with("Your turn"), "the status says whose turn it is", fails);
        shot("u8b_rust_whatif_midline");
    }
    let mut guard = 0;
    loop {
        guard += 1;
        let (fin, user) = {
            let s = ctl.shared.lock().unwrap();
            let l = s.wi.as_ref().unwrap().line.as_ref().unwrap();
            (l.finished(), l.user_to_play())
        };
        if fin || guard > 80 {
            break;
        }
        if user {
            let d = win.get_wi();
            let b = d.buttons.row_data(0).expect("a card");
            ctl.wi_pick(b.id);
        }
        let c = ctl.clone();
        wait_until(Duration::from_secs(300), move || {
            let s = c.shared.lock().unwrap();
            s.wi.as_ref().is_some_and(|w| !w.busy && w.last_trick.is_none() && w.line.as_ref().is_some_and(|l| l.user_to_play() || l.finished()))
        });
    }
    let (fin, decl, start_dd, rec_decl) = {
        let s = ctl.shared.lock().unwrap();
        let w = s.wi.as_ref().unwrap();
        let l = w.line.as_ref().unwrap();
        (l.finished(), l.tricks_won().0, l.start_dd, w.rec_decl)
    };
    check(fin, "the line is played to the end", fails);
    let status = win.get_wi().status.to_string();
    check(status.starts_with("This line: declarer") && status.contains("double dummy at the branch") && status.contains(&format!("the record {}", rec_decl.unwrap_or(-1))), &format!("the result stands against the double dummy and the record: {status}"), fails);
    check(status.contains(&format!("declarer {decl} tricks")) && start_dd.is_some(), "the result shows the line's tricks", fails);
    shot("u8b_rust_whatif_finished");
    ctl.wi_undo();
    let un = ctl.shared.lock().unwrap().wi.as_ref().unwrap().line.as_ref().unwrap().finished();
    check(!un, "Undo takes the person's last card back", fails);
    ctl.wi_restart();
    let rs = ctl.shared.lock().unwrap().wi.as_ref().unwrap().line.as_ref().unwrap().played.iter().all(|p| p.2 == Who::Record);
    check(rs, "Restart goes back to the branch point", fails);
    key(&win, &named(Key::Escape));
    check(!win.get_wi_open() && win.get_cmp_open(), "Escape closes the what-if screen and Compare is still there", fails);

    key(&win, "c");
    check(win.get_wi_open(), "C opens the what-if screen on the closed room", fails);
    ctl.wi_close();

    key(&win, "b");
    check(win.get_wi_open() && win.get_wi().bid_mode, "B opens the call line", fails);
    let c4 = ctl.clone();
    let ok = wait_until(Duration::from_secs(600), move || {
        let s = c4.shared.lock().unwrap();
        s.wi.as_ref().is_some_and(|w| !w.busy && w.bl.as_ref().is_some_and(|b| b.user_to_call() || b.finished()))
    });
    check(ok, "biq calls until the person's call", fails);
    let nb = win.get_wi().buttons.row_count();
    check(nb >= 1 || ctl.shared.lock().unwrap().wi.as_ref().unwrap().bl.as_ref().unwrap().finished(), &format!("the legal calls are buttons ({nb})"), fails);
    shot("u8b_rust_whatif_call");
    let mut guard = 0;
    loop {
        guard += 1;
        let (fin, user) = {
            let s = ctl.shared.lock().unwrap();
            let b = s.wi.as_ref().unwrap().bl.as_ref().unwrap();
            (b.finished(), b.user_to_call())
        };
        if fin || guard > 40 {
            break;
        }
        if user {
            ctl.wi_pick(0);
        }
        let c = ctl.clone();
        wait_until(Duration::from_secs(600), move || {
            let s = c.shared.lock().unwrap();
            s.wi.as_ref().is_some_and(|w| !w.busy && w.bl.as_ref().is_some_and(|b| b.user_to_call() || b.finished()))
        });
    }
    let fin = ctl.shared.lock().unwrap().wi.as_ref().unwrap().bl.as_ref().unwrap().finished();
    check(fin, "the re-run auction ends", fails);
    let st = win.get_wi().status.to_string();
    check(st.starts_with("Final contract"), &format!("the status gives the final contract double dummy: {st}"), fails);
    shot("u8b_rust_whatif_call_done");
    let has_contract = ctl.shared.lock().unwrap().wi.as_ref().unwrap().bl.as_ref().unwrap().contract().is_some();
    if has_contract {
        ctl.wi_play_out();
        let ok = ctl.shared.lock().unwrap().wi.as_ref().is_some_and(|w| w.line.is_some());
        check(ok && win.get_wi_open() && !win.get_wi().bid_mode, "Play it out opens the card line on the new contract", fails);
    }
    ctl.wi_close();
    check(!win.get_wi_open(), "Close closes", fails);

    let vars = ctl.shared.lock().unwrap().vars.list.clone();
    let want = 2;
    check(vars.len() == want, &format!("the lines the person played are kept as {} variations (want {want}): {:?}", vars.len(), vars.iter().map(|v| v.text(0, NORTH)).collect::<Vec<_>>()), fails);
    check(vars.first().is_some_and(|v| v.room == 0 && v.from_call.is_none() && !v.cards.is_empty() && v.tricks.is_some()), "variation 1: the open room's play from the chosen card", fails);
    check(vars.get(1).is_some_and(|v| v.room == 0 && v.from_call.is_some() && !v.calls.is_empty() && (v.contract.is_some() || !has_contract)), "variation 2: another auction (played out when it has a contract)", fails);
    ctl.show();
    check(win.get_cmp_open() && win.get_cmp_vars().row_count() == vars.len() && win.get_cmp_var_note().contains("Your variations"), "Compare lists the variations", fails);
    shot("item2_compare_variations");
    let save_dir = std::env::temp_dir().join(format!("biq_whatif_save_{}", std::process::id()));
    unsafe { std::env::set_var("BIQ_COPY_DIR", &save_dir) };
    ctl.shared.lock().unwrap().annot.sync = true;
    win.invoke_cmp_whatif(5);
    let saved = ctl.shared.lock().unwrap().vars.saved.clone();
    check(saved.as_ref().is_some_and(|p| p.exists() && p.with_extension("pbn").exists() && p.with_extension("pdf").exists()), &format!("Save board writes .bdl .pbn .pdf ({saved:?})"), fails);
    shot("item2_save_box");
    if let Some(p) = saved {
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        let back = biq_ui::variations::facts_from_bdl(&text);
        check(back.as_ref().is_ok_and(|f| f.variations == vars && f.closed.is_some()), &format!("the .bdl holds both rooms and the variations exactly ({:?} / {:?})", back.as_ref().err(), back.as_ref().ok().map(|f| f.variations.iter().zip(&vars).position(|(a, b)| a != b))), fails);
        let pbn = std::fs::read_to_string(p.with_extension("pbn")).unwrap_or_default();
        check(pbn.contains("{Variation 1, open room") && pbn.matches("[Room ").count() == 2, "the .pbn has both rooms and the variations as comments", fails);
        ctl.close_compare();
        ctl.shared.lock().unwrap().vars = Default::default();
        let r = biq_ui::variations::load_into(&mut ctl.shared.lock().unwrap(), &p);
        ctl.show();
        check(r.is_ok() && win.get_cmp_open() && win.get_cmp_vars().row_count() == vars.len(), &format!("Load .bdl: Compare shows the board with its {} variations ({r:?})", vars.len()), fails);
        shot("item2_compare_loaded");
        win.invoke_cmp_whatif(5);
        let again = ctl.shared.lock().unwrap().vars.saved.clone().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| biq_ui::variations::facts_from_bdl(&t).ok());
        check(again.is_some_and(|f| f.variations == vars), "a save of the loaded board keeps the variations", fails);
        ctl.close_compare();
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let home = std::env::temp_dir().join(format!("biq_whatif_home_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_WHATIF_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", home.join("log"));
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let mut fails = vec![];
    logic(&mut fails);
    window(&mut fails);
    println!("{}", if fails.is_empty() { "whatif: all ok".to_string() } else { format!("whatif: {} FAIL", fails.len()) });
    let _ = std::fs::remove_dir_all(&home);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
