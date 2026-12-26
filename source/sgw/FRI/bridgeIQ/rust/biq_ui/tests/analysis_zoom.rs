// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::{analysis_ui, headless, paths, Ctl, MainWindow};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::Key;
use slint::{ComponentHandle, PhysicalSize};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    if !ok {
        println!("FAIL {what}");
        fails.push(what.to_string());
    }
}

fn key(win: &MainWindow, t: &str, ctrl: bool) -> bool {
    win.invoke_key(t.into(), ctrl, false, false, false, false, false)
}

fn named(k: Key) -> String {
    String::from(char::from(k))
}

const SIZES: [(u32, u32); 8] = [(1000, 700), (1060, 720), (1180, 760), (1280, 800), (1400, 860), (1600, 900), (1920, 1080), (1920, 700)];

fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> i64 {
    let w = (a.0 + a.2).min(b.0 + b.2) - a.0.max(b.0);
    let h = (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1);
    if w > 0 && h > 0 { w as i64 * h as i64 } else { 0 }
}

fn body(win: &MainWindow, adapter: &Rc<MinimalSoftwareWindow>, fails: &mut Vec<String>) -> usize {
    check(key(win, "2", true) && win.get_an_open(), "Ctrl+2 opens the analysis view", fails);
    let fkeys = [Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9];
    let mut n = 0;
    for size in SIZES {
        adapter.set_size(PhysicalSize::new(size.0, size.1));
        win.window().set_size(PhysicalSize::new(size.0, size.1));
        let g = analysis_ui::geo(win);
        let panes: Vec<(i32, i32, i32, i32)> = (1..=9u8).map(|d| analysis_ui::pane_rect(&g, d)).collect();
        for d in 1..=9u8 {
            for via_f in [false, true] {
                let ctx = format!("{}x{} {} {d}", size.0, size.1, if via_f { "F" } else { "numpad" });
                let k = if via_f { named(fkeys[d as usize - 1]) } else { d.to_string() };
                check(key(win, &k, false) && win.get_zoomed(), &format!("{ctx}: magnifies"), fails);
                let shown = (win.get_src_x().round() as i32, win.get_src_y().round() as i32, win.get_src_w().round() as i32, win.get_src_h().round() as i32);
                let own = panes[d as usize - 1];
                let same = (shown.0 - own.0).abs() <= 1 && (shown.1 - own.1).abs() <= 1 && (shown.2 - own.2).abs() <= 1 && (shown.3 - own.3).abs() <= 1;
                check(same, &format!("{ctx}: shows exactly pane {d} ({own:?}); got {shown:?}"), fails);
                let (ww, wh) = (size.0 as i32, size.1 as i32);
                check(shown.0 >= 0 && shown.1 >= 0 && shown.0 + shown.2 <= ww && shown.1 + shown.3 <= wh, &format!("{ctx}: the pane {shown:?} lies inside the window"), fails);
                for o in 1..=9u8 {
                    if o != d {
                        let area = overlap(shown, panes[o as usize - 1]);
                        check(area <= 2 * (shown.2 + shown.3) as i64, &format!("{ctx}: shows nothing of pane {o} (overlap {area} px2)"), fails);
                    }
                }
                if via_f {
                    key(win, &named(Key::Escape), false);
                } else {
                    key(win, &k, false);
                }
                check(!win.get_zoomed(), &format!("{ctx}: {} returns to the grid", if via_f { "Esc" } else { "the same key" }), fails);
                n += 1;
            }
        }
    }
    n
}

fn main() {
    biq_ui::testenv::isolate();
    let adapter = headless::install(1920, 1080);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let fails_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec![]));
    let n_done = Rc::new(Cell::new(0usize));
    let hook = {
        let (w2, f2, a2, nd) = (win.as_weak(), fails_rc.clone(), adapter.clone(), n_done.clone());
        move |busy: Rc<Cell<bool>>| {
            let win = w2.upgrade().unwrap();
            nd.set(body(&win, &a2, &mut f2.borrow_mut()));
            busy.set(false);
        }
    };
    let _ = headless::play_board_hooked(&win, &ctl, adapter.clone(), (1920, 1080), None, std::time::Duration::from_secs(600), false, Some(Rc::new(hook)));
    let fails: Vec<String> = fails_rc.borrow().clone();
    println!("analysis_zoom: {} key presses checked, {}", n_done.get(), if fails.is_empty() { "all ok".to_string() } else { format!("{} FAIL", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() && n_done.get() > 0 { 0 } else { 1 });
}
