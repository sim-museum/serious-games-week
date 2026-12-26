// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use go::sgf::Colour;
use go_ui::together_ui::{StartAction, lobby_on_start_with};
use go_ui::{App, MainWindow, refresh};
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, LogicalSize, Model};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn own_home() {
    let h = std::env::temp_dir().join(format!("go_ui_together_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&h);
        std::env::set_var("XDG_CONFIG_HOME", h.join(".config"));
        std::env::set_var("SGW_SCREENS", "1");
    }
    let _ = std::fs::remove_file(h.join(".config/sgw/lobby_go.json"));
}

fn window(pads: &SharedPads) -> (MainWindow, Rc<RefCell<App>>) {
    own_home();
    i_slint_backend_testing::init_no_event_loop();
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

fn pump(win: &MainWindow, st: &Rc<RefCell<App>>) {
    st.borrow_mut().pump_pads(Instant::now());
    go_ui::padnav::run(win, st);
    refresh(win, st);
}

fn last_move(a: &App) -> Option<(i32, i32)> {
    a.game.tree.single_move(a.game.current).ok().flatten().and_then(|m| m.coords)
}

#[test]
fn two_pads_join_start_and_play_by_pad() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    pads.plug("padB", "Pad two");
    let (win, st) = window(&pads);
    st.borrow_mut().open_lobby(Some("local"));
    st.borrow_mut().lobby.as_mut().unwrap().without_setup();
    pump(&win, &st);
    assert!(win.get_lobby_open());
    let d = win.get_lobby();
    assert_eq!(d.rows.row_count(), 2);
    assert_eq!(d.ok_text.as_str(), "Start");
    st.borrow_mut().lobby.as_mut().unwrap().set_who(0, 0);
    st.borrow_mut().lobby.as_mut().unwrap().set_share_screen(true);
    pads.press("padA", "a");
    pads.press("padB", "a");
    pump(&win, &st);
    let d = win.get_lobby();
    assert!(d.rows.row_data(0).unwrap().pad && d.rows.row_data(1).unwrap().pad, "both seats are pads' now");
    assert_ne!(d.rows.row_data(0).unwrap().colour, d.rows.row_data(1).unwrap().colour, "Black and White have their colours");
    pads.press("padA", "start");
    pump(&win, &st);
    assert!(win.get_lobby_open(), "no names yet: the lobby stays");
    pads.press("padA", "x");
    pads.press("padB", "x");
    pump(&win, &st);
    {
        let mut a = st.borrow_mut();
        let l = a.lobby.as_mut().unwrap();
        assert_eq!((l.plan.seats[0].colour.as_str(), l.plan.seats[1].colour.as_str()), ("orange", "sky"), "each pad its own colour");
        l.set_name(0, "Ann");
        l.set_name(1, "Bo");
    }
    pads.press("padA", "start");
    pump(&win, &st);
    assert!(!win.get_lobby_open(), "the lobby closed");
    let (bx, by) = {
        let a = st.borrow();
        assert_eq!(a.together.drivers.len(), 2);
        assert!(a.together.mouse_colour.is_none());
        assert!(!a.player(Colour::B).ai && !a.player(Colour::W).ai, "two people on one board");
        a.game.board_size().unwrap()
    };
    assert!(!win.get_pad_key().is_empty(), "the pad key shows");
    assert_eq!(win.get_pad_rings().row_count(), 2, "each pad's ring is on the board");
    let (cx, cy) = (bx / 2, by / 2);
    for name in ["right", "up", "a"] {
        pads.press("padA", name);
        pump(&win, &st);
    }
    assert_eq!(last_move(&st.borrow()), Some((cx + 1, cy + 1)), "Black played where the frame was");
    pads.press("padA", "a");
    pump(&win, &st);
    assert_eq!(st.borrow().game.tree.depth(st.borrow().game.current).unwrap(), 1, "the other side's move");
    for name in ["left", "a"] {
        pads.press("padB", name);
        pump(&win, &st);
    }
    let a = st.borrow();
    assert_eq!(a.game.tree.depth(a.game.current).unwrap(), 2);
    assert_eq!(last_move(&a), Some((cx - 1, cy)), "White's own frame, from the centre");
    let focus = |path: &str| a.pads.iter().find(|(p, _)| p == path).and_then(|(_, d)| d.focus.id.clone());
    assert_eq!(focus("padA"), Some(format!("p{}_{}", cx + 1, cy + 1)));
    assert_eq!(focus("padB"), Some(format!("p{}_{}", cx - 1, cy)));
}

#[test]
fn sgw_plan_at_start_keyboard_and_a_pad() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    let (win, st) = window(&pads);
    let json = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"padA","screen":0,"name":""},{"index":1,"kind":"here","device":"keyboard","screen":0,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;
    let plan = Plan::from_json(json).unwrap();
    pump(&win, &st);
    assert_eq!(lobby_on_start_with(Some(plan.clone()), false), StartAction::ApplyPlan(plan.clone()));
    assert_eq!(lobby_on_start_with(None, true), StartAction::OpenLobby);
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(plan));
    refresh(&win, &st);
    let (bx, by) = {
        let a = st.borrow();
        assert_eq!(a.together.mouse_colour, Some(Colour::W));
        assert_eq!(a.together.drivers.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["padA"]);
        a.game.board_size().unwrap()
    };
    win.invoke_board_clicked(0, 0);
    assert_eq!(st.borrow().game.tree.depth(st.borrow().game.current).unwrap(), 0, "the mouse does not play Black when a pad does");
    pads.press("padA", "a");
    pump(&win, &st);
    assert_eq!(last_move(&st.borrow()), Some((bx / 2, by / 2)));
    win.invoke_board_clicked(0, 0);
    assert_eq!(last_move(&st.borrow()), Some((0, 0)));
    win.invoke_board_clicked(2, 2);
    assert_eq!(st.borrow().game.tree.depth(st.borrow().game.current).unwrap(), 2);
    st.borrow_mut().run_start_action(StartAction::OpenLobby);
    refresh(&win, &st);
    assert!(win.get_lobby_open());
    win.invoke_lobby_cancel();
    assert!(!win.get_lobby_open());
}

#[test]
fn the_computer_takes_a_seat() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let (win, st) = window(&pads);
    let json = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"ai","device":"","screen":0,"name":""},{"index":1,"kind":"here","device":"keyboard","screen":0,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(json).unwrap()));
    refresh(&win, &st);
    let a = st.borrow();
    assert!(a.player(Colour::B).ai && !a.player(Colour::W).ai, "the computer plays Black, the keyboard White");
    assert!(a.together.drivers.is_empty() && win.get_pad_rings().row_count() == 0 && win.get_pad_key().is_empty());
}

#[test]
fn host_through_the_lobby_listens_and_join_reports_an_unreachable_host() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let (win, st) = window(&pads);
    st.borrow_mut().open_lobby(Some("host"));
    st.borrow_mut().lobby.as_mut().unwrap().without_setup();
    refresh(&win, &st);
    let d = win.get_lobby();
    assert!(d.host && d.ok_text.as_str() == "Open the lobby", "PO 12-14");
    {
        let mut a = st.borrow_mut();
        let l = a.lobby.as_mut().unwrap();
        let net = l.choices("host").iter().position(|c| c.kind == "net").unwrap();
        l.set_who(1, net);
    }
    win.set_lobby_port("47879".into());
    win.invoke_lobby_fields();
    refresh(&win, &st);
    assert!(!win.get_lobby().ok_enabled);
    assert!(win.get_lobby().trouble.contains("Type a name") && !win.get_lobby().trouble.contains("colour"), "{}", win.get_lobby().trouble);
    win.invoke_lobby_name(0, "Ann".into());
    win.invoke_lobby_colour(0, 1);
    refresh(&win, &st);
    assert_eq!(win.get_lobby_pcolours().iter().take(7).collect::<Vec<i32>>(), vec![3, -1, -1, -1, -1, -1, -1], "the colour given is shown, no choice");
    assert!(win.get_lobby().ok_enabled, "{}", win.get_lobby().trouble);
    win.invoke_lobby_ok();
    assert!(!win.get_lobby_open());
    {
        let a = st.borrow();
        assert!(a.net.as_ref().is_some_and(|n| n.link.is_host && n.link.port == 47879), "hosting");
        assert!(a.together.beacon.is_none(), "no LAN announcement in tests");
        let me = a.net.as_ref().unwrap().name.clone();
        assert_eq!(me, "Ann");
        drop(a);
        refresh(&win, &st);
        assert_eq!(win.get_seat_label().as_str(), me);
        assert!(win.get_seat_has_colour(), "the label carries the player's colour");
        assert_eq!(win.get_seat_colour(), slint::Color::from_rgb_u8(230, 159, 0), "the colour given: orange, the first");
        assert_eq!(win.get_window_title().as_str(), format!("Go: {me}"));
    }
    st.borrow_mut().net_leave();
    let json = r#"{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:1","port":0,"password":"","name":"Guest","extra":[]}"#;
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(json).unwrap()));
    let a = st.borrow();
    assert!(a.net.is_none());
    assert!(a.net_log.last().is_some_and(|t| t.starts_with("Could not join 127.0.0.1:1: the host has not opened the lobby")), "{:?}", a.net_log.last());
    assert!(a.lobby.as_ref().is_some_and(|l| l.join_error().starts_with("Could not join")), "the join screen again");
}

fn lobby_with_pad_on_monitor_two(st: &Rc<RefCell<App>>, pads: &SharedPads, win: &MainWindow) {
    st.borrow_mut().open_lobby(Some("local"));
    st.borrow_mut().lobby.as_mut().unwrap().without_setup();
    pump(win, st);
    let _ = pads;
    let mut a = st.borrow_mut();
    let l = a.lobby.as_mut().unwrap();
    l.set_sinks(vec![iq_sgwplay::sound::Sink { name: "alsa_output.b".into(), description: "Speakers B".into(), default: false }]);
    l.set_who(1, 3);
    l.step_sound(1, 1);
    l.set_name(0, "Ann");
    l.set_colour(0, 0);
    l.set_name(1, "Bo");
    l.set_colour(1, 2);
    assert!(l.ok_enabled(), "{}", l.view().trouble);
}

#[test]
fn own_monitors_start_a_copy_for_the_second_player() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    pads.plug("padB", "Pad two");
    let (win, st) = window(&pads);
    unsafe { std::env::set_var("SGW_SCREENS", "2") };
    lobby_with_pad_on_monitor_two(&st, &pads, &win);
    assert_eq!(st.borrow().lobby.as_ref().unwrap().view().layout_text, "Each player on their own monitor");
    st.borrow_mut().lobby_finish();
    refresh(&win, &st);
    let a = st.borrow();
    assert!(a.lobby.is_none(), "the lobby closed");
    assert_eq!(a.started_players.len(), 1, "one copy, for the second player");
    let (seat, host, port, token) = a.started_players[0].clone();
    assert_eq!((seat.index, seat.screen, seat.device.as_str(), host.as_str()), (1, 1, "padB", "127.0.0.1"));
    assert!(port > 0 && !token.is_empty());
    let env = iq_sgwplay::local::copy_env(&seat, &host, port, &token);
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert_eq!((get("SGW_SEAT").as_deref(), get("SGW_SCREEN").as_deref(), get("SGW_PAD").as_deref()), (Some("1"), Some("1"), Some("padB")));
    assert_eq!(get("PIPEWIRE_NODE").as_deref(), Some("alsa_output.b"));
    assert_eq!((get("SGW_NAME").as_deref(), get("SGW_COLOUR").as_deref()), (Some("Bo"), Some("yellow")), "the copy's player and the colour chosen (PO 12-21, item 43: the third colour is yellow)");
    assert_eq!(get("SGW_PASSWORD").as_deref(), Some(token.as_str()));
    assert!(a.children.is_empty(), "tests record the copy, they do not start one");
    assert_eq!(a.screen_wanted, Some(0), "the host's window fills its own seat's monitor");
    assert!(a.net.as_ref().is_some_and(|n| n.link.is_host));
    assert!(a.together.drivers.is_empty(), "the keyboard plays here; the pad is the copy's");
}

#[test]
fn share_one_screen_starts_no_copy_and_both_play_on_one_board() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    pads.plug("padB", "Pad two");
    let (win, st) = window(&pads);
    unsafe { std::env::set_var("SGW_SCREENS", "2") };
    lobby_with_pad_on_monitor_two(&st, &pads, &win);
    st.borrow_mut().lobby.as_mut().unwrap().step_layout(1);
    assert_eq!(st.borrow().lobby.as_ref().unwrap().view().layout_text, "Share one screen");
    st.borrow_mut().lobby_finish();
    refresh(&win, &st);
    let a = st.borrow();
    assert!(a.started_players.is_empty() && a.screen_wanted.is_none());
    assert!(a.net.is_none(), "one board, no table");
    assert_eq!(a.together.drivers.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["padB"]);
    assert!(a.together.mouse_colour.is_some(), "the mouse plays its own colour, the pad the other");
    assert!(!a.player(Colour::B).ai && !a.player(Colour::W).ai);
    drop(a);
    refresh(&win, &st);
    assert_eq!(win.get_seat_label().as_str(), "Black, Ann   White, Bo");
    assert_eq!(win.get_window_title().as_str(), "Go: Black, Ann   White, Bo");
}

#[test]
fn a_copy_takes_its_seat_pad_monitor_and_is_a_guest() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padB", "Pad two");
    let (win, st) = window(&pads);
    pump(&win, &st);
    let mut seat = iq_sgwplay::seats::Seat::with(1, "here", "padB", 1);
    seat.name = "Ann".into();
    seat.colour = "pink".into();
    let env = iq_sgwplay::local::copy_env(&seat, "127.0.0.1", 1, "tok");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let role = iq_sgwplay::local::child_role_with(&get, 47830).unwrap();
    assert_eq!((role.seat, role.screen, role.pad.as_str(), role.name.as_str()), (1, 1, "padB", "Ann"));
    assert!(!st.borrow().pad_is_guest("padB"));
    assert!(st.borrow_mut().start_child_role(Some(role)));
    let a = st.borrow();
    assert!(a.child);
    assert_eq!(a.screen_wanted, Some(1), "the copy fills its own monitor");
    assert!(a.win_mode.tile.is_some_and(|t| t.windows >= 2), "PO 12-11: a copy is one of several windows here, never full screen");
    assert_eq!(a.together.drivers.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["padB"]);
    assert!(a.pad_is_guest("padB"), "a copy is a guest for the pad layer");
    assert_eq!((a.seat_label().as_str(), a.seat_colour.as_str()), ("White, Ann", "pink"), "PO 12-11: the copy's window names its player in her colour");
    drop(a);
    assert!(!st.borrow_mut().start_child_role(None), "a normal start is no copy");
}

fn couch_plan() -> Plan {
    let json = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"gilrs:1","screen":1,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;
    Plan::from_json(json).unwrap()
}

fn depth(st: &Rc<RefCell<App>>) -> i32 {
    let a = st.borrow();
    a.game.tree.depth(a.game.current).unwrap()
}

#[test]
fn couch_the_keyboard_window_ignores_the_other_seats_pad() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("gilrs:1", "Pad two");
    let (win, st) = window(&pads);
    pump(&win, &st);
    st.borrow_mut().apply_plan(&couch_plan());
    refresh(&win, &st);
    {
        let a = st.borrow();
        assert_eq!(a.started_players.len(), 1, "White's window is started");
        let s = &a.started_players[0].0;
        assert_eq!((s.index, s.screen, s.device.as_str(), s.name.as_str()), (1, 1, "gilrs:1", ""), "the copy gets White's monitor, pad and typed name");
        assert_eq!(a.screen_wanted, Some(0), "this window fills Black's monitor");
        assert_eq!(a.win_mode.tile, Some(iq_sgwplay::windows_here::Tile { windows: 2, slot: 0, on_monitor: 1 }));
    }
    assert_eq!(win.get_window_title().as_str(), "Go: Black, Ann");
    assert_eq!(win.get_seat_label().as_str(), "Black, Ann");
    pads.press("gilrs:1", "a");
    pump(&win, &st);
    assert_eq!(depth(&st), 0, "the other seat's pad does not act on this board");
    {
        let a = st.borrow();
        assert!(a.screen_wanted.is_none() && a.win_mode.seat == Some(0), "placed on Black's monitor");
        assert!(!a.win_mode.is_full && !win.window().is_fullscreen(), "a window, not full screen");
    }
    win.invoke_board_clicked(0, 0);
    assert_eq!(last_move(&st.borrow()), Some((0, 0)));
    st.borrow_mut().apply_plan(&Plan::from_json(r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":""},{"index":1,"kind":"ai","device":"","screen":0,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#).unwrap());
    refresh(&win, &st);
    assert!(!st.borrow().pad_owners.exclusive() && !st.borrow().keys_off);
    assert_eq!(win.get_window_title().as_str(), "Go");
    assert_eq!(win.get_seat_label().as_str(), "");
}

#[test]
fn couch_the_pad_window_takes_only_its_own_pad() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("gilrs:0", "Pad one");
    pads.plug("gilrs:1", "Pad two");
    let (win, st) = window(&pads);
    let seat = couch_plan().seats[1].clone();
    let env = iq_sgwplay::local::copy_env(&seat, "127.0.0.1", 1, "tok");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let role = iq_sgwplay::local::child_role_with(&get, 47830).unwrap();
    assert!(st.borrow_mut().start_child_role(Some(role)));
    refresh(&win, &st);
    {
        let a = st.borrow();
        assert_eq!(a.screen_wanted, Some(1), "the copy fills White's monitor");
        assert!(a.keys_off, "a pad seat's window takes no keys or clicks");
    }
    assert_eq!(win.get_window_title().as_str(), "Go: White, Pad player", "no name typed: the name the table knows");
    assert_eq!(win.get_seat_label().as_str(), "White, Pad player");
    pads.press("gilrs:0", "a");
    pump(&win, &st);
    assert_eq!(depth(&st), 0, "another pad does not act on this board");
    win.invoke_board_clicked(0, 0);
    win.invoke_pass();
    assert_eq!(depth(&st), 0, "the mouse does not play on a pad seat's board");
    assert!(win.invoke_key(" ".into(), false, false, false, false, false, false), "keys are swallowed");
    pads.press("gilrs:1", "a");
    pump(&win, &st);
    assert_eq!(depth(&st), 1, "the seat's own pad plays");
}

#[test]
fn a_guest_never_plays_under_the_hosts_colour() {
    use go_ui::net::guest_colour;
    assert_eq!(guest_colour("green", "sky"), "green");
    assert_eq!(guest_colour("sky", "sky"), "orange");
    assert_eq!(guest_colour("orange", "orange"), "sky");
    assert_eq!(guest_colour("", "orange"), "sky");
}

#[test]
fn a_copy_given_the_pads_node_id_takes_it_under_its_own_number() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let node = "evdev:/dev/input/by-id/usb-Xbox_360_pad-event-joystick";
    let pads = SharedPads::new();
    pads.plug("gilrs:0", "Xbox 360 Controller");
    pads.set_node("gilrs:0", node);
    pads.plug("gilrs:1", "Other pad");
    pads.set_node("gilrs:1", "evdev:/dev/input/event30");
    let (win, st) = window(&pads);
    pump(&win, &st);
    let mut seat = iq_sgwplay::seats::Seat::with(1, "here", node, 1);
    seat.name = "Ann".into();
    let env = iq_sgwplay::local::copy_env(&seat, "127.0.0.1", 1, "tok");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert!(st.borrow_mut().start_child_role(iq_sgwplay::local::child_role_with(&get, 47830)));
    let a = st.borrow();
    assert_eq!(a.together.drivers.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["gilrs:0"]);
    let only = &a.pad_owners;
    assert!(only.exclusive() && only.mine().iter().any(|d| d == "gilrs:0") && !only.mine().iter().any(|d| d == "gilrs:1"));
}

#[test]
fn r3_opens_pick_mode_only_on_the_pressing_players_monitor() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    pads.plug("padB", "Pad two");
    let (win, st) = window(&pads);
    unsafe { std::env::set_var("SGW_SCREENS", "2") };
    lobby_with_pad_on_monitor_two(&st, &pads, &win);
    st.borrow_mut().lobby_finish();
    let grid_open = |st: &Rc<RefCell<App>>| st.borrow().pads.iter().any(|(_, d)| d.grid_open());
    let cpads = SharedPads::new();
    cpads.plug("padA", "Pad one");
    cpads.plug("padB", "Pad two");
    let (cwin, copy) = go_ui::build();
    cwin.window().set_size(LogicalSize::new(1600.0, 960.0));
    cwin.show().unwrap();
    {
        let mut c = copy.borrow_mut();
        c.engine_allowed = false;
        c.pad_source = Box::new(cpads.clone());
    }
    pump(&cwin, &copy);
    let (seat, _, _, _) = st.borrow().started_players[0].clone();
    let env = iq_sgwplay::local::copy_env(&seat, "127.0.0.1", 1, "tok");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert!(copy.borrow_mut().start_child_role(iq_sgwplay::local::child_role_with(&get, 47830)));
    assert_eq!((st.borrow().screen_wanted, copy.borrow().screen_wanted), (Some(0), Some(1)), "a monitor each");
    let press = |pad: &str, name: &str| {
        pads.press(pad, name);
        cpads.press(pad, name);
        pump(&win, &st);
        pump(&cwin, &copy);
    };
    assert!(st.borrow().pad_owners.others().iter().any(|d| d == "padB"), "the host knows padB is the copy's");
    press("padB", "rs");
    assert!(grid_open(&copy) && !grid_open(&st), "Bo's R3: the grid on Bo's monitor only");
    press("padA", "rs");
    assert!(!grid_open(&st), "the host plays on the keyboard: no pad opens a grid on its monitor");
    let cell = |st: &Rc<RefCell<App>>| st.borrow().pads.iter().find_map(|(_, d)| d.grid.as_ref().map(|g| g.cell));
    press("padA", "right");
    assert_eq!(cell(&copy), Some(5), "another pad does not move Bo's grid");
    press("padB", "right");
    assert_eq!(cell(&copy), Some(6), "Bo's D-pad does");
    press("padB", "b");
    assert!(!grid_open(&copy));
}
