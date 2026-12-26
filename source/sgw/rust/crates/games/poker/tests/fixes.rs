// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::{Fixes, Window};

fn table(fixes: Fixes) -> Window {
    let mut w = Window::new(vec![
        Player::new("Hero (You)", "human"),
        Player::new("A", "tight"),
        Player::new("B", "loose"),
    ]);
    w.fixes = fixes;
    w
}

#[test]
fn pool_keeps_guests_old_and_new() {
    for (fixes, kept) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut w = table(fixes);
        w.engine_bots = false;
        w.beat_defaults_unlocked = true;
        w.network_seats = vec![2];
        w.g.players[2].style = "network_human".into();
        w.g.players[2].name = "Gus".into();
        let mut rng = PyRandom::new(5);
        w.maybe_randomize_bots(&mut rng);
        assert_eq!(w.g.players[2].name == "Gus", kept, "fixes {fixes:?}");
        assert_eq!(w.g.players[2].style == "network_human", kept);
    }
}

#[test]
fn livelock_switch() {
    assert!(Fixes::default().livelock_cap && !Fixes::python().livelock_cap);
    assert!(poker::window::LIVELOCK_ACTIONS >= 100);
}

#[test]
fn guest_check_old_and_new() {
    use poker::net::guest::wire_action;
    assert_eq!(wire_action('c', 2, 0, &Fixes::python()), "call");
    assert_eq!(wire_action('c', 2, 0, &Fixes::default()), "check");
    assert_eq!(wire_action('c', 0, 0, &Fixes::python()), "check");
    assert_eq!(wire_action('c', 0, 0, &Fixes::default()), "check");
    assert_eq!(wire_action('c', 6, 4, &Fixes::python()), "call");
    assert_eq!(wire_action('c', 6, 4, &Fixes::default()), "call");
    assert_eq!(wire_action('f', 6, 4, &Fixes::default()), "fold");
    assert_eq!(wire_action('r', 6, 4, &Fixes::default()), "raise");
}

#[test]
fn guest_names_old_and_new() {
    use poker::net::guest::{Table, View};
    use poker::net::protocol::make_action_broadcast;
    use serde_json::json;
    for adopt in [false, true] {
        let mut t = Table::default();
        t.view = View::with_names(&["Me".into(), "Local Persona".into()]);
        t.view.adopt_names = adopt;
        t.apply(&make_action_broadcast(1, "Host Bot", "call", json!(2), json!(6)));
        assert_eq!(t.view.seats[1].name == "Host Bot", adopt);
    }
}

#[test]
fn guest_buyin_old_and_new() {
    use poker::net::client::Client;
    use poker::net::host::Host;
    use poker::net::server::Server;
    use std::time::{Duration, Instant};
    for (fixes, mirrored) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut rng = PyRandom::new(3);
        let mut w = table(fixes);
        w.randomize_bots_enabled = false;
        let mut srv = Server::new("Table", 6, 0, "Host", "", "");
        srv.set_heartbeat_ms(3_600_000);
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        srv.start(port, Some("127.0.0.1")).expect("listen");
        let mut host = Host::new(w, PyRandom::new(3), srv);
        let _ = &mut rng;
        let mut c = Client::new("Gus", "", "");
        c.connect("127.0.0.1", port, 2000).unwrap();
        let t0 = Instant::now();
        let mut asked = false;
        while !host.w.network_seats.contains(&2) {
            host.pump();
            for e in c.poll() {
                if let poker::net::client::ClientEvent::Connected(_) = e {
                    if !asked {
                        c.request_seat(2);
                        asked = true;
                    }
                }
            }
            assert!(t0.elapsed() < Duration::from_secs(10), "never seated");
            std::thread::sleep(Duration::from_millis(2));
        }
        let before = host.w.g.players[2].stack;
        c.send_chat("[buy-in] Gus bought $50 more \u{2014} please mirror on the host side.");
        for _ in 0..60 {
            host.pump();
            c.poll();
            std::thread::sleep(Duration::from_millis(3));
        }
        let after = host.w.g.players[2].stack;
        assert_eq!(after, before + if mirrored { 50 } else { 0 }, "fixes {fixes:?}");
        host.server.stop();
    }
}

#[test]
fn piq_hand_flags_old_and_new() {
    use poker::piq_bots::{Kind, PiqBot};
    for (fixes, reset) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut w = table(fixes);
        w.randomize_bots_enabled = false;
        w.piq = vec![None, Some(PiqBot::new(Kind::Improved, 1, 1)), None, None, None, None];
        w.piq[1].as_mut().unwrap().was_preflop_raiser = true;
        w.piq[1].as_mut().unwrap().last_aggressor = true;
        let mut rng = PyRandom::new(9);
        let r = w.start_hand(&mut rng);
        assert_eq!(r, poker::window::Start::Dealt);
        let b = w.piq[1].as_ref().unwrap();
        assert_eq!((b.was_preflop_raiser, b.last_aggressor) == (false, false), reset, "fixes {fixes:?}");
    }
}

#[test]
fn unique_bot_names_old_and_new() {
    for (fixes, numbered) in [(Fixes::python(), true), (Fixes::default(), false)] {
        let mut w = Window::new(vec![
            Player::new("Hero (You)", "human"),
            Player::new("Aggro Angela", "aggressive"),
            Player::new("Tight Tim", "tight"),
            Player::new("Loose Bruce", "loose"),
        ]);
        w.fixes = fixes;
        w.engine_bots = false;
        w.bot_preferences = vec!["default".into(), "default".into(), "aggressive".into(), "aggressive".into()];
        w.apply_bot_preferences();
        let names: Vec<String> = w.g.players.iter().map(|p| p.name.clone()).collect();
        assert_eq!(names[1], "Aggro Angela");
        assert_eq!(names.iter().any(|n| n.contains("(#")), numbered, "{names:?}");
        let mut u = names.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), names.len(), "{names:?}");
        if !numbered {
            assert_eq!(names[2], "Aggro Andrew");
            assert_eq!(names[3], "Aggro Anna");
        }
    }
}

#[test]
fn god_all_window_old_and_new() {
    for (fixes, fixed) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut w = table(fixes);
        w.randomize_bots_enabled = false;
        w.network_seats = vec![2];
        w.g.players[2].style = "network_human".into();
        w.g.players[2].name = "Gus".into();
        w.enable_log();
        let _ = w.take_log();
        w.set_seat_god(1, true);
        w.set_seat_god(2, true);
        assert!(!w.god_seats.contains(&1), "fixes {fixes:?}");
        assert_eq!(w.god_seats == [2], fixed, "fixes {fixes:?}");
        let mut rng = PyRandom::new(9);
        assert_eq!(w.start_hand(&mut rng), poker::window::Start::Dealt);
        let log = w.take_log();
        assert_eq!(log.contains("[GOD MODE] Gus turned God Mode on"), fixed, "{log}");
        assert_eq!(log.contains("[GOD MODE] on at this deal: Gus"), fixed, "{log}");
        let gus = w.assists_used.iter().find(|(n, _)| n == "Gus").map(|(_, v)| v.clone()).unwrap_or_default();
        assert_eq!(gus == ["God Mode"], fixed, "{:?}", w.assists_used);
        assert!(w.god_on_seats().iter().all(|&s| s != 1));
        if fixed {
            let (a, b) = (w.god_figures(2), w.god_figures(2));
            assert_eq!(a, b);
            let t = a.true_eq.expect("a true equity");
            assert!((0.0..=1.0).contains(&t));
            w.set_seat_god(2, false);
            assert!(w.take_log().contains("[GOD MODE] Gus turned God Mode off"));
        }
    }
}

#[test]
fn god_all_wire_old_and_new() {
    use poker::net::client::{Client, ClientEvent};
    use poker::net::guest::Table;
    use poker::net::host::Host;
    use poker::net::protocol::Msg;
    use poker::net::server::Server;
    use std::time::{Duration, Instant};
    assert!(Msg::from_json(r#"{"type": "GOD_MODE_SEATS", "payload": {"seats": [2]}, "sequence": 0}"#).is_some());
    assert!(Msg::from_json(r#"{"type": "SOMETHING_NEWER", "payload": {}, "sequence": 0}"#).is_none());
    for (fixes, fixed) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut w = table(fixes);
        w.randomize_bots_enabled = false;
        let mut srv = Server::new("Table", 6, 0, "Host", "", "");
        srv.set_heartbeat_ms(3_600_000);
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        srv.start(port, Some("127.0.0.1")).expect("listen");
        let mut host = Host::new(w, PyRandom::new(3), srv);
        let mut c = Client::new("Gus", "", "");
        c.connect("127.0.0.1", port, 2000).unwrap();
        let mut t = Table::default();
        let mut got: Vec<Msg> = vec![];
        let t0 = Instant::now();
        let mut asked = false;
        let step = |host: &mut Host, c: &mut Client, t: &mut Table, got: &mut Vec<Msg>, asked: &mut bool| {
            host.pump();
            for e in c.poll() {
                match e {
                    ClientEvent::Connected(_) if !*asked => {
                        c.request_seat(2);
                        *asked = true;
                    }
                    ClientEvent::Message(m) => {
                        t.apply(&m);
                        got.push(m);
                    }
                    _ => {}
                }
            }
            std::thread::sleep(Duration::from_millis(2));
        };
        while !host.w.network_seats.contains(&2) {
            step(&mut host, &mut c, &mut t, &mut got, &mut asked);
            assert!(t0.elapsed() < Duration::from_secs(10), "never seated");
        }
        assert_eq!(host.deal(), poker::window::Start::Dealt);
        for _ in 0..30 {
            step(&mut host, &mut c, &mut t, &mut got, &mut asked);
        }
        got.clear();
        c.send_feature_toggle(serde_json::json!({"god_mode": true, "tells": false, "theory_of_mind": false}));
        for _ in 0..60 {
            step(&mut host, &mut c, &mut t, &mut got, &mut asked);
        }
        let types: Vec<&str> = got.iter().map(|m| m.ty.as_str()).collect();
        assert!(types.contains(&"ALL_HOLE_CARDS"), "fixes {fixes:?}: {types:?}");
        assert_eq!(types.contains(&"GOD_MODE_SEATS"), fixed, "{types:?}");
        assert_eq!(types.contains(&"GOD_FIGURES"), fixed, "{types:?}");
        if fixed {
            assert_eq!(t.view.god_seats, [2]);
            let mine = t.view.god_figs.clone().expect("the guest's own figures");
            assert_eq!(Some(&mine), host.god_figures_of(2));
            assert_eq!(mine.true_eq, host.w.god_figures(2).true_eq);
            let still_in: Vec<usize> = (0..host.w.g.players.len()).filter(|&i| host.w.g.players[i].active && !host.w.g.players[i].hand.is_empty()).collect();
            assert_eq!(t.all_hole.keys().copied().collect::<Vec<_>>(), still_in, "the cards of the players still in");
            got.clear();
            c.send_feature_toggle(serde_json::json!({"god_mode": false, "tells": false, "theory_of_mind": false}));
            for _ in 0..60 {
                step(&mut host, &mut c, &mut t, &mut got, &mut asked);
            }
            assert!(t.view.god_seats.is_empty() && t.view.god_figs.is_none());
            assert!(host.w.god_seats.is_empty());
        }
        host.server.stop();
    }
}
