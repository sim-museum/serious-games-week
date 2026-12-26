// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_guestev_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKERIQ_SEED", "9");
    }
    dir
}

fn ev_of(win: &poker_ui::MainWindow) -> ([String; 4], [String; 4]) {
    (
        [win.get_ev_fold(), win.get_ev_check(), win.get_ev_call(), win.get_ev_raise()].map(|s| s.to_string()),
        [win.get_ev_note_fold(), win.get_ev_note_check(), win.get_ev_note_call(), win.get_ev_note_raise()].map(|s| s.to_string()),
    )
}

fn tom_texts(win: &poker_ui::MainWindow) -> Vec<(&'static str, String)> {
    vec![
        ("hero made", win.get_hero_made().to_string()),
        ("outs", win.get_outs_label().to_string()),
        ("scare", win.get_scare_label().to_string()),
        ("pot", win.get_pot_label().to_string()),
        ("equity", win.get_equity_label().to_string()),
        ("pot odds", win.get_potodds_label().to_string()),
        ("implied", win.get_implied_label().to_string()),
        ("texture", win.get_texture_label().to_string()),
        ("advisor summary", win.get_advisor_summary().to_string()),
        ("advisor advice", win.get_advisor_advice().chars().take(120).collect()),
        ("hand actions", win.get_hand_actions().to_string()),
        ("commit", win.get_commit_text().to_string()),
        ("dashboard", format!("{} ({} rows)", win.get_dash_title(), win.get_metrics().row_count())),
        ("opponent panes", format!("{}", win.get_tom_opps().row_count())),
    ]
}

#[test]
fn a_guests_action_buttons_carry_ev_made_from_what_it_knows() {
    let dir = home();
    let out = std::env::var("POKER_GUEST_EV_OUT").map(std::path::PathBuf::from).unwrap_or_else(|_| dir.clone());
    let _ = std::fs::create_dir_all(&out);
    let (w, h) = (1920u32, 1080u32);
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
        a.lobby_finish();
        assert!(a.sess_server_running(), "{}", a.message);
    }
    let port = host.borrow().sess_server_port();
    let (win, gus) = poker_ui::build_seeded(32);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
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
    let t0 = Instant::now();
    while !gus.borrow().is_guest() {
        pump(1);
        assert!(t0.elapsed() < Duration::from_secs(20), "Gus never seated: {}", gus.borrow().message);
    }
    pump(20);
    gus.borrow_mut().toggle_tom();
    assert!(gus.borrow().tom_on());

    let mut guest_turns = 0;
    let mut host_turns = 0;
    let mut hands = 0;
    let mut pictures = 0;
    let mut host_tom_seen = [false, false];
    while guest_turns < 4 || host_turns < 2 {
        assert!(t0.elapsed() < Duration::from_secs(300), "stuck: {} turns, {}", guest_turns, host.borrow().message);
        pump(1);
        for a in [&host, &gus] {
            if a.borrow().new_hand_enabled() {
                if Rc::ptr_eq(a, &host) {
                    hands += 1;
                    assert!(hands <= 30, "30 hands and the guest had {guest_turns} turns");
                    let want = hands % 2 == 0;
                    if host.borrow().tom_on() != want {
                        host.borrow_mut().toggle_tom();
                    }
                }
                a.borrow_mut().new_hand();
            }
        }
        if gus.borrow().hero_turn() {
            pump(5);
            poker_ui::sync(&win, &gus);
            let (ev, notes) = ev_of(&win);
            let g = gus.borrow();
            let (fold, check, call, raise) = (g.can_fold(), g.can_check(), g.can_call(), g.can_raise());
            let host_tom = host.borrow().tom_on();
            eprintln!("guest turn {guest_turns} (host ToM {host_tom}): fold {fold} {:?} | check {check} {:?} | call {call} {:?} | raise {raise} {:?}", ev[0], ev[1], ev[2], ev[3]);
            for (k, on) in [fold, check, call, raise].into_iter().enumerate() {
                if on {
                    assert!(ev[k].starts_with("EV $"), "button {k} enabled without an EV line: {ev:?}");
                    assert!(!notes[k].is_empty(), "button {k}: no hover note");
                }
            }
            let gs = g.guest.as_ref().unwrap();
            for k in 1..6 {
                assert!(gs.mirror.g.players[k].hand.is_empty(), "the guest's EV window holds seat {k}'s cards");
            }
            assert_eq!(gs.mirror.g.players[0].hand, g.snap.players[0].hand, "the guest's EV window holds another hand than its own");
            let texts = tom_texts(&win);
            for (name, t) in &texts {
                assert!(!t.is_empty() || matches!(*name, "scare" | "outs" | "commit" | "implied" | "texture" | "hand actions"), "the guest's {name} is empty");
            }
            host_tom_seen[host_tom as usize] = true;
            drop(g);
            if pictures < 2 || (pictures < 3 && call) {
                pictures += 1;
                shot(&format!("guest_turn{guest_turns}_tom.png"));
                gus.borrow_mut().board2 = true;
                poker_ui::sync(&win, &gus);
                shot(&format!("guest_turn{guest_turns}_tom_board2.png"));
                gus.borrow_mut().board2 = false;
                eprintln!("guest panes: {texts:#?}");
            }
            guest_turns += 1;
            let mut x = gus.borrow_mut();
            if x.snap.to_call(poker_ui::session::HERO) > 60 {
                x.fold();
            } else {
                x.primary();
            }
        }
        if host.borrow().hero_turn() {
            if host.borrow().tom_on() && host_turns < 2 {
                poker_ui::sync(&win, &host);
                let (ev, _) = ev_of(&win);
                eprintln!("host turn {host_turns}: {ev:?}");
                if host_turns == 0 {
                    eprintln!("host panes: {:#?}", tom_texts(&win));
                    shot("host_turn_tom.png");
                }
                host_turns += 1;
            }
            let mut x = host.borrow_mut();
            if x.snap.to_call(poker_ui::session::HERO) > 20 {
                x.fold();
            } else {
                x.primary();
            }
        }
        if host.borrow().bot_turn() {
            host.borrow_mut().bot_go();
        }
    }
    assert!(host_tom_seen[0], "never a guest turn with the host's Theory of Mind off");
    gus.borrow_mut().toggle_tom();
    poker_ui::sync(&win, &gus);
    assert!(!win.get_tom_view());
    for a in [&host, &gus] {
        a.borrow_mut().leave_network();
    }
    eprintln!("hands {hands}, guest turns {guest_turns}, host turns {host_turns}, host ToM seen {host_tom_seen:?}");
}
