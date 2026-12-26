// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PY: &str = "/home/user/sgw/MON/pokerIQ/venv/bin/python";

fn act(a: &mut App) {
    if a.hero_turn() {
        let owe = a.snap.to_call(poker_ui::session::HERO);
        if owe > 20 {
            a.fold();
        } else {
            a.primary();
        }
    }
}

#[test]
fn rust_guest_window_plays_three_hands_at_the_python_host() {
    if !std::path::Path::new(PY).exists() {
        eprintln!("SKIP: {PY} not found");
        return;
    }
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_netpy_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("POKERIQ_SEED", "5");
    }
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let out = dir.join("host.json");
    let mut child = Command::new(PY)
        .arg(root.join("tools/poker_ui/net_host_py.py"))
        .args([port.to_string(), "7".into(), "3".into(), out.display().to_string()])
        .env("SGW_OFF", "1")
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("HOME", &dir)
        .env("XDG_CONFIG_HOME", &dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut guest = App::new(9);
    guest.think_ms = 0;
    guest.lan_beacon = false;
    let t0 = Instant::now();
    while guest.guest.is_none() {
        assert!(t0.elapsed() < Duration::from_secs(120), "python host never listened");
        guest.open_lobby(Some("join"));
        guest.lobby.as_mut().unwrap().without_setup();
        {
            let l = guest.lobby.as_mut().unwrap();
            l.set_address(&format!("127.0.0.1:{port}"));
            l.set_join_name("Gus");
            l.set_join_colour(1);
        }
        guest.lobby_finish();
        if guest.guest.is_none() {
            guest.close_lobby();
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    while !guest.is_guest() {
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(120), "never seated: {}", guest.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
    let mut actions = 0;
    let mut done_hands = 0;
    while done_hands < 3 {
        assert!(t0.elapsed() < Duration::from_secs(240), "stuck: {}", guest.message);
        guest.pump_net();
        if guest.hero_turn() {
            act(&mut guest);
            actions += 1;
        }
        done_hands = guest.guest.as_ref().unwrap().t.hands_ended;
        std::thread::sleep(Duration::from_millis(2));
    }
    for _ in 0..60 {
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
    child.wait().unwrap();
    let rec: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    let mut same = 0;
    let mut same_names = 0;
    for k in 0..6 {
        let py_stack = rec["stacks"][(seat + k) % 6].as_i64().unwrap();
        let py_name = rec["names"][(seat + k) % 6].as_str().unwrap();
        assert_eq!(guest.snap.players[k].stack, py_stack, "slot {k} {py_name}");
        if k == 0 || guest.snap.players[k].name == py_name {
            same_names += 1;
        }
        same += 1;
    }
    eprintln!("python host, rust guest window: 3 hands, {actions} actions by the guest's buttons, {same}/6 seats equal in stack, {same_names}/6 in name");
    assert!(same_names >= 3);
    assert_eq!(guest.snap.players[0].name, "Gus");
    guest.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}
