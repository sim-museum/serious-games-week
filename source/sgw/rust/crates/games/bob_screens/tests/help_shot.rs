// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use bob_screens::app::{refresh, App, ScreenWindow};
use bob_screens::proto::{sample, ScreenData};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, WindowAdapter};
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
    let win = ScreenWindow::new().unwrap();
    win.show().unwrap();
    let app = Rc::new(RefCell::new(App::new(-1)));
    bob_screens::app::wire(&win, &app);
    app.borrow_mut().show(1, ScreenData::parse("briefing", &sample("briefing").unwrap()).unwrap());
    refresh(&win, &mut app.borrow_mut());
    let windows = made.get();
    let dir = std::env::var("BOB_HELP_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("bob_help_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        refresh(&win, &mut app.borrow_mut());
        let p = dir.join(name);
        let rgb = bob_screens::shot::render(&sw, w, h);
        bob_screens::shot::write_png(&rgb, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let key = |t: &str| {
        win.invoke_key(t.into(), false, false, false);
    };
    let f1 = String::from(char::from(Key::F1));
    key(&f1);
    assert!(win.get_card_open());
    shot("screens_1_context_briefing.png");
    key("\t");
    shot("screens_2_commands_keyboard.png");
    app.borrow_mut().help.help.set_device(iq_help::Device::Pad);
    shot("screens_2_commands_pad.png");
    app.borrow_mut().help.help.set_device(iq_help::Device::Mouse);
    shot("screens_2_commands_mouse.png");
    key("3");
    shot("screens_3_tree.png");
    key(&String::from(char::from(Key::Escape)));
    app.borrow_mut().show(2, ScreenData::parse("squadlist", &sample("squadlist").unwrap()).unwrap());
    refresh(&win, &mut app.borrow_mut());
    key(&f1);
    shot("screens_4_context_squadlist.png");
    key("\t");
    shot("screens_4_commands_squadlist_keyboard.png");
    assert_eq!(made.get(), windows, "the help opened no window of its own");
}
