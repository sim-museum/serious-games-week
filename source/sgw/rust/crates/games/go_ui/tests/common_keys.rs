// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

fn press(win: &go_ui::MainWindow, text: impl Into<slint::SharedString>) {
    let text = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text });
}

#[test]
fn f1_tab_esc_and_enter() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    st.borrow_mut().engine_allowed = false;
    st.borrow_mut().cfg.path = None;
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    win.invoke_focus_host();

    press(&win, char::from(Key::F1));
    assert!(win.get_card_open());
    assert!(win.get_card_text().contains("Click an empty point"), "{}", win.get_card_text());
    assert!(win.get_card_text().contains("Tab (hold)") && !win.get_card_text().contains("In every game of the suite"), "{}", win.get_card_text());
    press(&win, char::from(Key::F1));
    assert!(!win.get_card_open());

    win.window().dispatch_event(WindowEvent::KeyPressed { text: "\t".into() });
    assert!(win.get_who_open());
    assert!(win.get_who_text().contains("Black"), "{}", win.get_who_text());
    win.window().dispatch_event(WindowEvent::KeyReleased { text: "\t".into() });
    assert!(!win.get_who_open());

    press(&win, char::from(Key::F1));
    press(&win, char::from(Key::Escape));
    assert!(!win.get_card_open() && !win.get_menu_open());
    press(&win, char::from(Key::Escape));
    assert!(win.get_menu_open(), "Esc opens the game menu");
    press(&win, char::from(Key::Escape));
    assert!(!win.get_menu_open(), "and closes it");

    press(&win, char::from(Key::Return));
    assert!(win.get_form_title().is_empty() && !win.get_chat_shown());
    st.borrow_mut().net_host("A", 0, "B", "", "127.0.0.1").unwrap();
    press(&win, char::from(Key::Return));
    assert!(win.get_chat_dock() && !win.get_chat_shown() && win.get_chat_focus_req() == 1, "Enter goes to the chat in a network game");
    assert!(win.get_form_title().is_empty());
    st.borrow_mut().net_leave();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
