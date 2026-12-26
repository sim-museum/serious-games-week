// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Tree;
use go_ui::tree_view::{layout, MARGIN};
use go_ui::{App, MainWindow, C_TREE};
use slint::{ComponentHandle, LogicalSize, Model};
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
    (win, st)
}

fn load(st: &Rc<RefCell<App>>) {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/tree_game.sgf")).unwrap();
    st.borrow_mut().load_sgf_bytes(&bytes).unwrap();
}

#[test]
fn layout_puts_variations_to_the_right() {
    hermetic_home();
    let (_win, st) = setup();
    load(&st);
    let a = st.borrow();
    let t = &a.game.tree;
    let lay = layout(t, Tree::ROOT);
    assert_eq!(lay.place[&Tree::ROOT], (0, 0));
    let mut n = Tree::ROOT;
    let mut rows = 0;
    while let Some(&c) = t.ordered_children(n).first() {
        assert_eq!(lay.place[&c], (0, rows + 1), "main line node {rows}");
        n = c;
        rows += 1;
    }
    assert!(rows >= 90);
    let branch_rows: Vec<i32> = lay.place.values().filter(|p| p.0 >= 1).map(|p| p.1).collect();
    assert!(branch_rows.contains(&30) && branch_rows.contains(&55), "{branch_rows:?}");
    assert!(lay.place.values().all(|&(c, _)| c <= 2));
    assert_eq!(lay.place.len(), go_ui::tree_view::reachable(t), "all nodes of the tree are in the layout");
}

#[test]
fn window_shows_the_column_and_clicks_go_there() {
    hermetic_home();
    let (win, st) = setup();
    load(&st);
    assert!(!win.get_tree_on());
    let left_before = win.get_left_w();
    win.invoke_menu_activated(C_TREE as i32);
    assert!(win.get_tree_on(), "the menu entry turns the column on");
    assert_eq!(win.get_play_mode(), 1, "in Analysis mode");
    assert!(win.get_left_w() < left_before + 1.0, "the column takes room");
    let n_nodes = win.get_tnodes().row_count();
    let reachable = go_ui::tree_view::reachable(&st.borrow().game.tree);
    assert_eq!(n_nodes, reachable);
    let ring: Vec<_> = win.get_tnodes().iter().filter(|n| n.ring).collect();
    assert_eq!(ring.len(), 1);
    assert_eq!(ring[0].id as usize, st.borrow().game.current);
    let target = st.borrow().game.tree.ordered_children(Tree::ROOT)[0];
    let tx = win.get_tnodes().iter().find(|n| n.id as usize == target).unwrap();
    assert!((tx.x - (MARGIN + 0.5 * win.get_tree_grid())).abs() < 0.01, "main line in the first column");
    win.invoke_tree_clicked(target as i32);
    assert_eq!(st.borrow().game.current, target);
    win.invoke_menu_activated(C_TREE as i32);
    assert!(!win.get_tree_on());
}

#[test]
fn branch_menu_actions() {
    hermetic_home();
    let (win, st) = setup();
    load(&st);
    let (parent, var) = {
        let a = st.borrow();
        let t = &a.game.tree;
        let mut n = Tree::ROOT;
        for _ in 0..29 {
            n = t.ordered_children(n)[0];
        }
        let kids = t.ordered_children(n);
        assert_eq!(kids.len(), 2, "a variation starts at move 30");
        (n, kids[1])
    };
    win.invoke_tree_context(var as i32);
    assert!(st.borrow_mut().form_open().is_some(), "right click opens the branch menu");
    win.invoke_form_action(8);
    {
        let a = st.borrow();
        assert_eq!(a.game.tree.node(parent).children[0], var, "now the main line");
        assert_eq!(a.game.current, var);
    }
    win.invoke_tree_context(var as i32);
    win.invoke_form_action(16);
    {
        let a = st.borrow();
        assert!(!a.game.tree.node(parent).children.contains(&var));
        assert_eq!(a.game.current, parent);
    }
    let deep = {
        let a = st.borrow();
        let t = &a.game.tree;
        let mut n = parent;
        for _ in 0..3 {
            n = t.ordered_children(n)[0];
        }
        n
    };
    win.invoke_tree_context(deep as i32);
    win.invoke_form_action(24);
    let a = st.borrow();
    assert_eq!(a.game.tree.node(parent).children.len(), 1);
    assert_eq!(a.game.current, deep);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
