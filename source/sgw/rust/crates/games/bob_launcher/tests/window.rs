// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bob_launcher::app::{refresh, App, LauncherWindow};
use bob_launcher::model::State;
use slint::{ComponentHandle, Model};

#[test]
fn rows_tabs_and_underlined_letters_reach_the_window() {
    i_slint_backend_testing::init_no_event_loop();
    let x = std::env::temp_dir().join(format!("bobl_win_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    let st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, None);
    let mut a = App::new(st);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    refresh(&win, &mut a);
    assert_eq!(win.get_tabs().row_count(), 5);
    assert_eq!(win.get_rows().row_count(), 7);
    let tab = win.get_tabs().row_data(0).unwrap();
    assert_eq!((tab.pre.as_str(), tab.mn.as_str(), tab.post.as_str()), ("", "Q", "uick mission"));
    assert_eq!(win.get_pad_rings().row_count(), 1, "the focus ring is drawn");
    let _ = std::fs::remove_dir_all(&x);
}

#[test]
fn f11_and_the_window_size_row() {
    use std::cell::RefCell;
    use std::rc::Rc;
    i_slint_backend_testing::init_no_event_loop();
    let x = std::env::temp_dir().join(format!("bobl_win13_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    let st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, None);
    let app = Rc::new(RefCell::new(App::new(st)));
    app.borrow_mut().win_mode = iq_ui::winmode::WinMode::load(&format!("bob_test_{}", std::process::id()));
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    bob_launcher::app::wire(&win, &app);
    refresh(&win, &mut app.borrow_mut());
    let f11 = iq_ui::winmode::f11();
    assert!(win.invoke_key(f11.as_str().into(), false, false, false));
    assert!(win.window().is_fullscreen() && app.borrow().win_mode.is_full);
    assert!(win.invoke_key(f11.as_str().into(), false, false, false));
    assert!(!win.window().is_fullscreen());
    app.borrow_mut().st.set_screen(bob_launcher::model::Screen::Settings);
    refresh(&win, &mut app.borrow_mut());
    let rows = app.borrow().st.rows();
    let i = rows.iter().position(|r| r.id == "winsize").expect("a Window size row");
    assert_eq!(rows[i].value, "Remember last size");
    assert!(!rows.iter().any(|r| r.id == "full"));
    app.borrow_mut().st.first = 0;
    win.invoke_row_adjust(i as i32, 1);
    assert_eq!(win.window().size(), slint::PhysicalSize::new(1280, 720));
    assert_eq!(app.borrow().win_mode.size, Some((1280, 720)));
    assert!(app.borrow().st.rows().iter().any(|r| r.id == "winsize" && r.value == "1280 x 720"));
    let _ = std::fs::remove_dir_all(&x);
}

#[test]
fn the_wheel_scrolls_a_long_list_without_moving_the_cursor_or_a_value() {
    use slint::platform::WindowEvent;
    use slint::LogicalPosition;
    use std::cell::RefCell;
    use std::rc::Rc;
    i_slint_backend_testing::init_no_event_loop();
    let x = std::env::temp_dir().join(format!("bobl_win26_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    let st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, None);
    let app = Rc::new(RefCell::new(App::new(st)));
    app.borrow_mut().win_mode = iq_ui::winmode::WinMode::load(&format!("bob_test26_{}", std::process::id()));
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    bob_launcher::app::wire(&win, &app);
    app.borrow_mut().st.set_screen(bob_launcher::model::Screen::Settings);
    refresh(&win, &mut app.borrow_mut());
    let (n, shown) = (app.borrow().st.rows().len(), app.borrow().st.visible);
    assert!(n > shown, "the Settings list is longer than the window ({n} rows, {shown} shown)");
    assert_eq!((win.get_row_count(), win.get_rows_shown(), win.get_first_row()), (n as i32, shown as i32, 0), "the scroll bar's figures");
    app.borrow_mut().st.cur = bob_launcher::model::Cur::Row(0);
    refresh(&win, &mut app.borrow_mut());
    let values: Vec<String> = app.borrow().st.rows().iter().map(|r| r.value.clone()).collect();
    let lt = LogicalPosition::new(40.0 + 1120.0 * 0.44 + 20.0, 136.0 + 24.0);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: lt });
    win.window().dispatch_event(WindowEvent::PointerScrolled { position: lt, delta_x: 0.0, delta_y: -60.0 });
    {
        let a = app.borrow();
        assert_eq!(a.st.first, 3.min(n - shown), "one notch down scrolls three rows");
        assert_eq!(a.st.cur, bob_launcher::model::Cur::Row(0), "the cursor stays where it was");
        assert_eq!(a.st.rows().iter().map(|r| r.value.clone()).collect::<Vec<_>>(), values, "no value changed");
    }
    assert_eq!(win.get_first_row(), 3.min(n - shown) as i32);
    for _ in 0..10 {
        win.window().dispatch_event(WindowEvent::PointerScrolled { position: lt, delta_x: 0.0, delta_y: -60.0 });
    }
    assert_eq!(app.borrow().st.first, n - shown);
    for _ in 0..10 {
        win.window().dispatch_event(WindowEvent::PointerScrolled { position: lt, delta_x: 0.0, delta_y: 60.0 });
    }
    assert_eq!(app.borrow().st.first, 0);
    win.window().dispatch_event(WindowEvent::PointerScrolled { position: lt, delta_x: 0.0, delta_y: -600.0 });
    assert_eq!(app.borrow().st.first, n - shown);
    assert!(win.invoke_key(String::from(char::from(slint::platform::Key::DownArrow)).into(), false, false, false));
    assert_eq!(app.borrow().st.cur, bob_launcher::model::Cur::Row(1));
    let first = app.borrow().st.first;
    assert!(first <= 1 && 1 < first + shown, "the cursor's row is on show again (first {first})");
    let _ = std::fs::remove_dir_all(&x);
}
