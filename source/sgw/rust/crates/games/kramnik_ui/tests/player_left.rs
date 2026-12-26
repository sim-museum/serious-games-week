// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use kramnik::{Color, Mode};
use kramnik_ui::{App, MainWindow, pump_ui};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn init() -> std::sync::MutexGuard<'static, ()> {
    let g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    if !INIT.get() {
        let h = std::env::temp_dir().join(format!("kramnik_ui_left_home_{}", std::process::id()));
        std::fs::create_dir_all(&h).unwrap();
        unsafe {
            iq_common::test_support::isolate_home(&h);
            std::env::set_var("SGW_RECONNECT_MS", "2500");
            std::env::set_var("KRAMNIK_POSTGAME", "0");
        }
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    g
}

struct Side {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

fn side() -> Side {
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1280.0, 800.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("left"));
        a.preset = 2;
    }
    Side { win, st }
}

fn pump(s: &Side) {
    pump_ui(&s.win, &s.st);
    kramnik_ui::refresh(&s.win, &s.st);
}

fn pump_until(sides: &[&Side], secs: u64, what: &str, mut cond: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !cond() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        for s in sides {
            pump(s);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    for s in sides {
        pump(s);
    }
}

fn key(s: &Side, text: &str) {
    let t: slint::SharedString = text.into();
    s.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    s.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    pump(s);
}

fn named(k: Key) -> String {
    char::from(k).to_string()
}

fn click(s: &Side, label: &str) {
    let e = i_slint_backend_testing::ElementHandle::find_by_accessible_label(&s.win, label)
        .filter(|e| e.size().width > 0.0)
        .last()
        .unwrap_or_else(|| panic!("no button {label:?}"));
    let (p, z) = (e.absolute_position(), e.size());
    let position = LogicalPosition::new(p.x + z.width / 2.0, p.y + z.height / 2.0);
    let w = s.win.window();
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
    pump(s);
}

fn sans(s: &Side) -> Vec<String> {
    s.st.borrow().game.history.iter().map(|h| h.san.clone()).collect()
}

fn play(sides: [&Side; 2], san: &str) {
    let (mover, other) = if sides[0].st.borrow().game.turn == sides[0].st.borrow().game.human { (sides[0], sides[1]) } else { (sides[1], sides[0]) };
    let n = sans(other).len();
    {
        let mut a = mover.st.borrow_mut();
        let m = a.game.move_from_san(san).unwrap_or_else(|| panic!("{san} is legal"));
        a.play(m);
    }
    pump_until(&sides, 5, &format!("{san} on the other board"), || sans(other).len() == n + 1);
}

fn table() -> (Side, Side, u16) {
    let (host, guest) = (side(), side());
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    pump_until(&[&host, &guest], 10, "the guest in the room", || guest.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some()));
    host.st.borrow_mut().room_ready();
    guest.st.borrow_mut().room_ready();
    pump_until(&[&host, &guest], 10, "the game on both boards", || {
        [&host, &guest].iter().all(|s| s.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_none()) && s.st.borrow().game.mode == Mode::Net)
    });
    for san in ["e4", "e5", "Nf3"] {
        play([&host, &guest], san);
    }
    assert_eq!(sans(&host), sans(&guest));
    (host, guest, port)
}

fn lp_text(s: &Side) -> (String, String, String) {
    (s.win.get_lp_title().to_string(), s.win.get_lp_text().to_string(), s.win.get_lp_keys().to_string())
}

#[test]
fn a_guest_who_leaves_is_named_at_once_and_the_host_continues_against_the_computer() {
    let _g = init();
    let (host, guest, _) = table();
    host.st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Keyboard);
    guest.st.borrow_mut().leave_network();
    pump_until(&[&host, &guest], 5, "the offer on the host", || host.win.get_lp_open());
    let (title, text, keys) = lp_text(&host);
    assert_eq!(title, "Bo has left the game");
    assert!(text.starts_with("Bo (Black) left at ") && text.contains(", at move 2."), "who, when, at which move: {text}");
    assert!(text.contains("Continue against a computer player:") && text.contains("plays Black from this position, move 2."), "{text}");
    assert!(text.contains("The clocks stopped when Bo left and go on from where they stood"), "the clocks: {text}");
    assert!(text.contains("unrated"), "the rated status: {text}");
    assert!(text.contains("Quit to the menu:"), "{text}");
    assert!(!keys.contains("Pad") && keys.contains("C continue, Q quit"), "a keyboard player sees no pad words: {keys}");
    assert!(host.st.borrow().clock.running().is_none(), "the clocks stand while the offer is up");
    {
        let mut a = host.st.borrow_mut();
        let m = a.game.move_from_san("Nc3");
        assert!(m.is_none(), "it is Black's move");
    }
    key(&host, "\u{1b}");
    assert!(host.win.get_lp_open() && host.st.borrow().net.is_some(), "Escape does nothing");
    key(&host, &named(Key::RightArrow));
    assert_eq!(host.win.get_lp_sel(), 1, "Right frames Quit");
    key(&host, &named(Key::LeftArrow));
    assert_eq!(host.win.get_lp_sel(), 0);
    key(&host, "\n");
    assert!(!host.win.get_lp_open(), "the offer closes");
    {
        let a = host.st.borrow();
        assert!(a.net.is_none(), "off the table: the host's own game now");
        assert_eq!(a.game.mode, Mode::Ai);
        assert_eq!(a.game.human, Color::W);
        assert_eq!(a.game.history.len(), 3, "the same position");
        assert!(a.rated.is_none(), "unrated");
        let n = a.left_note.as_ref().expect("the record's note");
        assert_eq!(n.note, "Bo left at move 2; computer opponent continued");
        assert_eq!(n.ply, 3);
        assert!(n.table.contains("Bo (Black) left at") && n.table.contains("a computer player uses no aids"), "{}", n.table);
    }
    pump_until(&[&host], 30, "the computer's move", || host.st.borrow().game.history.len() == 4);
    assert_eq!(host.st.borrow().clock.running(), Some(0), "White's clock runs");
    assert!(guest.st.borrow().net.is_none() && guest.st.borrow().game.history.is_empty(), "the guest left");
}

#[test]
fn a_dropped_connection_waits_and_a_rejoin_within_the_allowance_resumes() {
    let _g = init();
    let (host, guest, port) = table();
    guest.st.borrow().net.as_ref().unwrap().link.cut();
    pump_until(&[&host, &guest], 5, "both to notice", || host.st.borrow().left.is_some() && guest.st.borrow().left.is_some());
    for (s, who) in [(&host, "Bo"), (&guest, "Ann")] {
        let a = s.st.borrow();
        assert!(a.note.starts_with(&format!("{who} lost the connection at")) && a.note.contains("Waiting") && a.note.contains("the clocks stand"), "{}", a.note);
        assert!(a.clock.running().is_none(), "the clocks stand");
        assert!(!s.win.get_lp_open(), "no offer during the allowance");
    }
    pump_until(&[&host, &guest], 5, "the game resumes", || host.st.borrow().left.is_none() && guest.st.borrow().left.is_none());
    assert!(host.st.borrow().note.contains("Bo is back"), "{}", host.st.borrow().note);
    assert_eq!(sans(&host), sans(&guest));
    assert_eq!(guest.st.borrow().clock.running(), Some(1), "Black's clock runs again");
    play([&host, &guest], "Nc6");
    play([&host, &guest], "Bb5");

    guest.st.borrow().net.as_ref().unwrap().link.cut();
    drop(guest);
    pump_until(&[&host], 5, "the host to wait", || host.st.borrow().left.as_ref().is_some_and(|l| l.waiting()));
    let again = side();
    again.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    pump_until(&[&host, &again], 5, "the new window resumes the game", || host.st.borrow().left.is_none() && again.st.borrow().game.history.len() == 5);
    assert_eq!(sans(&again), ["e4", "e5", "Nf3", "Nc6", "Bb5"]);
    assert_eq!(again.st.borrow().game.human, Color::B);
    assert!(!again.win.get_room_open(), "on the board, not in the waiting room");
    play([&host, &again], "a6");
    host.st.borrow_mut().leave_quietly();
    again.st.borrow_mut().leave_quietly();
}

#[test]
fn the_host_gone_the_guest_continues_alone_by_pad_or_quits_with_the_mouse() {
    let _g = init();
    let (host, guest, _) = table();
    host.st.borrow().net.as_ref().unwrap().link.cut();
    let dead = host.st.borrow_mut().net.take();
    drop(dead);
    pump_until(&[&guest], 5, "the guest to wait", || guest.st.borrow().left.as_ref().is_some_and(|l| l.waiting()));
    pump_until(&[&guest], 10, "the offer after the allowance", || guest.win.get_lp_open());
    let (title, text, keys) = lp_text(&guest);
    assert_eq!(title, "Ann lost the connection");
    assert!(text.contains("Ann (White), who was hosting this game, lost the connection at") && text.contains("did not come back within 2.5 seconds"), "{text}");
    assert!(text.contains("without the host") && text.contains("plays White from this position, move 2."), "{text}");
    assert!(keys.contains("Pad: d-pad to move, A to press") || !guest.st.borrow().pad_prompts(), "{keys}");
    kramnik_ui::padnav::press(&guest.win, &guest.st, "b");
    pump(&guest);
    assert!(guest.win.get_lp_open(), "B does not quit");
    kramnik_ui::padnav::press(&guest.win, &guest.st, "right");
    pump(&guest);
    assert_eq!(guest.win.get_lp_sel(), 1);
    kramnik_ui::padnav::press(&guest.win, &guest.st, "left");
    kramnik_ui::padnav::press(&guest.win, &guest.st, "a");
    pump(&guest);
    {
        let a = guest.st.borrow();
        assert!(!guest.win.get_lp_open() && a.net.is_none() && a.game.mode == Mode::Ai, "a host-less game of the guest's own");
        assert_eq!(a.game.human, Color::B);
        assert_eq!(a.left_note.as_ref().unwrap().note, "Ann lost the connection at move 2; computer opponent continued");
    }
    play_alone(&guest, "Nc6");
    pump_until(&[&guest], 30, "the computer's move as White", || guest.st.borrow().game.history.len() == 5);

    let (host, guest, _) = table();
    guest.st.borrow_mut().leave_network();
    pump_until(&[&host], 5, "the offer", || host.win.get_lp_open());
    click(&host, "Quit to the menu (Q)");
    let a = host.st.borrow();
    assert!(!host.win.get_lp_open() && a.net.is_none(), "off the table");
    assert!(a.lobby.is_some(), "the lobby opens");
    assert!(a.left_note.is_none(), "nothing continued");
}

fn play_alone(s: &Side, san: &str) {
    let mut a = s.st.borrow_mut();
    let m = a.game.move_from_san(san).unwrap();
    a.play(m);
}
