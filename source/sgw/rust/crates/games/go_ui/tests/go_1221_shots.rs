// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::together_ui::StartAction;
use go_ui::App;
use iq_sgwplay::seats::Plan;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, PhysicalSize};

fn plan(a: &Rc<RefCell<App>>, json: &str) {
    a.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(json).unwrap()));
}

const SIZES: [(&str, u32, u32, f32); 6] = [
    ("1366x768_100", 1366, 705, 1.0),
    ("1366x768_125", 1366, 705, 1.25),
    ("1366x768_150", 1366, 705, 1.5),
    ("1920x1080_100", 1920, 1000, 1.0),
    ("1920x1080_125", 1920, 1000, 1.25),
    ("1920x1080_150", 1920, 1000, 1.5),
];

#[test]
fn go_1221_pictures_at_common_screens() {
    unsafe {
        iq_common::test_support::scratch_home("go_ui_go_1221_shots");
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
        std::env::set_var("GO_ANNOTATED_IDEAS", "0");
    }
    let sw = go_ui::shot::install(1920, 1000);
    let (win, st) = go_ui::build();
    win.show().unwrap();
    st.borrow_mut().engine_allowed = false;
    st.borrow_mut().lan_browser = false;
    let dir = std::env::var("GO1221_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();

    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    plan(&st, &format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    ));
    let others: Vec<Rc<RefCell<App>>> = (0..2)
        .map(|_| {
            let a = Rc::new(RefCell::new(App::new()));
            a.borrow_mut().engine_allowed = false;
            a.borrow_mut().lan_browser = false;
            a
        })
        .collect();
    let join = |a: &Rc<RefCell<App>>, name: &str, colour: &str, watch: bool| {
        plan(a, &format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"{name}","colour":"{colour}","extra":[],"watch_only":{watch}}}"#))
    };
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
    join(&others[1], "Cy", "", true);
    step(&|| st.borrow().room.as_ref().is_some_and(|r| r.watchers.len() == 1));
    others[0].borrow_mut().room_ready();
    step(&|| st.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.ready)));
    st.borrow_mut().room_ready();
    step(&|| st.borrow().net_in_game() && others[0].borrow().net_in_game() && others[1].borrow().room.is_none());
    let black_is_ann = st.borrow().net.as_ref().and_then(|n| n.colour) == Some(go::sgf::Colour::B);
    let (b, wh) = if black_is_ann { (st.clone(), others[0].clone()) } else { (others[0].clone(), st.clone()) };
    for (i, (x, y)) in [(3, 3), (4, 4), (2, 4), (4, 2)].iter().enumerate() {
        let mover = if i % 2 == 0 { &b } else { &wh };
        assert!(mover.borrow_mut().play_at(*x, *y));
        let n = i + 1;
        step(&|| others.iter().all(|o| o.borrow().game.tree.nodes_from_root(o.borrow().game.current).len() == n + 1));
    }
    for (who, line) in [(&st, "Good luck, Bo."), (&others[0], "Thanks, you too!"), (&others[1], "Nice opening.")] {
        assert!(who.borrow_mut().chat_send(line));
        step(&|| true);
    }
    step(&|| st.borrow().chat.log.len() >= 3 && others[0].borrow().chat.log.len() >= 3);

    let shoot = |tag: &str, a: &Rc<RefCell<App>>| {
        for (name, pw, ph, sf) in SIZES {
            win.window().dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: sf });
            sw.set_size(PhysicalSize::new(pw, ph));
            win.window().set_size(PhysicalSize::new(pw, ph));
            go_ui::refresh(&win, a);
            let lw = pw as f32 / sf;
            assert!(win.get_panel_x() + win.get_panel_w() <= lw + 0.5, "{tag} {name}: column {} + {} > {lw}", win.get_panel_x(), win.get_panel_w());
            for (b, what) in [(win.get_r_undo(), "Undo"), (win.get_r_resign(), "Resign")] {
                if a.borrow().watching() {
                    assert!(b.w == 0.0, "{tag} {name}: a watcher has no {what}");
                    continue;
                }
                assert!(b.x + b.w <= lw + 0.5 && b.w > 20.0, "{tag} {name}: {what} at {} + {} past {lw}", b.x, b.w);
            }
            assert_eq!(win.get_pk(), 1.0, "the compact column");
            assert!(win.get_chat_dock() && !win.get_chat_shown(), "{tag} {name}: the chat docked in the column");
            let p = dir.join(format!("go1221_{tag}_{name}.png"));
            go_ui::shot::render_png(&sw, pw, ph, &p.to_string_lossy()).unwrap();
            assert!(std::fs::metadata(&p).unwrap().len() > 10_000, "{tag} {name}");
        }
    };
    assert!(!st.borrow().analysis_shown());
    shoot("game_panel_off", &st);
    win.invoke_toggle(10);
    go_ui::refresh(&win, &st);
    assert!(st.borrow().analysis_shown(), "{}", st.borrow().status);
    shoot("game_panel_on", &st);
    win.invoke_toggle(10);
    shoot("watcher", &others[1]);
    others[0].borrow_mut().resign_now();
    step(&|| st.borrow().net_game_over());
    {
        let mut a = st.borrow_mut();
        let path = a.game.tree.nodes_from_root(a.game.current);
        a.game.set_current_node(path[2]).unwrap();
        a.set_play_mode(1);
    }
    let rv_shot = |a: &Rc<RefCell<App>>, tag: &str| {
        go_ui::refresh(&win, a);
        assert!(win.get_var_help().contains("click a point"), "{}", win.get_var_help());
        assert!(win.get_review_on());
        shoot(tag, a);
    };
    rv_shot(&st, "after_game");
    st.borrow_mut().net_leave();
    for o in &others {
        o.borrow_mut().net_leave();
    }
}
