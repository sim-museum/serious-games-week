// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_pokermp_net_{}", std::process::id()));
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
        let h = &apps[0].1;
        if h.borrow().bot_turn() {
            h.borrow_mut().bot_go();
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
        if apps[0].1.borrow().in_hand {
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(30), "no hand dealt: {}", apps[0].1.borrow().message);
    }
    pump(apps, 20);
}

fn play_out(apps: &Apps) {
    let t = Instant::now();
    while apps[0].1.borrow().in_hand {
        assert!(t.elapsed() < Duration::from_secs(120), "the hand never ended: {}", apps[0].1.borrow().message);
        pump(apps, 1);
        for (_, a) in apps {
            let mut x = a.borrow_mut();
            if x.hero_turn() {
                x.primary();
                x.confirm_ok();
            }
        }
    }
    pump(apps, 60);
}

fn chats(a: &Rc<RefCell<App>>) -> String {
    a.borrow().chat.join("\n")
}

#[test]
fn dropped_player_keeps_the_seat_rebuys_and_the_host_leaving() {
    let _dir = home();
    let (w, h) = (1920u32, 1080u32);
    let _sw = poker_ui::shot::install(w, h);
    let host = Rc::new(RefCell::new(App::new(51)));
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
    let (win, g2) = poker_ui::build_seeded(52);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    let g3 = Rc::new(RefCell::new(App::new(53)));
    let g4 = Rc::new(RefCell::new(App::new(54)));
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
    let seat = |n: &str| (0..4).find(|&s| host.borrow().sess_name(s) == n).unwrap_or_else(|| panic!("no seat for {n}"));
    let s3 = seat("guest3");
    deal(&apps);
    play_out(&apps);

    let stack3 = host.borrow().net_host().w.g.players[s3].stack;
    g3.borrow_mut().drop_host_connection();
    pump(&apps, 40);
    {
        let a = g3.borrow();
        assert!(a.is_guest(), "guest3's window still shows the table it was at");
        assert!(a.net_lost_text().contains("trying to reconnect"), "{}", a.net_lost_text());
        assert_eq!(a.table_n(), 4, "four seats, never a default table of six");
        let names: Vec<String> = a.snap.players.iter().map(|p| p.name.clone()).collect();
        for n in ["host", "guest2", "guest3", "guest4"] {
            assert!(names.contains(&n.to_string()), "{n} still on guest3's frozen table: {names:?}");
        }
    }
    poker_ui::sync(&win, &g3);
    assert!(win.get_net_lost().contains("trying to reconnect"));
    let out = std::env::var_os("POKERMP_SHOTS").map(PathBuf::from);
    if let Some(o) = &out {
        poker_ui::shot::render_png(&_sw, w, h, o.join("after_guest3_lost_connection.png").to_str().unwrap()).unwrap();
    }
    if let Some(g) = g3.borrow_mut().guest.as_mut() {
        if let Some(l) = g.lost.as_mut() {
            l.next_try = Instant::now() + Duration::from_secs(3600);
        }
    }
    pump(&apps, 30);
    assert!(host.borrow().net_host().away.contains_key(&s3), "the host holds guest3's seat");
    assert!(chats(&host).contains("guest3 lost the connection (their seat is held)."), "{}", chats(&host));
    assert!(chats(&g2).contains("guest3 lost the connection (their seat is held)."), "{}", chats(&g2));
    {
        use poker::net::client::{Client, ClientEvent};
        let mut c = Client::new("guest3", &host.borrow().net_host().server.app_version.clone(), "");
        c.token = "someone-else:guest3".into();
        c.connect("127.0.0.1", port, 2000).unwrap();
        let mut why = String::new();
        let t = Instant::now();
        while why.is_empty() && t.elapsed() < Duration::from_secs(10) {
            pump(&apps, 1);
            for e in c.poll() {
                if let ClientEvent::Failed(w, code) = e {
                    why = format!("{code}: {w}");
                }
            }
        }
        assert!(why.starts_with("seat_held"), "{why}");
        let mut c = Client::new("Mallory", &host.borrow().net_host().server.app_version.clone(), "");
        c.connect("127.0.0.1", port, 2000).unwrap();
        let mut why = String::new();
        let t = Instant::now();
        while why.is_empty() && t.elapsed() < Duration::from_secs(10) {
            pump(&apps, 1);
            for e in c.poll() {
                if let ClientEvent::Failed(w, code) = e {
                    why = format!("{code}: {w}");
                }
            }
        }
        assert!(why.starts_with("full"), "the held seat is not free: {why}");
    }
    deal(&apps);
    assert!(host.borrow().net_host().w.g.players[s3].hand.is_empty(), "an away player is not dealt in");
    assert_eq!(host.borrow().net_host().w.g.players[s3].stack, stack3, "nor pays blinds");
    if let Some(g) = g3.borrow_mut().guest.as_mut() {
        if let Some(l) = g.lost.as_mut() {
            l.next_try = Instant::now();
        }
    }
    let t = Instant::now();
    while g3.borrow().guest.as_ref().is_some_and(|g| g.lost.is_some()) {
        pump(&apps, 1);
        assert!(t.elapsed() < Duration::from_secs(20), "guest3 never got back: {}", g3.borrow().message);
    }
    pump(&apps, 30);
    assert_eq!(g3.borrow().guest.as_ref().unwrap().my_seat(), Some(s3), "the same seat");
    assert!(!host.borrow().net_host().away.contains_key(&s3));
    assert!(chats(&host).contains("guest3 is back at the table."), "{}", chats(&host));
    assert_eq!(g3.borrow().guest.as_ref().unwrap().t.view.seats[s3].stack, stack3, "the same stack on guest3's screen");
    assert_eq!(g3.borrow().net_lost_text(), "");
    play_out(&apps);
    deal(&apps);
    assert_eq!(host.borrow().net_host().w.g.players[s3].hand.len(), 2, "dealt in again");
    g3.borrow_mut().drop_host_connection();
    pump(&apps, 40);
    let t = Instant::now();
    while g3.borrow().guest.as_ref().is_some_and(|g| g.lost.is_some()) {
        pump(&apps, 1);
        assert!(t.elapsed() < Duration::from_secs(20), "guest3 never got back");
    }
    pump(&apps, 30);
    if host.borrow().in_hand {
        let hand = host.borrow().net_host().w.g.players[s3].hand.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let v = g3.borrow().guest.as_ref().unwrap().t.view.clone();
        assert_eq!(v.seats[s3].hand, hand, "guest3 has its cards again");
        assert!(v.in_hand);
    }
    play_out(&apps);

    let s2 = seat("guest2");
    let s4 = seat("guest4");
    {
        let mut a = host.borrow_mut();
        let hst = a.net_host_mut();
        hst.rebuy_secs = 2;
        for s in [s2, s3, s4] {
            hst.w.g.players[s].stack = 0;
        }
        hst.offer_rebuys();
    }
    pump(&apps, 40);
    for (name, a) in [("guest2", &g2), ("guest3", &g3), ("guest4", &g4)] {
        assert!(a.borrow().hub.as_ref().is_some_and(|h| h.is_rebuy()), "{name} is asked: out of chips");
    }
    poker_ui::sync(&win, &g2);
    if let Some(o) = &out {
        poker_ui::shot::render_png(&_sw, w, h, o.join("after_guest2_out_of_chips.png").to_str().unwrap()).unwrap();
    }
    g2.borrow_mut().answer_rebuy(200);
    g3.borrow_mut().hub_close();
    pump(&apps, 40);
    assert_eq!(host.borrow().net_host().w.g.players[s2].stack, 200, "guest2 bought $200");
    assert!(chats(&g4).contains("guest2 bought $200 more chips."), "{}", chats(&g4));
    assert!(chats(&host).contains("guest3 sits out (out of chips)."), "{}", chats(&host));
    for (_, a) in &apps {
        if a.borrow().new_hand_enabled() {
            a.borrow_mut().new_hand();
        }
    }
    pump(&apps, 20);
    assert!(!host.borrow().in_hand, "the deal waits for guest4's answer");
    std::thread::sleep(Duration::from_millis(2100));
    deal(&apps);
    assert!(chats(&host).contains("guest4 sits out (out of chips)."), "{}", chats(&host));
    {
        let a = host.borrow();
        let g = &a.net_host().w.g;
        assert_eq!(g.players[s2].hand.len(), 2, "guest2 plays with the chips it bought");
        assert!(g.players[s3].hand.is_empty() && g.players[s4].hand.is_empty(), "guest3 and guest4 sit out");
    }
    assert!(host.borrow_mut().net_host_mut().rebuy(s3, 200).is_none(), "no rebuy during a hand");
    play_out(&apps);
    {
        let mut a = host.borrow_mut();
        let hst = a.net_host_mut();
        hst.set_rebuys_allowed(false);
        hst.offer_rebuys();
        assert!(hst.rebuy_wait.is_empty(), "no rebuys: nobody is asked");
    }
    pump(&apps, 20);
    assert!(chats(&g3).contains("is out of chips and sits out (no rebuys at this table)."), "{}", chats(&g3));

    host.borrow_mut().leave_network();
    let t = Instant::now();
    while !g2.borrow().net_lost_text().contains("The host left") {
        for (_, a) in apps.iter().skip(1) {
            a.borrow_mut().pump_net();
        }
        std::thread::sleep(Duration::from_millis(2));
        assert!(t.elapsed() < Duration::from_secs(10), "guest2 was not told: {}", g2.borrow().net_lost_text());
    }
    let a = g2.borrow();
    assert_eq!(a.net_lost_text(), "The host left; the game ended.");
    assert!(a.is_guest() && a.table_n() == 4, "the last table stays");
    assert!(a.snap.players.iter().any(|p| p.name == "guest4"), "not a table of computer players");
}
