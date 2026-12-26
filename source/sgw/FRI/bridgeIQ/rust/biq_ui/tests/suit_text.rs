// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::Phase;
use biq_ui::{headless, paths, suittext, view, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

const COLOURED: &[&str] = &["spn", "aspn", "asym", "cardrank", "cardsuit", "bidsuit", "bidhead", "callt", "infobid", "cmpsuit", "ddsuit", "wisuit", "wtrick"];

fn leaf(id: &str) -> &str {
    id.rsplit("::").next().unwrap_or("")
}

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(Cell::new(false));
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

fn settle(ms: u64) {
    let t0 = Instant::now();
    wait_until(Duration::from_millis(ms + 50), move || t0.elapsed() > Duration::from_millis(ms));
}

struct Tally {
    plain: usize,
    styled: usize,
    coloured: usize,
}

fn scan(win: &MainWindow, what: &str, fails: &mut Vec<String>, t: &mut Tally) {
    let mut bad: Vec<String> = vec![];
    let (mut styled, mut coloured) = (0usize, 0usize);
    for e in walk::elements(win) {
        if !suittext::has_suit(&e.text) {
            continue;
        }
        if e.kind == "SuitText" {
            styled += 1;
            let m = suittext::markup(&e.text, false, false, view::legacy_colors());
            let runs = suittext::runs(&e.text).into_iter().filter(|r| r.suit.is_some()).count();
            if m.matches("<font color=").count() != runs {
                bad.push(format!("SuitText without colour [{}]: {:?}", e.id, e.text));
            }
        } else if e.kind == "Text" && !COLOURED.iter().any(|c| !leaf(&e.id).is_empty() && leaf(&e.id).starts_with(c)) {
            bad.push(format!("plain Text [{}] {:?}", e.id, e.text.chars().take(90).collect::<String>()));
        } else if e.kind == "Text" {
            coloured += 1;
        }
    }
    bad.sort();
    bad.dedup();
    for b in &bad {
        println!("     {what}: {b}");
    }
    t.plain += bad.len();
    t.styled += styled;
    t.coloured += coloured;
    check(bad.is_empty(), &format!("{what}: no card or suit in plain text ({} plain, {styled} styled, {coloured} coloured elements)", bad.len()), fails);
}

fn key(win: &MainWindow, t: &str, ctrl: bool) -> bool {
    win.invoke_key(t.into(), ctrl, false, false, false, false, false)
}

fn close_all(win: &MainWindow) {
    for _ in 0..3 {
        headless::press(win, "\u{1b}");
    }
    win.set_overlay_open(false);
}

fn check_analysis_spans(win: &MainWindow, fails: &mut Vec<String>) {
    let d = win.get_an();
    let legacy = view::legacy_colors();
    let suits = [biq_core::models::SPADES, biq_core::models::HEARTS, biq_core::models::DIAMONDS, biq_core::models::CLUBS];
    let dark: Vec<slint::Color> = suits.iter().map(|&s| suittext::color(suittext::rgb(s, true, legacy))).collect();
    let (mut n, mut bad) = (0usize, vec![]);
    for p in [&d.contract, &d.plan, &d.count, &d.coach] {
        for i in 0..p.rows.row_count() {
            let r = p.rows.row_data(i).unwrap();
            for j in 0..r.spans.row_count() {
                let s = r.spans.row_data(j).unwrap();
                if suittext::has_suit(&s.text) && !s.filled {
                    n += 1;
                    if !dark.contains(&s.fg) {
                        bad.push(s.text.to_string());
                    }
                }
            }
        }
    }
    check(bad.is_empty(), &format!("analysis view: every span with a suit has its suit colour ({n} spans, {} not: {:?})", bad.len(), bad.iter().take(5).collect::<Vec<_>>()), fails);
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let tmp = std::env::temp_dir().join(format!("biq_suittext_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    if let Some(d) = &shots {
        let _ = std::fs::create_dir_all(d);
    }
    let fails = Rc::new(RefCell::new(Vec::<String>::new()));
    let tally = Rc::new(RefCell::new(Tally { plain: 0, styled: 0, coloured: 0 }));
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let shot = {
        let (adapter, shots) = (adapter.clone(), shots.clone());
        move |name: &str| {
            if let Some(d) = &shots {
                let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("{name}.png")));
            }
        }
    };
    let hook: Rc<dyn Fn(Rc<Cell<bool>>)> = {
        let (w, ctl, fails, tally, shot) = (win.as_weak(), ctl.clone(), fails.clone(), tally.clone(), shot.clone());
        Rc::new(move |busy: Rc<Cell<bool>>| {
            let win = w.upgrade().unwrap();
            let mut f = fails.borrow_mut();
            let mut t = tally.borrow_mut();
            scan(&win, "mid-play table", &mut f, &mut t);
            ctl.run_command(2);
            scan(&win, "mid-play hint", &mut f, &mut t);
            shot("suit_hint_play");
            close_all(&win);
            check(key(&win, "2", true) && win.get_an_open(), "Ctrl+2 opens the analysis view", &mut f);
            scan(&win, "analysis view", &mut f, &mut t);
            check_analysis_spans(&win, &mut f);
            shot("suit_analysis");
            key(&win, "1", true);
            ctl.run_command(126);
            scan(&win, "mid-play Record", &mut f, &mut t);
            close_all(&win);
            busy.set(false);
        })
    };
    let rep = headless::play_board_hooked(&win, &ctl, adapter.clone(), size, None, Duration::from_secs(900), false, Some(hook));
    check(rep.finished, "the board finished", &mut fails.borrow_mut());
    {
        let mut f = fails.borrow_mut();
        let mut t = tally.borrow_mut();
        scan(&win, "score dialog", &mut f, &mut t);
        shot("suit_score");
    }
    let c2 = ctl.clone();
    wait_until(Duration::from_secs(600), move || {
        let s = c2.shared.lock().unwrap();
        s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    win.invoke_score_close();
    settle(200);
    let screens: &[(usize, &str, u64)] = &[
        (126, "Record", 0),
        (15, "Review", 100),
        (17, "DD review", 1500),
        (16, "Auction", 100),
        (21, "Compare", 300),
        (22, "Scoring table", 200),
        (66, "Log of this board", 200),
        (63, "Bidding information", 100),
        (114, "Inference", 300),
        (112, "Hand log", 200),
        (125, "Remarks", 100),
        (110, "Variations", 200),
    ];
    for legacy in [false, true] {
        view::set_legacy_colors(legacy);
        for &(id, what, ms) in screens {
            ctl.run_command(id);
            settle(ms);
            let what = format!("{what}{}", if legacy { " (legacy colours)" } else { "" });
            {
                let mut f = fails.borrow_mut();
                let mut t = tally.borrow_mut();
                scan(&win, &what, &mut f, &mut t);
            }
            shot(&format!("suit_{}", what.replace([' ', '(', ')'], "_")));
            close_all(&win);
            win.set_review_open(false);
            win.set_cmp_open(false);
            settle(50);
        }
    }
    view::set_legacy_colors(false);
    ctl.run_command(1);
    let w2 = win.as_weak();
    let c3 = ctl.clone();
    let ok = wait_until(Duration::from_secs(120), move || {
        let (phase, _, thinking) = c3.info();
        !thinking && phase == Some(Phase::Bidding) && w2.upgrade().map(|w| w.get_bidding_open()).unwrap_or(false)
    });
    check(ok, "the next deal reaches the bidding", &mut fails.borrow_mut());
    {
        let mut f = fails.borrow_mut();
        let mut t = tally.borrow_mut();
        scan(&win, "bidding table", &mut f, &mut t);
        ctl.run_command(2);
        let w3 = win.as_weak();
        let got = wait_until(Duration::from_secs(60), move || w3.upgrade().map(|w| { let n = w.get_note_text(); !n.is_empty() && !n.contains("thinking") }).unwrap_or(true));
        println!("     hint: {got} {:?}", win.get_note_text());
        scan(&win, "bidding hint", &mut f, &mut t);
        shot("suit_hint_bid");
        close_all(&win);
    }
    let t = tally.borrow();
    let f = fails.borrow();
    println!("suit_text: {} plain, {} styled, {} coloured elements with suits seen", t.plain, t.styled, t.coloured);
    let mut f = f.clone();
    check(t.styled + t.coloured > 0, "the walk saw elements with suit symbols (else the scan proves nothing)", &mut f);
    let _ = std::fs::remove_dir_all(&tmp);
    println!("{}", if f.is_empty() { "suit_text: all ok".to_string() } else { format!("suit_text: {} FAIL", f.len()) });
    biq_core::game::exit_clean(if f.is_empty() { 0 } else { 1 });
}
