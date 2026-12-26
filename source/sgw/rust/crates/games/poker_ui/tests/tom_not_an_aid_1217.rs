// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use poker_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize, Model};

fn rig() -> (MainWindow, Rc<RefCell<App>>) {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| {
        let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_tom_aid_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", &home);
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("SGW_LLM", "none");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
    });
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = poker_ui::build_seeded(20261204);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    st.borrow_mut().think_ms = 0;
    (win, st)
}

fn play_out(win: &MainWindow, st: &Rc<RefCell<App>>) {
    for _ in 0..400 {
        if !st.borrow().in_hand {
            break;
        }
        if st.borrow().hero_turn() {
            let small = {
                let a = st.borrow();
                a.can_check() || a.snap.to_call(0) <= 8
            };
            if small {
                st.borrow_mut().primary();
            } else {
                st.borrow_mut().fold();
            }
            if st.borrow().confirm.is_some() {
                st.borrow_mut().confirm_ok();
            }
        } else if st.borrow().bot_turn() {
            st.borrow_mut().bot_go();
        } else {
            break;
        }
    }
    assert!(!st.borrow().in_hand, "the hand is over");
    st.borrow_mut().summary_open = true;
    poker_ui::sync(win, st);
}

fn all_aid_text(win: &MainWindow, st: &Rc<RefCell<App>>) -> String {
    let a = st.borrow();
    let rows: Vec<String> = a.assists_rows().into_iter().map(|(n, v)| format!("{n}: {}", v.join(", "))).collect();
    let used: Vec<String> = a.window().assists_with_moments().into_iter().map(|(n, v)| format!("{n}: {}", v.join(", "))).collect();
    let badges: Vec<String> = (0..win.get_aid_badges().row_count()).filter_map(|i| win.get_aid_badges().row_data(i)).map(|b| format!("{}:{}", b.name, b.aid)).collect();
    format!(
        "banner [{}] | slint banner [{}] | rows {rows:?} | used {used:?} | badges {badges:?} | pdf hands {:?} | pdf lines {:?} {:?}",
        a.assists_banner(),
        win.get_assists_banner(),
        a.match_pdf.rec.aid_hands,
        a.match_pdf.rec.aid_summary,
        a.match_pdf.rec.aid_timeline
    )
}

#[test]
fn theory_of_mind_is_never_called_out_god_mode_still_is() {
    let (win, st) = rig();
    st.borrow_mut().new_hand();
    if !st.borrow().tom_on() {
        st.borrow_mut().toggle_tom();
    }
    assert!(st.borrow().tom_on(), "Theory of Mind is on");
    play_out(&win, &st);
    let t = all_aid_text(&win, &st);
    assert!(st.borrow().assists_banner().is_empty(), "no banner for Theory of Mind: {t}");
    assert!(!t.contains("Theory of Mind") && !t.contains(":tom"), "{t}");
    st.borrow_mut().summary_open = false;
    if st.borrow().tom_on() {
        st.borrow_mut().toggle_tom();
    }
    st.borrow_mut().new_hand();
    assert!(st.borrow().in_hand, "hand 2 is dealt");
    poker_ui::sync(&win, &st);
    {
        let a = st.borrow();
        assert!(a.match_pdf.rec.aid_hands.is_empty(), "hand 1 is not an aided hand: {:?}", a.match_pdf.rec.aid_hands);
        assert!(!a.match_pdf.rec.aid_summary.iter().chain(a.match_pdf.rec.aid_timeline.iter()).any(|l| l.contains("Theory of Mind")));
    }
    if !st.borrow().god_on() {
        st.borrow_mut().toggle_god();
    }
    assert!(st.borrow().god_on(), "God Mode is on");
    play_out(&win, &st);
    let t = all_aid_text(&win, &st);
    assert!(st.borrow().assists_banner().contains("God Mode"), "God Mode is still called out: {t}");
    assert!(!t.contains("Theory of Mind"), "{t}");
    st.borrow_mut().summary_open = false;
    st.borrow_mut().toggle_god();
    st.borrow_mut().new_hand();
    poker_ui::sync(&win, &st);
    let a = st.borrow();
    assert_eq!(a.match_pdf.rec.aid_hands.len(), 1, "one aided hand, the God Mode one: {:?}", a.match_pdf.rec.aid_hands);
    assert!(a.match_pdf.rec.aid_hands[0].1.contains("God Mode") && !a.match_pdf.rec.aid_hands[0].1.contains("Theory of Mind"));
}

#[test]
fn god_mode_and_show_tells_end_with_the_hand() {
    let (win, st) = rig();
    st.borrow_mut().new_hand();
    if st.borrow().tom_on() {
        st.borrow_mut().toggle_tom();
    }
    st.borrow_mut().toggle_tells();
    assert!(st.borrow().tells_on(), "Show Tells is on");
    st.borrow_mut().toggle_god();
    assert!(st.borrow().god_on(), "God Mode is on");
    play_out(&win, &st);
    assert!(!st.borrow().god_on() && !st.borrow().tells_on(), "both went off with the hand");
    assert!(!win.get_god_on() && !win.get_tells_on(), "the boxes show it");
    let banner = st.borrow().assists_banner();
    assert!(banner.contains("God Mode") && banner.contains("Show Tells"), "the summary names both: {banner}");
    st.borrow_mut().summary_open = false;
    st.borrow_mut().new_hand();
    assert!(st.borrow().in_hand, "the next hand is dealt");
    poker_ui::sync(&win, &st);
    assert!(!st.borrow().god_on() && !st.borrow().tells_on(), "the next hand starts with both off");
    assert!(st.borrow().assists_banner().is_empty() || !st.borrow().in_hand);
    st.borrow_mut().toggle_god();
    assert!(st.borrow().god_on(), "and God Mode can be turned on again for this hand");
}
