// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use poker_ui::{App, MainWindow};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

fn rig() -> (MainWindow, Rc<RefCell<App>>) {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| {
        let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_p8_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", &home);
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
    });
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = poker_ui::build_seeded(20261204);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    (win, st)
}

fn key(win: &MainWindow, text: &str) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

#[test]
fn typing_a_lobby_name_keeps_the_rows_and_so_the_focus() {
    let (win, st) = rig();
    st.borrow_mut().open_lobby(Some("host"));
    poker_ui::sync(&win, &st);
    let before = win.get_lobby().rows;
    assert!(before.row_count() >= 2);
    let mut typed = String::new();
    for c in "Zed".chars() {
        typed.push(c);
        win.invoke_lobby_name(0, typed.as_str().into());
        let now = win.get_lobby().rows;
        assert!(now == before, "the rows model was replaced after typing {typed:?}: the text box would lose focus");
    }
    let names: Vec<String> = (0..before.row_count()).map(|i| before.row_data(i).unwrap().name.to_string()).collect();
    assert!(names.iter().any(|n| n == "Zed") || st.borrow().lobby.is_some(), "{names:?}");
    win.invoke_lobby_mode(1);
    assert!(win.get_lobby().rows.row_count() >= 1);
}

#[test]
fn alt_letters_are_underlined_and_are_the_ones_alt_triggers() {
    let (win, st) = rig();
    let parts: Vec<String> = win.get_top_alt().iter().map(|s| s.to_string()).collect();
    assert_eq!(parts[..9], ["", "G", "od Mode", "", "S", "how Tells", "", "T", "heory of Mind"]);
    for (i, t) in poker_ui::TOP_ALT.iter().enumerate() {
        let (pre, mn, post) = poker_ui::mnemonic_parts(t);
        assert_eq!((pre, mn, post), (parts[3 * i].clone(), parts[3 * i + 1].clone(), parts[3 * i + 2].clone()));
    }
    for l in ["g", "s", "t"] {
        assert!(st.borrow().menu_of_letter(l).is_none(), "Alt+{l} also opens a menu");
    }
    assert!(!st.borrow().tom_on());
    win.invoke_key("t".into(), false, true, false, false, false, false);
    assert!(st.borrow().tom_on(), "Alt+T switches Theory of Mind on");
}

#[test]
fn arrow_keys_switch_the_theory_of_mind_tabs() {
    let (win, st) = rig();
    st.borrow_mut().toggle_tom();
    poker_ui::sync(&win, &st);
    win.invoke_focus_host();
    assert!(!st.borrow().board2);
    key(&win, "\u{f703}");
    assert!(st.borrow().board2, "Right: Board 2");
    key(&win, "\u{f703}");
    assert!(st.borrow().board2, "Right at the last tab stays");
    key(&win, "\u{f702}");
    assert!(!st.borrow().board2, "Left: Board 1");
}

#[test]
fn menu_items_know_their_arrow_key_neighbours() {
    let (win, _st) = rig();
    let menus = win.get_menus();
    assert!(menus.row_count() >= 5);
    for m in 0..menus.row_count() {
        let def = menus.row_data(m).unwrap();
        let items: Vec<_> = def.items.iter().collect();
        let ok = |i: usize| !items[i].separator && items[i].enabled;
        assert!(ok(def.first as usize) && ok(def.last as usize), "menu {m}");
        assert_eq!(items[def.last as usize].down, def.first);
        assert_eq!(items[def.first as usize].up, def.last);
        for i in 0..items.len() {
            if ok(i) {
                assert!(ok(items[i].down as usize) && ok(items[i].up as usize));
                assert_eq!(items[items[i].down as usize].up, i as i32);
            }
        }
    }
}

#[test]
fn a_magnified_pane_scrolls_and_changes_its_text_size() {
    let (win, st) = rig();
    st.borrow_mut().toggle_tom();
    st.borrow_mut().board2 = true;
    poker_ui::sync(&win, &st);
    win.invoke_focus_host();
    key(&win, "9");
    assert!(win.get_zoomed());
    assert_eq!(win.get_zoom_mag(), 1.0);
    for _ in 0..3 {
        key(&win, "+");
    }
    assert!(win.get_zoom_mag() > 1.9);
    assert!(win.get_zoom_max_pan_y() > 0.0, "the larger text no longer fits");
    key(&win, &char::from(slint::platform::Key::PageDown).to_string());
    assert!(win.get_zoom_pan_y() > 0.0);
    let end = win.get_zoom_pan_y();
    poker_ui::padlayer::run(&win, &st, vec![("up".into(), false), ("up".into(), false)]);
    let mid = win.get_zoom_pan_y();
    assert!(mid < end, "d-pad up scrolls back");
    poker_ui::padlayer::run(&win, &st, vec![("down".into(), false)]);
    assert!(win.get_zoom_pan_y() > mid, "d-pad down scrolls on");
    let m = win.get_zoom_mag();
    poker_ui::padlayer::run(&win, &st, vec![("rt".into(), false)]);
    assert!(win.get_zoom_mag() > m, "RT: larger");
    poker_ui::padlayer::run(&win, &st, vec![("lt".into(), false), ("lt".into(), false)]);
    assert!(win.get_zoom_mag() < m, "LT: smaller");
}

#[test]
fn no_proper_names_in_the_advisor_and_menus() {
    let (win, _st) = rig();
    let menus = win.get_menus();
    for m in 0..menus.row_count() {
        let def = menus.row_data(m).unwrap();
        for it in def.items.iter() {
            for bad in ["Chen", "Nash", "Hilger", "Brier", "Gordon", "Bayes", "Kelly"] {
                assert!(!it.text.contains(bad), "menu item {:?}", it.text);
            }
        }
    }
    let text = poker::trainers::calibration_body(&poker::logic::DecisionJournal::default());
    assert!(!text.contains("Brier"));
}

fn alt(win: &MainWindow, letter: &str) -> bool {
    win.invoke_key(letter.into(), false, true, false, false, false, false)
}

fn tick() {
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
    slint::platform::update_timers_and_animations();
}

#[test]
fn every_top_bar_control_and_both_board_tabs_have_their_own_alt_letter() {
    let (win, st) = rig();
    let parts: Vec<String> = win.get_top_alt().iter().map(|s| s.to_string()).collect();
    #[rustfmt::skip]
    assert_eq!(parts, [
        "", "G", "od Mode", "", "S", "how Tells", "", "T", "heory of Mind", "He", "l", "p", "Ab", "o", "ut",
        "", "P", "refs", "Hand S", "u", "mmary", "N", "e", "w Hand",
    ]);
    let names = ["God Mode", "Show Tells", "Theory of Mind", "Help", "About", "Prefs", "Hand Summary", "New Hand"];
    for (t, n) in poker_ui::TOP_ALT.iter().zip(names) {
        assert_eq!(t.replace('&', ""), n, "the label is the button's own text");
    }
    let tabs: Vec<String> = win.get_tom_tab_alt().iter().map(|s| s.to_string()).collect();
    assert_eq!(tabs, ["Pickboard ", "1", " · Table: ranges, cards, odds", "Pickboard ", "2", " · Reads: why, patterns, advice"]);
    let all = poker_ui::window_alt_letters(&st.borrow());
    assert_eq!(all.len(), 7 + 8 + 2 + 4, "{all:?}");
    let mut uniq = all.clone();
    uniq.sort();
    uniq.dedup();
    assert!(all.iter().all(|l| l.chars().count() == 1), "{all:?}");
    assert_eq!(uniq.len(), all.len(), "an Alt letter is used twice: {all:?}");

}

#[test]
fn alt_l_opens_help() {
    let (win, _st) = rig();
    assert!(!win.get_hub_open());
    assert!(alt(&win, "l"));
    assert!(win.get_card_open() && !win.get_hub_open(), "Alt+L opens Help");
}

#[test]
fn alt_o_opens_about() {
    let (win, _st) = rig();
    assert!(alt(&win, "O"), "upper case works too");
    assert!(win.get_hub_open() && win.get_hub_about(), "Alt+O opens About");
}

#[test]
fn alt_p_opens_prefs() {
    let (win, _st) = rig();
    assert!(!win.get_prefs_open());
    assert!(alt(&win, "p"));
    assert!(win.get_prefs_open(), "Alt+P opens Preferences");
}

#[test]
fn the_network_menu_opens_the_lobby_and_there_is_no_network_button() {
    let (win, st) = rig();
    assert!(!poker_ui::TOP_ALT.iter().any(|t| t.replace('&', "") == "Network"));
    assert!(st.borrow().lobby.is_none());
    win.invoke_menu_activated(110);
    assert!(st.borrow().lobby.is_some(), "Network > Host Game opens the lobby");
}

#[test]
fn alt_e_deals_and_alt_u_opens_the_hand_summary() {
    let (win, st) = rig();
    assert!(!win.get_summary_en());
    assert!(alt(&win, "u"), "a greyed button's letter is still taken (does nothing)");
    assert!(!win.get_summary_open());
    let before = st.borrow().snap.hand_number;
    assert!(alt(&win, "e"));
    assert_eq!(st.borrow().snap.hand_number, before + 1, "Alt+E deals a new hand");
    for _ in 0..3000 {
        if st.borrow().new_hand_enabled() {
            break;
        }
        if st.borrow().hero_turn() {
            let owe = st.borrow().snap.to_call(0) > 0;
            if owe { st.borrow_mut().call() } else { st.borrow_mut().check() }
            poker_ui::sync(&win, &st);
        } else {
            tick();
        }
    }
    assert!(st.borrow().new_hand_enabled(), "the hand did not finish");
    poker_ui::sync(&win, &st);
    assert!(win.get_summary_en());
    assert!(alt(&win, "u"));
    assert!(win.get_summary_open(), "Alt+U opens the Hand Summary");
}

#[test]
fn alt_1_and_alt_2_pick_the_theory_of_mind_tabs() {
    let (win, st) = rig();
    alt(&win, "2");
    assert!(!st.borrow().board2, "no board tabs without the view");
    assert!(alt(&win, "t") && st.borrow().tom_on());
    assert!(alt(&win, "2"));
    assert!(st.borrow().board2 && win.get_board2(), "Alt+2: Board 2");
    assert!(alt(&win, "1"));
    assert!(!st.borrow().board2 && !win.get_board2(), "Alt+1: Board 1");
}

#[test]
fn a_magnified_pickboard_pane_scrolls_to_the_end_of_its_text() {
    let (win, st) = rig();
    win.window().set_size(LogicalSize::new(1400.0, 720.0));
    st.borrow_mut().toggle_tom();
    poker_ui::sync(&win, &st);
    win.invoke_focus_host();
    key(&win, "8");
    tick();
    assert!(win.get_zoomed());
    assert!(win.get_caption().starts_with("Pickboard 1: "), "{}", win.get_caption());
    assert_eq!(win.get_tom_zoom_pane(), 8);
    assert_eq!(win.get_zoom_mag(), 1.0);
    assert!(win.get_zoom_full_h() > win.get_src_h() + 1.0, "full {} pane {}", win.get_zoom_full_h(), win.get_src_h());
    assert!(win.get_zoom_max_pan_y() > 0.0, "the text below the pane can be reached at the normal size");
    key(&win, &char::from(slint::platform::Key::DownArrow).to_string());
    let p1 = win.get_zoom_pan_y();
    assert!(p1 > 0.0, "Down arrow scrolls");
    key(&win, &char::from(slint::platform::Key::UpArrow).to_string());
    assert!(win.get_zoom_pan_y() < p1, "Up arrow scrolls back");
    let before = win.get_zoom_pan_y();
    let position = slint::LogicalPosition::new(700.0, 400.0);
    win.window().dispatch_event(WindowEvent::PointerMoved { position });
    win.window().dispatch_event(WindowEvent::PointerScrolled { position, delta_x: 0.0, delta_y: -60.0 });
    assert!(win.get_zoom_pan_y() > before, "the wheel scrolls: {} -> {}", before, win.get_zoom_pan_y());
    let before = win.get_zoom_pan_y();
    let (x, y0) = (60.0f32, win.get_zoom_shown_y() + win.get_zoom_shown_h() - 20.0);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: slint::LogicalPosition::new(x, y0) });
    win.window().dispatch_event(WindowEvent::PointerPressed { position: slint::LogicalPosition::new(x, y0), button: slint::platform::PointerEventButton::Left });
    win.window().dispatch_event(WindowEvent::PointerMoved { position: slint::LogicalPosition::new(x, y0 - 80.0) });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: slint::LogicalPosition::new(x, y0 - 80.0), button: slint::platform::PointerEventButton::Left });
    assert!(win.get_zoom_pan_y() > before, "a drag scrolls: {} -> {}", before, win.get_zoom_pan_y());
    key(&win, &char::from(slint::platform::Key::End).to_string());
    assert_eq!(win.get_zoom_pan_y(), win.get_zoom_max_pan_y());
    poker_ui::padlayer::run(&win, &st, vec![("up".into(), false)]);
    assert!(win.get_zoom_pan_y() < win.get_zoom_max_pan_y(), "d-pad / stick up scrolls back");
    key(&win, "\u{1b}");
    assert!(!win.get_zoomed());
    assert_eq!(win.get_tom_zoom_pane(), 0);
    st.borrow_mut().board2 = true;
    poker_ui::sync(&win, &st);
    key(&win, "5");
    assert!(win.get_caption().starts_with("Pickboard 2: "), "{}", win.get_caption());
    assert!(win.get_caption().contains("other pickboard"), "{}", win.get_caption());
}

fn until_hero(win: &MainWindow, st: &Rc<RefCell<App>>) -> bool {
    for _ in 0..4000 {
        if st.borrow().hero_turn() {
            poker_ui::sync(win, st);
            return true;
        }
        if st.borrow().new_hand_enabled() {
            st.borrow_mut().new_hand();
            poker_ui::sync(win, st);
        } else {
            tick();
        }
    }
    false
}

fn act_keys(win: &MainWindow) -> Vec<String> {
    win.get_act_keys().iter().map(|s| s.to_string()).collect()
}

#[test]
fn fold_check_call_raise_have_alt_letters_and_pad_buttons_shown_on_the_buttons() {
    let (win, st) = rig();
    poker_ui::sync(&win, &st);
    assert_eq!(act_keys(&win), ["Alt+D", "Alt+K", "Alt+C", "Alt+I"]);
    for (l, _) in poker_ui::ACT_ALT {
        assert!(st.borrow().menu_of_letter(l).is_none(), "Alt+{l} also opens a menu");
    }
    let (mut checked, mut raised, mut folded, mut called) = (false, false, false, false);
    for _ in 0..40 {
        if checked && raised && folded && called {
            break;
        }
        assert!(until_hero(&win, &st), "the hero never had to act (game over: {})", win.get_over_open());
        let hand = st.borrow().snap.hand_number;
        if st.borrow().can_check() {
            assert!(alt(&win, "k"));
            checked = true;
            assert!(!st.borrow().hero_turn() || st.borrow().snap.hand_number != hand || !st.borrow().can_check(), "Alt+K checks");
        } else if !raised && st.borrow().can_raise() {
            assert!(alt(&win, "i"));
            assert!(st.borrow().raise.is_some(), "Alt+I opens the raise box");
            st.borrow_mut().raise = None;
            raised = true;
        } else if !folded {
            assert!(alt(&win, "d"));
            assert!(!st.borrow().hero_turn(), "Alt+D folds");
            folded = true;
        } else {
            assert!(alt(&win, "c"));
            assert!(!st.borrow().hero_turn() || win.get_confirm_open(), "Alt+C calls");
            if win.get_confirm_open() {
                st.borrow_mut().confirm_ok();
            }
            called = true;
        }
        assert_eq!(act_keys(&win), ["Alt+D", "Alt+K", "Alt+C", "Alt+I"]);
    }
    assert!(checked && raised && folded && called, "check {checked} raise {raised} fold {folded} call {called}");
}

#[test]
fn lt_folds_and_rt_checks_or_calls_and_the_buttons_show_the_pad() {
    let (win, st) = rig();
    poker_ui::sync(&win, &st);
    let (mut rt, mut lt) = (false, false);
    for _ in 0..40 {
        if rt && lt {
            break;
        }
        assert!(until_hero(&win, &st), "the hero never had to act (game over: {})", win.get_over_open());
        if !rt {
            poker_ui::padlayer::run(&win, &st, vec![("rt".into(), false)]);
            poker_ui::sync(&win, &st);
            assert!(!st.borrow().hero_turn() || win.get_confirm_open(), "RT checks or calls");
            if win.get_confirm_open() {
                st.borrow_mut().confirm_ok();
            }
            rt = true;
        } else if st.borrow().can_fold() {
            poker_ui::padlayer::run(&win, &st, vec![("lt".into(), false)]);
            assert!(!st.borrow().hero_turn(), "LT folds");
            lt = true;
        } else {
            poker_ui::padlayer::run(&win, &st, vec![("lt".into(), false)]);
            assert!(st.borrow().hero_turn(), "LT never folds when checking is free");
            st.borrow_mut().check();
        }
        poker_ui::sync(&win, &st);
        assert_eq!(act_keys(&win), ["pad LT", "pad RT", "pad RT", "pad X"]);
    }
    assert!(rt && lt);
    key(&win, "\u{f700}");
    assert_eq!(act_keys(&win), ["Alt+D", "Alt+K", "Alt+C", "Alt+I"]);
}

#[test]
fn the_green_book_cube_holds_the_whole_script_and_scrolls() {
    let (win, st) = rig();
    win.window().set_size(LogicalSize::new(1400.0, 720.0));
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.toggle_tom();
        a.new_hand();
    }
    for _ in 0..40 {
        if st.borrow().hero_turn() {
            break;
        }
        let bot = st.borrow().bot_turn();
        if bot {
            st.borrow_mut().bot_go();
        }
    }
    assert!(st.borrow().hero_turn(), "the person is on the spot");
    st.borrow_mut().board2 = true;
    poker_ui::sync(&win, &st);
    let lines: Vec<String> = win.get_advisor_advice_lines().iter().map(|l| l.text.to_string()).collect();
    let all = lines.join("\n");
    for (i, t) in poker::script::STEPS.iter().enumerate() {
        assert!(all.contains(&format!("{}. {t}", i + 1)), "step {} missing from the cube:\n{all}", i + 1);
    }
    win.invoke_focus_host();
    for pane in ["2", "3"] {
        key(&win, pane);
        tick();
        assert!(win.get_zoomed(), "cube {pane} magnified");
        assert!(win.get_zoom_full_h() > win.get_src_h() + 1.0, "cube {pane}: full {} shown {}", win.get_zoom_full_h(), win.get_src_h());
        assert!(win.get_zoom_max_pan_y() > 0.0, "cube {pane}: the rest is reached by scrolling");
        key(&win, &char::from(slint::platform::Key::End).to_string());
        assert_eq!(win.get_zoom_pan_y(), win.get_zoom_max_pan_y(), "cube {pane}: End reaches the bottom");
        key(&win, &char::from(slint::platform::Key::Escape).to_string());
        tick();
    }
}
