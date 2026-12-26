// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::forms::FormId;
use go_ui::{App, MainWindow};
use serde_json::json;
use slint::{ComponentHandle, LogicalSize};
use std::cell::RefCell;
use std::net::TcpListener;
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

fn pump(sides: &[&Side], secs: f64, seen_card: &mut bool, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for s in sides {
            go_ui::tick(&s.0, &s.1);
            *seen_card |= s.1.borrow().card_open || s.0.get_card_open();
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    until()
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn settings(a: &mut App, size: &str, komi: f64, ha: i64, rules: &str, clock: (f64, f64, i64)) {
    a.cfg.set("net/size", json!(size));
    a.cfg.set("net/komi", json!(komi));
    a.cfg.set("net/handicap", json!(ha));
    a.cfg.set("net/rules", json!(rules));
    a.cfg.set("timer/main_time", json!(clock.0));
    a.cfg.set("timer/byo_length", json!(clock.1));
    a.cfg.set("timer/byo_periods", json!(clock.2));
}

#[test]
fn the_hosts_settings_rule_and_the_guest_gets_a_line_not_a_card() {
    hermetic_home();
    let host = side();
    let guest = side();
    settings(&mut host.1.borrow_mut(), "9", 6.5, 0, "japanese", (0.0, 30.0, 5));
    settings(&mut guest.1.borrow_mut(), "7", 0.5, 0, "japanese", (0.0, 10.0, 1));
    guest.1.borrow_mut().new_game(7, "0.5", 0, "japanese").unwrap();

    let port = free_port();
    assert_eq!(host.1.borrow_mut().net_host("Host", port, "B", "", "127.0.0.1").unwrap(), port, "the fixed port");
    assert_eq!(host.1.borrow().game.board_size().unwrap(), (9, 9));
    assert!(host.1.borrow().status.contains(&format!("TCP {port}: 9x9, komi 6.5")), "{}", host.1.borrow().status);
    host.1.borrow_mut().cfg.set("timer/main_time", json!(1.0));
    host.1.borrow_mut().cfg.set("timer/byo_length", json!(20.0));
    host.1.borrow_mut().cfg.set("timer/byo_periods", json!(3));
    host.1.borrow_mut().new_game_from_dialog(13, "7.5", 2, "chinese").expect("the host's New Game works while waiting");
    assert_eq!(host.1.borrow().game.board_size().unwrap(), (13, 13), "the host's board changed while waiting");
    assert!(host.1.borrow().status.contains("13x13, komi 7.5, handicap 2, Chinese rules"), "{}", host.1.borrow().status);

    guest.1.borrow_mut().net_join("Guest", "127.0.0.1", port, "").unwrap();
    let mut card = false;
    assert!(pump(&[&host, &guest], 10.0, &mut card, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()), "both in the game");
    for s in [&host, &guest] {
        let a = s.1.borrow();
        assert_eq!(a.game.board_size().unwrap(), (13, 13), "the host's size on both boards");
        assert_eq!(a.game.komi(), 7.5);
        assert_eq!(a.game.tree.next_player(a.game.current), go::sgf::Colour::W, "handicap 2: White moves first");
        assert_eq!(a.game.tree.ruleset(), "chinese");
    }
    {
        let g = guest.1.borrow();
        assert_eq!(g.status, "You are White. The host chose 13x13, komi 7.5, handicap 2, Chinese rules, clock 1 min + 3 x 20 s.");
        assert_eq!((g.clock_cfg().f("timer/main_time", 0.0), g.clock_cfg().f("timer/byo_length", 0.0), g.clock_cfg().f("timer/byo_periods", 0.0)), (1.0, 20.0, 3.0), "the guest's clock is the host's");
        assert_eq!(g.cfg.s("net/size", ""), "7", "the guest's own saved settings stay as they were");
        assert_eq!(g.cfg.f("timer/byo_length", 0.0), 10.0);
        assert!(host.1.borrow().status.starts_with("You are Black, playing Guest: 13x13"), "{}", host.1.borrow().status);
    }
    {
        let mut g = guest.1.borrow_mut();
        for (id, want) in [(FormId::NewGame, vec![("size", "13"), ("komi", "7.5"), ("rules", "chinese"), ("ha", "2")]), (FormId::Clock, vec![("main", "1.0"), ("kind", "Byo-yomi"), ("len", "20"), ("periods", "3")])] {
            g.open_form(id);
            let f = g.form.clone().expect("the dialog opens");
            assert_eq!(f.rows[0].label, "Set by the host.", "{id:?}");
            for (k, v) in want {
                assert_eq!(f.row(k).map(|r| r.text.as_str()), Some(v), "{id:?} {k}");
            }
            assert!(f.rows.iter().all(|r| matches!(r.kind, 1 | 7)), "{id:?}: nothing to edit: {:?}", f.rows.iter().map(|r| (&r.key, r.kind)).collect::<Vec<_>>());
            assert_eq!(f.buttons, vec!["Close".to_string()], "{id:?}");
            g.form_button(0);
            assert!(g.form.is_none(), "{id:?}: Close closes the dialog");
        }
        assert_eq!(g.game.board_size().unwrap(), (13, 13));
        assert_eq!((g.cfg.s("net/size", ""), g.cfg.f("timer/byo_length", 0.0)), ("7".to_string(), 10.0), "the guest's own settings untouched");
    }
    {
        let mut h = host.1.borrow_mut();
        h.open_form(FormId::Clock);
        h.form.as_mut().unwrap().row_mut("main").unwrap().text = "5".into();
        h.form_button(0);
        assert!(h.form.is_none(), "the host's Timer change is accepted");
        assert_eq!(h.cfg.f("timer/main_time", 0.0), 5.0, "saved for the next game");
        assert!(h.status.contains("next network game"), "{}", h.status);
    }
    let clock = |s: &Side| {
        let a = s.1.borrow();
        let c = a.clock_cfg();
        (c.f("timer/main_time", -1.0), c.f("timer/byo_length", -1.0), c.f("timer/byo_periods", -1.0), c.s("timer/kind", "byoyomi"))
    };
    assert_eq!(clock(&host), (1.0, 20.0, 3.0, "byoyomi".to_string()), "the host's running clock is the one the game started with");
    assert_eq!(clock(&host), clock(&guest), "both running clocks the same");
    pump(&[&host, &guest], 0.5, &mut card, || false);
    assert!(!card, "no window showed the controls card by itself");

    assert!(guest.1.borrow_mut().new_game_from_dialog(7, "0.5", 0, "japanese").is_err(), "the guest's New Game is refused");
    assert_eq!(guest.1.borrow().game.board_size().unwrap(), (13, 13));
    host.1.borrow_mut().new_game_from_dialog(9, "5.5", 0, "japanese").unwrap();
    assert!(pump(&[&host, &guest], 10.0, &mut card, || guest.1.borrow().game.board_size().ok() == Some((9, 9))), "the host's new size reached the guest");
    assert_eq!(guest.1.borrow().game.komi(), 5.5);
    assert_eq!(clock(&host).0, 5.0, "the host's new clock from the next game");
    assert_eq!(clock(&host), clock(&guest), "both running clocks the same in the next game");
    assert_eq!(guest.1.borrow().net.as_ref().unwrap().colour, Some(go::sgf::Colour::B), "colours swap in the next game");
    assert!(!card);
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}

#[test]
fn a_busy_port_falls_back_and_says_so() {
    hermetic_home();
    let host = side();
    let guest = side();
    let port = free_port();
    assert_eq!(host.1.borrow_mut().net_host("Host", port, "B", "", "127.0.0.1").unwrap(), port);
    host.1.borrow_mut().net_leave();
    assert_eq!(host.1.borrow_mut().net_host("Host", port, "B", "", "127.0.0.1").unwrap(), port, "hosting again keeps the fixed port");
    host.1.borrow_mut().net_leave();
    std::thread::sleep(Duration::from_millis(100));

    let other_program = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let real = host.1.borrow_mut().net_host("Host", port, "B", "", "127.0.0.1").unwrap();
    assert_ne!(real, port, "a busy port falls back to another");
    let st = host.1.borrow().status.clone();
    assert!(st.contains(&format!("TCP {port} is busy")) && st.contains(&format!("this game is on TCP {real}")), "{st}");
    assert!(host.1.borrow().net_state_text().contains(&format!("TCP {port} was busy")));
    guest.1.borrow_mut().net_join("Guest", "127.0.0.1", real, "").unwrap();
    let mut card = false;
    assert!(pump(&[&host, &guest], 10.0, &mut card, || guest.1.borrow().net_in_game()), "the guest joined on the fallback port");
    drop(other_program);
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}

#[test]
fn the_lobby_hosts_on_gos_fixed_port() {
    hermetic_home();
    assert_eq!(go_ui::together_ui::rules().port, go_ui::net::DEFAULT_PORT as i64, "the lobby's port for Go is Go's fixed one");
    let host = side();
    let port = free_port();
    let mut plan = iq_sgwplay::seats::default_plan(&go_ui::together_ui::rules());
    plan.mode = "host".into();
    plan.port = port as i64;
    host.1.borrow_mut().apply_plan(&plan);
    assert_eq!(host.1.borrow().net.as_ref().map(|n| n.link.port), Some(port), "the plan's port, not a new one");
    host.1.borrow_mut().shutdown();
}

#[test]
fn the_card_holds_only_gos_own_commands() {
    hermetic_home();
    let s = side();
    let t = s.1.borrow().controls_text();
    assert!(t.contains("Click an empty point: play") && !t.contains("D-pad"), "{t}");
    for gone in ["In every game of the suite", "On the pad, in every game", "Y is the next screen", "You are"] {
        assert!(!t.contains(gone), "the card still has {gone:?}");
    }
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
