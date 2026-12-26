// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_phase5_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("POKERIQ_SEED", "5");
    }
    dir
}

fn app(seed: u128) -> App {
    let mut a = App::new(seed);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

fn pump(host: &mut App, guest: &mut App, n: usize) {
    for _ in 0..n {
        host.pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn table() -> (App, App) {
    home();
    let mut host = app(31);
    let mut guest = app(32);
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.open_lobby(Some("host"));
    host.lobby.as_mut().unwrap().without_setup();
    {
        let l = host.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
    }
    host.lobby_finish();
    assert!(host.sess_server_running(), "{}", host.message);
    let port = host.sess_server_port();
    guest.open_lobby(Some("join"));
    guest.lobby.as_mut().unwrap().without_setup();
    {
        let l = guest.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    guest.lobby_finish();
    let t0 = Instant::now();
    while !guest.is_guest() {
        host.pump_net();
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", guest.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    pump(&mut host, &mut guest, 20);
    (host, guest)
}

fn deal(host: &mut App, guest: &mut App) {
    let t0 = Instant::now();
    while !(host.in_hand && guest.in_hand) {
        host.pump_net();
        guest.pump_net();
        if guest.new_hand_enabled() {
            guest.new_hand();
        }
        if host.new_hand_enabled() {
            host.new_hand();
        }
        assert!(t0.elapsed() < Duration::from_secs(20), "not dealt: host {:?} guest {:?}", host.message, guest.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    pump(host, guest, 20);
}

#[test]
fn chat_goes_both_ways_and_to_every_guest() {
    let (mut host, mut guest) = table();
    guest.open_chat();
    assert!(guest.hub.is_some());
    guest.hub_set_path("hello table");
    guest.hub_button(0);
    pump(&mut host, &mut guest, 40);
    let me = host.snap.players[0].name.clone();
    assert!(host.chat.iter().any(|l| l == "Gus: hello table"), "host chat {:?}", host.chat);
    assert!(guest.chat.iter().any(|l| l == "Gus: hello table"), "guest chat {:?}", guest.chat);
    host.chat_send("welcome, Gus");
    pump(&mut host, &mut guest, 40);
    assert!(host.chat.iter().any(|l| l == &format!("{me}: welcome, Gus")), "{:?}", host.chat);
    assert!(guest.chat.iter().any(|l| l == &format!("{me}: welcome, Gus")), "{:?}", guest.chat);
    let v = guest.hub_view().unwrap();
    assert!(v.body.contains("Gus: hello table") && v.body.contains("welcome, Gus"), "{}", v.body);
    host.leave_network();
    guest.leave_network();
}

#[test]
fn a_guest_with_god_mode_old_every_hand_new_its_own_figures() {
    for fixed in [false, true] {
        let (mut host, mut guest) = table();
        host.fixes_mut().god_all = fixed;
        guest.fixes_mut().god_all = fixed;
        host.fixes_mut().guest_view = fixed;
        deal(&mut host, &mut guest);
        let others = |g: &App| (1..6).filter(|&k| !g.snap.players[k].hand.is_empty()).count();
        assert_eq!(others(&guest), 0, "no other hands before God Mode");
        assert!(guest.god_enabled());
        guest.toggle_god();
        pump(&mut host, &mut guest, 40);
        let n = others(&guest);
        assert!(host.window().assists_used.iter().any(|(n, v)| n == "Gus" && v.iter().any(|x| x == "God Mode")), "the host notes the assist for the summary: {:?}", host.window().assists_used);
        let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
        if fixed {
            let still_in = (1..6).filter(|&k| guest.snap.players[k].active).count();
            assert_eq!(n, still_in, "the host sent {n} other hands to the guest");
            assert!(host.god_seat_on(seat) && guest.god_seat_on(0));
            assert!(guest.god_panel().is_some_and(|r| r[0].true_eq.is_some()));
        } else {
            assert!(n >= 4, "the host sent {n} other hands to the guest");
            assert!(!host.god_seat_on(seat) && guest.god_panel().is_none());
            for k in 1..6 {
                let want = &host.snap.players[(seat + k) % 6].hand;
                assert_eq!(&guest.snap.players[k].hand, want, "slot {k}");
            }
        }
        host.leave_network();
        guest.leave_network();
    }
}

#[test]
fn the_guest_theory_of_mind_view_shows_the_hosts_advice() {
    let (mut host, mut guest) = table();
    deal(&mut host, &mut guest);
    assert!(guest.tom_enabled() && !guest.tom_on());
    host.toggle_tom();
    pump(&mut host, &mut guest, 60);
    guest.toggle_tom();
    assert!(guest.tom_on(), "the guest's Theory of Mind view opens");
    let advice = guest.guest.as_ref().unwrap().t.view.advice.clone();
    assert!(!advice.trim().is_empty(), "TOM_ADVICE from the host");
    guest.toggle_tom();
    assert!(!guest.tom_on());
    host.leave_network();
    guest.leave_network();
}

#[test]
fn a_folded_player_steps_back_and_forth_through_the_streets() {
    home();
    let mut a = app(7);
    let mut found = false;
    for _ in 0..40 {
        a.new_hand();
        let mut folded = false;
        for _ in 0..400 {
            if a.hero_turn() && !folded {
                a.fold();
                folded = true;
            } else if a.hero_turn() {
                a.primary();
            } else if a.bot_turn() {
                a.bot_go();
            }
            a.spec_record();
            if !a.in_hand {
                break;
            }
        }
        if a.spec_snaps.len() >= 3 {
            found = true;
            break;
        }
    }
    assert!(found, "no hand reached the turn after the hero's fold: {} snapshots", a.spec_snaps.len());
    let n = a.spec_snaps.len();
    assert!(a.spec_snaps.windows(2).all(|w| w[0].0 < w[1].0), "one snapshot per street, in order");
    assert_eq!(a.spec_view, None, "following the live hand");
    assert!(!a.spec_next_en());
    if a.spectating() {
        assert!(a.spec_prev_en());
        a.spec_prev();
        assert_eq!(a.spec_view, Some(n - 2));
        let shown = a.spec_shown().unwrap();
        assert_eq!(shown.1.len(), a.spec_snaps[n - 2].1.len());
        assert!(a.spec_snaps[0].1.len() < a.spec_snaps[n - 1].1.len(), "the first street shows fewer cards than the last");
        a.spec_next();
        assert_eq!(a.spec_view, None, "back at the latest street: live again");
    }
}
