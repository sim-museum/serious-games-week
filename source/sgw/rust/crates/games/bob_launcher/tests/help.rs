// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;

use bob_launcher::app::{pad_events, refresh, App, HelpData, LauncherWindow};
use bob_launcher::help::{self, CONTEXTS};
use bob_launcher::model::{translate, KeyAct, Screen, State};
use iq_help::Device;
use slint::platform::Key;
use slint::ComponentHandle;

static SERIAL: Mutex<()> = Mutex::new(());

fn event_of(chord: &str) -> (String, bool, bool) {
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
        f if f.starts_with('F') && f.len() > 1 => {
            let n: usize = f[1..].parse().unwrap();
            special([Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12][n - 1])
        }
        l if l.len() == 1 && shift => l.to_uppercase(),
        l => l.to_lowercase(),
    };
    (text, ctrl, alt)
}

fn universe() -> Vec<String> {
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
        let (text, ctrl, alt) = event_of(&chord);
        let got = match translate(&text, ctrl, alt, false) {
            KeyAct::Ignore => None,
            KeyAct::Letter(c) => Some(KeyAct::Letter(c.to_ascii_lowercase())),
            KeyAct::Alt(c) => Some(KeyAct::Alt(c.to_ascii_lowercase())),
            a => Some(a),
        };
        assert_eq!(got, help::lookup(&chord), "{chord}: the handler and the help's table differ");
        checked += 1;
    }
    assert!(checked > 200, "{checked}");
    for (keys, act) in help::KEYS {
        for k in keys.iter() {
            let (t, c, a) = event_of(k);
            assert_eq!(translate(&t, c, a, false), *act, "{k}");
        }
    }
}

fn state(tag: &str) -> State {
    let x = std::env::temp_dir().join(format!("bobl_help_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    let mut st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, None);
    st.joys.clear();
    st
}

#[test]
fn every_context_has_a_topic_and_every_command_is_on_the_map() {
    let mut st = state("audit");
    let book = help::book(&mut st);
    let mut ctx: Vec<(&str, Vec<iq_help::Binding>)> = CONTEXTS.iter().map(|c| (*c, help::bindings(&mut st, c, true))).collect();
    ctx.push(("room", help::bindings(&mut st, "room", false)));
    ctx.extend(bob_screens::help::screen_contexts());
    assert_eq!(iq_help::audit(&book, &ctx), Vec::<String>::new());
    for s in [Screen::Quick, Screen::Campaign, Screen::Load, Screen::Replay, Screen::Settings, Screen::Menu, Screen::Seat, Screen::Running, Screen::Controls] {
        st.screen = s;
        assert!(CONTEXTS.contains(&help::screen_context(&st)), "{s:?}");
    }
    assert_eq!(book.topics[book.find("commands.card").unwrap()].body, bob_launcher::app::CARD_GAME_LINES);
    assert!(book.find("commands.card_screens").is_some() && book.find("commands.flying").is_some() && book.find("commands.quick").is_some());
    st.screen = Screen::Quick;
    let q = help::bindings(&mut st, "quick", true);
    assert!(q.iter().any(|b| b.keys == ["Alt+Q"] && b.action == "show Quick mission"), "{q:?}");
    assert!(q.iter().any(|b| b.keys == ["F"] && b.action == "Fly the mission"), "{q:?}");
    let f = help::bindings(&mut st, "flying", true);
    for d in [Device::Keyboard, Device::Pad, Device::Stick] {
        assert!(f.iter().any(|b| b.device == d), "{d:?}");
    }
    assert_eq!(help::devices("flying", false), vec![Device::Keyboard, Device::Pad, Device::Stick]);
}

fn rig(tag: &str) -> (LauncherWindow, Rc<RefCell<App>>) {
    thread_local!(static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if !INIT.with(|i| i.replace(true)) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let app = Rc::new(RefCell::new(App::new(state(tag))));
    app.borrow_mut().win_mode = iq_ui::winmode::WinMode::load(&format!("bob_help_test_{}", std::process::id()));
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    bob_launcher::app::wire(&win, &app);
    refresh(&win, &mut app.borrow_mut());
    (win, app)
}

fn key(win: &LauncherWindow, k: Key) -> bool {
    win.invoke_key(String::from(char::from(k)).into(), false, false, false)
}

fn text(win: &LauncherWindow, t: &str) -> bool {
    win.invoke_key(t.into(), false, false, false)
}

#[test]
fn f1_opens_the_help_on_this_screen_and_the_keyboard_alone_moves_through_it() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (win, app) = rig("keys");
    let g = win.global::<HelpData>();
    assert!(key(&win, Key::F1));
    assert!(win.get_card_open(), "F1 opens the help");
    assert_eq!(app.borrow().help.context_id(), "quick");
    assert_eq!(g.get_page(), 0);
    assert_eq!(g.get_ctx_title(), "Quick mission");
    text(&win, "\t");
    assert_eq!(g.get_page(), 1);
    assert_eq!(app.borrow().help.view().map.device, Device::Keyboard);
    assert!(app.borrow().help.view().map.legend.iter().any(|l| l.keys == "Alt+C" && l.action == "show Campaign"));
    key(&win, Key::RightArrow);
    assert_eq!(app.borrow().help.view().map.device, Device::Mouse);
    text(&win, "3");
    assert_eq!(g.get_page(), 2);
    assert_eq!(g.get_topic_title(), "Quick mission");
    key(&win, Key::LeftArrow);
    assert_eq!(g.get_topic_title(), "The launcher's screens");
    key(&win, Key::DownArrow);
    text(&win, "\n");
    assert!(g.get_reading());
    text(&win, "\u{8}");
    assert!(!g.get_reading());
    win.invoke_key("c".into(), false, true, false);
    text(&win, "\n");
    assert_eq!(app.borrow().st.screen, Screen::Quick);
    assert!(app.borrow().st.cmd.is_none() && app.borrow().game.is_none());
    key(&win, Key::Escape);
    assert!(!win.get_card_open() && !app.borrow().help.open);
    app.borrow_mut().st.set_screen(Screen::Campaign);
    app.borrow_mut().st.camp_step = 1;
    refresh(&win, &mut app.borrow_mut());
    key(&win, Key::F1);
    assert_eq!(app.borrow().help.context_id(), "campaign.period");
    key(&win, Key::F1);
    assert!(!win.get_card_open(), "F1 again closes it");
    assert_eq!(app.borrow().st.camp_step, 1, "the keys stayed in the help");
}

#[test]
fn the_pad_the_menu_and_the_mouse_move_through_the_help() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (win, app) = rig("pad");
    let g = win.global::<HelpData>();
    let pad = |n: &str| pad_events(&win, &mut app.borrow_mut(), vec![iq_pad::dev::PadEvent { pad: String::new(), name: n.into(), repeat: false }]);
    app.borrow_mut().st.set_screen(Screen::Settings);
    pad("back");
    assert!(win.get_card_open(), "the pad's Back opens the help");
    assert_eq!(app.borrow().help.context_id(), "settings");
    let v = app.borrow().help.view();
    assert_eq!(v.devices[v.device], Device::Pad, "a pad player's map opens on the pad");
    pad("rb");
    assert_eq!(g.get_page(), 1);
    assert!(app.borrow().help.view().map.live().count() >= 6, "the pad's live buttons are lit");
    pad("rb");
    assert_eq!(g.get_page(), 2);
    pad("up");
    pad("a");
    pad("b");
    pad("back");
    assert!(!win.get_card_open(), "Back closes it");
    assert_eq!(app.borrow().st.screen, Screen::Settings, "the pad's presses stayed in the help");
    app.borrow_mut().st.set_screen(Screen::Menu);
    let i = app.borrow().st.rows().iter().position(|r| r.id == "card").unwrap();
    app.borrow_mut().st.use_row(i);
    refresh(&win, &mut app.borrow_mut());
    assert!(win.get_card_open());
    assert_eq!(app.borrow().help.context_id(), "menu");
    g.invoke_clicked("page".into(), 2);
    assert_eq!(g.get_page(), 2);
    g.invoke_clicked("row".into(), 0);
    assert_eq!(g.get_cursor(), 0);
    g.invoke_clicked("close".into(), 0);
    assert!(!win.get_card_open() && !app.borrow().help.open);
    app.borrow_mut().st.set_screen(Screen::Controls);
    refresh(&win, &mut app.borrow_mut());
    key(&win, Key::F1);
    assert_eq!(app.borrow().help.context_id(), "controls");
    key(&win, Key::Escape);
    assert_eq!(app.borrow().st.screen, Screen::Controls, "Esc closed the help, not the screen");
}
