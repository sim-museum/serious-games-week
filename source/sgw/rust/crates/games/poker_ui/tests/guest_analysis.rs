// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use serde_json::Value;
use slint::{ComponentHandle, Model};
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_guestview_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKERIQ_SEED", "5");
    }
    dir
}

fn host_act(a: &mut App) -> bool {
    if !a.hero_turn() {
        return false;
    }
    if a.snap.to_call(poker_ui::session::HERO) > 0 {
        a.fold();
    } else {
        a.primary();
    }
    true
}

fn guest_act(a: &mut App) {
    if !a.hero_turn() {
        return;
    }
    if a.snap.to_call(poker_ui::session::HERO) > 40 {
        a.fold();
    } else {
        a.primary();
    }
}

fn cards(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default()
}

#[test]
fn a_guests_analysis_screens_have_content_and_no_hidden_cards() {
    let dir = home();
    i_slint_backend_testing::init_no_event_loop();
    let mut host = App::new(31);
    host.think_ms = 0;
    host.lan_beacon = false;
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
    host.wire_log(true);
    let port = host.sess_server_port();
    let (win, st) = poker_ui::build_seeded(32);
    win.window().set_size(slint::LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    {
        let mut g = st.borrow_mut();
        g.think_ms = 0;
        g.lan_beacon = false;
        g.open_lobby(Some("join"));
        g.lobby.as_mut().unwrap().without_setup();
        let l = g.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    st.borrow_mut().lobby_finish();
    let pump = |host: &mut App, n: usize| {
        for _ in 0..n {
            host.pump_net();
            st.borrow_mut().pump_net();
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let t0 = Instant::now();
    while !st.borrow().is_guest() {
        pump(&mut host, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", st.borrow().message);
    }
    pump(&mut host, 20);
    let seat = st.borrow().guest.as_ref().unwrap().my_seat().unwrap();
    let host_name = host.window().g.players[0].name.clone();
    st.borrow_mut().toggle_tom();
    assert!(st.borrow().tom_on());

    let mut checked = 0;
    let mut hidden_hands = 0;
    let mut last = 0;
    let mut host_hand: Vec<String> = vec![];
    let mut wire_seen = 0usize;
    while checked < 3 {
        assert!(t0.elapsed() < Duration::from_secs(180), "stuck after {checked} hands: {}", host.message);
        pump(&mut host, 1);
        if host.in_hand && host_hand.is_empty() {
            host_hand = host.window().g.players[0].hand.iter().map(|c| c.to_string()).collect();
        }
        guest_act(&mut st.borrow_mut());
        if !host_act(&mut host) && host.bot_turn() {
            host.bot_go();
        }
        let (g_in, g_hand) = {
            let g = st.borrow();
            (g.in_hand, g.snap.hand_number)
        };
        if host.in_hand || g_in || host.snap.hand_number != g_hand {
            continue;
        }
        if host.snap.hand_number > last && host.snap.hand_number >= 1 {
            last = host.snap.hand_number;
            pump(&mut host, 40);
            let w = host.window();
            let active: Vec<usize> = (0..6).filter(|&i| w.g.players[i].active).collect();
            let host_shown = active.len() > 1 && w.g.players[0].active;
            let wire = host.wire_log(true);
            let mut ends = 0;
            for (_, line) in &wire[wire_seen..] {
                let m: Value = serde_json::from_str(line).unwrap_or(Value::Null);
                let p = &m["payload"];
                match m["type"].as_str().unwrap_or("") {
                    "HOLE_CARDS" => assert_ne!(cards(p.get("cards")), host_hand, "the host's hole cards went to the guest"),
                    "ALL_HOLE_CARDS" => {
                        let by = p["cards_by_seat"].as_object().cloned().unwrap_or_default();
                        assert!(!by.contains_key("0"), "ALL_HOLE_CARDS carried the host's hand: {line}");
                    }
                    "HAND_END" => {
                        ends += 1;
                        let shown = p["shown_hands"].as_object().cloned().unwrap_or_default();
                        let in_sum = p["hand_summary"]["player_hands"].as_object().is_some_and(|o| o.contains_key(&host_name));
                        if !host_shown {
                            assert!(!shown.contains_key("0"), "HAND_END showed the host's unshown hand: {line}");
                            assert!(!in_sum, "the Stats payload named the host's unshown hand: {line}");
                        }
                    }
                    "HAND_INTERPRETATION" | "HAND_ANALYSIS" => {
                        if !host_shown {
                            let both = host_hand.iter().all(|c| line.contains(c.as_str()));
                            let held = line.contains(&format!("{host_name} held")) || line.contains(&format!("  {host_name}: "));
                            assert!(!both && !held, "the narrative names the host's unshown hand {host_hand:?}: {line}");
                        }
                    }
                    _ => {}
                }
            }
            assert_eq!(ends, 1, "one HAND_END per hand");
            wire_seen = wire.len();
            hidden_hands += !host_shown as usize;
            {
                let g = st.borrow();
                let gs = g.guest.as_ref().unwrap();
                let host_slot = (6 - seat) % 6;
                if !host_shown {
                    assert!(gs.t.view.seats[0].hand.is_empty(), "the guest's table knows the host's cards");
                    assert!(g.snap.players[host_slot].hand.is_empty());
                }
                for k in 1..6 {
                    assert!(gs.mirror.g.players[k].hand.is_empty(), "the guest's Theory of Mind holds another's cards");
                }
                assert!(g.summary_available(), "the guest's Hand Summary is not available");
            }
            st.borrow_mut().summary_open = true;
            win.set_summary_stats(false);
            poker_ui::sync(&win, &st);
            let story = win.get_interpretation_text().to_string();
            assert!(story.starts_with(&format!("Hand #{last} Analysis")), "hand summary: {story}");
            assert!(story.contains("Gus"), "{story}");
            win.set_summary_stats(true);
            poker_ui::sync(&win, &st);
            let streets = win.get_summary();
            assert!(streets.row_count() >= 1, "the guest's Stats has no street");
            let mut mine = 0;
            for s in streets.iter() {
                for r in s.rows.iter() {
                    if r.name.as_str() == "Gus" && (r.active || r.folded == 1) {
                        assert!(r.hero, "the guest's own row is its hero row");
                        assert!(r.segs.row_count() >= 2, "{}: the guest's bar lacks figures", s.title);
                        mine += 1;
                    }
                    if r.name.as_str() == host_name && !host_shown {
                        assert!(r.eq.is_empty() && r.segs.row_count() == 0 && r.hand.is_empty(), "the Stats show the host's hidden figures");
                    }
                }
            }
            assert!(mine >= 1, "no bar for the guest");
            assert!(!win.get_summary_head().is_empty() && win.get_summary_money().row_count() == 6);
            st.borrow_mut().summary_open = false;
            for b2 in [false, true] {
                st.borrow_mut().board2 = b2;
                poker_ui::sync(&win, &st);
                let opps = win.get_tom_opps();
                assert!(opps.row_count() >= 1, "pickboard {}: no opponent pane", 1 + b2 as usize);
                assert!(opps.iter().all(|o| !o.title.is_empty() && o.cells.row_count() > 0), "an empty opponent pane");
                assert!(!win.get_advisor_advice().is_empty() && !win.get_equity_label().is_empty(), "the guest's own pane is empty");
                assert!(!win.get_hero_made().is_empty());
            }
            checked += 1;
            eprintln!("hand {last}: host shown {host_shown}; guest screens filled ({} streets, {} panes)", streets.row_count(), win.get_tom_opps().row_count());
            host_hand.clear();
        }
        if st.borrow().new_hand_enabled() {
            st.borrow_mut().new_hand();
        }
        if host.new_hand_enabled() {
            host.new_hand();
        }
    }
    assert!(hidden_hands >= 1, "the host's cards were never hidden: nothing was proven about them");
    host.leave_network();
    st.borrow_mut().leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}
