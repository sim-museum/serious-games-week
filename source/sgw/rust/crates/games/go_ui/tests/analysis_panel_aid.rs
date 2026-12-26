// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::App;
use go_ui::together_ui::StartAction;
use iq_sgwplay::seats::Plan;
use serde_json::json;
use slint::{ComponentHandle, Model};

fn badges(win: &go_ui::MainWindow) -> Vec<String> {
    let m = win.get_aid_badges();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|b| format!("{}:{}", b.name, b.aid)).collect()
}

fn strip(win: &go_ui::MainWindow) -> Vec<String> {
    let m = win.get_aid_rows();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| format!("{}: {}", r.name, r.text)).collect()
}

fn analyse_all(a: &mut App) {
    let path = a.game.tree.nodes_from_root(a.game.current);
    for (k, id) in path.into_iter().enumerate() {
        let lead = 1.5 - k as f64;
        let wr = 1.0 / (1.0 + (-lead / 5.0).exp());
        let mut aj = json!({"rootInfo": {"scoreLead": lead, "winrate": wr, "visits": 100},
            "moveInfos": [{"move": "D4", "pv": ["D4", "C3"], "scoreLead": lead, "winrate": wr, "order": 0, "visits": 80}]});
        a.game.tree.set_analysis(id, &mut aj, None, false, false, false).unwrap();
    }
}

#[test]
fn the_analysis_panel_is_an_aid_at_a_network_table() {
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
    }
    let out = std::env::var("AIDS_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("go_analysis_panel_aid"));
    std::fs::create_dir_all(&out).unwrap();
    let (w, hh) = (1400u32, 860u32);
    let sw = go_ui::shot::install(w, hh);
    let (win, st) = go_ui::build();
    win.show().unwrap();
    st.borrow_mut().engine_allowed = false;
    let shot = |name: &str, who: &Rc<RefCell<App>>| {
        go_ui::refresh(&win, who);
        go_ui::shot::render_png(&sw, w, hh, &out.join(name).to_string_lossy()).unwrap();
        go_ui::refresh(&win, &st);
    };
    go_ui::refresh(&win, &st);
    assert!(win.get_analysis_shown() && !win.get_analysis_switch(), "a game against the computer has its panel and no switch");
    let full_w = win.get_panel_w();
    let full_board = win.get_board_w();
    assert_eq!(win.get_pk(), 1.0, "the panel's own sizes");
    sw.set_size(slint::PhysicalSize::new(1000, hh));
    go_ui::refresh(&win, &st);
    let narrow_board = win.get_board_w();
    sw.set_size(slint::PhysicalSize::new(w, hh));
    go_ui::refresh(&win, &st);
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let host = format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    );
    st.borrow_mut().cfg.set("game/size", json!("7"));
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&host).unwrap()));
    let guest = Rc::new(RefCell::new(App::new()));
    guest.borrow_mut().engine_allowed = false;
    let join = format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#);
    guest.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&join).unwrap()));
    let pump = |secs: u64, what: &str, done: &dyn Fn() -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        loop {
            go_ui::tick(&win, &st);
            guest.borrow_mut().step();
            go_ui::refresh(&win, &st);
            if done() {
                return;
            }
            assert!(Instant::now() < end, "timed out waiting for {what}: host badges {:?} strip {:?}", badges(&win), strip(&win));
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let seated = |a: &App| a.room.as_ref().is_some_and(|r| r.who.iter().all(|m| m.is_some()));
    pump(10, "the guest in the room", &|| seated(&st.borrow()) && seated(&guest.borrow()));
    guest.borrow_mut().room_ready();
    let in_game = || st.borrow().net_in_game() && guest.borrow().net_in_game();
    pump(5, "the guest's Start at the host", &|| st.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.ready)) || in_game());
    if !in_game() {
        st.borrow_mut().room_ready();
    }
    pump(10, "the game", &in_game);
    let peer = |a: &App| a.net.as_ref().and_then(|n| n.peer_aids.clone());
    pump(5, "both told", &|| peer(&st.borrow()) == Some(vec![]) && peer(&guest.borrow()) == Some(vec![]));

    for (who, a) in [("Ann", &st), ("Bo", &guest)] {
        assert!(!a.borrow().panel_aid && !a.borrow().analysis_shown(), "{who}: the analysis panel is off at the start");
        assert!(!a.borrow().aid_ids().contains(&"analysis".to_string()), "{who}");
        go_ui::refresh(&win, a);
        assert!(!win.get_analysis_shown() && win.get_analysis_switch() && !win.get_aid_panel(), "{who}: hidden, with its switch");
        assert!(win.get_analysis_note().is_empty(), "{who}: no words for a hidden panel");
        assert!(win.get_panel_w() <= full_w && win.get_board_w() >= full_board, "{who}: the board keeps its room");
        assert_eq!(win.get_pk(), 1.0, "{who}: the players and the clocks keep the compact size");
        sw.set_size(slint::PhysicalSize::new(1000, hh));
        go_ui::refresh(&win, a);
        assert!(win.get_board_w() > narrow_board, "{who}: the board grows in a narrow window ({:?} vs {narrow_board:?})", win.get_board_w());
        sw.set_size(slint::PhysicalSize::new(w, hh));
        go_ui::refresh(&win, a);
        assert!(!a.borrow().tree_wanted(), "{who}: no tree column either");
    }
    go_ui::refresh(&win, &st);
    let d = |a: &App| a.game.tree.depth(a.game.current).unwrap_or(0);
    let play = |k: usize, (x, y): (i32, i32)| {
        let side = if st.borrow().net.as_ref().and_then(|n| n.colour) == Some(st.borrow().next_player()) { &st } else { &guest };
        assert!(side.borrow_mut().play_at(x, y), "move {}: {:?}", k + 1, side.borrow().status);
        pump(5, "the move on both boards", &|| d(&st.borrow()) == k as i32 + 1 && d(&guest.borrow()) == k as i32 + 1);
    };
    play(0, (2, 2));
    play(1, (4, 4));
    shot("go_panel_off_host.png", &st);
    shot("go_panel_off_guest.png", &guest);

    guest.borrow_mut().toggle_panel_aid();
    assert!(guest.borrow().analysis_shown());
    pump(5, "Bo's analysis told", &|| peer(&st.borrow()) == Some(vec!["analysis".to_string()]));
    go_ui::refresh(&win, &st);
    assert!(badges(&win).is_empty() && strip(&win).is_empty(), "{:?} {:?}", badges(&win), strip(&win));
    assert!(!st.borrow().analysis_shown() && !win.get_analysis_shown(), "Ann's panel stays hidden");
    go_ui::refresh(&win, &guest);
    assert!(win.get_analysis_shown() && win.get_aid_panel());
    assert!(win.get_analysis_note().contains("not available"), "no engine here: words, not an empty frame: {:?}", win.get_analysis_note());
    assert_eq!(win.get_pk(), 1.0, "no engine yet: the players and the clocks at the compact size (PO 12-21, go-1221)");
    shot("go_panel_on_guest_engine_not_ready.png", &guest);
    analyse_all(&mut guest.borrow_mut());
    analyse_all(&mut st.borrow_mut());
    go_ui::refresh(&win, &guest);
    assert!(win.get_analysis_note().is_empty(), "analysed: the graph and the figures");
    assert_eq!((win.get_panel_w(), win.get_pk()), (full_w, 1.0), "the full panel");
    assert_ne!(win.get_st_winrate().as_str(), "...");
    shot("go_panel_on_guest.png", &guest);
    shot("go_panel_off_host_sees_nothing_of_bo_analysis.png", &st);
    play(2, (2, 4));

    st.borrow_mut().toggle_panel_aid();
    pump(5, "Ann's analysis at Bo's", &|| guest.borrow().net.as_ref().and_then(|n| n.peer_aids.clone()) == Some(vec!["analysis".to_string()]));
    go_ui::refresh(&win, &st);
    assert!(win.get_analysis_shown());
    assert!(badges(&win).is_empty() && strip(&win).is_empty());
    shot("go_panel_on_host.png", &st);
    st.borrow_mut().toggle_panel_aid();
    pump(5, "Ann's off at Bo's", &|| guest.borrow().net.as_ref().and_then(|n| n.peer_aids.clone()) == Some(vec![]));
    play(3, (4, 2));

    st.borrow_mut().set_aids_rule(true);
    pump(5, "Bo's panel off", &|| guest.borrow().aids_ruled_off() && !guest.borrow().panel_aid && peer(&st.borrow()) == Some(vec![]));
    pump(1, "Ann's board up to date", &|| true);
    assert!(!guest.borrow().analysis_shown());
    guest.borrow_mut().toggle_panel_aid();
    assert!(!guest.borrow().panel_aid, "the switch does nothing while the host's rule is on");
    go_ui::refresh(&win, &guest);
    assert!(!win.get_analysis_shown() && win.get_aids_ruled_off());
    shot("go_panel_ruled_off_guest.png", &guest);

    let sgf = st.borrow_mut().save_sgf_text().unwrap();
    std::fs::write(out.join("go_panel_saved_game.sgf"), &sgf).unwrap();
    assert!(sgf.contains("Bo: analysis"), "{sgf}");
    assert!(sgf.contains("Bo had analysis on from move 3 to move 5"), "{sgf}");
    assert!(sgf.contains("Ann had analysis on at move 4"), "{sgf}");
    assert!(sgf.contains("The host turned aids off for everyone at move 5"), "{sgf}");
    assert!(sgf.contains("Played with analysis on."), "{sgf}");
    let table = st.borrow().table_line();
    assert!(table.contains("analysis") && table.contains("Bo had analysis on from move 3 to move 5"), "{table}");

    st.borrow_mut().set_aids_rule(false);
    pump(5, "allowed again", &|| !guest.borrow().aids_ruled_off() && guest.borrow().panel_aid);
    assert!(guest.borrow().analysis_shown() && !st.borrow().analysis_shown());
}

#[test]
fn two_players_at_one_board_start_with_the_panel_hidden() {
    let mut a = App::new();
    a.engine_allowed = false;
    assert!(a.analysis_shown(), "a game against the computer shows the panel");
    a.toggle_panel_aid();
    assert!(a.analysis_shown() && !a.panel_aid, "no switch outside a game of two players");
    assert!(a.analysis_note().contains("not available"), "{}", a.analysis_note());
    a.cfg.set("game/size", json!("7"));
    let hotseat = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"gilrs:1","screen":0,"name":"Bo"}],"address":"","port":0,"password":"","name":"","extra":[]}"#;
    a.apply_plan(&Plan::from_json(hotseat).unwrap());
    assert!(!a.players[0].ai && !a.players[1].ai, "two people at one board");
    assert!(a.panel_is_aid() && !a.analysis_shown(), "two players at this board: hidden at the start");
    a.toggle_panel_aid();
    assert!(a.analysis_shown());
    a.set_play_mode(1);
    assert!(a.analysis_shown(), "the switch belongs to the game, not to Play / Analysis");
    a.new_game(7, "6.5", 0, "japanese").unwrap();
    assert!(!a.panel_is_aid() && a.analysis_shown(), "a game against the computer: the panel again");
}
