// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_vote_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKERIQ_SEED", "11");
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

#[test]
fn every_screen_not_yet_ready_is_told_who_waits_for_it() {
    let dir = home();
    let out = std::env::var("POKER_VOTE_OUT").map(std::path::PathBuf::from).unwrap_or_else(|_| dir.clone());
    let _ = std::fs::create_dir_all(&out);
    let (w, h) = (1600u32, 900u32);
    let sw = poker_ui::shot::install(w, h);
    let shot = |name: &str| {
        let p = out.join(name);
        poker_ui::shot::render_png(&sw, w, h, p.to_str().unwrap()).unwrap();
        eprintln!("picture: {}", p.display());
    };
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
    let (win, gus) = poker_ui::build_seeded(32);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    join(&mut gus.borrow_mut(), port, "Gus", 1);
    let gil = Rc::new(RefCell::new(App::new(33)));
    let all = [&host, &gus, &gil];
    let pump = |n: usize| {
        for _ in 0..n {
            for a in all {
                a.borrow_mut().pump_net();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let t0 = Instant::now();
    while !gus.borrow().is_guest() {
        pump(1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Gus never seated");
    }
    pump(10);
    join(&mut gil.borrow_mut(), port, "Gil", 2);
    while !gil.borrow().is_guest() {
        pump(1);
        assert!(t0.elapsed() < Duration::from_secs(40), "Gil never seated");
    }
    pump(30);
    let mut started = false;
    loop {
        assert!(t0.elapsed() < Duration::from_secs(120), "stuck: {}", host.borrow().message);
        pump(1);
        if !started {
            for a in all {
                if a.borrow().new_hand_enabled() {
                    a.borrow_mut().new_hand();
                }
            }
            started = host.borrow().in_hand;
            continue;
        }
        for a in all {
            let mut x = a.borrow_mut();
            if x.hero_turn() {
                if x.snap.to_call(poker_ui::session::HERO) > 0 {
                    x.fold();
                } else {
                    x.primary();
                }
            }
        }
        if host.borrow().bot_turn() {
            host.borrow_mut().bot_go();
        }
        if !host.borrow().in_hand && !gus.borrow().in_hand && !gil.borrow().in_hand {
            break;
        }
    }
    pump(40);
    let banner = |a: &Rc<RefCell<App>>| a.borrow().vote_banner();
    for a in all {
        assert_eq!(banner(a), "", "a vote line before anyone pressed New Hand");
    }
    gus.borrow_mut().new_hand();
    pump(20);
    let (bh, bg, bl) = (banner(&host), banner(&gus), banner(&gil));
    eprintln!("after Gus:\n  Ann: {bh}\n  Gus: {bg}\n  Gil: {bl}");
    assert!(bh.starts_with("Gus is ready for the next hand and waiting for you") && bh.contains("(and for Gil)") && bh.contains("press New Hand"), "{bh}");
    assert!(bl.starts_with("Gus is ready for the next hand and waiting for you") && bl.contains("(and for Ann)"), "{bl}");
    assert_eq!(bg, "You are ready for the next hand. Waiting for Ann and Gil to press New Hand.");
    poker_ui::sync(&win, &host);
    assert_eq!(win.get_vote_note().as_str(), bh);
    shot("vote_host_after_gus.png");
    poker_ui::sync(&win, &gus);
    assert_eq!(win.get_vote_note().as_str(), bg);
    shot("vote_gus_after_gus.png");
    gil.borrow_mut().summary_open = true;
    win.set_summary_stats(false);
    poker_ui::sync(&win, &gil);
    assert!(win.get_summary_open());
    assert_eq!(win.get_vote_note().as_str(), bl);
    shot("vote_gil_summary_after_gus.png");
    win.set_summary_stats(true);
    poker_ui::sync(&win, &gil);
    shot("vote_gil_stats_after_gus.png");
    win.set_summary_stats(false);
    gil.borrow_mut().summary_open = false;
    host.borrow_mut().new_hand();
    pump(20);
    let (bh, bg, bl) = (banner(&host), banner(&gus), banner(&gil));
    eprintln!("after Ann:\n  Ann: {bh}\n  Gus: {bg}\n  Gil: {bl}");
    assert_eq!(bh, "You are ready for the next hand. Waiting for Gil to press New Hand.");
    assert_eq!(bg, "You are ready for the next hand. Waiting for Gil to press New Hand.");
    assert_eq!(bl, "Ann and Gus are ready for the next hand and waiting for you: press New Hand (N).");
    poker_ui::sync(&win, &gil);
    shot("vote_gil_after_ann.png");
    gil.borrow_mut().new_hand();
    let t1 = Instant::now();
    while !(host.borrow().in_hand && gus.borrow().in_hand && gil.borrow().in_hand) {
        pump(1);
        assert!(t1.elapsed() < Duration::from_secs(20), "no deal after every vote");
    }
    pump(10);
    for a in all {
        assert_eq!(banner(a), "", "a vote line in the new hand");
    }
    for a in all {
        a.borrow_mut().leave_network();
    }
}
