// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::{Colour, Tree};
use go_ui::{App, MainWindow};
use slint::platform::Key;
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

fn sp(k: Key) -> String {
    String::from(char::from(k))
}

fn key(win: &MainWindow, t: &str, ctrl: bool, shift: bool) {
    win.invoke_key(t.into(), ctrl, false, shift, false, false, false);
}

fn plain(win: &MainWindow, t: &str) {
    key(win, t, false, false);
}

fn cur(st: &Rc<RefCell<App>>) -> usize {
    st.borrow().game.current
}

fn depth(st: &Rc<RefCell<App>>) -> usize {
    let a = st.borrow();
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

fn goto(st: &Rc<RefCell<App>>, n: usize) {
    st.borrow_mut().goto(n);
}

fn main_node(st: &Rc<RefCell<App>>, d: usize) -> usize {
    let a = st.borrow();
    let mut n = Tree::ROOT;
    for _ in 0..d {
        n = a.game.tree.ordered_children(n)[0];
    }
    n
}

fn line_len(st: &Rc<RefCell<App>>) -> usize {
    let a = st.borrow();
    let mut n = Tree::ROOT;
    let mut d = 0;
    while let Some(&c) = a.game.tree.ordered_children(n).first() {
        n = c;
        d += 1;
    }
    d
}

#[test]
fn steps_and_jumps() {
    hermetic_home();
    let (win, st) = setup();
    load(&st);
    let end = line_len(&st);
    assert!(end > 40);
    key(&win, &sp(Key::LeftArrow), true, false);
    assert_eq!(depth(&st), 0, "Ctrl+Left: start");
    plain(&win, &sp(Key::RightArrow));
    assert_eq!(depth(&st), 1);
    key(&win, &sp(Key::RightArrow), false, true);
    assert_eq!(depth(&st), 11, "Shift+Right: ten moves");
    key(&win, &sp(Key::LeftArrow), false, true);
    assert_eq!(depth(&st), 1, "Shift+Left: ten back");
    key(&win, &sp(Key::RightArrow), true, false);
    assert_eq!(depth(&st), end, "Ctrl+Right: end");
    plain(&win, &sp(Key::Home));
    assert_eq!(depth(&st), 0, "Home");
    plain(&win, &sp(Key::End));
    assert_eq!(depth(&st), end, "End");
    plain(&win, "z");
    assert_eq!(depth(&st), end - 1, "Z: previous");
    plain(&win, "x");
    assert_eq!(depth(&st), end, "X: next");
    key(&win, "Z", false, true);
    assert_eq!(depth(&st), end - 10, "Shift+Z: ten back");
    win.invoke_key("x".into(), false, false, false, false, false, true);
    assert_eq!(depth(&st), end - 10);
}

#[test]
fn pass_and_enter() {
    hermetic_home();
    let (win, st) = setup();
    {
        let mut a = st.borrow_mut();
        a.new_game(9, "7", 0, "japanese").unwrap();
    }
    plain(&win, "p");
    {
        let a = st.borrow();
        assert_eq!(a.game.tree.nodes_from_root(a.game.current).len(), 2);
        assert!(a.game.tree.single_move(a.game.current).unwrap().unwrap().is_pass(), "P passes");
    }
    plain(&win, "\n");
    assert_eq!(depth(&st), 1);
    assert!(st.borrow_mut().form_open().is_none());
    assert!(!st.borrow().ai_thinking());
}

#[test]
fn enter_asks_the_ai_for_a_move() {
    hermetic_home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
    }
    let data = std::env::temp_dir().join(format!("go_ui_keys_{}", std::process::id()));
    std::fs::create_dir_all(&data).unwrap();
    unsafe {
        std::env::set_var("GO_DATA_DIR", &data);
    }
    if let Err(e) = go_ui::engine::discover(false) {
        eprintln!("SKIP enter_asks_the_ai_for_a_move: {e}");
        return;
    }
    let (win, st) = setup();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = true;
        a.use_py_config = false;
        a.visits = 12;
        a.new_game(9, "7", 0, "japanese").unwrap();
    }
    plain(&win, "\n");
    assert!(st.borrow().ai_thinking(), "Enter starts an AI move for the human side");
    let t0 = std::time::Instant::now();
    while depth(&st) == 0 && t0.elapsed() < std::time::Duration::from_secs(60) {
        go_ui::tick(&win, &st);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert_eq!(depth(&st), 1, "the AI move is on the board");
    st.borrow_mut().stop_analysis();
}

#[test]
fn branches() {
    hermetic_home();
    let (win, st) = setup();
    load(&st);
    let parent = main_node(&st, 29);
    let kids = st.borrow().game.tree.ordered_children(parent);
    assert_eq!(kids.len(), 2);
    goto(&st, kids[0]);
    plain(&win, &sp(Key::DownArrow));
    assert_eq!(cur(&st), kids[1], "Down: the branch below");
    plain(&win, &sp(Key::UpArrow));
    assert_eq!(cur(&st), kids[0], "Up: the branch above");
    goto(&st, kids[1]);
    plain(&win, &sp(Key::RightArrow));
    plain(&win, &sp(Key::RightArrow));
    let inner = cur(&st);
    let bp = st.borrow().game.tree.node(inner).parent.unwrap();
    assert_ne!(bp, parent);
    goto(&st, bp);
    {
        let mut a = st.borrow_mut();
        let used: Vec<_> = a.game.stones().iter().filter_map(|m| m.coords).collect();
        let pt = (0..19).flat_map(|x| (0..19).map(move |y| (x, y))).find(|p| !used.contains(p)).unwrap();
        let mv = go::sgf::Move::new(Some(pt), a.game.tree.player(inner));
        a.game.play(mv, false).unwrap();
    }
    let tip = cur(&st);
    assert_ne!(tip, inner);
    plain(&win, "b");
    assert_eq!(cur(&st), bp, "B: back to the branch point");
    goto(&st, tip);
    key(&win, "B", false, true);
    assert_eq!(cur(&st), parent, "Shift+B: back to where the line left the main branch");
}

fn set_score(a: &mut App, n: usize, s: f64) {
    let root = serde_json::json!({"winrate": 0.5, "scoreLead": s, "visits": 10});
    a.game.tree.nodes[n].analysis.root = Some(root.as_object().unwrap().clone());
}

#[test]
fn mistakes_and_reset() {
    hermetic_home();
    let (win, st) = setup();
    load(&st);
    let (small, big) = (6, 12);
    {
        let mut a = st.borrow_mut();
        let end = 20;
        let mut n = Tree::ROOT;
        let mut score = 0.0;
        set_score(&mut a, n, score);
        for d in 1..=end {
            n = a.game.tree.ordered_children(n)[0];
            let sign = if a.game.tree.player(n) == Colour::B { 1.0 } else { -1.0 };
            if d == small {
                score -= 2.0 * sign;
            }
            if d == big {
                score -= 5.0 * sign;
            }
            set_score(&mut a, n, score);
        }
    }
    let before_big = main_node(&st, big - 1);
    goto(&st, Tree::ROOT);
    plain(&win, "n");
    assert_eq!(cur(&st), before_big, "N: the move before the first mistake of 3 points or more");
    goto(&st, main_node(&st, 20));
    key(&win, "N", false, true);
    assert_eq!(cur(&st), before_big, "Shift+N");
    assert!(st.borrow().game.tree.analysis_exists(cur(&st)));
    key(&win, "h", true, false);
    assert!(!st.borrow().game.tree.analysis_exists(cur(&st)), "Ctrl+H reset the analysis");
}

#[test]
fn overlay_toggles_popups_and_clock() {
    hermetic_home();
    let (win, st) = setup();
    load(&st);
    let a0 = {
        let a = st.borrow();
        (a.aids.next, a.aids.dots, a.aids.top, a.aids.policy, a.aids.own, a.aids.nums, a.aids.coords)
    };
    for k in ["q", "w", "e", "r", "t", "m", "k"] {
        plain(&win, k);
    }
    {
        let a = st.borrow();
        assert_eq!((a.aids.next, a.aids.dots, a.aids.top, a.aids.policy, a.aids.own, a.aids.nums, a.aids.coords), (!a0.0, !a0.1, !a0.2, !a0.3, !a0.4, !a0.5, !a0.6));
    }
    win.invoke_key("q".into(), false, false, false, false, false, true);
    assert_eq!(st.borrow().aids.next, !a0.0);
    assert!(!win.get_zoomed(), "a typed letter does not zoom");
    let keys: Vec<String> = win.get_menu().iter().map(|e| e.key.to_string()).collect();
    for k in ["Q", "W", "E", "R", "T", "M", "K", "F2", "F3", "F10", "Ctrl+H", "P"] {
        assert!(keys.iter().any(|x| x == k), "menu key column lacks {k}: {keys:?}");
    }

    for k in [Key::F2, Key::F3, Key::F10] {
        assert!(st.borrow_mut().form_open().is_none());
        plain(&win, &sp(k));
        assert!(st.borrow_mut().form_open().is_some(), "{k:?} opens a popup (dialog {} title {:?} pal {} lobby {} zoomed {} menu {})", win.get_dialog(), win.get_form_title(), win.get_palette_open(), win.get_lobby_open(), win.get_zoomed(), win.get_menu_open());
        win.invoke_dialog_cancel();
        win.set_form_title("".into());
        go_ui::refresh(&win, &st);
        assert!(st.borrow_mut().form_open().is_none());
    }

    let p = st.borrow().timer.paused;
    plain(&win, &sp(Key::Pause));
    assert_eq!(st.borrow().timer.paused, !p, "Pause toggles the clock");
    let top = st.borrow().aids.top;
    let pond = st.borrow().pondering;
    key(&win, " ", false, true);
    assert_eq!(st.borrow().pondering, !pond);
    assert_eq!(st.borrow().aids.top, top, "Shift+Space leaves the hints alone");
    key(&win, " ", false, true);
    assert_eq!(st.borrow().pondering, pond);
    st.borrow_mut().aids.top = false;
    plain(&win, " ");
    assert!(st.borrow().pondering && st.borrow().aids.top, "Space switches the hints on");
    plain(&win, " ");
}

#[test]
fn move_tree_keys() {
    hermetic_home();
    let (win, st) = setup();
    load(&st);
    let parent = main_node(&st, 29);
    let kids = st.borrow().game.tree.ordered_children(parent);
    let var = kids[1];
    goto(&st, var);
    plain(&win, &sp(Key::RightArrow));
    plain(&win, &sp(Key::RightArrow));
    plain(&win, &sp(Key::RightArrow));
    let end = cur(&st);
    plain(&win, &sp(Key::PageUp));
    assert_eq!(st.borrow().game.tree.node(parent).children[0], var);
    assert_eq!(cur(&st), end);
    plain(&win, "c");
    assert_eq!(st.borrow().game.tree.node(end).shortcut_from, Some(parent), "C collapses");
    plain(&win, &sp(Key::LeftArrow));
    assert_eq!(cur(&st), parent, "a step back from a collapsed end goes to the branch point");
    plain(&win, &sp(Key::RightArrow));
    assert_eq!(cur(&st), end, "forward from the branch point goes to the end of the collapsed line");
    goto(&st, end);
    plain(&win, "c");
    assert_eq!(st.borrow().game.tree.node(end).shortcut_from, None, "C expands");

    goto(&st, var);

    key(&win, &sp(Key::Delete), true, false);
    {
        let a = st.borrow();
        assert!(!a.game.tree.node(parent).children.contains(&var));
        assert_eq!(a.game.current, parent);
    }
    let n = st.borrow().game.tree.nodes.len();
    plain(&win, &sp(Key::Delete));
    assert_eq!(st.borrow().game.tree.nodes.len(), n);
    assert_eq!(cur(&st), parent);
}

#[test]
fn a1_text_size_steps_within_the_window_and_is_kept() {
    hermetic_home();
    let (win, st) = setup();
    let cfg = std::env::temp_dir().join(format!("go_a1_cfg_{}", std::process::id()));
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &cfg) };
    st.borrow_mut().text_zoom = iq_ui::textzoom::TextZoom::load("go", go_ui::GO_MIN_LAYOUT);
    let base = win.window().scale_factor();
    let ctrl = |t: &str| win.invoke_key(t.into(), true, false, false, false, false, false);
    assert!(ctrl("+"));
    assert!((win.window().scale_factor() - base * 1.1).abs() < 1e-3);
    for _ in 0..4 {
        ctrl("+");
    }
    assert!((st.borrow().text_zoom.zoom - 1.6).abs() < 1e-3, "{}", st.borrow().text_zoom.zoom);
    assert!(st.borrow().status.contains("Make the window bigger"), "{}", st.borrow().status);
    assert_eq!(std::fs::read_to_string(cfg.join("sgw/text_size_go")).unwrap().trim(), "1.6");
    assert!(win.get_nk() * 810.0 <= win.get_left_w() + 0.5, "row {} wider than the board column {}", win.get_nk() * 810.0, win.get_left_w());
    assert!(ctrl("0"));
    assert!((win.window().scale_factor() - base).abs() < 1e-3);
    let texts: Vec<String> = win.get_menu().iter().map(|e| e.text.to_string()).collect();
    for t in ["Larger text", "Smaller text", "Normal text size (now 100%)", "Full screen", "Window size: Remember last size"] {
        assert!(texts.iter().any(|x| x == t), "{t} missing from the menu");
    }

    st.borrow_mut().win_mode = iq_ui::winmode::WinMode::load("go");
    let f11 = iq_ui::winmode::f11();
    assert!(win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(win.window().is_fullscreen() && iq_ui::winmode::WinMode::load("go").full);
    assert!(win.get_menu().iter().any(|e| e.text == "Full screen" && e.checked && e.key == "F11"));
    assert!(win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(!win.window().is_fullscreen() && !iq_ui::winmode::WinMode::load("go").full);
    win.invoke_menu_activated(go_ui::C_WINDOW_SIZE as i32);
    assert_eq!(win.window().size(), slint::PhysicalSize::new(1280, 720));
    assert_eq!(iq_ui::winmode::WinMode::load("go").size, Some((1280, 720)));
    let saved = std::fs::read_to_string(cfg.join("sgw/window_go")).unwrap();
    st.borrow_mut().screen_wanted = Some(1);
    go_ui::padnav::run(&win, &st);
    assert_eq!(st.borrow().win_mode.seat, Some(1));
    assert!(win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    win.invoke_menu_activated(go_ui::C_WINDOW_SIZE as i32);
    assert_eq!(std::fs::read_to_string(cfg.join("sgw/window_go")).unwrap(), saved, "nothing saved from a seat's window");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
