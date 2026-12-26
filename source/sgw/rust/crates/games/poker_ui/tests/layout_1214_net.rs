// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_layout1214n_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKERIQ_SEED", "13");
    }
    dir
}

#[test]
fn host_and_guest_new_hand_lower_left_no_network_button_name_tag_and_a_plain_watching_screen() {
    let dir = home();
    let out = std::env::var("POKER_LAYOUT_OUT").map(std::path::PathBuf::from).unwrap_or_else(|_| dir.clone());
    let _ = std::fs::create_dir_all(&out);
    let (w, h) = (1920u32, 1080u32);
    let sw = poker_ui::shot::install(w, h);
    let (win, gus) = poker_ui::build_seeded(32);
    let size = |pw: u32, ph: u32| {
        win.window().set_size(slint::PhysicalSize::new(pw, ph));
        sw.set_size(slint::PhysicalSize::new(pw, ph));
    };
    let shot = |name: &str, pw: u32, ph: u32| {
        let p = out.join(name);
        poker_ui::shot::render_png(&sw, pw, ph, p.to_str().unwrap()).unwrap();
        eprintln!("picture: {}", p.display());
    };
    size(w, h);
    win.show().unwrap();
    let t0 = Instant::now();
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
        a.lobby_finish();
    }
    let port = host.borrow().sess_server_port();
    {
        let mut a = gus.borrow_mut();
        a.think_ms = 0;
        a.lan_beacon = false;
        a.open_lobby(Some("join"));
        a.lobby.as_mut().unwrap().without_setup();
        let l = a.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
        a.lobby_finish();
    }
    let pump = |n: usize| {
        for _ in 0..n {
            host.borrow_mut().pump_net();
            gus.borrow_mut().pump_net();
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    while !gus.borrow().is_guest() {
        pump(1);
        assert!(t0.elapsed() < Duration::from_secs(90), "Gus never seated");
    }
    pump(20);
    assert_eq!(gus.borrow().window_title(), "Poker - Gus");
    assert_eq!(host.borrow().window_title(), "Poker - Ann");
    let mut started = false;
    let mut gus_watched = false;
    loop {
        assert!(t0.elapsed() < Duration::from_secs(200), "stuck: {}", host.borrow().message);
        pump(1);
        if !started {
            for a in [&host, &gus] {
                if a.borrow().new_hand_enabled() {
                    a.borrow_mut().new_hand();
                }
            }
            started = host.borrow().in_hand && gus.borrow().in_hand;
            continue;
        }
        {
            let mut x = gus.borrow_mut();
            if x.hero_turn() {
                if x.snap.to_call(poker_ui::session::HERO) > 0 {
                    x.fold();
                } else {
                    x.primary();
                }
            }
        }
        if !gus_watched && gus.borrow().spectating() && gus.borrow().in_hand {
            pump(5);
            poker_ui::sync(&win, &gus);
            assert!(win.get_spec_nav(), "the folded guest has no Previous / Next Street");
            shot("guest_watching_1920.png", w, h);
            gus_watched = true;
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
        if !host.borrow().in_hand && !gus.borrow().in_hand {
            break;
        }
    }
    pump(30);
    poker_ui::sync(&win, &host);
    assert_eq!(win.get_window_title().as_str(), "Poker - Ann");
    shot("host_between_hands_1920.png", w, h);
    poker_ui::sync(&win, &gus);
    shot("guest_between_hands_1920.png", w, h);
    gus.borrow_mut().toggle_tom();
    poker_ui::sync(&win, &gus);
    shot("guest_tom_between_hands_1920.png", w, h);
    gus.borrow_mut().toggle_tom();
    size(1200, 800);
    poker_ui::sync(&win, &gus);
    shot("guest_between_hands_1200.png", 1200, 800);
    gus.borrow_mut().summary_open = true;
    win.set_summary_stats(false);
    poker_ui::sync(&win, &gus);
    shot("guest_summary_1200.png", 1200, 800);
    gus.borrow_mut().summary_open = false;
    gus.borrow_mut().new_hand();
    pump(20);
    assert!(gus.borrow().guest.as_ref().unwrap().voted, "the summary's New Hand did not vote");
    for a in [&host, &gus] {
        a.borrow_mut().leave_network();
    }
}
