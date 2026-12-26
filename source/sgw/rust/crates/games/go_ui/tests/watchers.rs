// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::together_ui::StartAction;
use go_ui::App;
use iq_sgwplay::seats::Plan;

type A = Rc<RefCell<App>>;

fn app() -> A {
    static HOME: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    HOME.get_or_init(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
    });
    let a = Rc::new(RefCell::new(App::new()));
    a.borrow_mut().engine_allowed = false;
    a
}

fn pump(apps: &[&A], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for a in apps {
            a.borrow_mut().step();
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    until()
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn plan(a: &A, json: &str) {
    a.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(json).unwrap()));
}

fn copy_of(env: &[(String, String)]) -> A {
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let a = app();
    let role = iq_sgwplay::local::child_role_with(&get, 47830);
    let (room, watch) = (iq_sgwplay::local::added_in_room_with(&get), iq_sgwplay::local::watch_copy_with(&get));
    assert!(a.borrow_mut().start_added_role_watch(role, room, watch));
    a
}

fn moves(a: &A) -> usize {
    let a = a.borrow();
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

fn room_rows(a: &A) -> Vec<(String, String)> {
    a.borrow().room_view().map(|v| v.rows.iter().map(|r| (r.seat.clone(), r.who.clone())).collect()).unwrap_or_default()
}

#[test]
fn two_play_three_watch_and_a_watcher_cannot_play() {
    let port = free_port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[],"watchers":[{{"index":-1,"kind":"watch","device":"","screen":0,"name":"Dee"}}],"watch":1}}"#
    ));
    assert!(ann.borrow().room.is_some(), "the waiting room");
    let dee_env = ann.borrow().added_envs.first().cloned().expect("the host's watching row gets a window");
    assert!(iq_sgwplay::local::watch_copy_with(&|k: &str| dee_env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone())));

    let bo = app();
    plan(&bo, &format!(
        r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[{{"index":-1,"kind":"here","device":"","screen":0,"name":"Eve","colour":"green"}}]}}"#
    ));
    assert!(pump(&[&ann, &bo], 10.0, || ann.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.name == "Bo"))), "Bo takes the free seat");
    let eve_env = bo.borrow().added_envs.first().cloned().expect("Eve's window");
    let eve = copy_of(&eve_env);
    assert!(pump(&[&ann, &bo, &eve], 10.0, || ann.borrow().watcher_names().len() == 1));
    let dee = copy_of(&dee_env);
    assert!(pump(&[&ann, &bo, &eve, &dee], 10.0, || ann.borrow().watcher_names().len() == 2));
    let cy = app();
    plan(&cy, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Cy","colour":"","extra":[],"watch_only":true}}"#));
    let all = [&ann, &bo, &eve, &dee, &cy];
    let watchers = [&eve, &dee, &cy];
    assert!(
        pump(&all, 15.0, || ann.borrow().room.as_ref().is_some_and(|r| r.watchers.len() == 3) && watchers.iter().all(|w| w.borrow().watching() && room_rows(w).len() == 5)),
        "three watch: host {:?}, Eve {:?}",
        room_rows(&ann),
        room_rows(&eve)
    );
    let r = room_rows(&ann);
    assert_eq!((r[0].1.as_str(), r[1].1.as_str()), ("Ann (you, the host)", "Bo"));
    let w: Vec<&str> = r[2..].iter().map(|x| x.1.as_str()).collect();
    assert_eq!(r[2..].iter().filter(|x| x.0 == "Watching").count(), 3);
    assert_eq!(w, ["Eve", "Dee", "Cy"], "Eve came first (the seats were taken), then Dee and Cy");
    let hv = ann.borrow().room_view().unwrap();
    assert!(hv.status.ends_with("3 watching."), "{}", hv.status);
    assert!(pump(&all, 5.0, || room_rows(&bo).len() == 5), "Bo's list has the watchers too: {:?}", room_rows(&bo));
    let ev = eve.borrow().room_view().unwrap();
    assert_eq!((ev.title.as_str(), ev.start_text.as_str(), ev.can_start), ("Go: watching Ann's table", "", false));
    assert!(ev.leave_text.starts_with("Stop watching"), "{}", ev.leave_text);
    assert!(ev.rows.iter().any(|r| r.who == "Eve (you)"));
    assert_eq!(eve.borrow().window_title(), "Go: Eve (watching)");
    eve.borrow_mut().room_ready();
    pump(&all, 0.3, || false);
    assert!(!ann.borrow().room.as_ref().unwrap().who[1].as_ref().unwrap().ready);

    ann.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    assert!(
        pump(&all, 10.0, || ann.borrow().net_in_game() && bo.borrow().net_in_game() && watchers.iter().all(|w| w.borrow().room.is_none() && w.borrow().aid_table())),
        "the game is on for everyone"
    );
    assert!(ann.borrow().window_title().ends_with("(3 watching)"), "{}", ann.borrow().window_title());
    let clock = |a: &A| go_ui::net::TableSettings::from_cfg(a.borrow().clock_cfg()).text();
    assert!(pump(&all, 5.0, || watchers.iter().all(|w| clock(w) == clock(&ann))), "{} / {}", clock(&ann), clock(&cy));
    let black_is_ann = ann.borrow().net.as_ref().and_then(|n| n.colour) == Some(go::sgf::Colour::B);
    let (b, w) = if black_is_ann { (&ann, &bo) } else { (&bo, &ann) };
    assert!(b.borrow_mut().play_at(3, 3));
    assert!(pump(&all, 5.0, || moves(w) == 1));
    assert!(w.borrow_mut().play_at(4, 4));
    assert!(pump(&all, 5.0, || all.iter().all(|a| moves(a) == 2)), "every board: {:?}", all.iter().map(|a| moves(a)).collect::<Vec<_>>());
    assert!(!cy.borrow_mut().play_at(2, 2));
    assert!(cy.borrow().status.contains("You are watching"), "{}", cy.borrow().status);
    cy.borrow_mut().resign_now();
    cy.borrow_mut().toggle_clock_pause();
    pump(&all, 0.5, || false);
    assert!(all.iter().all(|a| moves(a) == 2) && ann.borrow().end_result().is_none() && !ann.borrow().timer.paused);
    dee.borrow_mut().net_leave();
    assert!(pump(&all, 5.0, || ann.borrow().watcher_names() == ["Eve", "Cy"]), "{:?}", ann.borrow().watcher_names());
    assert!(ann.borrow().net_in_game() && bo.borrow().net_in_game());
    assert!(pump(&all, 5.0, || bo.borrow().watcher_names().len() == 2), "Bo hears it too");
    assert!(b.borrow_mut().play_at(2, 5));
    assert!(pump(&all, 5.0, || [&ann, &bo, &eve, &cy].iter().all(|a| moves(a) == 3)));
    assert_eq!(moves(&dee), 2, "Dee left at move 2");
    let fay = app();
    plan(&fay, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Fay","colour":"","extra":[],"watch_only":true}}"#));
    assert!(pump(&[&ann, &bo, &eve, &cy, &fay], 5.0, || moves(&fay) == 3 && fay.borrow().room.is_none()), "Fay: {} moves", moves(&fay));
    w.borrow_mut().resign_now();
    assert!(pump(&all, 5.0, || [&eve, &cy].iter().all(|a| a.borrow().end_result().is_some_and(|r| r.ends_with("+R")))), "{:?}", cy.borrow().end_result());
    for a in all.iter().chain([&&fay]) {
        a.borrow_mut().net_leave();
    }
}

#[test]
fn a_watcher_takes_the_seat_a_player_left_before_the_start() {
    let port = free_port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    ));
    let bo = app();
    plan(&bo, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#));
    assert!(pump(&[&ann, &bo], 10.0, || ann.borrow().room.as_ref().is_some_and(|r| r.who[1].is_some())));
    let cy = app();
    plan(&cy, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Cy","colour":"green","extra":[]}}"#));
    assert!(pump(&[&ann, &bo, &cy], 10.0, || cy.borrow().watching() && room_rows(&cy).len() == 3), "{:?}", room_rows(&cy));
    assert!(cy.borrow().status.contains("seats are taken"), "{}", cy.borrow().status);
    bo.borrow_mut().room_leave();
    assert!(
        pump(&[&ann, &cy], 10.0, || !cy.borrow().watching() && cy.borrow().room.as_ref().is_some_and(|r| r.me == Some(1)) && ann.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.name == "Cy"))),
        "Cy plays: host {:?}, Cy {:?}",
        room_rows(&ann),
        room_rows(&cy)
    );
    assert!(ann.borrow().room.as_ref().unwrap().watchers.is_empty());
    ann.borrow_mut().room_ready();
    cy.borrow_mut().room_ready();
    assert!(pump(&[&ann, &cy], 10.0, || ann.borrow().net_in_game() && cy.borrow().net_in_game()));
    for a in [&ann, &bo, &cy] {
        a.borrow_mut().net_leave();
    }
}

#[test]
fn watchers_aids_are_told_to_nobody_until_after_the_game() {
    let port = free_port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    ));
    let bo = app();
    plan(&bo, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#));
    assert!(pump(&[&ann, &bo], 10.0, || ann.borrow().room.as_ref().is_some_and(|r| r.who[1].is_some())));
    let cy = app();
    plan(&cy, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Cy","colour":"","extra":[],"watch_only":true}}"#));
    let all = [&ann, &bo, &cy];
    assert!(pump(&all, 10.0, || cy.borrow().watching() && ann.borrow().watcher_names() == ["Cy"]));
    ann.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    assert!(pump(&all, 10.0, || ann.borrow().net_in_game() && bo.borrow().net_in_game() && cy.borrow().room.is_none() && cy.borrow().aid_table()));
    for a in all {
        assert!(a.borrow().aid_ids().is_empty(), "every aid off at the start");
    }
    ann.borrow_mut().aids.top = true;
    cy.borrow_mut().aids.policy = true;
    let watcher_aids = |a: &A| a.borrow().net.as_ref().map(|n| n.watch.aids.iter().map(|w| (w.1.clone(), w.2.clone())).collect::<Vec<_>>()).unwrap_or_default();
    let cy_policy = vec![("Cy".to_string(), vec!["policy".to_string()])];
    assert!(
        pump(&all, 10.0, || bo.borrow().net.as_ref().and_then(|n| n.peer_aids.clone()) == Some(vec!["top".to_string()]) && watcher_aids(&ann) == cy_policy && watcher_aids(&bo) == cy_policy && cy.borrow().net.as_ref().is_some_and(|n| n.watch.players.iter().any(|p| p.2 == ["top"]))),
        "the aids reach every window (for the record): Bo {:?}, Ann {:?}",
        watcher_aids(&bo),
        watcher_aids(&ann)
    );
    for (who, a) in [("Ann", &ann), ("Bo", &bo), ("Cy", &cy)] {
        let a = a.borrow();
        let b = a.shown_aid_board();
        assert!(b.badges(a.shown_aid_viewer()).is_empty() && b.strip(a.shown_aid_viewer()).is_empty(), "{who}");
        let words = format!("{} | {} | {}", a.window_title(), a.seat_label(), a.status);
        assert!(!words.contains("hints") && !words.contains("policy"), "{who}: {words}");
        assert!(!a.aids_used_ready(), "{who}: nothing to look at yet");
    }
    let black_is_ann = ann.borrow().net.as_ref().and_then(|n| n.colour) == Some(go::sgf::Colour::B);
    let (b, w) = if black_is_ann { (&ann, &bo) } else { (&bo, &ann) };
    assert!(b.borrow_mut().play_at(3, 3));
    assert!(pump(&all, 5.0, || all.iter().all(|a| moves(a) == 1)));
    assert!(w.borrow_mut().play_at(4, 4));
    assert!(pump(&all, 5.0, || all.iter().all(|a| moves(a) == 2)));
    ann.borrow_mut().set_aids_rule(true);
    assert!(pump(&all, 5.0, || cy.borrow().aids_ruled_off() && cy.borrow().aid_ids().is_empty()), "Cy's aids off");
    cy.borrow_mut().aids.policy = true;
    pump(&all, 0.3, || false);
    assert!(cy.borrow().aid_ids().is_empty(), "the host's rule keeps a watcher's aids off");
    ann.borrow_mut().set_aids_rule(false);
    assert!(pump(&all, 5.0, || !cy.borrow().aids_ruled_off()));
    bo.borrow_mut().resign_now();
    assert!(pump(&all, 10.0, || all.iter().all(|a| a.borrow().table_game_over())), "the end everywhere");
    for (who, a) in [("Ann", &ann), ("Bo", &bo), ("Cy", &cy)] {
        let a = a.borrow();
        assert!(a.aids_used_ready(), "{who}");
        let rows = a.aids_used_rows();
        assert!(rows.iter().any(|r| r.starts_with("Ann: hints ")), "{who}: {rows:?}");
        assert!(!rows.iter().any(|r| r.contains("Cy") || r.contains("watching") || r.contains("policy")), "{who}: a watcher's aids listed: {rows:?}");
        assert!(!rows.iter().any(|r| r.starts_with("Bo:")), "{who}: Bo used none: {rows:?}");
    }
    for a in all {
        a.borrow_mut().net_leave();
    }
}

#[test]
fn single_player_aids_unchanged() {
    let a = app();
    a.borrow_mut().aids.top = true;
    a.borrow_mut().step();
    let a = a.borrow();
    assert!(a.aids.top && a.analysis_shown() && !a.panel_is_aid());
    assert!(!a.aids_used_ready() && a.aid_board.seats().is_empty());
}
