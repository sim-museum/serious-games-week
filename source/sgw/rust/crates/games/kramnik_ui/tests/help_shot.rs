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
    let home = std::env::temp_dir().join(format!("kramnik_help_shot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let made = Rc::new(Cell::new(0));
    slint::platform::set_platform(Box::new(Counting(sw.clone(), made.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&home.join("data"));
        a.choose_controls(iq_sgwplay::controls::Controls::Keyboard);
        a.game.mode = kramnik::Mode::Ai;
        for t in ["e2e4", "e7e5", "g1f3"] {
            assert!(a.play_token(t), "{t}");
        }
    }
    kramnik_ui::refresh(&win, &st);
    win.invoke_focus_host();
    let windows = made.get();
    let dir = std::env::var("KRAMNIK_HELP_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("kramnik_help_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        kramnik_ui::refresh(&win, &st);
        let p = dir.join(name);
        kramnik_ui::shot::render_png(&sw, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let key = |t: &str| {
        let t: slint::SharedString = t.into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    };
    let f1 = String::from(char::from(Key::F1));
    key(&f1);
    assert_eq!(st.borrow().help.context_id(), "play.ai");
    shot("chess_1_context_play.png");
    key("\t");
    shot("chess_2_commands_keyboard.png");
    st.borrow_mut().help.set_device(iq_help::Device::Pad);
    shot("chess_2_commands_pad.png");
    st.borrow_mut().help.set_device(iq_help::Device::Mouse);
    shot("chess_2_commands_mouse.png");
    key("3");
    shot("chess_3_tree.png");
    key(&String::from(char::from(Key::Escape)));
    st.borrow_mut().dialog = 9;
    kramnik_ui::refresh(&win, &st);
    win.invoke_focus_host();
    key(&f1);
    assert_eq!(st.borrow().help.context_id(), "handicap");
    shot("chess_4_context_handicap.png");
    assert_eq!(made.get(), windows, "the help opened no window of its own");
}
