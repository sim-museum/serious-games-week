// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Instant;

use iq_help::Device;
use iq_sgwplay::pads::SharedPads;
use kramnik::Mode;
use kramnik_ui::dialogs::{self, ACADEMY, PRACTICE, PUZZLES, TOUR, Top};
use kramnik_ui::help::{self, CONTEXTS, HelpWin, MAIN_KEYS, NET_KEYS, SOLO_KEYS, VIEWER_KEYS, VIEWER_OWN_KEYS};
use kramnik_ui::play::Confirm;
use kramnik_ui::{App, HelpData, MainWindow, refresh};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

static SERIAL: Mutex<()> = Mutex::new(());

fn event_of(chord: &str) -> (String, bool, bool) {
    let mut key = chord;
    let (mut ctrl, mut shift) = (false, false);
    loop {
        if let Some(k) = key.strip_prefix("Ctrl+") {
            ctrl = true;
            key = k;
        } else if let Some(k) = key.strip_prefix("Shift+") {
            shift = true;
            key = k;
        } else {
            break;
        }
    }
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
        "Esc" => special(Key::Escape),
        "Backspace" => special(Key::Backspace),
        "Enter" => "\n".into(),
        "Space" => " ".into(),
        "Tab" => "\t".into(),
        "=" if shift => "+".into(),
        "+" => "+".into(),
        "-" if shift => "_".into(),
        f if f.starts_with('F') && f.len() > 1 => {
            let n: usize = f[1..].parse().unwrap();
            special([Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12][n - 1])
        }
        l if l.len() == 1 && shift => l.to_uppercase(),
        l => l.to_lowercase(),
    };
    (text, ctrl, shift)
}

fn universe(mods: &[&str]) -> Vec<String> {
    let mut keys: Vec<String> = ('A'..='Z').map(|c| c.to_string()).collect();
    keys.extend(('0'..='9').map(|c| c.to_string()));
    keys.extend(["`", "=", "-", "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Delete", "Insert", "Enter", "Space", "Tab", "Esc", "Backspace"].map(String::from));
    keys.extend((1..=12).filter(|n| *n != 11).map(|n| format!("F{n}")));
    let mut out = Vec::new();
    for k in keys {
        for m in mods {
            if *m == "Shift+" && k.len() == 1 && k.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            out.push(format!("{m}{k}"));
        }
    }
    out
}

#[test]
fn the_main_key_table_is_what_the_key_handler_does() {
    let mut checked = 0;
    for net in [false, true] {
        let table = help::main_keys(net);
        for chord in universe(&["", "Shift+", "Ctrl+"]) {
            let (text, ctrl, shift) = event_of(&chord);
            let raw = help::main_key_raw(&text, ctrl, false, shift, net);
            let want = if chord == "Shift+-" { None } else { help::lookup(&table, &chord) };
            assert_eq!(raw, want, "{chord} (network game: {net}): the handler and the help's table differ");
            checked += 1;
        }
        for (keys, act, what) in &table {
            for k in keys.iter() {
                let (t, c, s) = event_of(k);
                assert_eq!(help::main_key_raw(&t, c, false, s, net), Some(*act), "{k} ({what})");
            }
        }
    }
    assert!(checked > 300);
    assert!(SOLO_KEYS.iter().chain(NET_KEYS).chain(MAIN_KEYS).count() >= 9);
}

#[test]
fn the_viewer_key_tables_are_what_the_viewer_window_does() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    i_slint_backend_testing::init_no_event_loop();
    let w = kramnik_ui::GameViewerWindow::new().unwrap();
    w.show().unwrap();
    let got: Rc<RefCell<Vec<&'static str>>> = Rc::new(RefCell::new(Vec::new()));
    macro_rules! rec {
        ($on:ident, $name:literal $(, $arg:ident)*) => {{
            let g = got.clone();
            w.$on(move |$($arg),*| { $(let _ = $arg;)* g.borrow_mut().push($name); });
        }};
    }
    rec!(on_back, "back");
    rec!(on_next, "next");
    rec!(on_first, "first");
    rec!(on_last, "last");
    rec!(on_enter, "enter");
    rec!(on_leave, "leave");
    rec!(on_prev_marked, "prev-marked");
    rec!(on_next_marked, "next-marked");
    rec!(on_engine_move, "engine-move");
    rec!(on_auto_toggle, "auto-toggle");
    rec!(on_explain, "explain");
    rec!(on_cursor_toggle, "cursor-toggle");
    rec!(on_close, "close");
    rec!(on_cursor_pick, "cursor-pick");
    rec!(on_cursor_step, "cursor-step", dx, dy);
    let keys: Vec<String> = universe(&["", "Shift+"]).into_iter().filter(|k| !k.ends_with("Tab")).collect();
    let mut checked = 0;
    for (own, table) in [(false, VIEWER_KEYS), (true, VIEWER_OWN_KEYS)] {
        w.set_cursor_on(own);
        for chord in &keys {
            let (text, _, _) = event_of(chord);
            got.borrow_mut().clear();
            let t: slint::SharedString = text.into();
            w.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            w.window().dispatch_event(WindowEvent::KeyReleased { text: t });
            let fired = got.borrow().first().copied();
            assert_eq!(fired, help::lookup_viewer(table, chord), "viewer key {chord} (own move: {own}): the window and the help's table differ");
            checked += 1;
        }
    }
    assert!(checked > 150);
}

#[test]
fn every_context_has_a_topic_and_every_command_is_on_the_map() {
    let book = help::book("the card");
    let ctx: Vec<(&str, Vec<iq_help::Binding>)> = CONTEXTS.iter().map(|c| (*c, help::bindings(c))).collect();
    assert_eq!(iq_help::audit(&book, &ctx), Vec::<String>::new());
    let k = book.find("commands.card").unwrap();
    assert_eq!(book.topics[k].body, "the card");
    for (id, _) in iq_help::SECTIONS {
        assert!(book.find(id).is_some(), "{id}");
    }
    let all: String = book.topics.iter().map(|t| t.body.as_str()).collect::<Vec<_>>().join("\n");
    for needle in [
        "You may capture your own pieces, anything except your own king",
        "That is the trap: every so often a self-capture turns a mate into no mate",
        "It never names the move.",
        "a ring marks each of your own pieces it could take",
        "You play with the keyboard and mouse (the Players menu changes it).",
    ] {
        assert!(all.contains(needle), "{needle}");
    }
}

#[test]
fn every_screen_box_and_window_has_its_context() {
    for d in 1..=9u8 {
        let c = help::dialog_context(d, Some(&Confirm::Resign)).unwrap_or_else(|| panic!("box {d}"));
        assert!(CONTEXTS.contains(&c), "{c}");
    }
    assert_eq!(help::dialog_context(0, None), None);
    for q in [Confirm::RatedUnfinished, Confirm::Resume(serde_json::Value::Null), Confirm::Experience(0), Confirm::Resign, Confirm::Blunder("x".into())] {
        assert!(CONTEXTS.contains(&help::question_context(Some(&q))), "{q:?}");
    }
    for t in [Top::Viewer, Top::Post, Top::Rating, Top::Academy(ACADEMY), Top::Academy(PUZZLES), Top::Academy(PRACTICE), Top::Academy(TOUR)] {
        for own in [false, true] {
            assert!(CONTEXTS.contains(&help::window_context(HelpWin::of_top(t), own)), "{t:?}");
        }
    }
    assert!(CONTEXTS.contains(&help::window_context(HelpWin::Tourney, false)));
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("ctx");
    let ctx = |r: &Rig| r.st.borrow().main_context(&r.win);
    for (mode, want) in [(Mode::Ai, "play.ai"), (Mode::Human, "play.human"), (Mode::SelfPlay, "play.self"), (Mode::Net, "net")] {
        r.st.borrow_mut().game.mode = mode;
        assert_eq!(ctx(&r), want);
    }
    r.st.borrow_mut().game.mode = Mode::Human;
    r.st.borrow_mut().review = Some(0);
    assert_eq!(ctx(&r), "review");
    r.st.borrow_mut().review = None;
    r.st.borrow_mut().game.over = Some(kramnik::Over::Resign { winner: kramnik::Color::B });
    assert_eq!(ctx(&r), "over");
    r.st.borrow_mut().game.over = None;
    for (d, c, want) in [(4u8, Some(Confirm::Experience(1)), "question.level"), (9, None, "handicap"), (3, None, "chooser"), (8, None, "threshold")] {
        {
            let mut a = r.st.borrow_mut();
            a.dialog = d;
            a.confirm = c;
        }
        assert_eq!(ctx(&r), want);
    }
    r.st.borrow_mut().dialog = 0;
    r.st.borrow_mut().confirm = None;
    r.st.borrow_mut().open_lobby(Some("local"));
    assert_eq!(ctx(&r), "lobby");
    r.st.borrow_mut().close_lobby();
    r.win.set_about_open(true);
    assert_eq!(ctx(&r), "about");
    r.win.set_about_open(false);
    r.key(Key::Escape);
    assert_eq!(ctx(&r), "menu");
    r.key(Key::Escape);
    r.st.borrow_mut().left = Some(iq_lobby::left::Leaving::now(iq_lobby::left::Left { name: "B".into(), colour: "Black".into(), at: "21:04".into(), move_no: 3, host: false, lost: false }));
    refresh(&r.win, &r.st);
    assert!(r.st.borrow().left_prompt_up());
    r.key(Key::F1);
    assert_eq!(r.st.borrow().help.context_id(), "left");
    r.key(Key::Escape);
    assert!(!r.st.borrow().help.open && r.st.borrow().left_prompt_up(), "Esc closed the help, the offer stays");
    r.st.borrow_mut().left = None;
    assert!(r.st.borrow_mut().start_hosting("Ann", 0, kramnik::Color::W, "", None));
    refresh(&r.win, &r.st);
    assert_eq!(ctx(&r), "room");
    r.st.borrow_mut().room_leave();
    refresh(&r.win, &r.st);
    assert_ne!(ctx(&r), "room");
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let home = std::env::temp_dir().join(format!("kramnik_help_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
            std::env::set_var("SGW_SCREENS", "1");
            std::env::set_var("SGW_OFF", "1");
        }
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = kramnik_ui::build();
        win.window().set_size(LogicalSize::new(1600.0, 960.0));
        win.show().unwrap();
        win.invoke_focus_host();
        let pads = SharedPads::new();
        pads.plug("p1", "Pad one");
        {
            let mut a = st.borrow_mut();
            let d = home.join("data");
            std::fs::create_dir_all(&d).unwrap();
            a.set_data_dir(&d);
            a.configure_engines(kramnik::uci_engine::EngineEnv::new(kramnik_ui::play::find_root()));
            a.pad_source = Box::new(pads.clone());
            a.pump_pads(Instant::now());
        }
        refresh(&win, &st);
        Rig { win, st, pads }
    }
    fn pad(&self, name: &str) {
        self.pads.press("p1", name);
        self.st.borrow_mut().pump_pads(Instant::now());
        if name == "back" {
            kramnik_ui::padnav::run(&self.win, &self.st);
            std::thread::sleep(iq_pad::buttons::CHORD_WINDOW + std::time::Duration::from_millis(30));
        }
        kramnik_ui::padnav::run(&self.win, &self.st);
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
    r.st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Keyboard);
    r.st.borrow_mut().game.mode = Mode::Ai;
    refresh(&r.win, &r.st);
    r.key(Key::F1);
    assert!(r.win.get_card_open(), "F1 opens the help");
    assert_eq!(r.st.borrow().help.context_id(), "play.ai");
    assert_eq!(r.help().get_page(), 0);
    assert_eq!(r.help().get_ctx_title(), "A game against the computer");
    assert!(r.help().get_ctx_text().contains("No move has been played yet."), "what the window knows: {}", r.help().get_ctx_text());
    assert!(r.win.get_card_text().contains("F4"));
    r.text("\t");
    assert_eq!(r.help().get_page(), 1);
    assert_eq!(r.st.borrow().help.view().map.device, Device::Keyboard);
    assert!(r.st.borrow().help.view().map.legend.iter().any(|l| l.keys == "F4" && l.action == "the analysis column on / off"));
    r.key(Key::RightArrow);
    assert_eq!(r.st.borrow().help.view().map.device, Device::Mouse);
    r.text("3");
    assert_eq!(r.help().get_page(), 2);
    assert_eq!(r.help().get_topic_title(), "A game against the computer");
    r.key(Key::LeftArrow);
    assert_eq!(r.help().get_topic_title(), "How to play");
    r.key(Key::DownArrow);
    r.text("\n");
    assert!(r.help().get_reading());
    r.text("\u{8}");
    assert!(!r.help().get_reading());
    let before = r.st.borrow().aids.visible;
    r.key(Key::F4);
    assert_eq!(r.st.borrow().aids.visible, before);
    r.key(Key::Escape);
    assert!(!r.win.get_card_open() && !r.st.borrow().help.open);
    r.key(Key::Escape);
    assert!(r.win.get_palette_open());
    r.key(Key::F1);
    assert_eq!(r.st.borrow().help.context_id(), "menu");
    r.key(Key::F1);
    assert!(!r.win.get_card_open(), "F1 again closes it");
    r.key(Key::Escape);
    r.st.borrow_mut().open_chooser();
    refresh(&r.win, &r.st);
    r.win.invoke_focus_host();
    r.key(Key::F1);
    assert_eq!(r.st.borrow().help.context_id(), "chooser");
    assert_eq!(r.help().get_ctx_title(), "Choosing your opponent");
    r.key(Key::Escape);
    assert!(!r.st.borrow().help.open);
    assert_eq!(r.st.borrow().dialog, 3, "Esc closed the help, not the box");
}

#[test]
fn the_pad_and_the_mouse_move_through_the_help_and_the_menus_open_it() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("pad");
    r.st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Pad);
    refresh(&r.win, &r.st);
    r.pad("back");
    assert!(r.win.get_card_open(), "the pad's Back opens the help");
    let v = r.st.borrow().help.view();
    assert_eq!(v.devices[v.device], Device::Pad, "a pad player's map opens on the pad");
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
    r.st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Keyboard);
    r.win.invoke_menu_activated(173);
    refresh(&r.win, &r.st);
    assert!(r.win.get_card_open(), "Help > Help opens the help");
    r.help().invoke_clicked("page".into(), 2);
    assert_eq!(r.help().get_page(), 2);
    r.help().invoke_clicked("row".into(), 0);
    assert_eq!(r.help().get_cursor(), 0);
    r.help().invoke_clicked("close".into(), 0);
    assert!(!r.win.get_card_open());
    r.key(Key::Escape);
    r.win.invoke_palette_edited("this screen".into());
    r.win.invoke_palette_activate(-1);
    refresh(&r.win, &r.st);
    assert!(r.st.borrow().help.open, "Help: this screen in the game menu opens the help");
    assert!(!r.st.borrow().help.context_id().starts_with("menu"), "on the board, not on the closed menu");
}

#[test]
fn the_academy_window_shows_its_own_help_with_the_lesson_open() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("academy");
    r.st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Keyboard);
    r.st.borrow_mut().open_academy();
    refresh(&r.win, &r.st);
    assert_eq!(dialogs::top_window(), Some(Top::Academy(ACADEMY)));
    let f1: slint::SharedString = String::from(char::from(Key::F1)).into();
    dialogs::with_academy_window(ACADEMY, |w| {
        w.window().dispatch_event(WindowEvent::KeyPressed { text: f1.clone() });
        w.window().dispatch_event(WindowEvent::KeyReleased { text: f1.clone() });
    });
    refresh(&r.win, &r.st);
    assert!(r.st.borrow().help.open);
    assert_eq!(r.st.borrow().help_win, HelpWin::Academy(ACADEMY));
    assert_eq!(r.st.borrow().help.context_id(), "academy");
    assert!(!r.win.get_card_open(), "not over the main window");
    let (open, text, title) = dialogs::with_academy_window(ACADEMY, |w| {
        let g = w.global::<HelpData>();
        (w.get_help_open(), g.get_ctx_text().to_string(), g.get_ctx_title().to_string())
    })
    .unwrap();
    assert!(open, "the Academy window shows the help");
    assert_eq!(title, "The Academy: a lesson");
    let n = kramnik::lessons::lessons().len();
    assert!(text.contains(&format!("lesson 1 of {n}, \"Two new rules\"")), "the lesson open: {text}");
    let send = |t: &str| {
        let t: slint::SharedString = t.into();
        dialogs::with_academy_window(ACADEMY, |w| {
            w.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            w.window().dispatch_event(WindowEvent::KeyReleased { text: t.clone() });
        });
        refresh(&r.win, &r.st);
    };
    send("\t");
    assert_eq!(r.st.borrow().help.page(), 1);
    send(&String::from(char::from(Key::Escape)));
    assert!(!r.st.borrow().help.open);
    assert_eq!(dialogs::with_academy_window(ACADEMY, |w| w.get_help_open()), Some(false));
    assert_eq!(dialogs::top_window(), Some(Top::Academy(ACADEMY)), "Esc closed the help, the window stays");
    r.st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Pad);
    r.pad("back");
    assert_eq!(r.st.borrow().help_win, HelpWin::Academy(ACADEMY));
    assert!(r.st.borrow().help.open);
    r.pad("b");
    assert!(!r.st.borrow().help.open);
    r.pad("back");
    dialogs::hide_academy(ACADEMY);
    refresh(&r.win, &r.st);
    assert!(!r.st.borrow().help.open && !r.st.borrow().card_open);
}
