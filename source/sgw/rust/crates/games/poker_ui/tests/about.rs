// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

fn esc(win: &poker_ui::MainWindow) {
    win.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Escape.into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: Key::Escape.into() });
}

#[test]
fn help_about_shows_the_about_dialog() {
    let dir = std::env::temp_dir().join(format!("pui_about_home_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, _st) = poker_ui::build_seeded(7);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    win.invoke_key("k".into(), true, false, false, false, false, false);
    assert!(win.get_palette_open());
    let rows = win.get_palette_rows();
    assert!((0..rows.row_count()).any(|i| rows.row_data(i).unwrap().label.as_str() == "About"), "About in the palette");
    esc(&win);
    assert!(ElementHandle::find_by_accessible_label(&win, "About Poker").next().is_none());
    win.invoke_menu_activated(131);
    assert!(win.get_hub_open() && win.get_hub_about());
    assert!(ElementHandle::find_by_accessible_label(&win, "About Poker").next().is_some(), "the About dialog");
    assert!(ElementHandle::find_by_element_type_name(&win, "AboutSlint").next().is_some(), "AboutSlint is shown");
    esc(&win);
    assert!(ElementHandle::find_by_accessible_label(&win, "About Poker").next().is_none(), "Esc closes About");
    let _ = std::fs::remove_dir_all(&dir);
}
