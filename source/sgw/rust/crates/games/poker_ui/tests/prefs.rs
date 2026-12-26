// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use std::sync::Mutex;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn home(tag: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
    }
    dir
}

fn app() -> App {
    let mut a = App::new(7);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

#[test]
fn ai_opponents_tab_saves_and_loads_per_seat_bot_types() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = home("prefs");
    let mut a = app();
    a.attach_settings(poker::settings::Settings::open_default().unwrap());
    let before: Vec<String> = a.snap.players.iter().map(|p| p.name.clone()).collect();
    a.open_prefs();
    let rows = a.prefs_seats();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0].0, format!("{}:", before[1]));
    let opts = a.bot_options();
    let shark = opts.iter().position(|o| o.1 == "shark").unwrap();
    let icm = opts.iter().position(|o| o.1 == "icm").unwrap();
    a.prefs_pick(0, shark);
    a.prefs_pick(3, icm);
    a.prefs_save();
    assert_eq!(a.snap.players[1].name, "Sharkey Steve");
    assert_eq!(a.snap.players[1].style, "shark");
    assert_eq!(a.snap.players[4].name, "ICM Ian");
    assert_eq!(a.snap.players[2].name, before[2], "an untouched seat keeps its persona");
    let mut b = app();
    b.attach_settings(poker::settings::Settings::open_default().unwrap());
    assert_eq!(b.snap.players[1].name, "Sharkey Steve");
    assert_eq!(b.snap.players[4].style, "icm");
    b.open_prefs();
    let rows = b.prefs_seats();
    assert_eq!(rows[0].1, shark);
    assert_eq!(rows[3].1, icm);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sgw_plan_is_applied_at_start_through_the_lobby_model() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = home("plan");
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut a = app();
    a.open_lobby(Some("host"));
    a.lobby.as_mut().unwrap().without_setup();
    let plan = {
        let l = a.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").unwrap();
        l.set_who(1, net);
        l.accept().unwrap()
    };
    let json = plan.to_json();
    unsafe { std::env::set_var("SGW_PLAN", &json) };
    let mut b = app();
    assert!(!b.sess_server_running());
    b.start_plan();
    assert!(b.sess_server_running(), "{}", b.message);
    assert_eq!(b.sess_server_port(), port);
    b.leave_network();
    unsafe { std::env::set_var("SGW_PLAN", "{\"game\": \"pokeriq\", \"mode\": \"join\", \"address\": \"\"}") };
    let mut c = app();
    c.start_plan();
    assert!(!c.sess_server_running());
    unsafe { std::env::remove_var("SGW_PLAN") };
    a.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}
