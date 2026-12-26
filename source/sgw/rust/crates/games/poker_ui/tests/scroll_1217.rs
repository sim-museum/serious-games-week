// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::ElementHandle;
use poker_ui::{App, MainWindow};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, SharedString};

const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

fn hermetic() {
    thread_local! { static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| {
        let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_scroll1217_{}", std::process::id()));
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

fn rig(sf: f32) -> (MainWindow, Rc<RefCell<App>>) {
    hermetic();
    let (win, st) = poker_ui::build_seeded(20261204);
    win.window().dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: sf });
    win.window().set_size(LogicalSize::new(1536.0, 816.8));
    win.show().unwrap();
    st.borrow_mut().think_ms = 0;
    (win, st)
}

fn key(win: &MainWindow, k: Key) {
    let t: SharedString = char::from(k).to_string().into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn frame() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    slint::platform::update_timers_and_animations();
}

fn el(win: &MainWindow, id: &str) -> ElementHandle {
    ElementHandle::find_by_element_id(win, id).find(|e| e.is_valid() && e.size().height > 0.0).unwrap_or_else(|| panic!("{id} not found"))
}

fn y_of(win: &MainWindow, id: &str) -> f32 {
    el(win, id).absolute_position().y
}

fn whole_px(v: f32, sf: f32) -> bool {
    let p = v * sf;
    (p - p.round()).abs() < 2e-3
}

fn steady(win: &MainWindow, id: &str, what: &str, offset: &dyn Fn(&MainWindow) -> f32) {
    let e = el(win, id);
    let (o0, y0) = (offset(win), e.absolute_position().y);
    for i in 0..125 {
        frame();
        let (o, y) = (offset(win), e.absolute_position().y);
        assert!(o == o0 && y == y0, "{what}: frame {i}: offset {o0} -> {o}, drawn at {y0} -> {y}");
    }
}

fn summary(win: &MainWindow, st: &Rc<RefCell<App>>) {
    {
        let mut a = st.borrow_mut();
        a.new_hand();
        let mut calls: VecDeque<String> = std::iter::repeat("c".to_string()).take(80).collect();
        a.play_script(&mut calls);
        a.summary_open = true;
    }
    poker_ui::sync(win, st);
    frame();
    poker_ui::sync(win, st);
    win.invoke_focus_host();
    assert!(!win.get_typing(), "no box over the summary (the game is not over)");
}

#[test]
fn the_hand_summary_and_stats_scroll_by_keys_and_wheel_and_stay_put() {
    for sf in SCALES {
        let (win, st) = rig(sf);
        summary(&win, &st);
        for stats in [false, true] {
            win.set_summary_stats(stats);
            win.set_summary_scroll(0.0);
            poker_ui::sync(&win, &st);
            frame();
            let id = if stats { "SummaryBox::col" } else { "SummaryBox::ist" };
            let what = format!("{} at {sf}", if stats { "Stats" } else { "Hand Summary" });
            let max = win.get_summary_max_scroll();
            assert!(max > 300.0, "{what}: more than a page to scroll ({max})");
            let (page, line) = (win.get_summary_view_h(), win.get_summary_line_h());
            key(&win, Key::PageDown);
            let y1 = win.get_summary_scroll();
            assert!((y1 - (page - line)).abs() <= 1.0 / sf + 1e-3, "{what}: a page is {page} less a line {line}: {y1}");
            assert!(whole_px(y1, sf), "{what}: {y1} is not on a whole pixel");
            key(&win, Key::PageDown);
            let y2 = win.get_summary_scroll();
            assert!(y2 > y1 && whole_px(y2, sf), "{what}: {y2}");
            let top = y_of(&win, id);
            steady(&win, id, &format!("{what} after Page Down"), &|w| w.get_summary_scroll());
            key(&win, Key::PageUp);
            assert!((win.get_summary_scroll() - (y2 - y1).max(0.0)).abs() <= 1.0 / sf + 1e-3, "{what}: Page Up: {} from {y2}", win.get_summary_scroll());
            assert!((y_of(&win, id) - (top + (y2 - win.get_summary_scroll()))).abs() < 1e-3, "{what}: the text moved with the offset");
            key(&win, Key::End);
            let end = win.get_summary_scroll();
            assert!(end <= max && max - end < 1.0 / sf + 1e-3 && whole_px(end, sf), "{what}: End {end} of {max}");
            key(&win, Key::PageDown);
            assert_eq!(win.get_summary_scroll(), end, "{what}: never past the end");
            steady(&win, id, &format!("{what} at the end"), &|w| w.get_summary_scroll());
            key(&win, Key::Home);
            assert_eq!(win.get_summary_scroll(), 0.0);
            let v = el(&win, if stats { "SummaryBox::flick" } else { "SummaryBox::tflick" });
            let at = LogicalPosition::new(v.absolute_position().x + v.size().width / 2.0, v.absolute_position().y + v.size().height / 2.0);
            win.window().dispatch_event(WindowEvent::PointerScrolled { position: at, delta_x: 0.0, delta_y: -60.0 });
            let w1 = win.get_summary_scroll();
            assert!((w1 - 60.0).abs() <= 1.0 / sf + 1e-3, "{what}: a wheel notch is 60 px: {w1}");
            steady(&win, id, &format!("{what} after the wheel"), &|w| w.get_summary_scroll());
            win.window().dispatch_event(WindowEvent::PointerScrolled { position: at, delta_x: 0.0, delta_y: 60.0 });
            assert_eq!(win.get_summary_scroll(), 0.0, "{what}: and back");
        }
        st.borrow_mut().summary_open = false;
        win.hide().unwrap();
    }
}

#[test]
fn a_text_whose_height_flips_does_not_move_the_view() {
    for sf in SCALES {
        let (win, st) = rig(sf);
        summary(&win, &st);
        win.set_summary_stats(false);
        poker_ui::sync(&win, &st);
        let base = win.get_interpretation_text().to_string();
        let long = format!("{base}\nA status line that wraps.\nAnd one more line.\nAnd another.");
        let set = |t: &str| {
            win.set_interpretation_text(t.into());
            win.set_interpretation_st(iq_ui::cardtext::styled(t, true));
            poker_ui::stats_reclamp(&win);
        };
        set(&long);
        key(&win, Key::End);
        set(&base);
        let o = win.get_summary_scroll();
        assert!(o > 0.0 && o <= win.get_summary_max_scroll() + 1e-3 && whole_px(o, sf), "{sf}: {o}");
        let y = y_of(&win, "SummaryBox::ist");
        for i in 0..60 {
            set(if i % 2 == 0 { &long } else { &base });
            frame();
            assert_eq!(win.get_summary_scroll(), o, "{sf}: flip {i}");
            assert_eq!(y_of(&win, "SummaryBox::ist"), y, "{sf}: flip {i}: the text moved");
        }
        st.borrow_mut().summary_open = false;
        win.hide().unwrap();
    }
}

#[test]
fn the_magnified_green_book_pages_by_the_view_less_a_line_and_stays_put() {
    for sf in SCALES {
        let (win, st) = rig(sf);
        {
            let mut a = st.borrow_mut();
            a.new_hand();
            for _ in 0..200 {
                if a.hero_turn() {
                    break;
                }
                a.bot_go();
            }
            a.show_screen(2);
        }
        poker_ui::sync(&win, &st);
        win.invoke_focus_host();
        let t: SharedString = "2".into();
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
        frame();
        assert!(win.get_zoomed() && win.get_zoom_max_pan_y() > 0.0, "{sf}: the green book is magnified and scrolls");
        let view = win.get_zoom_view_h();
        key(&win, Key::PageDown);
        let p1 = win.get_zoom_pan_y();
        assert!((p1 - (view - 24.0f32.min(view * 0.5))).abs() < 1e-3, "{sf}: a page is the view {view} less a line: {p1}");
        key(&win, Key::PageDown);
        let id = "TomView::adv";
        steady(&win, id, &format!("zoom at {sf}"), &|w| w.get_zoom_pan_y());
        key(&win, Key::End);
        assert_eq!(win.get_zoom_pan_y(), win.get_zoom_max_pan_y());
        steady(&win, id, &format!("zoom end at {sf}"), &|w| w.get_zoom_pan_y());
        win.hide().unwrap();
    }
}

#[test]
fn the_review_boxes_scroll_by_page_keys() {
    for sf in [1.0f32, 1.25] {
        let (win, st) = rig(sf);
        st.borrow_mut().open_hub(130);
        poker_ui::sync(&win, &st);
        frame();
        assert!(win.get_hub_open());
        assert_eq!(win.get_hub_scroll_y(), 0.0);
        key(&win, Key::PageDown);
        let p1 = win.get_hub_scroll_y();
        assert!(p1 > 100.0 && whole_px(p1, sf), "{sf}: Page Down scrolls the help text: {p1}");
        key(&win, Key::PageDown);
        let p2 = win.get_hub_scroll_y();
        assert!((p2 - 2.0 * p1).abs() <= 1.0, "{sf}: pages of one size: {p1} {p2}");
        key(&win, Key::PageUp);
        assert!((win.get_hub_scroll_y() - p1).abs() <= 1.0);
        key(&win, Key::End);
        let end = win.get_hub_scroll_y();
        assert!(end > p2 && whole_px(end, sf), "{sf}: End {end}");
        key(&win, Key::PageDown);
        assert_eq!(win.get_hub_scroll_y(), end, "{sf}: never past the end");
        key(&win, Key::Home);
        assert_eq!(win.get_hub_scroll_y(), 0.0);
        win.hide().unwrap();
    }
}
