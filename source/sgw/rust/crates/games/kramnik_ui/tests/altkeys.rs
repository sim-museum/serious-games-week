// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use kramnik_ui::{App, MainWindow, refresh};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

fn window() -> (MainWindow, Rc<RefCell<App>>) {
    let h = std::env::temp_dir().join(format!("kramnik_ui_altkeys_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let d = std::env::temp_dir().join(format!("kramnik_ui_altkeys_data_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        st.borrow_mut().set_data_dir(&d);
    }
    refresh(&win, &st);
    (win, st)
}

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
    let (win, st) = window();
    let bar = st.borrow().menu_bar();
    let heads: Vec<(usize, String)> = bar
        .iter()
        .filter(|t| t.submenu.is_some())
        .enumerate()
        .map(|(i, t)| (i, iq_common::palette::mnemonic_parts(&t.text).1.to_lowercase()))
        .collect();
    assert!(heads.len() >= 5, "the menu bar: {heads:?}");
    let alt = String::from(char::from(Key::Alt));
    let seq = win.get_menu_open_seq();
    ev(&win, &alt, true);
    ev(&win, &alt, false);
    assert_eq!(win.get_menu_open_seq(), seq, "Alt alone opened a menu");
    assert!(!win.get_palette_open(), "Alt alone opened the palette");
    for (i, l) in &heads {
        for t in [l.clone(), l.to_uppercase()] {
            let seq = win.get_menu_open_seq();
            alt_letter(&win, &t);
            assert_eq!(win.get_menu_open_which(), *i as i32, "Alt+{t} opens menu {i}");
            assert!(win.get_menu_open_seq() > seq, "Alt+{t} opened it");
            esc(&win);
        }
    }
    let items_of = |m: usize| -> Vec<String> {
        let b = st.borrow().menu_bar();
        let top = b.iter().filter(|t| t.submenu.is_some()).nth(m).unwrap().submenu.clone().unwrap();
        top.iter().filter(|n| !n.separator).map(|n| iq_common::palette::mnemonic_parts(&n.text).1.to_lowercase()).collect()
    };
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

#[test]
fn alt_letters_open_no_menu_behind_the_palette() {
    let (win, st) = window();
    let l = {
        let b = st.borrow().menu_bar();
        let t = b.iter().find(|t| t.submenu.is_some()).unwrap().clone();
        iq_common::palette::mnemonic_parts(&t.text).1.to_lowercase()
    };
    win.window().dispatch_event(WindowEvent::KeyPressed { text: String::from(char::from(Key::Control)).into() });
    ev(&win, "k", true);
    ev(&win, "k", false);
    win.window().dispatch_event(WindowEvent::KeyReleased { text: String::from(char::from(Key::Control)).into() });
    refresh(&win, &st);
    assert!(win.get_palette_open(), "Ctrl+K opened the palette");
    let seq = win.get_menu_open_seq();
    alt_letter(&win, &l);
    assert_eq!(win.get_menu_open_seq(), seq, "Alt+{l} opened a menu behind the palette");
}
