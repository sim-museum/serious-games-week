// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::{parse_sgf_bytes, Tree};
use go_ui::{MainWindow, App, C_NEW, C_SAVE, C_LOAD};
use slint::platform::{Key, PointerEventButton, WindowEvent};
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

fn click(win: &MainWindow, col: i32, row: i32) {
    let g = win.get_grid() as f32;
    let pos = LogicalPosition::new(win.get_g_x0() + col as f32 * g, win.get_g_y0() - row as f32 * g);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: pos });
    win.window().dispatch_event(WindowEvent::PointerPressed { position: pos, button: PointerEventButton::Left });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: pos, button: PointerEventButton::Left });
}

fn key(win: &MainWindow, t: &str) {
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t.into() });
}

fn stones(win: &MainWindow) -> usize {
    win.get_stones().row_count()
}

#[test]
fn play_capture_ko_undo_branch_save() {
    hermetic_home();
    let tmp = std::env::temp_dir().join(format!("go_ui_play_{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let (win, st) = setup();
    assert_eq!(win.get_grid(), 41, "same grid as the Python board at 1600x960");

    let seq = [(1, 2), (2, 2), (0, 1), (1, 1), (1, 0), (3, 1), (10, 10), (2, 0)];
    for (c, r) in seq {
        click(&win, c, r);
    }
    assert_eq!(stones(&win), 8);
    click(&win, 2, 1);
    assert_eq!(st.borrow().game.prisoner_count(), (0, 1), "one white stone captured");
    assert_eq!(win.get_cap_w().as_str(), "1");
    assert_eq!(stones(&win), 8, "9 stones played, 1 taken off");
    let nodes_before = st.borrow().game.tree.nodes.len();
    click(&win, 1, 1);
    assert_eq!(st.borrow().game.tree.nodes.len(), nodes_before, "an illegal move adds no node");
    assert!(st.borrow().status.contains("Ko"), "status: {}", st.borrow().status);
    assert_eq!(stones(&win), 8);
    click(&win, 15, 15);
    assert_eq!(st.borrow().game.tree.depth(st.borrow().game.current).unwrap(), 10);
    click(&win, 15, 15);
    assert_eq!(st.borrow().game.tree.depth(st.borrow().game.current).unwrap(), 10);

    win.invoke_undo();
    {
        let a = st.borrow();
        assert_eq!(a.game.tree.depth(a.game.current).unwrap(), 9);
        let parent = a.game.current;
        assert_eq!(a.game.tree.node(parent).children.len(), 1);
        assert!(a.game.tree.node(a.game.tree.node(parent).children[0]).taken_back);
    }
    click(&win, 16, 16);
    {
        let a = st.borrow();
        let parent = a.game.tree.node(a.game.current).parent.unwrap();
        assert_eq!(a.game.tree.node(parent).children.len(), 2, "the taken-back move stays as a branch");
    }
    win.invoke_nav(-2);
    assert_eq!(st.borrow().game.current, Tree::ROOT);
    win.invoke_nav(2);
    assert_eq!(st.borrow().game.tree.depth(st.borrow().game.current).unwrap(), 10);
    win.set_info_tab(4);
    win.invoke_nav(-1);
    assert!(win.get_tree_rows().row_count() >= 11, "tree rows: {}", win.get_tree_rows().row_count());

    let path = tmp.join("game.sgf");
    st.borrow_mut().sgf_dir = Some(tmp.display().to_string());
    win.invoke_menu_activated(C_SAVE as i32);
    assert_eq!(win.get_dialog(), 1);
    assert!(win.get_fb_open());
    win.invoke_fb_name_edited("game.sgf".into());
    win.invoke_fb_choose();
    assert_eq!(win.get_dialog(), 0, "error: {}", win.get_fb_data().error);
    assert!(!win.get_fb_open());
    let text = std::fs::read_to_string(&path).unwrap();
    let want = st.borrow().game.tree.to_sgf().unwrap();
    assert_eq!(text, want, "the file is the crate writer's output for the tree");
    let back = parse_sgf_bytes(text.as_bytes()).unwrap();
    assert_eq!(back.to_sgf().unwrap(), text, "parse and write again is stable");
    assert_eq!(back.nodes_in_tree().len(), st.borrow().game.tree.nodes_in_tree().len());

    win.invoke_menu_activated(C_NEW as i32);
    assert_eq!(win.get_dialog(), 6, "the New Game form");
    let row = |win: &MainWindow, label: &str| {
        let rows = win.get_form_rows();
        (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().label.as_str().starts_with(label)).unwrap_or_else(|| panic!("form row {label}")) as i32
    };
    win.invoke_form_edited(row(&win, "Board size"), "9".into());
    win.invoke_form_edited(row(&win, "Handicap"), "2".into());
    win.invoke_form_edited(row(&win, "Komi"), "0.5".into());
    win.invoke_form_choice(row(&win, "Rules"), 1);
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0, "error: {}", win.get_dialog_error());
    assert_eq!((win.get_bx(), win.get_by()), (9, 9));
    assert_eq!(stones(&win), 2, "two handicap stones");
    assert_eq!(st.borrow().game.komi(), 0.5);
    assert_eq!(st.borrow().game.rules(), go::game::Rules::Name("chinese".into()));
    win.invoke_menu_activated(C_NEW as i32);
    win.invoke_form_edited(row(&win, "Komi"), "abc".into());
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 6, "a bad komi keeps the dialog open");
    assert!(win.get_dialog_error().contains("Komi"));
    win.invoke_form_button(1);

    win.invoke_menu_activated(C_LOAD as i32);
    let rows = win.get_fb_data().rows;
    let at = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().name.as_str() == "game.sgf").expect("game.sgf is listed");
    win.invoke_fb_open_row(at as i32);
    assert_eq!(win.get_dialog(), 0, "error: {}", win.get_fb_data().error);
    assert_eq!((win.get_bx(), win.get_by()), (19, 19));
    assert_eq!(st.borrow().game.tree.nodes_in_tree().len(), back.nodes_in_tree().len());
    std::fs::write(tmp.join("broken.sgf"), "this is not an sgf").unwrap();
    win.invoke_menu_activated(C_LOAD as i32);
    let rows = win.get_fb_data().rows;
    let at = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().name.as_str() == "broken.sgf").expect("broken.sgf is listed");
    win.invoke_fb_open_row(at as i32);
    assert_eq!(win.get_dialog(), 2);
    assert!(win.get_fb_data().error.starts_with("Could not read the SGF"), "{}", win.get_fb_data().error);
    win.invoke_fb_cancel();
    assert_eq!(win.get_dialog(), 0);
    assert!(!win.get_fb_open());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn analysis_aids_off_and_disabled_entries() {
    hermetic_home();
    let (win, st) = setup();
    {
        let a = st.borrow();
        assert!(!a.aids.wants_engine(), "no engine analysis until the player ticks an aid");
        assert!(a.analyzer.is_none());
    }
    assert!(win.get_aid_next() && !win.get_aid_dots() && !win.get_aid_top() && !win.get_aid_policy() && !win.get_aid_own());
    let menu: Vec<_> = (0..win.get_menu().row_count()).map(|i| win.get_menu().row_data(i).unwrap()).collect();
    for name in [go_ui::mt("menu:playersetup", ""), "Network game".into(), "Learn: lessons and problems".into(), go_ui::mt("analysis:report", ""), go_ui::mt("menu:aisettings", ""), go_ui::mt("menu:clocksettings", "")] {
        let e = menu.iter().find(|e| e.text.as_str() == name).unwrap_or_else(|| panic!("menu entry {name}"));
        assert!(e.enabled, "{name} is enabled");
    }
    assert!(menu.iter().any(|e| e.text.as_str() == "About" && e.enabled));
    win.invoke_menu_activated(go_ui::C_ABOUT as i32);
    assert_eq!(win.get_dialog(), 4);
    let t = win.get_dialog_text();
    assert!(t.contains("MIT") && t.contains("Sander Land"), "about text: {t}");
    {
        use i_slint_backend_testing::ElementHandle;
        assert!(ElementHandle::find_by_accessible_label(&win, "About Go").next().is_some(), "the About dialog");
        assert!(ElementHandle::find_by_element_type_name(&win, "AboutSlint").next().is_some(), "AboutSlint is shown");
    }
    win.invoke_dialog_cancel();
    assert_eq!(win.get_dialog(), 0);
    win.set_info_tab(3);
    win.invoke_tab_changed();
    win.invoke_board_clicked(3, 3);
    assert!(win.get_info_rows().row_count() >= 2, "advice rows");
}

#[test]
fn numpad_zoom_and_palette() {
    hermetic_home();
    let (win, _st) = setup();
    key(&win, "4");
    assert!(win.get_zoomed());
    key(&win, &String::from(char::from(Key::Escape)));
    assert!(!win.get_zoomed());
    key(&win, "k");
    assert!(!win.get_palette_open());
    let ctrl = String::from(char::from(Key::Control));
    win.window().dispatch_event(WindowEvent::KeyPressed { text: ctrl.as_str().into() });
    key(&win, "k");
    win.window().dispatch_event(WindowEvent::KeyReleased { text: ctrl.as_str().into() });
    assert!(win.get_palette_open());
    assert!(win.get_palette_rows().row_count() > 15);
}

#[test]
fn new_game_after_load_returns_to_play_mode() {
    hermetic_home();
    let (_win, st) = setup();
    let mut a = st.borrow_mut();
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/tree_game.sgf")).unwrap();
    a.load_sgf_bytes(&bytes).unwrap();
    assert_eq!(a.play_mode, 1, "a loaded game is analysed");
    a.new_game(9, "7", 0, "japanese").unwrap();
    assert_eq!(a.play_mode, 0, "a new game is played");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
