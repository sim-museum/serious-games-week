// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::{Game, Phase};
use biq_ui::rooms;
use biq_ui::{headless, pad, paths, Ctl, MainWindow};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, PhysicalSize, Timer, TimerMode};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_ms(ms: u64) {
    let t = Timer::default();
    t.start(TimerMode::SingleShot, Duration::from_millis(ms), || {
        let _ = slint::quit_event_loop();
    });
    slint::run_event_loop().expect("event loop");
}

fn keys(win: &MainWindow) -> Vec<String> {
    win.get_pad_keys().iter().chain(win.get_pad_keys2().iter()).map(|k| format!("{}  {}", k.key, k.text)).collect()
}

fn above_bar(win: &MainWindow, labels: &[&str], what: &str, fails: &mut Vec<String>) {
    let sf = win.window().scale_factor();
    let sz = win.window().size();
    let (w, h) = (sz.width as f32 / sf, sz.height as f32 / sf);
    let bar_top = h - win.get_pad_bar_h();
    let els = walk::elements(win);
    let mut seen = 0;
    let mut bad: Vec<String> = vec![];
    for l in labels {
        for e in els.iter().filter(|e| e.text == *l && e.h > 0.0) {
            seen += 1;
            if e.bottom() > bar_top + 0.5 || e.right() > w + 1.0 || e.x < -0.5 {
                bad.push(format!("{l:?} at x {:.0}..{:.0}, y {:.0}..{:.0}", e.x, e.right(), e.y, e.bottom()));
            }
        }
    }
    check(seen >= labels.len() && bad.is_empty(), &format!("{what} ({w:.0} x {h:.0} logical, text {:.0} %): {seen} buttons above the key bar (top {bar_top:.0}) and inside the window {bad:?}", sf * 100.0), fails);
}

fn finish(fails: Vec<String>) -> ! {
    if fails.is_empty() {
        println!("cmp_pad: all checks passed");
        biq_core::game::exit_clean(0);
    }
    println!("cmp_pad: {} FAILED: {fails:?}", fails.len());
    biq_core::game::exit_clean(1);
}

fn main() {
    biq_ui::testenv::isolate();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/b44_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_b44_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let mut size = (1920u32, 1080u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.set_seating(biq_core::models::SOUTH, true);
    ctl.pad_attach("p1");
    ctl.start();
    let env = ctl.shared.lock().unwrap().env.clone().expect("env");
    let st = ctl.shared.lock().unwrap().settings.clone();
    st.apply_process();
    let shot = |name: &str, size: (u32, u32)| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let settle = |size: (u32, u32)| {
        adapter.set_size(PhysicalSize::new(size.0, size.1));
        win.window().set_size(PhysicalSize::new(size.0, size.1));
        ctl.apply_font_scale(&win);
        ctl.show();
    };

    let mut pair = None;
    for n in 1..=6i64 {
        let mut a = Game::new_board(&env, n).expect("board");
        a.play_all_computer(&env, &st).expect("open room");
        if a.phase != Phase::Done || a.board.tricks.len() != 13 {
            continue;
        }
        let open = rooms::run_of_game(&a, "open", &st);
        let mut b = Game::new_board(&env, n).expect("board");
        let _own = rooms::own_stream(&b.board);
        b.play_all_computer(&env, &st).expect("closed room");
        let closed = rooms::run_of_game(&b, "closed", &st);
        if closed.tricks.len() == 13 {
            pair = Some((open, closed, a.board.dealer));
            break;
        }
    }
    let Some((open, closed, dealer)) = pair else {
        check(false, "found a deal played out in both rooms", &mut fails);
        finish(fails);
    };

    let table_btns = ["Hint", "Undo", "Claim", "Evaluate", "Autoplay", "Review", "Scores"];
    settle(size);
    check(win.get_pad_keys().row_count() > 0, "the pad key bar shows (a pad plays in this window)", &mut fails);
    above_bar(&win, &table_btns, "table", &mut fails);
    shot("b44_table_1920x1080.png", size);

    {
        let mut s = ctl.shared.lock().unwrap();
        s.rooms.cmp = Some((open.clone(), Some(closed.clone()), dealer));
        s.rooms.compare = Some(0);
        s.rooms.compare_closed = None;
    }
    ctl.show();
    check(win.get_cmp_open(), "Compare is open", &mut fails);
    let k = keys(&win);
    println!("  key bar: {k:?}");
    check(k.iter().any(|t| t.contains("left stick") && t.contains("a card") && t.contains("a trick")), "the key bar names the left stick's steps", &mut fails);
    check(k.iter().any(|t| t.contains("R3") && t.contains("pick with the pad")), "the key bar names what R3 does (item 46: pick mode)", &mut fails);
    let cmp_btns = ["|< First", "<< Trick", "< Card", "Card >", "Trick >>", "Last >|", "Play on: open (O)", "closed (C)", "Other call: open (B)", "closed (K)", "Save board (.bdl .pbn .pdf)", "Load .bdl", "Engine compare", "Close"];

    let press = |name: &str| {
        pads.press("p1", name);
        ctl.pad_tick(Instant::now());
    };
    check(win.get_cmp_lit() == -1 && win.get_cmp_pos().starts_with("Card 0/52"), &format!("at the start nothing is lit, the place is card 0 ({})", win.get_cmp_pos()), &mut fails);
    press("right");
    check(win.get_cmp_lit() == 3 && win.get_cmp_pos().starts_with("Card 1/52") && win.get_cmp_pos().contains("Trick 1/13"), &format!("right: Card > lit, the place is card 1, trick 1 ({})", win.get_cmp_pos()), &mut fails);
    shot("b44_compare_lit_card_1920x1080.png", size);
    press("down");
    check(win.get_cmp_lit() == 4 && win.get_cmp_pos().starts_with("Card 4/52"), &format!("down: Trick >> lit, the place is card 4 ({})", win.get_cmp_pos()), &mut fails);
    press("down");
    press("right");
    check(win.get_cmp_lit() == 3 && win.get_cmp_pos().starts_with("Card 9/52") && win.get_cmp_pos().contains("Trick 3/13"), &format!("down, right: Card > lit, card 9, trick 3 ({})", win.get_cmp_pos()), &mut fails);
    let l = win.get_cmp_left();
    check(l.trick.iter().filter(|c| !c.text.is_empty()).count() == 1, "the open room's table shows the trick's first card", &mut fails);
    shot("b44_compare_mid_1920x1080.png", size);
    press("up");
    check(win.get_cmp_lit() == 1 && win.get_cmp_pos().starts_with("Card 5/52"), &format!("up: << Trick lit, a trick back ({})", win.get_cmp_pos()), &mut fails);
    press("left");
    check(win.get_cmp_lit() == 2 && win.get_cmp_pos().starts_with("Card 4/52"), &format!("left: < Card lit ({})", win.get_cmp_pos()), &mut fails);
    wait_ms(pad::CMP_FLASH_MS + 300);
    check(win.get_cmp_lit() == -1, "the light goes out after a moment", &mut fails);

    for (w, h, big) in [(1920u32, 1080u32, false), (1000, 700, false), (1920, 1200, true)] {
        size = (w, h);
        while big && ctl.font_scale() < 1.59 {
            ctl.font_scale_step(1);
        }
        if !big && ctl.font_scale() > 1.01 {
            ctl.font_scale_step(0);
        }
        settle(size);
        {
            let mut s = ctl.shared.lock().unwrap();
            s.rooms.cmp = Some((open.clone(), Some(closed.clone()), dealer));
            s.rooms.compare = Some(4);
            s.rooms.compare_closed = None;
        }
        ctl.show();
        check(win.get_cmp_open(), "Compare is open again", &mut fails);
        press("right");
        let bar: Vec<String> = keys(&win);
        let row2 = win.get_pad_keys2().row_count();
        println!("  key bar ({} rows): {bar:?}", if row2 > 0 { 2 } else { 1 });
        let tag = format!("{}x{}_{}", w, h, if big { "160" } else { "100" });
        above_bar(&win, &cmp_btns, &format!("Compare {tag}"), &mut fails);
        shot(&format!("b44_compare_{tag}.png"), size);
        ctl.shared.lock().unwrap().rooms.compare = None;
        ctl.open_scores();
        check(win.get_scores_open(), "the scores screen is open", &mut fails);
        above_bar(&win, &["Compare", "Close"], &format!("scores {tag}"), &mut fails);
        shot(&format!("b44_scores_{tag}.png"), size);
        win.invoke_sc_close();
        ctl.show();
        above_bar(&win, &table_btns, &format!("table {tag}"), &mut fails);
        shot(&format!("b44_table_{tag}.png"), size);
    }
    finish(fails);
}
