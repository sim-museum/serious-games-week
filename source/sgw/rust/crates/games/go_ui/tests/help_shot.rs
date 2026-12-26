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
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let made = Rc::new(Cell::new(0));
    slint::platform::set_platform(Box::new(Counting(sw.clone(), made.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let (win, st) = go_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
        a.controls = iq_sgwplay::controls::Controls::Keyboard;
    }
    for (x, y) in [(3, 3), (15, 15), (15, 3), (3, 15)] {
        st.borrow_mut().play_at(x, y);
    }
    go_ui::refresh(&win, &st);
    let windows = made.get();
    let dir = std::env::var("GO_HELP_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("go_help_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        go_ui::refresh(&win, &st);
        let p = dir.join(name);
        go_ui::shot::render_png(&sw, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let key = |t: &str| {
        let t: slint::SharedString = t.into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    };
    let f1 = String::from(char::from(Key::F1));
    key(&f1);
    shot("go_1_context_play.png");
    key("\t");
    shot("go_2_commands_keyboard.png");
    st.borrow_mut().help.set_device(iq_help::Device::Pad);
    shot("go_2_commands_pad.png");
    st.borrow_mut().help.set_device(iq_help::Device::Mouse);
    shot("go_2_commands_mouse.png");
    key("3");
    shot("go_3_tree.png");
    key(&String::from(char::from(Key::Escape)));
    st.borrow_mut().open_form(go_ui::forms::FormId::Clock);
    go_ui::refresh(&win, &st);
    key(&f1);
    shot("go_4_context_clock_form.png");
    assert_eq!(made.get(), windows, "the help opened no window of its own");
}
