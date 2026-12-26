// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::window::OPEN_SEAT;
use poker_ui::App;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_leaves_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKERIQ_SEED", "17");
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
fn a_guest_who_leaves_folds_and_empties_the_seat() {
    let _dir = home();
    i_slint_backend_testing::init_no_event_loop();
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
    }
    let port = host.borrow().sess_server_port();
    let gus = Rc::new(RefCell::new(App::new(32)));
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
    join(&mut gus.borrow_mut(), port, "Gus", 1);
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
    let gil_seat = gil.borrow().guest.as_ref().unwrap().my_seat().unwrap();
    let mut dealt = false;
    while !dealt {
        assert!(t0.elapsed() < Duration::from_secs(60), "no hand");
        pump(1);
        for a in all {
            if a.borrow().new_hand_enabled() {
                a.borrow_mut().new_hand();
            }
        }
        dealt = host.borrow().in_hand && gil.borrow().in_hand && gus.borrow().in_hand;
    }
    pump(5);
    let total: i64 = host.borrow().window().g.players.iter().map(|p| p.stack + p.total_invested).sum();
    let gil_in = host.borrow().window().g.players[gil_seat].total_invested;
    assert!(host.borrow().window().g.players[gil_seat].active, "Gil was not in the hand");
    gil.borrow_mut().leave_network();
    let t1 = Instant::now();
    loop {
        assert!(t1.elapsed() < Duration::from_secs(20), "the host never saw Gil leave");
        pump(1);
        if host.borrow().window().g.players[gil_seat].name == OPEN_SEAT {
            break;
        }
    }
    {
        let h = host.borrow();
        let p = &h.window().g.players[gil_seat];
        assert!(!p.active, "Gil's hand was not folded");
        assert_ne!(p.style, "network_human");
        assert!(!h.window().network_seats.contains(&gil_seat));
        assert!(h.window().open_seats.contains(&gil_seat), "the seat is not empty");
        assert_eq!(p.total_invested, gil_in, "Gil's chips left the pot");
    }
    pump(5);
    assert!(host.borrow().chat.iter().any(|t| t.contains("Gil left the table")), "{:?}", host.borrow().chat);
    let t2 = Instant::now();
    while !gus.borrow().chat.iter().any(|t| t.contains("Gil left the table")) && t2.elapsed() < Duration::from_secs(10) {
        pump(1);
    }
    assert!(gus.borrow().chat.iter().any(|t| t.contains("Gil left the table")), "Gus was not told: {:?}", gus.borrow().chat);
    loop {
        assert!(t0.elapsed() < Duration::from_secs(180), "stuck: {}", host.borrow().message);
        pump(1);
        for a in [&host, &gus] {
            let mut x = a.borrow_mut();
            if x.hero_turn() {
                if x.snap.to_call(poker_ui::session::HERO) > 30 {
                    x.fold();
                } else {
                    x.primary();
                }
            }
        }
        if host.borrow().bot_turn() {
            host.borrow_mut().bot_go();
        }
        if !host.borrow().in_hand {
            break;
        }
    }
    pump(20);
    {
        let h = host.borrow();
        let after: i64 = h.window().g.players.iter().map(|p| p.stack).sum();
        assert_eq!(after, total, "chips made or lost");
        assert!(!h.window().last_pot_breakdown.iter().any(|p| p.winners.iter().any(|w| w == "Gil")), "the leaver won a pot");
    }
    gus.borrow_mut().new_hand();
    pump(10);
    host.borrow_mut().new_hand();
    let t3 = Instant::now();
    while !host.borrow().in_hand {
        pump(1);
        assert!(t3.elapsed() < Duration::from_secs(20), "the next hand waited for the player who left: {}", host.borrow().vote_banner());
    }
    {
        let h = host.borrow();
        let p = &h.window().g.players[gil_seat];
        assert!(!p.active && p.hand.is_empty(), "the empty seat was dealt in");
        assert_eq!(p.name, OPEN_SEAT);
    }
    let gil2 = Rc::new(RefCell::new(App::new(34)));
    join(&mut gil2.borrow_mut(), port, "Gil", 2);
    let t4 = Instant::now();
    while !gil2.borrow().is_guest() {
        for a in [&host, &gus, &gil2] {
            a.borrow_mut().pump_net();
        }
        std::thread::sleep(Duration::from_millis(2));
        assert!(t4.elapsed() < Duration::from_secs(20), "Gil could not take a seat again: {}", gil2.borrow().message);
    }
    eprintln!("Gil left seat {}, came back at seat {}", gil_seat + 1, gil2.borrow().guest.as_ref().unwrap().my_seat().unwrap() + 1);
    for a in [&host, &gus, &gil2] {
        a.borrow_mut().leave_network();
    }
}
