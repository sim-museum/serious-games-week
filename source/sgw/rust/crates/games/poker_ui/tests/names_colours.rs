// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::seats::{self, Plan, Seat, KEYBOARD};
use poker_ui::App;
use slint::{ComponentHandle, Model};
use std::time::{Duration, Instant};

fn home(tag: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_names_{tag}_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("POKERIQ_SEED", "5");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    dir
}

fn app(seed: u128) -> App {
    let mut a = App::new(seed);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

fn here(index: i64, name: &str, colour: &str, device: &str) -> Seat {
    let mut s = Seat::with(index, "here", device, index);
    s.name = name.into();
    s.colour = colour.into();
    s
}

#[test]
fn the_lobby_asks_each_player_here_for_a_name_and_a_colour_of_their_own() {
    let _ = home("rule");
    let r = poker_ui::hubapp::rules();
    assert!(r.names_required);
    let mut p = Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "here", "gilrs:1", 1)]);
    let probs = seats::problems(&p, &r, 2, &["gilrs:1".to_string()]);
    assert!(probs.iter().any(|t| t.starts_with("Type a name")), "{probs:?}");
    assert!(probs.iter().any(|t| t.starts_with("Click a colour")), "{probs:?}");
    p.seats[0].name = "Ann".into();
    p.seats[1].name = "ann ".into();
    p.seats[0].colour = "orange".into();
    p.seats[1].colour = "orange".into();
    let probs = seats::problems(&p, &r, 2, &["gilrs:1".to_string()]);
    assert!(probs.iter().any(|t| t.contains("both called")), "{probs:?}");
    assert!(probs.iter().any(|t| t.contains("chose orange")), "{probs:?}");
    p.seats[1].name = "Bo".into();
    p.seats[1].colour = "sky".into();
    let probs = seats::problems(&p, &r, 2, &["gilrs:1".to_string()]);
    assert!(!probs.iter().any(|t| t.contains("name") || t.contains("colour")), "{probs:?}");
    let mut a = app(3);
    a.open_lobby(Some("host"));
    let l = a.lobby.as_mut().unwrap();
    assert!(l.accept().is_err(), "no name and no colour yet");
    l.set_name(0, "Ann");
    assert!(l.accept().is_err(), "no colour yet");
    l.set_colour(0, 0);
    assert_eq!(l.plan.seats[0].colour, "orange");
}

#[test]
fn each_window_is_labelled_with_its_players_name_seat_and_colour() {
    let _ = home("label");
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = poker_ui::build_seeded(20261211);
    win.show().unwrap();
    assert_eq!(st.borrow().window_title(), "Poker", "no label outside multiplayer");
    let plan = Plan::new("pokeriq", "local", vec![here(0, "Ann", "orange", KEYBOARD), here(1, "Bo", "sky", "gilrs:1"), Seat::with(2, "ai", "", 0)]);
    st.borrow_mut().apply_plan(&plan);
    {
        let a = st.borrow();
        assert_eq!(a.player_labels(), vec![("Ann".to_string(), "orange".to_string())], "{}", a.message);
        assert_eq!(a.window_title(), "Poker - Ann");
        assert_eq!(a.own_rows(), vec![("Ann".to_string(), "orange".to_string())]);
        assert_eq!(a.own_row_colour("Ann"), Some((230, 159, 0)));
        assert_eq!(a.own_row_colour("Bo"), None, "Bo's rows are coloured in Bo's own window");
    }
    poker_ui::sync(&win, &st);
    assert_eq!(win.get_window_title().as_str(), "Poker - Ann");
    let tags = win.get_player_tags();
    assert_eq!(tags.row_count(), 1);
    let t = tags.row_data(0).unwrap();
    assert_eq!(t.text.as_str(), "Ann");
    assert!(t.has_colour && t.colour == slint::Color::from_rgb_u8(230, 159, 0));
    let s0 = win.get_seats().row_data(0).unwrap();
    assert!(s0.has_pc && s0.pc == slint::Color::from_rgb_u8(230, 159, 0), "Ann's seat panel carries her colour");
    let s2 = win.get_seats().row_data(2).unwrap();
    assert!(!s2.has_pc, "a computer player has no colour");
    let env = iq_sgwplay::local::copy_env(&plan.seats[1], "127.0.0.1", 1, "pw");
    assert!(env.iter().any(|(k, v)| k == "SGW_COLOUR" && v == "sky"), "{env:?}");
    st.borrow_mut().leave_network();
    poker_ui::sync(&win, &st);
    assert_eq!(win.get_window_title().as_str(), "Poker");
    assert_eq!(win.get_player_tags().row_count(), 0);
}

#[test]
fn a_shared_screen_names_every_player_at_it_in_their_colours() {
    let _ = home("shared");
    let mut a = app(7);
    let mut plan = Plan::new("pokeriq", "local", vec![here(0, "Ann", "orange", KEYBOARD), here(1, "Bo", "violet", "gilrs:1"), Seat::with(2, "ai", "", 0)]);
    plan.share_screen = true;
    a.apply_plan(&plan);
    assert!(a.shared_active(), "{}", a.message);
    assert_eq!(a.player_labels(), vec![("Ann".to_string(), "orange".to_string()), ("Bo".to_string(), "violet".to_string())]);
    assert_eq!(a.window_title(), "Poker - Ann   Bo");
    assert_eq!(a.slot_colour(1), "violet");
    assert_eq!(a.own_row_colour("Bo"), Some((145, 115, 255)));
}

fn pump(host: &mut App, guests: &mut [&mut App], n: usize) {
    for _ in 0..n {
        host.pump_net();
        for g in guests.iter_mut() {
            g.pump_net();
        }
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn join(g: &mut App, port: u16, name: &str, colour: &str) {
    let mut p = Plan::new("pokeriq", "join", vec![]);
    p.address = format!("127.0.0.1:{port}");
    p.name = name.into();
    p.colour = colour.into();
    g.apply_plan(&p);
    assert!(g.guest.is_some(), "{}", g.message);
}

#[test]
fn a_guest_never_plays_under_a_colour_another_player_has() {
    let _ = home("net");
    let mut host = app(41);
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut plan = Plan::new("pokeriq", "host", vec![here(0, "Ann", "orange", KEYBOARD), Seat::with(1, "net", "", 0), Seat::with(2, "net", "", 0)]);
    plan.port = port as i64;
    host.apply_plan(&plan);
    assert!(host.sess_server_running(), "{}", host.message);
    let port = host.sess_server_port();
    let mut gus = app(42);
    let mut kim = app(43);
    join(&mut gus, port, "Gus", "orange");
    let t0 = Instant::now();
    while !gus.is_guest() {
        pump(&mut host, &mut [&mut gus], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", gus.message);
    }
    join(&mut kim, port, "Kim", "pink");
    while !kim.is_guest() {
        pump(&mut host, &mut [&mut gus, &mut kim], 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", kim.message);
    }
    pump(&mut host, &mut [&mut gus, &mut kim], 40);
    let (gs, ks) = (gus.guest.as_ref().unwrap().my_seat().unwrap(), kim.guest.as_ref().unwrap().my_seat().unwrap());
    assert_eq!(gus.seat_colour, "sky", "the first colour no one has");
    assert_eq!(kim.seat_colour, "pink", "a colour no one else has is kept");
    assert_eq!(host.seat_colour, "orange");
    assert_eq!(host.table_colours.get(&gs).map(String::as_str), Some("sky"));
    assert_eq!(host.table_colours.get(&ks).map(String::as_str), Some("pink"));
    let mut all: Vec<&String> = host.table_colours.values().collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 3, "three players, three colours: {:?}", host.table_colours);
    assert_eq!(gus.table_colours, host.table_colours);
    assert_eq!(kim.table_colours, host.table_colours);
    assert_eq!(gus.player_labels(), vec![("Gus".to_string(), "sky".to_string())]);
    assert_eq!(gus.window_title(), "Poker - Gus");
    assert_eq!(gus.slot_colour(0), "sky");
    let host_slot = (6 + 0 - gs) % 6;
    assert_eq!(gus.slot_colour(host_slot), "orange");
    kim.leave_network();
    pump(&mut host, &mut [&mut gus], 40);
    assert!(!host.table_colours.contains_key(&ks), "{:?}", host.table_colours);
    assert!(!gus.table_colours.contains_key(&ks), "{:?}", gus.table_colours);
}
