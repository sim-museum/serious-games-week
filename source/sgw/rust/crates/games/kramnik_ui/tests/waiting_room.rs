// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iq_sgwplay::pads::SharedPads;
use kramnik::{Color, Mode};
use kramnik_ui::{App, MainWindow, pump_ui};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn init() -> std::sync::MutexGuard<'static, ()> {
    let g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    if !INIT.get() {
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    g
}

struct Side {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
}

fn side(preset: usize, colour: &str) -> Side {
    let h = std::env::temp_dir().join(format!("kramnik_ui_room_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1280.0, 720.0));
    win.show().unwrap();
    let pads = SharedPads::new();
    pads.plug("pad1", "Pad one");
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("room"));
        a.pad_source = Box::new(pads.clone());
        a.preset = preset;
        a.seat_colour = colour.into();
    }
    Side { win, st, pads }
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

fn key(s: &Side, k: Key) {
    let text: slint::SharedString = char::from(k).into();
    s.win.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    s.win.window().dispatch_event(WindowEvent::KeyReleased { text });
}

fn in_room(s: &Side) -> bool {
    s.st.borrow().net.as_ref().is_some_and(|n| n.room.is_some())
}

fn me_ready(s: &Side) -> bool {
    s.st.borrow().net.as_ref().and_then(|n| n.room.as_ref()).is_some_and(|r| r.me_ready())
}

fn peer_ready(s: &Side, seat: usize) -> bool {
    s.st.borrow().net.as_ref().and_then(|n| n.room.as_ref()).is_some_and(|r| r.who[seat].as_ref().is_some_and(|m| m.ready))
}

fn pump(s: &Side) {
    s.st.borrow_mut().pump_pads(Instant::now());
    pump_ui(&s.win, &s.st);
    kramnik_ui::refresh(&s.win, &s.st);
}

fn guest_here(s: &Side) -> bool {
    s.st.borrow().net.as_ref().is_some_and(|n| n.connected)
}

fn rows(s: &Side) -> Vec<(String, String, String, bool)> {
    let m = s.win.get_room_rows();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| (r.who.to_string(), r.seat.to_string(), r.badge.to_string(), r.state == 0)).collect()
}

fn on_board(s: &Side) -> bool {
    let a = s.st.borrow();
    !s.win.get_room_open() && a.game.mode == Mode::Net && a.net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
}

#[test]
fn both_press_start_before_the_board_opens_and_a_leaver_sends_the_other_back_to_waiting() {
    let _serial = init();
    let (host, guest) = (side(2, "red"), side(0, "sky"));
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    pump_until(&[&host], 1, "the host's room", || true);
    assert!(host.win.get_room_open(), "Host opens the waiting room");
    assert_eq!(host.st.borrow().clock.running(), None, "no clock before the game");
    assert!(host.win.get_room_status().contains("Waiting for a player to join"), "{}", host.win.get_room_status());
    assert!(host.win.get_room_head().contains("local network") && !host.win.get_room_head().contains("LAN"), "{}", host.win.get_room_head());
    assert!(host.win.get_room_addresses().contains(&format!(":{}", host.st.borrow().net_port())) || host.win.get_room_addresses() == "no network found");
    assert!(host.win.get_room_host());
    let r = rows(&host);
    assert_eq!(r[0].0, "Ann (you, the host)");
    assert!(r[0].1.starts_with("White"), "{r:?}");
    assert!(r[1].3 && r[1].0.contains("waiting for a player to join"), "an open place: {r:?}");
    assert!(host.win.get_room_settings().contains("5 minutes + 3 seconds"), "{}", host.win.get_room_settings());
    key(&host, Key::Return);
    pump(&host);
    assert!(me_ready(&host));
    assert!(host.win.get_room_status().starts_with("Ready: waiting for a player to join"), "{}", host.win.get_room_status());
    assert!(host.win.get_room_open());

    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    pump(&guest);
    assert!(guest.win.get_room_open(), "the guest waits in the room while it connects");
    pump_until(&[&host, &guest], 10, "the guest in the host's room", || guest_here(&host) && guest_here(&guest) && guest.st.borrow().peer_colour == "red");
    assert!(in_room(&host) && in_room(&guest));
    assert!(host.win.get_room_open() && guest.win.get_room_open(), "both see the waiting room, not the board");
    assert_eq!(host.st.borrow().clock.running(), None);
    assert_eq!(guest.st.borrow().clock.running(), None);
    let (hr, gr) = (rows(&host), rows(&guest));
    assert_eq!(hr[1].0, "Bo");
    assert_eq!(hr[1].2, "Not ready");
    assert_eq!(hr[0].2, "Ready");
    assert_eq!(gr[0].0, "Ann (the host)", "the guest's room names the host: {gr:?}");
    assert_eq!(gr[1].0, "Bo (you)");
    assert!(!guest.win.get_room_host() && guest.win.get_room_title().contains("joining Ann's table"), "{}", guest.win.get_room_title());
    assert!(gr[0].1.starts_with("White") && gr[1].1.starts_with("Black"), "{gr:?}");
    assert_eq!(gr[0].2, "Ready", "the guest sees that the host is ready");
    let gs = guest.win.get_room_settings().to_string();
    assert!(gs.contains("5 minutes + 3 seconds") && gs.contains("set by the host"), "{gs}");
    assert!(guest.win.get_room_addresses().is_empty(), "only the host's room reads out the addresses");
    assert!(guest.win.get_room_status().contains("Ann is ready"), "{}", guest.win.get_room_status());
    assert!(host.win.get_room_status().contains("Ready: waiting for Bo"), "{}", host.win.get_room_status());

    key(&guest, Key::Escape);
    assert!(guest.st.borrow().net.is_none(), "the guest left the table");
    pump_until(&[&host, &guest], 5, "the host to notice", || !guest_here(&host));
    assert!(host.win.get_room_open() && in_room(&host));
    assert!(host.win.get_room_error().contains("Bo left"), "{}", host.win.get_room_error());
    assert!(host.win.get_room_status().contains("waiting for a player to join"), "{}", host.win.get_room_status());
    assert!(rows(&host)[1].3, "the place is open again");

    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    pump_until(&[&host, &guest], 10, "the guest back in the room", || guest_here(&host) && guest_here(&guest));
    key(&host, Key::Return);
    pump_until(&[&host, &guest], 5, "the guest to see the host not ready", || !peer_ready(&guest, 0));
    guest.pads.press("pad1", "a");
    pump_until(&[&host, &guest], 5, "the host to see the guest ready", || peer_ready(&host, 1));
    for _ in 0..20 {
        pump(&host);
        pump(&guest);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(host.win.get_room_open() && guest.win.get_room_open(), "one Start is not enough");
    assert_eq!(host.st.borrow().clock.running(), None);
    assert!(guest.win.get_room_status().contains("Ready: waiting for Ann"), "{}", guest.win.get_room_status());
    assert!(host.win.get_room_status().contains("Bo is ready"), "{}", host.win.get_room_status());

    host.pads.press("pad1", "a");
    pump_until(&[&host, &guest], 10, "the board on both", || on_board(&host) && on_board(&guest));
    assert_eq!(host.st.borrow().game.human, Color::W);
    assert_eq!(guest.st.borrow().game.human, Color::B);
    assert_eq!(host.st.borrow().clock.running(), Some(0), "White's clock runs from the start");
    assert_eq!(guest.st.borrow().clock.running(), Some(0));
    assert_eq!(guest.win.get_preset(), 2, "the guest plays on the host's time");
    assert!(host.st.borrow_mut().play_token("e2e4"));
    pump_until(&[&host, &guest], 5, "the move at the guest", || guest.st.borrow().game.history.len() == 1);

    guest.st.borrow_mut().leave_network();
    pump_until(&[&host, &guest], 5, "the host to notice", || !guest_here(&host));
    assert!(!host.win.get_room_open(), "a guest who leaves during the game leaves the board as it was");
    assert!(host.win.get_lp_open() && host.win.get_lp_title() == "Bo has left the game", "{}", host.win.get_lp_title());
    host.st.borrow_mut().leave_network();
}

#[test]
fn the_host_leaving_the_room_tells_the_guest() {
    let _serial = init();
    let (host, guest) = (side(1, "red"), side(1, "sky"));
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::B, "", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    pump_until(&[&host, &guest], 10, "the guest in the room", || guest_here(&host) && guest_here(&guest));
    let gr = rows(&guest);
    assert_eq!(gr[0].0, "Bo (you)", "the host chose Black: the guest sits at White: {gr:?}");
    assert_eq!(gr[1].0, "Ann (the host)", "{gr:?}");
    assert_eq!(guest.win.get_side_index(), 0, "the guest's colour box shows White");
    key(&host, Key::Escape);
    assert!(host.st.borrow().net.is_none() && !host.win.get_room_open());
    pump_until(&[&host, &guest], 5, "the guest to notice", || !guest_here(&guest));
    assert!(guest.win.get_room_open(), "the guest stays in the room");
    assert!(guest.win.get_room_error().contains("Ann left"), "{}", guest.win.get_room_error());
    assert!(!guest.win.get_room_can_start(), "no Start without a host");
    guest.pads.press("pad1", "b");
    pump(&guest);
    assert!(guest.st.borrow().net.is_none() && !guest.win.get_room_open(), "pad B leaves");
}

#[test]
fn a_wrong_password_is_asked_again_in_the_room() {
    let _serial = init();
    let (host, guest) = (side(1, "red"), side(1, "sky"));
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::W, "fish", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "shark");
    pump_until(&[&host, &guest], 10, "the room to ask for the password", || guest.win.get_room_ask_password());
    assert_eq!(guest.win.get_room_password_why().as_str(), iq_sgwplay::joinauth::WRONG);
    assert!(guest.win.get_room_error().is_empty(), "the reason sits by the box, not twice");
    assert!(!guest_here(&host), "the host seats nobody");
    std::thread::sleep(Duration::from_millis(1100));
    guest.win.invoke_room_password_retry("fish".into());
    pump_until(&[&host, &guest], 10, "the guest in the room", || guest_here(&host) && guest_here(&guest));
    assert!(!guest.win.get_room_ask_password());
    assert_eq!(rows(&guest)[0].0, "Ann (the host)", "the host plays White");
}

#[test]
fn the_host_adds_another_player_on_this_pc_in_the_room() {
    let _serial = init();
    let (host, copy) = (side(1, "red"), side(1, "sky"));
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::W, "fish", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    pump_until(&[&host], 2, "the pad listed", || !host.st.borrow().pad_list.is_empty());
    assert_eq!(host.win.get_room_add_text().as_str(), iq_lobby::addhere::LINK);
    assert!(!host.win.get_room_add_open());
    host.win.invoke_room_add_toggle();
    pump(&host);
    assert!(host.win.get_room_add_open(), "the panel opens");
    host.win.invoke_room_add_name_edited("Bo".into());
    host.win.invoke_room_add_confirm();
    pump(&host);
    let env = host.st.borrow().added_envs.first().cloned().expect("a copy's environment");
    assert!(env.iter().any(|(k, v)| k == "SGW_JOIN" && *v == format!("127.0.0.1:{port}")) && env.iter().any(|(k, v)| k == "SGW_PASSWORD" && v == "fish"), "{env:?}");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert!(copy.st.borrow_mut().start_added_role(iq_sgwplay::local::child_role_with(&get, port as i64), true));
    pump_until(&[&host, &copy], 10, "Bo in both lists", || rows(&host).iter().any(|r| r.0 == "Bo") && rows(&copy).iter().any(|r| r.0 == "Bo (you)"));
    assert!(rows(&copy).iter().any(|r| r.0 == "Ann (the host)"), "{:?}", rows(&copy));
    assert_eq!(host.win.get_room_add_text().as_str(), "", "both places taken: no link");
    host.st.borrow_mut().leave_network();
    copy.st.borrow_mut().leave_network();

    let none = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    copy.st.borrow_mut().start_joining("Cy", "127.0.0.3", none, "");
    pump_until(&[&copy], 10, "the words for no answer", || copy.st.borrow().note.starts_with("Could not reach"));
    assert_eq!(copy.st.borrow().note, format!("Could not reach 127.0.0.3:{none} on this computer: is the host game open and waiting?"));
    assert_eq!(copy.win.get_room_error().as_str(), copy.st.borrow().note.as_str(), "the room's red line says it");
}
