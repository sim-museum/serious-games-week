// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Actor, Phase};
use biq_ui::fake_llm::DEAD_URL;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::time::{Duration, Instant};

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = std::rc::Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(5), move || {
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
    let Some(n) = std::env::var("BIQ_HUMAN_BOARDS").ok().and_then(|v| v.parse::<usize>().ok()) else {
        println!("human_paced: BIQ_HUMAN_BOARDS=N not set, nothing to do");
        return;
    };
    let think = Duration::from_millis(std::env::var("BIQ_HUMAN_THINK_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(3000));
    let first: i64 = std::env::var("BIQ_SOAK_START").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    let tmp = std::env::temp_dir().join(format!("biq_human_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_CONFIG_DIR", tmp.join("config"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", DEAD_URL);
    }
    let adapter = headless::install(1280, 800);
    let _ = &adapter;
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), first - 1);
    let mut replies: Vec<f64> = vec![];
    let (mut ready_at_end, mut boards_done) = (0usize, 0usize);
    let mut late: Vec<f64> = vec![];
    let mut cards_all: Vec<usize> = vec![];
    for i in 1..=n {
        if i == 1 {
            ctl.start();
        } else {
            ctl.new_deal();
        }
        loop {
            let t0 = Instant::now();
            let c = ctl.clone();
            let w = win.as_weak();
            let ok = wait_until(Duration::from_secs(120), move || {
                if let Some(win) = w.upgrade() {
                    if win.get_can_next_card() {
                        win.invoke_next_card();
                        return false;
                    }
                }
                let s = c.shared.lock().unwrap();
                s.game.as_ref().map(|g| matches!(g.actor(), Actor::Human(_)) || g.phase == Phase::Done).unwrap_or(false) && !s.note.thinking
            });
            if !ok {
                let s = ctl.shared.lock().unwrap();
                let g = s.game.as_ref().unwrap();
                println!("FAIL board {i}: no person's turn or end within 120 s (phase {:?}, actor {:?}, auction {}, tricks {}, thinking {})", g.phase, g.actor(), g.board.auction.len(), g.board.tricks.len(), s.note.thinking);
                std::process::exit(1);
            }
            replies.push(t0.elapsed().as_secs_f64());
            let (done, bidding) = {
                let s = ctl.shared.lock().unwrap();
                let g = s.game.as_ref().unwrap();
                (g.phase == Phase::Done, g.phase == Phase::Bidding)
            };
            if done {
                break;
            }
            wait_until(think, || false);
            if bidding {
                ctl.human_call(biq_core::game::pass());
            } else {
                let card = {
                    let s = ctl.shared.lock().unwrap();
                    s.game.as_ref().unwrap().legal_plays().first().copied()
                };
                if let Some(c) = card {
                    ctl.human_card(c.code52());
                }
            }
        }
        boards_done += 1;
        let (cards, ready) = {
            let s = ctl.shared.lock().unwrap();
            (s.game.as_ref().unwrap().board.tricks.iter().map(|t| t.cards.len()).sum::<usize>(), s.rooms.closed.is_some() || s.rooms.disabled)
        };
        cards_all.push(cards);
        if ready {
            ready_at_end += 1;
        } else {
            let t0 = Instant::now();
            let c = ctl.clone();
            wait_until(Duration::from_secs(600), move || c.shared.lock().unwrap().rooms.closed.is_some());
            late.push(t0.elapsed().as_secs_f64());
        }
    }
    replies.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = replies.iter().sum::<f64>() / replies.len().max(1) as f64;
    let pct = |p: f64| replies.get(((replies.len() as f64 * p) as usize).min(replies.len().saturating_sub(1))).copied().unwrap_or(0.0);
    let (fr, bg, yl) = biq_core::dds::lock_stats();
    println!(
        "HUMAN-PACED boards {boards_done} think {} ms: computer replies {} mean {:.3}s p50 {:.3} p90 {:.3} max {:.3}; closed ready at board end {}/{} (late waits {:?}); cards {:?}",
        think.as_millis(), replies.len(), mean, pct(0.5), pct(0.9), pct(1.0), ready_at_end, boards_done, late, cards_all
    );
    println!("dds lock [calls, blocked, wait ms] open {:?} closed {:?}, closed yielded {} ms", [fr[0], fr[1], fr[2] / 1_000_000], [bg[0], bg[1], bg[2] / 1_000_000], yl / 1_000_000);
    biq_core::game::exit_clean(0);
}
