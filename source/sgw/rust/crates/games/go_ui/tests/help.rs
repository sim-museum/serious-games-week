// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Instant;

use go_ui::help::{self, BOARD_KEYS, BoardAct, CONTEXTS, FILE_KEYS};
use go_ui::{App, MainWindow, refresh};
use go_ui::HelpData;
use iq_help::Device;
use iq_sgwplay::pads::SharedPads;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

static SERIAL: Mutex<()> = Mutex::new(());

fn event_of(chord: &str) -> (String, bool, bool) {
    let (ctrl, shift, key) = if let Some(k) = chord.strip_prefix("Ctrl+") {
        (true, false, k)
    } else if let Some(k) = chord.strip_prefix("Shift+") {
        (false, true, k)
    } else {
        (false, false, chord)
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
        "Pause" => special(Key::Pause),
        "Enter" => "\n".into(),
        "Space" => " ".into(),
        "`" if shift => "~".into(),
        f if f.starts_with('F') && f.len() > 1 => {
            let n: usize = f[1..].parse().unwrap();
            special([Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12][n - 1])
        }
        l if l.len() == 1 && shift => l.to_uppercase(),
        l => l.to_lowercase(),
    };
    (text, ctrl, shift)
}

fn universe() -> Vec<String> {
    let mut keys: Vec<String> = ('A'..='Z').map(|c| c.to_string()).collect();
    keys.extend(('0'..='9').map(|c| c.to_string()));
    keys.extend(["`", "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Delete", "Insert", "Pause", "Enter", "Space"].map(String::from));
    keys.extend((2..=12).filter(|n| *n != 11).map(|n| format!("F{n}")));
    let mut out = Vec::new();
    for k in keys {
        for m in ["", "Shift+", "Ctrl+"] {
            if m == "Shift+" && k.len() == 1 && k.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            out.push(format!("{m}{k}"));
        }
    }
    out
}

#[test]
fn the_key_tables_are_what_the_key_handler_does() {
    let mut checked = 0;
    for chord in universe() {
        let (text, ctrl, shift) = event_of(&chord);
        let raw = help::board_key_raw(&text, ctrl, shift);
        assert_eq!(raw, help::lookup(BOARD_KEYS, &chord), "board key {chord}: the handler and the help's table differ");
        let raw = help::file_key_raw(&text, ctrl, shift);
        assert_eq!(raw, help::lookup(FILE_KEYS, &chord), "file key {chord}: the handler and the help's table differ");
        checked += 1;
    }
    assert!(checked > 150);
    for (keys, act, what) in BOARD_KEYS.iter().chain(FILE_KEYS.iter()) {
        for k in keys.iter() {
            let (t, c, s) = event_of(k);
            let got = if BOARD_KEYS.iter().any(|e| e.2 == *what && e.1 == *act) { help::board_key_raw(&t, c, s) } else { help::file_key_raw(&t, c, s) };
            assert_eq!(got, Some(*act), "{k} ({what})");
        }
    }
    let _ = BoardAct::Ponder;
}

#[test]
fn every_context_has_a_topic_and_every_command_is_on_the_map() {
    let book = help::book("the card");
    let ctx: Vec<(&str, Vec<iq_help::Binding>)> = CONTEXTS.iter().map(|c| (*c, help::bindings(c, false))).collect();
    assert_eq!(iq_help::audit(&book, &ctx), Vec::<String>::new());
    let guest = vec![("net", help::bindings("net", true))];
    assert_eq!(iq_help::audit(&book, &guest), Vec::<String>::new());
    use go_ui::forms::FormId::*;
    for f in [Players, Ai, Clock, Teacher, Settings, Network, Learn, Report, TreeMenu, NewGame, SaveAs, ReAnalyze, Tsumego, Recovery] {
        assert!(CONTEXTS.contains(&help::form_context(f).as_str()), "{f:?}");
    }
    let k = book.find("commands.card").unwrap();
    assert_eq!(book.topics[k].body, "the card");
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let home = std::env::temp_dir().join(format!("go_help_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
            std::env::set_var("SGW_SCREENS", "1");
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = go_ui::build();
        win.window().set_size(LogicalSize::new(1600.0, 960.0));
        win.show().unwrap();
        win.invoke_focus_host();
        let pads = SharedPads::new();
        pads.plug("p1", "Pad one");
        {
            let mut a = st.borrow_mut();
            a.engine_allowed = false;
            a.cfg.path = None;
            a.pad_source = Box::new(pads.clone());
        }
        Rig { win, st, pads }
    }
    fn pad(&self, name: &str) {
        self.pads.press("p1", name);
        self.st.borrow_mut().pump_pads(Instant::now());
        go_ui::padnav::run(&self.win, &self.st);
        refresh(&self.win, &self.st);
    }
    fn key(&self, k: Key) {
        self.text(&String::from(char::from(k)));
    }
    fn text(&self, t: &str) {
        let t: slint::SharedString = t.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn help(&self) -> HelpData<'_> {
        self.win.global::<HelpData>()
    }
}


#[test]
fn f1_opens_the_help_on_this_screen_and_the_keyboard_alone_moves_through_it() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("keys");
    r.st.borrow_mut().controls = iq_sgwplay::controls::Controls::Keyboard;
    refresh(&r.win, &r.st);
    r.key(Key::F1);
    assert!(r.win.get_card_open(), "F1 opens the help");
    assert_eq!(r.st.borrow().help.context_id(), "play");
    assert_eq!(r.help().get_page(), 0);
    assert_eq!(r.help().get_ctx_title(), "Playing a game");
    r.text("\t");
    assert_eq!(r.help().get_page(), 1);
    assert_eq!(r.st.borrow().help.view().map.device, Device::Keyboard);
    assert!(r.st.borrow().help.view().map.legend.iter().any(|l| l.keys == "P / Shift+P" && l.action == "pass"));
    r.key(Key::RightArrow);
    assert_eq!(r.st.borrow().help.view().map.device, Device::Mouse);
    r.text("3");
    assert_eq!(r.help().get_page(), 2);
    assert_eq!(r.help().get_topic_title(), "Playing a game");
    r.key(Key::LeftArrow);
    assert_eq!(r.help().get_topic_title(), "How to play");
    r.key(Key::DownArrow);
    r.text("\n");
    assert!(r.help().get_reading());
    r.text("\u{8}");
    assert!(!r.help().get_reading());
    let before = r.st.borrow().game.current;
    r.text("p");
    assert_eq!(r.st.borrow().game.current, before);
    r.key(Key::Escape);
    assert!(!r.win.get_card_open() && !r.st.borrow().help.open);
    r.key(Key::Escape);
    assert!(r.win.get_menu_open());
    r.key(Key::F1);
    assert_eq!(r.st.borrow().help.context_id(), "menu");
    r.key(Key::F1);
    assert!(!r.win.get_card_open(), "F1 again closes it");
}

#[test]
fn the_pad_and_the_mouse_move_through_the_help_and_forms_have_their_context() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("pad");
    r.st.borrow_mut().controls = iq_sgwplay::controls::Controls::Pad;
    refresh(&r.win, &r.st);
    r.pad("back");
    assert!(r.win.get_card_open(), "the pad's Back opens the help");
    assert_eq!(r.st.borrow().help.view().devices[r.st.borrow().help.view().device], Device::Pad, "a pad player's map opens on the pad");
    r.pad("rb");
    assert_eq!(r.help().get_page(), 1);
    assert!(r.st.borrow().help.view().map.live().count() >= 6, "the pad's live buttons are lit");
    r.pad("rb");
    assert_eq!(r.help().get_page(), 2);
    r.pad("up");
    r.pad("a");
    r.pad("b");
    r.pad("back");
    assert!(!r.win.get_card_open(), "Back closes it");
    r.st.borrow_mut().controls = iq_sgwplay::controls::Controls::Keyboard;
    r.win.invoke_menu_activated(go_ui::C_HELP as i32);
    refresh(&r.win, &r.st);
    assert!(r.win.get_card_open(), "Help in the menu opens the help");
    r.help().invoke_clicked("page".into(), 2);
    assert_eq!(r.help().get_page(), 2);
    r.help().invoke_clicked("row".into(), 0);
    assert_eq!(r.help().get_cursor(), 0);
    r.help().invoke_clicked("close".into(), 0);
    assert!(!r.win.get_card_open());
    r.st.borrow_mut().open_form(go_ui::forms::FormId::NewGame);
    refresh(&r.win, &r.st);
    r.key(Key::F1);
    assert_eq!(r.st.borrow().help.context_id(), "form.newgame");
    assert_eq!(r.help().get_ctx_title(), "New Game");
    r.key(Key::Escape);
    assert!(!r.st.borrow().help.open);
    assert!(r.st.borrow().form.is_some(), "Esc closed the help, not the form");
}
