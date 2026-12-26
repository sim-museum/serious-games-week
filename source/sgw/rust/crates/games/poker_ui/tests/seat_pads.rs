// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, SharedString};

const XBOX: &str = "evdev:/dev/input/by-id/usb-Xbox_360_pad-event-joystick";
const OTHER: &str = "evdev:/dev/input/by-id/usb-Other_pad-event-joystick";

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("poker_seatpads_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

struct Win {
    win: poker_ui::MainWindow,
    st: Rc<RefCell<poker_ui::App>>,
    pads: SharedPads,
}

fn window(tag: &str, xbox_id: &str, other_id: &str) -> Win {
    let home = scratch(tag);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    thread_local!(static UP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if !UP.with(|u| u.replace(true)) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let (win, st) = poker_ui::build_seeded(20261211);
    win.window().set_size(slint::LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    let pads = SharedPads::new();
    for (id, node, name) in [(xbox_id, XBOX, "Xbox 360 Controller"), (other_id, OTHER, "Other pad")] {
        pads.plug(id, name);
        pads.set_node(id, node);
    }
    st.borrow_mut().pad_source = Box::new(pads.clone());
    st.borrow_mut().pump_pads(Instant::now());
    poker_ui::sync(&win, &st);
    Win { win, st, pads }
}

impl Win {
    fn pad(&self, id: &str, name: &str) {
        self.pads.press(id, name);
        self.st.borrow_mut().pump_pads(Instant::now());
        poker_ui::padnav::run(&self.win, &self.st);
    }
    fn key(&self, text: &str) {
        let t: SharedString = text.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn grid_open(&self) -> bool {
        self.st.borrow().pad.as_ref().is_some_and(|d| d.grid_open())
    }
    fn palette_open(&self) -> bool {
        self.win.get_palette_open()
    }
    fn close_palette(&self) {
        self.win.invoke_palette_close();
    }
}

fn f1() -> String {
    char::from(slint::platform::Key::F1).to_string()
}

fn copy(w: &Win, seat: i64, pad: &str, name: &str) {
    let port = { let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); l.local_addr().unwrap().port() as i64 };
    let role = iq_sgwplay::local::ChildRole { host: "127.0.0.1".into(), port, seat, screen: 0, pad: pad.into(), name: name.into(), password: "t".into(), colour: String::new() };
    w.st.borrow_mut().start_child(role);
    poker_ui::sync(&w.win, &w.st);
}

#[test]
fn the_pad_seats_window_obeys_its_pad_under_another_number_and_no_keys() {
    let w = window("padwin", "gilrs:0", "gilrs:1");
    copy(&w, 1, XBOX, "xbox");
    assert!(w.st.borrow().keys_elsewhere(), "a pad seat's window leaves the keys to the keyboard's window");
    w.pad("gilrs:1", "start");
    w.pad("gilrs:1", "rs");
    assert!(!w.palette_open() && !w.grid_open(), "another seat's pad does not drive this window");
    w.pad("gilrs:0", "start");
    assert!(w.palette_open(), "Start on the seat's own pad opens the menu");
    w.pad("gilrs:0", "b");
    assert!(!w.palette_open(), "B closes it");
    w.pad("gilrs:0", "rs");
    assert!(w.grid_open(), "R3 opens the point grid");
    w.pad("gilrs:0", "b");
    assert!(!w.grid_open());
    w.pad("gilrs:0", "right");
    assert!(w.st.borrow().pad_last, "the action buttons now show their pad buttons");
    w.key(&f1());
    assert!(!w.st.borrow().card_open, "F1 in the pad player's window does nothing");
    w.key("n");
    assert!(!w.st.borrow().in_hand, "N deals nothing from the pad player's window");
}

#[test]
fn a_raw_number_from_the_same_program_still_works() {
    let w = window("rawid", "gilrs:3", "gilrs:4");
    copy(&w, 1, "gilrs:3", "xbox");
    w.pad("gilrs:4", "start");
    assert!(!w.palette_open());
    w.pad("gilrs:3", "start");
    assert!(w.palette_open());
    w.close_palette();
}

#[test]
fn two_pad_seats_each_drive_only_their_own_window() {
    let a = window("two_a", "gilrs:0", "gilrs:1");
    copy(&a, 1, XBOX, "xbox");
    let b = window("two_b", "gilrs:1", "gilrs:0");
    copy(&b, 2, OTHER, "other");
    a.pad("gilrs:0", "start");
    b.pad("gilrs:1", "start");
    assert!(a.palette_open() && !b.palette_open(), "the Xbox pad drives window A only");
    a.close_palette();
    a.pad("gilrs:1", "start");
    b.pad("gilrs:0", "start");
    assert!(!a.palette_open() && b.palette_open(), "the other pad drives window B only");
}

#[test]
fn the_keyboard_seats_window_takes_the_keys_and_no_pad() {
    let w = window("host", "gilrs:2", "gilrs:5");
    let mut xbox = Seat::with(1, "here", XBOX, 0);
    xbox.name = "xbox".into();
    let mut kb = Seat::with(0, "here", KEYBOARD, 0);
    kb.name = "keyboard".into();
    let plan = Plan::new("pokeriq", "local", vec![kb, xbox, Seat::with(2, "ai", "", 0), Seat::with(3, "ai", "", 0)]);
    w.st.borrow_mut().apply_plan(&plan);
    assert_eq!(w.st.borrow().started_copies, [(1, 0)], "a window for xbox: {}", w.st.borrow().message);
    assert!(!w.st.borrow().keys_elsewhere());
    w.pad("gilrs:2", "start");
    w.pad("gilrs:2", "rs");
    w.pad("gilrs:5", "start");
    assert!(!w.palette_open() && !w.grid_open(), "no pad drives the keyboard player's window");
    w.key(&f1());
    assert!(w.st.borrow().card_open, "F1 opens the controls card in the keyboard's window");
    let mut src: Box<dyn iq_sgwplay::pads::PadSource> = Box::new(w.pads.clone());
    assert_eq!(iq_pad::seat::stable_id(&mut *src, "gilrs:2"), XBOX);
    w.st.borrow_mut().leave_network();
}
