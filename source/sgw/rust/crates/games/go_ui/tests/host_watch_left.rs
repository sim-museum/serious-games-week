// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go::sgf::Colour;
use go_ui::together_ui::StartAction;
use go_ui::App;
use iq_sgwplay::seats::Plan;

fn plan(a: &Rc<RefCell<App>>, json: &str) {
    a.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(json).unwrap()));
}

fn app() -> Rc<RefCell<App>> {
    let a = Rc::new(RefCell::new(App::new()));
    a.borrow_mut().engine_allowed = false;
    a.borrow_mut().lan_browser = false;
    a
}

fn moves(a: &Rc<RefCell<App>>) -> Vec<String> {
    let b = a.borrow();
    let t = &b.game.tree;
    t.nodes_from_root(b.game.current).into_iter().filter_map(|id| t.single_move(id).ok().flatten().map(|m| m.gtp())).collect()
}

fn step(all: &[&Rc<RefCell<App>>], until: &dyn Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !until() {
        assert!(Instant::now() < end, "timed out");
        for a in all {
            a.borrow_mut().step();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn host_plan(port: u16) -> String {
    format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[],"host_watch":true}}"#
    )
}

fn join(a: &Rc<RefCell<App>>, port: u16, name: &str, colour: &str, watch: bool) {
    plan(a, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"{name}","colour":"{colour}","extra":[],"watch_only":{watch}}}"#))
}

fn setup(tag: &str) -> u16 {
    unsafe {
        iq_common::test_support::scratch_home(tag);
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
        std::env::set_var("GO_ANNOTATED_IDEAS", "0");
    }
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

#[test]
fn the_host_sends_a_watcher_and_a_player_away_from_the_room() {
    let port = setup("go_ui_host_kick");
    let (host, bo, dee) = (app(), app(), app());
    plan(&host, &host_plan(port));
    let all = [&host, &bo, &dee];
    join(&bo, port, "Bo", "orange", false);
    step(&all, &|| host.borrow().room.as_ref().is_some_and(|r| r.who[1].is_some()));
    join(&dee, port, "Dee", "", true);
    step(&all, &|| host.borrow().watcher_names() == vec!["Dee".to_string()]);
    let view = host.borrow().room.as_ref().unwrap().view();
    let kicks: Vec<bool> = view.rows.iter().map(|r| r.kick).collect();
    assert_eq!(kicks, vec![false, true, true], "{:?}", view.rows);
    let gv = bo.borrow().room.as_ref().unwrap().view();
    assert!(gv.rows.iter().all(|r| !r.kick));
    assert!(host.borrow_mut().room_kick(2));
    step(&all, &|| host.borrow().watcher_names().is_empty() && dee.borrow().net.is_none());
    assert!(dee.borrow().status.contains("sent you away"), "{}", dee.borrow().status);
    assert!(host.borrow_mut().room_kick(1));
    assert!(host.borrow().room.as_ref().unwrap().who[1].is_none());
    step(&all, &|| bo.borrow().room.as_ref().is_none_or(|r| r.note.contains("sent you away")) || bo.borrow().net.is_none());
    assert!(!host.borrow_mut().room_kick(1));
    host.borrow_mut().net_leave();
}

#[test]
fn a_player_who_leaves_is_replaced_or_the_game_ends() {
    let port = setup("go_ui_host_watch_left");
    let (host, bo, cy, eve, fay) = (app(), app(), app(), app(), app());
    plan(&host, &host_plan(port));
    join(&bo, port, "Bo", "orange", false);
    step(&[&host, &bo], &|| host.borrow().room.as_ref().is_some_and(|r| r.who[1].is_some()));
    join(&cy, port, "Cy", "violet", false);
    let all = [&host, &bo, &cy];
    step(&all, &|| host.borrow().seat_player().is_some() && cy.borrow().room.as_ref().is_some_and(|r| r.who.iter().all(|m| m.is_some())));
    assert!(host.borrow().room.as_ref().unwrap().view().rows[0].kick);
    bo.borrow_mut().room_ready();
    cy.borrow_mut().room_ready();
    step(&all, &|| bo.borrow().net_in_game() && cy.borrow().net_in_game() && host.borrow().net_in_game());
    let ids: Vec<i32> = host.borrow().seat_entries().iter().map(|m| m.id).collect();
    for c in [go_ui::C_PASS, go_ui::C_UNDO, go_ui::C_RESIGN] {
        assert!(!ids.contains(&(c as i32)), "{ids:?}");
    }
    for (i, (x, y)) in [(3, 3), (4, 4), (2, 4)].iter().enumerate() {
        let mover = if i % 2 == 0 { &cy } else { &bo };
        assert!(mover.borrow_mut().play_at(*x, *y), "move {i}: {}", mover.borrow().status);
        step(&all, &|| all.iter().all(|a| moves(a).len() == i + 1));
    }
    bo.borrow_mut().net_leave();
    step(&[&host, &cy], &|| host.borrow().left_prompt_up());
    let (title, text, _, _) = host.borrow().left_view().unwrap();
    assert!(title.contains("Bo"), "{title}");
    assert!(text.contains("Wait for a new player") && text.contains("End the game"), "{text}");
    assert_eq!(host.borrow().left_buttons().0, go_ui::host_watch::WAIT_TEXT);
    step(&[&host, &cy], &|| cy.borrow().timer.paused && cy.borrow().chat.log.text().contains("Bo (White) left"));
    host.borrow_mut().left_choose(0);
    assert!(!host.borrow().left_prompt_up());
    join(&eve, port, "Eve", "orange", false);
    let all = [&host, &cy, &eve];
    step(&all, &|| eve.borrow().net_in_game() && moves(&eve).len() == 3 && host.borrow().vacant().is_none());
    assert_eq!(eve.borrow().net.as_ref().and_then(|n| n.colour), Some(Colour::W));
    assert!(!host.borrow().timer.paused);
    step(&all, &|| !cy.borrow().timer.paused);
    assert!(eve.borrow_mut().play_at(4, 2), "{}", eve.borrow().status);
    step(&all, &|| all.iter().all(|a| moves(a).len() == 4));
    assert!(cy.borrow_mut().play_at(2, 2), "{}", cy.borrow().status);
    step(&all, &|| all.iter().all(|a| moves(a).len() == 5));
    cy.borrow_mut().net_leave();
    step(&[&host, &eve], &|| host.borrow().left_prompt_up());
    join(&fay, port, "Fay", "", false);
    step(&[&host, &eve, &fay], &|| host.borrow().watcher_names().contains(&"Fay".to_string()));
    assert!(host.borrow().seat_player().is_none());
    host.borrow_mut().left_choose(1);
    step(&[&host, &eve, &fay], &|| eve.borrow().net_game_over() && host.borrow().net_game_over());
    assert!(eve.borrow().status.contains("you win") || eve.borrow().chat.log.text().contains("Eve wins"), "{}", eve.borrow().status);
    assert_eq!(host.borrow().end_result().as_deref(), Some("W+R"));
    for a in [&host, &eve, &fay] {
        a.borrow_mut().net_leave();
    }
}
