// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::timelimit::{differ, handicap_colour, TimeLimit};
use go_ui::clock::{limit_line, Timer};
use go_ui::forms::FormId;
use go_ui::settings::Config;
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

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("go_ui_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn cfg_with(kv: &[(&str, serde_json::Value)]) -> Config {
    let mut c = Config::defaults();
    c.set("timer/sound", json!(false));
    for (k, v) in kv {
        c.set(k, v.clone());
    }
    c
}

fn handicap_cfg() -> Config {
    cfg_with(&[
        ("timer/kind", json!("byoyomi")),
        ("timer/main_time", json!(1)),
        ("timer/byo_length", json!(10)),
        ("timer/byo_periods", json!(3)),
        ("timer/handicap_on", json!(true)),
        ("timer/handicap_colour", json!("W")),
        ("timer/handicap_main_time", json!(0)),
        ("timer/handicap_byo_length", json!(5)),
        ("timer/handicap_byo_periods", json!(1)),
    ])
}

fn run(t: &mut Timer, now: &mut Instant, cfg: &Config, node: usize, next: usize, secs: f64) {
    let steps = (secs / 0.1).round() as usize;
    for _ in 0..=steps {
        t.tick_at(*now, cfg, node, true, next, true);
        *now += Duration::from_millis(100);
    }
}

#[test]
fn settings_round_trip_and_an_old_file_has_no_time_handicap() {
    hermetic_home();
    let d = tmp("time_handicap_settings");
    let p = d.join("go.toml");
    std::fs::write(&p, "[timer]\nmain_time = 10\nbyo_length = 30\nbyo_periods = 5\nkind = \"byoyomi\"\n").unwrap();
    let c = Config::load(&p);
    assert_eq!(handicap_colour(&c), None, "an old file: no time handicap");
    let l = TimeLimit::both(&c);
    assert!(!differ(&l));
    assert_eq!(l[0].text(), "10 min + 5 x 30 s");
    let mut a = App::new();
    a.cfg = c;
    a.open_form(FormId::Clock);
    let f = a.form.clone().unwrap();
    assert_eq!(f.row("hcap").map(|r| r.text.as_str()), Some("None"));
    assert!(f.row("hmain").is_none(), "no second set of fields without a handicap");
    a.form.as_mut().unwrap().row_mut("main").unwrap().text = "12".into();
    let row = f.rows.iter().position(|r| r.key == "hcap").unwrap();
    a.form_choice(row, 2);
    let f = a.form.clone().unwrap();
    assert_eq!(f.row("hcap").map(|r| r.text.as_str()), Some("Different time for White"));
    assert_eq!(f.text("main"), "12", "the typed main time stays");
    let labels: Vec<&str> = f.rows.iter().filter(|r| r.key.starts_with('h') && r.key != "hcap").map(|r| r.label.as_str()).collect();
    assert_eq!(labels, ["White: main time (minutes)", "White: byo-yomi length (seconds)", "White: byo-yomi periods", "White: Canadian stones per period", "White: Canadian period (minutes)"]);
    for (k, v) in [("hmain", "3"), ("hlen", "10"), ("hperiods", "2")] {
        a.form.as_mut().unwrap().row_mut(k).unwrap().text = v.into();
    }
    a.form_button(0);
    assert!(a.form.is_none(), "accepted");
    let c2 = Config::load(&p);
    assert_eq!(handicap_colour(&c2), Some(1));
    assert_eq!((c2.f("timer/handicap_main_time", -1.0), c2.f("timer/handicap_byo_length", -1.0), c2.f("timer/handicap_byo_periods", -1.0)), (3.0, 10.0, 2.0));
    let l = TimeLimit::both(&c2);
    assert_eq!((l[0].text(), l[1].text()), ("12 min + 5 x 30 s".to_string(), "3 min + 2 x 10 s".to_string()));
    assert_eq!(a.game.tree.node(0).get("WTL"), Some("3 min + 2 x 10 s"));
    a.open_form(FormId::Clock);
    a.form.as_mut().unwrap().row_mut("hperiods").unwrap().text = "x".into();
    a.form_button(0);
    assert!(a.form.is_some(), "a bad value keeps the form open");
    a.close_form();
    a.open_form(FormId::Clock);
    let row = a.form.as_ref().unwrap().rows.iter().position(|r| r.key == "hcap").unwrap();
    a.form_choice(row, 1);
    assert!(a.form.as_ref().unwrap().row("hmain").is_none(), "the second set of fields goes");
    a.form_button(0);
    let c3 = Config::load(&p);
    assert_eq!(handicap_colour(&c3), None);
    assert!(!differ(&TimeLimit::both(&c3)));
    assert_eq!(c3.f("timer/handicap_main_time", -1.0), 3.0);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn each_clock_runs_on_its_own_limits() {
    hermetic_home();
    let cfg = handicap_cfg();
    assert_eq!(limit_line(&cfg, 0).as_deref(), Some("1 min + 3 x 10 s"));
    assert_eq!(limit_line(&cfg, 1).as_deref(), Some("1 x 5 s"));
    assert_eq!(limit_line(&cfg_with(&[("timer/main_time", json!(1))]), 0), None, "no handicap: no extra line");
    let mut t = Timer::new();
    let mut now = Instant::now();
    run(&mut t, &mut now, &cfg, 0, 0, 4.0);
    let b = t.side_clock(&cfg, 0, 0);
    assert_eq!((b.big.as_str(), b.caption.as_str(), b.total), ("0:56", "Main time, then 3 x 0:10", 3));
    let w = t.side_clock(&cfg, 1, 0);
    assert_eq!((w.big.as_str(), w.caption.as_str(), w.left, w.total), ("0:05", "Byo-yomi: the last period", 1, 1));
    assert!(t.short_of_time(&cfg, 1) && !t.short_of_time(&cfg, 0));
    run(&mut t, &mut now, &cfg, 1, 1, 4.0);
    assert_eq!(t.flagged, None, "4 s of White's 5");
    assert_eq!(t.side_text(&cfg, 1, 1), "0:01 x1");
    assert_eq!(t.side_text(&cfg, 0, 1), "0:56", "Black's main time stood still");
    run(&mut t, &mut now, &cfg, 1, 1, 2.0);
    assert_eq!(t.flagged, Some(1), "White's own 5 seconds ran out");
    let mut t = Timer::new();
    let mut now = Instant::now();
    let mut both_byo = cfg.clone();
    both_byo.set("timer/main_time", json!(0));
    run(&mut t, &mut now, &both_byo, 0, 0, 6.0);
    assert_eq!((t.flagged, t.periods_used[0]), (None, 0), "Black's 10-second period");
    let can = cfg_with(&[
        ("timer/kind", json!("canadian")),
        ("timer/main_time", json!(0)),
        ("timer/canadian_stones", json!(4)),
        ("timer/canadian_minutes", json!(2)),
        ("timer/handicap_on", json!(true)),
        ("timer/handicap_colour", json!("B")),
        ("timer/handicap_canadian_stones", json!(2)),
        ("timer/handicap_canadian_minutes", json!(1)),
    ]);
    let t = Timer::new();
    let (b, w) = (t.side_clock(&can, 0, 1), t.side_clock(&can, 1, 1));
    assert_eq!((b.big.as_str(), b.total, w.big.as_str(), w.total), ("1:00", 2, "2:00", 4));
    assert_eq!(limit_line(&can, 0).as_deref(), Some("2 stones in 1 min"));
    let mut a = App::new();
    a.cfg = cfg;
    let faces = go_ui::clock_faces(&a);
    assert_eq!((faces[0].limit.as_str(), faces[1].limit.as_str()), ("1 min + 3 x 10 s", "1 x 5 s"));
    a.cfg = cfg_with(&[]);
    assert!(go_ui::clock_faces(&a).iter().all(|f| f.limit.is_empty()), "no handicap: the usual stage line");
}

#[test]
fn the_sgf_and_the_report_state_each_sides_time() {
    hermetic_home();
    let mut a = App::new();
    a.cfg = handicap_cfg();
    a.new_game(9, "6.5", 0, "japanese").unwrap();
    let sgf = a.save_sgf_text().unwrap();
    assert!(sgf.contains("OT[Black: 1 min + 3 x 10 s; White: 1 x 5 s]"), "{sgf}");
    assert!(sgf.contains("BTL[1 min + 3 x 10 s]") && sgf.contains("WTL[1 x 5 s]"), "{sgf}");
    assert!(!sgf.contains("TM["), "the main times differ: no single TM: {sgf}");
    let mut b = App::new();
    b.load_sgf_bytes(sgf.as_bytes()).unwrap();
    b.open_form(FormId::Report);
    let f = b.form.clone().unwrap();
    assert!(f.rows.iter().any(|r| r.label == "Time handicap: Black 1 min + 3 x 10 s, White 1 x 5 s."), "{:?}", f.rows.iter().map(|r| &r.label).collect::<Vec<_>>());
    b.cfg = cfg_with(&[]);
    assert!(b.save_sgf_text().unwrap().contains("WTL[1 x 5 s]"));
    let mut c = App::new();
    c.cfg = cfg_with(&[("timer/main_time", json!(10)), ("timer/byo_length", json!(30)), ("timer/byo_periods", json!(5)), ("timer/kind", json!("byoyomi"))]);
    c.new_game(9, "6.5", 0, "japanese").unwrap();
    let sgf = c.save_sgf_text().unwrap();
    assert!(sgf.contains("TM[600]") && sgf.contains("OT[5x30 byo-yomi]") && !sgf.contains("BTL["), "{sgf}");
    c.open_form(FormId::Report);
    assert!(!c.form.as_ref().unwrap().rows.iter().any(|r| r.label.starts_with("Time handicap")));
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

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn texts(c: &Config) -> [String; 2] {
    let l = TimeLimit::both(c);
    [l[0].text(), l[1].text()]
}

#[test]
fn the_hosts_time_handicap_reaches_the_guest() {
    hermetic_home();
    let host = side();
    let guest = side();
    {
        let mut h = host.1.borrow_mut();
        for (k, v) in [
            ("net/size", json!("9")),
            ("timer/kind", json!("byoyomi")),
            ("timer/main_time", json!(10)),
            ("timer/byo_length", json!(30)),
            ("timer/byo_periods", json!(5)),
            ("timer/handicap_on", json!(true)),
            ("timer/handicap_colour", json!("B")),
            ("timer/handicap_main_time", json!(2)),
            ("timer/handicap_byo_length", json!(10)),
            ("timer/handicap_byo_periods", json!(1)),
        ] {
            h.cfg.set(k, v);
        }
    }
    {
        let mut g = guest.1.borrow_mut();
        g.cfg.set("timer/handicap_on", json!(true));
        g.cfg.set("timer/handicap_colour", json!("W"));
        g.cfg.set("timer/handicap_main_time", json!(99));
    }
    let port = free_port();
    host.1.borrow_mut().net_host("Host", port, "B", "", "127.0.0.1").unwrap();
    guest.1.borrow_mut().net_join("Guest", "127.0.0.1", port, "").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()), "both in the game");
    let want = ["2 min + 1 x 10 s".to_string(), "10 min + 5 x 30 s".to_string()];
    for s in [&host, &guest] {
        let mut a = s.1.borrow_mut();
        assert_eq!(texts(a.clock_cfg()), want, "both clocks run on the host's handicap");
        let faces = go_ui::clock_faces(&a);
        assert_eq!((faces[0].limit.to_string(), faces[1].limit.to_string()), (want[0].clone(), want[1].clone()));
        let sgf = a.save_sgf_text().unwrap();
        assert!(sgf.contains("BTL[2 min + 1 x 10 s]") && sgf.contains("WTL[10 min + 5 x 30 s]"), "{sgf}");
    }
    {
        let mut g = guest.1.borrow_mut();
        assert!(g.status.ends_with("Japanese rules, time handicap: Black 2 min + 1 x 10 s, White 10 min + 5 x 30 s."), "{}", g.status);
        assert_eq!(g.cfg.f("timer/handicap_main_time", 0.0), 99.0, "the guest's own settings untouched");
        g.open_form(FormId::Clock);
        let f = g.form.clone().unwrap();
        assert_eq!((f.text("hblack"), f.text("hwhite")), (want[0].clone(), want[1].clone()), "the guest's Timer form shows each side's time");
        g.close_form();
    }
    host.1.borrow_mut().cfg.set("timer/handicap_on", json!(false));
    host.1.borrow_mut().new_game_from_dialog(9, "5.5", 0, "japanese").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || guest.1.borrow().game.komi() == 5.5), "the host's next game reached the guest");
    for s in [&host, &guest] {
        let a = s.1.borrow();
        assert_eq!(texts(a.clock_cfg()), [want[1].clone(), want[1].clone()], "no handicap in the next game");
        assert_eq!(a.game.tree.node(0).get("BTL"), None);
        assert!(go_ui::clock_faces(&a).iter().all(|f| f.limit.is_empty()));
    }
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}

#[test]
fn a_start_message_without_the_field_means_no_handicap() {
    use go_ui::net::TableSettings;
    assert_eq!(TableSettings::time_handicap_from_json(None), None);
    assert_eq!(TableSettings::time_handicap_from_json(Some(&serde_json::Value::Null)), None);
    assert_eq!(TableSettings::time_handicap_from_json(Some(&json!({"colour": "X", "clock": [1, 2, 3]}))), None);
    let ts = TableSettings::from_cfg(&handicap_cfg());
    let j = ts.time_handicap_json();
    assert_eq!(j, json!({"colour": "W", "clock": [0.0, 5.0, 1], "overtime": ["byoyomi"]}));
    assert_eq!(TableSettings::time_handicap_from_json(Some(&j)), ts.time_handicap);
    assert_eq!(TableSettings::from_cfg(&cfg_with(&[])).time_handicap_json(), serde_json::Value::Null);
}
