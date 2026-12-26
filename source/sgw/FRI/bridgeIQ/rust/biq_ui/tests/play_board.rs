// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::ComponentHandle;
use std::time::Duration;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1060u32, 720u32);
    let board = std::env::var("BIQ_TEST_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(3);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let env = paths::find_env();
    println!("data: {:?}", env.as_ref().map(|e| e.data_dir.clone()));
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_test_log_{}", std::process::id())));
    }
    let ctl = Ctl::new(&win, env, board);
    let r = headless::play_board_as_south(&win, &ctl, adapter.clone(), size, shots, Duration::from_secs(1500));
    println!("{r:#?}");

    let mut fails = vec![];
    check(!r.timed_out, "the board finished before the time limit", &mut fails);
    check(r.finished, "the score screen was reached", &mut fails);
    check(r.ticks_while_thinking >= 1, "the window kept running (timer ticks) while the computer thought on its worker thread", &mut fails);
    check(r.human_calls >= 1, "South made at least one call from the bidding box", &mut fails);
    check(r.phase_seen_play, "play started with a contract", &mut fails);
    check(r.human_cards >= 1, "South played at least one card by a click", &mut fails);
    check(r.next_cards >= 1, "with the trick pause off a finished trick waited for Next card, and pressing it went on", &mut fails);
    check(!r.title.is_empty() && r.title.contains(" by "), "the score screen names the contract and declarer", &mut fails);
    check(r.detail.contains("tricks") && r.detail.contains("points"), "the score screen shows tricks and points", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.board.tricks.len() == 13, "13 tricks were played", &mut fails);
        check(g.ns_tricks + g.ew_tricks == 13, "every trick went to a side", &mut fails);
        let o = g.outcome.clone().unwrap();
        check(o.ns_score == -o.ew_score, "the score is zero-sum", &mut fails);
        let c = o.contract.unwrap();
        let again = biq_core::scoring::calculate_contract_score(&c, o.declarer_tricks as i32, g.board.vul().is_vulnerable(c.declarer)) as i64;
        let expect_ns = if biq_core::models::seat_is_ns(c.declarer) { again } else { -again };
        check(o.ns_score == expect_ns, "the score is the scoring rule's for the contract and tricks", &mut fails);
        let all: usize = g.board.tricks.iter().map(|t| t.cards.len()).sum();
        check(all == 52, "52 cards were played", &mut fails);
        check(biq_core::game::determine_contract(&g.board.auction, g.board.dealer) == Some(c), "the contract is the auction's", &mut fails);
    }
    let rk = headless::play_board(&win, &ctl, adapter, size, None, Duration::from_secs(1500), true);
    check(!rk.timed_out && rk.finished, "keyboard-only board: the score screen was reached", &mut fails);
    check(rk.human_calls >= 1 && rk.phase_seen_play, "keyboard-only board: South called from the keyboard and play started", &mut fails);
    check(rk.human_cards >= 2, "keyboard-only board: South played cards (selection + Enter, and suit + rank)", &mut fails);
    check(rk.title.contains(" by "), "keyboard-only board: the score screen names the contract", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.board.tricks.len() == 13, "keyboard-only board: 13 tricks", &mut fails);
    }
    if let Some(d) = &r.shots.first() {
        println!("screenshots in {}", d.parent().unwrap().display());
    }
    println!("{}", if fails.is_empty() { "PLAY TEST PASSED" } else { "PLAY TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
