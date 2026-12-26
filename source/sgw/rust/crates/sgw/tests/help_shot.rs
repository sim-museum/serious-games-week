// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::{Cell, RefCell};
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use iq_sgwplay::pads::SharedPads;
use sgw::week::{Child, LaunchCmd, Spawner, Week, build_menu_with};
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

struct NoChild;
impl Child for NoChild {
    fn running(&mut self) -> bool {
        false
    }
}
#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Vec<LaunchCmd>>>);
impl Spawner for Fake {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        self.0.borrow_mut().push(cmd.clone());
        Ok(Box::new(NoChild))
    }
}

#[test]
fn pictures_of_the_week_windows_help() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_help_shot_{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&base);
        std::env::set_var("XDG_CONFIG_HOME", base.join(".config"));
        std::env::set_var("SGW_TODAY", "WED");
        std::env::set_var("SGW_OFF", "1");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let made = Rc::new(Cell::new(0));
    slint::platform::set_platform(Box::new(Counting(sw.clone(), made.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let week = Week::new(Box::new(Fake::default()), PathBuf::from("/fake/path/sgw"), Some(PathBuf::from("/fake/suite")));
    let pads = SharedPads::new();
    let (m, _t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    m.show().unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let windows = made.get();
    let dir = std::env::var("SGW_HELP_SHOT_DIR").map(PathBuf::from).unwrap_or_else(|_| base.join("pictures"));
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let p = dir.join(name);
        sgw::shot::render_png(&sw, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let key = |t: &str| {
        m.window().dispatch_event(WindowEvent::KeyPressed { text: t.into() });
        m.window().dispatch_event(WindowEvent::KeyReleased { text: t.into() });
    };
    let f1 = String::from(char::from(Key::F1));
    key(&f1);
    assert!(m.get_help_open());
    shot("week_1_context_calendar.png");
    key("\t");
    shot("week_2_commands_keyboard.png");
    assert!(ctl.help_view().unwrap().devices.iter().all(|d| *d != iq_help::Device::Pad));
    key(&String::from(char::from(Key::Escape)));
    pads.plug("/dev/pad1", "Pad One");
    ctl.pump();
    pads.press("/dev/pad1", "back");
    ctl.pump();
    pads.press("/dev/pad1", "rb");
    ctl.pump();
    assert_eq!(ctl.help_view().unwrap().devices, vec![iq_help::Device::Pad]);
    assert_eq!(ctl.help_view().unwrap().map.device, iq_help::Device::Pad);
    shot("week_2_commands_pad.png");
    key("3");
    shot("week_3_tree.png");
    key(&String::from(char::from(Key::Escape)));
    assert!(!m.get_help_open());
    m.set_about_open(true);
    key(&f1);
    assert_eq!(ctl.help_context(), "about");
    shot("week_4_context_about.png");
    assert_eq!(made.get(), windows, "the help opened no window of its own");
}
