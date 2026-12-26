// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, Model, PhysicalSize, SharedString};

struct P(Rc<MinimalSoftwareWindow>);
impl Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

#[test]
fn pictures_of_the_green_book_and_a_scrolled_stats_display() {
    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_bookshots_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let (w, h) = (1600u32, 1000u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(sw.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let (win, st) = poker_ui::build_seeded(20261217);
    win.window().set_size(PhysicalSize::new(w, h));
    win.show().unwrap();
    st.borrow_mut().think_ms = 0;
    let dir = std::env::var("POKER_BOOK_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("poker_book_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let size = |w: u32, h: u32| {
        sw.set_size(PhysicalSize::new(w, h));
        win.window().set_size(PhysicalSize::new(w, h));
    };
    let shot = |name: &str, w: u32, h: u32| {
        let p = dir.join(name);
        poker_ui::shot::render_png(&sw, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let tall = 2400u32;
    let key = |t: &str| {
        let t: SharedString = t.into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    };
    let pgdn = char::from(Key::PageDown).to_string();
    let mut done = false;
    for _hand in 0..60 {
        if st.borrow().game_over.is_some() {
            st.borrow_mut().new_game();
        }
        st.borrow_mut().new_hand();
        let mut pics: Vec<(String, usize)> = vec![];
        for _ in 0..300 {
            if !st.borrow().in_hand {
                break;
            }
            if st.borrow().hero_turn() {
                st.borrow_mut().show_screen(2);
                poker_ui::sync(&win, &st);
                let n = st.borrow().window().g.board.len();
                if (n == 3 || n == 5) && !pics.iter().any(|(_, m)| *m == n) {
                    let name = if n == 3 { "flop" } else { "river" };
                    let first: String = win.get_advisor_advice_lines().row_data(0).map(|l| l.text.to_string()).unwrap_or_default();
                    assert!(first.starts_with(if n == 3 { "On the flop" } else { "On the river" }), "{first}");
                    size(w, tall);
                    poker_ui::sync(&win, &st);
                    shot(&format!("book_{name}_pickboard2.png"), w, tall);
                    size(w, h);
                    poker_ui::sync(&win, &st);
                    pics.push((name.into(), n));
                }
                let small = {
                    let a = st.borrow();
                    a.can_check() || a.snap.to_call(0) <= 8
                };
                if small {
                    st.borrow_mut().primary();
                } else {
                    st.borrow_mut().fold();
                }
                if st.borrow().confirm.is_some() {
                    st.borrow_mut().confirm_ok();
                }
                continue;
            }
            if st.borrow().bot_turn() {
                st.borrow_mut().bot_go();
                continue;
            }
            break;
        }
        if pics.len() == 2 {
            done = true;
            break;
        }
    }
    assert!(done, "no hand reached the river with the person in");
    st.borrow_mut().summary_open = true;
    win.set_summary_stats(true);
    win.set_summary_scroll(0.0);
    poker_ui::sync(&win, &st);
    win.invoke_focus_host();
    shot("stats_top.png", w, h);
    key(&pgdn);
    assert!(win.get_summary_scroll() > 100.0, "Page Down scrolled the Stats display");
    shot("stats_page_down.png", w, h);
}
