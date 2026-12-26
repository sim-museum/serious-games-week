// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use iq_help::Device;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::ui::App;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, PhysicalSize, Rgb8Pixel, SharedPixelBuffer};

struct Counting(Rc<MinimalSoftwareWindow>, Rc<Cell<usize>>);

impl Platform for Counting {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        self.1.set(self.1.get() + 1);
        Ok(self.0.clone())
    }
}

fn png(path: &std::path::Path, w: u32, h: u32, rgb: &[u8]) {
    let f = std::fs::File::create(path).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgb).unwrap();
}

#[test]
fn pictures_of_the_help() {
    let tmp = std::env::temp_dir().join(format!("racer_help_shot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("rec")).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&tmp);
        std::env::set_var("XDG_CONFIG_HOME", tmp.join(".config"));
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let made = Rc::new(Cell::new(0));
    slint::platform::set_platform(Box::new(Counting(sw.clone(), made.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let world = World::default();
    let d = Drive::load(Store::default(), &world);
    let app = App::new(d, world, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), tmp.clone(), None, Box::new(|_| Ok(None)));
    app.attach_replays(&tmp.join("rec"));
    app.attach_calibration(racer_launcher::calib::CalPaths { conf: tmp.join("joystick.conf"), profile_dir: tmp.join("jp"), builtin_dir: tmp.join("cp") }, "", "2026-12-16");
    app.win.show().unwrap();
    let render = || {
        let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
        for _ in 0..3 {
            slint::platform::update_timers_and_animations();
            racer_launcher::padlayer::tick(&app.state, &app.win);
            sw.request_redraw();
            sw.draw_if_needed(|r| {
                r.render(buf.make_mut_slice(), w as usize);
            });
        }
        buf.as_bytes().to_vec()
    };
    render();
    let windows = made.get();
    let dir = std::env::var("RACER_HELP_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("racer_help_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let rgb = render();
        let (colours, share) = racer_launcher::shot::busyness(&rgb);
        assert!(colours > 8 && share > 0.02, "{name}: {colours} {share}");
        let p = dir.join(name);
        png(&p, w, h, &rgb);
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000, "{name}");
    };
    let key = |t: &str| {
        let t: slint::SharedString = t.into();
        app.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        app.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    };
    let f1 = String::from(char::from(Key::F1));
    let esc = String::from(char::from(Key::Escape));
    key(&f1);
    shot("racer_1_context_drive.png");
    key("\t");
    shot("racer_2_commands_keyboard.png");
    app.state.borrow_mut().help.help.set_device(Device::Pad);
    app.state.borrow_mut().help.dirty = true;
    shot("racer_2_commands_pad.png");
    app.state.borrow_mut().help.help.set_device(Device::Wheel);
    app.state.borrow_mut().help.dirty = true;
    shot("racer_2_commands_wheel.png");
    key("3");
    shot("racer_3_tree.png");
    key(&esc);
    app.win.set_page("calibrate".into());
    render();
    key(&f1);
    key("\t");
    app.state.borrow_mut().help.help.set_device(Device::Wheel);
    app.state.borrow_mut().help.dirty = true;
    shot("racer_4_calibrate_wheel.png");
    key(&esc);
    {
        let mut s = app.state.borrow_mut();
        s.help.opener = Some(Device::Keyboard);
        s.help.open_on("race", racer_launcher::help::bindings("race"), false);
        s.pad.c.card_open = true;
    }
    shot("racer_5_race_context.png");
    key("\t");
    shot("racer_5_race_keyboard.png");
    for (d, name) in [(Device::Pad, "racer_5_race_pad.png"), (Device::Wheel, "racer_5_race_wheel.png"), (Device::Stick, "racer_5_race_stick.png")] {
        app.state.borrow_mut().help.help.set_device(d);
        app.state.borrow_mut().help.dirty = true;
        shot(name);
    }
    key(&esc);
    assert!(!app.state.borrow().help.help.open);
    assert_eq!(made.get(), windows, "the help opened no window of its own");
}
