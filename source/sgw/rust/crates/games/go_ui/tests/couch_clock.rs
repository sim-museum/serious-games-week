// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go::sgf::Colour;
use go_ui::clock::Timer;
use go_ui::forms::FormId;
use go_ui::{App, MainWindow};
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use serde_json::json;
use slint::{ComponentHandle, LogicalSize};

type Side = (MainWindow, Rc<RefCell<App>>);

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn side(pads: &SharedPads) -> Side {
    if !INIT.get() {
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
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

fn couch_plan() -> Plan {
    let json = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"gilrs:1","screen":1,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;
    Plan::from_json(json).unwrap()
}

fn couch_pair(host_clock: impl Fn(&mut App), guest_clock: impl Fn(&mut App)) -> (Side, Side) {
    let pads = SharedPads::new();
    pads.plug("gilrs:1", "Pad two");
    let host = side(&pads);
    let guest = side(&pads);
    host_clock(&mut host.1.borrow_mut());
    guest_clock(&mut guest.1.borrow_mut());
    host.1.borrow_mut().apply_plan(&couch_plan());
    let (seat, h, port, token) = host.1.borrow().started_players[0].clone();
    let env = iq_sgwplay::local::copy_env(&seat, &h, port, &token);
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let role = iq_sgwplay::local::child_role_with(&get, 47830).unwrap();
    assert!(guest.1.borrow_mut().start_child_role(Some(role)));
    let ok = pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game());
    assert!(ok, "the couch game started: {:?} / {:?}", host.1.borrow().net_log, guest.1.borrow().net_log);
    assert!(host.1.borrow().couch() && guest.1.borrow().couch());
    (host, guest)
}

fn byo(a: &mut App, main: f64, len: f64, periods: i64) {
    a.cfg.set("timer/kind", json!("byoyomi"));
    a.cfg.set("timer/main_time", json!(main));
    a.cfg.set("timer/byo_length", json!(len));
    a.cfg.set("timer/byo_periods", json!(periods));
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
    let steps = (secs / 0.1).round() as usize;
    for _ in 0..=steps {
        t.tick_at(*now, cfg, node, true, next, true);
        *now += Duration::from_millis(100);
    }
}

#[test]
fn each_colour_has_its_own_main_time() {
    hermetic_home();
    let cfg = cfg_with(&[("timer/main_time", json!(1)), ("timer/byo_length", json!(30)), ("timer/byo_periods", json!(5))]);
    let mut t = Timer::new();
    t.paused = false;
    let mut now = Instant::now();
    run(&mut t, &mut now, &cfg, 1, 0, 40.0);
    assert!((t.main_used[0] - 40.0).abs() < 0.3, "Black used 40 s: {:?}", t.main_used);
    run(&mut t, &mut now, &cfg, 2, 1, 1.0);
    assert!(t.main_used[1] < 1.2 && t.text() == "0:59", "White's main time is its own: {} {:?}", t.text(), t.main_used);
    assert_eq!(t.side_text(&cfg, 0, 1), "0:20");
    assert!(t.flagged.is_none());
}

#[test]
fn byo_yomi_last_period_out_loses_on_time() {
    hermetic_home();
    let cfg = cfg_with(&[("timer/main_time", json!(0)), ("timer/byo_length", json!(10)), ("timer/byo_periods", json!(2))]);
    let mut t = Timer::new();
    t.paused = false;
    let mut now = Instant::now();
    run(&mut t, &mut now, &cfg, 1, 0, 15.0);
    assert_eq!((t.periods_used[0], t.flagged), (1, None), "one period used, one left");
    assert_eq!(t.side_text(&cfg, 0, 0), "0:05 x1");
    run(&mut t, &mut now, &cfg, 1, 0, 6.0);
    assert_eq!(t.flagged, Some(0), "Black's last period ran out");
    assert!(t.timed_out() && t.periods_text() == "0");
    assert_eq!(t.side_text(&cfg, 0, 0), "out of time");
    let used = t.periods_used;
    run(&mut t, &mut now, &cfg, 1, 0, 30.0);
    assert_eq!(t.periods_used, used);
}

#[test]
fn canadian_overtime_counts_stones_and_runs_out() {
    hermetic_home();
    let cfg = cfg_with(&[("timer/main_time", json!(0)), ("timer/kind", json!("canadian")), ("timer/canadian_stones", json!(3)), ("timer/canadian_minutes", json!(1))]);
    assert!(go_ui::clock::canadian(&cfg));
    let mut t = Timer::new();
    t.paused = false;
    let mut now = Instant::now();
    let mut node = 1;
    for _ in 0..2 {
        run(&mut t, &mut now, &cfg, node, 0, 20.0);
        node += 1;
        run(&mut t, &mut now, &cfg, node, 1, 0.0);
        node += 1;
    }
    assert_eq!(t.canadian_stones[0], 2);
    assert!((t.canadian_used[0] - 40.0).abs() < 0.5, "{:?}", t.canadian_used);
    assert_eq!(t.side_text(&cfg, 0, 1), "0:20 for 1 stone");
    run(&mut t, &mut now, &cfg, node, 0, 10.0);
    node += 1;
    run(&mut t, &mut now, &cfg, node, 1, 0.0);
    node += 1;
    assert_eq!((t.canadian_stones[0], t.canadian_used[0]), (0, 0.0), "a new period");
    assert_eq!(t.side_text(&cfg, 0, 1), "1:00 for 3 stones");
    run(&mut t, &mut now, &cfg, node, 0, 61.0);
    assert_eq!(t.flagged, Some(0));
    assert_eq!(t.periods_text(), "0");
    let mut u = Timer::new();
    u.paused = false;
    run(&mut u, &mut now, &cfg, 5, 0, 1.0);
    run(&mut u, &mut now, &cfg, 4, 1, 1.0);
    assert_eq!(u.canadian_stones, [0, 0]);
}

#[test]
fn a_local_game_ends_on_time() {
    hermetic_home();
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let s = side(&pads);
    {
        let mut a = s.1.borrow_mut();
        byo(&mut a, 0.0, 1.0, 1);
        a.set_player(Colour::B, false, false, None);
        a.set_player(Colour::W, false, false, None);
        assert!(!a.timer.paused, "PO 12-14: the clock runs from the start, without a press");
    }
    assert!(pump(&[&s], 5.0, || s.1.borrow().end_result().is_some()), "the game ended on time");
    let a = s.1.borrow();
    assert_eq!(a.end_result().as_deref(), Some("W+T"));
    assert_eq!(a.status, "Black ran out of time: W+T");
    assert!(a.timer.paused);
    assert!(a.couch_aids_line().is_empty() && a.couch_clock_line().is_empty() && a.couch_player_texts(Colour::B).is_none());
}

#[test]
fn clock_form_offers_canadian_and_saves_it() {
    hermetic_home();
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let s = side(&pads);
    let mut a = s.1.borrow_mut();
    a.open_form(FormId::Clock);
    let f = a.form.clone().unwrap();
    let kind = f.rows.iter().position(|r| r.key == "kind").unwrap();
    assert_eq!(f.rows[kind].text, "Byo-yomi", "byo-yomi is the default");
    a.form_choice(kind, 1);
    let cs = f.rows.iter().position(|r| r.key == "cstones").unwrap();
    let cm = f.rows.iter().position(|r| r.key == "cmin").unwrap();
    a.form_edit(cs, "15");
    a.form_edit(cm, "10");
    a.form_button(0);
    assert!(a.form.is_none(), "the form closed");
    assert_eq!((a.cfg.s("timer/kind", ""), a.cfg.f("timer/canadian_stones", 0.0), a.cfg.f("timer/canadian_minutes", 0.0)), ("canadian".to_string(), 15.0, 10.0));
    a.open_form(FormId::Clock);
    assert_eq!(a.form.as_ref().unwrap().rows[kind].text, "Canadian", "the form shows the saved kind");
    let ts = go_ui::net::TableSettings::from_cfg(&a.cfg);
    assert!(ts.text().ends_with("clock 15 stones in 10 min"), "{}", ts.text());
    a.form_edit(cs, "0");
    a.form_button(0);
    assert!(a.form.is_some(), "the form stays open with its error");
    drop(a);
    go_ui::refresh(&s.0, &s.1);
    assert!(s.0.get_dialog_error().contains("at least one stone"), "{}", s.0.get_dialog_error());
}

#[test]
fn couch_aids_are_each_players_own_and_the_other_window_never_lists_them() {
    hermetic_home();
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (host, guest) = couch_pair(|a| byo(a, 10.0, 30.0, 5), |_| {});
    {
        let mut h = host.1.borrow_mut();
        h.aids = Default::default();
        h.aids.top = true;
        h.aids.own = true;
    }
    guest.1.borrow_mut().aids = Default::default();
    for s in [&host, &guest] {
        let mut a = s.1.borrow_mut();
        a.timer.paused = true;
        a.timer.main_used = [0.0; 2];
    }
    let peer = |a: &go_ui::App| a.net.as_ref().and_then(|n| n.peer_aids.clone());
    assert!(pump(&[&host, &guest], 5.0, || peer(&guest.1.borrow()) == Some(vec!["own".to_string(), "top".to_string()])), "{:?}", peer(&guest.1.borrow()));
    assert_eq!(guest.1.borrow().couch_aids_line(), "Aids on (only you see this): none.");
    assert_eq!(host.1.borrow().couch_aids_line(), "Aids on (only you see this): hints, territory.");
    {
        let g = guest.1.borrow();
        assert!(!g.aids.top && !g.aids.own && !g.aids.wants_engine(), "Black's aids do not turn on in White's window");
    }
    guest.1.borrow_mut().aids.policy = true;
    assert!(pump(&[&host, &guest], 5.0, || peer(&host.1.borrow()) == Some(vec!["policy".to_string()])), "{:?}", peer(&host.1.borrow()));
    assert!(!host.1.borrow().aids.policy, "White's policy does not show on Black's board");
    assert_eq!(host.1.borrow().couch_aids_line(), "Aids on (only you see this): hints, territory.");
    assert_eq!(guest.1.borrow().couch_aids_line(), "Aids on (only you see this): policy.");
    assert_eq!(guest.1.borrow().couch_clock_line(), "Clock: Black 10:00, White 10:00 (paused)");
    let human = host.1.borrow().player_texts(go::sgf::Colour::W).0;
    go_ui::refresh(&host.0, &host.1);
    assert_eq!((host.0.get_name_b().as_str(), host.0.get_sub_b().as_str()), ("Ann  10:00", "Aids: hints, territory"));
    assert_eq!((host.0.get_name_w().as_str(), host.0.get_sub_w().as_str()), ("Pad player  10:00", human.as_str()));
    go_ui::refresh(&guest.0, &guest.1);
    assert_eq!((guest.0.get_name_b().as_str(), guest.0.get_sub_b().as_str()), ("Ann  10:00", human.as_str()));
    assert_eq!((guest.0.get_name_w().as_str(), guest.0.get_sub_w().as_str()), ("Pad player  10:00", "Aids: policy"));
    assert!(guest.1.borrow().pad_is_guest("gilrs:1") && guest.1.borrow().pad_owns_aids("gilrs:1"));
}

#[test]
fn couch_analysis_panel_is_off_and_each_players_own() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (host, guest) = couch_pair(|_| {}, |_| {});
    for s in [&host, &guest] {
        go_ui::refresh(&s.0, &s.1);
        assert!(!s.1.borrow().analysis_shown() && !s.0.get_analysis_shown() && s.0.get_analysis_switch(), "hidden at the start, with its switch");
    }
    guest.1.borrow_mut().toggle_panel_aid();
    let peer = |a: &go_ui::App| a.net.as_ref().and_then(|n| n.peer_aids.clone());
    assert!(pump(&[&host, &guest], 5.0, || peer(&host.1.borrow()) == Some(vec!["analysis".to_string()])), "{:?}", peer(&host.1.borrow()));
    assert_eq!(host.1.borrow().couch_aids_line(), "Aids on (only you see this): none.");
    assert!(guest.1.borrow().analysis_shown() && !host.1.borrow().analysis_shown(), "White's panel only");
    go_ui::refresh(&host.0, &host.1);
    assert!(!host.0.get_analysis_shown());
}

#[test]
fn couch_clock_runs_in_both_windows_and_ends_on_time() {
    hermetic_home();
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let canadian = |a: &mut App| {
        byo(a, 1.0, 30.0, 5);
        a.cfg.set("timer/kind", json!("canadian"));
        a.cfg.set("timer/canadian_stones", json!(10));
        a.cfg.set("timer/canadian_minutes", json!(5));
    };
    let (host, guest) = couch_pair(canadian, |a| byo(a, 0.0, 20.0, 3));
    {
        let g = guest.1.borrow();
        assert!(go_ui::clock::canadian(g.clock_cfg()), "the guest's clock is the host's Canadian");
        assert!(g.status.contains("clock 1 min + 10 stones in 5 min"), "{}", g.status);
    }
    assert!(!host.1.borrow().timer.paused && !guest.1.borrow().timer.paused, "the clock runs from the start");
    host.1.borrow_mut().toggle_clock_pause();
    assert!(pump(&[&host, &guest], 5.0, || guest.1.borrow().timer.paused), "the pause travels");
    host.1.borrow_mut().toggle_clock_pause();
    assert!(pump(&[&host, &guest], 5.0, || !guest.1.borrow().timer.paused), "the start travels");
    pump(&[&host, &guest], 0.6, || false);
    assert!(host.1.borrow_mut().play_at(3, 3));
    let used = host.1.borrow().timer.main_used[0];
    assert!(used > 0.4, "Black's clock ran: {used}");
    assert!(pump(&[&host, &guest], 5.0, || guest.1.borrow().game.current != 0), "the move arrived");
    assert_eq!(guest.1.borrow().timer.main_used[0], used, "the mover's own clock came with the move");
    {
        let (h, g) = (host.1.borrow(), guest.1.borrow());
        assert_eq!(g.timer.side_text(g.clock_cfg(), 0, 1), h.timer.side_text(h.clock_cfg(), 0, 1), "both windows show Black's time alike");
        assert!(g.couch_clock_line().starts_with("Clock: Black ") && g.couch_clock_line().contains(", White "), "{}", g.couch_clock_line());
    }
    {
        let mut h = host.1.borrow_mut();
        byo(&mut h, 0.0, 1.0, 1);
        h.net_new_game_requested();
    }
    assert!(pump(&[&host, &guest], 5.0, || guest.1.borrow().net.as_ref().and_then(|n| n.colour) == Some(Colour::B) && guest.1.borrow().game.current == 0));
    assert!(!host.1.borrow().timer.paused && !guest.1.borrow().timer.paused);
    assert!(guest.1.borrow_mut().play_at(2, 2));
    assert!(pump(&[&host, &guest], 8.0, || guest.1.borrow().end_result().is_some() && host.1.borrow().end_result().is_some()), "the game ended on time in both windows: {:?} / {:?}", host.1.borrow().net_log, guest.1.borrow().net_log);
    assert_eq!(host.1.borrow().end_result().as_deref(), Some("B+T"));
    assert_eq!(guest.1.borrow().end_result().as_deref(), Some("B+T"));
    assert!(host.1.borrow().status.starts_with("You ran out of time"), "{}", host.1.borrow().status);
    assert!(guest.1.borrow().status.contains("ran out of time -- you win (B+T)"), "{}", guest.1.borrow().status);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
