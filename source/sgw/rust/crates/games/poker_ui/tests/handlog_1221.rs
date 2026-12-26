// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use iq_ui::scroll::Cmd;
use poker_ui::handlog::{HandLog, PAD_X, ROW_H, BAR_W, INDENT};
use poker_ui::{App, MainWindow};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model, SharedString};

fn mono(t: &str, _hot: bool) -> f32 {
    t.chars().count() as f32 * 17.0 * 0.602
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

fn hand(n: usize) -> Vec<String> {
    (0..n).map(|i| if i % 3 == 0 { format!("Bot {i} raises to ${}", 20 * i) } else { format!("Seat {i} calls ${i}0 and the long entry goes on: K\u{2660} Q\u{2665}") }).collect()
}

const H: (i64, i64) = (1, -1);

fn log_at(w: f32, scale: f32) -> HandLog {
    let mut l = HandLog::new();
    l.set_size(w, 70.0, scale, mono);
    l
}

fn whole(v: f32, scale: f32) -> bool {
    ((v * scale) - (v * scale).round()).abs() < 1e-3
}

#[test]
fn entries_wrap_by_words_inside_the_pane_at_every_width() {
    for w in [250.0f32, 584.0, 1184.0, 2824.0] {
        let mut l = log_at(w, 1.0);
        let e = hand(12);
        l.set_entries(H, &e, mono);
        let rows = l.rows();
        assert!(rows.len() >= e.len(), "{w}: every entry has a row");
        for (i, t) in e.iter().enumerate() {
            let words: Vec<&str> = rows.iter().filter(|r| r.entry == i).flat_map(|r| r.text.split_whitespace()).collect();
            assert_eq!(words, t.split_whitespace().collect::<Vec<_>>(), "{w}: entry {i}");
            assert!(!rows.iter().find(|r| r.entry == i).unwrap().cont, "an entry starts unindented");
        }
        for r in rows {
            let room = w - 2.0 * PAD_X - BAR_W - if r.cont { INDENT } else { 0.0 };
            assert!(mono(&r.text, r.hot) <= room || !r.text.contains(' '), "{w}: row {:?} is {} wide in {room}", r.text, mono(&r.text, r.hot));
        }
        if w >= 1184.0 {
            assert_eq!(rows.len(), e.len(), "{w}: wide enough for one row each");
        }
    }
}

#[test]
fn the_newest_entry_is_on_show_while_entries_arrive() {
    for scale in [1.0f32, 1.25, 1.5, 2.0] {
        let mut l = log_at(584.0, scale);
        for n in 1..=30 {
            l.set_entries(H, &hand(n), mono);
            assert!(l.following(), "{scale}: follows");
            assert_eq!(l.offset(), l.max(), "{scale}: at the end after {n}");
            assert!(whole(l.offset(), scale), "{scale}: offset {} on a whole physical pixel", l.offset());
            let last_bottom = l.rows().len() as f32 * ROW_H - l.offset();
            assert!(last_bottom <= l.view_h() + 0.5 && last_bottom >= l.view_h() - ROW_H - 0.5 || l.max() == 0.0, "{scale}: newest row ends at {last_bottom} of {}", l.view_h());
        }
    }
}

#[test]
fn scrolled_up_it_stays_while_entries_arrive_and_end_follows_again() {
    let mut l = log_at(584.0, 1.25);
    l.set_entries(H, &hand(20), mono);
    let end = l.offset();
    assert!(l.apply(Cmd::Page(-1.0)));
    assert!(!l.following(), "scrolled up: no longer following");
    let up = l.offset();
    assert!(up < end && whole(up, 1.25));
    for n in 21..=26 {
        l.set_entries(H, &hand(n), mono);
        assert_eq!(l.offset(), up, "the view does not move by itself");
        assert!(!l.following());
    }
    l.apply(Cmd::Page(1.0));
    let down = l.offset();
    l.apply(Cmd::Page(-1.0));
    assert_eq!(l.offset(), up);
    l.apply(Cmd::Page(1.0));
    assert_eq!(l.offset(), down);
    l.apply(Cmd::Top);
    assert_eq!(l.offset(), 0.0);
    assert!(!l.following());
    l.apply(Cmd::Bottom);
    assert!(l.following() && l.offset() == l.max());
    l.set_entries(H, &hand(30), mono);
    assert_eq!(l.offset(), l.max(), "following again: the newest is on show");
    l.apply(Cmd::Wheel(120.0));
    assert!(!l.following());
    for _ in 0..10 {
        l.apply(Cmd::Wheel(-60.0));
    }
    assert!(l.following(), "back at the end by the wheel");
}

#[test]
fn a_new_hand_starts_at_its_end_and_a_resize_keeps_the_view() {
    let mut l = log_at(584.0, 1.0);
    l.set_entries(H, &hand(20), mono);
    l.apply(Cmd::Top);
    assert!(!l.following());
    l.set_entries((2, -1), &s(&["Hand 2", "Seat 1 posts the small blind $1", "Seat 2 posts the big blind $2", "Bot 3 calls $2"]), mono);
    assert!(l.following());
    assert_eq!(l.offset(), l.max());
    l.set_entries((2, -1), &hand(20), mono);
    l.apply(Cmd::Top);
    assert!(!l.following());
    l.set_entries((3, -1), &hand(20), mono);
    assert!(l.following() && l.offset() == l.max() && l.max() > 0.0);
    l.set_entries((4, -1), &hand(25), mono);
    for w in [300.0f32, 1184.0, 584.0, 250.0] {
        l.set_size(w, 70.0, 1.0, mono);
        assert!(l.following(), "{w}");
        assert_eq!(l.offset(), l.max(), "{w}");
    }
    l.apply(Cmd::Top);
    l.apply(Cmd::Page(1.0));
    let y = l.offset();
    l.set_size(1184.0, 70.0, 1.0, mono);
    let y2 = l.offset();
    assert!(y2 <= y, "{y2} {y}");
    l.set_size(1184.0, 70.0, 1.0, mono);
    assert_eq!(l.offset(), y2, "the same size again changes nothing");
    let mut short = log_at(584.0, 1.0);
    short.set_entries(H, &s(&["Click 'New Hand' to start playing!"]), mono);
    assert_eq!((short.offset(), short.max(), short.following()), (0.0, 0.0, true));
    assert!(short.thumb().is_none(), "no scroll bar when everything is on show");
}

fn hermetic() {
    thread_local! { static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| {
        let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_handlog1221_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", &home);
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("SGW_LLM", "none");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
    });
    if !INIT.with(|c| c.replace(true)) {
        i_slint_backend_testing::init_no_event_loop();
    }
}

fn play_to_hero(st: &Rc<RefCell<App>>) {
    for _ in 0..200 {
        let (in_hand, hero, bot) = {
            let a = st.borrow();
            (a.in_hand, a.hero_turn(), a.bot_turn())
        };
        if !in_hand || hero || !bot {
            return;
        }
        st.borrow_mut().bot_go();
    }
}

fn key(win: &MainWindow, k: Key) {
    let t: SharedString = String::from(char::from(k)).into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn check_shown(win: &MainWindow, st: &Rc<RefCell<App>>, what: &str) {
    let a = st.borrow();
    assert_eq!(win.get_log_rows().row_count(), a.log.rows().len(), "{what}: the window's rows are the model's");
    assert_eq!(win.get_log_scroll(), a.log.offset(), "{what}: the window draws the model's offset");
    assert_eq!(win.get_log_following(), a.log.following(), "{what}");
    if a.log.following() {
        let n = a.log.rows().len() as f32;
        let bottom = 2.0 + n * ROW_H - a.log.offset();
        let low = if a.log.max() > 0.0 { 70.0 - 2.0 * ROW_H } else { 0.0 };
        assert!(bottom <= 70.0 && bottom > low, "{what}: the newest row ends at {bottom} in the 70 px pane");
    }
}

fn play_on(st: &Rc<RefCell<App>>, win: &MainWindow) {
    if st.borrow().hero_turn() {
        st.borrow_mut().call();
        if st.borrow().confirm.is_some() {
            st.borrow_mut().confirm_ok();
        }
    }
    play_to_hero(st);
    poker_ui::sync(win, st);
}

#[test]
fn in_the_window_the_log_follows_scrolls_by_keys_and_wheel_and_nothing_moves_by_itself() {
    hermetic();
    for (w, h) in [(1200.0f32, 850.0f32), (1280.0, 800.0), (1800.0, 1000.0), (3440.0, 1440.0)] {
        let (win, st): (MainWindow, Rc<RefCell<App>>) = poker_ui::build_seeded(20261221);
        win.window().set_size(LogicalSize::new(w, h));
        win.show().unwrap();
        st.borrow_mut().think_ms = 0;
        poker_ui::sync(&win, &st);
        let lw = win.get_log_w();
        assert!((lw - (w - 30.0 - 586.0)).abs() < 0.5, "pane width {lw} at {w}");
        check_shown(&win, &st, "placeholder");
        st.borrow_mut().new_hand();
        play_to_hero(&st);
        poker_ui::sync(&win, &st);
        check_shown(&win, &st, &format!("{w}x{h} first turn"));
        for _ in 0..4 {
            if st.borrow().log.rows().len() > 6 || !st.borrow().in_hand {
                break;
            }
            play_on(&st, &win);
        }
        check_shown(&win, &st, &format!("{w}x{h} later"));
        let (y, n) = (win.get_log_scroll(), win.get_log_rows().row_count());
        for _ in 0..20 {
            i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
            slint::platform::update_timers_and_animations();
        }
        poker_ui::sync(&win, &st);
        assert_eq!((win.get_log_scroll(), win.get_log_rows().row_count()), (y, n), "{w}x{h}: still");
        win.hide().unwrap();
    }

    let (win, st) = poker_ui::build_seeded(20261221);
    win.window().set_size(LogicalSize::new(1280.0, 800.0));
    win.show().unwrap();
    st.borrow_mut().think_ms = 0;
    st.borrow_mut().new_hand();
    play_to_hero(&st);
    poker_ui::sync(&win, &st);
    for _ in 0..6 {
        if st.borrow().log.max() > 2.0 * ROW_H || !st.borrow().in_hand {
            break;
        }
        play_on(&st, &win);
    }
    let max = st.borrow().log.max();
    assert!(max > 0.0, "the hand's log is longer than the pane: {} rows", st.borrow().log.rows().len());
    assert_eq!(win.get_log_scroll(), max);
    key(&win, Key::PageUp);
    let up = win.get_log_scroll();
    assert!(up < max && !win.get_log_following(), "Page Up scrolls back: {up} of {max}");
    check_shown(&win, &st, "after Page Up");
    key(&win, Key::Home);
    assert_eq!(win.get_log_scroll(), 0.0, "Home: the first entry");
    key(&win, Key::PageDown);
    assert!(win.get_log_scroll() > 0.0, "Page Down");
    key(&win, Key::End);
    assert_eq!(win.get_log_scroll(), st.borrow().log.max(), "End: the newest");
    assert!(win.get_log_following());
    let at = LogicalPosition::new(15.0 + 586.0 + win.get_log_w() / 2.0, win.get_menu_height() + win.get_bar_y() + 35.0);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: at });
    win.window().dispatch_event(WindowEvent::PointerScrolled { position: at, delta_x: 0.0, delta_y: 60.0 });
    let y = win.get_log_scroll();
    assert!(y < st.borrow().log.max() && !win.get_log_following(), "the wheel up scrolls back: {y}");
    if st.borrow().in_hand {
        let n = st.borrow().log.rows().len();
        play_on(&st, &win);
        if st.borrow().log.rows().len() > n && !st.borrow().log.following() {
            assert_eq!(win.get_log_scroll(), y, "scrolled up: the view stays while entries arrive");
        }
    }
    for _ in 0..20 {
        win.window().dispatch_event(WindowEvent::PointerScrolled { position: at, delta_x: 0.0, delta_y: -60.0 });
    }
    assert!(win.get_log_following());
    check_shown(&win, &st, "wheel to the end");
    assert_eq!(poker_ui::help::table_key_raw(&String::from(char::from(Key::PageUp)), false, false), Some(poker_ui::help::TableAct::Log(poker_ui::help::LogKey::PageUp)));
    assert_eq!(poker_ui::help::table_key_raw(&String::from(char::from(Key::End)), false, false), Some(poker_ui::help::TableAct::Log(poker_ui::help::LogKey::End)));
}
