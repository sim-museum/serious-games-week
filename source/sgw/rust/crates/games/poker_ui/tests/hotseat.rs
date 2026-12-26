// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iq_pad::privacy::Reveal;
use iq_sgwplay::pads::PadEvent;
use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
use slint::{ComponentHandle, Model};

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("poker_hot_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

type Setup = (poker_ui::MainWindow, std::rc::Rc<std::cell::RefCell<poker_ui::App>>);

fn setup(tag: &str, shared: bool) -> Setup {
    let home = scratch(tag);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = poker_ui::build_seeded(20261203);
    st.borrow_mut().shared_screen = shared;
    win.show().unwrap();
    (win, st)
}

fn plan() -> Plan {
    let mut ann = Seat::with(1, "here", "gilrs:1", 1);
    ann.name = "Ann".into();
    Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), ann, Seat::with(2, "ai", "", 0)])
}

fn ev(pad: &str, name: &str) -> PadEvent {
    PadEvent { pad: pad.into(), name: name.into(), repeat: false }
}

#[test]
fn off_by_default_a_copy_is_recorded_as_before() {
    let (_win, st) = setup("off", false);
    st.borrow_mut().apply_plan(&plan());
    let a = st.borrow();
    assert_eq!(a.started_copies, [(1, 1)]);
    assert!(a.local_seats.is_empty() && !a.shared_active());
    drop(a);
    st.borrow_mut().leave_network();
}

#[test]
fn on_there_are_no_copies_and_both_seats_are_local() {
    let (_win, st) = setup("on", true);
    st.borrow_mut().apply_plan(&plan());
    let a = st.borrow();
    assert!(a.started_copies.is_empty(), "no copy: {:?}", a.started_copies);
    assert_eq!(a.local_seats, [(1, "gilrs:1".to_string(), "Ann".to_string())]);
    assert!(a.shared_active() && !a.pad_owners.exclusive() && a.fullscreen_wanted.is_none());
    assert_eq!(a.window().local_seats, [1]);
    drop(a);
    st.borrow_mut().leave_network();
    assert!(st.borrow().local_seats.is_empty() && st.borrow().window().local_seats.is_empty());
}

fn play_to(st: &std::rc::Rc<std::cell::RefCell<poker_ui::App>>, want: usize) {
    for _ in 0..8 {
        if !st.borrow().in_hand {
            st.borrow_mut().new_hand();
        }
        for _ in 0..80 {
            let mut a = st.borrow_mut();
            if !a.in_hand {
                break;
            }
            match a.snap.to_act {
                Some(s) if s == want => return,
                Some(0) => {
                    assert!(a.pass_name().is_some(), "the host's turn also waits behind pass-to");
                    assert!(a.reveal_cards(None));
                    a.primary();
                }
                _ => a.bot_go(),
            }
        }
    }
    panic!("seat {want} never came on the spot");
}

fn cards_back(win: &poker_ui::MainWindow, seat: usize) -> bool {
    win.get_seats().row_data(seat).unwrap().c0.back
}

#[test]
fn pass_to_reveal_act_hide_and_timeout() {
    let (win, st) = setup("flow", true);
    st.borrow_mut().apply_plan(&plan());
    play_to(&st, 1);
    poker_ui::sync(&win, &st);
    {
        let a = st.borrow();
        assert_eq!(a.privacy.state, Reveal::PassTo { seat: 1, name: "Ann".into() });
        assert!(!a.hero_turn(), "no betting while the pass-to screen is up");
    }
    assert!(win.get_pass_open() && win.get_pass_name() == "Ann");
    assert!(cards_back(&win, 0) && cards_back(&win, 1), "nobody's hand is drawn behind pass-to");
    st.borrow_mut().pad_event(ev("gilrs:9", "a"));
    assert!(matches!(st.borrow().privacy.state, Reveal::PassTo { .. }));
    st.borrow_mut().pad_event(ev("gilrs:1", "a"));
    poker_ui::sync(&win, &st);
    assert!(matches!(st.borrow().privacy.state, Reveal::Shown { seat: 1, .. }));
    assert!(!win.get_pass_open());
    assert!(!cards_back(&win, 1) && cards_back(&win, 0), "Ann sees her cards, not the host's");
    assert!(win.get_fold_on() || win.get_check_on(), "the buttons act for Ann");
    assert!(st.borrow_mut().privacy_tick(Instant::now() + Duration::from_secs(25)));
    poker_ui::sync(&win, &st);
    assert!(win.get_pass_open() && cards_back(&win, 1));
    assert!(st.borrow_mut().reveal_cards(None));
    let hand = st.borrow().snap.players[1].hand.clone();
    st.borrow_mut().primary();
    poker_ui::sync(&win, &st);
    let a = st.borrow();
    assert_eq!(a.snap.players[1].hand, hand);
    assert!(!matches!(a.privacy.state, Reveal::Shown { .. }), "acting hides the hand: {:?}", a.privacy.state);
    assert_ne!(a.snap.to_act, Some(1));
    drop(a);
    st.borrow_mut().leave_network();
}

#[test]
fn god_mode_and_the_other_aids_are_unavailable() {
    let (win, st) = setup("god", true);
    st.borrow_mut().apply_plan(&plan());
    {
        let mut a = st.borrow_mut();
        a.toggle_god();
        a.toggle_tells();
        a.toggle_tom();
        assert!(!a.god_on() && !a.tells_on() && !a.tom_on());
        assert!(!a.god_enabled() && !a.tells_enabled() && !a.tom_enabled());
        assert!(!a.spectating());
    }
    poker_ui::sync(&win, &st);
    assert!(!win.get_god_en() && !win.get_tells_en() && !win.get_tom_en());
    st.borrow_mut().leave_network();
}

#[test]
fn the_lobbys_share_one_screen_starts_the_hot_seat() {

    let (_win, st) = setup("lobbyshare", false);
    let mut ann = Seat::with(1, "here", "gilrs:1", 0);
    ann.name = "Ann".into();
    let mut plan = Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), ann, Seat::with(2, "ai", "", 0)]);
    plan.share_screen = true;
    st.borrow_mut().apply_plan(&plan);
    let a = st.borrow();
    assert!(a.started_copies.is_empty(), "no window of her own: she plays in this one");
    assert!(a.local_seats.iter().any(|s| s.0 == 1), "{:?}", a.local_seats);
    assert!(a.shared_active(), "the pass-to and reveal run although the poker.toml setting is off");
    assert!(!a.summary_available(), "no Hand Summary on a shared screen (it shows seat 1's hand)");
}

#[test]
fn god_mode_is_each_shared_seats_own() {
    let (win, st) = setup("godseat", true);
    st.borrow_mut().apply_plan(&plan());
    play_to(&st, 1);
    assert!(!st.borrow().god_enabled(), "not behind the pass-to screen");
    st.borrow_mut().pad_event(ev("gilrs:1", "a"));
    {
        let mut a = st.borrow_mut();
        assert!(matches!(a.privacy.state, Reveal::Shown { seat: 1, .. }));
        assert!(a.god_enabled(), "Ann may switch on her own God Mode");
        a.toggle_god();
        assert!(a.god_on());
        assert_eq!(a.window().god_seats, [1]);
        assert!(!a.window().god_mode, "the host's own box stays off");
        assert!(a.god_seat_on(1) && !a.god_seat_on(0) && !a.god_seat_on(2));
        let rows = a.god_panel().expect("Ann's figures while her hand is shown");
        assert!(rows[1].hero && rows[1].true_eq.is_some());
        assert_eq!(rows[1].true_eq, a.god_figures_of(1).and_then(|f| f.true_eq));
        assert!(rows.iter().enumerate().filter(|(i, _)| *i != 1).all(|(_, r)| r.true_eq.is_none()));
        let gus = a.window().assists_used.iter().find(|(n, _)| n == "Ann").map(|(_, v)| v.clone()).unwrap_or_default();
        assert_eq!(gus, ["God Mode"]);
    }
    poker_ui::sync(&win, &st);
    assert!(win.get_stats_on(), "her figures are on the panel");
    assert!(cards_back(&win, 0) && cards_back(&win, 2), "no other hand is shown");
    st.borrow_mut().primary();
    poker_ui::sync(&win, &st);
    {
        let a = st.borrow();
        assert!(a.god_panel().is_none());
        assert!(a.god_seat_on(1));
    }
    assert!(!win.get_stats_on());
    st.borrow_mut().leave_network();
}
