// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalSize, SharedString};

fn key(win: &iq_ui::ZoomDemo, text: &str) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn page(k: slint::platform::Key) -> String {
    char::from(k).to_string()
}

#[test]
fn text_size_and_scrolling_in_a_magnified_pane() {
    i_slint_backend_testing::init_no_event_loop();
    let win = iq_ui::ZoomDemo::new().unwrap();
    win.window().set_size(LogicalSize::new(1000.0, 700.0));
    let _state = iq_ui::demo::wire(&win);
    win.show().unwrap();

    key(&win, "7");
    assert!(win.get_zoomed());
    assert!(win.get_caption_bottom() >= 32.0);
    assert_eq!(win.get_mag(), 1.0);
    assert_eq!(win.get_max_pan_y(), 0.0);
    key(&win, &page(slint::platform::Key::PageDown));
    assert_eq!(win.get_pan_y(), 0.0, "nothing to scroll while the pane fits");

    for _ in 0..4 {
        key(&win, "+");
    }
    assert!(win.get_mag() > 2.4 && win.get_mag() < 2.5, "mag {}", win.get_mag());
    assert!(win.get_max_pan_y() > 0.0);
    key(&win, &page(slint::platform::Key::PageDown));
    let p1 = win.get_pan_y();
    assert!(p1 > 0.0 && p1 <= win.get_max_pan_y());
    key(&win, &page(slint::platform::Key::End));
    assert_eq!(win.get_pan_y(), win.get_max_pan_y());
    key(&win, &page(slint::platform::Key::PageDown));
    assert_eq!(win.get_pan_y(), win.get_max_pan_y(), "never past the end");
    key(&win, &page(slint::platform::Key::PageUp));
    assert!(win.get_pan_y() < win.get_max_pan_y());
    key(&win, &page(slint::platform::Key::Home));
    assert_eq!(win.get_pan_y(), 0.0);

    for _ in 0..8 {
        key(&win, "-");
    }
    assert_eq!(win.get_mag(), 1.0);

    key(&win, "+");
    key(&win, &page(slint::platform::Key::PageDown));
    key(&win, "9");
    assert_eq!(win.get_mag(), 1.0);
    assert_eq!(win.get_pan_y(), 0.0);
}
