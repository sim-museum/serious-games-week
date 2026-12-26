// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::Cell;
use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, PhysicalSize};

struct Counting(Rc<MinimalSoftwareWindow>, Rc<Cell<usize>>);

impl Platform for Counting {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        self.1.set(self.1.get() + 1);
        Ok(self.0.clone())
    }
}

#[test]
fn pictures_of_the_help() {
    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("poker_help_shot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let made = Rc::new(Cell::new(0));
    slint::platform::set_platform(Box::new(Counting(sw.clone(), made.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let (win, st) = poker_ui::build_seeded(20261216);
    win.window().set_size(PhysicalSize::new(w, h));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.new_hand();
        for _ in 0..200 {
            if a.hero_turn() {
                break;
            }
            a.bot_go();
        }
        assert!(a.hero_turn(), "the hero's turn");
    }
    poker_ui::sync(&win, &st);
    let windows = made.get();
    let dir = std::env::var("POKER_HELP_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("poker_help_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        poker_ui::sync(&win, &st);
        let p = dir.join(name);
        poker_ui::shot::render_png(&sw, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let key = |t: &str| {
        let t: slint::SharedString = t.into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    };
    let f1 = String::from(char::from(Key::F1));
    key(&f1);
    assert_eq!(st.borrow().help.context_id(), "table.turn");
    shot("poker_1_context_your_turn.png");
    key("\t");
    shot("poker_2_commands_keyboard.png");
    st.borrow_mut().help.set_device(iq_help::Device::Pad);
    shot("poker_2_commands_pad.png");
    st.borrow_mut().help.set_device(iq_help::Device::Mouse);
    shot("poker_2_commands_mouse.png");
    key("3");
    shot("poker_3_tree.png");
    key(&String::from(char::from(Key::Escape)));
    key("r");
    assert!(win.get_raise_open());
    key(&f1);
    assert_eq!(st.borrow().help.context_id(), "raise");
    shot("poker_4_context_raise_box.png");
    key("\t");
    shot("poker_4_commands_raise_box_keyboard.png");
    assert_eq!(made.get(), windows, "the help opened no window of its own");
}
