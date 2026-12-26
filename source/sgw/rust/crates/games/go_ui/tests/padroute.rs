// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::together_ui::StartAction;
use go_ui::{App, MainWindow};
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, LogicalSize};

const PAD1: &str = "evdev:/dev/input/by-id/usb-Pad_one-event-joystick";
const PAD2: &str = "evdev:/dev/input/by-id/usb-Pad_two-event-joystick";

struct Side {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
    ids: [&'static str; 2],
}

fn side(ids: [&'static str; 2]) -> Side {
    let pads = SharedPads::new();
    for (id, node, name) in [(ids[0], PAD1, "Pad one"), (ids[1], PAD2, "Pad two")] {
        pads.plug(id, name);
        pads.set_node(id, node);
    }
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.pad_source = Box::new(pads.clone());
    }
    Side { win, st, pads, ids }
}

fn tick(sides: &[&Side]) {
    for s in sides {
        go_ui::tick(&s.win, &s.st);
        go_ui::refresh(&s.win, &s.st);
    }
}

fn pump(sides: &[&Side], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        tick(sides);
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    until()
}

fn pad(sides: &[&Side], k: usize, name: &str) {
    for s in sides {
        s.pads.press(s.ids[k - 1], name);
    }
    for s in sides {
        s.st.borrow_mut().pump_pads(Instant::now());
        go_ui::padnav::run(&s.win, &s.st);
        go_ui::refresh(&s.win, &s.st);
    }
}

fn grid_open(s: &Side) -> bool {
    s.st.borrow().pads.iter().any(|(_, d)| d.grid_open())
}

fn moves(s: &Side) -> usize {
    let a = s.st.borrow();
    a.game.tree.depth(a.game.current).unwrap() as usize
}

#[test]
fn two_players_on_one_pc_each_pad_drives_only_its_own_window() {
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "2");
    }
    i_slint_backend_testing::init_no_event_loop();
    let port = std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    let w1 = side(["gilrs:0", "gilrs:1"]);
    let json = format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"desk1","colour":"sky"}},{{"index":1,"kind":"here","device":"gilrs:1","screen":1,"name":"desk2","colour":"orange"}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    );
    w1.st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&json).unwrap()));
    let env = w1.st.borrow().added_envs.first().cloned().expect("desk2's window");
    assert!(env.iter().any(|(k, v)| k == "SGW_PAD" && v == PAD2), "desk2's window is given pad 2 by its node id: {env:?}");
    let w2 = side(["gilrs:1", "gilrs:0"]);
    {
        let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        let role = iq_sgwplay::local::child_role_with(&get, 47830).unwrap();
        assert!(w2.st.borrow_mut().start_added_role(Some(role), iq_sgwplay::local::added_in_room_with(&get)));
    }
    let both = [&w1, &w2];
    assert!(pump(&both, 15.0, || w1.win.get_room_open() && w2.win.get_room_open() && w1.st.borrow().net.as_ref().is_some_and(|_| true)), "both rooms open");
    pump(&both, 1.0, || false);

    pad(&both, 2, "rs");
    assert!(grid_open(&w2) && !grid_open(&w1), "desk2's R3: the grid in desk2's window only");
    pad(&both, 2, "b");
    assert!(!grid_open(&w2));
    let ready1 = w1.win.get_room_start_text().to_string();
    pad(&both, 2, "a");
    pump(&both, 0.5, || false);
    assert_eq!(w1.win.get_room_start_text().to_string(), ready1, "pad 2 never pressed Start for desk1");
    w1.win.invoke_room_start();
    assert!(pump(&both, 10.0, || w1.st.borrow().net_in_game() && w2.st.borrow().net_in_game()), "the game starts");
    assert!(pump(&both, 3.0, || !w1.win.get_room_open() && !w2.win.get_room_open()));

    let n0 = moves(&w1);
    for b in ["a", "right", "a", "down", "a"] {
        pad(&both, 2, b);
        assert!(!w1.win.get_palette_open() && !grid_open(&w1), "pad 2's {b} reached window 1");
        w2.win.invoke_palette_close();
    }
    pump(&both, 0.5, || false);
    assert_eq!(moves(&w1), n0, "pad 2 played no stone for desk1");
    assert!(!w1.st.borrow().follow.kind().is_pad(), "desk1's window does not speak the pad");
    w1.win.invoke_board_clicked(3, 3);
    assert!(pump(&both, 5.0, || moves(&w2) == n0 + 1), "desk1's stone reaches desk2's board");
    pad(&both, 2, "right");
    pad(&both, 2, "a");
    assert!(pump(&both, 5.0, || moves(&w1) == n0 + 2), "desk2's pad played White's stone (no dead pad)");
    pad(&both, 2, "left");
    pad(&both, 2, "a");
    pump(&both, 0.5, || false);
    assert_eq!(moves(&w1), n0 + 2, "after desk2's move, pad 2 does nothing for desk1");
    for s in both {
        s.st.borrow_mut().net_leave();
    }
}
