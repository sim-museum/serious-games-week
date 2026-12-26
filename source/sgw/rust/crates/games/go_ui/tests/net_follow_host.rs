// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

type Side = (MainWindow, Rc<RefCell<App>>);

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn side() -> Side {
    if !INIT.get() {
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    let (win, st) = go_ui::build();
    st.borrow_mut().engine_allowed = false;
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn pump(sides: &[&Side], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for s in sides {
            go_ui::tick(&s.0, &s.1);
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    until()
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}

fn depth(a: &App) -> usize {
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

#[test]
fn guest_follows_the_hosts_info_and_review() {
    hermetic_home();
    let host = side();
    let guest = side();
    host.1.borrow_mut().cfg.set("net/size", serde_json::json!("19"));
    let port = host.1.borrow_mut().net_host("Host", 0, "B", "", "127.0.0.1").unwrap();
    guest.1.borrow_mut().net_join("Guest", "127.0.0.1", port, "").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()), "both sides are in the game");

    {
        let mut h = host.1.borrow_mut();
        h.game.tree.set_property(0, "KM", vec!["0.5".into()]);
        h.game.tree.set_property(0, "RU", vec!["chinese".into()]);
        h.net_send_info();
    }
    assert!(pump(&[&host, &guest], 10.0, || (guest.1.borrow().game.komi() - 0.5).abs() < 1e-9), "the guest's komi follows the host's");
    assert_eq!(guest.1.borrow().game.tree.node(0).get("RU"), Some("chinese"));

    let pts = [(15, 15), (3, 3), (15, 3), (3, 15)];
    for (i, (x, y)) in pts.iter().enumerate() {
        let (me, other) = if i % 2 == 0 { (&host, &guest) } else { (&guest, &host) };
        assert!(me.1.borrow_mut().play_at(*x, *y));
        assert!(pump(&[&host, &guest], 10.0, || depth(&other.1.borrow()) == i + 1), "move {i} reached the other side");
    }
    assert!(host.1.borrow_mut().pass());
    assert!(pump(&[&host, &guest], 10.0, || depth(&guest.1.borrow()) == 5));
    assert!(guest.1.borrow_mut().pass());
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_game_over() && guest.1.borrow().net_game_over()), "the game is over on both boards");

    for s in [&host, &guest] {
        let n = s.1.borrow().game.tree.nodes.len();
        let tip = s.1.borrow().game.current;
        s.1.borrow_mut().tree_branch_action("delete", tip);
        assert_eq!(s.1.borrow().game.tree.nodes.len(), n, "the moves stay");
    }

    host.1.borrow_mut().nav(-2);
    assert!(pump(&[&host, &guest], 10.0, || depth(&guest.1.borrow()) == 0), "the guest's board went to the start with the host's");
    host.1.borrow_mut().nav(1);
    assert!(pump(&[&host, &guest], 10.0, || depth(&guest.1.borrow()) == 1));
    host.1.borrow_mut().nav(1);
    host.1.borrow_mut().nav(1);
    assert!(pump(&[&host, &guest], 10.0, || depth(&guest.1.borrow()) == 3), "guest at {}", depth(&guest.1.borrow()));
    guest.1.borrow_mut().nav(2);
    assert_eq!(depth(&guest.1.borrow()), 6);
    host.1.borrow_mut().nav(-1);
    assert!(pump(&[&host, &guest], 10.0, || depth(&guest.1.borrow()) == 2));
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}

#[test]
fn a_guest_looks_back_on_their_own_during_the_game() {
    hermetic_home();
    let host = side();
    let guest = side();
    host.1.borrow_mut().cfg.set("net/size", serde_json::json!("19"));
    let port = host.1.borrow_mut().net_host("Host", 0, "B", "", "127.0.0.1").unwrap();
    guest.1.borrow_mut().net_join("Guest", "127.0.0.1", port, "").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()));
    assert!(host.1.borrow_mut().play_at(15, 15));
    assert!(pump(&[&host, &guest], 10.0, || depth(&guest.1.borrow()) == 1));
    assert!(guest.1.borrow_mut().play_at(3, 3));
    assert!(pump(&[&host, &guest], 10.0, || depth(&host.1.borrow()) == 2));
    host.1.borrow_mut().nav(-2);
    pump(&[&host, &guest], 0.5, || false);
    assert_eq!(depth(&guest.1.borrow()), 2, "the guest's board stays at the latest move during the game");
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}
