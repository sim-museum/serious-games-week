// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use bob_launcher::app::{refresh, App, LauncherWindow};
use bob_launcher::model::State;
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
    let x = std::env::temp_dir().join(format!("bobl_help_shot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&x);
        std::env::set_var("XDG_CONFIG_HOME", &x);
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let made = Rc::new(Cell::new(0));
    slint::platform::set_platform(Box::new(Counting(sw.clone(), made.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let xs = x.to_string_lossy().to_string();
    let mut st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, None);
    st.joys.clear();
    let app = Rc::new(RefCell::new(App::new(st)));
    app.borrow_mut().win_mode = iq_ui::winmode::WinMode::load(&format!("bob_help_shot_{}", std::process::id()));
    let win = LauncherWindow::new().unwrap();
    win.show().unwrap();
    bob_launcher::app::wire(&win, &app);
    refresh(&win, &mut app.borrow_mut());
    let windows = made.get();
    let dir = std::env::var("BOB_HELP_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("bob_help_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        refresh(&win, &mut app.borrow_mut());
        let p = dir.join(name);
        let rgb = bob_launcher::shot::render(&sw, w, h);
        bob_launcher::shot::write_png(&rgb, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let key = |t: &str| {
        win.invoke_key(t.into(), false, false, false);
    };
    let f1 = String::from(char::from(Key::F1));
    key(&f1);
    assert!(win.get_card_open());
    shot("launcher_1_context_quick.png");
    key("\t");
    shot("launcher_2_commands_keyboard.png");
    app.borrow_mut().help.set_device(iq_help::Device::Pad);
    shot("launcher_2_commands_pad.png");
    key("3");
    shot("launcher_3_tree.png");
    key(&String::from(char::from(Key::Escape)));
    app.borrow_mut().help_open("flying");
    shot("flying_1_context.png");
    key("\t");
    shot("flying_2_commands_keyboard.png");
    app.borrow_mut().help.set_device(iq_help::Device::Pad);
    shot("flying_2_commands_pad.png");
    app.borrow_mut().help.set_device(iq_help::Device::Stick);
    shot("flying_2_commands_stick.png");
    assert_eq!(made.get(), windows, "the help opened no window of its own");
}
