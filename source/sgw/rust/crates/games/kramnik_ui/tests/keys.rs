// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik_ui::MainWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

fn key(win: &MainWindow, t: &str) {
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t.into() });
}

#[test]
fn numpad_zoom_and_palette() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let (win, _st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    key(&win, "4");
    assert!(win.get_zoomed());
    assert!(win.get_src_x() < win.get_board_x() + win.get_board_w() && win.get_src_w() > 100.0, "a part of the board");
    key(&win, &String::from(char::from(Key::Escape)));
    assert!(!win.get_zoomed());
    key(&win, "k");
    assert!(!win.get_palette_open());
    let ctrl = String::from(char::from(Key::Control));
    win.window().dispatch_event(WindowEvent::KeyPressed { text: ctrl.as_str().into() });
    key(&win, "k");
    win.window().dispatch_event(WindowEvent::KeyReleased { text: ctrl.as_str().into() });
    assert!(win.get_palette_open());
    assert!(win.get_palette_rows().row_count() > 20);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
