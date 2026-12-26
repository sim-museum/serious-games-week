// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::Phase;
use biq_ui::commands_extra as cx;
use biq_ui::prefs::{Item, ITEMS};
use biq_ui::{fontscale, headless, paths, Ctl, MainWindow};
use iq_common::files::Event;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::Key;
use slint::{ComponentHandle, Model, PhysicalSize, Timer, TimerMode};
use std::path::{Path, PathBuf};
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

fn key(win: &MainWindow, t: &str, ctrl: bool) -> bool {
    win.invoke_key(t.into(), ctrl, false, false, false, false, false)
}

fn settle(win: &MainWindow, adapter: &Rc<MinimalSoftwareWindow>, ctl: &Ctl, size: (u32, u32)) {
    adapter.set_size(PhysicalSize::new(size.0, size.1));
    win.window().set_size(PhysicalSize::new(size.0, size.1));
    ctl.apply_font_scale(win);
}

fn zoom_to(win: &MainWindow, z: f32) {
    key(win, "0", true);
    for _ in 0..((z - 1.0) * 10.0).round() as i32 {
        key(win, "=", true);
    }
}

fn wm_file(home: &Path) -> String {
    std::fs::read_to_string(home.join(".config/sgw/window_bridge")).unwrap_or_default()
}

fn row(item: Item) -> i32 {
    ITEMS.iter().position(|i| *i == item).expect("row") as i32
}

fn fb_name(ctl: &Ctl) -> Option<(String, String, String)> {
    let s = ctl.shared.lock().unwrap();
    s.scores.fb.as_ref().map(|(b, _)| (b.title.clone(), b.name().to_string(), b.error().to_string()))
}

fn fb_select(ctl: &Ctl, name: &str) -> bool {
    let i = {
        let s = ctl.shared.lock().unwrap();
        s.scores.fb.as_ref().and_then(|(b, _)| b.entries().iter().position(|e| e.name == name))
    };
    match i {
        Some(i) => {
            ctl.fb_event(Event::Select(i));
            true
        }
        None => false,
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let big = (1920u32, 1200u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/biq1314-shots"));
    std::fs::create_dir_all(&out).unwrap();
    let scratch = std::env::temp_dir().join(format!("biq_win_text_io_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_WHATIF_PAUSE_MS", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        for v in ["SGW_HOME", "SGW_PLAYER_DIR", "BIQ_NO_CLOSED_ROOM"] {
            std::env::remove_var(v);
        }
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(big.0, big.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let shot = |name: &str, size: (u32, u32)| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    ctl.start();
    settle(&win, &adapter, &ctl, big);

    {
        let bar = ctl.menu_bar();
        let view = bar.iter().find(|m| m.text.replace('&', "") == "View").and_then(|m| m.submenu.clone()).unwrap_or_default();
        check(view.iter().any(|n| n.id == fontscale::C_FULL && n.key == "F11") && view.iter().any(|n| n.id == fontscale::C_WSIZE && n.text.contains("Window size")), "View holds Full screen (F11) and Window size", &mut fails);
        check(view.iter().any(|n| n.id == fontscale::C_BIGGER) && view.iter().any(|n| n.id == fontscale::C_NORMAL), "View holds the text size", &mut fails);
        check(ctl.seat_palette_entries().iter().any(|c| c.id == fontscale::C_FULL), "a guest's pad menu has Full screen", &mut fails);
    }
    check(wm_file(&home).is_empty(), "no window file before a choice", &mut fails);
    ctl.run_command(fontscale::C_FULL);
    check(ctl.shared.lock().unwrap().wm.is_full && win.window().is_fullscreen(), "View > Full screen puts the window full screen", &mut fails);
    check(wm_file(&home).contains("full=1"), &format!("and keeps it in sgw/window_bridge ({:?})", wm_file(&home)), &mut fails);
    check(key(&win, &iq_ui::winmode::f11(), false), "F11 is taken", &mut fails);
    check(!ctl.shared.lock().unwrap().wm.is_full && !win.window().is_fullscreen() && wm_file(&home).contains("full=0"), "F11 goes back to a window, kept", &mut fails);
    ctl.run_command(fontscale::C_WSIZE);
    check(wm_file(&home).contains("size=1280x720") && win.window().size() == PhysicalSize::new(1280, 720), "View > Window size steps to 1280 x 720 and puts the window at it", &mut fails);
    let before = wm_file(&home);
    ctl.seat_placed(1);
    ctl.run_command(fontscale::C_FULL);
    ctl.run_command(fontscale::C_FULL);
    check(wm_file(&home) == before, "a seat's window saves nothing (F11 there and back)", &mut fails);
    {
        let mut wm = ctl.shared.lock().unwrap().wm.clone();
        wm.full = true;
        wm.tile = Some(iq_sgwplay::windows_here::Tile::pair(0));
        win.window().set_fullscreen(true);
        wm.lobby_on(1, Some((0, 0, 1920, 1080)), win.window());
        check(!wm.is_full && !win.window().is_fullscreen() && win.window().size() == PhysicalSize::new(1056, 864), "a seat's window: a window at 55% x 80%, not full screen", &mut fails);
        wm.start(win.window());
        check(!win.window().is_fullscreen(), "the saved full screen is not applied to it", &mut fails);
    }
    check(wm_file(&home) == before, "nothing saved from it", &mut fails);
    {
        let mut s = ctl.shared.lock().unwrap();
        s.wm.seat = None;
        s.wm.is_full = false;
    }
    ctl.open_prefs();
    win.invoke_pf_picked(row(Item::WinSize), 2);
    check(ctl.shared.lock().unwrap().wm.size == Some((1600, 900)) && wm_file(&home).contains("size=1600x900"), "Preferences: Window size 1600 x 900, kept", &mut fails);
    win.invoke_pf_picked(row(Item::WinSize), 0);
    check(ctl.shared.lock().unwrap().wm.size.is_none() && wm_file(&home).contains("size=last"), "Preferences: Remember last size", &mut fails);
    win.invoke_pf_toggled(row(Item::FullScreen));
    let on = ctl.shared.lock().unwrap().wm.is_full;
    let rows = biq_ui::prefs::rows(&ctl.shared.lock().unwrap());
    check(on && rows[row(Item::FullScreen) as usize].on && !rows[row(Item::WinSize) as usize].enabled, "Preferences: the Full screen box, the size greyed while full screen", &mut fails);
    win.invoke_pf_toggled(row(Item::FullScreen));
    check(!ctl.shared.lock().unwrap().wm.is_full, "and back", &mut fails);
    ctl.pf_close();
    settle(&win, &adapter, &ctl, big);

    zoom_to(&win, 1.0);
    win.invoke_autoplay();
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(1500), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) && s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    check(ok, "a board was played by Autoplay and the closed room came in", &mut fails);
    if ctl.shared.lock().unwrap().autoplay {
        win.invoke_autoplay();
    }
    shot("table_1.0.png", big);
    zoom_to(&win, 1.6);
    check((ctl.font_scale() - 1.6).abs() < 0.01 && (ctl.font_scale_used() - 1.6).abs() < 0.01, &format!("Ctrl + to 160 percent: the table at 1.6 in 1920 x 1200 (in use {:.2})", ctl.font_scale_used()), &mut fails);
    shot("table_1.6.png", big);
    ctl.open_compare();
    check(win.get_cmp_open(), "Compare is open", &mut fails);
    shot("compare_1.6.png", big);
    zoom_to(&win, 1.0);
    shot("compare_1.0.png", big);
    for _ in 0..9 {
        key(&win, &String::from(char::from(Key::RightArrow)), false);
    }
    key(&win, "o", false);
    let c3 = ctl.clone();
    let ok = wait_until(Duration::from_secs(300), move || {
        let s = c3.shared.lock().unwrap();
        s.wi.as_ref().is_some_and(|w| !w.busy && w.line.as_ref().is_some_and(|l| l.user_to_play() || l.finished()))
    });
    check(ok && win.get_wi_open(), "Try another card is open at the person's turn", &mut fails);
    {
        let d = win.get_wi();
        let seats: Vec<_> = (0..d.seats.row_count()).filter_map(|i| d.seats.row_data(i)).collect();
        let red = slint::Color::from_rgb_u8(0xff, 0x6b, 0x6b);
        let mut coloured = 0;
        for st in &seats {
            for i in 0..st.suits.row_count() {
                if st.suits.row_data(i).as_deref() == Some("\u{2665}") && st.cols.row_data(i) == Some(red) {
                    coloured += 1;
                }
            }
        }
        check(coloured >= 1 && seats.iter().all(|s| s.ranks.row_count() == s.lines.row_count() && s.cols.row_count() == s.lines.row_count()), &format!("the hands' heart symbols are drawn red ({coloured} hands)"), &mut fails);
    }
    shot("try_another_card_1.0.png", big);
    zoom_to(&win, 1.6);
    check((ctl.font_scale_used() - 1.6).abs() < 0.01, "Try another card at 1.6 in 1920 x 1200", &mut fails);
    shot("try_another_card_1.6.png", big);
    let small = (1400u32, 860u32);
    settle(&win, &adapter, &ctl, small);
    check((ctl.font_scale_used() - 1.6).abs() < 0.01, &format!("Try another card reaches 1.6 in 1400 x 860 (in use {:.2})", ctl.font_scale_used()), &mut fails);
    {
        let sf = win.window().scale_factor();
        let w = small.0 as f32 / sf;
        let d = win.get_wi();
        let mut own: Vec<String> = vec![d.title.to_string(), d.head.to_string(), d.status.to_string(), d.buttons_title.to_string(), "Restart".into(), "Close".into()];
        for i in 0..d.seats.row_count() {
            let st = d.seats.row_data(i).unwrap();
            own.push(st.name.to_string());
            own.extend(st.ranks.iter().map(|x| x.to_string()));
        }
        own.extend(d.buttons.iter().map(|b| b.text.to_string()));
        let els: Vec<walk::El> = walk::elements(&win).into_iter().filter(|e| !e.text.is_empty() && e.w > 0.0 && own.contains(&e.text)).collect();
        let outside: Vec<String> = els.iter().filter(|e| e.x < -1.0 || e.right() > w + 1.0).map(|e| format!("{:?}", e.text.chars().take(24).collect::<String>())).collect();
        check(els.len() >= 20 && outside.is_empty(), &format!("at 1.6 in 1400 x 860 the screen's {} texts are inside the window's width ({w:.0} logical; outside: {outside:?})", els.len()), &mut fails);
        let close = els.iter().find(|e| e.text == "Close");
        let h = small.1 as f32 / sf;
        check(close.is_some_and(|e| e.y + e.h <= h + 1.0), &format!("and its Close button is on show at the bottom ({:?} of {h:.0})", close.map(|e| e.y)), &mut fails);
    }
    shot("try_another_card_1.6_window_1400x860.png", small);
    key(&win, &String::from(char::from(Key::Escape)), false);
    check(!win.get_wi_open(), "Escape closes Try another card", &mut fails);
    ctl.apply_font_scale(&win);
    let table_used = fontscale::used_for(1.6, small.0 as f32, small.1 as f32, 1.0);
    check((ctl.font_scale_used() - table_used).abs() < 0.01, &format!("the table gets its own size back ({:.2})", ctl.font_scale_used()), &mut fails);
    if win.get_cmp_open() {
        win.invoke_cmp_close();
    }
    settle(&win, &adapter, &ctl, big);
    ctl.open_prefs();
    shot("preferences_1.6.png", big);
    win.invoke_pf_picked(row(Item::TextSize), 0);
    check((ctl.font_scale() - 1.5).abs() < 0.01, "Preferences: Smaller text steps to 150 percent", &mut fails);
    win.invoke_pf_picked(row(Item::TextSize), 1);
    check((ctl.font_scale() - 1.6).abs() < 0.01, "Preferences: Larger text steps to 160 percent", &mut fails);
    let label = biq_ui::prefs::rows(&ctl.shared.lock().unwrap())[row(Item::TextSize) as usize].text.to_string();
    check(label.starts_with("160 percent"), &format!("the stepper shows the size ({label})"), &mut fails);
    zoom_to(&win, 1.0);
    shot("preferences_1.0.png", big);
    ctl.pf_close();

    {
        let bar = ctl.menu_bar();
        let file = bar.iter().find(|m| m.text.replace('&', "") == "File").and_then(|m| m.submenu.clone()).unwrap_or_default();
        check(file.iter().any(|n| n.id == cx::C_IMPORT && n.enabled) && file.iter().any(|n| n.id == cx::C_EXPORT_LOG && n.enabled), "File holds Import and Export", &mut fails);
    }
    let log = ctl.shared.lock().unwrap().log.as_ref().map(|l| l.file.clone());
    check(log.as_ref().is_some_and(|p| p.exists()), &format!("the board was logged ({log:?})"), &mut fails);
    let log = log.unwrap_or_default();
    ctl.run_command(cx::C_EXPORT_LOG);
    let picked = {
        let s = ctl.shared.lock().unwrap();
        s.scores.fb.as_ref().and_then(|(b, _)| b.selected().map(|i| b.entries()[i].name.clone()))
    };
    check(win.get_fb_open() && picked.as_deref() == log.file_name().and_then(|n| n.to_str()), &format!("Export opens the browser with the current log picked ({picked:?})"), &mut fails);
    ctl.fb_event(Event::Accept);
    let to = fb_name(&ctl);
    check(to.as_ref().is_some_and(|(t, n, _)| t.starts_with("Export:") && (n.ends_with(".pbn") || n.ends_with(".bdl"))), &format!("then asks for the .pbn or .bdl name ({to:?})"), &mut fails);
    ctl.fb_event(Event::NameEdited("exported.bdl".into()));
    ctl.fb_event(Event::Accept);
    let bdl = log.with_file_name("exported.bdl");
    let back = biq_core::sgw::read_file(&bdl);
    check(back.as_ref().is_ok_and(|f| !f.boards.is_empty()) && !win.get_fb_open(), &format!("the log is written as exported.bdl and reads back ({:?})", back.as_ref().map(|f| f.boards.len())), &mut fails);
    check(win.get_overlay_open() && win.get_overlay_text().contains("Exported") && win.get_overlay_extra_label().is_empty(), "a report says so", &mut fails);
    win.set_overlay_open(false);
    let target = bdl.with_extension("sgw");
    std::fs::write(&target, "keep me").unwrap();
    ctl.run_command(cx::C_IMPORT);
    if fb_name(&ctl).is_some() {
        ctl.shared.lock().unwrap().scores.fb.as_mut().unwrap().0.go_to(bdl.parent().unwrap());
    }
    check(fb_select(&ctl, "exported.bdl"), "Import lists the .bdl", &mut fails);
    shot("import_browser.png", big);
    ctl.fb_event(Event::Accept);
    let to = fb_name(&ctl);
    check(to.as_ref().is_some_and(|(t, n, _)| t.contains("(.sgw)") && n == "exported-2.sgw"), &format!("then proposes a free .sgw name next to it ({to:?})"), &mut fails);
    ctl.fb_event(Event::NameEdited("exported".into()));
    ctl.fb_event(Event::Accept);
    let ask = ctl.shared.lock().unwrap().scores.fb.as_ref().and_then(|(b, _)| b.confirm_text());
    check(ask.as_deref() == Some("exported.sgw already exists. Replace it?"), &format!("typing a name that is there asks first ({ask:?})"), &mut fails);
    ctl.fb_event(Event::ConfirmNo);
    check(std::fs::read_to_string(&target).ok().as_deref() == Some("keep me") && win.get_fb_open(), "No leaves the file as it was, the browser stays", &mut fails);
    ctl.fb_event(Event::NameEdited("imported".into()));
    ctl.fb_event(Event::Accept);
    let imported = bdl.with_file_name("imported.sgw");
    let back = biq_core::sgw::read_file(&imported);
    check(back.as_ref().is_ok_and(|f| !f.boards.is_empty()), &format!("imported.sgw is written in the game's own format ({:?})", back.as_ref().map(|f| f.boards.len())), &mut fails);
    check(win.get_overlay_open() && win.get_overlay_text().contains("Imported") && win.get_overlay_extra_label().as_str() == "Open it", "the report offers to open it", &mut fails);
    shot("import_report.png", big);
    win.invoke_overlay_extra();
    let file_now = ctl.shared.lock().unwrap().mc.session.as_ref().map(|x| x.choices.file.clone()).unwrap_or_default();
    check(!win.get_overlay_open() && file_now == imported.to_string_lossy(), &format!("Open it opens it as the deal file ({file_now})"), &mut fails);
    let junk = bdl.with_file_name("junk.pbn");
    std::fs::write(&junk, "this is not a board log\n").unwrap();
    ctl.run_command(cx::C_IMPORT);
    if fb_name(&ctl).is_some() {
        ctl.shared.lock().unwrap().scores.fb.as_mut().unwrap().0.go_to(junk.parent().unwrap());
    }
    fb_select(&ctl, "junk.pbn");
    ctl.fb_event(Event::Accept);
    let err = fb_name(&ctl).map(|(_, _, e)| e).unwrap_or_default();
    check(win.get_fb_open() && (err.contains("could not be read") || err.contains("holds no boards")) && !err.contains("--"), &format!("a file that is not a board log says so in plain words ({err})"), &mut fails);
    ctl.fb_cancel();
    {
        let bar = ctl.menu_bar();
        let fi = bar.iter().position(|m| m.text.replace('&', "") == "File").unwrap_or(0) as i32;
        win.set_menu_open_which(fi);
        win.set_menu_open_seq(win.get_menu_open_seq() + 1);
        shot("menu_file_import_export.png", big);
    }

    ctl.shutdown();
    println!("{}", if fails.is_empty() { "window_text_io: all ok".to_string() } else { format!("window_text_io: {} FAIL", fails.len()) });
    let _ = std::fs::remove_dir_all(&scratch);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
