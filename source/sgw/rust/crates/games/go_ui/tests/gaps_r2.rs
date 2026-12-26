// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Tree;
use go_ui::pvplay::{setup_pick, SetupTarget};
use go_ui::{App, MainWindow, C_LOAD};
use iq_common::pyrandom::PyRandom;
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

fn sgf_dir() -> String {
    std::path::Path::new(&sgf_path()).parent().unwrap().display().to_string()
}

fn load_listed(win: &MainWindow) {
    use slint::Model;
    let rows = win.get_fb_data().rows;
    let at = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().name.as_str() == "tree_game.sgf").expect("tree_game.sgf is listed");
    win.invoke_fb_open_row(at as i32);
}

fn sgf_path() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/tree_game.sgf").to_string()
}

fn key(win: &MainWindow, t: &str, ctrl: bool) {
    win.invoke_key(t.into(), ctrl, false, false, false, false, false);
}

fn depth(st: &Rc<RefCell<App>>) -> usize {
    let a = st.borrow();
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

#[test]
fn clipboard_copy_and_paste() {
    hermetic_home();
    let (win, st) = setup();
    let bytes = std::fs::read(sgf_path()).unwrap();
    let text = String::from_utf8_lossy(&bytes).to_string();
    st.borrow_mut().paste_sgf_text(&text);
    let end = depth(&st);
    assert!(end > 3, "the pasted game is at its end");
    assert!(st.borrow().status.contains("Imported"));
    st.borrow_mut().paste_sgf_text("this is not an sgf");
    assert!(st.borrow().status.starts_with("Failed to import"));
    if std::env::var("GO_TEST_CLIPBOARD").as_deref() != Ok("1") {
        eprintln!("GO_TEST_CLIPBOARD not set: the real clipboard round trip is skipped");
        return;
    }
    let probe = go_ui::clipboard_set("probe").and_then(|()| go_ui::clipboard_get());
    eprintln!("probe: {probe:?}");
    if probe.is_err() {
        eprintln!("no clipboard here: round trip skipped");
        return;
    }
    st.borrow_mut().paste_sgf_text(&text);
    key(&win, "c", true);
    eprintln!("status after Ctrl+C: {}", st.borrow().status);
    let got = go_ui::clipboard_get().unwrap();
    assert!(got.starts_with("(;") && got.contains("SZ["), "SGF text on the clipboard: {}", &got[..got.len().min(40)]);
    st.borrow_mut().goto(Tree::ROOT);
    key(&win, "v", true);
    assert_eq!(depth(&st), end, "Ctrl+V loads the clipboard game, at its end");
}

#[test]
fn setup_pick_follows_the_python_rules() {
    hermetic_home();
    let mut rng = PyRandom::new(5);
    let t = SetupTarget { until: 100, advantage: 20.0, start: 0, start_depth: 0, start_score: 0.0 };
    let c = |m: &str, lead: f64, lost: f64| (m.to_string(), lead, lost);
    assert_eq!(setup_pick(&mut rng, &[c("D4", 0.0, 0.0)], 0.0, 100, &t), None);
    assert_eq!(setup_pick(&mut rng, &[c("pass", 0.0, 0.0), c("D4", 0.0, 0.0)], 0.0, 10, &t), None);
    let far = [c("A1", 40.0, 0.0), c("B2", 3.0, 1.0), c("C3", -30.0, 2.0)];
    assert_eq!(setup_pick(&mut rng, &far, 40.0, 10, &t), Some("B2".into()));
    let near = [c("A1", 2.0, 0.0), c("B2", 2.5, 9.0), c("C3", 1.0, 1.0)];
    for _ in 0..30 {
        let m = setup_pick(&mut rng, &near, 2.0, 10, &t).unwrap();
        assert!(m == "A1" || m == "C3", "{m}");
    }
}

#[test]
fn new_game_dialog_setup_position() {
    hermetic_home();
    let (win, st) = setup();
    st.borrow_mut().open_form(go_ui::forms::FormId::NewGame);
    let find = |win: &MainWindow, s: &str| {
        let rows = win.get_form_rows();
        (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().label.as_str().starts_with(s))
    };
    let adv_label = go::i18n::tr("setup position black score");
    let mv_label = go::i18n::tr("setup position move number");
    assert!(find(&win, &adv_label).is_none(), "the setup rows show only in the setup mode");
    win.invoke_form_choice(0, 2);
    let adv = find(&win, &adv_label).expect("target score row");
    let mv = find(&win, &mv_label).expect("move number row");
    assert!(find(&win, &go::i18n::tr("clear cache")).is_none());
    st.borrow_mut().form_edit(adv, "999");
    win.invoke_form_button(0);
    assert!(!win.get_dialog_error().is_empty(), "out of range is refused");
    st.borrow_mut().form_edit(adv, "-12");
    st.borrow_mut().form_edit(mv, "80");
    win.invoke_form_button(0);
    let a = st.borrow();
    assert_eq!(a.cfg.f("game/setup_advantage", 0.0), -12.0);
    assert_eq!(a.cfg.f("game/setup_move", 0.0), 80.0);
    let sp = a.selfplay.expect("the setup self-play is running");
    let t = sp.setup.expect("with its target");
    assert_eq!((t.until, t.advantage), (80, -12.0));
    assert_eq!(a.game.tree.nodes.len(), 1, "a fresh game");
}

#[test]
fn load_dialog_options_are_saved() {
    hermetic_home();
    let (win, st) = setup();
    let cfg = std::env::temp_dir().join(format!("go_gaps_r2_{}.toml", std::process::id())).display().to_string();
    let _ = std::fs::remove_file(&cfg);
    st.borrow_mut().cfg.path = Some(cfg.clone().into());
    {
        let a = st.borrow();
        assert!(!a.cfg.b("general/load_fast_analysis", true));
        assert!(a.cfg.b("general/load_sgf_rewind", false));
    }
    st.borrow_mut().sgf_dir = Some(sgf_dir());
    win.invoke_menu_activated(C_LOAD as i32);
    assert_eq!(win.get_dialog(), 2);
    assert!(win.get_load_rewind() && !win.get_load_fast());
    win.set_load_fast(true);
    win.set_load_rewind(false);
    load_listed(&win);
    assert!(depth(&st) > 3, "no rewind: the loaded game is at its end");
    {
        let a = st.borrow();
        assert!(a.cfg.b("general/load_fast_analysis", false));
        assert!(!a.cfg.b("general/load_sgf_rewind", true));
    }
    let text = std::fs::read_to_string(&cfg).unwrap();
    assert!(text.contains("load_fast_analysis = true") && text.contains("load_sgf_rewind = false"), "{text}");
    win.invoke_menu_activated(C_LOAD as i32);
    win.set_load_rewind(true);
    load_listed(&win);
    assert_eq!(depth(&st), 0, "rewind: back at the start");
    let _ = std::fs::remove_file(&cfg);
}

#[test]
fn zen_mode_cycles_three_states() {
    hermetic_home();
    let (win, st) = setup();
    let f12 = String::from(char::from(Key::F12));
    assert_eq!(win.get_zen(), 0);
    let (bar0, panel0) = (win.get_bar(), win.get_panel_w());
    assert!(bar0 > 0.0 && panel0 > 0.0);
    key(&win, "`", false);
    assert_eq!((win.get_zen(), st.borrow().zen), (1, 1));
    assert_eq!(win.get_bar(), 0.0, "state 1 hides the analysis and navigation bars");
    assert!(win.get_panel_w() > 0.0, "and keeps the right panel");
    key(&win, "~", false);
    assert_eq!(win.get_zen(), 2);
    assert_eq!(win.get_panel_w(), 0.0, "state 2: the board alone");
    key(&win, &f12, false);
    assert_eq!(win.get_zen(), 0);
    assert_eq!((win.get_bar(), win.get_panel_w()), (bar0, panel0));
}

#[test]
fn toolbar_back_forward_use_ten_moves() {
    hermetic_home();
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/main.slint")).unwrap();
    assert!(src.contains("(ic == 1 ? -10 : -1)") && src.contains("(ic == 4 ? 10 : 2)"));
    let (win, st) = setup();
    st.borrow_mut().load_sgf_with(&std::fs::read(sgf_path()).unwrap(), false, false).unwrap();
    let end = depth(&st);
    assert!(end > 12);
    win.invoke_nav(-10);
    assert_eq!(depth(&st), end - 10);
    win.invoke_nav(10);
    assert_eq!(depth(&st), end);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
