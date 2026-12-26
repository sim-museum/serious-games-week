// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use kramnik::together::{StartAction, lobby_on_start_with};
use kramnik::{Color, Mode};
use kramnik_ui::{App, MainWindow, refresh};
use slint::{ComponentHandle, LogicalSize, Model};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn own_home() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_together_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let _ = std::fs::remove_file(h.join(".config/sgw/lobby_kramnikchess.json"));
}

fn window(pads: &SharedPads) -> (MainWindow, Rc<RefCell<App>>) {
    own_home();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    st.borrow_mut().pad_source = Box::new(pads.clone());
    (win, st)
}

fn pump(win: &MainWindow, st: &Rc<RefCell<App>>) {
    st.borrow_mut().pump_pads(Instant::now());
    kramnik_ui::padnav::run(win, st);
    refresh(win, st);
}

fn sq(name: &str) -> usize {
    let b = name.as_bytes();
    (7 - (b[1] - b'1') as usize) * 8 + (b[0] - b'a') as usize
}

#[test]
fn two_pads_join_start_and_play_a_game_by_pad() {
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
    assert!(d.pad_seen.contains("Pad two pressed A"), "{}", d.pad_seen);
    assert_ne!(d.rows.row_data(0).unwrap().colour, d.rows.row_data(1).unwrap().colour, "seats have their colours");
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
    {
        let a = st.borrow();
        assert_eq!(a.mode_sel, 1, "two players on one board");
        assert_eq!(a.together.drivers.len(), 2);
        assert!(a.together.mouse_colour.is_none());
        assert_eq!(a.game.mode, Mode::Human);
    }
    assert!(!win.get_pad_key().is_empty(), "the pad key shows");
    for name in ["up", "a", "up", "up", "a"] {
        pads.press("padA", name);
        pump(&win, &st);
    }
    assert_eq!(st.borrow().game.history.len(), 1, "e4 was played by the pad");
    assert_eq!(st.borrow().game.history[0].san, "e4");
    pads.press("padA", "a");
    pump(&win, &st);
    assert_eq!(st.borrow().game.history.len(), 1, "the other side's move");
    for name in ["down", "a", "down", "down", "a"] {
        pads.press("padB", name);
        pump(&win, &st);
    }
    let a = st.borrow();
    assert_eq!(a.game.history.iter().map(|h| h.san.as_str()).collect::<Vec<_>>(), ["e4", "e5"]);
    let focus = |path: &str| a.pads.iter().find(|(p, _)| p == path).and_then(|(_, d)| d.focus.id.clone());
    assert_eq!(focus("padA"), Some(format!("sq{}", sq("e4"))));
    assert_eq!(focus("padB"), Some(format!("sq{}", sq("e5"))));
    assert_eq!(win.get_pad_rings().row_count(), 2, "both pads' rings are on show");
}

#[test]
fn sgw_plan_at_start_is_applied_like_the_python() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    let (win, st) = window(&pads);
    let json = r#"{"game":"kramnikchess","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":""},{"index":1,"kind":"here","device":"padA","screen":0,"name":""}],"address":"","port":47810,"password":"","name":"","extra":[]}"#;
    let plan = Plan::from_json(json).unwrap();
    pump(&win, &st);
    assert_eq!(lobby_on_start_with(Some(plan.clone()), false), StartAction::ApplyPlan(plan.clone()));
    assert_eq!(lobby_on_start_with(None, true), StartAction::OpenLobby);
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(plan));
    refresh(&win, &st);
    {
        let a = st.borrow();
        assert_eq!(a.game.mode, Mode::Human);
        assert_eq!(a.together.mouse_colour, Some("w"));
        assert_eq!(a.together.drivers.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["padA"]);
    }
    {
        let mut a = st.borrow_mut();
        a.click_square_by(sq("e2"), None);
        a.click_square_by(sq("e4"), None);
        assert_eq!(a.game.history.len(), 1);
        a.click_square_by(sq("e7"), None);
        a.click_square_by(sq("e5"), None);
        assert_eq!(a.game.history.len(), 1, "the mouse does not play Black when a pad does");
    }
    for name in ["down", "a", "down", "down", "a"] {
        pads.press("padA", name);
        pump(&win, &st);
    }
    assert_eq!(st.borrow().game.history.len(), 2, "Black's pad played e5");
    assert_eq!(st.borrow().game.turn, Color::W);
    st.borrow_mut().run_start_action(StartAction::OpenLobby);
    refresh(&win, &st);
    assert!(win.get_lobby_open());
    win.invoke_lobby_cancel();
    assert!(!win.get_lobby_open());
}

#[test]
fn host_plan_listens_and_the_lobby_ok_button_starts_it() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let (win, st) = window(&pads);
    st.borrow_mut().open_lobby(Some("host"));
    st.borrow_mut().lobby.as_mut().unwrap().without_setup();
    refresh(&win, &st);
    let d = win.get_lobby();
    assert!(d.host && d.ok_text.as_str() == "Open the lobby", "PO 12-14");
    assert!(d.addresses.as_str().len() > 3);
    {
        let mut a = st.borrow_mut();
        let l = a.lobby.as_mut().unwrap();
        let net = l.choices("host").iter().position(|c| c.kind == "net").unwrap();
        l.set_who(1, net);
    }
    win.set_lobby_port("47877".into());
    win.invoke_lobby_fields();
    refresh(&win, &st);
    assert!(!win.get_lobby().ok_enabled);
    win.invoke_lobby_name(0, "Ann".into());
    win.invoke_lobby_colour(0, 4);
    refresh(&win, &st);
    assert!(win.get_lobby().ok_enabled, "{}", win.get_lobby().trouble);
    win.invoke_lobby_ok();
    assert!(!win.get_lobby_open());
    {
        let a = st.borrow();
        assert!(a.net.is_some(), "hosting");
        assert_eq!(a.net_port(), 47877);
        assert_eq!(a.announcer.colours, vec!["orange".to_string()], "the beacon names the host's colour (PO 12-21, item 43: given, the first free one)");
        drop(a);
        refresh(&win, &st);
        assert_eq!(win.get_seat_label().as_str(), "Ann", "the host's window names its player");
        assert_eq!(win.get_window_title().as_str(), "Kramnik Chess: Ann");
        assert!(win.get_seat_has_colour());
    }
    st.borrow_mut().leave_network();
}

fn lobby_with_pad_on_monitor_two(st: &Rc<RefCell<App>>, win: &MainWindow) {
    st.borrow_mut().open_lobby(Some("local"));
    st.borrow_mut().lobby.as_mut().unwrap().without_setup();
    pump(win, st);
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
    lobby_with_pad_on_monitor_two(&st, &win);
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
    assert_eq!((a.seat_label().as_str(), a.seat_colour.as_str()), ("White, Ann", "orange"), "this window's player");
    assert!(a.children.is_empty(), "tests record the copy, they do not start one");
    assert_eq!(a.screen_wanted, Some(0), "the host's window fills its own seat's monitor");
    assert!(a.net.is_some());
}

#[test]
fn share_one_screen_starts_no_copy_and_both_play_on_one_board() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    pads.plug("padB", "Pad two");
    let (win, st) = window(&pads);
    unsafe { std::env::set_var("SGW_SCREENS", "2") };
    lobby_with_pad_on_monitor_two(&st, &win);
    st.borrow_mut().lobby.as_mut().unwrap().step_layout(1);
    assert_eq!(st.borrow().lobby.as_ref().unwrap().view().layout_text, "Share one screen");
    st.borrow_mut().lobby_finish();
    refresh(&win, &st);
    let a = st.borrow();
    assert!(a.started_players.is_empty() && a.screen_wanted.is_none());
    assert!(a.net.is_none(), "one board, no table");
    assert_eq!(a.mode_sel, 1, "two players on one board");
    assert_eq!(a.together.drivers.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["padB"]);
    assert!(a.together.mouse_colour.is_some());
    assert_eq!(a.seat_label(), "White, Ann   Black, Bo");
    assert_eq!(a.window_title(), "Kramnik Chess: White, Ann   Black, Bo");
}

fn couch_plan() -> Plan {
    let json = r#"{"game":"kramnikchess","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"gilrs:1","screen":1,"name":"Bo"}],"address":"","port":47810,"password":"","name":"","extra":[]}"#;
    Plan::from_json(json).unwrap()
}

fn layer_knows(st: &Rc<RefCell<App>>, path: &str) -> bool {
    st.borrow().pads.iter().any(|(p, _)| p == path)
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
        assert_eq!(a.started_players.len(), 1, "Black's window is started");
        let s = &a.started_players[0].0;
        assert_eq!((s.index, s.screen, s.device.as_str(), s.name.as_str()), (1, 1, "gilrs:1", "Bo"), "the copy gets Black's monitor, pad and name");
        assert_eq!(a.screen_wanted, Some(0), "this window fills White's monitor");
        assert!(!a.keys_off);
        assert_eq!(a.win_mode.tile, Some(iq_sgwplay::windows_here::Tile { windows: 2, slot: 0, on_monitor: 1 }));
    }
    assert_eq!(win.get_window_title().as_str(), "Kramnik Chess: White, Ann");
    assert_eq!(win.get_seat_label().as_str(), "White, Ann");
    for name in ["up", "a", "up", "up", "a"] {
        pads.press("gilrs:1", name);
        pump(&win, &st);
    }
    assert!(!layer_knows(&st, "gilrs:1"), "the other seat's pad never reached the pad layer");
    assert!(st.borrow().game.history.is_empty(), "the other seat's pad does not act on this board");
    {
        let a = st.borrow();
        assert!(a.screen_wanted.is_none() && a.win_mode.seat == Some(0), "placed on White's monitor");
        assert!(!a.win_mode.is_full && !win.window().is_fullscreen(), "a window, not full screen");
    }
    win.invoke_board_pressed(4, 6);
    win.invoke_board_pressed(4, 4);
    assert_eq!(st.borrow().game.history.iter().map(|h| h.san.as_str()).collect::<Vec<_>>(), ["e4"]);
    st.borrow_mut().leave_network();
    refresh(&win, &st);
    assert!(!st.borrow().pad_owners.exclusive(), "off the table every pad counts again");
    assert_eq!(win.get_window_title().as_str(), "Kramnik Chess");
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
    let role = iq_sgwplay::local::child_role_with(&get, 47810).unwrap();
    assert_eq!(role.screen, 1);
    assert!(st.borrow_mut().start_child_role(Some(role)));
    refresh(&win, &st);
    {
        let a = st.borrow();
        assert_eq!(a.screen_wanted, Some(1), "the copy fills Black's monitor");
        assert!(a.keys_off, "a pad seat's window takes no keys or clicks");
        assert_eq!(a.together.drivers.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["gilrs:1"]);
    }
    assert_eq!(win.get_window_title().as_str(), "Kramnik Chess: Black, Bo");
    assert_eq!(win.get_seat_label().as_str(), "Black, Bo");
    for name in ["up", "a", "up", "up", "a"] {
        pads.press("gilrs:0", name);
        pump(&win, &st);
    }
    assert!(!layer_knows(&st, "gilrs:0"), "another pad never reached the pad layer");
    win.invoke_board_pressed(4, 6);
    assert!(st.borrow().selected.is_none(), "the mouse picks nothing up on a pad seat's board");
    assert!(win.invoke_key("e".into(), false, false, false, false, false, false), "keys are swallowed");
    for name in ["up", "a"] {
        pads.press("gilrs:1", name);
        pump(&win, &st);
    }
    assert!(st.borrow().selected.is_some(), "the seat's own pad picks a piece up");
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
    let (_win, st) = window(&pads);
    let mut seat = couch_plan().seats[1].clone();
    seat.device = node.into();
    let env = iq_sgwplay::local::copy_env(&seat, "127.0.0.1", 1, "tok");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert!(st.borrow_mut().start_child_role(iq_sgwplay::local::child_role_with(&get, 47810)));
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
    lobby_with_pad_on_monitor_two(&st, &win);
    st.borrow_mut().lobby_finish();
    st.borrow_mut().pad_owners.obey_free_pads();
    let grid_open = |st: &Rc<RefCell<App>>| st.borrow().pads.iter().any(|(_, d)| d.grid_open());
    let cell = |st: &Rc<RefCell<App>>| st.borrow().pads.iter().find_map(|(_, d)| d.grid.as_ref().map(|g| g.cell));
    let cpads = SharedPads::new();
    cpads.plug("padA", "Pad one");
    cpads.plug("padB", "Pad two");
    let (cwin, copy) = kramnik_ui::build();
    cwin.window().set_size(LogicalSize::new(1600.0, 960.0));
    cwin.show().unwrap();
    copy.borrow_mut().pad_source = Box::new(cpads.clone());
    pump(&cwin, &copy);
    let (seat, _, _, _) = st.borrow().started_players[0].clone();
    let env = iq_sgwplay::local::copy_env(&seat, "127.0.0.1", 1, "tok");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert!(copy.borrow_mut().start_child_role(iq_sgwplay::local::child_role_with(&get, 47811)));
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
    press("padA", "right");
    assert_eq!(cell(&copy), Some(5), "another pad does not move Bo's grid");
    press("padB", "left");
    assert_eq!(cell(&copy), Some(4), "Bo's D-pad does");
    press("padB", "b");
    assert!(!grid_open(&copy) && !grid_open(&st));
}
