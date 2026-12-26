// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::net::client::{Client, ClientEvent};
use poker_ui::App;
use std::time::{Duration, Instant};

fn app() -> App {
    let dir = std::env::temp_dir().join(format!("pui_home_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
    }
    let mut a = App::new(7);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

#[test]
fn trainers_answer_and_score() {
    let mut a = app();
    a.open_hub(141);
    let v = a.hub_view().unwrap();
    assert!(v.state.starts_with("Stack: "));
    a.hub_button(0);
    let v = a.hub_view().unwrap();
    assert_eq!(v.score, "Score: 0 / 1".replace("0 / 1", &format!("{} / 1", if v.body.contains("Correct") { 1 } else { 0 })));
    a.open_hub(140);
    a.hub_button(0);
    let v = a.hub_view().unwrap();
    assert!(v.state.contains("Your card"));
    a.open_hub(142);
    assert!(a.hub_view().unwrap().body.contains("EV(call)"));
    a.open_hub(150);
    assert!(a.hub_view().unwrap().body.contains("Risk of Ruin"));
    a.open_hub(131);
    assert!(a.hub_view().unwrap().body.contains("Poker training"));
}

#[test]
fn save_then_load_restores_the_table() {
    let dir = std::env::temp_dir().join(format!("pui_save_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("g.json").display().to_string();
    let mut a = app();
    a.new_hand();
    a.open_hub(101);
    a.hub_set_path(&path);
    a.hub_button(0);
    assert!(a.hub.as_ref().unwrap().note.starts_with("Game saved"));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"pokerIQ_save_version\": 1"));
    let mut b = app();
    b.open_hub(102);
    b.hub_set_path(&path);
    b.hub_button(0);
    assert!(b.hub.as_ref().unwrap().note.starts_with("Loaded game"));
}

#[test]
fn host_table_through_the_lobby_seats_a_guest() {
    let mut a = app();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    a.open_lobby(Some("host"));
    a.lobby.as_mut().unwrap().without_setup();
    {
        let l = a.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
        l.set_who(2, net);
    }
    a.lobby_finish();
    assert!(a.sess_server_running(), "{} / {:?}", a.message, a.lobby.as_ref().map(|l| l.view().trouble));
    let port = a.sess_server_port();
    let mut c = Client::new("Gus", "", "");
    c.connect("127.0.0.1", port, 2000).unwrap();
    let t0 = Instant::now();
    let mut seated = false;
    while t0.elapsed() < Duration::from_secs(10) && !seated {
        a.pump_net();
        for e in c.poll() {
            match e {
                ClientEvent::Connected(_) => c.request_seat(2),
                ClientEvent::Message(m) if m.ty == "SEAT_CONFIRM" => seated = true,
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(3));
    }
    assert!(seated);
    for _ in 0..20 {
        a.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
    assert_eq!(a.snap.players[2].name, "Gus");
    a.leave_network();
}

fn finish_hand(a: &mut App) {
    for _ in 0..2000 {
        if !a.in_hand {
            return;
        }
        if a.hero_turn() {
            let owe = a.snap.to_call(poker_ui::session::HERO);
            if owe > 20 {
                a.fold();
            } else {
                a.primary();
            }
        } else if a.bot_turn() {
            a.bot_go();
        }
    }
    panic!("hand did not finish");
}

#[test]
fn saves_hold_whole_hand_blocks_the_history_and_local_time() {
    let dir = std::env::temp_dir().join(format!("pui_save2_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("g.json").display().to_string();
    let mut a = app();
    for _ in 0..2 {
        a.new_hand();
        finish_hand(&mut a);
    }
    a.open_hub(101);
    a.hub_set_path(&path);
    a.hub_button(0);
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let hands = v["hands"].as_array().unwrap();
    assert_eq!(hands.len(), 2, "{}", v["hands"]);
    let log = hands[0]["log"].as_str().unwrap();
    assert!(log.starts_with(&"=".repeat(60)) && log.contains("HAND #1") && log.contains("Final Stacks:") && log.lines().count() > 12, "{log}");
    assert!(!v["hand_history"]["street_stats"].as_object().unwrap().is_empty());
    assert_eq!(v["hand_history"]["hero_cards"].as_array().unwrap().len(), 2);
    let date = std::process::Command::new("date").arg("+%Y-%m-%dT%H").output().unwrap();
    let want = String::from_utf8(date.stdout).unwrap();
    assert!(v["saved_at"].as_str().unwrap().starts_with(want.trim()), "saved_at {} vs local {}", v["saved_at"], want);
    let mut b = app();
    assert!(!b.summary_available());
    b.open_hub(102);
    b.hub_set_path(&path);
    b.hub_button(0);
    assert!(b.hub.as_ref().unwrap().note.starts_with("Loaded game"));
    assert!(b.summary_available());
    let again = poker::savegame::build(b.window(), &[], "x");
    assert_eq!(again["starting_stacks"], v["starting_stacks"]);
    assert_eq!(again["hand_history"]["pot_by_street"], v["hand_history"]["pot_by_street"]);
    assert_eq!(again["hand_history"]["street_stats"], v["hand_history"]["street_stats"]);
    let _ = std::fs::remove_dir_all(&dir);
}
