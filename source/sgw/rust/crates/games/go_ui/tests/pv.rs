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
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/report_game.sgf")).unwrap();
    {
        let mut a = st.borrow_mut();
        a.load_sgf_bytes(&bytes).unwrap();
        a.nav(-2);
        a.nav(5);
        for _ in 0..55 {
            a.nav(1);
        }
        a.aids.top = true;
    }
    go_ui::refresh(&win, &st);
    (win, st)
}

fn at(win: &MainWindow, col: i32, row: i32) -> LogicalPosition {
    let g = win.get_grid() as f32;
    LogicalPosition::new(win.get_g_x0() + col as f32 * g, win.get_g_y0() - row as f32 * g)
}

fn hover(win: &MainWindow, col: i32, row: i32) {
    let p = at(win, col, row);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(p.x - 3.0, p.y) });
    win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
}

#[test]
fn hover_shows_the_variation_and_leaving_drops_it() {
    hermetic_home();
    let (win, st) = setup();
    assert_eq!(win.get_pvs().row_count(), 0);
    let h = win.get_hints().row_data(0).expect("a top move");
    hover(&win, h.x, h.y);
    let pv = win.get_pvs();
    assert!(pv.row_count() >= 1, "the first move of the variation shows at once");
    let first = pv.row_data(0).unwrap();
    assert_eq!((first.x, first.y), (h.x, h.y));
    assert_eq!(first.num.as_str(), "1");
    {
        let mut a = st.borrow_mut();
        a.wheel(-60.0);
        a.wheel(-60.0);
    }
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_pvs().row_count(), 3, "two notches toward the player show moves 1 to 3");
    st.borrow_mut().wheel(60.0);
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_pvs().row_count(), 2);
    win.window().dispatch_event(WindowEvent::PointerExited);
    assert_eq!(win.get_pvs().row_count(), 0, "leaving the board drops the variation");
}

#[test]
fn middle_click_plays_the_variation_up_to_the_wheel_index() {
    hermetic_home();
    let (win, st) = setup();
    let h = win.get_hints().row_data(0).unwrap();
    hover(&win, h.x, h.y);
    {
        let mut a = st.borrow_mut();
        a.wheel(-60.0);
        let cur = a.game.current;
        let pic = a.pv_picture().unwrap();
        assert_eq!(pic.stones.len(), 2);
        drop(a);
        let p = at(&win, h.x, h.y);
        win.window().dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Middle });
        win.window().dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Middle });
        let a = st.borrow();
        let t = &a.game.tree;
        let first = t.node(cur).children.iter().find(|&&c| t.single_move(c).unwrap().unwrap().coords == pic.stones[0].coords).copied();
        let c = first.expect("the variation's first move is a child of the position");
        let second = t.node(c).children.iter().any(|&c2| t.single_move(c2).unwrap().unwrap().coords == pic.stones[1].coords);
        assert!(second, "and its second move follows it");
        assert!(a.pv.is_some(), "the middle button keeps the variation");
    }
    let p = at(&win, h.x, h.y);
    win.window().dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
    assert!(st.borrow().pv.is_none());
}

#[test]
fn switched_off_by_the_setting_and_wheel_navigates_without_a_variation() {
    hermetic_home();
    let (win, st) = setup();
    st.borrow_mut().cfg.set("general/anim_pv_moves", serde_json::json!(0));
    let h = win.get_hints().row_data(0).unwrap();
    hover(&win, h.x, h.y);
    assert_eq!(win.get_pvs().row_count(), 0, "anim_pv_moves 0 switches the preview off");
    let cur = st.borrow().game.current;
    st.borrow_mut().wheel(60.0);
    assert_ne!(st.borrow().game.current, cur, "the wheel steps through the game");
}

#[test]
fn wheel_over_the_text_panels_steps_through_the_game() {
    hermetic_home();
    let (win, st) = setup();
    let depth = |st: &Rc<RefCell<App>>| st.borrow().game.tree.depth(st.borrow().game.current).unwrap();
    let d0 = depth(&st);
    for y in [330.0f32, 480.0, 800.0] {
        let pos = LogicalPosition::new(win.get_panel_x() + win.get_panel_w() / 2.0, y);
        win.window().dispatch_event(WindowEvent::PointerMoved { position: pos });
        win.window().dispatch_event(WindowEvent::PointerScrolled { position: pos, delta_x: 0.0, delta_y: 60.0 });
    }
    assert_eq!(depth(&st), d0 - 3, "three notches over the panels went back three moves");
}

#[test]
fn insert_mode_inserts_moves_and_copies_the_old_line_behind_them() {
    hermetic_home();
    let (win, st) = setup();
    let depth = |st: &Rc<RefCell<App>>| st.borrow().game.tree.depth(st.borrow().game.current).unwrap();
    let total = |st: &Rc<RefCell<App>>| st.borrow().game.tree.nodes.len();
    let d0 = depth(&st);
    assert!(!win.get_insert_mode());
    win.invoke_menu_activated(go_ui::C_INSERT as i32);
    assert!(win.get_insert_mode(), "the board is tinted while inserting");
    assert!(st.borrow().status.contains("insert"), "{}", st.borrow().status);
    st.borrow_mut().nav(-3);
    assert!(st.borrow().status_bad, "{}", st.borrow().status);
    assert_eq!(depth(&st), d0);
    let free: Vec<(i32, i32)> = {
        let a = st.borrow();
        let mut v = vec![];
        for y in 0..19 {
            for x in 0..19 {
                if a.game.board[y as usize][x as usize] < 0 {
                    v.push((x, y));
                }
            }
        }
        v
    };
    for &(x, y) in free.iter().take(2) {
        assert!(st.borrow_mut().play_at(x, y));
    }
    assert_eq!(depth(&st), d0 + 2);
    st.borrow_mut().nav(-1);
    assert_eq!(depth(&st), d0 + 1, "Left deletes the last inserted node");
    let before = total(&st);
    win.invoke_menu_activated(go_ui::C_INSERT as i32);
    assert!(!win.get_insert_mode());
    assert!(total(&st) > before, "the rest of the old line was copied behind the inserted move: {}", st.borrow().status);
    assert!(st.borrow().status.contains("copied"), "{}", st.borrow().status);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
