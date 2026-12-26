// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use poker_ui::aids::{bar_kind, merge_analysis, split_analysis};
use poker_ui::{App, MainWindow};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

#[test]
fn red_when_lower_than_both_green_when_higher_than_both() {
    assert_eq!(bar_kind(Some(0.28), 0.40, Some(0.38)), 1, "lower than both: red");
    assert_eq!(bar_kind(Some(0.60), 0.40, Some(0.38)), 2, "higher than both: green");
    assert_eq!(bar_kind(Some(0.45), 0.48, Some(0.41)), 0, "between: normal");
    assert_eq!(bar_kind(Some(0.45), 0.45, Some(0.30)), 0, "equal to one: normal");
    assert_eq!(bar_kind(Some(0.10), 0.40, None), 0, "no ranges bar: normal");
    assert_eq!(bar_kind(None, 0.40, Some(0.5)), 0);
}

#[test]
fn the_analysis_text_is_split_by_street() {
    let t = "Analysis of hand 3 for Host\nThe price is x.\nPreflop - decision 1: calls $10 (event 4)\n  Fine call.\nFlop - decision 2: checks (event 9)\n  Fine check.\nPreflop - decision 3: folds (event 5)\n  ok\nBiggest mistake: none.\n  (nothing)\nPractice point: p\n";
    let (general, per) = split_analysis(t);
    assert!(general.starts_with("Analysis of hand 3") && general.contains("Biggest mistake") && general.contains("Practice point"));
    assert!(!general.contains("Fine call"));
    let get = |s: &str| per.iter().find(|(n, _)| n == s).map(|(_, t)| t.clone()).unwrap();
    assert!(get("Preflop").contains("decision 1") && get("Preflop").contains("decision 3") && get("Preflop").contains("Fine call"));
    assert!(get("Flop").contains("Fine check") && !get("Flop").contains("Fine call"));
    let _ = merge_analysis;
}

fn scratch() -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("poker_p16_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn key(win: &MainWindow, text: &str) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

#[test]
fn the_stats_display_scrolls_as_one_and_sizes_its_text() {
    let home = scratch();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st): (MainWindow, Rc<RefCell<App>>) = poker_ui::build_seeded(20261204);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    st.borrow_mut().pad_source = Box::new(pads.clone());
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.new_hand();
        let mut calls: VecDeque<String> = std::iter::repeat("c".to_string()).take(80).collect();
        a.play_script(&mut calls);
        a.summary_open = true;
    }
    win.set_summary_stats(true);
    poker_ui::sync(&win, &st);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
    slint::platform::update_timers_and_animations();
    poker_ui::sync(&win, &st);
    let streets = win.get_summary();
    assert!(streets.row_count() >= 1, "the Stats screen has streets");
    let max = win.get_summary_max_scroll();
    assert!(max > 100.0, "more to see than fits: {max}");
    assert_eq!(win.get_summary_scroll(), 0.0);
    let step = |name: &str| {
        key(&win, &char::from(match name {
            "down" => Key::DownArrow,
            "up" => Key::UpArrow,
            "pgdn" => Key::PageDown,
            "pgup" => Key::PageUp,
            "end" => Key::End,
            _ => Key::Home,
        }).to_string());
        win.get_summary_scroll()
    };
    let y1 = step("down");
    assert!((y1 - 54.0).abs() < 0.1, "an arrow is one step: {y1}");
    let y2 = step("pgdn");
    assert!(y2 > y1 + 300.0, "a page is large: {y2}");
    assert!(step("up") < y2 - 40.0);
    assert!(step("pgup") < y2 - 300.0);
    assert!((step("end") - max).abs() < 0.5, "End goes to the end");
    assert_eq!(step("down"), max, "never past the end");
    assert_eq!(step("home"), 0.0);
    let pad = |name: &str| {
        st.borrow_mut().lbrb = (None, None);
        pads.press("p1", name);
        st.borrow_mut().pump_pads(Instant::now());
        poker_ui::stats_pad(&win, &st);
        win.get_summary_scroll()
    };
    let p1 = pad("down");
    assert!((p1 - 54.0).abs() < 0.1, "d-pad down: {p1}");
    let p2 = pad("rb");
    assert!(p2 > p1 + 300.0, "RB is a page: {p2}");
    assert!(pad("lb") < p2 - 300.0);
    assert!(pad("up") >= 0.0);
    assert_eq!(win.get_summary_font(), 1.0);
    pad("rt");
    assert!(win.get_summary_font() > 1.1, "RT: larger text");
    pad("lt");
    assert!((win.get_summary_font() - 1.0).abs() < 1e-3, "LT: smaller text");
    key(&win, "+");
    let big = win.get_summary_font();
    assert!(big > 1.1, "+ grows the text: {big}");
    key(&win, "-");
    key(&win, "-");
    assert!(win.get_summary_font() < 1.0, "- shrinks it");
    win.invoke_summary_text_size(1);
    win.invoke_summary_text_size(1);
    let kept = win.get_summary_font();
    assert!((kept - 1.15).abs() < 1e-3, "two steps up from 0.85: {kept}");
    let saved: f32 = std::fs::read_to_string(home.join("sgw/text_size_poker_summary")).unwrap().trim().parse().unwrap();
    assert!((saved - kept).abs() < 1e-3, "saved {saved}");
    let (win2, st2): (MainWindow, Rc<RefCell<App>>) = poker_ui::build_seeded(1);
    assert!((st2.borrow().stats_font - kept).abs() < 1e-3, "the size is kept");
    drop(win2);
    win.set_summary_stats(false);
    poker_ui::sync(&win, &st);
    pad("lt");
    assert!((win.get_summary_font() - 1.0).abs() < 1e-3, "LT in the text view too");
    win.invoke_summary_text_size(1);
    assert!((win.get_summary_font() - kept).abs() < 1e-3);
    win.set_summary_stats(true);
    let hand = st.borrow().current_hand();
    st.borrow_mut().llm.done.push((hand, "Analysis of hand 1 for Host\nPreflop - decision 1: calls $10 (event 4)\n  Fine call.\nPractice point: p\n".into()));
    poker_ui::sync(&win, &st);
    let pre = streets_with(&win, "Preflop");
    assert!(pre.contains("decision 1"), "Preflop's analysis under Preflop: {pre:?}");
    assert!(!win.get_analysis_text().contains("decision 1") && win.get_analysis_text().contains("Practice point"));
}

fn streets_with(win: &MainWindow, title: &str) -> String {
    let m = win.get_summary();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).find(|s| s.title == title).map(|s| s.analysis.to_string()).unwrap_or_default()
}

#[test]
fn the_stats_screen_draws_one_live_bar_per_player_still_in() {
    use poker_ui::aids::eq_marks;
    assert_eq!(eq_marks(0.6, 0.4, 0), (0.4, 0.6, 1), "stronger than they think: green gap");
    assert_eq!(eq_marks(0.2, 0.5, 0), (0.5, 0.2, 2), "weaker than they think: red gap");
    assert_eq!(eq_marks(0.5, 0.502, 1), (0.502, 0.5, 0), "no gap when equal");
    assert_eq!(eq_marks(0.5, -1.0, 0), (-1.0, -1.0, 0), "no range: no markers");
    assert_eq!(eq_marks(0.5, 0.3, 2), (-1.0, -1.0, 0), "folded earlier: none");

    let home = scratch();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st): (MainWindow, Rc<RefCell<App>>) = poker_ui::build_seeded(20261210);
    win.window().set_size(LogicalSize::new(1800.0, 6000.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.new_hand();
        let mut calls: VecDeque<String> = std::iter::repeat("c".to_string()).take(80).collect();
        a.play_script(&mut calls);
    }
    poker_ui::sync(&win, &st);
    st.borrow_mut().summary_open = true;
    win.set_summary_stats(true);
    poker_ui::sync(&win, &st);
    let streets = win.get_summary();
    assert!(streets.row_count() >= 1);
    let mut want = 0;
    for s in streets.iter() {
        for r in s.rows.iter() {
            let bar = r.folded != 2 && (r.active || r.folded == 1);
            want += bar as usize;
            if bar && r.ranges >= 0.0 {
                assert_eq!((r.think, r.truth), (r.ranges, r.bar), "{}: the marker is what they think, the diamond the truth", r.name);
                assert_eq!(r.gap, eq_marks(r.bar, r.ranges, r.folded).2);
            }
            if r.folded == 2 {
                assert!(r.think < 0.0 && r.truth < 0.0, "no markers after an earlier fold");
            }
        }
    }
    assert!(want >= 2, "at least two players on the first street");
    let summary = i_slint_backend_testing::ElementHandle::find_by_element_type_name(&win, "SummaryBox").next().expect("the summary");
    let shown: usize = streets.iter().map(|s| s.rows.iter().filter(|r| r.shown).count()).sum();
    assert!(shown >= 2 && shown <= want, "{shown} lines, {want} players in at the streets' starts");
    let drawn = summary.query_descendants().match_type_name("GapLine").find_all().len();
    assert_eq!(drawn, shown + 1, "one gap line per player still in, per street, and the legend's");
    assert_eq!(summary.query_descendants().match_type_name("SegBar").find_all().len(), 0, "no stacked bars");
}
