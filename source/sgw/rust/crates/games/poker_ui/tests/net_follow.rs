// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use std::time::{Duration, Instant};

fn home(tag: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_netf_{tag}_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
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

fn pump_both(host: &mut App, guest: &mut App, n: usize) {
    for _ in 0..n {
        host.pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn seated_pair(seed: u128) -> (App, App, usize) {
    let mut host = app(seed);
    let mut guest = app(seed + 1);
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
    assert!(guest.guest.is_some(), "{}", guest.message);
    let t0 = Instant::now();
    while !guest.is_guest() {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", guest.message);
    }
    pump_both(&mut host, &mut guest, 20);
    let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
    (host, guest, seat)
}

fn act(a: &mut App) -> bool {
    if !a.hero_turn() {
        return false;
    }
    if a.snap.to_call(poker_ui::session::HERO) > 20 {
        a.fold();
    } else {
        a.primary();
    }
    true
}

fn play(host: &mut App, guest: &mut App, hands: i64) {
    let t0 = Instant::now();
    loop {
        assert!(t0.elapsed() < Duration::from_secs(120), "stuck: host {:?} guest {:?}", host.message, guest.message);
        pump_both(host, guest, 1);
        act(guest);
        if !act(host) && host.bot_turn() {
            host.bot_go();
        }
        if !host.in_hand && !guest.in_hand && host.snap.hand_number == guest.snap.hand_number {
            if host.snap.hand_number >= hands {
                return;
            }
            if guest.new_hand_enabled() {
                guest.new_hand();
            }
            if host.new_hand_enabled() {
                host.new_hand();
            }
        }
    }
}

fn differences(host: &App, guest: &App, seat: usize) -> Vec<String> {
    (0..6)
        .filter_map(|k| {
            let (g, h) = (&guest.snap.players[k], &host.snap.players[(seat + k) % 6]);
            (g.name != h.name || g.stack != h.stack).then(|| format!("slot {k}: guest {} ${} / host {} ${}", g.name, g.stack, h.name, h.stack))
        })
        .collect()
}

#[test]
fn the_hosts_new_game_shows_on_the_guest_at_once() {
    let dir = home("newgame");
    let (mut host, mut guest, seat) = seated_pair(41);
    play(&mut host, &mut guest, 2);
    assert!(host.snap.hand_number >= 2);
    guest.new_hand();
    pump_both(&mut host, &mut guest, 10);
    assert!(guest.guest.as_ref().unwrap().voted);
    let n_seats = host.sess_server_seats();
    host.new_game();
    pump_both(&mut host, &mut guest, 30);
    let d = differences(&host, &guest, seat);
    assert!(d.is_empty(), "after New Game: {d:?}");
    assert_eq!(guest.snap.hand_number, 0, "the guest's hand number");
    assert_eq!(host.snap.hand_number, 0);
    for k in 0..6 {
        let h = &host.snap.players[k];
        if k >= n_seats {
            assert_eq!(h.stack, 0, "seat {} is not at this {n_seats}-seat table, yet has chips after New Game", k + 1);
        }
        assert!(guest.snap.players[k].hand.is_empty(), "slot {k} still shows cards on the guest after New Game");
    }
    assert!(guest.snap.board.is_empty(), "the old board on the guest");
    assert!(!guest.in_hand);
    let g = guest.guest.as_ref().unwrap();
    assert!(!g.voted, "the guest's vote outlived the New Game");
    assert!(guest.message.contains("new game"), "guest status: {}", guest.message);
    play(&mut host, &mut guest, 1);
    let d = differences(&host, &guest, seat);
    assert!(d.is_empty(), "first hand of the new game: {d:?}");
    host.leave_network();
    guest.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_hosts_bot_lineup_and_preferences_show_on_the_guest_at_once() {
    let dir = home("lineup");
    let (mut host, mut guest, seat) = seated_pair(43);
    let before: Vec<String> = host.snap.players.iter().map(|p| p.name.clone()).collect();
    host.reset_bots();
    pump_both(&mut host, &mut guest, 30);
    let after: Vec<String> = host.snap.players.iter().map(|p| p.name.clone()).collect();
    assert_eq!(after[seat], "Gus", "Reset Bots renamed the guest's seat on the host: {after:?}");
    assert_eq!(guest.snap.players[0].name, "Gus");
    assert_ne!(before, after, "the lineup did not change (seed)");
    let d = differences(&host, &guest, seat);
    assert!(d.is_empty(), "after Reset Bots: {d:?}");
    let bot = (1..host.sess_server_seats()).find(|&s| s != seat).expect("a computer seat");
    host.open_prefs();
    let mut prefs = host.prefs_bots.clone();
    prefs.resize(6, "default".into());
    prefs[bot] = "tight".into();
    prefs[seat] = "aggressive".into();
    host.prefs_bots = prefs;
    host.prefs_save();
    pump_both(&mut host, &mut guest, 30);
    assert_eq!(host.snap.players[seat].name, "Gus", "the preferences renamed the guest's seat");
    assert_eq!(host.snap.players[bot].name, poker::settings::bot_cute_name("tight").unwrap());
    let d = differences(&host, &guest, seat);
    assert!(d.is_empty(), "after the bot preferences: {d:?}");
    host.leave_network();
    guest.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_host_leaving_takes_the_guest_off_the_table() {
    let dir = home("leave");
    let (mut host, mut guest, _) = seated_pair(45);
    host.leave_network();
    let t0 = Instant::now();
    while guest.net_lost_text().is_empty() {
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(10), "the guest never noticed the host leaving");
        std::thread::sleep(Duration::from_millis(3));
    }
    assert!(guest.message.contains("host left"), "guest status: {}", guest.message);
    assert_eq!(guest.net_lost_text(), "The host left; the game ended.");
    assert!(guest.is_guest(), "the last table stays");
    guest.leave_network();
    assert!(guest.guest.is_none() && !guest.in_hand);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn with_the_fix_off_the_guest_lags_behind_the_host() {
    let dir = home("control");
    let (mut host, mut guest, seat) = seated_pair(41);
    host.fixes_mut().guest_follow = false;
    play(&mut host, &mut guest, 2);
    host.new_game();
    pump_both(&mut host, &mut guest, 30);
    assert!(!differences(&host, &guest, seat).is_empty(), "the old New Game already reached the guest");
    assert_ne!(guest.snap.hand_number, host.snap.hand_number);
    host.reset_bots();
    pump_both(&mut host, &mut guest, 30);
    assert_ne!(host.snap.players[seat].name, "Gus", "the old Reset Bots kept the guest's seat name");
    host.leave_network();
    guest.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}
