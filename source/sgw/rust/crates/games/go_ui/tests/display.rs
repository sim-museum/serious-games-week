// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::{App, MainWindow};
use iq_audio::Mode;
use serde_json::json;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn setup() -> (MainWindow, Rc<RefCell<App>>) {
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.set_audio_mode(Mode::Record);
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn click(win: &MainWindow, col: i32, row: i32) {
    let g = win.get_grid() as f32;
    let pos = LogicalPosition::new(win.get_g_x0() + col as f32 * g, win.get_g_y0() - row as f32 * g);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: pos });
    win.window().dispatch_event(WindowEvent::PointerPressed { position: pos, button: PointerEventButton::Left });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: pos, button: PointerEventButton::Left });
}

fn analysed_game(win: &MainWindow, st: &Rc<RefCell<App>>, mv: usize) {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/report_game.sgf")).unwrap();
    {
        let mut a = st.borrow_mut();
        a.load_sgf_bytes(&bytes).unwrap();
        a.nav(-2);
        a.nav(5);
        for _ in 0..mv.saturating_sub(5) {
            a.nav(1);
        }
        a.aids.dots = true;
        a.aids.top = true;
    }
    go_ui::refresh(win, st);
}

#[test]
fn trainer_settings_change_the_picture() {
    hermetic_home();
    let (win, st) = setup();
    analysed_game(&win, &st, 60);
    let dots = |w: &MainWindow| w.get_stones().iter().filter(|s| s.dot.alpha() > 0).count();
    let n_default = dots(&win);
    assert!(n_default >= 1 && n_default <= 3, "dots on the last 3 moves: {n_default}");
    let hints = win.get_hints();
    assert!(hints.row_count() > 0, "top moves from the cached analysis");
    let first = hints.row_data(0).unwrap();
    assert!(first.l1.as_str().starts_with(['+', '-']) || first.l1.as_str().starts_with('0'), "point loss text: {}", first.l1);
    assert!(!first.l2.is_empty(), "visits on the second line");

    st.borrow_mut().cfg.set("trainer/eval_on_show_last", json!(1));
    go_ui::refresh(&win, &st);
    assert!(dots(&win) <= 1);
    st.borrow_mut().cfg.set("trainer/eval_on_show_last", json!(8));
    go_ui::refresh(&win, &st);
    assert!(dots(&win) >= n_default);

    st.borrow_mut().cfg.set("trainer/show_dots", json!([false, false, false, false, false, false]));
    go_ui::refresh(&win, &st);
    assert_eq!(dots(&win), 0, "every class hidden");
    st.borrow_mut().cfg.set("trainer/show_dots", json!([true, true, true, true, true, true]));

    let col_with = |thr: serde_json::Value, st: &Rc<RefCell<App>>, win: &MainWindow| {
        st.borrow_mut().cfg.set("trainer/eval_thresholds", thr);
        let mut seen = vec![];
        st.borrow_mut().nav(-2);
        for _ in 0..80 {
            st.borrow_mut().nav(1);
            go_ui::refresh(win, st);
            seen.extend(win.get_stones().iter().map(|s| s.dot.to_argb_u8()).map(|c| (c.red, c.green, c.blue)));
            seen.extend(win.get_hints().iter().map(|h| h.col.to_argb_u8()).map(|c| (c.red, c.green, c.blue)));
        }
        seen
    };
    let normal = col_with(json!([12, 6, 3, 1.5, 0.5, 0]), &st, &win);
    let strict = col_with(json!([100, 90, 80, 70, 60, 0]), &st, &win);
    assert_ne!(normal, strict, "other thresholds, other classes, other colours");
    assert!(strict.iter().all(|c| *c == (30, 150, 0) || *c == (0, 0, 0)), "all losses below 60: the best class");
    st.borrow_mut().nav(-2);
    st.borrow_mut().nav(5);
    for _ in 0..55 { st.borrow_mut().nav(1); }
    st.borrow_mut().cfg.set("trainer/eval_thresholds", json!([12, 6, 3, 1.5, 0.5, 0]));

    st.borrow_mut().cfg.set("trainer/theme", json!("theme:red-green-colourblind"));
    go_ui::refresh(&win, &st);
    let cb: Vec<_> = win.get_hints().iter().map(|h| h.col.to_argb_u8()).map(|c| (c.red, c.green, c.blue)).collect();
    assert_ne!(cb, normal);
    st.borrow_mut().cfg.set("trainer/theme", json!("theme:normal"));

    {
        let mut a = st.borrow_mut();
        a.cfg.set("trainer/top_moves_show", json!("top_move_visits"));
        a.cfg.set("trainer/top_moves_show_secondary", json!("top_move_nothing"));
    }
    go_ui::refresh(&win, &st);
    let h = win.get_hints().row_data(0).unwrap();
    assert!(h.l2.is_empty() && !h.l1.is_empty() && h.l1.as_str().chars().all(|c| c.is_ascii_digit() || c == 'k' || c == '.'), "visits only: {:?}", h.l1);
    {
        let mut a = st.borrow_mut();
        a.cfg.set("trainer/top_moves_show", json!("top_move_winrate"));
        a.cfg.set("trainer/top_moves_show_secondary", json!("top_move_score"));
    }
    go_ui::refresh(&win, &st);
    let h = win.get_hints().row_data(0).unwrap();
    let wr: f64 = h.l1.as_str().parse().expect("winrate as a number");
    assert!((0.0..=100.0).contains(&wr), "{wr}");
    assert!(h.l2.as_str().parse::<f64>().is_ok(), "score as a number: {}", h.l2);
    {
        let mut a = st.borrow_mut();
        a.cfg.set("trainer/top_moves_show", json!("top_move_nothing"));
        a.cfg.set("trainer/top_moves_show_secondary", json!("top_move_nothing"));
    }
    go_ui::refresh(&win, &st);
    let h = win.get_hints().row_data(0).unwrap();
    assert!(h.l1.is_empty() && h.l2.is_empty(), "no text at all");
}

#[test]
fn rotation_turns_the_board_and_the_clicks() {
    hermetic_home();
    let (win, st) = setup();
    {
        st.borrow_mut().new_game(13, "6.5", 0, "japanese").unwrap();
    }
    go_ui::refresh(&win, &st);
    assert_eq!((win.get_bx(), win.get_by()), (13, 13));
    assert_eq!(win.get_colnames().row_data(0).unwrap().as_str(), "A");
    assert_eq!(win.get_rownames().row_data(0).unwrap().as_str(), "1");
    win.invoke_toggle(8);
    assert_eq!(st.borrow().rotation, 1);
    assert_eq!(win.get_colnames().row_data(0).unwrap().as_str(), "1", "columns carry numbers after a quarter turn");
    assert_eq!(win.get_rownames().row_data(0).unwrap().as_str(), "N", "the letters run up the side: row 0 is column 12");
    click(&win, 2, 5);
    let a = st.borrow();
    let m = a.game.tree.single_move(a.game.current).unwrap().unwrap();
    assert_eq!(m.coords, Some((7, 2)));
    drop(a);
    let s = win.get_stones().row_data(0).unwrap();
    assert_eq!((s.x, s.y), (2, 5));
    for _ in 0..3 {
        win.invoke_toggle(8);
    }
    assert_eq!(st.borrow().rotation, 0, "four quarter turns are the board again");
    let s = win.get_stones().row_data(0).unwrap();
    assert_eq!((s.x, s.y), (7, 2));
    win.invoke_toggle(8);
    st.borrow_mut().new_game(19, "6.5", 0, "japanese").unwrap();
    assert_eq!(st.borrow().rotation, 0);
}

#[test]
fn continuous_analysis_toggle_and_space_key() {
    hermetic_home();
    let (win, st) = setup();
    assert!(!st.borrow().pondering);
    win.window().dispatch_event(WindowEvent::KeyPressed { text: " ".into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: " ".into() });
    assert!(st.borrow().pondering, "Space starts continuous analysis");
    assert!(st.borrow().aids.top, "which also shows the top moves");
    assert!(win.get_pondering());
    win.invoke_toggle(9);
    assert!(!st.borrow().pondering);
}

#[test]
fn stone_and_capture_sounds_follow_timer_sound() {
    hermetic_home();
    let (win, st) = setup();
    click(&win, 3, 3);
    let log = st.borrow().audio.log();
    assert_eq!(log.len(), 1);
    assert!(log[0].starts_with("stone") && log[0].ends_with(".wav@1"), "{log:?}");
    st.borrow_mut().cfg.set("timer/sound", json!(false));
    st.borrow().audio.clear_log();
    click(&win, 12, 12);
    assert!(st.borrow().audio.log().is_empty(), "timer/sound off silences the moves");
}

#[test]
fn capture_plays_the_capture_sound() {
    hermetic_home();
    let (win, st) = setup();
    click(&win, 1, 0);
    click(&win, 0, 0);
    st.borrow().audio.clear_log();
    click(&win, 0, 1);
    assert_eq!(st.borrow().audio.log(), vec!["capturing.wav@1".to_string()]);
}

#[test]
fn clock_countdown_and_minimum_time_events() {
    hermetic_home();
    use go_ui::clock::{Timer, TimerEvent};
    let mut cfg = go_ui::settings::Config::defaults();
    cfg.set("timer/main_time", json!(0));
    cfg.set("timer/byo_length", json!(30));
    cfg.set("timer/byo_periods", json!(5));
    cfg.set("timer/minimal_use", json!(10));
    let mut t = Timer::new();
    t.paused = false;
    let t0 = Instant::now();
    let mut ev = vec![];
    let mut now = t0;
    for _ in 0..210 {
        t.tick_at(now, &cfg, 1, true, 0, true);
        ev.extend(t.events.drain(..));
        now += Duration::from_millis(150);
    }
    let boings = ev.iter().filter(|e| matches!(e, TimerEvent::MinimumTimePassed)).count();
    assert_eq!(boings, 1, "boing once, when minimal_use seconds have passed: {ev:?}");
    let starts: Vec<_> = ev.iter().filter(|e| matches!(e, TimerEvent::CountdownStart { .. })).collect();
    assert_eq!(starts.len(), 1, "the countdown starts once in the last 5 s: {ev:?}");
    assert!(matches!(starts[0], TimerEvent::CountdownStart { volume } if (*volume - 0.5).abs() < 1e-6), "quiet while periods remain");
    assert_eq!(t.periods_used[0], 1, "the period ran out: one used");
    ev.clear();
    for _ in 0..170 {
        t.tick_at(now, &cfg, 1, true, 0, true);
        now += Duration::from_millis(150);
    }
    t.events.clear();
    t.tick_at(now, &cfg, 2, true, 0, true);
    assert!(t.events.iter().all(|e| !matches!(e, TimerEvent::CountdownStart { .. })));
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
