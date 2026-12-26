// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go::sgf::Colour;
use go_ui::together_ui::StartAction;
use go_ui::{App, MainWindow};
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, LogicalSize, Model};

type Side = (MainWindow, Rc<RefCell<App>>, SharedPads);

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn home() {
    static HOME: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    HOME.get_or_init(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
    });
}

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn side() -> Side {
    home();
    if !INIT.get() {
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    let pads = SharedPads::new();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.pad_source = Box::new(pads.clone());
    }
    (win, st, pads)
}

fn pump(sides: &[&Side], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for s in sides {
            go_ui::tick(&s.0, &s.1);
            go_ui::refresh(&s.0, &s.1);
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    until()
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port()
}

fn host(s: &Side, port: u16, seat: i64, name: &str, colour: &str) {
    host_pw(s, port, seat, name, colour, "");
}

fn host_pw(s: &Side, port: u16, seat: i64, name: &str, colour: &str, password: &str) {
    let (me, other) = (seat, 1 - seat);
    let json = format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":{me},"kind":"here","device":"keyboard","screen":0,"name":"{name}","colour":"{colour}"}},{{"index":{other},"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"{password}","name":"","extra":[]}}"#
    );
    s.1.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&json).unwrap()));
    go_ui::refresh(&s.0, &s.1);
}

fn join(s: &Side, port: u16, name: &str, colour: &str) {
    join_pw(s, port, name, colour, "");
}

fn join_pw(s: &Side, port: u16, name: &str, colour: &str, password: &str) {
    let json = format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"{password}","name":"{name}","colour":"{colour}","extra":[]}}"#);
    s.1.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&json).unwrap()));
    go_ui::refresh(&s.0, &s.1);
}

fn rows(w: &MainWindow) -> Vec<(String, String, String, i32, Option<slint::Color>)> {
    let m = w.get_room_rows();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| (r.seat.to_string(), r.who.to_string(), r.badge.to_string(), r.state, r.has_colour.then_some(r.colour))).collect()
}

fn key(w: &MainWindow, text: &str) {
    w.invoke_key(text.into(), false, false, false, false, false, false);
}

fn rgb(key: &str) -> slint::Color {
    let (r, g, b) = iq_sgwplay::seats::colour_rgb(key).unwrap();
    slint::Color::from_rgb_u8(r, g, b)
}

#[test]
fn the_game_starts_only_when_both_have_pressed_start_and_the_clock_runs_on_both() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (h, g) = (side(), side());
    let port = free_port();
    host(&h, port, 1, "Ann", "sky");
    assert!(h.0.get_room_open(), "Host opens the waiting room");
    assert!(!h.1.borrow().net_in_game(), "no game before both press Start");
    assert_eq!(h.0.get_room_title().as_str(), "Go: waiting room (host)");
    let r = rows(&h.0);
    assert_eq!((r[0].0.as_str(), r[1].0.as_str()), ("Black", "White"));
    assert_eq!(r[1].1, "Ann (you, the host)");
    assert_eq!(r[1].4, Some(rgb("sky")), "the host's row carries her colour");
    assert_eq!(r[0].3, 0, "Black is free");
    assert!(h.0.get_room_settings().starts_with("Set by the host (Ann):"), "{}", h.0.get_room_settings());
    assert!(h.0.get_room_settings().contains("Board 7x7") && h.0.get_room_settings().contains("Clock:"), "{}", h.0.get_room_settings());
    assert!(h.0.get_room_addresses().contains(&format!(":{port}")) || h.0.get_room_addresses() == "no network found");
    assert_eq!(h.0.get_room_start_text().as_str(), "Start (Enter)", "no pad plugged in: the keyboard's words only (PO 12-14)");
    assert_eq!(h.0.get_room_leave_text().as_str(), "Cancel (Esc)");
    assert!(h.0.get_room_can_start(), "the host may press Start (ready) at once; the game waits for both");

    join(&g, port, "Bo", "orange");
    assert!(g.0.get_room_open(), "the guest waits in the room at once");
    assert!(pump(&[&h, &g], 10.0, || rows(&h.0)[0].1 == "Bo" && rows(&g.0)[1].1 == "Ann (the host)" && rows(&h.0)[0].4.is_some()), "both see both: host {:?}, guest {:?}", rows(&h.0), rows(&g.0));
    let (hr, gr) = (rows(&h.0), rows(&g.0));
    assert_eq!(gr[0].1, "Bo (you)");
    assert_eq!(gr[0].3, 2, "the guest's own row is drawn as 'you'");
    assert_eq!(hr[0].4, Some(rgb("orange")), "the guest's colour on the host's room");
    assert_eq!(gr[0].4, Some(rgb("orange")));
    assert_eq!(gr[1].4, Some(rgb("sky")), "the host's colour on the guest's room");
    assert_eq!(g.0.get_room_settings(), h.0.get_room_settings(), "the guest reads the host's settings");
    assert_eq!(g.0.get_room_title().as_str(), "Go: joining Ann's table");
    assert_eq!(g.0.get_room_leave_text().as_str(), "Leave Table (Esc)");
    assert_eq!((hr[0].2.as_str(), hr[1].2.as_str()), ("Not ready", "Not ready"));

    h.0.invoke_room_start();
    assert!(pump(&[&h, &g], 5.0, || rows(&g.0)[1].2 == "Ready"), "the guest sees the host ready: {:?}", rows(&g.0));
    assert_eq!(rows(&h.0)[1].2, "Ready");
    assert_eq!(h.0.get_room_start_text().as_str(), "Not ready (Enter)");
    pump(&[&h, &g], 0.3, || false);
    assert!(!h.1.borrow().net_in_game() && !g.1.borrow().net_in_game(), "one Start is not enough");
    assert!(h.0.get_room_open() && g.0.get_room_open());

    key(&h.0, "\n");
    assert!(pump(&[&h, &g], 5.0, || rows(&g.0)[1].2 == "Not ready"), "Enter again: not ready");
    key(&h.0, "\n");
    assert!(pump(&[&h, &g], 5.0, || rows(&g.0)[1].2 == "Ready"));

    g.2.plug("padG", "Guest pad");
    pump(&[&h, &g], 0.2, || false);
    g.2.press("padG", "a");
    assert!(pump(&[&h, &g], 10.0, || h.1.borrow().net_in_game() && g.1.borrow().net_in_game()), "both press Start: the game starts");
    assert!(pump(&[&h, &g], 2.0, || !h.0.get_room_open() && !g.0.get_room_open()), "the rooms close, the boards show");
    assert_eq!(h.1.borrow().net.as_ref().unwrap().colour, Some(Colour::W));
    assert_eq!(g.1.borrow().net.as_ref().unwrap().colour, Some(Colour::B));
    assert!(!h.1.borrow().timer.paused && !g.1.borrow().timer.paused, "the clock starts with the board on both");
    assert!(h.1.borrow().together.beacon.is_none(), "no announcement in tests (and none after the start)");
    h.1.borrow_mut().net_leave();
    g.1.borrow_mut().net_leave();
}

#[test]
fn a_guest_who_leaves_puts_the_host_back_to_waiting_and_cancel_closes_the_table() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (h, g) = (side(), side());
    let port = free_port();
    host(&h, port, 0, "Ann", "sky");
    assert_eq!(rows(&h.0)[0].1, "Ann (you, the host)");
    join(&g, port, "Bo", "green");
    assert!(pump(&[&h, &g], 10.0, || rows(&h.0)[1].1 == "Bo" && rows(&g.0)[0].1 == "Ann (the host)"), "the guest sits at White");
    g.0.invoke_room_start();
    assert!(pump(&[&h, &g], 5.0, || rows(&h.0)[1].2 == "Ready"), "the host sees the guest ready");
    h.1.borrow_mut().net_new_game_settings("9", 5.5, 0, "chinese").unwrap();
    go_ui::refresh(&h.0, &h.1);
    assert!(h.0.get_room_settings().contains("Board 9x9, komi 5.5, Chinese rules"), "{}", h.0.get_room_settings());
    assert!(pump(&[&h, &g], 5.0, || g.0.get_room_settings().contains("Board 9x9") && rows(&g.0)[1].2 == "Not ready"), "the guest reads the new board and is not ready any more: {:?}", rows(&g.0));
    assert_eq!(rows(&h.0)[1].2, "Not ready");
    assert!(!h.1.borrow().net_in_game());

    key(&g.0, "\u{1b}");
    go_ui::refresh(&g.0, &g.1);
    assert!(!g.0.get_room_open() && g.1.borrow().net.is_none(), "the guest is off the table");
    assert!(pump(&[&h, &g], 5.0, || rows(&h.0)[1].3 == 0), "the seat is free again: {:?}", rows(&h.0));
    assert!(h.0.get_room_open() && h.1.borrow().net.as_ref().is_some_and(|n| n.link.is_host));
    assert!(h.0.get_room_error().contains("Bo left"), "the red line names who left: {}", h.0.get_room_error());

    join(&g, port, "Cy", "orange");
    assert!(pump(&[&h, &g], 10.0, || rows(&h.0)[1].1 == "Cy" && rows(&g.0)[0].1 == "Ann (the host)"), "a second guest: {:?}", rows(&h.0));
    key(&h.0, "\u{1b}");
    go_ui::refresh(&h.0, &h.1);
    assert!(!h.0.get_room_open() && h.1.borrow().net.is_none(), "Cancel closes the table");
    assert!(pump(&[&h, &g], 5.0, || !g.0.get_room_error().is_empty()), "the guest hears that the host left");
    assert!(g.0.get_room_open() && g.1.borrow().net.is_none(), "the guest's room stays with the red line until Leave");
    g.2.plug("padG", "Guest pad");
    pump(&[&h, &g], 0.2, || false);
    g.2.press("padG", "b");
    assert!(pump(&[&h, &g], 2.0, || !g.0.get_room_open()), "pad B leaves");
}

#[test]
fn a_refused_password_is_asked_again_in_the_room() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (h, g) = (side(), side());
    let port = free_port();
    host_pw(&h, port, 0, "Ann", "sky", "fish");
    join_pw(&g, port, "Bo", "green", "");
    assert!(pump(&[&h, &g], 10.0, || g.0.get_room_ask_password()), "no password: the room asks: {} / {}", g.0.get_room_error(), g.0.get_room_status());
    assert_eq!(g.0.get_room_password_why().as_str(), iq_sgwplay::joinauth::NEEDS);
    assert_eq!(rows(&h.0)[1].3, 0, "the host's White stays free");
    g.0.invoke_room_password_retry("shark".into());
    go_ui::refresh(&g.0, &g.1);
    assert!(!g.0.get_room_ask_password(), "Try again: connecting");
    assert!(pump(&[&h, &g], 10.0, || g.0.get_room_ask_password()), "a wrong password: asked again");
    assert!(iq_sgwplay::joinauth::is_password_refusal(g.0.get_room_password_why().as_str()), "{}", g.0.get_room_password_why());
    let t0 = Instant::now();
    loop {
        g.0.invoke_room_password_retry("fish".into());
        go_ui::refresh(&g.0, &g.1);
        if pump(&[&h, &g], 10.0, || rows(&h.0)[1].1 == "Bo" || g.0.get_room_ask_password()) && rows(&h.0)[1].1 == "Bo" {
            break;
        }
        assert!(t0.elapsed().as_secs() < 30, "the right password joins: {}", g.0.get_room_password_why());
        pump(&[&h, &g], 1.0, || false);
    }
    assert!(pump(&[&h, &g], 10.0, || rows(&g.0)[0].1 == "Ann (the host)"), "the guest is in the host's room: {:?}", rows(&g.0));
    assert!(!g.0.get_room_ask_password() && g.0.get_room_error().is_empty());
    h.1.borrow_mut().net_leave();
    g.1.borrow_mut().net_leave();
}

#[test]
fn the_host_adds_another_player_on_this_pc_in_the_room() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (h, c) = (side(), side());
    let port = free_port();
    host(&h, port, 1, "Ann", "sky");
    assert_eq!(h.0.get_room_add_text().as_str(), iq_lobby::addhere::LINK, "the quiet link under the list");
    assert!(!h.0.get_room_add_open(), "collapsed");
    h.2.plug("pad-bo", "Gamepad");
    assert!(pump(&[&h], 2.0, || !h.1.borrow().pad_list.is_empty()));
    h.0.invoke_room_add_toggle();
    go_ui::refresh(&h.0, &h.1);
    assert!(h.0.get_room_add_open() && h.0.get_room_add_device().as_str() == "Gamepad", "{}", h.0.get_room_add_device());
    h.0.invoke_room_add_name_edited("Bo".into());
    h.0.invoke_room_add_confirm();
    go_ui::refresh(&h.0, &h.1);
    let env = h.1.borrow().added_envs.first().cloned().expect("a copy's environment");
    assert!(env.iter().any(|(k, v)| k == "SGW_JOIN" && *v == format!("127.0.0.1:{port}")) && env.iter().any(|(k, v)| k == "SGW_SEAT" && v == "0"), "{env:?}");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert!(iq_sgwplay::local::added_in_room_with(&get));
    assert!(c.1.borrow_mut().start_added_role(iq_sgwplay::local::child_role_with(&get, port as i64), true));
    assert!(pump(&[&h, &c], 10.0, || rows(&h.0)[0].1 == "Bo"), "Bo sits at Black in the host's list: {:?}", rows(&h.0));
    assert_eq!(rows(&h.0)[1].1, "Ann (you, the host)");
    assert_eq!(h.0.get_room_add_text().as_str(), "", "both seats taken: no link");
    assert!(pump(&[&h, &c], 10.0, || c.0.get_room_open() && rows(&c.0)[0].1 == "Bo (you)"), "Bo's room: {:?}", rows(&c.0));
    key(&h.0, "\n");
    c.0.invoke_room_start();
    assert!(pump(&[&h, &c], 10.0, || h.1.borrow().net_in_game() && c.1.borrow().net_in_game()), "both started: host {:?} Bo {:?}", rows(&h.0), rows(&c.0));
    h.1.borrow_mut().net_leave();
    c.1.borrow_mut().net_leave();
}
