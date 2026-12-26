// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

#[test]
fn help_about_opens_the_shared_dialog() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_about_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    st.borrow_mut().set_data_dir(&h.join("data"));
    kramnik_ui::refresh(&win, &st);
    let menus: Vec<_> = (0..win.get_menus().row_count()).map(|i| win.get_menus().row_data(i).unwrap()).collect();
    let help = menus.iter().find(|m| m.title.replace('&', "") == "Help").expect("a Help menu");
    let about = (0..help.items.row_count()).map(|i| help.items.row_data(i).unwrap()).find(|e| e.text.replace('&', "") == "About").expect("About in Help");
    assert!(about.enabled);
    assert!(!win.get_about_open());
    win.invoke_menu_activated(170);
    assert!(win.get_about_open());
    assert!(win.get_about_text().contains("Kramnik Chess") && win.get_about_text().contains("Slint"));
    win.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Escape.into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: Key::Escape.into() });
    assert!(!win.get_about_open(), "Esc closes About");
    let _ = std::fs::remove_dir_all(&h);
}
