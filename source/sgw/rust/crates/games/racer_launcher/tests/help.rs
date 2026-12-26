// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::rc::Rc;

use iq_help::Device;
use racer_launcher::help::{self, CONTEXTS, DASH_KEYS};
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer::{self, Ctx, Out, PAGES};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, CalState, DashState, DriveState, HelpData, PadState};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, SharedString};

const W: u32 = 1100;
const H: u32 = 760;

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
        "Enter" => "\n".into(),
        "Space" => " ".into(),
        "Tab" => "\t".into(),
        "Esc" => "\u{1b}".into(),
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
    keys.extend(["Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Delete", "Enter", "Space", "Tab", "Esc"].map(String::from));
    keys.extend((2..=12).filter(|n| *n != 11).map(|n| format!("F{n}")));
    let mut out = Vec::new();
    for k in keys {
        for m in ["", "Shift+", "Ctrl+"] {
            if m != "" && k.len() == 1 && k.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            out.push(format!("{m}{k}"));
        }
    }
    out
}

#[test]
fn every_context_has_a_topic_and_every_command_is_on_the_map() {
    let book = help::book();
    let ctx: Vec<(&str, Vec<iq_help::Binding>)> = CONTEXTS.iter().map(|c| (*c, help::bindings(c))).collect();
    assert_eq!(iq_help::audit(&book, &ctx), Vec::<String>::new());
    for (page, _) in PAGES {
        assert!(CONTEXTS.contains(&page), "{page}");
    }
    let race = help::bindings("race");
    for d in [Device::Keyboard, Device::Mouse, Device::Pad, Device::Wheel, Device::Stick] {
        assert!(race.iter().any(|b| b.device == d), "the race has {d:?} commands");
    }
    assert!(race.iter().any(|b| b.device == Device::Pad && b.keys == ["RT"] && b.action == "throttle"), "the gamepad's throttle is the right trigger");
    assert!(race.iter().any(|b| b.device == Device::Wheel && b.keys == ["PaddleRight"] && b.action == "shift up"));
    let drive = help::bindings("drive");
    for d in [Device::Keyboard, Device::Mouse, Device::Pad, Device::Wheel, Device::Stick] {
        assert!(drive.iter().any(|b| b.device == d), "the Drive screen has {d:?} commands");
    }
    assert_eq!(book.topics[book.find("commands.card").unwrap()].body, padlayer::GAME_LINES);
    assert_eq!(book.topics[book.find("commands.card_window").unwrap()].body, padlayer::WINDOW_LINES);
    for c in CONTEXTS {
        assert!(book.find(&format!("commands.{c}")).is_some(), "{c}");
    }
}

#[test]
fn the_screen_letters_are_what_the_key_handler_does() {
    let letters = help::screen_letters();
    assert_eq!(letters.len(), PAGES.len());
    let mut checked = 0;
    for l in ('a'..='z').chain('0'..='9') {
        let mut c = Ctx::new(false, false);
        let used = c.key(&l.to_string(), true);
        let page = c.out.iter().find_map(|o| if let Out::Page(p) = o { Some(p.clone()) } else { None });
        let want = letters.iter().find(|(ch, _, _)| ch.eq_ignore_ascii_case(&format!("Alt+{l}"))).map(|e| e.1.to_string());
        assert_eq!(page, want, "Alt+{l}: the handler and the help's table differ");
        assert_eq!(used, want.is_some(), "Alt+{l}");
        checked += 1;
    }
    assert_eq!(checked, 36);
}

type Win = Rc<MinimalSoftwareWindow>;

fn step(app: &App, win: &Win) {
    padlayer::tick(&app.state, &app.win);
    shot::render(win, W, H);
}

fn settle(app: &App, win: &Win) {
    shot::render(win, W, H);
    step(app, win);
    step(app, win);
}

fn text(app: &App, t: &str) {
    let t: SharedString = t.into();
    app.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    app.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn key(app: &App, k: Key) {
    text(app, &String::from(char::from(k)));
}

fn chord(app: &App, c: &str) {
    let (t, ctrl, shift) = event_of(c);
    let m: Option<SharedString> = if ctrl { Some(Key::Control.into()) } else if shift { Some(Key::Shift.into()) } else { None };
    if let Some(m) = &m {
        app.win.window().dispatch_event(WindowEvent::KeyPressed { text: m.clone() });
    }
    text(app, &t);
    if let Some(m) = m {
        app.win.window().dispatch_event(WindowEvent::KeyReleased { text: m });
    }
}

fn press(app: &App, win: &Win, names: &[&str]) {
    for n in names {
        app.state.borrow().pad.pads.press("pad0", n);
        step(app, win);
        step(app, win);
    }
}

fn click(app: &App, win: &Win, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    let button = slint::platform::PointerEventButton::Left;
    app.win.window().dispatch_event(WindowEvent::PointerMoved { position });
    app.win.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    app.win.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    let _ = win;
}

fn ctx(app: &App) -> String {
    app.state.borrow().help.help.context_id().to_string()
}

fn open(app: &App) -> bool {
    app.win.global::<PadState>().get_card_open() && app.state.borrow().help.help.open
}

#[test]
fn the_help_opens_on_every_screen_and_the_keyboard_the_pad_and_the_mouse_move_through_it() {
    let tmp = std::env::temp_dir().join(format!("racer_help_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("rec")).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&tmp);
        std::env::set_var("XDG_CONFIG_HOME", tmp.join(".config"));
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
    }
    let win = shot::install(W, H);
    let w = World::default();
    let d = Drive::load(Store::default(), &w);
    let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), tmp.clone(), None, Box::new(|_| Ok(None)));
    app.attach_replays(&tmp.join("rec"));
    app.attach_calibration(racer_launcher::calib::CalPaths { conf: tmp.join("joystick.conf"), profile_dir: tmp.join("jp"), builtin_dir: tmp.join("cp") }, "", "2026-12-16");
    app.state.borrow().pad.pads.plug("pad0", "Test pad");
    app.win.show().unwrap();
    settle(&app, &win);

    key(&app, Key::F1);
    step(&app, &win);
    assert!(open(&app), "F1 opens the help");
    assert_eq!(ctx(&app), "drive");
    let g = app.win.global::<HelpData>();
    assert_eq!(g.get_page(), 0);
    assert_eq!(g.get_ctx_title(), "The Drive screen");
    text(&app, "\t");
    assert_eq!(g.get_page(), 1, "Tab: the commands");
    assert_eq!(app.state.borrow().help.help.view().map.device, Device::Keyboard, "F1 opens on the keyboard");
    assert!(app.state.borrow().help.help.view().map.legend.iter().any(|l| l.keys == "Alt+D" && l.action.contains("Drive")), "the screens' letters are listed");
    key(&app, Key::RightArrow);
    assert_ne!(app.state.borrow().help.help.view().map.device, Device::Keyboard, "Right: the next device");
    text(&app, "3");
    assert_eq!(g.get_page(), 2, "3: all help");
    assert_eq!(g.get_topic_title(), "Drive");
    key(&app, Key::LeftArrow);
    assert_eq!(g.get_topic_title(), "Screens", "Left: up the tree");
    key(&app, Key::DownArrow);
    text(&app, "\n");
    assert!(g.get_reading(), "Enter reads the topic");
    text(&app, "\u{8}");
    assert!(!g.get_reading(), "Backspace: back to the tree");
    app.win.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Alt.into() });
    text(&app, "g");
    app.win.window().dispatch_event(WindowEvent::KeyReleased { text: Key::Alt.into() });
    assert_eq!(app.win.get_page(), "drive", "the help took Alt+G");
    key(&app, Key::F11);
    assert!(app.state.borrow().full_screen, "F11 is the window's, help or not");
    key(&app, Key::F11);
    key(&app, Key::Escape);
    step(&app, &win);
    assert!(!open(&app), "Esc closes it");
    key(&app, Key::F1);
    step(&app, &win);
    assert!(open(&app));
    key(&app, Key::F1);
    step(&app, &win);
    assert!(!open(&app), "F1 again closes it");

    for (page, _) in PAGES {
        app.win.set_page(page.into());
        settle(&app, &win);
        key(&app, Key::F1);
        step(&app, &win);
        assert!(open(&app), "{page}");
        assert_eq!(ctx(&app), page, "F1 on {page}");
        assert!(!g.get_ctx_text().is_empty());
        key(&app, Key::Escape);
        step(&app, &win);
        assert!(!open(&app), "{page}: Esc closes the help");
        if page == "about" {
            assert_eq!(app.win.get_page(), "about", "Esc closed the help, not the About box");
        }
    }
    app.win.set_page("calibrate".into());
    app.win.global::<CalState>().set_panel_open(true);
    settle(&app, &win);
    let escaped = Rc::new(std::cell::Cell::new(0));
    {
        let e = escaped.clone();
        app.win.global::<CalState>().on_escape(move || e.set(e.get() + 1));
    }
    key(&app, Key::F1);
    step(&app, &win);
    assert_eq!(ctx(&app), "calibrate.assign");
    key(&app, Key::Escape);
    step(&app, &win);
    assert!(!open(&app));
    assert_eq!(escaped.get(), 0, "the help's Esc did not reach the assign screen");

    let skips = Rc::new(std::cell::Cell::new(0));
    let restarts = Rc::new(std::cell::Cell::new(0));
    {
        let (s, r) = (skips.clone(), restarts.clone());
        let cs = app.win.global::<CalState>();
        cs.on_skip(move || s.set(s.get() + 1));
        cs.on_restart(move || r.set(r.get() + 1));
    }
    let mut swept = 0;
    let mut keys = universe();
    keys.sort_by_key(|c| c.ends_with("Tab"));
    for c in keys {
        let cs = app.win.global::<CalState>();
        let (e0, s0, r0) = (escaped.get(), skips.get(), restarts.get());
        cs.set_panel_open(true);
        chord(&app, &c);
        cs.set_panel_open(false);
        cs.set_show_skip(true);
        cs.set_done(true);
        chord(&app, &c);
        cs.set_show_skip(false);
        cs.set_done(false);
        let got: Vec<&str> = [("escape", escaped.get() - e0), ("skip", skips.get() - s0), ("restart", restarts.get() - r0)].into_iter().filter(|(_, n)| *n > 0).map(|(k, _)| k).collect();
        let want: Vec<&str> = help::calibrate_lookup(&c).into_iter().collect();
        assert_eq!(got, want, "Calibrate key {c}: the handler and the help's table differ");
        swept += 1;
        app.state.borrow_mut().pad.c.armed = false;
        app.win.set_page("calibrate".into());
    }
    assert!(swept > 150);

    app.win.set_page("dash".into());
    settle(&app, &win);
    let names = Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    {
        let n = names.clone();
        app.win.global::<DashState>().on_key(move |k| n.borrow_mut().push(k.to_string()));
    }
    for c in universe() {
        click(&app, &win, W as f32 / 2.0, H as f32 / 2.0);
        names.borrow_mut().clear();
        chord(&app, &c);
        let got = names.borrow().clone();
        let want: Vec<String> = help::lookup(DASH_KEYS, &c).into_iter().map(String::from).collect();
        assert_eq!(got, want, "telemetry key {c}: the handler and the help's table differ");
        app.state.borrow_mut().pad.c.armed = false;
        app.win.set_page("dash".into());
    }
    for (keys, name, _) in DASH_KEYS.iter() {
        for k in keys.iter() {
            click(&app, &win, W as f32 / 2.0, H as f32 / 2.0);
            names.borrow_mut().clear();
            chord(&app, k);
            assert_eq!(*names.borrow(), vec![name.to_string()], "{k}");
        }
    }

    app.win.set_page("garage".into());
    settle(&app, &win);
    press(&app, &win, &["back"]);
    std::thread::sleep(iq_pad::buttons::CHORD_WINDOW + std::time::Duration::from_millis(50));
    step(&app, &win);
    assert!(open(&app), "the pad's Back opens the help");
    assert_eq!(ctx(&app), "garage");
    assert_eq!(app.state.borrow().help.help.view().devices[0], Device::Pad, "a pad player's drawing comes first");
    press(&app, &win, &["rb"]);
    assert_eq!(g.get_page(), 1);
    assert_eq!(app.state.borrow().help.help.view().map.device, Device::Pad);
    assert!(app.state.borrow().help.help.view().map.live().count() >= 6, "the pad's live buttons are lit");
    press(&app, &win, &["rb"]);
    assert_eq!(g.get_page(), 2);
    press(&app, &win, &["up", "a", "b"]);
    assert_eq!(app.win.get_page(), "garage", "B moved in the help, not back to the Drive screen");
    press(&app, &win, &["back"]);
    assert!(!open(&app), "Back closes it");
    press(&app, &win, &["start"]);
    let row = app.state.borrow().pad.c.menu_rows().iter().position(|r| r.0 == "Help").expect("the menu has Help");
    for _ in 0..row {
        press(&app, &win, &["down"]);
    }
    press(&app, &win, &["a"]);
    assert!(open(&app), "the menu's Help opens it");
    press(&app, &win, &["start"]);
    assert!(!open(&app), "Start closes it too");

    app.win.set_page("replays".into());
    settle(&app, &win);
    app.win.invoke_help_open();
    step(&app, &win);
    assert!(open(&app), "the Help button opens it");
    assert_eq!(ctx(&app), "replays");
    let v = app.state.borrow().help.help.view();
    assert_eq!(v.devices, vec![Device::Keyboard, Device::Mouse], "a mouse player's tabs: the keyboard and the mouse");
    assert_eq!(v.devices[v.device], Device::Mouse, "opened with the mouse: its drawing shown");
    g.invoke_clicked("page".into(), 2);
    assert_eq!(g.get_page(), 2);
    g.invoke_clicked("row".into(), 0);
    assert_eq!(g.get_cursor(), 0);
    g.invoke_clicked("close".into(), 0);
    step(&app, &win);
    assert!(!open(&app), "Close closes it");

    app.win.set_page("drive".into());
    app.win.global::<DriveState>().set_running(true);
    settle(&app, &win);
    key(&app, Key::F1);
    step(&app, &win);
    assert_eq!(ctx(&app), "drive.running");
    assert!(app.state.borrow().help.help.book.find("commands.race").is_some(), "the race's own keys are in the tree");
    key(&app, Key::Escape);
    app.win.global::<DriveState>().set_running(false);
    app.win.global::<DriveState>().set_ask_names(true);
    settle(&app, &win);
    key(&app, Key::F1);
    step(&app, &win);
    assert_eq!(ctx(&app), "drive.names");
    key(&app, Key::Escape);
    app.win.global::<DriveState>().set_ask_names(false);
    app.win.set_page("room".into());
    for (flag, want) in [("add", "room.add"), ("display", "room.display"), ("password", "room.password"), ("", "room")] {
        app.win.set_room_add_open(flag == "add");
        app.win.set_room_display_open(flag == "display");
        app.win.set_room_ask_password(flag == "password");
        app.win.set_page("drive".into());
        settle(&app, &win);
        app.win.set_page("room".into());
        settle(&app, &win);
        key(&app, Key::F1);
        step(&app, &win);
        assert_eq!(ctx(&app), want);
        key(&app, Key::Escape);
        step(&app, &win);
    }
    app.win.set_page("settings".into());
    settle(&app, &win);
    app.state.borrow_mut().pad.c.armed = true;
    key(&app, Key::F1);
    step(&app, &win);
    assert_eq!(ctx(&app), "letters");
    let letters = app.state.borrow().pad.c.item_letters();
    assert!(!letters.is_empty());
    let (l, _, label) = &letters[0];
    assert!(app.state.borrow().help.help.bindings().iter().any(|b| b.keys == [l.to_ascii_uppercase().to_string()] && b.action == *label), "the letter {l} for {label}");
    key(&app, Key::Escape);
}
