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
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    });
    let a = Rc::new(RefCell::new(App::new()));
    a.borrow_mut().engine_allowed = false;
    a.borrow_mut().lan_browser = false;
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

fn moves(a: &A) -> usize {
    let a = a.borrow();
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

fn chat(a: &A) -> Vec<String> {
    a.borrow().chat.log.lines().cloned().collect()
}

fn multiplayer(a: &A, way: &str, name: &str) {
    let mut g = a.borrow_mut();
    g.open_lobby(None);
    let l = g.lobby.as_mut().unwrap();
    assert!(l.choosing(), "Multiplayer asks Host or Join first");
    l.choose(way);
    l.set_row_name(0, name);
    assert!(l.next(), "{:?}", l.trouble);
}

#[test]
fn a_join_where_nothing_listens_stays_on_the_join_screen() {
    let port = free_port();
    let bo = app();
    plan(&bo, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#));
    {
        let b = bo.borrow();
        assert!(b.net.is_none() && b.room.is_none(), "no table");
        let l = b.lobby.as_ref().expect("the join screen again");
        let v = l.view();
        assert!(v.join && v.ok_text == "Join" && v.ok_enabled, "{v:?}");
        assert_eq!(v.address, format!("127.0.0.1:{port}"));
        assert!(v.trouble.starts_with(&format!("Could not join 127.0.0.1:{port}: the host has not opened the lobby (or nothing is listening). Ask the host to press Open lobby.")), "{}", v.trouble);
    }
    let ann = app();
    multiplayer(&ann, "host", "Ann");
    {
        let mut a = ann.borrow_mut();
        let l = a.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        let v = l.view();
        assert_eq!((v.ok_text.as_str(), v.tell.as_str()), ("Open the lobby", iq_sgwplay::lobby::OPEN_FIRST), "no address before the lobby is open");
        assert!(!v.tell.contains("127.0.0.1") && !v.addresses.is_empty());
    }
    bo.borrow_mut().close_lobby();
    multiplayer(&bo, "join", "Bo");
    bo.borrow_mut().lobby.as_mut().unwrap().set_address(&format!("127.0.0.1:{port}"));
    bo.borrow_mut().lobby_finish();
    {
        let b = bo.borrow();
        let l = b.lobby.as_ref().expect("still the join screen");
        assert!(l.join_error().starts_with("Could not join"), "{}", l.join_error());
        assert!(b.net.is_none(), "no game: not even a local one");
    }
    ann.borrow_mut().lobby_finish();
    assert!(ann.borrow().lobby.is_none() && ann.borrow().room.is_some(), "the host's waiting room");
    let rv = ann.borrow().room_view().unwrap();
    assert!(rv.head.starts_with(&format!("Hosting on port {port}")), "{}", rv.head);
    bo.borrow_mut().lobby_finish();
    assert!(bo.borrow().lobby.is_none(), "{:?}", bo.borrow().lobby.as_ref().map(|l| l.join_error().to_string()));
    assert!(pump(&[&ann, &bo], 10.0, || ann.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.name == "Bo"))), "Bo is in Ann's waiting room");
    ann.borrow_mut().net_leave();
    bo.borrow_mut().net_leave();
}

#[test]
fn host_guest_and_watcher_chat_before_and_during_the_game() {
    let port = free_port();
    let ann = app();
    plan(&ann, &format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[],"watch":1}}"#
    ));
    let bo = app();
    plan(&bo, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#));
    assert!(pump(&[&ann, &bo], 10.0, || ann.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.name == "Bo"))));
    let cy = app();
    plan(&cy, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Cy","colour":"","extra":[],"watch_only":true}}"#));
    let all = [&ann, &bo, &cy];
    assert!(pump(&all, 10.0, || ann.borrow().watcher_names().len() == 1 && cy.borrow().watching()));
    assert!(all.iter().all(|a| a.borrow().chat_shown()), "the chat beside the waiting room");
    assert!(ann.borrow().chat_option_shown() && !bo.borrow().chat_option_shown(), "only the host has Watchers may chat");
    assert!(ann.borrow_mut().chat_send("Hello, I host"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).len() == 1)));
    assert!(bo.borrow_mut().chat_send("  Hi Ann  "));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).len() == 2)), "{:?} {:?} {:?}", chat(&ann), chat(&bo), chat(&cy));
    assert!(cy.borrow_mut().chat_send("May I watch?"));
    let want = ["Ann: Hello, I host", "Bo: Hi Ann", "Cy: May I watch?"];
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).len() == 3)), "{:?} {:?} {:?}", chat(&ann), chat(&bo), chat(&cy));
    for a in all {
        assert_eq!(chat(a), want, "everyone has the same lines in the same order");
    }
    assert!(!ann.borrow_mut().chat_send("   "), "nothing to send");

    ann.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    assert!(pump(&all, 10.0, || ann.borrow().net_in_game() && bo.borrow().net_in_game() && cy.borrow().room.is_none()), "the game is on");
    assert!(!ann.borrow().chat_shown() && ann.borrow().chat_dock(), "in the game the chat is in the column");
    ann.borrow_mut().chat_toggle();
    assert!(ann.borrow().chat_dock() && ann.borrow().chat.focus_req == 1, "Enter gives the field the keys");
    let black_is_ann = ann.borrow().net.as_ref().and_then(|n| n.colour) == Some(go::sgf::Colour::B);
    let (b, w) = if black_is_ann { (&ann, &bo) } else { (&bo, &ann) };
    assert!(b.borrow_mut().play_at(3, 3));
    assert!(pump(&all, 5.0, || all.iter().all(|a| moves(a) == 1)));
    let clock_before = (ann.borrow().timer.paused, go_ui::net::TableSettings::from_cfg(ann.borrow().clock_cfg()).text());
    assert!(w.borrow_mut().chat_send("Good move"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).len() == 4)));
    assert!(cy.borrow_mut().chat_send("Nice"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).len() == 5)), "{:?}", chat(&cy));
    assert!(all.iter().all(|a| moves(a) == 1), "a chat line is no move");
    assert_eq!((ann.borrow().timer.paused, go_ui::net::TableSettings::from_cfg(ann.borrow().clock_cfg()).text()), clock_before);
    assert!(w.borrow_mut().play_at(4, 4), "the player to move still plays");
    assert!(pump(&all, 5.0, || all.iter().all(|a| moves(a) == 2)));

    ann.borrow_mut().chat_toggle_watchers();
    assert!(pump(&all, 6.0, || !cy.borrow().chat_can_write()), "the watcher hears the host's rule");
    assert_eq!(cy.borrow().chat_placeholder(), go_ui::chat_ui::NOT_NOW);
    assert!(!cy.borrow_mut().chat_send("Can you hear me?"));
    assert!(bo.borrow_mut().chat_send("Players still chat"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).len() == 6)));
    assert!(all.iter().all(|a| !chat(a).iter().any(|l| l.contains("hear me"))));
    for a in all {
        a.borrow_mut().net_leave();
    }
}
