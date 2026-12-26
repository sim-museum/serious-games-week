// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use iq_common::zoom::{Rect, fit};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, SharedString};

fn click(win: &iq_ui::ZoomDemo, x: f32, y: f32) {
    let w = win.window();
    let position = LogicalPosition::new(x, y);
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

fn key(win: &iq_ui::ZoomDemo, text: &str) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn on_screen(src: Rect, sx: f32, sy: f32) -> (f32, f32) {
    let (k, ox, oy) = fit(src, 1000.0, 700.0, 44.0);
    (ox as f32 + k as f32 * (sx - src.x as f32), oy as f32 + k as f32 * (sy - src.y as f32))
}

#[test]
fn clicks_on_the_magnified_view_reach_the_real_element() {
    i_slint_backend_testing::init_no_event_loop();
    let win = iq_ui::ZoomDemo::new().unwrap();
    win.window().set_size(LogicalSize::new(1000.0, 700.0));
    let _state = iq_ui::demo::wire(&win);
    win.show().unwrap();

    let a = Rc::new(Cell::new(0));
    let b = Rc::new(Cell::new(0));
    let sq = Rc::new(RefCell::new(Vec::new()));
    {
        let a = a.clone();
        win.on_clicked_a(move || a.set(a.get() + 1));
        let b = b.clone();
        win.on_clicked_b(move || b.set(b.get() + 1));
        let sq = sq.clone();
        win.on_board_clicked(move |f, r| sq.borrow_mut().push((f, r)));
    }

    click(&win, 320.0, 80.0);
    click(&win, 600.0, 80.0);
    assert_eq!((a.get(), b.get()), (1, 1), "unzoomed clicks");

    key(&win, "7");
    assert!(win.get_zoomed(), "numpad 7 should zoom");
    let src = Rect::new(win.get_src_x() as i32, win.get_src_y() as i32, win.get_src_w() as i32, win.get_src_h() as i32);
    assert_eq!(src, Rect::new(20, 20, 470, 250));
    assert!(win.get_caption().starts_with("Zoom: numpad 7"));

    let (zx, zy) = on_screen(src, 320.0, 80.0);
    assert!(zx > 400.0 && zy > 100.0, "button is magnified: {zx},{zy}");
    click(&win, zx, zy);
    assert_eq!((a.get(), b.get()), (2, 1), "zoomed click on Button A");

    click(&win, 320.0, 80.0);
    assert_eq!((a.get(), b.get()), (2, 1), "unzoomed position must not hit the button");

    click(&win, 990.0, 80.0);
    assert_eq!((a.get(), b.get()), (2, 1));

    key(&win, &String::from(char::from(slint::platform::Key::Escape)));
    assert!(!win.get_zoomed(), "Esc should restore");
    click(&win, 320.0, 80.0);
    assert_eq!(a.get(), 3, "normal again");

    key(&win, "2");
    assert!(win.get_zoomed());
    let src = Rect::new(win.get_src_x() as i32, win.get_src_y() as i32, win.get_src_w() as i32, win.get_src_h() as i32);
    assert_eq!(src, Rect::new(300, 290, 400, 400));
    let (zx, zy) = on_screen(src, 300.0 + 3.0 * 50.0 + 25.0, 290.0 + 4.0 * 50.0 + 25.0);
    click(&win, zx, zy);
    assert_eq!(*sq.borrow(), vec![(3, 4)], "zoomed click on board square");

    key(&win, "2");
    assert!(!win.get_zoomed());

    click(&win, 20.0 + 20.0 + 10.0, 20.0 + 40.0 + 10.0);
    assert!(win.get_typing(), "text field focused");
    key(&win, "7");
    assert!(!win.get_zoomed(), "digit typed into a field must not zoom");
}
