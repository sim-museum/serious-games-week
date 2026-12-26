// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::together_ui::StartAction;
use go_ui::App;
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use slint::ComponentHandle;

fn plan(a: &Rc<RefCell<App>>, json: &str) {
    a.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(json).unwrap()));
}

#[test]
fn pictures_of_watching() {
    unsafe {
        iq_common::test_support::scratch_home("go_ui_watchers_shot");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    let (w, hh) = (1280u32, 800u32);
    let sw = go_ui::shot::install(w, hh);
    let (win, st) = go_ui::build();
    win.window().set_size(slint::PhysicalSize::new(w, hh));
    win.show().unwrap();
    st.borrow_mut().engine_allowed = false;
    let dir = std::env::var("WATCH_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let p = dir.join(name);
        go_ui::shot::render_png(&sw, w, hh, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000, "{name}");
    };

    let pads = SharedPads::new();
    pads.plug("padA", "Gamepad one");
    pads.plug("padB", "Gamepad two");
    {
        let mut a = st.borrow_mut();
        a.pad_source = Box::new(pads.clone());
        a.open_lobby(Some("host"));
        let l = a.lobby.as_mut().unwrap();
        l.set_row_name(0, "Ann");
        l.add_here();
        l.set_row_name(1, "Bo");
        assert_eq!(l.view().setup.add_here, "+ Someone on this PC to watch");
        l.add_here();
        l.set_row_name(2, "Cy");
        l.add_net();
        l.set_net_count(2);
        let v = l.view();
        assert_eq!(v.setup.rows[2].label, "Watching");
        assert_eq!(v.setup.rows[3].count, "up to 2 may join: watch or play");
        assert!(v.ok_enabled, "{}", v.trouble);
    }
    go_ui::tick(&win, &st);
    shot("go_watch_setup.png");
    {
        let mut a = st.borrow_mut();
        let l = a.lobby.as_mut().unwrap();
        assert!(l.next());
        l.set_mode_key("join");
        l.toggle_watch_only();
        assert!(l.view().setup.watch_on);
    }
    go_ui::refresh(&win, &st);
    assert!(win.get_lobby_setup().watch_on);
    shot("go_watch_join.png");
    st.borrow_mut().close_lobby();

    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    plan(&st, &format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    ));
    let others: Vec<Rc<RefCell<App>>> = (0..4).map(|_| {
        let a = Rc::new(RefCell::new(App::new()));
        a.borrow_mut().engine_allowed = false;
        a
    }).collect();
    let join = |a: &Rc<RefCell<App>>, name: &str, colour: &str, watch: bool| plan(a, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"{name}","colour":"{colour}","extra":[],"watch_only":{watch}}}"#));
    let step = |until: &dyn Fn() -> bool| {
        let end = Instant::now() + Duration::from_secs(10);
        while !until() {
            assert!(Instant::now() < end, "timed out");
            go_ui::tick(&win, &st);
            for o in &others {
                o.borrow_mut().step();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    join(&others[0], "Bo", "orange", false);
    step(&|| st.borrow().room.as_ref().is_some_and(|r| r.who[1].is_some()));
    for (i, n) in [(1, "Cy"), (2, "Dee"), (3, "Eve")] {
        join(&others[i], n, "", i != 1);
        step(&|| st.borrow().room.as_ref().is_some_and(|r| r.watchers.len() == i));
    }
    others[0].borrow_mut().room_ready();
    step(&|| st.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.ready)) && others[1].borrow().room.as_ref().is_some_and(|r| r.watchers.len() == 3));
    go_ui::refresh(&win, &st);
    assert!(win.get_room_status().ends_with("3 watching."), "{}", win.get_room_status());
    shot("go_watch_room_host.png");
    go_ui::refresh(&win, &others[1]);
    assert_eq!(win.get_room_title().as_str(), "Go: watching Ann's table");
    shot("go_watch_room_watcher.png");
    st.borrow_mut().room_ready();
    step(&|| st.borrow().net_in_game() && others[1].borrow().room.is_none());
    let black_is_ann = st.borrow().net.as_ref().and_then(|n| n.colour) == Some(go::sgf::Colour::B);
    let (b, wh) = if black_is_ann { (st.clone(), others[0].clone()) } else { (others[0].clone(), st.clone()) };
    for (i, (x, y)) in [(3, 3), (4, 4), (2, 4), (4, 2), (2, 2)].iter().enumerate() {
        let mover = if i % 2 == 0 { &b } else { &wh };
        assert!(mover.borrow_mut().play_at(*x, *y));
        let n = i + 1;
        step(&|| others.iter().all(|o| o.borrow().game.tree.nodes_from_root(o.borrow().game.current).len() == n + 1));
    }
    assert!(!others[1].borrow_mut().play_at(5, 5), "a watcher's move is refused");
    go_ui::tick(&win, &others[1]);
    go_ui::refresh(&win, &others[1]);
    assert!(others[1].borrow().window_title().contains("(watching)"));
    shot("go_watch_board.png");
    go_ui::refresh(&win, &st);
    shot("go_watch_board_host.png");
    st.borrow_mut().net_leave();
    for o in &others {
        o.borrow_mut().net_leave();
    }
}
