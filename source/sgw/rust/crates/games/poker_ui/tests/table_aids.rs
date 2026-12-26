// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_tableaids_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKERIQ_SEED", "7");
    }
    dir
}

fn join(a: &mut App, port: u16, name: &str, colour: usize) {
    a.think_ms = 0;
    a.lan_beacon = false;
    a.open_lobby(Some("join"));
    a.lobby.as_mut().unwrap().without_setup();
    let l = a.lobby.as_mut().unwrap();
    l.set_address(&format!("127.0.0.1:{port}"));
    l.set_join_name(name);
    l.set_join_colour(colour);
    a.lobby_finish();
}

fn badges(win: &poker_ui::MainWindow, app: &Rc<RefCell<App>>) -> Vec<String> {
    poker_ui::sync(win, app);
    let m = win.get_aid_badges();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|b| format!("{}:{}", b.name, b.aid)).collect()
}

#[test]
fn aids_are_told_only_after_the_hand_and_end_with_it() {
    let dir = home();
    let out = std::env::var("AIDS_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| dir.clone());
    std::fs::create_dir_all(&out).unwrap();
    let (w, h) = (1600u32, 900u32);
    let sw = poker_ui::shot::install(w, h);
    let shot = |name: &str| poker_ui::shot::render_png(&sw, w, h, out.join(name).to_str().unwrap()).unwrap();
    let host = Rc::new(RefCell::new(App::new(31)));
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    {
        let mut a = host.borrow_mut();
        a.think_ms = 0;
        a.lan_beacon = false;
        a.open_lobby(Some("host"));
        a.lobby.as_mut().unwrap().without_setup();
        let l = a.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
        l.set_who(2, net);
        a.lobby_finish();
        assert!(a.sess_server_running(), "{}", a.message);
    }
    let port = host.borrow().sess_server_port();
    host.borrow_mut().wire_log(true);
    let (win, gus) = poker_ui::build_seeded(32);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    join(&mut gus.borrow_mut(), port, "Gus", 1);
    let gil = Rc::new(RefCell::new(App::new(33)));
    let pump = |n: usize| {
        for _ in 0..n {
            host.borrow_mut().pump_net();
            gus.borrow_mut().pump_net();
            gil.borrow_mut().pump_net();
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let t0 = Instant::now();
    while !gus.borrow().is_guest() {
        pump(1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Gus never seated: {}", gus.borrow().message);
    }
    pump(10);
    join(&mut gil.borrow_mut(), port, "Gil", 2);
    while !gil.borrow().is_guest() {
        pump(1);
        assert!(t0.elapsed() < Duration::from_secs(40), "Gil never seated: {}", gil.borrow().message);
    }
    pump(30);
    let deal = || {
        let t = Instant::now();
        loop {
            pump(1);
            for a in [&host, &gus, &gil] {
                if a.borrow().new_hand_enabled() {
                    a.borrow_mut().new_hand();
                }
            }
            if host.borrow().in_hand && gus.borrow().in_hand && gil.borrow().in_hand {
                break;
            }
            assert!(t.elapsed() < Duration::from_secs(30), "no hand dealt: {}", host.borrow().message);
        }
        pump(20);
    };
    deal();
    assert!(badges(&win, &host).is_empty(), "nobody has an aid on: {:?}", badges(&win, &host));
    gus.borrow_mut().toggle_god();
    gil.borrow_mut().toggle_tells();
    if host.borrow().tom_enabled() {
        host.borrow_mut().toggle_tom();
    }
    pump(40);
    assert!(gus.borrow().god_on() && gil.borrow().tells_on() && host.borrow().tom_on());
    for (who, a) in [("Ann", &host), ("Gus", &gus), ("Gil", &gil)] {
        assert!(badges(&win, a).is_empty(), "{who} sees no aid during the hand: {:?}", badges(&win, a));
        let rows = win.get_aid_rows();
        let text: Vec<String> = (0..rows.row_count()).filter_map(|i| rows.row_data(i)).map(|r| format!("{}: {}", r.name, r.text)).collect();
        assert!(!text.iter().any(|t| t.contains("God Mode") || t.contains("Show Tells") || t.contains("Theory of Mind")), "{who}'s aid lines: {text:?}");
    }
    assert!(!gus.borrow().aid_board.shown_of("Ann").contains("tom"), "Theory of Mind is not even on the record");
    badges(&win, &host);
    shot("poker_host_sees_no_aid_during_the_hand.png");
    let t = Instant::now();
    while host.borrow().in_hand || gus.borrow().in_hand {
        pump(1);
        for a in [&host, &gus, &gil] {
            let mut x = a.borrow_mut();
            if x.hero_turn() {
                if x.snap.to_call(poker_ui::session::HERO) > 0 { x.fold() } else { x.primary() }
            }
        }
        if host.borrow().bot_turn() {
            host.borrow_mut().bot_go();
        }
        assert!(t.elapsed() < Duration::from_secs(60), "the hand never ended");
    }
    pump(60);
    assert!(!gus.borrow().god_on(), "Gus's God Mode ended with the hand");
    assert!(!gil.borrow().tells_on(), "Gil's Show Tells ended with the hand");
    assert!(!host.borrow().window().god_seats.contains(&1) && host.borrow().window().god_seats.is_empty(), "the host made no more figures for Gus");
    assert!(badges(&win, &gus).is_empty() && badges(&win, &host).is_empty(), "no live badge after the hand either");
    shot("poker_gus_after_the_hand.png");
    let wire = host.borrow_mut().wire_log(true);
    let mut god_lines: Vec<(String, String)> = vec![];
    for (id, line) in &wire {
        let m: serde_json::Value = serde_json::from_str(line).unwrap_or_default();
        let p = &m["payload"];
        match m["type"].as_str().unwrap_or("") {
            "FEATURE_TOGGLE" => panic!("a player's aid boxes went to {id}: {line}"),
            "GOD_MODE_SEATS" => {
                let names: Vec<String> = p["names"].as_array().cloned().unwrap_or_default().iter().filter_map(|n| n.as_str().map(String::from)).collect();
                assert!(names.len() <= 1 && names.iter().all(|n| n == "Gus"), "{line}");
                god_lines.push((id.clone(), line.clone()));
            }
            _ => {}
        }
    }
    let ids: std::collections::BTreeSet<&String> = wire.iter().map(|(i, _)| i).collect();
    let god_ids: std::collections::BTreeSet<&String> = god_lines.iter().map(|(i, _)| i).collect();
    assert!(ids.len() >= 2, "both guests were sent the table: {ids:?}");
    assert!(god_ids.len() == 1, "God Mode seats went to Gus's screen only: {god_lines:?}");
    let rows = gus.borrow().assists_rows();
    eprintln!("hand summary aids at Gus: {rows:?}");
    assert!(rows.iter().any(|(n, v)| n == "Gus" && v.iter().any(|a| a.starts_with("God Mode ("))), "{rows:?}");
    assert!(rows.iter().any(|(n, v)| n == "Gil" && v.iter().any(|a| a.starts_with("Show Tells ("))), "{rows:?}");
    assert!(!rows.iter().any(|(_, v)| v.iter().any(|a| a.contains("Theory of Mind"))), "the summary names no Theory of Mind: {rows:?}");
    assert!(!host.borrow().assists_banner().contains("Theory of Mind") && !gus.borrow().assists_banner().contains("Theory of Mind"));
    assert!(gus.borrow().assists_banner().contains("God Mode") && host.borrow().assists_banner().contains("God Mode"), "{}", host.borrow().assists_banner());
    assert!(host.borrow().assists_banner().contains("Show Tells"), "{}", host.borrow().assists_banner());
    let (summary, timeline) = host.borrow().aid_report();
    eprintln!("report: {summary:?}\ntimeline: {timeline:?}");
    assert!(summary.iter().any(|l| l.starts_with("Gus: God Mode")), "{summary:?}");
    assert!(summary.iter().any(|l| l.starts_with("Gil: Show Tells")), "{summary:?}");
    assert!(!summary.iter().chain(timeline.iter()).any(|l| l.contains("Theory of Mind")), "the match PDF's aid lines name no Theory of Mind: {summary:?} {timeline:?}");
    assert!(timeline.iter().any(|l| l.starts_with("Gus had God Mode on ") && l.contains("hand 1, ")), "{timeline:?}");
    deal();
    assert!(!gus.borrow().god_on() && !gil.borrow().tells_on(), "hand 2 starts with both aids off");
    gus.borrow_mut().toggle_god();
    pump(40);
    assert!(gus.borrow().god_on() && badges(&win, &gil).is_empty());
    host.borrow_mut().set_aids_off(true);
    pump(60);
    assert!(gus.borrow().aids_ruled_off() && gil.borrow().aids_ruled_off(), "every guest is told");
    assert!(!gus.borrow().god_on(), "Gus's God Mode went off");
    assert!(badges(&win, &gil).is_empty(), "no dot left: {:?}", badges(&win, &gil));
    gus.borrow_mut().toggle_god();
    pump(20);
    assert!(!gus.borrow().god_on() && !gus.borrow().god_enabled(), "the box is greyed and does nothing");
    assert!(gil.borrow().tom_enabled(), "Theory of Mind is not under the aids rule");
    poker_ui::sync(&win, &gil);
    let rows = win.get_aid_rows();
    let first = rows.row_data(0).map(|r| format!("{}: {}", r.name, r.text)).unwrap_or_default();
    assert_eq!(first, "Host: aids off for everyone");
    assert_eq!(win.get_room_aids_rule(), 2);
    shot("poker_gil_aids_off_by_host.png");
    let (_, timeline) = host.borrow().aid_report();
    assert!(timeline.iter().any(|l| l.starts_with("The host turned aids off for everyone at hand 2")), "{timeline:?}");
    host.borrow_mut().set_aids_off(false);
    pump(40);
    assert!(!gus.borrow().aids_ruled_off() && gus.borrow().god_enabled(), "allowed again");
    for a in [&host, &gus, &gil] {
        a.borrow_mut().leave_network();
    }
}
