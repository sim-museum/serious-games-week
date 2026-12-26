// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_ui::fontscale;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, PhysicalSize};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn key(win: &MainWindow, t: &str, ctrl: bool) -> bool {
    win.invoke_key(t.into(), ctrl, false, false, false, false, false)
}

fn settle(win: &MainWindow, adapter: &Rc<slint::platform::software_renderer::MinimalSoftwareWindow>, ctl: &Ctl, size: (u32, u32)) {
    adapter.set_size(PhysicalSize::new(size.0, size.1));
    win.window().set_size(PhysicalSize::new(size.0, size.1));
    ctl.apply_font_scale(win);
}

fn fit(win: &MainWindow, what: &str, size: (u32, u32), fails: &mut Vec<String>) -> usize {
    let sf = win.window().scale_factor();
    let (w, h) = (size.0 as f32 / sf, size.1 as f32 / sf);
    check(w >= 999.0 && h >= 699.0, &format!("{what}: the window is {w:.0} x {h:.0} logical, not below the layout's 1000 x 700"), fails);
    let els = walk::elements(win);
    let mut n = 0;
    let mut bad: Vec<String> = vec![];
    for e in els.iter().filter(|e| !e.text.is_empty() && e.w > 0.0 && e.h > 0.0) {
        n += 1;
        if e.x < -1.0 || e.right() > w + 1.0 || e.y < -1.0 {
            bad.push(format!("{} {:?} ({:.0},{:.0} {:.0}x{:.0})", e.id, e.text.chars().take(24).collect::<String>(), e.x, e.y, e.w, e.h));
        }
    }
    bad.dedup();
    check(bad.is_empty(), &format!("{what}: {n} texts, all inside the window ({}x{} logical); outside: {:?}", w as i32, h as i32, bad.iter().take(6).collect::<Vec<_>>()), fails);
    let cs = win.get_cs();
    for (side, x, wid) in [("north", win.get_north_px(), win.get_north_w() * cs), ("south", win.get_south_px(), win.get_south_w() * cs)] {
        if wid > 0.0 {
            check(x >= -0.5 && x + wid <= w + 0.5, &format!("{what}: the {side} hand lies inside the window ({x:.0}..{:.0} of {w:.0})", x + wid), fails);
        }
    }
    for (side, x, wid) in [("west", win.get_west_hand_x(), win.get_west_hand_w()), ("east", win.get_east_hand_x(), win.get_east_hand_w())] {
        if wid > 0.0 {
            check(x >= -0.5 && x + wid <= w + 0.5, &format!("{what}: the {side} hand lies inside the window ({x:.0}..{:.0} of {w:.0})", x + wid), fails);
        }
    }
    n
}

fn main() {
    biq_ui::testenv::isolate();
    let tmp = std::env::temp_dir().join(format!("biq_fria_a1_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let fails_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec![]));
    let adapter = headless::install(1920, 1080);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    {
        let mut fails = fails_rc.borrow_mut();
        check(ctl.font_scale() == 1.0, "the text size starts at 100 percent", &mut fails);
        key(&win, "+", true);
        check((ctl.font_scale() - 1.1).abs() < 0.001, "Ctrl+Plus: 110 percent", &mut fails);
        key(&win, "-", true);
        key(&win, "-", true);
        check((ctl.font_scale() - 0.9).abs() < 0.001, "Ctrl+Minus twice: 90 percent", &mut fails);
        key(&win, "0", true);
        check(ctl.font_scale() == 1.0, "Ctrl+0: back to 100 percent", &mut fails);
        for _ in 0..12 {
            key(&win, "=", true);
        }
        check((ctl.font_scale() - 1.6).abs() < 0.001 && !ctl.font_scale_ok(1), "Ctrl+Plus stops at 160 percent (the menu item goes grey)", &mut fails);
        for _ in 0..12 {
            key(&win, "-", true);
        }
        check((ctl.font_scale() - 0.8).abs() < 0.001 && !ctl.font_scale_ok(-1), "Ctrl+Minus stops at 80 percent", &mut fails);
        let saved = fontscale::Fs::load();
        check((saved.scale - 0.8).abs() < 0.001, &format!("the size is kept in bridge.toml and read back ({})", saved.scale), &mut fails);
        let toml = std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
        check(toml.contains("[display]") && toml.contains("font_scale = 0.8"), "bridge.toml has [display] font_scale = 0.8", &mut fails);
        ctl.run_command(fontscale::C_NORMAL);
        ctl.run_command(fontscale::C_BIGGER);
        check((ctl.font_scale() - 1.1).abs() < 0.001, "File > Larger text works", &mut fails);
        ctl.run_command(fontscale::C_SMALLER);
        check(ctl.font_scale() == 1.0, "File > Smaller text works", &mut fails);
        check((fontscale::used_for(1.6, 1000.0, 700.0, 1.0) - 1.0).abs() < 0.001, "160 percent at 1000 x 700 is 100 percent in use", &mut fails);
        check((fontscale::used_for(1.6, 1920.0, 1080.0, 1.0) - 1.542857).abs() < 0.001, "160 percent at 1920 x 1080 is 154 percent in use (the height limits it)", &mut fails);
        check((fontscale::used_for(0.8, 1000.0, 700.0, 1.0) - 0.8).abs() < 0.001, "80 percent is always allowed", &mut fails);
    }
    let total = Rc::new(Cell::new(0usize));
    for (choice, label) in [(0.8f32, "80%"), (1.6, "160%")] {
        {
            let mut s = ctl.shared.lock().unwrap();
            s.fs.scale = choice;
        }
        for size in [(1000u32, 700u32), (1920, 1080)] {
            settle(&win, &adapter, &ctl, size);
            let mut fails = fails_rc.borrow_mut();
            let used = ctl.font_scale_used();
            let want = fontscale::used_for(choice, size.0 as f32, size.1 as f32, 1.0);
            check((used - want).abs() < 0.001 && (win.window().scale_factor() - want).abs() < 0.001, &format!("{label} at {}x{}: {:.0} percent in use", size.0, size.1, want * 100.0), &mut fails);
            let n = fit(&win, &format!("{label} at {}x{} (bidding)", size.0, size.1), size, &mut fails);
            total.set(total.get() + n);
            if let Some(d) = &shots {
                let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("A1_text_{}_{}x{}.png", label.trim_end_matches('%'), size.0, size.1)));
            }
        }
    }
    for (choice, size, label) in [(1.6f32, (1000u32, 700u32), "160% at 1000x700"), (0.8, (1920, 1080), "80% at 1920x1080"), (1.6, (1920, 1080), "160% at 1920x1080")] {
        ctl.shared.lock().unwrap().fs.scale = choice;
        settle(&win, &adapter, &ctl, size);
        ctl.new_deal();
        let hook = {
            let (w2, f2, nn) = (win.as_weak(), fails_rc.clone(), total.clone());
            let label = label.to_string();
            move |busy: Rc<Cell<bool>>| {
                let w = w2.upgrade().unwrap();
                let n = fit(&w, &format!("{label} mid-play"), size, &mut f2.borrow_mut());
                nn.set(nn.get() + n);
                busy.set(false);
            }
        };
        let r = headless::play_board_hooked(&win, &ctl, adapter.clone(), size, None, Duration::from_secs(1500), false, Some(Rc::new(hook)));
        let mut fails = fails_rc.borrow_mut();
        check(!r.timed_out && r.finished && r.human_calls >= 1 && r.human_cards >= 1, &format!("{label}: a whole board is played (calls {}, cards {})", r.human_calls, r.human_cards), &mut fails);
        let n = fit(&win, &format!("{label} (score screen)"), size, &mut fails);
        total.set(total.get() + n);
    }
    let fails: Vec<String> = fails_rc.borrow().clone();
    println!("text_size: {} texts checked, {}", total.get(), if fails.is_empty() { "all ok".to_string() } else { format!("{} FAIL", fails.len()) });
    let _ = std::fs::remove_dir_all(&tmp);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
