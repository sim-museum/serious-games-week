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

#[test]
fn the_host_only_watches_and_two_network_players_play() {
    unsafe {
        iq_common::test_support::scratch_home("go_ui_host_watch");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
        std::env::set_var("GO_ANNOTATED_IDEAS", "0");
    }
    let (host, bo, cy, dee) = (app(), app(), app(), app());
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    plan(&host, &format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[],"host_watch":true}}"#
    ));
    assert!(host.borrow().host_watches() && host.borrow().watching());
    let all = [&host, &bo, &cy, &dee];
    let step = |until: &dyn Fn() -> bool| {
        let end = Instant::now() + Duration::from_secs(10);
        while !until() {
            assert!(Instant::now() < end, "timed out");
            for a in all {
                a.borrow_mut().step();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let join = |a: &Rc<RefCell<App>>, name: &str, colour: &str, watch: bool| {
        plan(a, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"{name}","colour":"{colour}","extra":[],"watch_only":{watch}}}"#))
    };
    join(&bo, "Bo", "orange", false);
    step(&|| host.borrow().room.as_ref().is_some_and(|r| r.who[1].is_some()));
    assert!(host.borrow().room.as_ref().unwrap().who[0].is_none());
    join(&dee, "Dee", "", true);
    step(&|| host.borrow().watcher_names() == vec!["Dee".to_string()]);
    assert!(host.borrow().seat_player().is_none(), "Dee only watches");
    join(&cy, "Cy", "violet", false);
    step(&|| host.borrow().seat_player().is_some_and(|p| p.1 == "Cy") && cy.borrow().room.as_ref().is_some_and(|r| r.who.iter().all(|m| m.is_some())));
    assert_eq!(host.borrow().room.as_ref().unwrap().who[0].as_ref().unwrap().name, "Cy");
    assert!(!cy.borrow().watching(), "Cy plays");
    assert_eq!(host.borrow().watcher_names(), vec!["Dee".to_string()], "Cy is no watcher");
    bo.borrow_mut().room_ready();
    cy.borrow_mut().room_ready();
    step(&|| bo.borrow().net_in_game() && cy.borrow().net_in_game() && host.borrow().net_in_game() && dee.borrow().room.is_none());
    let colour = |a: &Rc<RefCell<App>>| a.borrow().net.as_ref().and_then(|n| n.colour);
    assert_eq!((colour(&cy), colour(&bo)), (Some(Colour::B), Some(Colour::W)), "Cy has the host's seat (Black)");
    let names = |a: &Rc<RefCell<App>>| {
        let b = a.borrow();
        let r = b.game.tree.node(0);
        (r.get("PB").unwrap_or("").to_string(), r.get("PW").unwrap_or("").to_string())
    };
    assert_eq!(names(&bo), ("Cy".to_string(), "Bo".to_string()));
    assert_eq!(names(&cy), ("Cy".to_string(), "Bo".to_string()));
    assert_eq!(names(&host), ("Cy".to_string(), "Bo".to_string()));
    assert!(!host.borrow_mut().play_at(0, 0));
    for (i, (x, y)) in [(3, 3), (4, 4), (2, 4), (4, 2), (2, 2)].iter().enumerate() {
        let mover = if i % 2 == 0 { &cy } else { &bo };
        assert!(mover.borrow_mut().play_at(*x, *y), "move {i}: {}", mover.borrow().status);
        step(&|| all.iter().all(|a| moves(a).len() == i + 1));
    }
    let m = moves(&host);
    for a in [&bo, &cy, &dee] {
        assert_eq!(moves(a), m);
    }
    assert!(cy.borrow_mut().chat_send("Nice move, Bo."));
    assert!(bo.borrow_mut().chat_send("Thanks, Cy."));
    assert!(host.borrow_mut().chat_send("Well played, both."));
    assert!(dee.borrow_mut().chat_send("Exciting!"));
    let heard = |a: &Rc<RefCell<App>>, t: &str| a.borrow().chat.log.text().contains(t);
    step(&|| all.iter().all(|a| ["Nice move, Bo.", "Thanks, Cy.", "Well played, both.", "Exciting!"].iter().all(|t| heard(a, t))));
    for a in all {
        assert_eq!(a.borrow().chat.log.text().matches("Nice move, Bo.").count(), 1, "said once");
    }
    cy.borrow_mut().resign_now();
    step(&|| bo.borrow().net_game_over() && host.borrow().net_game_over());
    assert!(bo.borrow().status.contains("you win"), "{}", bo.borrow().status);
    for a in [&host, &bo, &cy] {
        a.borrow_mut().net_leave();
    }
    dee.borrow_mut().net_leave();
}
