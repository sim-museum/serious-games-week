// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;

static SERIAL: Mutex<()> = Mutex::new(());

use bob_screens::app::{pad_events, refresh, App, ScreenWindow};
use bob_screens::help::{self, KeyAct, CONTEXTS};
use bob_screens::proto::{sample, ScreenData, SCREENS};
use bob_screens::app::HelpData;
use iq_help::Device;
use slint::platform::Key;
use slint::ComponentHandle;

pub fn event_of(chord: &str) -> (String, bool, bool, bool) {
    let (ctrl, alt, shift, key) = if let Some(k) = chord.strip_prefix("Ctrl+") {
        (true, false, false, k)
    } else if let Some(k) = chord.strip_prefix("Alt+") {
        (false, true, false, k)
    } else if let Some(k) = chord.strip_prefix("Shift+") {
        (false, false, true, k)
    } else {
        (false, false, false, chord)
    };
    let special = |k: Key| String::from(char::from(k));
    let text = match key {
        "Left" => special(Key::LeftArrow),
        "Right" => special(Key::RightArrow),
        "Up" => special(Key::UpArrow),
        "Down" => special(Key::DownArrow),
        "Home" => special(Key::Home),
        "End" => special(Key::End),
        "PageUp" => special(Key::PageUp),
        "PageDown" => special(Key::PageDown),
        "Delete" => special(Key::Delete),
        "Insert" => special(Key::Insert),
        "Backspace" => special(Key::Backspace),
        "Tab" if shift => special(Key::Backtab),
        "Tab" => special(Key::Tab),
        "Esc" => special(Key::Escape),
        "Enter" => "\n".into(),
        "Space" => " ".into(),
        "=" => "=".into(),
        "-" => "-".into(),
        f if f.starts_with('F') && f.len() > 1 => {
            let n: usize = f[1..].parse().unwrap();
            special([Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12][n - 1])
        }
        l if l.len() == 1 && shift => l.to_uppercase(),
        l => l.to_lowercase(),
    };
    (text, ctrl, alt, shift)
}

pub fn universe() -> Vec<String> {
    let mut keys: Vec<String> = ('A'..='Z').map(|c| c.to_string()).collect();
    keys.extend(('0'..='9').map(|c| c.to_string()));
    keys.extend(["=", "-", "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Delete", "Insert", "Backspace", "Tab", "Esc", "Enter", "Space"].map(String::from));
    keys.extend((1..=12).filter(|n| *n != 11).map(|n| format!("F{n}")));
    let mut out = Vec::new();
    for k in keys {
        for m in ["", "Shift+", "Ctrl+", "Alt+"] {
            if m == "Shift+" && k.len() == 1 && !k.chars().all(|c| c.is_ascii_alphabetic()) {
                continue;
            }
            out.push(format!("{m}{k}"));
        }
    }
    out
}

#[test]
fn the_key_table_is_what_the_key_handler_does() {
    let mut checked = 0;
    for chord in universe() {
        let (text, ctrl, alt, _) = event_of(&chord);
        let got = match help::translate(&text, ctrl, alt) {
            KeyAct::Ignore => None,
            KeyAct::Letter(c) => Some(KeyAct::Letter(c.to_ascii_lowercase())),
            a => Some(a),
        };
        assert_eq!(got, help::lookup(&chord), "{chord}: the handler and the help's table differ");
        checked += 1;
    }
    assert!(checked > 200, "{checked}");
    for (keys, act) in help::KEYS {
        for k in keys.iter() {
            let (t, c, a, _) = event_of(k);
            assert_eq!(help::translate(&t, c, a), *act, "{k}");
        }
    }
}

#[test]
fn every_screen_has_a_context_and_every_command_is_on_the_map() {
    for s in SCREENS {
        assert!(CONTEXTS.contains(&s), "screen {s} has no context");
    }
    let ctx = help::screen_contexts();
    let missing: Vec<&&str> = CONTEXTS.iter().filter(|c| !ctx.iter().any(|(x, _)| x == *c)).collect();
    assert!(missing.is_empty(), "no sample state for {missing:?}");
    let book = help::book();
    let mut all = ctx.clone();
    all.push(("flying", help::flight_bindings()));
    assert_eq!(iq_help::audit(&book, &all), Vec::<String>::new());
    for (c, _) in &ctx {
        assert_eq!(help::context_of(&help::sample_state(c).unwrap()), *c);
    }
    assert_eq!(book.topics[book.find("commands.card").unwrap()].body, help::LAUNCHER_CARD);
    assert_eq!(book.topics[book.find("commands.card_screens").unwrap()].body, bob_screens::app::CARD_LINES);
    let f = &book.topics[book.find("commands.flying").unwrap()].body;
    assert!(f.contains("Ctrl+S: start the engine") && f.contains("Gamepad:") && f.contains("Flight stick:"), "{f}");
    let d = help::sample_state("debrief").unwrap();
    assert!(help::bindings(&d).iter().any(|b| b.keys.contains(&"Alt+O".to_string()) && b.action == "OK"));
}

fn rig(screen: &str) -> (ScreenWindow, Rc<RefCell<App>>) {
    let x = std::env::temp_dir().join(format!("bobs_help_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&x);
        std::env::set_var("XDG_CONFIG_HOME", &x);
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
    }
    thread_local!(static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if !INIT.with(|i| i.replace(true)) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    let app = Rc::new(RefCell::new(App::new(-1)));
    bob_screens::app::wire(&win, &app);
    app.borrow_mut().show(1, ScreenData::parse(screen, &sample(screen).unwrap()).unwrap());
    refresh(&win, &mut app.borrow_mut());
    (win, app)
}

fn key(win: &ScreenWindow, k: Key) -> bool {
    win.invoke_key(String::from(char::from(k)).into(), false, false, false)
}

fn text(win: &ScreenWindow, t: &str) -> bool {
    win.invoke_key(t.into(), false, false, false)
}

#[test]
fn f1_opens_the_help_on_this_screen_and_the_keyboard_alone_moves_through_it() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (win, app) = rig("debrief");
    let g = win.global::<HelpData>();
    assert!(key(&win, Key::F1));
    assert!(win.get_card_open(), "F1 opens the help");
    assert_eq!(app.borrow().help.help.context_id(), "debrief");
    assert_eq!(g.get_page(), 0);
    assert_eq!(g.get_ctx_title(), "The debrief");
    text(&win, "\t");
    assert_eq!(g.get_page(), 1);
    assert_eq!(app.borrow().help.help.view().map.device, Device::Keyboard);
    assert!(app.borrow().help.help.view().map.legend.iter().any(|l| l.keys == "Alt+O / O" && l.action == "OK"), "{:?}", app.borrow().help.help.view().map.legend);
    key(&win, Key::RightArrow);
    assert_eq!(app.borrow().help.help.view().map.device, Device::Mouse);
    text(&win, "3");
    assert_eq!(g.get_page(), 2);
    assert_eq!(g.get_topic_title(), "The debrief");
    key(&win, Key::LeftArrow);
    assert_eq!(g.get_topic_title(), "The day's screens");
    key(&win, Key::DownArrow);
    text(&win, "\n");
    assert!(g.get_reading());
    text(&win, "\u{8}");
    assert!(!g.get_reading());
    text(&win, "o");
    assert!(app.borrow().st.is_some(), "the screen is still up");
    key(&win, Key::Escape);
    assert!(!win.get_card_open() && !app.borrow().help.help.open);
    assert!(app.borrow().st.is_some());
    key(&win, Key::F1);
    assert!(win.get_card_open());
    key(&win, Key::F1);
    assert!(!win.get_card_open(), "F1 again closes it");
}

#[test]
fn the_pad_and_the_mouse_move_through_the_help_and_tables_and_typing_have_their_context() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (win, app) = rig("squadlist");
    let g = win.global::<HelpData>();
    let pad = |n: &str| pad_events(&win, &mut app.borrow_mut(), vec![iq_pad::dev::PadEvent { pad: String::new(), name: n.into(), repeat: false }]);
    pad("back");
    assert!(win.get_card_open(), "the pad's Back opens the help");
    assert_eq!(app.borrow().help.help.context_id(), "squadlist");
    let v = app.borrow().help.help.view();
    assert_eq!(v.devices[v.device], Device::Pad, "a pad player's map opens on the pad");
    pad("rb");
    assert_eq!(g.get_page(), 1);
    assert!(app.borrow().help.help.view().map.live().count() >= 5, "the pad's live buttons are lit");
    pad("rb");
    assert_eq!(g.get_page(), 2);
    pad("up");
    pad("a");
    pad("b");
    pad("back");
    assert!(!win.get_card_open(), "Back closes it");
    assert!(app.borrow().st.is_some(), "the pad's presses did not reach the table");
    key(&win, Key::F1);
    g.invoke_clicked("page".into(), 2);
    assert_eq!(g.get_page(), 2);
    g.invoke_clicked("row".into(), 0);
    assert_eq!(g.get_cursor(), 0);
    g.invoke_clicked("close".into(), 0);
    assert!(!win.get_card_open() && !app.borrow().help.help.open);
    app.borrow_mut().st.as_mut().unwrap().view.dossier = true;
    key(&win, Key::F1);
    assert_eq!(app.borrow().help.help.context_id(), "detail");
    key(&win, Key::Escape);
    assert!(app.borrow().st.as_ref().unwrap().view.dossier, "Esc closed the help, not the details");
    let (win, app) = rig("textentry");
    let st = help::sample_state("typing").unwrap();
    app.borrow_mut().st = Some(st);
    refresh(&win, &mut app.borrow_mut());
    key(&win, Key::F1);
    assert_eq!(app.borrow().help.help.context_id(), "typing");
    assert_eq!(win.global::<HelpData>().get_ctx_title(), "Typing a name");
    key(&win, Key::Escape);
    assert!(app.borrow().st.as_ref().unwrap().text_editing(), "still typing");
}
