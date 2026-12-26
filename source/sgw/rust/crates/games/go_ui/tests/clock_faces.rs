// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go::sgf::Colour;
use go_ui::clock::{SideClock, Timer};
use go_ui::{App, MainWindow};
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use serde_json::json;
use slint::{ComponentHandle, LogicalSize, Model};

fn home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home("go_ui_clock_faces");
    });
}

fn cfg_with(kv: &[(&str, serde_json::Value)]) -> go_ui::settings::Config {
    let mut c = go_ui::settings::Config::defaults();
    c.set("timer/sound", json!(false));
    for (k, v) in kv {
        c.set(k, v.clone());
    }
    c
}

fn run(t: &mut Timer, now: &mut Instant, cfg: &go_ui::settings::Config, node: usize, next: usize, secs: f64) {
    for _ in 0..=((secs / 0.1).round() as usize) {
        t.tick_at(*now, cfg, node, true, next, true);
        *now += Duration::from_millis(100);
    }
}

#[test]
fn main_time_then_byo_yomi_then_out_of_time() {
    home();
    let cfg = cfg_with(&[("timer/main_time", json!(1)), ("timer/byo_length", json!(10)), ("timer/byo_periods", json!(3))]);
    let mut t = Timer::new();
    t.paused = false;
    let mut now = Instant::now();
    run(&mut t, &mut now, &cfg, 1, 0, 45.0);
    let b = t.side_clock(&cfg, 0, 0);
    assert_eq!((b.big.as_str(), b.caption.as_str(), b.left, b.total, b.level), ("0:15", "Main time, then 3 x 0:10", 3, 3, 0));
    assert!((b.frac - 0.25).abs() < 0.02 && b.frac == b.main_frac, "{b:?}");
    let w = t.side_clock(&cfg, 1, 0);
    assert_eq!((w.big.as_str(), w.frac, w.level), ("1:00", 1.0, 0));
    run(&mut t, &mut now, &cfg, 1, 0, 6.0);
    assert_eq!(t.side_clock(&cfg, 0, 0).level, 1);
    run(&mut t, &mut now, &cfg, 1, 0, 9.0 + 3.0);
    let b = t.side_clock(&cfg, 0, 0);
    assert_eq!((b.caption.as_str(), b.left, b.main_frac), ("Byo-yomi: 3 periods left", 3, 0.0), "{b:?}");
    assert!(b.frac > 0.6 && b.frac < 0.8, "{b:?}");
    run(&mut t, &mut now, &cfg, 1, 0, 10.0);
    let b = t.side_clock(&cfg, 0, 0);
    assert_eq!((b.caption.as_str(), b.left), ("Byo-yomi: 2 periods left", 2), "{b:?}");
    run(&mut t, &mut now, &cfg, 1, 0, 6.0);
    assert_eq!(t.side_clock(&cfg, 0, 0).level, 2);
    assert_eq!(t.side_clock(&cfg, 1, 0), SideClock { big: "1:00".into(), frac: 1.0, main_frac: 1.0, caption: "Main time, then 3 x 0:10".into(), left: 3, total: 3, level: 0 });
    run(&mut t, &mut now, &cfg, 1, 0, 5.0);
    assert_eq!((t.side_clock(&cfg, 0, 1).caption.as_str(), t.side_clock(&cfg, 0, 1).left, t.side_clock(&cfg, 0, 1).level), ("Byo-yomi: the last period", 1, 1));
    run(&mut t, &mut now, &cfg, 1, 0, 11.0);
    let b = t.side_clock(&cfg, 0, 0);
    assert_eq!((b.big.as_str(), b.caption.as_str(), b.left, b.frac, b.level), ("0:00", "Out of time", 0, 0.0, 2));
}

#[test]
fn canadian_overtime_shows_the_stones_to_play() {
    home();
    let cfg = cfg_with(&[("timer/main_time", json!(0)), ("timer/kind", json!("canadian")), ("timer/canadian_stones", json!(4)), ("timer/canadian_minutes", json!(2))]);
    let mut t = Timer::new();
    t.paused = false;
    let mut now = Instant::now();
    run(&mut t, &mut now, &cfg, 1, 0, 30.0);
    run(&mut t, &mut now, &cfg, 2, 1, 0.0);
    let b = t.side_clock(&cfg, 0, 1);
    assert_eq!((b.big.as_str(), b.caption.as_str(), b.left, b.total, b.level), ("1:30", "Overtime: 3 stones to play", 3, 4, 0), "{b:?}");
    assert!((b.frac - 0.75).abs() < 0.02);
    run(&mut t, &mut now, &cfg, 3, 0, 35.0);
    assert_eq!(t.side_clock(&cfg, 0, 0).level, 1);
    run(&mut t, &mut now, &cfg, 3, 0, 48.0);
    assert_eq!(t.side_clock(&cfg, 0, 0).level, 2);
}

type Side = (MainWindow, Rc<RefCell<App>>);

fn side(pads: &SharedPads) -> Side {
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.pad_source = Box::new(pads.clone());
    }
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

fn faces(win: &MainWindow) -> Vec<(String, String, i32, i32, bool)> {
    let m = win.get_clocks();
    (0..m.row_count()).map(|i| m.row_data(i).unwrap()).map(|f| (f.big.to_string(), f.caption.to_string(), f.left, f.total, f.active)).collect()
}

#[test]
fn both_windows_of_a_network_table_draw_both_clocks() {
    home();
    i_slint_backend_testing::init_no_event_loop();
    let pads = SharedPads::new();
    pads.plug("gilrs:1", "Pad two");
    let host = side(&pads);
    let guest = side(&pads);
    {
        let mut h = host.1.borrow_mut();
        h.cfg.set("timer/kind", json!("byoyomi"));
        h.cfg.set("timer/main_time", json!(2));
        h.cfg.set("timer/byo_length", json!(20));
        h.cfg.set("timer/byo_periods", json!(4));
        let mut g = guest.1.borrow_mut();
        g.cfg.set("timer/main_time", json!(0));
    }
    let plan = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"gilrs:1","screen":1,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;
    host.1.borrow_mut().apply_plan(&Plan::from_json(plan).unwrap());
    let (seat, h, port, token) = host.1.borrow().started_players[0].clone();
    let env = iq_sgwplay::local::copy_env(&seat, &h, port, &token);
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert!(guest.1.borrow_mut().start_child_role(Some(iq_sgwplay::local::child_role_with(&get, 47830).unwrap())));
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()), "the table started");
    go_ui::refresh(&host.0, &host.1);
    go_ui::refresh(&guest.0, &guest.1);
    let want = vec![
        ("2:00".to_string(), "Main time, then 4 x 0:20".to_string(), 4, 4, true),
        ("2:00".to_string(), "Main time, then 4 x 0:20".to_string(), 4, 4, false),
    ];
    assert_eq!(faces(&host.0), want, "the host's window");
    assert_eq!(faces(&guest.0), want, "the guest's window: the host's clock, Black to move");
    assert!(host.1.borrow_mut().play_at(3, 3));
    assert!(pump(&[&host, &guest], 5.0, || guest.1.borrow().game.current != 0), "the move arrived");
    go_ui::refresh(&host.0, &host.1);
    go_ui::refresh(&guest.0, &guest.1);
    assert!(faces(&host.0)[1].4 && !faces(&host.0)[0].4);
    assert!(faces(&guest.0)[1].4 && !faces(&guest.0)[0].4);
    assert_eq!(guest.1.borrow().next_player(), Colour::W);
    host.1.borrow_mut().net_leave();
    guest.1.borrow_mut().net_leave();
}
