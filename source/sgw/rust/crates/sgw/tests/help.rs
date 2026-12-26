// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use iq_sgwplay::pads::SharedPads;
use sgw::help::{CALENDAR_KEYS, CHOICE_KEYS, CONTEXTS, FLIGHT_KEYS};
use sgw::week::{Child, Ctl, HelpData, LaunchCmd, Menu, Spawner, Week, build_menu_with};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

struct FakeChild;

impl Child for FakeChild {
    fn running(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Vec<LaunchCmd>>>);

impl Spawner for Fake {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        self.0.borrow_mut().push(cmd.clone());
        Ok(Box::new(FakeChild))
    }
}

fn text_of(chord: &str) -> (String, bool) {
    let shift = chord.starts_with("Shift+");
    let k = chord.trim_start_matches("Shift+");
    let sp = |k: Key| String::from(char::from(k));
    let t = match k {
        "Left" => sp(Key::LeftArrow),
        "Right" => sp(Key::RightArrow),
        "Up" => sp(Key::UpArrow),
        "Down" => sp(Key::DownArrow),
        "Enter" => "\n".into(),
        "Space" => " ".into(),
        "Esc" => sp(Key::Escape),
        "Tab" if shift => sp(Key::Backtab),
        "Tab" => "\t".into(),
        "Home" => sp(Key::Home),
        "End" => sp(Key::End),
        "PageUp" => sp(Key::PageUp),
        "PageDown" => sp(Key::PageDown),
        "Delete" => sp(Key::Delete),
        "Backspace" => sp(Key::Backspace),
        f if f.starts_with('F') && f.len() > 1 => {
            let n: usize = f[1..].parse().unwrap();
            sp([Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12][n - 1])
        }
        l => l.to_lowercase(),
    };
    (t, shift)
}

fn press(m: &Menu, chord: &str) {
    let (t, shift) = text_of(chord);
    let w = m.window();
    if shift {
        w.dispatch_event(WindowEvent::KeyPressed { text: Key::Shift.into() });
    }
    w.dispatch_event(WindowEvent::KeyPressed { text: t.as_str().into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: t.as_str().into() });
    if shift {
        w.dispatch_event(WindowEvent::KeyReleased { text: Key::Shift.into() });
    }
}

fn others(listed: &[&[&str]]) -> Vec<String> {
    let mut all: Vec<String> = ('A'..='Z').map(|c| c.to_string()).collect();
    all.extend(('0'..='9').map(|c| c.to_string()));
    all.extend(["Left", "Right", "Up", "Down", "Enter", "Space", "Esc", "Tab", "Shift+Tab", "Home", "End", "PageUp", "PageDown", "Delete", "Backspace"].map(String::from));
    all.extend([2, 3, 4, 5, 6, 7, 8, 9, 10, 12].map(|n| format!("F{n}")));
    all.retain(|k| !listed.iter().any(|ks| ks.iter().any(|x| x.eq_ignore_ascii_case(k))));
    all
}

fn state(m: &Menu, f: &Fake) -> String {
    format!(
        "sel={} choice={}/{} flight={}/{} lobby={} about={} gs={} help={} spawned={}",
        m.get_selected(),
        m.get_choice_open(),
        m.get_choice_focus(),
        m.get_flight_open(),
        m.get_flight_selected(),
        m.get_lobby_open(),
        m.get_about_open(),
        m.get_gs_open(),
        m.get_help_open(),
        f.0.borrow().len()
    )
}

fn bed(home: &PathBuf) -> (Fake, SharedPads, Menu, Ctl, slint::Timer) {
    std::fs::create_dir_all(home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
    }
    let fake = Fake::default();
    let pads = SharedPads::new();
    let week = Week::new(Box::new(fake.clone()), PathBuf::from("/fake/path/sgw"), Some(PathBuf::from("/fake/suite")));
    let (menu, t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    menu.show().unwrap();
    (fake, pads, menu, ctl, t)
}

#[test]
fn the_week_windows_help() {
    i_slint_backend_testing::init_no_event_loop();
    unsafe {
        std::env::set_var("SGW_TODAY", "WED");
        std::env::set_var("SGW_NAME", "Ann");
        std::env::set_var("SGW_SCREENS", "4");
        std::env::set_var("SGW_OFF", "1");
    }
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_help_{}", std::process::id()));

    let book = sgw::help::book();
    let ctx: Vec<(&str, Vec<iq_help::Binding>)> = CONTEXTS.iter().map(|c| (*c, sgw::help::bindings(c))).collect();
    assert_eq!(iq_help::audit(&book, &ctx), Vec::<String>::new());

    let (fake, pads, m, ctl, _t) = bed(&base.join("keys"));

    let calendar_listed: Vec<&[&str]> = CALENDAR_KEYS.iter().map(|e| e.0).collect();
    for k in others(&calendar_listed) {
        m.set_selected(2);
        let before = state(&m, &fake);
        press(&m, &k);
        assert_eq!(state(&m, &fake), before, "calendar: {k} is in no table but did something");
    }
    for (keys, what) in CALENDAR_KEYS {
        for k in keys.iter() {
            m.set_selected(if *k == "Up" || *k == "Down" { -1 } else { 2 });
            let before = state(&m, &fake);
            press(&m, k);
            assert_ne!(state(&m, &fake), before, "calendar: {k} ({what}) did nothing");
            if m.get_choice_open() {
                press(&m, "Esc");
            }
        }
    }
    assert!(!m.get_choice_open());

    let open_choice = || {
        m.set_selected(2);
        press(&m, "Enter");
        assert!(m.get_choice_open(), "{}", state(&m, &fake));
        m.set_choice_focus(0);
    };
    open_choice();
    let listed: Vec<&[&str]> = CHOICE_KEYS.iter().map(|e| e.0).collect();
    for k in others(&listed) {
        let before = state(&m, &fake);
        press(&m, &k);
        assert_eq!(state(&m, &fake), before, "choice: {k} is in no table but did something");
    }
    press(&m, "Esc");
    for (keys, what) in CHOICE_KEYS {
        for k in keys.iter() {
            open_choice();
            if matches!(*k, "Left" | "Up") {
                m.set_choice_focus(1);
            }
            let before = state(&m, &fake);
            press(&m, k);
            assert_ne!(state(&m, &fake), before, "choice: {k} ({what}) did nothing");
            if m.get_lobby_open() {
                m.invoke_lobby_cancel();
            }
            if m.get_choice_open() {
                press(&m, "Esc");
            }
        }
    }

    let chosen = Rc::new(std::cell::Cell::new(0));
    let c = chosen.clone();
    m.on_flight_choose(move |_| c.set(c.get() + 1));
    let open_flight = || {
        m.set_flight_names(ModelRc::new(VecModel::from(vec![SharedString::from("One"), SharedString::from("Two")])));
        m.set_flight_ok(2);
        m.set_flight_selected(0);
        m.set_flight_open(true);
    };
    open_flight();
    let listed: Vec<&[&str]> = FLIGHT_KEYS.iter().map(|e| e.0).collect();
    for k in others(&listed) {
        let before = state(&m, &fake);
        press(&m, &k);
        assert_eq!(state(&m, &fake), before, "flight: {k} is in no table but did something");
        assert_eq!(chosen.get(), 0, "flight: {k} chose");
    }
    for (keys, what) in FLIGHT_KEYS {
        for k in keys.iter() {
            open_flight();
            if *k == "Up" {
                m.set_flight_selected(1);
            }
            let before = format!("{} chosen={}", state(&m, &fake), chosen.get());
            press(&m, k);
            assert_ne!(format!("{} chosen={}", state(&m, &fake), chosen.get()), before, "flight: {k} ({what}) did nothing");
        }
    }
    m.set_flight_open(false);

    m.set_selected(2);
    press(&m, "F1");
    assert!(m.get_help_open());
    assert_eq!(ctl.help_context(), "calendar");
    let g = m.global::<HelpData>();
    assert_eq!(g.get_ctx_title(), "The week's calendar");
    press(&m, "Tab");
    assert_eq!(g.get_page(), 1);
    press(&m, "Right");
    assert_eq!(g.get_device(), 1, "Right: the next device");
    press(&m, "3");
    assert_eq!(g.get_page(), 2);
    assert_eq!(g.get_topic_title(), "Starting a game");
    press(&m, "Left");
    assert_eq!(g.get_topic_title(), "How to play");
    press(&m, "Enter");
    press(&m, "Backspace");
    press(&m, "Right");
    assert_eq!(state(&m, &fake).split(' ').next(), Some("sel=2"), "keys do not reach the calendar while the help is open");
    press(&m, "Esc");
    assert!(!m.get_help_open());
    press(&m, "Right");
    assert_eq!(m.get_selected(), 3, "the calendar has the keys again");

    open_choice();
    press(&m, "F1");
    assert_eq!(ctl.help_context(), "choice");
    press(&m, "F1");
    assert!(!m.get_help_open(), "F1 again closes it");
    assert!(m.get_choice_open(), "the choice is still open");
    press(&m, "Esc");

    pads.plug("/dev/pad1", "Pad One");
    ctl.pump();
    let pad = |n: &str| {
        pads.press("/dev/pad1", n);
        ctl.pump();
    };
    pad("back");
    assert!(m.get_help_open(), "the pad's Back opens the help");
    assert_eq!(ctl.help_view().unwrap().devices[ctl.help_view().unwrap().device], iq_help::Device::Pad);
    pad("rb");
    assert_eq!(g.get_page(), 1);
    pad("rb");
    pad("down");
    pad("a");
    pad("b");
    pad("back");
    assert!(!m.get_help_open(), "Back closes it");

    press(&m, "F1");
    assert!(m.get_help_open(), "F1 after the pad closed it");
    g.invoke_clicked("page".into(), 0);
    assert_eq!(g.get_page(), 0);
    g.invoke_clicked("page".into(), 2);
    assert_eq!(g.get_page(), 2);
    g.invoke_clicked("row".into(), 0);
    assert_eq!(g.get_cursor(), 0);
    g.invoke_clicked("close".into(), 0);
    assert!(!m.get_help_open());
}
