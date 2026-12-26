// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::App;
use go_ui::together_ui::StartAction;
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, Model};

fn badges(win: &go_ui::MainWindow) -> Vec<String> {
    let m = win.get_aid_badges();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|b| format!("{}:{}", b.name, b.aid)).collect()
}

fn strip(win: &go_ui::MainWindow) -> Vec<String> {
    let m = win.get_aid_rows();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| format!("{}: {}", r.name, r.text)).collect()
}

fn menu_item(win: &go_ui::MainWindow) -> Option<bool> {
    let m = win.get_menu();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).find(|e| e.text.as_str() == go_ui::AIDS_USED_MENU).map(|e| e.enabled)
}

pub fn shown_words(win: &go_ui::MainWindow, a: &App) -> String {
    [
        a.window_title(),
        a.seat_label(),
        a.status.clone(),
        a.couch_aids_line(),
        win.get_name_b().to_string(),
        win.get_sub_b().to_string(),
        win.get_name_w().to_string(),
        win.get_sub_w().to_string(),
        win.get_analysis_note().to_string(),
        win.get_status().to_string(),
    ]
    .join(" | ")
}

#[test]
fn the_other_players_aids_stay_hidden_until_after_the_game() {
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
    }
    let out = std::env::var("AIDS_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("go_table_aids"));
    std::fs::create_dir_all(&out).unwrap();
    let (w, hh) = (1400u32, 860u32);
    let sw = go_ui::shot::install(w, hh);
    let (win, st) = go_ui::build();
    win.show().unwrap();
    st.borrow_mut().engine_allowed = false;
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let host = format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    );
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
    assert_eq!(win.get_room_aids_rule(), 1, "the host's room has its aids box (allowed)");
    guest.borrow_mut().room_ready();
    let in_game = || st.borrow().net_in_game() && guest.borrow().net_in_game();
    pump(5, "the guest's Start at the host", &|| st.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.ready)) || in_game());
    if !in_game() {
        st.borrow_mut().room_ready();
    }
    pump(10, "the game", &in_game);
    let peer = |a: &App| a.net.as_ref().and_then(|n| n.peer_aids.clone());
    pump(5, "both told", &|| peer(&st.borrow()) == Some(vec![]) && peer(&guest.borrow()) == Some(vec![]));
    assert!(st.borrow().aid_ids().is_empty() && guest.borrow().aid_ids().is_empty());
    guest.borrow_mut().aids.own = true;
    pump(5, "Bo's aids told", &|| peer(&st.borrow()) == Some(vec!["own".to_string()]));
    go_ui::refresh(&win, &st);
    assert!(badges(&win).is_empty() && strip(&win).is_empty(), "no dot, no aids line: {:?} {:?}", badges(&win), strip(&win));
    let words = shown_words(&win, &st.borrow());
    assert!(!words.contains("territory") && !words.to_lowercase().contains("aid"), "Ann's window: {words}");
    assert!(!st.borrow().aids_used_ready(), "nothing to look at before the end");
    assert_eq!(menu_item(&win), Some(false), "the menu's \"Aids used\" is greyed during the game");
    assert_eq!(st.borrow().aids_used_rows(), vec![go_ui::table_aids::NOT_YET.to_string()]);
    go_ui::shot::render_png(&sw, w, hh, &out.join("go_host_sees_nothing_of_bo_territory.png").to_string_lossy()).unwrap();
    go_ui::refresh(&win, &guest);
    assert!(win.get_aid_own() && badges(&win).is_empty() && strip(&win).is_empty());
    go_ui::refresh(&win, &st);
    for (k, (x, y)) in [(2, 2), (4, 4)].into_iter().enumerate() {
        let side = if st.borrow().net.as_ref().and_then(|n| n.colour) == Some(st.borrow().next_player()) { &st } else { &guest };
        let ok = side.borrow_mut().play_at(x, y);
        assert!(ok, "move {}: {:?} {:?}", k + 1, side.borrow().status, side.borrow().net.as_ref().map(|n| (n.colour, n.tip, n.ply)));
        let d = |a: &App| a.game.tree.depth(a.game.current).unwrap_or(0);
        pump(5, "the move on both boards", &|| d(&st.borrow()) == k as i32 + 1 && d(&guest.borrow()) == k as i32 + 1);
    }
    st.borrow_mut().set_aids_rule(true);
    pump(5, "Bo's aids off", &|| guest.borrow().aids_ruled_off() && !guest.borrow().aids.own && peer(&st.borrow()) == Some(vec![]));
    go_ui::refresh(&win, &st);
    assert_eq!(strip(&win), vec!["Host: aids off for everyone".to_string()], "the table rule is the one line");
    assert!(badges(&win).is_empty());
    go_ui::refresh(&win, &guest);
    assert!(win.get_aids_ruled_off(), "Bo's boxes are greyed");
    go_ui::shot::render_png(&sw, w, hh, &out.join("go_guest_aids_off_by_host.png").to_string_lossy()).unwrap();
    let sgf = st.borrow_mut().save_sgf_text().unwrap();
    std::fs::write(out.join("go_saved_game.sgf"), &sgf).unwrap();
    assert!(sgf.contains("Aids used: Ann: no aids; Bo: territory"), "{sgf}");
    assert!(sgf.contains("Bo had territory on from move 1 to move 3"), "{sgf}");
    assert!(sgf.contains("The host turned aids off for everyone at move 3"), "{sgf}");
    assert!(sgf.contains("Played with territory on."), "{sgf}");
    st.borrow_mut().set_aids_rule(false);
    pump(5, "allowed again", &|| !guest.borrow().aids_ruled_off() && guest.borrow().aids.own);
    assert!(!st.borrow().aids_used_ready());

    guest.borrow_mut().resign_now();
    pump(10, "the end on both", &|| st.borrow().net_game_over() && guest.borrow().net_game_over());
    for (who, a) in [("Ann", &st), ("Bo", &guest)] {
        let a = a.borrow();
        assert!(a.aids_used_ready(), "{who}");
        let rows = a.aids_used_rows();
        assert!(rows.iter().any(|r| r.starts_with("Bo: territory ")), "{who}: {rows:?}");
        assert!(!rows.iter().any(|r| r.starts_with("Ann:")), "{who}: Ann used none: {rows:?}");
        assert!(rows.contains(&"Bo had territory on from move 1 to move 3.".to_string()), "{who}: {rows:?}");
        assert!(rows.contains(&"The host turned aids off for everyone at move 3.".to_string()), "{who}: {rows:?}");
    }
    go_ui::refresh(&win, &st);
    let words = shown_words(&win, &st.borrow());
    assert!(!words.contains("territory"), "{words}");
    assert!(badges(&win).is_empty());
    assert_eq!(menu_item(&win), Some(true), "the menu's \"Aids used\" is on now");
    win.invoke_menu_activated(go_ui::C_AIDS_USED as i32);
    go_ui::refresh(&win, &st);
    let f = st.borrow().form.clone().expect("the Aids used form");
    assert_eq!(f.title, "Aids used");
    assert!(f.rows.iter().any(|r| r.label.starts_with("Bo: territory ")), "{:?}", f.rows.iter().map(|r| r.label.clone()).collect::<Vec<_>>());
    go_ui::shot::render_png(&sw, w, hh, &out.join("go_aids_used_after_the_game.png").to_string_lossy()).unwrap();
    st.borrow_mut().close_form();
    st.borrow_mut().open_form(go_ui::forms::FormId::Report);
    assert!(st.borrow().form.as_ref().unwrap().rows.iter().any(|r| r.key == "aids"), "the game report's button");
    st.borrow_mut().close_form();

    guest.borrow_mut().aids.own = true;
    guest.borrow_mut().step();
    st.borrow_mut().net_new_game_settings("7", 7.5, 0, "japanese").unwrap();
    pump(10, "the next game", &|| !st.borrow().net_game_over() && !guest.borrow().net_game_over() && st.borrow().game.tree.depth(st.borrow().game.current).unwrap_or(9) == 0 && guest.borrow().game.tree.depth(guest.borrow().game.current).unwrap_or(9) == 0 && !guest.borrow().aids.own);
    for (who, a) in [("Ann", &st), ("Bo", &guest)] {
        let a = a.borrow();
        assert!(a.aid_ids().is_empty() && !a.panel_aid, "{who}: every aid off at the start");
        assert!(a.aids_used_rows().iter().any(|r| r.starts_with("Bo: territory ")), "{who}: the last game's record");
    }
}
