// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use kramnik::{Color, Mode};
use kramnik::together::StartAction;
use kramnik_ui::App;
use iq_sgwplay::seats::Plan;

type A = Rc<RefCell<App>>;

fn app() -> A {
    static HOME: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    HOME.get_or_init(|| {
        let h = common::temp_dir("watch_home");
        unsafe { iq_common::test_support::isolate_home(&h) };
    });
    let a = Rc::new(RefCell::new(App::new()));
    a.borrow_mut().set_data_dir(&common::temp_dir("watch"));
    a
}

fn pump(apps: &[&A], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for a in apps {
            a.borrow_mut().pump();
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
    let role = iq_sgwplay::local::child_role_with(&get, 47810);
    let (room, watch) = (iq_sgwplay::local::added_in_room_with(&get), iq_sgwplay::local::watch_copy_with(&get));
    assert!(a.borrow_mut().start_added_role_watch(role, room, watch));
    a
}

fn plies(a: &A) -> usize {
    a.borrow().game.history.len()
}

fn room_rows(a: &A) -> Vec<(String, String)> {
    a.borrow().room_view().map(|v| v.rows.iter().map(|r| (r.seat.clone(), r.who.clone())).collect()).unwrap_or_default()
}

fn in_game(a: &A) -> bool {
    let a = a.borrow();
    a.game.mode == Mode::Net && a.net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
}

fn play(a: &A, san: &str) -> bool {
    let m = a.borrow().game.move_from_san(san);
    match m {
        Some(m) => {
            let before = plies(a);
            a.borrow_mut().play(m);
            plies(a) > before
        }
        None => false,
    }
}

#[test]
fn two_play_three_watch_and_a_watcher_cannot_play() {
    let port = free_port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"kramnikchess","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[],"watchers":[{{"index":-1,"kind":"watch","device":"","screen":0,"name":"Dee"}}],"watch":1}}"#
    ));
    assert!(ann.borrow().in_room(), "the waiting room");
    let dee_env = ann.borrow().added_envs.first().cloned().expect("the host's watching row gets a window");
    let bo = app();
    plan(&bo, &format!(
        r#"{{"game":"kramnikchess","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[{{"index":-1,"kind":"here","device":"","screen":0,"name":"Eve","colour":"green"}}]}}"#
    ));
    assert!(pump(&[&ann, &bo], 10.0, || room_rows(&ann).get(1).is_some_and(|r| r.1 == "Bo")), "Bo takes the free seat: {:?}", room_rows(&ann));
    let eve_env = bo.borrow().added_envs.first().cloned().expect("Eve's window");
    let eve = copy_of(&eve_env);
    assert!(pump(&[&ann, &bo, &eve], 10.0, || ann.borrow().watcher_names().len() == 1));
    let dee = copy_of(&dee_env);
    assert!(pump(&[&ann, &bo, &eve, &dee], 10.0, || ann.borrow().watcher_names().len() == 2));
    let cy = app();
    plan(&cy, &format!(r#"{{"game":"kramnikchess","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Cy","colour":"","extra":[],"watch_only":true}}"#));
    let all = [&ann, &bo, &eve, &dee, &cy];
    let watchers = [&eve, &dee, &cy];
    assert!(
        pump(&all, 15.0, || room_rows(&ann).len() == 5 && watchers.iter().all(|w| w.borrow().watching() && room_rows(w).len() == 5)),
        "three watch: host {:?}, Eve {:?}",
        room_rows(&ann),
        room_rows(&eve)
    );
    let r = room_rows(&ann);
    assert_eq!(r[2..].iter().map(|x| (x.0.as_str(), x.1.as_str())).collect::<Vec<_>>(), [("Watching", "Eve"), ("Watching", "Dee"), ("Watching", "Cy")]);
    assert!(ann.borrow().room_view().unwrap().status.ends_with("3 watching."));
    assert!(pump(&all, 5.0, || room_rows(&bo).len() == 5), "Bo's list too: {:?}", room_rows(&bo));
    let ev = eve.borrow().room_view().unwrap();
    assert_eq!((ev.title.as_str(), ev.start_text.as_str()), ("Kramnik Chess: watching Ann's table", ""));
    assert!(ev.rows.iter().any(|r| r.who == "Eve (you)"));
    assert!(ev.settings.contains("Ann plays White"), "{}", ev.settings);
    assert_eq!(eve.borrow().window_title(), "Kramnik Chess: Eve (watching)");
    eve.borrow_mut().room_ready();
    ann.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    assert!(pump(&all, 10.0, || in_game(&ann) && in_game(&bo) && watchers.iter().all(|w| in_game(w))), "the game is on for everyone");
    assert!(ann.borrow().window_title().ends_with("(3 watching)"), "{}", ann.borrow().window_title());
    assert_eq!(ann.borrow().game.human, Color::W);
    assert!(play(&ann, "e4"));
    assert!(pump(&all, 5.0, || plies(&bo) == 1));
    assert!(play(&bo, "e5"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| plies(a) == 2)), "{:?}", all.iter().map(|a| plies(a)).collect::<Vec<_>>());
    assert_eq!(cy.borrow().clock.sides, ann.borrow().clock.sides);
    assert!(!play(&cy, "Nf3"));
    assert_eq!(cy.borrow().note, kramnik_ui::watch::NO_MOVE);
    cy.borrow_mut().click_square(12);
    cy.borrow_mut().resign();
    cy.borrow_mut().offer_draw();
    pump(&all, 0.5, || false);
    assert!(all.iter().all(|a| plies(a) == 2) && ann.borrow().game.over.is_none() && ann.borrow().offer.is_none());
    dee.borrow_mut().leave_network();
    assert!(pump(&all, 5.0, || ann.borrow().watcher_names() == ["Eve", "Cy"] && bo.borrow().watcher_names().len() == 2), "{:?}", ann.borrow().watcher_names());
    assert!(in_game(&ann) && in_game(&bo));
    assert!(play(&ann, "Nf3"));
    assert!(pump(&all, 5.0, || [&ann, &bo, &eve, &cy].iter().all(|a| plies(a) == 3)));
    bo.borrow_mut().resign();
    assert!(pump(&all, 5.0, || [&eve, &cy].iter().all(|a| matches!(a.borrow().game.over, Some(kramnik::Over::Resign { winner: Color::W })))));
    for a in all {
        a.borrow_mut().leave_quietly();
    }
}

#[test]
fn a_watcher_takes_the_seat_a_player_left_before_the_start() {
    let port = free_port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"kramnikchess","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    ));
    let bo = app();
    plan(&bo, &format!(r#"{{"game":"kramnikchess","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#));
    assert!(pump(&[&ann, &bo], 10.0, || room_rows(&ann).get(1).is_some_and(|r| r.1 == "Bo")));
    let cy = app();
    plan(&cy, &format!(r#"{{"game":"kramnikchess","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Cy","colour":"green","extra":[]}}"#));
    assert!(pump(&[&ann, &bo, &cy], 10.0, || cy.borrow().watching() && room_rows(&cy).len() == 3), "{:?}", room_rows(&cy));
    bo.borrow_mut().room_leave();
    assert!(
        pump(&[&ann, &cy], 10.0, || !cy.borrow().watching() && room_rows(&ann).get(1).is_some_and(|r| r.1 == "Cy") && room_rows(&cy).get(1).is_some_and(|r| r.1 == "Cy (you)")),
        "Cy plays: host {:?}, Cy {:?}",
        room_rows(&ann),
        room_rows(&cy)
    );
    ann.borrow_mut().room_ready();
    cy.borrow_mut().room_ready();
    assert!(pump(&[&ann, &cy], 10.0, || in_game(&ann) && in_game(&cy) && cy.borrow().game.human == Color::B));
    assert!(play(&ann, "d4"));
    assert!(pump(&[&ann, &cy], 5.0, || plies(&cy) == 1));
    for a in [&ann, &bo, &cy] {
        a.borrow_mut().leave_quietly();
    }
}

#[test]
fn watchers_aids_are_told_to_nobody_until_after_the_game() {
    let port = free_port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"kramnikchess","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    ));
    let bo = app();
    plan(&bo, &format!(r#"{{"game":"kramnikchess","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#));
    assert!(pump(&[&ann, &bo], 10.0, || room_rows(&ann).get(1).is_some_and(|r| r.1 == "Bo")));
    let cy = app();
    plan(&cy, &format!(r#"{{"game":"kramnikchess","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Cy","colour":"","extra":[],"watch_only":true}}"#));
    let all = [&ann, &bo, &cy];
    assert!(pump(&all, 10.0, || cy.borrow().watching() && ann.borrow().watcher_names() == ["Cy"]));
    ann.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    assert!(pump(&all, 10.0, || all.iter().all(|a| in_game(a))), "the game is on for everyone");
    ann.borrow_mut().set_aid("eval", true);
    cy.borrow_mut().set_aid("threat", true);
    let waids = |a: &A| a.borrow().net.as_ref().map(|n| n.watch.aids.iter().map(|w| (w.1.clone(), w.2.clone())).collect::<Vec<_>>()).unwrap_or_default();
    let cy_has = |a: &A| waids(a).iter().any(|(n, ids)| n == "Cy" && ids.iter().any(|i| i == "threat"));
    assert!(
        pump(&all, 10.0, || {
            bo.borrow().net.as_ref().and_then(|n| n.peer_aids.clone()).is_some_and(|v| v.iter().any(|i| i == "eval"))
                && cy_has(&ann)
                && cy_has(&bo)
                && cy.borrow().net.as_ref().is_some_and(|n| n.watch.players[0].2.iter().any(|i| i == "eval"))
        }),
        "the aids reach every window (for the record): Ann {:?}, Bo {:?}",
        waids(&ann),
        waids(&bo)
    );
    for (who, a, not) in [("Ann", &ann, "threat"), ("Bo", &bo, "evaluation"), ("Cy", &cy, "evaluation")] {
        let a = a.borrow();
        let b = a.shown_aid_board();
        assert!(b.badges(a.shown_aid_viewer()).is_empty() && b.strip(a.shown_aid_viewer()).is_empty(), "{who}");
        let line = a.aids_line();
        assert!(line.starts_with("Your aids (only you see them): ") && !line.contains(not), "{who}: {line}");
        assert!(!a.window_title().contains(not) && !a.note.contains(not), "{who}");
        assert!(!a.aids_used_ready(), "{who}: nothing to look at yet");
    }
    assert!(play(&ann, "e4"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| plies(a) == 1)));
    assert!(play(&bo, "e5"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| plies(a) == 2)));
    ann.borrow_mut().set_aids_rule(true);
    assert!(pump(&all, 5.0, || cy.borrow().aids_ruled_off() && cy.borrow().my_aid_ids().is_empty()), "Cy's aids off");
    cy.borrow_mut().set_aid("threat", true);
    assert!(!cy.borrow().aid("threat"), "the host's rule keeps a watcher's aids off");
    ann.borrow_mut().set_aids_rule(false);
    assert!(pump(&all, 5.0, || !cy.borrow().aids_ruled_off()));
    bo.borrow_mut().resign();
    assert!(pump(&all, 5.0, || all.iter().all(|a| a.borrow().game.over.is_some())), "the end everywhere");
    pump(&all, 0.3, || false);
    for (who, a) in [("Ann", &ann), ("Bo", &bo), ("Cy", &cy)] {
        let a = a.borrow();
        assert!(a.aids_used_ready(), "{who}");
        let rows = a.aids_used_rows();
        assert!(rows.iter().any(|r| r.starts_with("Ann: ") && r.contains("evaluation")), "{who}: {rows:?}");
        assert!(!rows.iter().any(|r| r.contains("Cy") || r.contains("watching") || r.contains("threat")), "{who}: a watcher's aids listed: {rows:?}");
    }
    let used = ann.borrow().aids_used().unwrap();
    assert!(!used.summary.iter().chain(used.timeline.iter()).any(|l| l.contains("Cy")), "{used:?}");
    for a in all {
        a.borrow_mut().leave_quietly();
    }
}
