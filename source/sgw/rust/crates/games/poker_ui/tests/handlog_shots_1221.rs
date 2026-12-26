// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use poker_ui::App;
use poker_ui::handlog::ROW_H;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, PhysicalSize, SharedString};

struct P(Rc<MinimalSoftwareWindow>);
impl Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn play_to_hero(st: &Rc<RefCell<App>>) {
    for _ in 0..200 {
        let (in_hand, hero, bot) = {
            let a = st.borrow();
            (a.in_hand, a.hero_turn(), a.bot_turn())
        };
        if !in_hand || hero || !bot {
            return;
        }
        st.borrow_mut().bot_go();
    }
}

#[test]
fn pictures_of_the_hand_log_following_and_scrolled_back() {
    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_handlogshots_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let dir = std::env::var("HANDLOG_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("poker_handlog_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(sw.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(1280, 800));
    let (win, st) = poker_ui::build_seeded(20261221);
    win.window().set_size(PhysicalSize::new(1280, 800));
    win.show().unwrap();
    st.borrow_mut().think_ms = 0;
    for (w, h) in [(1200u32, 850u32), (1280, 800), (1800, 1000), (2560, 1440)] {
        sw.set_size(PhysicalSize::new(w, h));
        win.window().set_size(PhysicalSize::new(w, h));
        poker_ui::sync(&win, &st);
        let shot = |name: &str| {
            let p = dir.join(format!("handlog_{w}x{h}_{name}.png"));
            poker_ui::shot::render_png(&sw, w, h, &p.to_string_lossy()).unwrap();
            let a = st.borrow();
            let mut txt = format!("pane width {}, offset {} of {}, following {}\n", win.get_log_w(), a.log.offset(), a.log.max(), a.log.following());
            for r in a.log.rows() {
                txt.push_str(&format!("{}{}{}\n", if r.cont { "    " } else { "" }, if r.hot { "* " } else { "" }, r.text));
            }
            std::fs::write(p.with_extension("txt"), txt).unwrap();
        };
        if st.borrow().game_over.is_some() {
            st.borrow_mut().new_game();
        }
        st.borrow_mut().new_hand();
        play_to_hero(&st);
        poker_ui::sync(&win, &st);
        let t: SharedString = String::from(char::from(Key::End)).into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
        for _ in 0..6 {
            if st.borrow().log.max() > 2.0 * ROW_H || !st.borrow().in_hand {
                break;
            }
            st.borrow_mut().call();
            if st.borrow().confirm.is_some() {
                st.borrow_mut().confirm_ok();
            }
            play_to_hero(&st);
            poker_ui::sync(&win, &st);
        }
        assert!(st.borrow().log.following(), "{w}x{h}: following: offset {} of {}, entries {:?}", st.borrow().log.offset(), st.borrow().log.max(), st.borrow().log.entries());
        assert_eq!(win.get_log_scroll(), st.borrow().log.max(), "{w}x{h}: at the end");
        shot("following");
        let t: SharedString = String::from(char::from(Key::PageUp)).into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
        if st.borrow().log.max() > 0.0 {
            assert!(!win.get_log_following(), "{w}x{h}: Page Up scrolled back");
        }
        shot("page_up");
        for _ in 0..300 {
            if !st.borrow().in_hand {
                break;
            }
            if st.borrow().hero_turn() {
                st.borrow_mut().fold();
                if st.borrow().confirm.is_some() {
                    st.borrow_mut().confirm_ok();
                }
            }
            play_to_hero(&st);
        }
        poker_ui::sync(&win, &st);
    }
}
