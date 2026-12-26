// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::Phase;
use biq_core::models::*;
use biq_ui::{headless, paths, view, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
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

fn suit_of(c: char) -> Option<Suit> {
    match c {
        '\u{2660}' => Some(SPADES),
        '\u{2665}' => Some(HEARTS),
        '\u{2666}' => Some(DIAMONDS),
        '\u{2663}' => Some(CLUBS),
        _ => None,
    }
}

fn check_record(win: &MainWindow, ctl: &Ctl, what: &str, fails: &mut Vec<String>) -> usize {
    ctl.run_command(126);
    check(win.get_overlay_open() && win.get_overlay_title().as_str() == "Record (current)", &format!("{what}: the Record opens"), fails);
    let rich = win.get_overlay_rich();
    let mut symbols = 0usize;
    let mut colours_ok = true;
    let mut text = String::new();
    let mut seen: std::collections::BTreeMap<u8, slint::Color> = Default::default();
    for i in 0..rich.row_count() {
        let ln = rich.row_data(i).unwrap();
        for j in 0..ln.spans.row_count() {
            let sp = ln.spans.row_data(j).unwrap();
            text.push_str(&sp.text);
            let suits: Vec<Suit> = sp.text.chars().filter_map(suit_of).collect();
            if let Some(&s) = suits.first() {
                symbols += suits.len();
                colours_ok &= suits.len() == 1 && sp.color == view::suit_color(s);
                seen.insert(s, sp.color);
            }
        }
        text.push('\n');
    }
    check(symbols > 0, &format!("{what}: the listing has suit symbols ({symbols})"), fails);
    check(colours_ok, &format!("{what}: every suit symbol has its suit colour"), fails);
    let black = slint::Color::from_rgb_u8(0, 0, 0);
    check(seen.get(&HEARTS).map(|c| *c != black).unwrap_or(true), &format!("{what}: hearts are not black"), fails);
    let legacy = view::suit_color(CLUBS) == black;
    check(seen.get(&DIAMONDS).map(|c| *c != black).unwrap_or(true), &format!("{what}: diamonds are not black"), fails);
    if !legacy {
        check(seen.get(&CLUBS).map(|c| *c != black).unwrap_or(true), &format!("{what}: clubs are not black in the four-colour deck"), fails);
    }
    let want = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number).unwrap_or(0);
    let _ = want;
    check(text.contains("Auction") && text.contains("Played tricks") && text.contains("Cards still out") || text.contains("(no calls yet)") || text.contains("Auction"), &format!("{what}: the listing text is there"), fails);
    let els: Vec<walk::El> = walk::elements(win).into_iter().filter(|e| e.id == "TextOverlay::spn" && !e.text.is_empty()).collect();
    check(!els.is_empty(), &format!("{what}: the walk sees the listing's runs ({})", els.len()), fails);
    let mut per_char: Vec<f32> = vec![];
    let mut rows: std::collections::BTreeMap<i32, Vec<&walk::El>> = Default::default();
    for e in &els {
        rows.entry((e.y * 10.0) as i32).or_default().push(e);
    }
    let mut gap_bad = 0;
    for (_, mut r) in rows {
        r.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
        r.dedup_by(|a, b| (a.x - b.x).abs() < 0.01 && a.text == b.text);
        for k in 0..r.len() {
            per_char.push(r[k].w / r[k].text.chars().count() as f32);
            if k > 0 && (r[k].x - r[k - 1].right()).abs() > 0.6 {
                gap_bad += 1;
            }
        }
    }
    check(gap_bad == 0, &format!("{what}: the runs of every line touch each other ({gap_bad} gaps)"), fails);
    let (lo, hi) = per_char.iter().fold((f32::MAX, 0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
    check(hi - lo < 0.6, &format!("{what}: the width per character is the same in every run ({lo:.2}..{hi:.2}): monospaced and aligned"), fails);
    symbols
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let tmp = std::env::temp_dir().join(format!("biq_fria_b10_{}", std::process::id()));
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
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    let early = check_record(&win, &ctl, "bidding", &mut fails);
    println!("symbols while bidding: {early}");
    headless::press(&win, "\u{1b}");
    check(!win.get_overlay_open() && win.get_overlay_rich().row_count() == 0, "Escape closes the Record and clears its spans", &mut fails);
    win.invoke_autoplay();
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(900), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    check(ok, "the board finished", &mut fails);
    win.invoke_score_close();
    for legacy in [false, true] {
        view::set_legacy_colors(legacy);
        let what = if legacy { "finished board, legacy colours" } else { "finished board, four colours" };
        let n = check_record(&win, &ctl, what, &mut fails);
        check(n >= 8, &format!("{what}: many symbols ({n})"), &mut fails);
        if let Some(d) = &shots {
            let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("record_{}.png", if legacy { "legacy" } else { "four_colours" })));
        }
        headless::press(&win, "\u{1b}");
    }
    for sz in [(1000u32, 700u32), (1920, 1080)] {
        adapter.set_size(slint::PhysicalSize::new(sz.0, sz.1));
        win.window().set_size(slint::PhysicalSize::new(sz.0, sz.1));
        view::set_legacy_colors(false);
        check_record(&win, &ctl, &format!("{}x{}", sz.0, sz.1), &mut fails);
        headless::press(&win, "\u{1b}");
    }
    let _ = std::fs::remove_dir_all(&tmp);
    println!("{}", if fails.is_empty() { "record_colors: all ok".to_string() } else { format!("record_colors: {} FAIL", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
