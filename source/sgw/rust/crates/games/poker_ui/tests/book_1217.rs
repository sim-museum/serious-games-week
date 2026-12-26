// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use poker_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize, Model};

fn rig() -> (MainWindow, Rc<RefCell<App>>) {
    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_book_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = poker_ui::build_seeded(20261217);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    (win, st)
}

fn street_title(board: usize) -> &'static str {
    match board {
        0 => "Before the flop",
        3 => "On the flop",
        4 => "On the turn",
        _ => "On the river",
    }
}

#[test]
fn the_green_book_shows_this_streets_script_only_and_starts_over_each_hand() {
    let (win, st) = rig();
    st.borrow_mut().think_ms = 0;
    let mut seen: Vec<usize> = vec![];
    let mut last_board_line: Option<String> = None;
    let mut hands_checked = 0;
    for _hand in 0..60 {
        if st.borrow().game_over.is_some() {
            st.borrow_mut().new_game();
        }
        st.borrow_mut().new_hand();
        let mut first = true;
        let mut prev: Option<(usize, Vec<String>)> = None;
        for _ in 0..300 {
            if !st.borrow().in_hand {
                break;
            }
            if st.borrow().hero_turn() {
                st.borrow_mut().show_screen(2);
                poker_ui::sync(&win, &st);
                assert!(win.get_board2(), "pickboard 2 is shown");
                let n = st.borrow().window().g.board.len();
                let lines: Vec<String> = win.get_advisor_advice_lines().iter().map(|l| l.text.to_string()).collect();
                let all = lines.join("\n");
                let heads: Vec<&String> = lines.iter().filter(|l| l.contains("the standard script for this decision")).collect();
                assert_eq!(heads.len(), 1, "one script in the pane:\n{all}");
                assert!(heads[0].starts_with(street_title(n)), "{n} cards: {}", heads[0]);
                assert!(lines[0].starts_with(street_title(n)), "the heading comes first:\n{all}");
                assert_eq!(all.matches("1. How are the opponents playing?").count(), 1, "the steps once:\n{all}");
                assert_eq!(all.matches("POT ODDS").count(), 1, "this decision's odds once:\n{all}");
                assert!(!all.contains("run through every turn"), "the short card's questions are not a second script:\n{all}");
                if n > 0 {
                    assert!(!all.contains("Should you play these two cards?"), "the pre-flop question after the flop:\n{all}");
                    assert!(!all.contains("Before the flop"), "{n} cards:\n{all}");
                }
                for t in ["On the flop", "On the turn", "On the river", "Before the flop"] {
                    if t != street_title(n) {
                        assert!(!lines[0].contains(t), "{}", lines[0]);
                    }
                }
                if first {
                    if let Some(b) = &last_board_line {
                        assert!(!lines.iter().any(|l| l == b), "the last hand's board is still in the pane: {b}");
                    }
                    first = false;
                }
                if let Some((pn, pl)) = &prev {
                    if *pn != n {
                        assert!(lines.len() <= pl.len() + 4, "the pane grew from {} to {} lines: stacked?", pl.len(), lines.len());
                    }
                }
                if let Some(b) = lines.iter().find(|l| l.starts_with("8. The board")) {
                    if n > 0 {
                        last_board_line = Some(b.clone());
                    }
                }
                if !seen.contains(&n) {
                    seen.push(n);
                }
                prev = Some((n, lines));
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
                continue;
            }
            if st.borrow().bot_turn() {
                st.borrow_mut().bot_go();
                continue;
            }
            break;
        }
        hands_checked += 1;
        if [0, 3, 4, 5].iter().all(|n| seen.contains(n)) && hands_checked >= 3 {
            return;
        }
    }
    panic!("not every street was reached: {seen:?}");
}
