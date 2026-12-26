// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::MainWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

fn ev(win: &MainWindow, t: &str, down: bool) {
    let text: slint::SharedString = t.into();
    win.window().dispatch_event(if down { WindowEvent::KeyPressed { text } } else { WindowEvent::KeyReleased { text } });
}

fn alt_letter(win: &MainWindow, l: &str) {
    let alt = String::from(char::from(Key::Alt));
    ev(win, &alt, true);
    ev(win, l, true);
    ev(win, l, false);
    ev(win, &alt, false);
}

fn esc(win: &MainWindow) {
    let e = String::from(char::from(Key::Escape));
    ev(win, &e, true);
    ev(win, &e, false);
}

#[test]
fn alt_letters_through_the_window_open_every_menu_and_switch_between_them() {
    unsafe { iq_common::test_support::scratch_home("poker_ui_altkeys") };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = poker_ui::build_seeded(20261221);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    let mut heads: Vec<(usize, String)> = ('a'..='z').filter_map(|c| st.borrow().menu_of_letter(&c.to_string()).map(|i| (i, c.to_string()))).collect();
    heads.sort();
    assert!(heads.len() >= 5, "the menu bar: {heads:?}");
    let alt = String::from(char::from(Key::Alt));
    let seq = win.get_menu_open_seq();
    ev(&win, &alt, true);
    ev(&win, &alt, false);
    assert_eq!(win.get_menu_open_seq(), seq, "Alt alone opened a menu");
    for (i, l) in &heads {
        alt_letter(&win, l);
        assert_eq!(win.get_menu_open_which(), *i as i32, "Alt+{l} opens menu {i}");
        esc(&win);
    }
    let items_of = |m: usize| -> Vec<String> { ('a'..='z').map(|c| c.to_string()).filter(|c| st.borrow().menu_item_of_letter(m, c).is_some()).collect() };
    let mut switched = 0;
    for (i, li) in &heads {
        let Some((j, lj)) = heads.iter().find(|(j, lj)| j != i && !items_of(*i).contains(lj)) else { continue };
        alt_letter(&win, li);
        assert_eq!(win.get_menu_open_which(), *i as i32);
        alt_letter(&win, lj);
        assert_eq!(win.get_menu_open_which(), *j as i32, "menu {i} open, Alt+{lj} opens menu {j}");
        esc(&win);
        switched += 1;
    }
    assert!(switched > 0, "no pair of menus to switch between");
    let seq = win.get_menu_open_seq();
    let (_, l0) = &heads[0];
    ev(&win, l0, true);
    ev(&win, l0, false);
    assert_eq!(win.get_menu_open_seq(), seq, "the plain letter {l0} after Alt was let go opened a menu");
}
