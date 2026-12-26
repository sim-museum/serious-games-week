// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use bob_screens::app::{pad_events, refresh, wire, App, ScreenWindow};
use bob_screens::padlayer::{visible_rows, ScreenPad};
use bob_screens::proto::{sample, ScreenData};
use iq_pad::dev::{stick_event, PadEvent};
use iq_pad::grid::{digit_at, dpad_to, ninth};
use iq_pad::screen::PadScreen;
use iq_pad::Rect;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize};

struct P(Rc<MinimalSoftwareWindow>);

impl Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

#[test]
fn pictures_of_the_open_grid() {
    let x = std::env::temp_dir().join(format!("bobs_grid_shot_{}", std::process::id()));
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
    slint::platform::set_platform(Box::new(P(sw.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let win = ScreenWindow::new().unwrap();
    win.show().unwrap();
    let app = Rc::new(RefCell::new(App::new(-1)));
    wire(&win, &app);
    app.borrow_mut().show(1, ScreenData::parse("briefing", &sample("briefing").unwrap()).unwrap());
    app.borrow_mut().pad_on = true;
    if let Some(st) = app.borrow_mut().st.as_mut() {
        st.win_w = w as i32;
        st.fit(visible_rows(st, h as i32));
    }
    refresh(&win, &mut app.borrow_mut());
    let dir = std::path::PathBuf::from("/home/user/sgw/out/pickdpad-1217/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let press = |n: &str| pad_events(&win, &mut app.borrow_mut(), vec![PadEvent { pad: "gilrs:0".into(), name: n.into(), repeat: false }]);
    let shot = |name: &str| {
        refresh(&win, &mut app.borrow_mut());
        let p = dir.join(name);
        let rgb = bob_screens::shot::render(&sw, w, h);
        bob_screens::shot::write_png(&rgb, w, h, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let grid = || app.borrow().d.grid.clone();
    let area = Rect::new(0, 0, w as i32, h as i32);
    let pts = { let mut a = app.borrow_mut(); ScreenPad { st: a.st.as_mut().unwrap(), w: w as i32, h: h as i32 }.grid_points() };
    let p = pts.iter().find(|p| { let (cx, cy) = p.rect.center(); digit_at(area, cx, cy) != 5 }).or(pts.first()).expect("points");
    let (cx, cy) = p.rect.center();
    let cell = digit_at(area, cx, cy);

    press("rs");
    for (sx, sy) in [(1.0, 0.0), (0.0, 1.0), (0.0, 0.0)] {
        press(&stick_event("gilrs:0", sx, sy).name);
    }
    assert_eq!(grid().map(|g| g.cell), Some(5), "the stick moved nothing");
    for b in dpad_to(cell) {
        press(b.name());
    }
    assert_eq!(grid().map(|g| g.cell), Some(cell));
    shot("bob_screens_1_grid.png");
    press("ls");
    for b in dpad_to(digit_at(ninth(area, cell), cx, cy)) {
        press(b.name());
    }
    assert_eq!(grid().map(|g| g.level()), Some(2));
    shot("bob_screens_2_finer.png");
    press("ls");
    assert_eq!(grid().map(|g| g.level()), Some(2), "L3 at level 2 does nothing");
    press("b");
    press("a");
    press("right");
    assert!(grid().is_some_and(|g| g.entered));
    shot("bob_screens_3_traverse.png");
    press("b");
    press("b");
    press("b");
    assert!(grid().is_none());
    let _ = std::fs::remove_dir_all(&x);
}
