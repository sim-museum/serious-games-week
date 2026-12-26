// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::prefs::{Item, ITEMS};
use biq_ui::{headless, hover, paths, Ctl, MainWindow};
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

fn tips(w: &MainWindow) -> Vec<String> {
    let m = w.get_call_tips();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|s| s.to_string()).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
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
    let ctl = Ctl::new(&win, paths::find_env(), 4);
    ctl.start();
    let c2 = ctl.clone();
    let ready = wait_until(Duration::from_secs(120), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Bidding && g.to_act == g.human && g.board.auction.len() >= 3).unwrap_or(false)
    });
    check(ready, "the computers made three calls and the person is asked", &mut fails);
    let c3 = ctl.clone();
    let w3 = win.as_weak();
    wait_until(Duration::from_secs(5), move || {
        let _ = &c3;
        w3.upgrade().map(|w| w.get_call_tips().row_count() >= 4).unwrap_or(false)
    });

    let (env, settings, auction, dealer) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (s.env.clone().unwrap(), s.settings.clone(), g.board.auction.clone(), g.board.dealer)
    };
    let t = tips(&win);
    println!("tips: {t:?}");
    check(t.len() == auction.len() + 1, &format!("one tip per cell: {} calls and the ? cell", auction.len()), &mut fails);
    check(t.last().map(|s| s.is_empty()).unwrap_or(false), "the ? cell has no tip", &mut fails);
    let want = hover::tips_of(&auction, dealer, &env, &settings, true, true, true);
    check(t[..auction.len()] == want[..] && want.iter().all(|s| !s.is_empty()), "the tips are the call meanings (hover::tips_of)", &mut fails);
    check(t[0].starts_with("W: "), "a tip starts with the seat and the call", &mut fails);
    let d = biq_core::bid_descriptions::describe_bid(&auction[0], &[], dealer, dealer, &biq_ui::view::system_of(&env, &settings, dealer));
    check(t[0].contains(&d.points) && t[0].contains(&d.help), &format!("the first tip has the HCP range and the help of describe_bid ({:?})", d.points), &mut fails);
    let panel_on: Vec<String> = {
        let m = win.get_history();
        (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| r.points.to_string()).collect()
    };

    win.set_hover_cell(0);
    let w4 = win.as_weak();
    wait_until(Duration::from_millis(300), move || {
        let _ = &w4;
        false
    });
    shot("u9_rust_hover.png");
    win.set_hover_cell(2);
    wait_until(Duration::from_millis(200), || false);
    shot("u9_rust_hover_third.png");
    win.set_hover_cell(-1);

    let row = |item: Item| ITEMS.iter().position(|i| *i == item).expect("row") as i32;
    ctl.open_prefs();
    check(ITEMS.contains(&Item::Hover) && ITEMS.contains(&Item::ShowHcp) && ITEMS.contains(&Item::ShowLen), "Preferences has the three switches", &mut fails);
    shot("u9_rust_hover_prefs.png");
    win.invoke_pf_toggled(row(Item::ShowHcp));
    let t = tips(&win);
    let want = hover::tips_of(&auction, dealer, &env, &settings, true, false, true);
    check(t[..auction.len()] == want[..] && !t[0].contains(&d.points), "HCP range off: the tip has no points", &mut fails);
    let panel: Vec<String> = {
        let m = win.get_history();
        (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| r.points.to_string()).collect()
    };
    check(panel != panel_on && panel.iter().all(|p| !p.contains(&d.points) || d.points.is_empty()), "and the panel's Points column drops them too", &mut fails);
    win.invoke_pf_toggled(row(Item::ShowLen));
    let t = tips(&win);
    let want = hover::tips_of(&auction, dealer, &env, &settings, true, false, false);
    check(t[..auction.len()] == want[..], "suit lengths off as well: only the help is left", &mut fails);
    check(t[0].lines().count() <= 2, "so a tip is the call and its help", &mut fails);
    win.invoke_pf_toggled(row(Item::Hover));
    let t = tips(&win);
    check(t.iter().all(|s| s.is_empty()), "Auto-explain off: no tips", &mut fails);
    let text = std::fs::read_to_string(home.join(".config/sgw/bridge.toml")).unwrap_or_default();
    check(text.contains("hover_explain = false") && text.contains("show_hcp = false") && text.contains("show_len = false"), "the three switches are kept in bridge.toml", &mut fails);
    win.invoke_pf_toggled(row(Item::Hover));
    win.invoke_pf_toggled(row(Item::ShowHcp));
    win.invoke_pf_toggled(row(Item::ShowLen));
    let t = tips(&win);
    let want = hover::tips_of(&auction, dealer, &env, &settings, true, true, true);
    check(t[..auction.len()] == want[..], "all three back on: the tips are back", &mut fails);

    println!("{} FAIL", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
