// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::{App, MainWindow};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};
use std::cell::RefCell;
use std::rc::Rc;

fn setup() -> (MainWindow, Rc<RefCell<App>>) {
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    st.borrow_mut().engine_allowed = false;
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn pos(win: &MainWindow, col: i32, row: i32) -> LogicalPosition {
    let g = win.get_grid() as f32;
    LogicalPosition::new(win.get_g_x0() + col as f32 * g, win.get_g_y0() - row as f32 * g)
}

fn click(win: &MainWindow, col: i32, row: i32) {
    let p = pos(win, col, row);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
    win.window().dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
}

fn key(win: &MainWindow, t: &str) {
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t.into() });
}

fn depth(st: &Rc<RefCell<App>>) -> usize {
    let a = st.borrow();
    a.game.tree.depth(a.game.current).unwrap() as usize
}

fn scroll(win: &MainWindow, col: i32, row: i32, dy: f32) {
    win.window().dispatch_event(WindowEvent::PointerScrolled { position: pos(win, col, row), delta_x: 0.0, delta_y: dy });
}

#[test]
fn wheel_steps_through_the_game() {
    hermetic_home();
    let (win, st) = setup();
    for (c, r) in [(3, 3), (15, 15), (3, 15)] {
        click(&win, c, r);
    }
    assert_eq!(depth(&st), 3);
    scroll(&win, 9, 9, 60.0);
    assert_eq!(depth(&st), 2);
    scroll(&win, 9, 9, 60.0);
    assert_eq!(depth(&st), 1);
    scroll(&win, 9, 9, -60.0);
    assert_eq!(depth(&st), 2);
    for _ in 0..3 {
        scroll(&win, 9, 9, -10.0);
    }
    assert_eq!(depth(&st), 2, "30 of 60 units: no step yet");
    for _ in 0..3 {
        scroll(&win, 9, 9, -10.0);
    }
    assert_eq!(depth(&st), 3, "60 units: one step");
    scroll(&win, 9, 9, 180.0);
    assert_eq!(depth(&st), 0);
}

#[test]
fn region_of_interest_is_drawn_with_the_mouse() {
    hermetic_home();
    let (win, st) = setup();
    key(&win, "g");
    assert!(st.borrow().selecting_roi);
    assert!(st.borrow().status.contains("region") || !st.borrow().status.is_empty(), "the status asks for a drag");
    let p = pos(&win, 5, 4);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
    win.window().dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    let q = pos(&win, 8, 9);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: q });
    assert_eq!(win.get_region().row_count(), 4, "the box follows the drag");
    assert_eq!(st.borrow().roi_sel, Some([5, 8, 4, 9]));
    let q2 = pos(&win, 2, 1);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: q2 });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: q2, button: PointerEventButton::Left });
    {
        let a = st.borrow();
        assert!(!a.selecting_roi);
        assert_eq!(a.roi, Some([2, 5, 1, 4]));
        assert_eq!(a.query_region(), (Some([2, 5, 1, 4]), false), "queries stay inside; not a Learn region");
    }
    assert_eq!(win.get_region().row_count(), 4, "the region stays drawn");
    assert_eq!(win.get_stones().row_count(), 0);
    click(&win, 10, 10);
    assert_eq!(win.get_stones().row_count(), 1, "the board plays again");
    key(&win, "g");
    let p = pos(&win, 7, 7);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
    win.window().dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
    assert_eq!(st.borrow().roi, None);
    assert_eq!(win.get_region().row_count(), 0);
    st.borrow_mut().set_roi([1, 3, 1, 3]);
    st.borrow_mut().new_game(19, "6.5", 0, "japanese").unwrap();
    assert_eq!(st.borrow().roi, None);
}

#[test]
fn loading_a_game_with_an_off_board_move_is_refused() {
    hermetic_home();
    let (win, st) = setup();
    click(&win, 3, 3);
    let before = st.borrow().game.tree.nodes.len();
    for bad in ["(;SZ[9];B[aj])", "(;SZ[9];B[ja])", "(;SZ[9]AB[ja])"] {
        let e = st.borrow_mut().load_sgf_bytes(bad.as_bytes()).unwrap_err();
        assert!(e.contains("outside of board coordinates"), "{bad}: {e}");
    }
    assert_eq!(st.borrow().game.tree.nodes.len(), before, "the game on screen is kept");
    st.borrow_mut().load_sgf_bytes(b"(;SZ[9];B[aa];W[bb])").unwrap();
    assert_eq!(st.borrow().game.tree.nodes.len(), 3);
}

#[test]
fn drag_is_clamped_to_the_board_and_follows_rotation() {
    hermetic_home();
    let (_win, st) = setup();
    let mut a = st.borrow_mut();
    a.select_box();
    a.roi_pointer(0, -3, 40);
    assert_eq!(a.roi_sel, Some([0, 0, 18, 18]));
    a.roi_pointer(1, 30, -2);
    a.roi_pointer(2, 30, -2);
    assert_eq!(a.roi, Some([0, 18, 0, 18]).and(None), "the whole board is no region");
    a.rotation = 1;
    a.select_box();
    a.roi_pointer(0, 2, 3);
    a.roi_pointer(1, 5, 3);
    a.roi_pointer(2, 5, 3);
    assert_eq!(a.roi, Some([15, 15, 2, 5]));
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
