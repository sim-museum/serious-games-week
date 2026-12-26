// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use go_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize, Model};

fn setup(tag: &str) -> (MainWindow, Rc<RefCell<App>>, PathBuf) {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("go_1221_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join("config"));
        std::env::set_var("XDG_DATA_HOME", home.join("data"));
        std::env::set_var("SGW_PLAYER_DIR", home.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::remove_var("GO_SGF_DIR");
        std::env::set_var("GO_ANNOTATED_IDEAS", "0");
    }
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_no_event_loop);
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    go_ui::refresh(&win, &st);
    (win, st, home.join("player").join("Go"))
}

fn files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

const GAME: &str = "(;GM[1]FF[4]SZ[7]KM[7.5]PB[Ann]PW[Bo]RE[W+R];B[dd];W[cc];B[ec];W[ce];B[de];W[bd])";

#[test]
fn go_1221_variations_listed_and_saved_on_leaving_text_size_and_fit() {
    let (win, st, go_dir) = setup("vars");
    st.borrow_mut().annot.auto = true;
    st.borrow_mut().load_sgf_with(GAME.as_bytes(), false, false).unwrap();
    go_ui::refresh(&win, &st);
    assert!(st.borrow().game_finished());

    let help = win.get_var_help().to_string();
    for k in ["click a point", "Up / Down", "B: back to where", "Shift+B: back to the game", "PageUp", "Ctrl+Delete", "Ctrl+E"] {
        assert!(help.contains(k), "{k} missing from the side column's list: {help}");
    }
    assert!(win.get_var_h() > 0.0, "the list has room in the column");
    let menu: Vec<(String, String)> = win.get_menu().iter().map(|e| (e.text.to_string(), e.key.to_string())).collect();
    for (t, k) in [
        ("Variations: the variation above", "Up"),
        ("Variations: the variation below", "Down"),
        ("Variations: back to where this variation starts", "B"),
        ("Variations: back to the game", "Shift+B"),
        ("Variations: make this variation the game's line", "PageUp"),
        ("Variations: delete this move and what follows", "Ctrl+Delete"),
        ("Variations: one move back", "Left"),
    ] {
        assert!(menu.iter().any(|(x, y)| x == t && y == k), "menu lacks {t} ({k})");
    }
    assert!(menu.iter().any(|(x, _)| x.starts_with("Variations: try a move")));
    assert!(menu.iter().any(|(x, y)| x == go_ui::annotated_ui::MENU_SAVE && y == "Ctrl+E"));
    let card = st.borrow().controls_text();
    assert!(card.contains("Variations: in Analysis mode") && card.contains("Shift+B: back to the game"), "{card}");
    {
        let mut a = st.borrow_mut();
        a.new_game(9, "6.5", 0, "japanese").unwrap();
        a.set_player(go::sgf::Colour::B, false, false, None);
        a.set_player(go::sgf::Colour::W, false, false, None);
        assert!(a.play_at(2, 2));
    }
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_var_help().as_str(), "");
    win.invoke_menu_activated(go_ui::C_VAR_START as i32);
    go_ui::refresh(&win, &st);
    assert_eq!(st.borrow().play_mode, 1);
    assert!(win.get_var_help().contains("click a point"));
    st.borrow_mut().load_sgf_with(GAME.as_bytes(), false, false).unwrap();
    assert_eq!(files(&go_dir), Vec::<String>::new(), "loading another game saved nothing");

    {
        let mut a = st.borrow_mut();
        assert!(!a.save_on_leaving(), "nothing to save: no variation yet");
        let path = a.game.tree.nodes_from_root(a.game.current);
        a.game.set_current_node(path[2]).unwrap();
        a.set_play_mode(1);
        assert!(a.play_at(4, 4), "{}", a.status);
        assert!(a.play_at(1, 1), "{}", a.status);
    }
    {
        let mut a = st.borrow_mut();
        assert!(a.save_on_leaving());
        let s = a.status.clone();
        assert!(s.starts_with("Saved") && s.contains("_annotated.sgf") && s.contains(&go_dir.display().to_string()), "{s}");
    }
    let f1 = files(&go_dir);
    assert_eq!(f1.len(), 2, "{f1:?}");
    let sgf_name = f1.iter().find(|f| f.ends_with(".sgf")).unwrap().clone();
    let sgf = std::fs::read_to_string(go_dir.join(&sgf_name)).unwrap();
    assert!(sgf.contains("Your variation (not played in the game)"), "{sgf}");
    assert!(!st.borrow_mut().save_on_leaving());
    let nodes;
    {
        let mut a = st.borrow_mut();
        let path = a.game.tree.nodes_from_root(a.game.tree.nodes_from_root(a.game.current)[1]);
        a.game.set_current_node(path[1]).unwrap();
        assert!(a.play_at(5, 1), "{}", a.status);
        nodes = a.tree_sig().0;
        a.new_game(9, "6.5", 0, "japanese").unwrap();
        let s = a.status.clone();
        assert!(s.contains("Saved your 2 variations into this game's files") && s.contains(&sgf_name), "status: [{s}]");
    }
    assert_eq!(files(&go_dir), f1, "the same two files, updated");
    let sgf2 = std::fs::read_to_string(go_dir.join(&sgf_name)).unwrap();
    assert_eq!(sgf2.matches("Your variation (not played in the game)").count(), 2, "{sgf2}");
    let t = go::sgf::parse_sgf(&sgf2).unwrap();
    assert_eq!(t.nodes.len(), nodes, "every move of the game and of both variations: {sgf2}");

    st.borrow_mut().text_zoom = iq_ui::textzoom::TextZoom::load("go", go_ui::GO_MIN_LAYOUT);
    let base = win.window().scale_factor();
    win.invoke_text_size(1);
    assert!((win.window().scale_factor() - base * 1.1).abs() < 1e-3);
    assert_eq!(win.get_text_size_label().as_str(), "110%");
    win.invoke_text_size(-1);
    win.invoke_text_size(-1);
    assert_eq!(win.get_text_size_label().as_str(), "90%");
    let saved = std::fs::read_to_string(std::path::PathBuf::from(std::env::var("XDG_CONFIG_HOME").unwrap()).join("sgw/text_size_go")).unwrap();
    assert_eq!(saved.trim(), "0.9");
    assert!(win.invoke_key("0".into(), true, false, false, false, false, false));
    assert_eq!(win.get_text_size_label().as_str(), "100%");
    assert_eq!(win.get_pk(), 1.0);

    assert_eq!(go_ui::fit_size((1600, 960), (1920, 1080)), None);
    assert_eq!(go_ui::fit_size((2000, 1200), (1920, 1080)), Some((1920, 993)));
    assert_eq!(go_ui::fit_size((2000, 1200), (1366, 768)), Some((1366, 706)));
    assert_eq!(go_ui::fit_size((2400, 1440), (1920, 1080)), Some((1920, 993)));
}
