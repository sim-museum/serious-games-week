// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bob_screens::app::{refresh, App, ScreenWindow};
use bob_screens::proto::{sample, ScreenData};
use slint::{ComponentHandle, Model};

#[test]
fn each_screen_puts_its_rows_buttons_and_ring_in_the_window() {
    i_slint_backend_testing::init_no_event_loop();
    let x = std::env::temp_dir().join(format!("bobs_win_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&x);
        std::env::set_var("XDG_CONFIG_HOME", &x);
    }
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    for (n, rows, body, buttons) in [("enddayreview", 3, true, 1), ("orders", 4, false, 1), ("debrief", 9, false, 2)] {
        let mut a = App::new(-1);
        a.show(1, ScreenData::parse(n, &sample(n).unwrap()).unwrap());
        refresh(&win, &mut a);
        assert_eq!(win.get_rows().row_count(), rows, "{n}: rows (orders has a header row)");
        assert_eq!(win.get_show_body(), body, "{n}");
        assert_eq!(win.get_buttons().row_count(), buttons, "{n}");
        assert_eq!(win.get_buttons().row_data(0).unwrap().mn.as_str(), "O");
        assert_eq!(win.get_pad_rings().row_count(), 1, "{n}: the focus ring is drawn");
        assert!(!win.get_heading().is_empty() && !win.get_sub().is_empty());
    }
    let _ = std::fs::remove_dir_all(&x);
}

#[test]
fn the_directives_and_the_intercept_offer_reach_the_window_as_forms() {
    i_slint_backend_testing::init_no_event_loop();
    let x = std::env::temp_dir().join(format!("bobs_win2_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&x);
        std::env::set_var("XDG_CONFIG_HOME", &x);
    }
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    for (n, key, rows, buttons, mn, who, body) in [
        ("rafdirectives", "rafdirectives", 10, 2, "I", "Commander", false),
        ("rafdirectives", "rafdirectives_pilot", 10, 1, "O", "Pilot", false),
        ("lwdirectives", "lwdirectives", 10, 2, "I", "Commander", false),
        ("lwdirectives", "lwdirectives_pilot", 10, 1, "O", "Pilot", false),
        ("intercept", "intercept", 2, 4, "I", "Offer 1 of 2", true),
    ] {
        let mut a = App::new(-1);
        a.show(1, ScreenData::parse(n, &sample(key).unwrap()).unwrap());
        refresh(&win, &mut a);
        assert_eq!(win.get_rows().row_count(), rows, "{key}: rows");
        assert_eq!(win.get_buttons().row_count(), buttons, "{key}");
        assert_eq!(win.get_buttons().row_data(0).unwrap().mn.as_str(), mn, "{key}");
        assert!(win.get_sub().contains(who), "{key}: {}", win.get_sub());
        assert_eq!(win.get_show_body(), body, "{key}");
        assert_eq!(win.get_pad_rings().row_count(), 1, "{key}: the focus ring is drawn");
        if body {
            assert!(win.get_body().contains("large raid"), "the offer's own line is shown in full: {}", win.get_body());
            assert_eq!(win.get_body_title().as_str(), "Raid 042");
        }
    }
    let _ = std::fs::remove_dir_all(&x);
}

#[test]
fn the_slice_3_screens_reach_the_window() {
    i_slint_backend_testing::init_no_event_loop();
    let x = std::env::temp_dir().join(format!("bobs_win3_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&x);
        std::env::set_var("XDG_CONFIG_HOME", &x);
    }
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    for (n, key, rows, buttons, mn, body) in [
        ("planresults", "planresults", 5, 2, "O", false),
        ("planresults", "planresults_lw", 5, 2, "O", false),
        ("briefing", "briefing", 3, 3, "F", true),
        ("campdebrief", "campdebrief", 10, 1, "O", false),
    ] {
        let mut a = App::new(-1);
        a.show(1, ScreenData::parse(n, &sample(key).unwrap()).unwrap());
        refresh(&win, &mut a);
        assert_eq!(win.get_rows().row_count(), rows, "{key}: rows");
        assert_eq!(win.get_buttons().row_count(), buttons, "{key}");
        assert_eq!(win.get_buttons().row_data(0).unwrap().mn.as_str(), mn, "{key}");
        assert_eq!(win.get_show_body(), body, "{key}");
        assert_eq!(win.get_pad_rings().row_count(), 1, "{key}: the focus ring is drawn");
        let cx = win.get_col_x();
        let w = win.get_list_w();
        let xs: Vec<f32> = (0..5).map(|i| cx.row_data(i).unwrap()).collect();
        if key.starts_with("planresults") {
            let n = if key.ends_with("lw") { 4 } else { 2 };
            assert!(xs[..n].windows(2).all(|p| p[0] < p[1]), "{key}: {xs:?}");
            if n < 5 {
                assert!(xs[n] >= w, "{key}: the end marker {xs:?} is past the list width {w}");
            }
        }
        if key == "planresults" {
            let mut d = sample("planresults").unwrap();
            d["rows"] = serde_json::json!([]);
            d["note"] = serde_json::json!("Nothing to launch.");
            let mut e = App::new(-1);
            e.show(1, ScreenData::parse("planresults", &d).unwrap());
            refresh(&win, &mut e);
            assert_eq!(win.get_rows().row_count(), 1);
            assert_eq!(win.get_rows().row_data(0).unwrap().a.as_str(), "Nothing to launch.");
            refresh(&win, &mut a);
        }
        if key == "briefing" {
            assert!(win.get_body().contains("your seat") && win.get_body().contains("Target: Raid 042"), "{}", win.get_body());
            assert!(win.get_keys_hint().contains("seat"));
        }
    }
    let _ = std::fs::remove_dir_all(&x);
}

#[test]
fn f11_puts_the_screen_full_screen_and_back() {
    use std::cell::RefCell;
    use std::rc::Rc;
    i_slint_backend_testing::init_no_event_loop();
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    let app = Rc::new(RefCell::new(App::new(-1)));
    bob_screens::app::wire(&win, &app);
    let f11 = iq_ui::winmode::f11();
    assert!(win.invoke_key(f11.as_str().into(), false, false, false));
    assert!(win.window().is_fullscreen());
    assert!(win.invoke_key(f11.as_str().into(), false, false, false));
    assert!(!win.window().is_fullscreen());
    assert!(!win.invoke_key(f11.as_str().into(), true, false, false), "Ctrl+F11 is not the key");
}

#[test]
fn the_campaign_debrief_scrolls_with_the_wheel() {
    use slint::platform::WindowEvent;
    use slint::LogicalPosition;
    use std::cell::RefCell;
    use std::rc::Rc;
    i_slint_backend_testing::init_no_event_loop();
    let x = std::env::temp_dir().join(format!("bobs_win26_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    unsafe {
        std::env::set_var("HOME", &x);
        std::env::set_var("XDG_CONFIG_HOME", &x);
    }
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    let app = Rc::new(RefCell::new(App::new(-1)));
    app.borrow_mut().show(1, ScreenData::parse("campdebrief", &sample("campdebrief").unwrap()).unwrap());
    bob_screens::app::wire(&win, &app);
    refresh(&win, &mut app.borrow_mut());
    let (n, shown) = (win.get_row_count(), win.get_rows_shown());
    assert!(n > shown && shown > 0, "{n} rows, {shown} shown: the scroll bar shows");
    assert!(win.get_bar_h() > 0.0);
    assert!(win.get_info().starts_with("OK goes back to the map"), "{}", win.get_info());
    let first_label = |w: &ScreenWindow| w.get_rows().row_data(0).unwrap().a.to_string();
    assert_eq!(first_label(&win), "Squadron");
    let p = LogicalPosition::new(300.0, 132.0);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
    win.window().dispatch_event(WindowEvent::PointerScrolled { position: p, delta_x: 0.0, delta_y: -60.0 });
    assert_eq!(win.get_first_row(), 3.min(n - shown), "one notch down: three rows");
    assert_ne!(first_label(&win), "Squadron");
    {
        let a = app.borrow();
        let st = a.st.as_ref().unwrap();
        assert_eq!(st.cur, bob_screens::model::Cur::Btn(0), "the cursor stays on OK");
        assert_eq!(st.outcome, None, "nothing was answered");
    }
    for _ in 0..10 {
        win.window().dispatch_event(WindowEvent::PointerScrolled { position: p, delta_x: 0.0, delta_y: -60.0 });
    }
    assert_eq!(win.get_first_row(), n - shown, "the end stops it");
    let rows: Vec<(String, String)> = (0..win.get_rows().row_count()).map(|i| { let r = win.get_rows().row_data(i).unwrap(); (r.a.to_string(), r.b.to_string()) }).collect();
    assert!(rows.contains(&("Remarks".into(), "Canopy disintegrated.".into())), "{rows:?}");
    for _ in 0..10 {
        win.window().dispatch_event(WindowEvent::PointerScrolled { position: p, delta_x: 0.0, delta_y: 60.0 });
    }
    assert_eq!(win.get_first_row(), 0);
    let _ = std::fs::remove_dir_all(&x);
}
