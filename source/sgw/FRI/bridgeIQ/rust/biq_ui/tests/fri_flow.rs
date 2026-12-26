// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_top;
use biq_core::bidding_systems::get_system;
use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_ui::flow_ui::{self, draw_position};
use biq_ui::{flowtree, headless, paths, u13, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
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

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn deal(r: &mut Lcg) -> [Hand; 4] {
    let mut deck: Vec<u8> = (0..52).collect();
    for i in (1..52).rev() {
        let j = (r.next() % (i as u64 + 1)) as usize;
        deck.swap(i, j);
    }
    std::array::from_fn(|s| Hand { cards: deck[s * 13..s * 13 + 13].iter().map(|c| Card::from_code52(*c)).collect() })
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    unsafe {
        std::env::set_var("BIQ_BID_SIM_BUDGET", "0.25");
    }
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/fri_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_fri_flow_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let env = ctl.shared.lock().unwrap().env.clone().expect("env");
    let n_auctions: usize = std::env::var("BIQ_FLOW_AUCTIONS").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let n_samples: usize = std::env::var("BIQ_FLOW_SAMPLES").ok().and_then(|v| v.parse().ok()).unwrap_or(120);

    ctl.start();
    {
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.shared.lock().unwrap().game.as_ref().map(|g| g.phase == Phase::Bidding && matches!(g.actor(), biq_core::game::Actor::Human(_))).unwrap_or(false));
    }
    ctl.run_command(u13::C_FLOW);
    check(win.get_flow_open() && !win.get_overlay_open(), "Show bidding flowchart opens the flowchart screen (not the old text overlay)", &mut fails);
    {
        let c = ctl.clone();
        let ok = wait_until(Duration::from_secs(120), move || c.flow_shown().is_some());
        check(ok, "the chart of the call being made is drawn (worker thread)", &mut fails);
    }
    let sh = ctl.flow_shown().expect("shown");
    let texts = |win: &MainWindow| -> Vec<(i32, String, bool)> { win.get_flow_boxes().iter().map(|b| (b.kind, format!("{}\n{}", b.head, b.body), b.hot)).collect() };
    let t = texts(&win);
    check(t.iter().any(|b| b.0 == 3 && b.1.contains("Auction:") && b.1.contains("Your hand:")), "the position box names the auction and the hand", &mut fails);
    check(t.iter().all(|b| !b.1.to_lowercase().contains("placeholder")), "no placeholder text anywhere on the chart", &mut fails);
    check(win.get_flow_segs().row_count() > 0 && win.get_flow_heads().row_count() > 0, "connectors and arrow heads are drawn", &mut fails);
    check(t.iter().filter(|b| b.2).count() >= 2, "the path the hand takes is marked", &mut fails);
    println!("now: {} boxes, system call {}, marked {}, fit {:?}", t.len(), sh.system_call, sh.marked, sh.fit);
    check(sh.actual.is_none() && win.get_flow_nav_text().contains("to make now"), "the call being made has no 'You bid'", &mut fails);
    shot("B8_flow_bidding_now.png");
    let before = win.get_flow_can_prev();
    if before {
        win.invoke_flow_nav(0);
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.flow_shown().is_some());
        let sh0 = ctl.flow_shown().expect("shown");
        check(sh0.actual.is_some() && win.get_flow_nav_text().starts_with("Call 1 of"), "Earlier call: the seat's first call, with what was bid", &mut fails);
        shot("B8_flow_first_call.png");
        win.invoke_flow_nav(1);
    } else {
        println!("note: the seat has no earlier call at this board");
    }
    win.invoke_flow_close();
    check(!win.get_flow_open(), "Close shuts the flowchart", &mut fails);

    win.invoke_autoplay();
    {
        let c = ctl.clone();
        let ok = wait_until(Duration::from_secs(1500), move || c.shared.lock().unwrap().game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false));
        check(ok, "the board was played out", &mut fails);
    }
    ctl.run_command(u13::C_FLOW);
    {
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.flow_shown().is_some());
    }
    let t = texts(&win);
    let sh = ctl.flow_shown().expect("shown after the play");
    check(t.iter().any(|b| b.0 == 3 && b.1.contains("Auction:")) && t.iter().all(|b| !b.1.to_lowercase().contains("placeholder")), "during/after the play the chart is real (position box, no placeholder)", &mut fails);
    check(sh.actual.is_some(), "after the play every call is one that was made", &mut fails);
    println!("after the play: {} boxes: call {} marked {}", t.len(), sh.system_call, sh.marked);
    shot("B8_flow_after_play.png");
    win.invoke_flow_close();

    let n_sim: usize = std::env::var("BIQ_FLOW_SIM_AUCTIONS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    for (sim_on, n_auctions) in [(false, n_auctions), (true, n_sim)] {
    biq_core::bidder::bid_sim::set_enabled(sim_on);
    println!("--- differential, simulation check {}: {n_auctions} auctions", if sim_on { "ON" } else { "off" });
    let names = ["SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench", "Rival"];
    let mut rng = Lcg(0xF1_0C_4A27);
    let (mut positions, mut same_hand_call, mut chart_pos, mut chart_agree, mut tree_pos, mut tree_agree, mut real_dev, mut tree_final, mut sim_changed, mut unstable) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut fit_sum = 0.0;
    let mut by_kind = [0usize; 3];
    let t0 = Instant::now();
    for a in 0..n_auctions {
        let hands = deal(&mut rng);
        let sys = get_system(&env.sys_dir, names[a % names.len()]);
        let dealer = (a % 4) as Seat;
        let mut board = BoardState { board_number: a as i64 + 1, dealer, vulnerability: Some([Vulnerability::None, Vulnerability::NS, Vulnerability::EW, Vulnerability::Both][a / 4 % 4]), hands: std::array::from_fn(|s| Some(hands[s].clone())), ..Default::default() };
        let mut calls: Vec<(usize, String)> = vec![];
        while board.auction.len() < 44 {
            let seat = ((dealer as usize + board.auction.len()) % 4) as Seat;
            let b = flowtree::rule_call(&env.data_dir, &hands[seat as usize], seat, dealer, board.vul(), &board.auction, &sys).expect("rule call");
            calls.push((board.auction.len(), flowtree::call_name(&b)));
            board.auction.push(b);
            let n = board.auction.len();
            let passes = board.auction.iter().rev().take_while(|b| b.is_pass).count();
            if (n >= 4 && passes == 3 && board.auction.iter().any(|b| !b.is_pass)) || passes == 4 {
                break;
            }
        }
        let pick: Vec<usize> = { let k = board.auction.len(); let i = (rng.next() as usize) % k; let j = (i + 1 + (rng.next() as usize) % k.max(2).saturating_sub(1).max(1)) % k; if i == j { vec![i] } else { vec![i, j] } };
        for idx in pick {
            let seat = ((dealer as usize + idx) % 4) as Seat;
            positions += 1;
            match draw_position(&env.data_dir, &sys, &board, seat, idx, n_samples) {
                Err(e) => println!("FAIL draw_position {e}"),
                Ok(sh) => {
                    let want = &calls[idx].1;
                    if sh.rule_call == *want && sh.actual.as_ref() == Some(want) {
                        same_hand_call += 1;
                    } else {
                        println!("  mismatch: auction {a} idx {idx}: chart says {} bid {want}", sh.rule_call);
                        let again: Vec<String> = (0..6).map(|_| flowtree::rule_call(&env.data_dir, &hands[seat as usize], seat, dealer, board.vul(), &board.auction[..idx], &sys).map(|b| flowtree::call_name(&b)).unwrap_or_default()).collect();
                        println!("    the same rule call asked 6 more times: {again:?}; system {}; auction {}", sys.name, flow_ui::auction_line(&board.auction[..idx]));
                        if again.iter().any(|x| x != &again[0]) || again[0] != *want {
                            unstable += 1;
                        }
                    }
                    if sh.rule_call != sh.system_call {
                        sim_changed += 1;
                    }
                    let generic = sh.fit.is_some();
                    if generic {
                        tree_pos += 1;
                        fit_sum += sh.fit.unwrap();
                        if sh.marked == sh.rule_call {
                            tree_agree += 1;
                        }
                        if sh.marked == sh.system_call {
                            tree_final += 1;
                        }
                        by_kind[0] += 1;
                    } else {
                        chart_pos += 1;
                        if sh.marked == sh.rule_call {
                            chart_agree += 1;
                        } else {
                            real_dev += 1;
                        }
                        by_kind[1] += 1;
                    }
                    let _ = flow_ui::auction_line(&board.auction);
                }
            }
        }
    }
    println!("differential: {positions} positions in {n_auctions} auctions ({:.0}s): {chart_pos} on PyQt's own charts, {tree_pos} on the tree read from the bidder", t0.elapsed().as_secs_f32());
    check(same_hand_call + unstable >= positions, &format!("the rule call the chart reports for the hand = the call the bidder's rules made there: {same_hand_call} of {positions} ({unstable} positions where the bidder itself gives different calls when asked again)"), &mut fails);
    println!("the bidder's simulation check changed the rule call at {sim_changed} of {positions} positions; tree leaves that give the FINAL call: {tree_final} of {tree_pos}");
    println!("chart entries that end at the bidder's call: {chart_agree} of {chart_pos} (the others: {real_dev}); tree leaves that give the bidder's call: {tree_agree} of {tree_pos}; mean tree fit {:.1}%", if tree_pos > 0 { 100.0 * fit_sum / tree_pos as f64 } else { 0.0 });
    check(n_auctions == 0 || (chart_pos > 0 && tree_pos > 0), "the sample has positions of both kinds", &mut fails);
    check(n_auctions == 0 || by_kind[0] > 0, "the generic tree is exercised", &mut fails);
    check(tree_pos == 0 || tree_agree as f64 >= 0.80 * tree_pos as f64, "the leaf the hand reaches gives the bidder's call for at least 80% of the tree positions", &mut fails);
    }
    biq_core::bidder::bid_sim::set_enabled(true);

    {
        let sys = get_system(&env.sys_dir, "SAYC");
        let mut board = BoardState { dealer: 0, hands: std::array::from_fn(|_| Some(Hand::default())), ..Default::default() };
        let mut r = Lcg(77);
        let hs = deal(&mut r);
        for s in 0..4 {
            board.hands[s] = Some(hs[s].clone());
        }
        let mut a = vec![];
        for (l, su) in [(4, Some(SPADES)), (0, None), (0, None), (0, None)] {
            let _ = l;
            a.push(Bid { level: if su.is_some() { 4 } else { 0 }, suit: su, is_pass: su.is_none(), ..Default::default() });
        }
        board.auction = a[..3].to_vec();
        let sh = draw_position(&env.data_dir, &sys, &board, 3, 3, 60).expect("chart");
        println!("after 4S - Pass - Pass: {} boxes, call {}", sh.drawing.boxes.len(), sh.system_call);
        check(!sh.drawing.boxes.is_empty() && sh.drawing.boxes.iter().all(|b| !b.text.to_lowercase().contains("placeholder")), "a position where the choice is narrow still gets a chart (never a placeholder)", &mut fails);
        let _ = Game::new_board;
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
