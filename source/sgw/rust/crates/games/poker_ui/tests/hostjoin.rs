// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_lobby::{addhere::LINK, RowState};
use iq_sgwplay::pads::PadInfo;
use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
use poker_ui::App;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_hostjoin_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("POKERIQ_SEED", "5");
        std::env::set_var("SGW_SCREENS", "2");
    }
    dir
}

fn app(seed: u128) -> App {
    let mut a = App::new(seed);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

fn join_plan(address: &str, name: &str, colour: &str, password: &str) -> Plan {
    let mut jp = Plan::new("pokeriq", "join", vec![Seat::with(0, "here", KEYBOARD, 0)]);
    jp.address = address.into();
    jp.name = name.into();
    jp.colour = colour.into();
    jp.password = password.into();
    jp
}

fn copy_from(env: &[(String, String)], seed: u128) -> App {
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let role = iq_sgwplay::local::child_role_with(&get, 47820).expect("a copy's environment");
    assert_eq!(role.seat, -1, "an added player takes any free seat");
    assert!(iq_sgwplay::local::added_in_room_with(&get), "a guest of the room");
    let mut c = app(seed);
    c.start_added(role, true);
    c
}

fn pump(apps: &mut [&mut App], n: usize) {
    for _ in 0..n {
        for a in apps.iter_mut() {
            a.pump_net();
        }
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn names(v: &iq_lobby::RoomView) -> Vec<String> {
    v.rows.iter().map(|r| r.who.clone()).collect()
}

#[test]
fn host_two_here_a_local_guest_a_typed_remote_guest_and_a_guest_pc_with_two() {
    let dir = home();
    let port = std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    let mut seats = vec![Seat::with(0, "here", KEYBOARD, 0)];
    seats[0].name = "Ann".into();
    seats[0].colour = "sky".into();
    seats.extend((1..6).map(|i| Seat::with(i, "net", "", 0)));
    let mut hp = Plan::new("pokeriq", "host", seats);
    hp.port = port as i64;
    hp.password = "fish".into();
    let mut host = app(71);
    host.apply_plan(&hp);
    assert!(host.sess_server_running(), "{}", host.message);
    let v = host.room_view().expect("the host's room");
    assert_eq!((v.add_text.as_str(), v.add_open), (LINK, false), "the quiet link, collapsed");

    host.pad_list = vec![PadInfo { path: "pad-bo".into(), name: "Gamepad".into() }];
    host.room_add_toggle();
    let v = host.room_view().unwrap();
    assert!(v.add_open && v.add_device == "Gamepad" && v.add_screen.starts_with("Monitor 2"), "{v:?}");
    host.room_add_name("Bo");
    host.room_add_confirm();
    assert_eq!(host.added_envs.len(), 1);
    let env = host.added_envs[0].clone();
    let has = |k: &str, v: &str| env.iter().any(|(a, b)| a == k && b == v);
    assert!(has("SGW_JOIN", &format!("127.0.0.1:{port}")) && has("SGW_PASSWORD", "fish") && has("SGW_PAD", "pad-bo") && has("SGW_SCREEN", "1") && has("SGW_NAME", "Bo"), "{env:?}");
    let mut bo = copy_from(&env, 72);
    let mut cy = app(73);
    cy.apply_plan(&join_plan(&format!("127.0.0.1:{port}"), "Cy", "orange", "fish"));
    let t0 = Instant::now();
    while !cy.room_view().is_some_and(|v| v.rows.iter().any(|r| r.who == "Cy (you)")) {
        pump(&mut [&mut host, &mut bo, &mut cy], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Cy seated: {} {:?}", cy.message, cy.room_view());
    }
    let typed = format!("127.0.0.2:{port}");
    let mut di = app(74);
    di.apply_plan(&join_plan(&typed, "Di", "green", "trout"));
    let t0 = Instant::now();
    while !di.room_view().is_some_and(|v| v.ask_password) {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Di is asked for the password: {} {:?}", di.message, di.room_view());
    }
    assert_eq!(di.room_view().unwrap().password_why, iq_sgwplay::joinauth::WRONG);
    assert_eq!(di.room_view().unwrap().add_text, "", "no link while the password is asked");
    std::thread::sleep(Duration::from_millis(1100));
    di.room_password_retry("fish");
    let t0 = Instant::now();
    while !di.room_view().is_some_and(|v| v.rows.iter().any(|r| r.who == "Di (you)")) {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di], 1);
        if di.room_view().is_some_and(|v| v.ask_password && v.password_why.starts_with("Too many")) {
            std::thread::sleep(Duration::from_millis(1100));
            di.room_password_retry("fish");
        }
        assert!(t0.elapsed() < Duration::from_secs(20), "Di seated: {} {:?}", di.message, di.room_view());
    }
    di.pad_list = vec![PadInfo { path: "pad-ed".into(), name: "Gamepad".into() }];
    let v = di.room_view().unwrap();
    assert_eq!(v.add_text, LINK, "a guest's room has the link too");
    di.room_add_toggle();
    di.room_add_name("Ed");
    di.room_add_confirm();
    let env = di.added_envs[0].clone();
    assert!(env.iter().any(|(a, b)| a == "SGW_JOIN" && *b == typed) && env.iter().any(|(a, b)| a == "SGW_PASSWORD" && b == "fish"), "{env:?}");
    let mut ed = copy_from(&env, 75);

    let t0 = Instant::now();
    loop {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di, &mut ed], 1);
        let v = host.room_view().unwrap();
        let mut who = names(&v);
        who.sort();
        if who.iter().filter(|w| ["Bo", "Cy", "Di", "Ed"].contains(&w.as_str())).count() == 4 {
            assert!(who.contains(&"Ann (you, the host)".to_string()), "{who:?}");
            assert_eq!(v.rows.iter().filter(|r| r.state == RowState::Free).count(), 1, "{:?}", v.rows);
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(30), "everyone in the host's list: {:?} / Bo: {} / Ed: {}", names(&v), bo.message, ed.message);
    }
    let t0 = Instant::now();
    while !bo.room_view().is_some_and(|v| ["Ann (host)", "Bo (you)", "Cy", "Di", "Ed"].iter().all(|n| v.rows.iter().any(|r| r.who == *n))) {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di, &mut ed], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Bo's list: {:?}", bo.room_view().map(|v| names(&v)));
    }
    let t0 = Instant::now();
    while !cy.room_view().is_some_and(|v| ["Ann (host)", "Bo", "Di", "Ed", "Cy (you)"].iter().all(|n| v.rows.iter().any(|r| r.who == *n))) {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di, &mut ed], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Cy's list: {:?}", cy.room_view().map(|v| names(&v)));
    }
    host.room_start();
    let t0 = Instant::now();
    while !(cy.in_hand && di.in_hand) {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di, &mut ed], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "dealt in: cy {} di {}", cy.message, di.message);
    }
    for a in [&mut host, &mut bo, &mut cy, &mut di, &mut ed] {
        a.leave_network();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_typed_address_that_does_not_answer() {
    let _dir = home();
    let none = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut a = app(81);
    a.apply_plan(&join_plan(&format!("127.0.0.3:{none}"), "Fay", "orange", ""));
    assert!(a.guest.is_none());
    assert_eq!(a.message, format!("Could not reach 127.0.0.3:{none} on this computer: is the host game open and waiting?"));
}
