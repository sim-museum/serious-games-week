// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use poker_ui::{App, MainWindow};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalSize, SharedString};

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Rig {
    fn new() -> Rig {
        static HOME: std::sync::Once = std::sync::Once::new();
        HOME.call_once(|| unsafe {
            iq_common::test_support::scratch_home("poker_ui_keys_r2");
        });
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(20260130);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        Rig { win, st }
    }
    fn key(&self, text: &str) {
        let t: SharedString = text.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn ctrl(&self, text: &str) {
        self.win.invoke_key(text.into(), true, false, false, false, false, false);
    }
    fn tick(&self) {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
        slint::platform::update_timers_and_animations();
    }
    fn to_hero(&self) {
        self.key("n");
        for _ in 0..400 {
            if self.st.borrow().hero_turn() {
                return;
            }
            self.tick();
        }
        panic!("the hero never got a turn");
    }
    fn hub_title(&self) -> Option<String> {
        self.st.borrow().hub_view().map(|v| v.title)
    }
}

#[test]
fn god_and_tells_keys() {
    let r = Rig::new();
    r.to_hero();
    r.key("g");
    assert!(r.win.get_god_on());
    r.key("g");
    assert!(!r.win.get_god_on());
    r.key("s");
    assert!(r.win.get_tells_on());
}

#[test]
fn summary_and_help_keys() {
    let r = Rig::new();
    r.to_hero();
    r.key(" ");
    for _ in 0..2000 {
        if r.st.borrow().summary_available() {
            break;
        }
        r.tick();
    }
    r.key("h");
    assert!(r.win.get_summary_open(), "H did not open the hand summary");
    r.st.borrow_mut().summary_open = false;
    r.key("?");
    assert!(r.win.get_card_open(), "? did not open Help");
}

#[test]
fn save_and_load_keys() {
    let r = Rig::new();
    r.ctrl("\u{13}");
    let a = r.hub_title();
    assert!(a.is_some(), "Ctrl+S did not open Save");
    r.st.borrow_mut().hub = None;
    r.ctrl("o");
    let b = r.hub_title();
    assert!(b.is_some(), "Ctrl+O did not open Load");
    assert_ne!(a, b, "Save and Load opened the same dialog");
}

#[test]
fn view_keys() {
    let r = Rig::new();
    r.to_hero();
    r.ctrl("2");
    assert!(r.win.get_tom_on() && !r.win.get_board2());
    r.ctrl("3");
    assert!(r.win.get_tom_on() && r.win.get_board2());
    r.ctrl("1");
    assert!(!r.win.get_tom_on());
}

#[test]
fn y_opens_the_history_of_the_magnified_opponent() {
    let r = Rig::new();
    r.to_hero();
    r.ctrl("2");
    r.key("y");
    assert!(!r.win.get_history_open(), "Y with nothing magnified must do nothing");
    r.key("9");
    assert!(r.win.get_zoomed());
    r.key("y");
    assert!(r.win.get_history_open(), "Y did not open the betting history");
    assert!(r.win.get_history_totals().contains("Hands seen"));
    r.key("\u{1b}");
    assert!(!r.win.get_history_open());
}

#[test]
fn esc_closes_the_spectator_view() {
    let r = Rig::new();
    r.to_hero();
    r.key("f");
    for _ in 0..400 {
        if r.st.borrow().spectating() {
            break;
        }
        r.tick();
    }
    assert!(r.st.borrow().spectating() && r.win.get_spec_nav(), "folded player is not spectating");
    r.key("\u{1b}");
    assert!(!r.st.borrow().spectating(), "Esc did not close the view");
    assert!(!r.win.get_spec_nav());
}

#[test]
fn tom_numpad_zooms_one_pane_and_esc_returns_to_the_grid() {
    let r = Rig::new();
    r.to_hero();
    r.key("t");
    assert!(r.win.get_tom_on() && r.win.get_tom_view(), "T did not show the Theory of Mind view");
    let w = 1800.0f32;
    let (top, bottom) = (r.win.get_game_y() - 6.0, r.win.get_act_y() - 6.0);
    let mut seen: Vec<(i32, i32)> = vec![];
    for d in 1..=9u8 {
        r.key(&d.to_string());
        assert!(r.win.get_zoomed(), "numpad {d} did not zoom");
        let (x, y, pw, ph) = (r.win.get_src_x(), r.win.get_src_y(), r.win.get_src_w(), r.win.get_src_h());
        assert!(pw > 0.30 * w && pw < 0.34 * w, "numpad {d}: width {pw} is not one pane");
        assert!(ph < (bottom - top) / 3.0 + 1.0, "numpad {d}: height {ph} is not one pane");
        assert!(x >= 8.0 && x + pw <= w - 8.0 + 1.0 && y >= top && y + ph <= bottom + 1.0, "numpad {d}: ({x},{y},{pw},{ph}) leaves the grid");
        let (col, row) = (((d - 1) % 3) as f32, (2 - (d - 1) / 3) as f32);
        let (cx, cy) = (x + pw / 2.0, y + ph / 2.0);
        assert!((cx - (8.0 + (col + 0.5) * (w - 16.0) / 3.0)).abs() < 12.0, "numpad {d}: centre x {cx}");
        assert!((cy - (top + 40.0 + (row + 0.5) * (bottom - top - 40.0) / 3.0)).abs() < 12.0, "numpad {d}: centre y {cy}");
        seen.push((x as i32, y as i32));
        r.key(&d.to_string());
        assert!(!r.win.get_zoomed(), "numpad {d} again did not return");
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 9, "nine different panes");
    r.key("5");
    assert!(r.win.get_zoomed());
    r.key("\u{1b}");
    assert!(!r.win.get_zoomed(), "Esc did not leave the zoom");
    assert!(r.win.get_tom_on() && r.win.get_tom_view(), "Esc from the zoom left the Theory of Mind view (P-2)");
    r.key("\u{1b}");
    assert!(!r.win.get_tom_on(), "the second Esc did not leave the Theory of Mind view");
    r.key("t");
    r.key("8");
    assert!(r.win.get_zoomed());
    r.key("t");
    assert!(!r.win.get_tom_on() && !r.win.get_zoomed(), "T while magnified left a stale zoom");
}

#[test]
fn alt_shortcuts_and_menu_mnemonics() {
    let r = Rig::new();
    r.to_hero();
    let alt = |t: &str| r.win.invoke_key(t.into(), false, true, false, false, false, false);
    assert!(alt("t") && r.win.get_tom_on(), "Alt+T");
    assert!(alt("t") && !r.win.get_tom_on(), "Alt+T again");
    assert!(alt("g") && r.win.get_god_on(), "Alt+G");
    assert!(alt("s") && r.win.get_tells_on(), "Alt+S");
    use slint::Model;
    let menus = r.win.get_menus();
    let mut heads: Vec<String> = vec![];
    for d in menus.iter() {
        assert!(!d.mn.is_empty(), "heading {} has no letter", d.title);
        assert_eq!(format!("{}{}{}", d.pre, d.mn, d.post), d.title.to_string());
        heads.push(d.mn.to_lowercase());
        let mut own: Vec<String> = vec![];
        for it in d.items.iter().filter(|it| !it.separator) {
            assert!(!it.mn.is_empty(), "{} > {} has no letter", d.title, it.text);
            assert_eq!(format!("{}{}{}", it.pre, it.mn, it.post), it.text.to_string());
            own.push(it.mn.to_lowercase());
        }
        let n = own.len();
        own.sort();
        own.dedup();
        assert_eq!(own.len(), n, "{}: two items share a letter", d.title);
    }
    let n = heads.len();
    heads.sort();
    heads.dedup();
    assert_eq!(heads.len(), n, "two headings share a letter");
    for k in ["g", "s", "t"] {
        assert!(!heads.contains(&k.to_string()), "a heading takes Alt+{k}");
    }
    assert!(menus.iter().any(|d| d.title == "Review" && d.items.iter().any(|it| it.text == "Hand-class P&L")), "the & of P&L is shown");
    let help = menus.iter().position(|d| d.title == "Help").unwrap() as i32;
    let seq = r.win.get_menu_open_seq();
    assert!(alt("h"));
    assert_eq!((r.win.get_menu_open_which(), r.win.get_menu_open_seq()), (help, seq + 1), "Alt+H did not open Help");
    assert!(r.win.invoke_menu_letter(help, "h".into()), "H in the Help menu");
    assert!(r.win.get_card_open(), "H did not open Help");
    r.key("\u{1b}");
    assert!(!r.win.invoke_menu_letter(help, "q".into()), "a letter no item has does nothing");
}

#[test]
fn a1_text_size_steps_within_the_window_and_is_kept() {
    let r = Rig::new();
    let cfg = std::env::temp_dir().join(format!("poker_a1_cfg_{}", std::process::id()));
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &cfg) };
    r.st.borrow_mut().text_zoom = iq_ui::textzoom::TextZoom::load("poker", poker_ui::POKER_MIN_LAYOUT);
    let base = r.win.window().scale_factor();
    assert!(r.win.invoke_key("+".into(), true, false, false, false, false, false));
    assert!((r.win.window().scale_factor() - base * 1.1).abs() < 1e-3);
    for _ in 0..3 {
        assert!(r.win.invoke_key("+".into(), true, false, false, false, false, false));
    }
    assert!((r.st.borrow().text_zoom.zoom - 1.6).abs() < 1e-3, "{}", r.st.borrow().text_zoom.zoom);
    assert!(r.win.invoke_key("+".into(), true, false, false, false, false, false));
    assert!((r.st.borrow().text_zoom.zoom - 1.6).abs() < 1e-3);
    assert!(r.st.borrow().message.contains("Make the window bigger"), "{}", r.st.borrow().message);
    assert_eq!(std::fs::read_to_string(cfg.join("sgw/text_size_poker")).unwrap().trim(), "1.6");
    let w = &r.win;
    assert!(w.get_ps() < 0.95, "panel scale {}", w.get_ps());
    assert!(w.get_left_y() >= w.get_game_y() - 0.5, "the left seats cover the top bar");
    assert!(w.get_left_y() + w.get_seat_step() + 285.0 * w.get_ps() <= w.get_act_y() + 0.5, "the left seats run into the buttons");
    assert!(w.get_right_y() >= w.get_game_y() - 0.5 && w.get_right_y() + w.get_seat_step() + 285.0 * w.get_ps() <= w.get_act_y() + 0.5);
    for _ in 0..5 {
        assert!(r.win.invoke_key("-".into(), true, false, false, false, false, false));
    }
    assert!((r.win.window().scale_factor() - base * 0.9).abs() < 1e-3, "smaller text");
    assert!(r.win.invoke_key("0".into(), true, false, false, false, false, false));
    assert!((r.win.window().scale_factor() - base).abs() < 1e-3);
    use slint::Model;
    let view = r.win.get_menus().iter().find(|d| d.title == "View").expect("a View menu");
    let texts: Vec<String> = view.items.iter().map(|i| i.text.to_string()).collect();
    assert_eq!(texts[..3], ["Larger text", "Smaller text", "Normal text size (now 100%)"]);

    r.st.borrow_mut().win_mode = iq_ui::winmode::WinMode::load("poker");
    let f11 = iq_ui::winmode::f11();
    assert!(r.win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(r.win.window().is_fullscreen() && r.st.borrow().win_mode.is_full);
    assert!(iq_ui::winmode::WinMode::load("poker").full, "kept");
    let view = r.win.get_menus().iter().find(|d| d.title == "View").unwrap();
    assert!(view.items.iter().any(|i| i.text == "Full screen" && i.checked && i.key == "F11"), "View > Full screen shows F11");
    assert!(r.win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(!r.win.window().is_fullscreen() && !iq_ui::winmode::WinMode::load("poker").full);
    let vi = r.win.get_menus().iter().position(|d| d.title == "View").unwrap() as i32;
    assert!(r.win.invoke_menu_letter(vi, "w".into()), "W in the View menu");
    assert_eq!(r.win.window().size(), slint::PhysicalSize::new(1280, 720));
    assert_eq!(iq_ui::winmode::WinMode::load("poker").size, Some((1280, 720)));
    assert!(r.win.get_menus().iter().any(|d| d.items.iter().any(|i| i.text == "Window size: 1280 x 720")));
    let saved = std::fs::read_to_string(cfg.join("sgw/window_poker")).unwrap();
    r.st.borrow_mut().fullscreen_wanted = Some(1);
    poker_ui::padnav::run(&r.win, &r.st);
    assert_eq!(r.st.borrow().win_mode.seat, Some(1));
    assert!(!r.win.window().is_fullscreen() && !r.st.borrow().win_mode.is_full, "a seat's window is not full screen");
    assert!(r.win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(r.win.window().is_fullscreen(), "F11 in a seat's window");
    assert!(r.win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(!r.win.window().is_fullscreen());
    assert!(r.win.invoke_menu_letter(vi, "w".into()));
    assert_eq!(std::fs::read_to_string(cfg.join("sgw/window_poker")).unwrap(), saved, "nothing saved from a seat's window");
}
