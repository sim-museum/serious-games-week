// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::lobby::{Focus, LobbyModel};
use iq_sgwplay::pads::PadInfo;
use iq_sgwplay::seats::{KEYBOARD, Plan, Seat};
use poker_ui::App;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_setup_together_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("POKERIQ_SEED", "5");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    dir
}

fn app(seed: u128) -> App {
    let mut a = App::new(seed);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

fn copy_from(env: &[(String, String)], seed: u128) -> App {
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let role = iq_sgwplay::local::child_role_with(&get, 47820).expect("a copy's environment");
    let room = iq_sgwplay::local::added_in_room_with(&get);
    let mut c = app(seed);
    c.start_added(role, room);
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

fn pads(path: &str) -> Vec<PadInfo> {
    vec![PadInfo { path: path.into(), name: "Gamepad".into() }]
}

fn setup(me: &str, here: &[&str], net: usize, pad: &str) -> LobbyModel {
    let mut m = LobbyModel::new(poker_ui::hubapp::rules(), None, "", pads(pad), 2).with_setup();
    m.choose(if net > 0 { "host" } else { "join" });
    m.set_row_name(0, me);
    for n in here {
        m.add_here();
        let Focus::Row(row) = m.focus else { panic!("the frame on the new row") };
        m.set_row_name(row, n);
    }
    m.set_net_count(net);
    assert!(m.next(), "Next: {:?}", m.trouble);
    m
}

#[test]
fn host_with_a_player_here_and_a_guest_pc_of_two_and_a_typed_remote_guest() {
    let dir = home();
    let port = std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    let mut m = setup("Ann", &["Bo"], 3, "pad-bo");
    assert_eq!(m.mode_key(), "host");
    m.set_port(&port.to_string());
    m.set_host_password("fish");
    let hp = m.accept().expect("hosting");
    assert_eq!(hp.mode, "host");
    assert_eq!(hp.seats.iter().filter(|s| s.kind == "net").count(), 3);
    let mut host = app(71);
    host.apply_plan(&hp);
    assert!(host.sess_server_running(), "{}", host.message);
    assert_eq!(host.added_envs.len(), 1, "a window for Bo");
    let mut bo = copy_from(&host.added_envs[0].clone(), 72);

    let mut m = setup("Cy", &["Di"], 0, "pad-di");
    m.set_mode_key("join");
    m.set_address(&format!("127.0.0.1:{port}"));
    m.set_join_password("fish");
    let jp: Plan = m.accept().expect("joining");
    assert_eq!((jp.mode.as_str(), jp.name.as_str(), jp.extra.len()), ("join", "Cy", 1));
    let mut cy = app(73);
    cy.apply_plan(&jp);
    assert_eq!(cy.added_envs.len(), 1, "Di's window joins together with Cy: {}", cy.message);
    let env = cy.added_envs[0].clone();
    assert!(env.iter().any(|(a, b)| a == "SGW_JOIN" && *b == format!("127.0.0.1:{port}")) && env.iter().any(|(a, b)| a == "SGW_NAME" && b == "Di") && env.iter().any(|(a, b)| a == "SGW_PASSWORD" && b == "fish"), "{env:?}");
    let mut di = copy_from(&env, 74);

    let mut ed_plan = Plan::new("pokeriq", "join", vec![Seat::with(0, "here", KEYBOARD, 0)]);
    ed_plan.address = format!("127.0.0.2:{port}");
    ed_plan.name = "Ed".into();
    ed_plan.colour = "red".into();
    ed_plan.password = "fish".into();
    let mut ed = app(75);
    ed.apply_plan(&ed_plan);

    let t0 = Instant::now();
    loop {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di, &mut ed], 1);
        let v = host.room_view().expect("the host's room");
        let who: Vec<String> = v.rows.iter().map(|r| r.who.clone()).collect();
        if ["Bo", "Cy", "Di", "Ed"].iter().all(|n| who.iter().any(|w| w == n)) {
            assert!(who.contains(&"Ann (you, the host)".to_string()), "{who:?}");
            break;
        }
        if ed.room_view().is_some_and(|v| v.ask_password && v.password_why.starts_with("Too many")) {
            std::thread::sleep(Duration::from_millis(1100));
            ed.room_password_retry("fish");
        }
        assert!(t0.elapsed() < Duration::from_secs(30), "everyone in the host's list: {who:?} / bo: {} / di: {} / ed: {}", bo.message, di.message, ed.message);
    }
    let t0 = Instant::now();
    while !di.room_view().is_some_and(|v| ["Ann (host)", "Bo", "Cy", "Di (you)", "Ed"].iter().all(|n| v.rows.iter().any(|r| r.who == *n))) {
        pump(&mut [&mut host, &mut bo, &mut cy, &mut di, &mut ed], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Di's list: {:?}", di.room_view().map(|v| v.rows.iter().map(|r| r.who.clone()).collect::<Vec<_>>()));
    }
    for a in [&mut host, &mut bo, &mut cy, &mut di, &mut ed] {
        a.leave_network();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_joining_pc_of_three_brings_all_three() {
    let dir = home();
    let port = std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    let mut m = setup("Ann", &[], 3, "pad-x");
    m.set_port(&port.to_string());
    let hp = m.accept().expect("hosting");
    let mut host = app(81);
    host.apply_plan(&hp);
    assert!(host.sess_server_running(), "{}", host.message);

    let two = vec![PadInfo { path: "pad-di".into(), name: "Gamepad".into() }, PadInfo { path: "pad-fay".into(), name: "Gamepad".into() }];
    let mut m = LobbyModel::new(poker_ui::hubapp::rules(), None, "", two, 3).with_setup();
    m.choose("join");
    m.set_row_name(0, "Cy");
    for n in ["Di", "Fay"] {
        m.add_here();
        let Focus::Row(row) = m.focus else { panic!("the frame on the new row") };
        m.set_row_name(row, n);
    }
    assert!(m.next(), "Next: {:?}", m.trouble);
    m.set_mode_key("join");
    m.set_address(&format!("127.0.0.1:{port}"));
    let jp: Plan = m.accept().expect("joining");
    assert_eq!(jp.extra.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Di", "Fay"]);
    let mut devs: Vec<&str> = jp.extra.iter().map(|s| s.device.as_str()).collect();
    devs.sort();
    assert_eq!(devs, ["pad-di", "pad-fay"], "a game pad each");
    let mut cols: Vec<String> = std::iter::once(jp.colour.clone()).chain(jp.extra.iter().map(|s| s.colour.clone())).collect();
    assert!(cols.iter().all(|c| !c.is_empty()), "{cols:?}");
    cols.sort();
    cols.dedup();
    assert_eq!(cols.len(), 3, "three colours, each their own");
    let mut cy = app(83);
    cy.apply_plan(&jp);
    assert_eq!(cy.added_envs.len(), 2, "a window each for Di and Fay: {}", cy.message);
    let mut di = copy_from(&cy.added_envs[0].clone(), 84);
    let mut fay = copy_from(&cy.added_envs[1].clone(), 85);
    let t0 = Instant::now();
    loop {
        pump(&mut [&mut host, &mut cy, &mut di, &mut fay], 1);
        let who: Vec<String> = host.room_view().expect("the host's room").rows.iter().map(|r| r.who.clone()).collect();
        if ["Cy", "Di", "Fay"].iter().all(|n| who.iter().any(|w| w == n)) {
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(30), "all three in the host's list: {who:?} / di: {} / fay: {}", di.message, fay.message);
    }
    for a in [&mut host, &mut cy, &mut di, &mut fay] {
        a.leave_network();
    }
    let _ = std::fs::remove_dir_all(&dir);
}
