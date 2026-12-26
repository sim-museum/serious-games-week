// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder_base::parse_auction;
use biq_core::bidding_systems::get_system;
use biq_core::game::{self, Game, Phase};
use biq_core::models::*;
use biq_ui::{blunder, paths, simboth};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn bid(level: i64, suit: Suit) -> Bid {
    Bid { level, suit: Some(suit), ..Default::default() }
}

fn main() {
    biq_ui::testenv::isolate();
    let env = paths::find_env().expect("env");
    let st = game::Settings::default();
    st.apply_process();
    st.begin_auction(&env);
    let (ns, ew) = st.side_names();
    let mut fails: Vec<String> = vec![];
    let mut g = Game::new_board(&env, 714).unwrap();
    check(g.board.dealer == EAST, "board 714: East deals", &mut fails);
    let (mut at_n, mut at_e) = (None, None);
    while g.phase == Phase::Bidding {
        let seat = g.to_act;
        if seat == NORTH && g.board.auction.len() == 7 {
            at_n = Some(g.board.clone());
        }
        if seat == EAST && g.board.auction.len() == 4 {
            at_e = Some(g.board.clone());
        }
        let (b, _) = game::computer_call(&env, &st, &g.board, seat);
        g.call(b).unwrap();
    }
    println!("computer auction: {}", g.board.auction.iter().map(blunder::call_name).collect::<Vec<_>>().join(" "));
    let (Some(bn), Some(be)) = (at_n, at_e) else {
        check(false, "the auction reaches North's and East's second turns", &mut fails);
        game::exit_clean(1);
    };
    let pass = game::pass();
    let run = |board: &BoardState, seat: Seat, biq: &Bid, you: &Bid| {
        let hand = board.hand(seat).cloned().unwrap();
        let state = parse_auction(seat, board.dealer, &board.auction, board.vul());
        let sys = get_system(&env.sys_dir, if seat_is_ns(seat) { &ns } else { &ew });
        let r = simboth::compare(&env.data_dir, &state, &hand, &sys, [biq, you], 32, 120.0);
        if let Ok(Some(res)) = &r {
            println!("{}\n", simboth::text(Some(res), &blunder::call_name(you), &blunder::call_name(biq), seat));
        }
        r
    };

    let (n_call, _) = game::computer_call(&env, &st, &bn, NORTH);
    check(blunder::bids_match(&n_call, &bid(4, HEARTS)), &format!("North's computer call is 4H ({})", blunder::call_name(&n_call)), &mut fails);
    match run(&bn, NORTH, &n_call, &pass) {
        Ok(Some(res)) => {
            let n = res.lines.len();
            let differ = res.lines.iter().filter(|l| l[0].contract != l[1].contract).count();
            let mean = res.imps.iter().sum::<i64>() as f64 / n as f64;
            check(differ * 2 > n, &format!("North 4H vs Pass: different contracts on {differ} of {n} deals"), &mut fails);
            check(mean.abs() >= 1.0, &format!("North 4H vs Pass: a real IMP difference ({mean:+.1} per deal for N/S)"), &mut fails);
            check(res.lines.iter().all(|l| blunder::bids_match(&l[0].calls[0], &n_call) && blunder::bids_match(&l[1].calls[0], &pass)), "every branch starts with its own call", &mut fails);
            check(res.lines.iter().all(|l| l[0].contract.is_some_and(|(lv, su, d, _)| lv >= 4 && su == HEARTS && seat_is_ns(d)) || l[0].contract.is_some_and(|(_, _, d, _)| !seat_is_ns(d))), "after North's 4H: a heart game by N/S (or the opponents outbid it)", &mut fails);
            check(res.lines.iter().filter(|l| l[1].contract == Some((2, NOTRUMP, SOUTH, 0))).count() * 2 > n, "after North's Pass: mostly 2NT by South", &mut fails);
        }
        other => check(false, &format!("North 4H vs Pass ran: {other:?}"), &mut fails),
    }

    match run(&bn, NORTH, &n_call, &bid(3, DIAMONDS)) {
        Ok(Some(res)) => {
            let t = simboth::text(Some(&res), "3\u{2666}", "4\u{2665}", NORTH);
            check(t.starts_with("N to call (N/S)") && t.contains("After the computer's 4\u{2665}:") && t.contains("After your 3\u{2666}:") && t.contains("Average score for N/S") && t.contains("the auction goes on:"), "the text names the caller and shows each branch's contracts, score and auction", &mut fails);
            let same = res.lines.iter().all(|l| l[0].contract == l[1].contract);
            check(!same || (t.contains("same contract on all") && !t.contains("about the same")), &format!("identical contracts on every deal are said so ({})", if same { "they are" } else { "they are not" }), &mut fails);
            check(res.lines.iter().all(|l| l[1].calls[0].suit == Some(DIAMONDS) && l[1].calls[0].level == 3), "the 3D branch starts with 3D", &mut fails);
        }
        other => check(false, &format!("North 4H vs 3D ran: {other:?}"), &mut fails),
    }

    let (e_call, _) = game::computer_call(&env, &st, &be, EAST);
    match run(&be, EAST, &e_call, &bid(3, DIAMONDS)) {
        Ok(Some(res)) => {
            let n = res.lines.len();
            let differ = res.lines.iter().filter(|l| l[0].contract != l[1].contract).count();
            check(differ * 2 > n, &format!("East {} vs 3D: different contracts on {differ} of {n} deals", blunder::call_name(&e_call)), &mut fails);
            check(res.lines.iter().all(|l| l[1].contract.is_none_or(|(_, su, d, _)| su != DIAMONDS || !seat_is_ns(d))), "a diamond contract after East's 3D is E/W's", &mut fails);
            check(res.imps.iter().any(|&x| x != 0), "East's two calls differ in IMPs on some deals", &mut fails);
        }
        other => check(false, &format!("East vs 3D ran: {other:?}"), &mut fails),
    }

    let hand = bn.hand(EAST).cloned().unwrap();
    let wrong = parse_auction(EAST, bn.dealer, &bn.auction, bn.vul());
    let r = simboth::compare(&env.data_dir, &wrong, &hand, &get_system(&env.sys_dir, &ew), [&pass, &bid(3, DIAMONDS)], 32, 60.0);
    check(matches!(&r, Err(e) if e.contains("N's turn")), &format!("East's call at North's turn is refused ({:?})", r.as_ref().err()), &mut fails);

    if fails.is_empty() {
        println!("sim_both: all checks passed");
        game::exit_clean(0);
    }
    println!("sim_both: {} FAILED: {fails:?}", fails.len());
    game::exit_clean(1);
}
