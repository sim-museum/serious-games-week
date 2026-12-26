// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iq_sgwplay::seats::Plan;
use kramnik::together::StartAction;
use kramnik::{Color, Mode, Over};
use kramnik_ui::App;

type A = Rc<RefCell<App>>;

fn app() -> A {
    static HOME: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    HOME.get_or_init(|| {
        let h = common::temp_dir("host_watch_home");
        unsafe { iq_common::test_support::isolate_home(&h) };
    });
    let a = Rc::new(RefCell::new(App::new()));
    a.borrow_mut().set_data_dir(&common::temp_dir("host_watch"));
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

fn plan(a: &A, json: &str) {
    a.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(json).unwrap()));
}

fn join(a: &A, port: u16, name: &str, colour: &str, watch: bool) {
    plan(a, &format!(r#"{{"game":"kramnikchess","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"{name}","colour":"{colour}","extra":[],"watch_only":{watch}}}"#));
}

fn plies(a: &A) -> usize {
    a.borrow().game.history.len()
}

fn sans(a: &A) -> Vec<String> {
    a.borrow().game.history.iter().map(|h| h.san.clone()).collect()
}

fn room_rows(a: &A) -> Vec<(String, String)> {
    a.borrow().room_view().map(|v| v.rows.iter().map(|r| (r.seat.clone(), r.who.clone())).collect()).unwrap_or_default()
}

fn in_game(a: &A) -> bool {
    let a = a.borrow();
    a.game.mode == Mode::Net && a.net.as_ref().is_some_and(|n| n.room.is_none()) && a.game.over.is_none()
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

fn chat(a: &A) -> String {
    a.borrow().chat_text()
}

#[test]
fn the_host_only_watches_and_two_network_players_play() {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert!(kramnik::together::rules().host_watch, "chess offers 'I only watch'");
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"kramnikchess","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[],"host_watch":true}}"#
    ));
    assert!(ann.borrow().host_watches() && ann.borrow().watching() && ann.borrow().in_room());
    assert!(room_rows(&ann)[0].1 != "Ann (you, the host)", "{:?}", room_rows(&ann));
    let (bo, cy, dee) = (app(), app(), app());
    join(&bo, port, "Bo", "orange", false);
    assert!(pump(&[&ann, &bo], 10.0, || room_rows(&ann).get(1).is_some_and(|r| r.1 == "Bo")), "{:?}", room_rows(&ann));
    join(&dee, port, "Dee", "", true);
    assert!(pump(&[&ann, &bo, &dee], 10.0, || ann.borrow().watcher_names() == ["Dee"]));
    assert!(ann.borrow().seat_player().is_none(), "Dee only watches");
    join(&cy, port, "Cy", "violet", false);
    let all = [&ann, &bo, &cy, &dee];
    assert!(
        pump(&all, 10.0, || ann.borrow().seat_player().is_some_and(|p| p.1 == "Cy") && room_rows(&cy).len() >= 2 && room_rows(&bo).first().is_some_and(|r| r.1.starts_with("Cy"))),
        "Cy takes the host's seat: host {:?}, Cy {:?}, Bo {:?}",
        room_rows(&ann),
        room_rows(&cy),
        room_rows(&bo)
    );
    assert_eq!(room_rows(&ann)[0].1, "Cy");
    assert!(!cy.borrow().watching(), "Cy plays");
    assert_eq!(ann.borrow().watcher_names(), ["Dee"], "Cy is no watcher");
    ann.borrow_mut().room_ready();
    pump(&all, 0.3, || false);
    assert!(!in_game(&ann));
    bo.borrow_mut().room_ready();
    cy.borrow_mut().room_ready();
    assert!(pump(&all, 10.0, || all.iter().all(|a| in_game(a))), "the game is on for everyone");
    assert_eq!((cy.borrow().game.human, bo.borrow().game.human), (Color::W, Color::B), "Cy has the host's seat (White)");
    assert_eq!(cy.borrow().peer_name(), "Bo");
    assert_eq!(bo.borrow().peer_name(), "Cy");
    assert!(!play(&ann, "e4"));
    assert_eq!(ann.borrow().note, kramnik_ui::watch::NO_MOVE);
    for (i, san) in ["e4", "e5", "Nf3", "Nc6"].iter().enumerate() {
        let mover = if i % 2 == 0 { &cy } else { &bo };
        assert!(play(mover, san), "move {i}: {}", mover.borrow().note);
        assert!(pump(&all, 5.0, || all.iter().all(|a| plies(a) == i + 1)), "move {i}: {:?}", all.iter().map(|a| plies(a)).collect::<Vec<_>>());
    }
    for a in [&bo, &cy, &dee] {
        assert_eq!(sans(a), sans(&ann));
    }
    assert!(cy.borrow_mut().send_chat("Nice move, Bo."));
    assert!(bo.borrow_mut().send_chat("Thanks, Cy."));
    assert!(ann.borrow_mut().send_chat("Well played, both."));
    assert!(dee.borrow_mut().send_chat("Exciting!"));
    assert!(
        pump(&all, 5.0, || all.iter().all(|a| ["Nice move, Bo.", "Thanks, Cy.", "Well played, both.", "Exciting!"].iter().all(|t| chat(a).contains(t)))),
        "Ann: {}\nBo: {}\nCy: {}\nDee: {}",
        chat(&ann),
        chat(&bo),
        chat(&cy),
        chat(&dee)
    );
    for a in all {
        assert_eq!(chat(a).matches("Nice move, Bo.").count(), 1, "said once: {}", chat(a));
    }
    cy.borrow_mut().offer_draw();
    assert!(pump(&all, 5.0, || bo.borrow().offer.is_some()));
    assert!(ann.borrow().offer.is_none(), "the host answers nothing");
    bo.borrow_mut().decline_draw();
    assert!(pump(&all, 5.0, || cy.borrow().note.contains("declines")));
    assert!(play(&cy, "Bb5"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| plies(a) == 5)));
    cy.borrow_mut().resign();
    assert!(
        pump(&all, 5.0, || all.iter().all(|a| matches!(a.borrow().game.over, Some(Over::Resign { winner: Color::B })))),
        "{:?}",
        all.iter().map(|a| format!("{:?}", a.borrow().game.over)).collect::<Vec<_>>()
    );
    ann.borrow_mut().net_new_game();
    assert!(pump(&all, 5.0, || [&ann, &bo, &cy].iter().all(|a| in_game(a) && plies(a) == 0)));
    assert_eq!((cy.borrow().game.human, bo.borrow().game.human), (Color::B, Color::W));
    assert!(play(&bo, "d4"));
    assert!(pump(&all, 5.0, || [&ann, &bo, &cy].iter().all(|a| plies(a) == 1)));
    bo.borrow_mut().leave_network();
    assert!(
        pump(&[&ann, &cy, &dee], 5.0, || [&ann, &cy].iter().all(|a| matches!(a.borrow().game.over, Some(Over::Resign { winner: Color::B })))),
        "{:?}",
        [&ann, &cy].iter().map(|a| format!("{:?}", a.borrow().game.over)).collect::<Vec<_>>()
    );
    for a in [&ann, &cy, &dee] {
        a.borrow_mut().leave_quietly();
    }
}

#[test]
fn the_host_sends_a_watcher_and_a_player_away_from_the_room() {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"kramnikchess","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    ));
    let (bo, dee) = (app(), app());
    join(&bo, port, "Bo", "orange", false);
    assert!(pump(&[&ann, &bo], 10.0, || room_rows(&ann).get(1).is_some_and(|r| r.1 == "Bo")));
    join(&dee, port, "Dee", "", true);
    assert!(pump(&[&ann, &bo, &dee], 10.0, || ann.borrow().watcher_names() == ["Dee"]));
    let kicks: Vec<bool> = ann.borrow().room_view().unwrap().rows.iter().map(|r| r.kick).collect();
    assert_eq!(kicks, vec![false, true, true], "Bo and Dee may be sent away, not the host");
    assert!(bo.borrow().room_view().unwrap().rows.iter().all(|r| !r.kick), "a guest sends nobody away");
    assert!(ann.borrow_mut().room_kick(2));
    assert!(
        pump(&[&ann, &bo, &dee], 5.0, || ann.borrow().watcher_names().is_empty() && (dee.borrow().net.is_none() || dee.borrow().note.contains("sent you away"))),
        "{:?} / {}",
        ann.borrow().watcher_names(),
        dee.borrow().note
    );
    assert!(ann.borrow_mut().room_kick(1));
    assert!(room_rows(&ann)[1].1 != "Bo", "{:?}", room_rows(&ann));
    assert!(pump(&[&ann, &bo], 5.0, || bo.borrow().net.as_ref().is_none_or(|n| n.room.as_ref().is_some_and(|r| r.note.contains("sent you away")))));
    assert!(!ann.borrow_mut().room_kick(1), "nobody left to send away");
    for a in [&ann, &bo, &dee] {
        a.borrow_mut().leave_quietly();
    }
}
