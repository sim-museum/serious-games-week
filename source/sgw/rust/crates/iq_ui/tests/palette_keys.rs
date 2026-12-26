// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalSize, SharedString};

#[test]
fn palette_opens_filters_and_runs() {
    i_slint_backend_testing::init_no_event_loop();
    let win = iq_ui::ZoomDemo::new().unwrap();
    win.window().set_size(LogicalSize::new(1000.0, 700.0));
    let _state = iq_ui::demo::wire(&win);
    win.show().unwrap();
    use slint::Model;

    win.window().dispatch_event(WindowEvent::KeyPressed { text: "\u{b}".into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: "\u{b}".into() });
    if !win.get_palette_open() {
        let ctrl: SharedString = char::from(slint::platform::Key::Control).to_string().into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: ctrl.clone() });
        win.window().dispatch_event(WindowEvent::KeyPressed { text: "k".into() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: "k".into() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: ctrl });
    }
    assert!(win.get_palette_open(), "Ctrl+K opens the palette");
    assert_eq!(win.get_palette_rows().row_count(), 4);
    assert_eq!(win.get_palette_selected(), 0);

    for ch in "hel".chars() {
        let s = ch.to_string();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: s.as_str().into() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: s.as_str().into() });
    }
    assert_eq!(win.get_palette_rows().row_count(), 1);
    let row = win.get_palette_rows().row_data(0).unwrap();
    assert_eq!(row.label.as_str(), "Say hello");

    let ret: SharedString = char::from(slint::platform::Key::Return).to_string().into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: ret.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: ret });
    assert!(!win.get_palette_open());
    assert_eq!(win.get_last_event().as_str(), "hello");
}
