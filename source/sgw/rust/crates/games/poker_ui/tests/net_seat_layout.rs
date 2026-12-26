// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_seatlayout_{}", std::process::id()));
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

fn places(win: &poker_ui::MainWindow, app: &Rc<RefCell<App>>) -> Vec<(String, bool)> {
    poker_ui::sync(win, app);
    win.get_seats().iter().map(|s| (s.name.to_string(), s.hero)).collect()
}

#[test]
fn every_screen_lays_the_table_out_alike_and_a_folded_guest_has_bars_and_tom() {
    let dir = home();
    let (w, h) = (1920u32, 1080u32);
    let sw = poker_ui::shot::install(w, h);
    let shot = |name: &str| {
        let p = dir.join(name);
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
    let gus_seat = gus.borrow().guest.as_ref().unwrap().my_seat().unwrap();
    let gil_seat = gil.borrow().guest.as_ref().unwrap().my_seat().unwrap();
    assert_ne!(gus_seat, gil_seat);

    let mut dealt = false;
    while !dealt {
        assert!(t0.elapsed() < Duration::from_secs(60), "no hand dealt: {}", host.borrow().message);
        pump(1);
        for a in [&host, &gus, &gil] {
            if a.borrow().new_hand_enabled() {
                a.borrow_mut().new_hand();
            }
        }
        dealt = host.borrow().in_hand && gus.borrow().snap.dealt && gil.borrow().snap.dealt && gus.borrow().in_hand && gil.borrow().in_hand;
    }
    pump(20);
    let hp = places(&win, &host);
    let names: Vec<String> = hp.iter().map(|p| p.0.clone()).collect();
    let host_names: Vec<String> = host.borrow().window().g.players.iter().map(|p| p.name.clone()).collect();
    assert_eq!(names, host_names, "the host's places are its table seats");
    for (who, app, seat) in [("Gus", &gus, gus_seat), ("Gil", &gil, gil_seat)] {
        let gp = places(&win, app);
        let gn: Vec<String> = gp.iter().map(|p| p.0.clone()).collect();
        assert_eq!(gn, names, "{who} (seat {}) lays the table out differently from the host", seat + 1);
        for (p, (_, hero)) in gp.iter().enumerate() {
            assert_eq!(*hero, p == seat, "{who}: the highlighted place {p} is not its own seat {seat}");
        }
        assert_eq!(gn[seat], who);
    }
    assert!(hp[0].1 && hp.iter().filter(|p| p.1).count() == 1, "the host's own seat is highlighted");
    eprintln!("places 0..5 on every screen: {names:?} (Gus seat {}, Gil seat {})", gus_seat + 1, gil_seat + 1);
    places(&win, &host);
    shot("layout_host.png");
    places(&win, &gus);
    shot("layout_gus.png");

    {
        poker_ui::sync(&win, &gus);
        let g = gus.borrow();
        assert!(g.panel_rows().is_none(), "a guest still in the hand has a stats panel");
        assert!(g.tom_enabled());
        for p in 0..6 {
            if p != gus_seat {
                assert!(win.get_seats().row_data(p).unwrap().c0.back, "a guest in the hand sees seat {p}'s cards");
            }
        }
        assert_eq!(win.get_stat_rows().row_count(), 0);
    }

    let mut proven = std::collections::BTreeSet::new();
    let mut hands = 0;
    let mut streets_seen = std::collections::BTreeSet::new();
    let mut tom_boards = std::collections::BTreeSet::new();
    while proven.len() < 3 {
        hands += 1;
        assert!(hands <= 12, "in 12 hands the flop, turn and river never each had a computer player in after the guest folded: {proven:?}");
        if hands > 1 {
            let t1 = Instant::now();
            while !(host.borrow().in_hand && gus.borrow().in_hand && gil.borrow().in_hand) {
                assert!(t1.elapsed() < Duration::from_secs(30), "no next hand: {}", host.borrow().message);
                pump(1);
                for a in [&host, &gus, &gil] {
                    if a.borrow().new_hand_enabled() {
                        a.borrow_mut().new_hand();
                    }
                }
            }
        }
        let (mut folded, mut gil_folded, mut watched) = (false, false, false);
        let mut seen_this_hand = std::collections::BTreeSet::new();
        loop {
            assert!(t0.elapsed() < Duration::from_secs(400), "stuck: {}", host.borrow().message);
            pump(1);
            for (g, done) in [(&gus, &mut folded), (&gil, &mut gil_folded)] {
                let mut x = g.borrow_mut();
                if !*done && x.hero_turn() {
                    if x.snap.to_call(poker_ui::session::HERO) > 0 {
                        x.fold();
                        *done = true;
                    } else {
                        x.primary();
                    }
                }
            }
            if folded && !watched && gus.borrow().spectating() {
                let mut g = gus.borrow_mut();
                assert!(g.tom_enabled(), "Theory of Mind greyed out after the guest folded");
                if !g.tom_on() {
                    g.toggle_tom();
                }
                assert!(g.tom_on());
                watched = true;
            }
            {
                let mut x = host.borrow_mut();
                if x.hero_turn() {
                    if x.snap.to_call(poker_ui::session::HERO) > 20 {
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
            let board = gus.borrow().snap.board.len();
            if !watched || board < 3 || seen_this_hand.contains(&board) || !gus.borrow().in_hand {
                continue;
            }
            pump(10);
            if gus.borrow().snap.board.len() != board || !gus.borrow().in_hand {
                continue;
            }
            poker_ui::sync(&win, &gus);
            assert!(win.get_tom_en(), "street {board}: Theory of Mind greyed out");
            assert!(win.get_stats_on(), "street {board}: no stats panel for the folded guest");
            let rows: Vec<_> = win.get_stat_rows().iter().collect();
            let snap = gus.borrow().snap.clone();
            let mut bars = 0;
            for (k, p) in snap.players.iter().enumerate() {
                let r = rows.iter().find(|r| r.name.as_str() == p.name);
                if !p.active {
                    assert!(r.is_none_or(|r| r.bar.is_empty()), "{}: a folded player has a bar", p.name);
                    continue;
                }
                let r = r.unwrap_or_else(|| panic!("no row for {}", p.name));
                if p.hand.len() >= 2 && k != 0 {
                    assert_eq!(r.bar.as_str(), "x", "street {board}: {} (still in, cards shown) has no bar: {r:?}", p.name);
                    assert!(r.frac > 0.0 || r.think >= 0.0, "{}: an empty bar", p.name);
                    bars += 1;
                } else if k != 0 {
                    panic!("street {board}: {} is still in and its cards were not sent to the folded guest: {r:?}", p.name);
                }
            }
        if gil_folded {
            let r = win.get_seats().row_data(gil_seat).unwrap();
            assert!(r.folded && r.best.as_str() != "joined: plays from the next deal", "Gil folded: {} folded {}", r.best, r.folded);
        }
            let opps = win.get_tom_opps();
            assert!(opps.row_count() >= 1 && opps.iter().all(|o| o.cells.row_count() > 0), "street {board}: no ranges");
            assert_eq!(win.get_board_cards().iter().filter(|c| !c.back).count(), board, "street {board}: the Theory of Mind is not on this street");
            tom_boards.insert(board);
            {
                let gb = gus.borrow();
                let mirror = &gb.guest.as_ref().unwrap().mirror;
                for (k, p) in mirror.g.players.iter().enumerate().skip(1) {
                    let person = p.name == "Ann" || p.name == "Gil";
                    assert_eq!(p.style == "network_human", person, "{}: style {}", p.name, p.style);
                    assert!(k == 0 || p.hand.is_empty(), "the guest's Theory of Mind holds {}'s cards", p.name);
                }
            }
            eprintln!("street {board}: {bars} bars, {} ToM panes", opps.row_count());
            shot(&format!("h{hands}_gus_folded_tom_{board}.png"));
            gus.borrow_mut().guest_tom = false;
            poker_ui::sync(&win, &gus);
            shot(&format!("h{hands}_gus_folded_bars_{board}.png"));
            gus.borrow_mut().guest_tom = true;
            if board == 5 {
                places(&win, &host);
                shot(&format!("h{hands}_host_river.png"));
            }
            streets_seen.insert(board);
            seen_this_hand.insert(board);
            if bars > 0 {
                proven.insert(board);
            }
        }
        if !folded {
            eprintln!("hand {hands}: Gus never owed chips");
        }
    }
    eprintln!("hands played: {hands}; streets checked after the fold: {streets_seen:?}; ToM boards {tom_boards:?}; streets with bars {proven:?}");
    for a in [&host, &gus, &gil] {
        a.borrow_mut().leave_network();
    }
}
