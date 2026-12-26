// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use kramnik::Mode;
use kramnik::together::StartAction;
use kramnik_ui::{App, MainWindow};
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
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    st.borrow_mut().pad_source = Box::new(pads.clone());
    Side { win, st, pads, ids }
}

fn pump(sides: &[&Side], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for s in sides {
            s.st.borrow_mut().pump();
            s.st.borrow_mut().pump_pads(Instant::now());
            kramnik_ui::padnav::run(&s.win, &s.st);
            kramnik_ui::refresh(&s.win, &s.st);
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    until()
}

fn pad(sides: &[&Side], k: usize, name: &str) {
    for s in sides {
        s.pads.press(s.ids[k - 1], name);
    }
    for s in sides {
        s.st.borrow_mut().pump_pads(Instant::now());
        kramnik_ui::padnav::run(&s.win, &s.st);
        kramnik_ui::refresh(&s.win, &s.st);
    }
}

fn grid_open(s: &Side) -> bool {
    s.st.borrow().pads.iter().any(|(_, d)| d.grid_open())
}

fn in_game(s: &Side) -> bool {
    let a = s.st.borrow();
    a.game.mode == Mode::Net && a.net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
}

fn sq(name: &str) -> usize {
    let b = name.as_bytes();
    (7 - (b[1] - b'1') as usize) * 8 + (b[0] - b'a') as usize
}

fn in_room(s: &Side) -> bool {
    s.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some())
}

#[test]
fn two_players_on_one_pc_each_pad_drives_only_its_own_window() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_padroute_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&h);
        std::env::set_var("SGW_SCREENS", "2");
    }
    i_slint_backend_testing::init_no_event_loop();
    let port = std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    let w1 = side(["gilrs:0", "gilrs:1"]);
    let json = format!(
        r#"{{"game":"kramnikchess","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"desk1","colour":"sky"}},{{"index":1,"kind":"here","device":"gilrs:1","screen":1,"name":"desk2","colour":"orange"}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    );
    w1.st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&json).unwrap()));
    let env = w1.st.borrow().added_envs.first().cloned().expect("desk2's window");
    assert!(env.iter().any(|(k, v)| k == "SGW_PAD" && v == PAD2), "desk2's window is given pad 2 by its node id: {env:?}");
    let w2 = side(["gilrs:1", "gilrs:0"]);
    {
        let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        let role = iq_sgwplay::local::child_role_with(&get, 47810).unwrap();
        assert!(w2.st.borrow_mut().start_added_role(Some(role), iq_sgwplay::local::added_in_room_with(&get)));
    }
    let both = [&w1, &w2];
    assert!(pump(&both, 15.0, || in_room(&w2)), "desk2 is in the room");
    pump(&both, 0.5, || false);

    pad(&both, 2, "rs");
    assert!(grid_open(&w2) && !grid_open(&w1), "desk2's R3: the grid in desk2's window only");
    pad(&both, 2, "b");
    assert!(!grid_open(&w2) && in_room(&w2), "B closed the grid, desk2 still at the table");
    pad(&both, 2, "a");
    w1.st.borrow_mut().room_ready();
    assert!(pump(&both, 10.0, || in_game(&w1) && in_game(&w2)), "the game starts");

    for b in ["a", "start", "a"] {
        pad(&both, 2, b);
        assert!(!grid_open(&w1) && !w1.win.get_palette_open(), "pad 2's {b} reached window 1");
        w2.win.invoke_palette_close();
    }
    pump(&both, 0.3, || false);
    assert!(w1.st.borrow().game.history.is_empty(), "pad 2 moved no piece for desk1");
    assert!(w1.st.borrow().pads.iter().all(|(p, _)| p != "gilrs:1"), "pad 2 is not a pad of window 1");
    assert!(!w1.st.borrow().follow.kind().is_pad(), "desk1's window does not speak the pad");
    let m = w1.st.borrow().game.move_from_san("e4").unwrap();
    w1.st.borrow_mut().play(m);
    assert!(pump(&both, 5.0, || w2.st.borrow().game.history.len() == 1), "e4 reaches desk2");
    let focus = || w2.st.borrow().pads.iter().find_map(|(_, d)| d.focus.id.clone());
    let walk = |to: &str| {
        let want = format!("sq{}", sq(to));
        for dir in ["down", "up"] {
            for _ in 0..8 {
                if focus().as_deref() == Some(want.as_str()) {
                    return;
                }
                let before = focus();
                pad(&both, 2, dir);
                if focus() == before {
                    break;
                }
            }
        }
        assert_eq!(focus().as_deref(), Some(want.as_str()), "pad 2's frame reaches {to}");
    };
    walk("e7");
    pad(&both, 2, "a");
    walk("e5");
    pad(&both, 2, "a");
    assert!(pump(&both, 5.0, || w1.st.borrow().game.history.len() == 2), "desk2's pad played e5 (no dead pad): {:?}", w2.st.borrow().game.history.iter().map(|h| h.san.clone()).collect::<Vec<_>>());
    for b in ["up", "a", "up", "a"] {
        pad(&both, 2, b);
    }
    pump(&both, 0.3, || false);
    assert_eq!(w1.st.borrow().game.history.len(), 2, "after desk2's move, pad 2 does nothing for desk1");
    for s in both {
        s.st.borrow_mut().leave_network();
    }
}
