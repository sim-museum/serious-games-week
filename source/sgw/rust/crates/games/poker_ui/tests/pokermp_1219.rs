// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use serde_json::Value;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_pokermp_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKER_NO_OPEN", "1");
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

type Apps = [(&'static str, Rc<RefCell<App>>); 4];

fn pump(apps: &Apps, n: usize) {
    for _ in 0..n {
        for (_, a) in apps {
            a.borrow_mut().pump_net();
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn deal(apps: &Apps) {
    let t = Instant::now();
    loop {
        pump(apps, 1);
        for (_, a) in apps {
            if a.borrow().new_hand_enabled() {
                a.borrow_mut().new_hand();
            }
        }
        if apps.iter().all(|(_, a)| a.borrow().in_hand) {
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(30), "no hand dealt: {}", apps[0].1.borrow().message);
    }
    pump(apps, 20);
}

fn play(apps: &Apps, folds: &[(&str, usize)], bets: &[(&str, usize)], between: &mut dyn FnMut()) {
    let mut bet: Vec<(String, usize)> = vec![];
    let t = Instant::now();
    while apps[0].1.borrow().in_hand {
        assert!(t.elapsed() < Duration::from_secs(120), "the hand never ended: {}", apps[0].1.borrow().message);
        pump(apps, 1);
        between();
        for (name, a) in apps {
            let mut x = a.borrow_mut();
            if !x.hero_turn() {
                continue;
            }
            let street = match x.snap.board.len() {
                0 => 0,
                3 => 1,
                4 => 2,
                _ => 3,
            };
            let owes = x.snap.to_call(poker_ui::session::HERO) > 0;
            let key = (name.to_string(), street);
            if bets.contains(&(*name, street)) && !bet.contains(&key) {
                bet.push(key);
                x.raise_open();
                x.raise_ok();
            } else if owes && (folds.contains(&(*name, street)) || folds.iter().any(|(n, s)| n == name && *s >= 10 && street >= s - 10)) {
                x.fold();
            } else {
                x.primary();
            }
            x.confirm_ok();
        }
    }
    pump(apps, 80);
}

fn stats(win: &poker_ui::MainWindow, a: &Rc<RefCell<App>>) -> (Vec<String>, Vec<(String, String, String, String)>) {
    a.borrow_mut().summary_open = true;
    win.set_summary_stats(true);
    poker_ui::sync(win, a);
    let mut same = vec![];
    let mut rows = vec![];
    for s in win.get_summary().iter() {
        let shown: Vec<String> = s.rows.iter().filter(|r| r.shown).map(|r| r.name.to_string()).collect();
        same.push(format!("{} | {} | {} | {} | rows {:?} | {}", s.title, s.board, s.pot, s.out, shown, s.actions.replace('\n', " / ")));
        for r in s.rows.iter().filter(|r| r.shown) {
            rows.push((s.title.to_string(), r.name.to_string(), r.hand.to_string(), r.lean_text.to_string()));
        }
    }
    a.borrow_mut().summary_open = false;
    (same, rows)
}

fn sent(host: &Rc<RefCell<App>>, wire: &[(String, String)], ty: &str) -> Vec<(usize, Option<usize>, Value)> {
    wire.iter()
        .enumerate()
        .filter_map(|(i, (id, line))| {
            let m: Value = serde_json::from_str(line).ok()?;
            (m["type"] == ty).then(|| (i, host.borrow().wire_seat(id), m["payload"].clone()))
        })
        .collect()
}

fn faces(a: &Rc<RefCell<App>>) -> Vec<String> {
    let x = a.borrow();
    (0..6).map(|i| x.seat_view(i)).filter(|s| s.visible && !s.c0.back && !s.c0.rank.is_empty()).map(|s| s.name.to_string()).collect()
}

fn folded(a: &Rc<RefCell<App>>) -> bool {
    let x = a.borrow();
    x.in_hand && !x.snap.players[x.me()].active
}

fn seats_of(p: &Value) -> Vec<usize> {
    let mut v: Vec<usize> = p["cards_by_seat"].as_object().map(|o| o.keys().filter_map(|k| k.parse().ok()).collect()).unwrap_or_default();
    v.sort();
    v
}

fn fold_at(host: &Rc<RefCell<App>>, wire: &[(String, String)], seat: usize, from: usize) -> usize {
    sent(host, wire, "ACTION_BROADCAST").into_iter().find(|(i, _, p)| *i >= from && p["seat_index"] == seat && p["action"] == "fold").map(|(i, _, _)| i).expect("the fold went out")
}

#[test]
fn four_people_fold_view_god_mode_and_one_record() {
    let dir = home();
    let out = std::env::var_os("POKERMP_SHOTS").map(PathBuf::from).unwrap_or_else(|| dir.join("shots"));
    std::fs::create_dir_all(&out).unwrap();
    let (w, h) = (1920u32, 1080u32);
    let sw = poker_ui::shot::install(w, h);

    {
        use iq_sgwplay::lobby::LobbyModel;
        let mut joiner = LobbyModel::new(poker_ui::hubapp::rules(), None, "", vec![], 1).with_setup();
        assert!(joiner.choosing() && joiner.table_text().is_empty());
        joiner.choose("join");
        assert!(joiner.in_setup());
        assert_eq!(joiner.table_text(), "", "a joiner's setup asks no table size");
        let mut host = LobbyModel::new(poker_ui::hubapp::rules(), None, "", vec![], 1).with_setup();
        host.choose("host");
        host.add_net();
        assert!(host.table_text().starts_with("At the table: "), "the host's setup asks it: {}", host.table_text());
        let mut j = LobbyModel::new(poker_ui::hubapp::rules(), None, "", vec![], 1).with_setup();
        j.choose("join");
        j.set_row_name(0, "guest2");
        assert!(j.next(), "{:?}", j.view().trouble);
        assert_eq!(j.mode_key(), "join");
        assert_eq!(j.table_text(), "", "joining: no table size on the network step");
        let mut hn = LobbyModel::new(poker_ui::hubapp::rules(), None, "", vec![], 1).with_setup();
        hn.choose("host");
        hn.add_net();
        hn.set_row_name(0, "host");
        assert!(hn.next(), "{:?}", hn.view().trouble);
        assert_eq!(hn.mode_key(), "host");
        assert!(!hn.table_text().is_empty(), "hosting: the table size on the network step too");
    }

    let host = Rc::new(RefCell::new(App::new(41)));
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    {
        let mut a = host.borrow_mut();
        a.think_ms = 0;
        a.lan_beacon = false;
        a.open_lobby(Some("host"));
        a.lobby.as_mut().unwrap().without_setup();
        let l = a.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "host");
        l.set_colour(0, 0);
        l.set_others(3);
        l.set_computers(0);
        a.lobby_finish();
        assert!(a.sess_server_running(), "{}", a.message);
    }
    let port = host.borrow().sess_server_port();
    let (win, g2) = poker_ui::build_seeded(42);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    let g3 = Rc::new(RefCell::new(App::new(43)));
    let g4 = Rc::new(RefCell::new(App::new(44)));
    let apps: Apps = [("host", host.clone()), ("guest2", g2.clone()), ("guest3", g3.clone()), ("guest4", g4.clone())];
    let t0 = Instant::now();
    for (k, (name, a)) in apps.iter().enumerate().skip(1) {
        join(&mut a.borrow_mut(), port, name, k);
        while !a.borrow().is_guest() {
            pump(&apps, 1);
            assert!(t0.elapsed() < Duration::from_secs(40), "{name} never seated: {}", a.borrow().message);
        }
        pump(&apps, 10);
    }
    pump(&apps, 30);
    for (name, a) in apps.iter().skip(1) {
        assert_eq!(a.borrow().table_n(), 4, "{name} learnt the table's size from the host");
    }
    let seat = |n: &str| (0..4).find(|&s| host.borrow().sess_name(s) == n).unwrap_or_else(|| panic!("no seat for {n}"));
    let (s2, s3, s4) = (seat("guest2"), seat("guest3"), seat("guest4"));
    host.borrow_mut().wire_log(true);

    deal(&apps);
    let start1 = host.borrow_mut().wire_log(true).len();
    let mut g2_saw = false;
    let mut g3_hidden_before = true;
    for (name, a) in &apps {
        poker_ui::sync(&win, a);
        assert_eq!(win.get_aid_rows().row_count(), 0, "{name}: an aids line on the table");
        assert_eq!(win.get_aid_badges().row_count(), 0, "{name}: an aid badge");
    }
    play(&apps, &[("guest2", 0), ("guest3", 1)], &[("host", 0), ("host", 1)], &mut || {
        let g = g2.borrow();
        let v = &g.guest.as_ref().unwrap().t.view;
        if !v.seats[s2].active && v.in_hand && v.seats[s3].hand.len() == 2 && v.seats[s4].hand.len() == 2 {
            g2_saw = true;
        }
        let g = g3.borrow();
        let v = &g.guest.as_ref().unwrap().t.view;
        if v.in_hand && v.seats[s3].active && (v.seats[s4].hand.len() == 2 || v.seats[s2].hand.len() == 2) {
            g3_hidden_before = false;
        }
    });
    assert!(g2_saw, "guest2 watched the rest of the hand with the cards of the players still in");
    assert!(g3_hidden_before, "a player still in never has another's cards");
    let wire = host.borrow_mut().wire_log(true);
    let f2 = fold_at(&host, &wire, s2, start1);
    let f3 = fold_at(&host, &wire, s3, start1);
    let cards: Vec<_> = sent(&host, &wire, "ALL_HOLE_CARDS").into_iter().filter(|(i, _, _)| *i >= start1).collect();
    eprintln!("hand 1 ALL_HOLE_CARDS: {:?}", cards.iter().map(|(i, s, p)| (i, s, seats_of(p))).collect::<Vec<_>>());
    for (i, to, p) in &cards {
        match *to {
            Some(s) if s == s2 => {
                assert!(*i < f2 + 3, "guest2 is sent the cards as it folds");
                assert!(*i > f2.saturating_sub(3), "never before its fold");
                assert_eq!(seats_of(p), { let mut v = vec![0, s2, s3, s4]; v.sort(); v }, "guest2: its own and the players still in");
            }
            Some(s) if s == s3 => {
                assert!(*i > f3.saturating_sub(3), "guest3 is sent cards only from its fold");
                let mut want = vec![0, s3, s4];
                want.sort();
                assert_eq!(seats_of(p), want, "guest3: the players still in (not guest2's folded hand)");
            }
            other => panic!("cards to a seat that did not fold: {other:?} {p}"),
        }
    }
    assert_eq!(cards.len(), 2, "one message to each folded guest");
    let mut texts = vec![];
    for (name, a) in &apps {
        let (same, rows) = stats(&win, a);
        poker_ui::shot::render_png(&sw, w, h, out.join(format!("after_{name}_stats.png")).to_str().unwrap()).unwrap();
        std::fs::write(out.join(format!("after_{name}_stats.txt")), format!("{}\n{rows:#?}\n", same.join("\n"))).unwrap();
        eprintln!("---- {name}\n{}\n{rows:?}", same.join("\n"));
        for (st, n, hand, lean) in &rows {
            assert!(!hand.is_empty() || lean == "still in: cards not shown", "{name}: {st} {n} is neither shown nor said hidden");
        }
        texts.push((name, same, rows));
    }
    for (name, same, _) in &texts[1..] {
        assert_eq!(same, &texts[0].1, "{name}'s Stats record differs from the host's");
    }
    let all = texts[0].1.join("\n");
    for want in ["guest2: Folds", "guest3: Folds", "In the hand: ", "Out of the hand: guest2 (folded on the Preflop)", "guest3 (folded on the Flop)"] {
        assert!(all.contains(want), "the record names {want:?}: {all}");
    }
    for p in ["host", "guest3", "guest4"] {
        assert!(texts[0].1[0].contains(&format!("{p}: ")), "the preflop actions list {p}: {}", texts[0].1[0]);
    }
    let hand_of = |k: usize, st: &str, n: &str| texts[k].2.iter().find(|(s, x, _, _)| s == st && x == n).map(|(_, _, h, _)| h.clone());
    assert!(hand_of(1, "Preflop", "guest3").is_some_and(|h| !h.is_empty()), "guest2 watched guest3's cards");
    assert_eq!(hand_of(0, "Preflop", "guest3").as_deref(), Some(""), "the host was never shown guest3's cards");
    assert_eq!(hand_of(3, "Preflop", "guest3").as_deref(), Some(""), "guest4 was never shown guest3's cards");
    let aids: Vec<_> = apps.iter().map(|(_, a)| a.borrow().assists_rows()).collect();
    eprintln!("aids after hand 1: {:?}", aids[0]);
    assert!(aids.iter().all(|r| *r == aids[0]), "{aids:?}");
    assert!(aids[0].is_empty(), "no aid in hand 1: {aids:?}");
    for (n, a) in &apps {
        assert_eq!(a.borrow().assists_banner(), "", "{n}: no banner without God Mode or Show Tells");
    }

    deal(&apps);
    let before = host.borrow_mut().wire_log(true).len();
    g4.borrow_mut().toggle_god();
    pump(&apps, 40);
    assert!(g4.borrow().god_on());
    let wire = host.borrow_mut().wire_log(true);
    let to4: Vec<_> = sent(&host, &wire, "ALL_HOLE_CARDS").into_iter().filter(|(i, s, _)| *i >= before && *s == Some(s4)).collect();
    assert_eq!(to4.len(), 1, "God Mode's cards go to guest4 once: {to4:?}");
    assert_eq!(seats_of(&to4[0].2), vec![0, 1, 2, 3], "every player still in");
    {
        let a = g4.borrow();
        let rows = a.panel_rows().expect("God Mode's bars");
        assert!(rows.iter().filter(|r| r.active && r.true_eq.is_some()).count() >= 3, "the true equities of the players still in: {rows:?}");
        let v = &a.guest.as_ref().unwrap().t.view;
        assert!(v.seats[s2].hand.len() == 2 && v.seats[0].hand.len() == 2, "the others' cards on guest4's table");
    }
    poker_ui::sync(&win, &g4);
    poker_ui::shot::render_png(&sw, w, h, out.join("after_guest4_god_mode.png").to_str().unwrap()).unwrap();
    g4.borrow_mut().toggle_god();
    pump(&apps, 20);
    {
        let a = g4.borrow();
        let v = &a.guest.as_ref().unwrap().t.view;
        assert!(v.seats[s2].hand.is_empty() && v.seats[0].hand.is_empty(), "God Mode off: no other cards left on guest4's side");
    }
    g4.borrow_mut().toggle_god();
    pump(&apps, 20);
    let wire = host.borrow_mut().wire_log(true);
    assert_eq!(sent(&host, &wire, "ALL_HOLE_CARDS").into_iter().filter(|(i, s, _)| *i >= before && *s == Some(s4)).count(), 2, "on again: sent again");
    let mut host_saw = false;
    let mut host_peeked_early = false;
    play(&apps, &[("host", 10)], &[("guest4", 0), ("guest4", 1), ("guest4", 2)], &mut || {
        let f = faces(&host);
        if folded(&host) {
            if f.iter().any(|n| n != "host") {
                host_saw = true;
            }
        } else if host.borrow().in_hand && !host.borrow().at_showdown && f.iter().any(|n| n != "host") {
            host_peeked_early = true;
        }
    });
    assert!(!host_peeked_early, "the host saw another player's cards before folding");
    let aids: Vec<_> = apps.iter().map(|(_, a)| a.borrow().assists_rows()).collect();
    assert!(aids.iter().all(|r| *r == aids[0]), "{aids:?}");
    assert!(aids[0].iter().any(|(x, v)| x == "guest4" && v.iter().any(|a| a.starts_with("God Mode"))), "{aids:?}");
    assert!(!aids.iter().flatten().any(|(_, v)| v.iter().any(|a| a.starts_with(poker::aids::FOLD_PEEK))), "{aids:?}");
    assert!(!aids[0].iter().any(|(x, _)| x == "host"), "the host used no aid: {aids:?}");
    eprintln!("the host watched after folding: {host_saw}");

    deal(&apps);
    let before = host.borrow_mut().wire_log(true).len();
    pump(&apps, 30);
    assert!(!g4.borrow().god_on(), "guest4's God Mode is off at the new deal");
    assert!(host.borrow().window().god_seats.is_empty(), "the host makes no God Mode for anybody");
    let wire = host.borrow_mut().wire_log(true);
    assert_eq!(sent(&host, &wire, "ALL_HOLE_CARDS").into_iter().filter(|(i, _, _)| *i >= before).count(), 0, "no cards at a deal");
    g3.borrow_mut().toggle_tells();
    pump(&apps, 10);
    assert!(g3.borrow().tells_on());
    play(&apps, &[], &[], &mut || {});
    deal(&apps);
    pump(&apps, 20);
    assert!(!g3.borrow().tells_on(), "guest3's Show Tells is off at the next deal");
    play(&apps, &[], &[], &mut || {});

    host.borrow_mut().set_aids_off(true);
    pump(&apps, 40);
    deal(&apps);
    let before = host.borrow_mut().wire_log(true).len();
    g4.borrow_mut().toggle_god();
    pump(&apps, 20);
    assert!(!g4.borrow().god_on(), "no God Mode under the host's rule");
    for (name, a) in &apps {
        poker_ui::sync(&win, a);
        let rows = win.get_aid_rows();
        let text: Vec<String> = rows.iter().map(|r| format!("{}: {}", r.name, r.text)).collect();
        assert_eq!(text, ["Host: aids off for everyone"], "{name}: only the host's rule, never who uses what");
    }
    let mut anyone_saw = vec![];
    play(&apps, &[("guest2", 10), ("host", 10)], &[("guest4", 0), ("guest4", 1)], &mut || {
        for (name, a) in &apps {
            if folded(a) && !a.borrow().at_showdown && faces(a).iter().any(|n| n != name) {
                anyone_saw.push(name.to_string());
            }
        }
    });
    anyone_saw.dedup();
    assert!(anyone_saw.is_empty(), "aids off: folded players saw cards: {anyone_saw:?}");
    let wire = host.borrow_mut().wire_log(true);
    let any: Vec<_> = sent(&host, &wire, "ALL_HOLE_CARDS").into_iter().filter(|(i, _, _)| *i >= before).collect();
    assert!(any.is_empty(), "aids off: no cards to anyone: {any:?}");
    let aids: Vec<_> = apps.iter().map(|(_, a)| a.borrow().assists_rows()).collect();
    assert!(aids[0].is_empty(), "no aids used under the host's rule: {aids:?}");
    for (_, a) in &apps {
        a.borrow_mut().leave_network();
    }
}
