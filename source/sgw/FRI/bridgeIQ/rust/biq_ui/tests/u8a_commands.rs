// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_core::pavlicek;
use biq_ui::commands_extra as cx;
use biq_ui::matchctl::Source;
use biq_ui::{dealfile, headless, paths, Ctl, MainWindow};
use slint::platform::Key;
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

fn ctrl(win: &MainWindow, text: &str, shift: bool) -> bool {
    win.invoke_key(text.into(), true, false, shift, false, false, false)
}

fn play_out(win: &MainWindow, ctl: &Ctl, rows: usize) -> bool {
    let (not_done, auto) = {
        let s = ctl.shared.lock().unwrap();
        (s.game.as_ref().map(|g| g.phase != Phase::Done).unwrap_or(true), s.autoplay)
    };
    if not_done && !auto {
        win.invoke_autoplay();
    }
    let c2 = ctl.clone();
    wait_until(Duration::from_secs(2400), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.rooms.closed.is_some() && s.table.rows.len() == rows
    })
}

fn board_no(ctl: &Ctl) -> i64 {
    ctl.shared.lock().unwrap().board_no
}

fn status(ctl: &Ctl) -> String {
    ctl.shared.lock().unwrap().note.status.clone()
}

fn orig_id(ctl: &Ctl) -> String {
    pavlicek::deal_id(&ctl.shared.lock().unwrap().game.as_ref().unwrap().original)
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u8a_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let scratch = std::env::temp_dir().join(format!("biq_u8a_cmds_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let old_logs = home.join(".local/share/sgw/FRI/bridgeIQ/bridgeIQ/DATA/LOG");
    std::fs::create_dir_all(&old_logs).unwrap();
    std::fs::write(old_logs.join("log-007.bdl"), "DOCTYPE: BDL 17.1\n.description.eng = \"an older log\"\n").unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        for v in ["SGW_HOME", "SGW_PLAYER_DIR", "BIQ_NO_CLOSED_ROOM"] {
            std::env::remove_var(v);
        }
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 1);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };

    ctl.start();
    {
        let (menu, pal) = ctl.command_lists();
        let keys = ctl.keys_full();
        let missing_p: Vec<&String> = menu.iter().filter(|(id, name, _)| !pal.iter().any(|(pid, pname, _)| pid == id || pname == name)).map(|(_, n, _)| n).collect();
        check(missing_p.is_empty(), &format!("every one of the {} menu commands is in the palette (missing: {missing_p:?})", menu.len()), &mut fails);
        let bad_k: Vec<&String> = menu
            .iter()
            .filter(|(_, name, key)| !keys.contains(name.as_str()) || (!key.is_empty() && !keys.contains(key.as_str())) || pal.iter().find(|(id, n, _)| n == name && menu.iter().any(|(mid, _, _)| mid == id)).map(|(_, _, k)| k != key).unwrap_or(false))
            .map(|(_, n, _)| n)
            .collect();
        check(bad_k.is_empty(), &format!("the Keys list names every menu command with its key, the palette shows the same key (bad: {bad_k:?})", ), &mut fails);
        for (name, key) in [
            ("Open All Hands", "Ctrl+Shift+H"),
            ("Previous Deal", "Ctrl+PgUp"),
            ("Repeat Deal", "Ctrl+Shift+R"),
            ("Bidding Information", "Ctrl+B"),
            ("Open Deal File", "Ctrl+O"),
            ("Save Deals", "Ctrl+S"),
            ("Show Current Log File", ""),
            ("Show Previous Log Files", ""),
            ("Chat with the table", "Ctrl+T"),
            ("Preferences", ""),
        ] {
            let found = pal.iter().any(|(_, n, k)| n.starts_with(name) && k == key);
            check(found, &format!("palette: {name} {key}"), &mut fails);
        }
    }
    ctrl(&win, "k", false);
    check(win.get_palette_open(), "Ctrl+K opens the palette", &mut fails);
    shot("rust_palette.png");
    win.invoke_palette_close();
    ctl.run_command(11);
    check(win.get_overlay_open() && win.get_overlay_text().contains("Ctrl+Shift+R") && win.get_overlay_text().contains("Show Previous Log Files"), "the Keys list shows the new keys and every menu command", &mut fails);
    shot("rust_keys.png");
    win.set_overlay_open(false);

    check(win.get_east().row_count() == 0 && win.get_west().row_count() == 0 && win.get_north().row_count() == 0 && win.get_south().row_count() == 13, "bidding: only my hand is face up", &mut fails);
    ctrl(&win, "H", true);
    check(win.get_east().row_count() == 13 && win.get_west().row_count() == 13 && win.get_north().row_count() == 13, "Open All Hands: every hand face up", &mut fails);
    shot("rust_all_hands.png");
    ctrl(&win, "H", true);
    check(win.get_east().row_count() == 0, "the same key closes them again", &mut fails);
    ctrl(&win, "H", true);
    ctl.new_deal();
    check(win.get_east().row_count() == 0, "a new deal closes them (this board only)", &mut fails);
    check(win.get_info_on(), "the bidding-information panel is on", &mut fails);
    ctrl(&win, "b", false);
    check(!win.get_info_on(), "Ctrl+B hides the bidding-information panel", &mut fails);
    ctrl(&win, "b", false);
    check(win.get_info_on(), "Ctrl+B shows it again", &mut fails);

    let n2 = board_no(&ctl);
    let id2 = orig_id(&ctl);
    ctl.new_deal();
    let (n3, id3) = (board_no(&ctl), orig_id(&ctl));
    check(n3 == n2 + 1 && id3 != id2, &format!("Next deal gives board {n3}"), &mut fails);
    win.invoke_key(String::from(char::from(Key::PageUp)).into(), true, false, false, false, false, false);
    check(board_no(&ctl) == n2 && orig_id(&ctl) == id2, "Ctrl+PgUp: Previous Deal gives board n-1 again, the same deal", &mut fails);
    ctl.new_deal();
    for _ in 0..(n3 - 1) {
        win.invoke_key(String::from(char::from(Key::PageUp)).into(), true, false, false, false, false, false);
    }
    check(board_no(&ctl) == 1, "back to board 1", &mut fails);
    win.invoke_key(String::from(char::from(Key::PageUp)).into(), true, false, false, false, false, false);
    check(board_no(&ctl) == 1 && status(&ctl).contains("first deal"), "at board 1 it says so and stays", &mut fails);

    check(play_out(&win, &ctl, 2), "board 1 played with its closed room (2 table lines)", &mut fails);
    let orig1 = ctl.shared.lock().unwrap().game.as_ref().unwrap().original.clone();
    let contract1 = ctl.shared.lock().unwrap().game.as_ref().unwrap().contract;
    ctl.run_extra(cx::C_LOG_CUR);
    check(win.get_overlay_open() && win.get_overlay_mono() && win.get_overlay_text().contains("DOCTYPE: SGW 0.5"), "Show Current Log File: this run's .sgw in the text window", &mut fails);
    shot("rust_log_current.png");
    win.set_overlay_open(false);
    {
        let s = ctl.shared.lock().unwrap();
        let (_, _, start, exts, places) = cx::browse_spec(cx::FB_LOG_PREV, &s);
        check(start == home.join("biq_log") && exts == vec!["sgw", "bdl", "pbn"], &format!("Previous Log Files starts in this run's log folder ({})", start.display()), &mut fails);
        check(places.iter().any(|p| p.path == old_logs), "the old XDG log folder is listed (read only)", &mut fails);
    }
    ctl.run_extra(cx::C_LOG_PREV);
    check(win.get_fb_open(), "Show Previous Log Files opens the file list", &mut fails);
    shot("rust_log_previous_browser.png");
    let bdl = ctl.shared.lock().unwrap().log.as_ref().unwrap().file.clone();
    {
        let mut s = ctl.shared.lock().unwrap();
        check(cx::chosen(&mut s, cx::FB_LOG_PREV, &bdl).is_ok(), "a log file is chosen", &mut fails);
    }
    ctl.extra_after();
    check(win.get_overlay_text().contains("DOCTYPE") && win.get_overlay_title().contains("log-"), "and shown in the text window", &mut fails);
    win.set_overlay_open(false);
    ctl.fb_cancel();
    let pbn = home.join("sgw/Bridge/one.pbn");
    {
        let mut s = ctl.shared.lock().unwrap();
        check(cx::chosen(&mut s, cx::FB_SAVE_DEALS, &pbn).is_ok(), "Save Deals writes ~/sgw/Bridge/one.pbn", &mut fails);
    }
    let back = dealfile::read_file(&pbn).unwrap_or_default();
    check(back.len() == 1 && (0..4).all(|s| back[0].board.hands[s].as_ref().map(|h| h.cards.len() == 13).unwrap_or(false)) && pavlicek::deal_id(&{
        let mut h: [Vec<Card>; 4] = Default::default();
        for s in 0..4 {
            h[s] = back[0].board.hands[s].as_ref().map(|x| x.cards.clone()).unwrap_or_default();
        }
        h
    }) == pavlicek::deal_id(&orig1), "the saved PBN reads back as the same deal", &mut fails);
    ctl.run_extra(cx::C_SAVE_DEALS);
    check(win.get_fb_open(), "Save Deals (Ctrl+S) opens the file box", &mut fails);
    ctl.fb_cancel();

    ctrl(&win, "R", true);
    check(win.get_rp_open() && win.get_rp_rows().row_count() == 11, "Ctrl+Shift+R opens the Repeat Deal dialog", &mut fails);
    shot("rust_repeat_deal.png");
    win.invoke_rp_toggled(2);
    win.invoke_rp_toggled(6);
    win.invoke_rp_toggled(8);
    win.invoke_rp_ok();
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(!win.get_rp_open() && g.phase == Phase::Play && g.board.auction.len() == 1 && g.contract == contract1 && g.original == orig1, "Start with play: the same deal and contract, no auction", &mut fails);
        check(s.autoplay, "by computer, automatic: Autoplay is on", &mut fails);
    }
    check(play_out(&win, &ctl, 4), "the repeat is played and entered as a new line (4 table lines)", &mut fails);
    ctrl(&win, "R", true);
    win.invoke_rp_toggled(1);
    win.invoke_rp_toggled(4);
    win.invoke_rp_toggled(10);
    win.invoke_rp_ok();
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.phase == Phase::Bidding && g.board.auction.is_empty() && g.original == orig1 && !s.autoplay, "Start with auction, by user: the same hands, the auction empty, Autoplay off", &mut fails);
    }
    check(play_out(&win, &ctl, 4), "played with Autoplay: 'not entered' adds no line (still 4)", &mut fails);
    ctrl(&win, "R", true);
    win.invoke_rp_toggled(9);
    win.invoke_rp_toggled(6);
    win.invoke_rp_ok();
    check(play_out(&win, &ctl, 2), "'replaces this board's line': the board's lines are replaced (2 table lines)", &mut fails);
    ctrl(&win, "R", true);
    win.invoke_rp_cancel();
    check(!win.get_rp_open(), "Cancel closes the dialog and changes nothing", &mut fails);

    ctl.run_extra(cx::C_OPEN_DEALS);
    check(win.get_fb_open(), "Open Deal File (Ctrl+O) opens the file box", &mut fails);
    ctl.fb_cancel();
    {
        let mut s = ctl.shared.lock().unwrap();
        let bad = std::env::temp_dir().join("biq_u8a_not_a_deal.txt");
        let _ = std::fs::write(&bad, "hello");
        check(cx::chosen(&mut s, cx::FB_OPEN_DEALS, &bad).is_err(), "a file that is no deal file is refused", &mut fails);
        check(cx::chosen(&mut s, cx::FB_OPEN_DEALS, &pbn).is_ok(), "the saved deal file is accepted", &mut fails);
    }
    ctl.extra_after();
    {
        let s = ctl.shared.lock().unwrap();
        let sess = s.mc.session.as_ref();
        check(sess.map(|x| x.choices.source == Source::DealFile && x.deals.len() == 1).unwrap_or(false), "a Deal-file match started", &mut fails);
        check(s.game.as_ref().map(|g| pavlicek::deal_id(&g.original) == pavlicek::deal_id(&orig1)).unwrap_or(false), "its first board is the file's deal", &mut fails);
    }
    shot("rust_open_deal_file.png");
    ctl.shutdown();
    println!("{} failure(s)", fails.len());
    for f in &fails {
        println!("FAIL: {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
