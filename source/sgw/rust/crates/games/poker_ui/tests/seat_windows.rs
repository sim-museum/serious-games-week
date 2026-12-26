// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::time::Instant;

use iq_sgwplay::pads::PadEvent;
use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
use slint::ComponentHandle;

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("poker_seatwin_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn setup(tag: &str) -> (poker_ui::MainWindow, std::rc::Rc<std::cell::RefCell<poker_ui::App>>) {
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
    win.show().unwrap();
    (win, st)
}

fn ev(pad: &str) -> PadEvent {
    PadEvent { pad: pad.into(), name: "a".into(), repeat: false }
}

fn takes(a: &mut poker_ui::App, pad: &str) -> bool {
    a.pad_owners.admits(&ev(pad), &mut iq_pad::dev::InjectedPads::new(), false)
}

#[test]
fn the_host_starts_a_window_for_the_other_player_here() {
    let (_win, st) = setup("host");
    let mut ann = Seat::with(1, "here", "gilrs:1", 1);
    ann.name = "Ann".into();
    let plan = Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), ann, Seat::with(2, "ai", "", 0)]);
    st.borrow_mut().apply_plan(&plan);
    let mut a = st.borrow_mut();
    assert_eq!(a.started_copies, [(1, 1)], "Ann's window on monitor 2: {}", a.message);
    assert_eq!(a.fullscreen_wanted, Some(0), "the host's window goes on monitor 1");
    assert_eq!(a.win_mode.tile, Some(iq_sgwplay::windows_here::Tile { windows: 2, slot: 0, on_monitor: 1 }));
    assert!(a.pad_owners.exclusive(), "several players here: the host window filters pads");
    assert!(!takes(&mut a, "gilrs:1"), "Ann's pad does not drive the host's window");
    drop(a);
    st.borrow_mut().leave_network();
    let a = st.borrow();
    assert_eq!(a.fullscreen_wanted, Some(-1), "the table closed: the host's window leaves the seat's placement");
    assert!(a.win_mode.tile.is_none(), "one window again: the game's own start");
    assert!(!a.pad_owners.exclusive() && a.pad_owners.others().is_empty() && a.started_copies.is_empty());
}

#[test]
fn one_player_here_keeps_every_pad_and_starts_nothing() {
    let (_win, st) = setup("single");
    let plan = Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "ai", "", 0)]);
    st.borrow_mut().apply_plan(&plan);
    let a = st.borrow();
    assert!(a.started_copies.is_empty() && !a.pad_owners.exclusive() && a.fullscreen_wanted.is_none());
    assert!(a.win_mode.tile.is_none(), "PO 12-11: one player here keeps the game's own start");
}

#[test]
fn a_copy_takes_its_seat_pad_colour_and_monitor() {
    let (_win, st) = setup("child");
    let port = { let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); l.local_addr().unwrap().port() as i64 };
    let role = iq_sgwplay::local::ChildRole { host: "127.0.0.1".into(), port, seat: 2, screen: 1, pad: "gilrs:3".into(), name: "Ben".into(), password: "t".into(), colour: "sky".into() };
    st.borrow_mut().start_child(role);
    let mut a = st.borrow_mut();
    assert_eq!(a.fullscreen_wanted, Some(1));
    assert!(a.win_mode.tile.is_some_and(|t| t.windows >= 2), "PO 12-11: a copy is one of several windows here");
    assert!(takes(&mut a, "gilrs:3") && !takes(&mut a, "gilrs:0"));
    let d = a.pad.as_ref().unwrap();
    assert_eq!((d.seat, d.host, d.label.as_str()), (2, false, "Ben"));
    assert_eq!(d.colour, iq_ui::pad::rgb(iq_sgwplay::lobby::SEAT_COLOURS[2]));
    let _ = Instant::now();
}

#[test]
fn a_guests_start_opens_the_seat_menu_with_no_host_command() {
    let (win, st) = setup("seatmenu");
    let port = { let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); l.local_addr().unwrap().port() as i64 };
    let role = iq_sgwplay::local::ChildRole { host: "127.0.0.1".into(), port, seat: 1, screen: 0, pad: String::new(), name: "Ann".into(), password: "t".into(), colour: String::new() };
    st.borrow_mut().start_child(role);
    poker_ui::sync(&win, &st);
    poker_ui::padlayer::run(&win, &st, vec![("start".into(), false)]);
    assert!(win.get_palette_open(), "Start opened a menu");
    let ids: Vec<usize> = st.borrow().seat_palette_entries().iter().map(|c| c.id).collect();
    for host_only in [6, 100, 101, 102, 110, 111, 162, 164] {
        assert!(!ids.contains(&host_only), "the seat menu holds no host command ({host_only}): {ids:?}");
    }
    assert!(ids.contains(&113) && ids.contains(&180), "Disconnect and the text size are there: {ids:?}");
    assert!(ids.contains(&161), "God Mode is every player's own (FIX-GOD-ALL-1): {ids:?}");
}

#[test]
fn the_top_bar_is_reachable_by_pad_and_a_guest_gets_only_its_own_commands() {
    let (win, st) = setup("topbar");
    poker_ui::sync(&win, &st);
    let host_pts: Vec<String> = {
        let mut g = poker_ui::padlayer::PokerPad { win: &win, st: &st };
        iq_pad::screen::PadScreen::points(&mut g).into_iter().map(|p| p.id).collect()
    };
    assert!(host_pts.contains(&"prefs".to_string()) && host_pts.contains(&"tom".to_string()), "{host_pts:?}");
    st.borrow_mut().child = Some(iq_sgwplay::local::ChildRole { host: "127.0.0.1".into(), port: 1, seat: 1, screen: 0, pad: String::new(), name: "Ann".into(), password: String::new(), colour: String::new() });
    let guest_pts: Vec<String> = {
        let mut g = poker_ui::padlayer::PokerPad { win: &win, st: &st };
        iq_pad::screen::PadScreen::points(&mut g).into_iter().map(|p| p.id).collect()
    };
    for host_only in ["tells", "prefs"] {
        assert!(!guest_pts.contains(&host_only.to_string()), "{guest_pts:?}");
    }
    assert!(guest_pts.contains(&"tom".to_string()));
    assert!(guest_pts.contains(&"god".to_string()), "{guest_pts:?}");
}

#[test]
fn r3_opens_pick_mode_only_on_the_pressing_players_monitor() {
    use iq_sgwplay::pads::SharedPads;
    let (_hw, host) = setup("pick2_host");
    let (_cw, copy) = poker_ui::build_seeded(20261203);
    _cw.show().unwrap();
    let (hp, cp) = (SharedPads::new(), SharedPads::new());
    for p in [&hp, &cp] {
        p.plug("p1", "Pad one");
        p.plug("p2", "Pad two");
    }
    host.borrow_mut().pad_source = Box::new(hp.clone());
    copy.borrow_mut().pad_source = Box::new(cp.clone());
    let mut ben = Seat::with(1, "here", "p2", 1);
    ben.name = "Ben".into();
    host.borrow_mut().apply_plan(&Plan::new("pokeriq", "local", vec![Seat::with(0, "here", "p1", 0), ben, Seat::with(2, "ai", "", 0)]));
    assert_eq!(host.borrow().started_copies, [(1, 1)]);
    let port = { let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); l.local_addr().unwrap().port() as i64 };
    let role = iq_sgwplay::local::ChildRole { host: "127.0.0.1".into(), port, seat: 1, screen: 1, pad: "p2".into(), name: "Ben".into(), password: "t".into(), colour: String::new() };
    copy.borrow_mut().start_child(role);
    assert_eq!((host.borrow().fullscreen_wanted, copy.borrow().fullscreen_wanted), (Some(0), Some(1)), "a monitor each");
    let press = |pad: &str, name: &str| {
        for (p, st) in [(&hp, &host), (&cp, &copy)] {
            p.press(pad, name);
            st.borrow_mut().pump_pads(Instant::now());
        }
    };
    let open = |st: &std::rc::Rc<std::cell::RefCell<poker_ui::App>>| st.borrow().pad.as_ref().is_some_and(|d| d.grid_open());
    let run = || {
        poker_ui::padnav::run(&_hw, &host);
        poker_ui::padnav::run(&_cw, &copy);
    };
    press("p2", "rs");
    run();
    assert!(open(&copy) && !open(&host), "Ben's R3: the grid on Ben's monitor only");
    press("p1", "right");
    run();
    assert_eq!(copy.borrow().pad.as_ref().unwrap().grid.as_ref().unwrap().cell, 5, "Ann's D-pad does not move Ben's grid");
    press("p2", "right");
    run();
    assert_eq!(copy.borrow().pad.as_ref().unwrap().grid.as_ref().unwrap().cell, 6, "Ben's D-pad does");
    press("p1", "rs");
    run();
    assert!(open(&host), "Ann's R3: the grid on Ann's monitor");
    press("p2", "b");
    run();
    assert!(!open(&copy) && open(&host), "Ben's B closes his grid only");
    press("p1", "b");
    run();
    assert!(!open(&host));
}

#[test]
fn a_pad_given_to_an_added_window_is_not_the_hosts() {
    let (_w, st) = setup("pick2_added");
    let mut a = st.borrow_mut();
    a.pad_owners.give("p2");
    assert!(!takes(&mut a, "p2"));
    drop(a);
    let pads = iq_sgwplay::pads::SharedPads::new();
    pads.plug("p1", "Pad one");
    pads.plug("p2", "Pad two");
    st.borrow_mut().pad_source = Box::new(pads.clone());
    pads.press("p2", "rs");
    st.borrow_mut().pump_pads(Instant::now());
    poker_ui::padnav::run(&_w, &st);
    assert!(!st.borrow().pad.as_ref().is_some_and(|d| d.grid_open()), "the added player's R3 is not the host's");
    pads.press("p1", "rs");
    st.borrow_mut().pump_pads(Instant::now());
    poker_ui::padnav::run(&_w, &st);
    assert!(st.borrow().pad.as_ref().is_some_and(|d| d.grid_open()), "the host's own pad still opens it");
}

#[test]
fn a_keyboard_players_copy_obeys_no_pad() {
    let (_w, st) = setup("pick2_kbd");
    let port = { let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); l.local_addr().unwrap().port() as i64 };
    let role = iq_sgwplay::local::ChildRole { host: "127.0.0.1".into(), port, seat: 1, screen: 1, pad: String::new(), name: "Kim".into(), password: "t".into(), colour: String::new() };
    st.borrow_mut().start_child(role);
    let mut a = st.borrow_mut();
    assert!(!takes(&mut a, "gilrs:0"));
}
