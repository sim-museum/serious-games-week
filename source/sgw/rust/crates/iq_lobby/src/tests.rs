// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::*;

const NESW: [&str; 4] = ["North", "East", "South", "West"];

fn addr() -> Vec<(String, String)> {
    vec![("192.168.1.5".into(), "local network".into())]
}

#[test]
fn host_decides_the_host_starts_and_the_computer_takes_the_open_seats() {
    let mut r = Room::host("Bridge", StartRule::HostDecides, "Dana", &NESW, 2, None, 47931, addr());
    r.set_member(1, Some(Member::computer("the computer (the lobby gave it this seat)")));
    let v = r.view();
    assert_eq!(v.title, "Bridge: waiting room (host)");
    assert_eq!(v.head, "Hosting on port 47931. Players on this local network see this table in their lobby; or they type one of these:");
    assert_eq!(v.addresses, "On this local network: 192.168.1.5:47931");
    assert_eq!(v.status, "1/4 seats have people. Start Game fills the empty seats with the computer.");
    assert_eq!((v.start_text.as_str(), v.can_start, v.leave_text.as_str()), ("Start Game", true, "Cancel"));
    assert!(v.rows.iter().all(|r| r.badge.is_empty()), "no Ready badges when the host decides");
    assert_eq!(v.rows[2].who, "Dana (you, the host)");
    assert_eq!(v.rows[2].state, RowState::You);
    assert_eq!(v.rows[1].state, RowState::Computer);
    assert_eq!(v.rows[0].who, "open: nobody yet (the computer plays it if left empty)");
    assert_eq!(v.rows[0].state, RowState::Free);
    assert_eq!(r.toggle_ready(), None, "no Ready when the host decides");
    r.joined(0, "Gus", None);
    assert_eq!(r.view().status, "2/4 seats have people. Start Game fills the empty seats with the computer.");
    assert!(r.announcing());
    assert_eq!(r.start(), Ok(vec![3]), "West goes to the computer");
    assert!(r.started() && !r.announcing(), "the table is withdrawn from the lobbies at the start");
    assert_eq!(r.who[3].as_ref().map(|m| m.computer), Some(true));
    assert!(!r.can_start(), "one start");
}

#[test]
fn host_decides_guest_seat_board() {
    let mut g = Room::guest("Bridge", StartRule::HostDecides, "Gus", &NESW, "Connecting to 127.0.0.1:47932 ...");
    g.target = Some("127.0.0.1:47932".into());
    g.pick_seats = true;
    let v = g.view();
    assert_eq!(v.title, "Bridge: joining 127.0.0.1:47932");
    assert_eq!(v.status, "Connecting to 127.0.0.1:47932 ...");
    assert!(!v.pick && v.start_text.is_empty() && v.leave_text == "Leave Table");
    assert!(v.rows.iter().all(|r| r.state == RowState::Computer && r.who.is_empty()), "seats unknown before the host answers");
    g.set_connected(true);
    g.set_member(3, Some(Member::person("Ann", None)));
    g.host_seat = Some(3);
    g.set_member(1, Some(Member::computer("the computer")));
    let v = g.view();
    assert!(v.pick);
    assert_eq!(v.status, "Connected. Click an empty seat to claim it.");
    assert_eq!(v.rows[3].who, "Ann (host)");
    assert_eq!(v.rows[0].who, "free: click to sit here");
    g.seat_me(Some(2));
    let v = g.view();
    assert_eq!(v.rows[2].who, "Gus (you)");
    assert_eq!(v.rows[2].state, RowState::You);
    assert_eq!(v.status, "Seated at South. Waiting for the host to start the game...");
    g.status_line = Some("Requesting seat N ...".into());
    assert_eq!(g.view().status, "Requesting seat N ...", "the game's own status line wins");
    assert!(g.start().is_err(), "a guest does not start");
}

#[test]
fn everyone_ready_opens_only_when_every_seat_is_taken_and_ready() {
    let mut r = Room::host("Game", StartRule::EveryoneReady, "Ann", &["White", "Black"], 0, None, 47810, addr());
    assert_eq!(r.view().addresses, "On this local network: 192.168.1.5:47810");
    assert_eq!(r.view().rows[0].badge, "Not ready");
    assert_eq!(r.toggle_ready(), Some(true));
    assert!(!r.everyone_ready() && !r.can_start(), "nobody has joined");
    assert_eq!(r.view().status, "Ready: waiting for a player to join…");
    assert_eq!(r.view().start_text, "Not ready");
    r.joined(1, "Bo", None);
    assert_eq!(r.view().status, "Ready: waiting for Bo.");
    r.ready_from(1, true);
    assert!(r.everyone_ready() && r.can_start());
    assert_eq!(r.view().rows[1].badge, "Ready");
    assert!(r.view().rows[1].ready);
    r.toggle_ready();
    assert_eq!(r.view().status, "Bo is ready: press Start to begin.");
    r.toggle_ready();
    r.left(Some(1), "Bo left");
    assert!(r.view().rows[1].state == RowState::Free && !r.everyone_ready());
    assert_eq!(r.view().error, "Bo left.");
    r.joined(1, "Bo", None);
    assert_eq!(r.view().error, "", "a new player clears the red line");
}

#[test]
fn everyone_ready_guest_and_a_host_who_leaves() {
    let mut g = Room::guest("Game", StartRule::EveryoneReady, "Bo", &["White", "Black"], "Connecting ...");
    g.words.host_mark = "(the host)".into();
    assert_eq!(g.toggle_ready(), None, "no Start before the host answered");
    assert_eq!(g.view().status, "Connecting ...");
    assert_eq!(g.view().title, "Game: joining a table");
    g.host_said("Ann", 0, 1, None);
    assert_eq!(g.view().rows[0].who, "Ann (the host)");
    assert_eq!(g.view().rows[1].who, "Bo (you)");
    assert_eq!(g.view().title, "Game: joining Ann's table");
    assert_eq!(g.view().start_text, "Start", "a guest presses Start too");
    assert_eq!(g.toggle_ready(), Some(true));
    g.ready_from(0, true);
    assert!(g.everyone_ready());
    g.left(None, "Ann left");
    let v = g.view();
    assert!(!v.can_start && v.error == "Ann left." && v.status == "Press Leave Table to go back.");
    assert!(!g.view().rows[0].ready, "the host's Ready is gone with the host");
    assert_eq!(g.leave(), Leaving::LeaveTable);
    assert!(g.closed());
}

#[test]
fn leave_and_cancel() {
    let mut r = Room::host("Game", StartRule::HostDecides, "Ann", &["A", "B"], 0, None, 1, vec![]);
    assert_eq!(r.view().addresses, "no network found");
    assert!(r.announcing());
    assert_eq!(r.leave(), Leaving::CloseTable);
    assert!(!r.announcing() && !r.can_start() && r.start().is_err(), "a cancelled room neither announces nor starts");
    let mut r = Room::host("Game", StartRule::EveryoneReady, "Ann", &["A", "B"], 0, None, 1, vec![]);
    r.joined(1, "Bo", None);
    r.left(Some(0), "Ann left");
    assert!(r.who[0].is_some(), "the host's own seat is never emptied by a leave message");
}

#[test]
fn colours_taken_and_free() {
    let palette = [(230, 159, 0), (86, 180, 233), (0, 158, 115)];
    let mut r = Room::host("Game", StartRule::EveryoneReady, "Ann", &["A", "B", "C"], 0, Some(palette[0]), 1, vec![]);
    assert!(r.colour_taken(palette[0], None));
    assert!(!r.colour_taken(palette[0], Some(0)), "one's own colour is not taken from oneself");
    assert_eq!(r.free_colour(&palette, Some(palette[0]), None), Some(palette[1]), "wanted but taken: the next free");
    assert_eq!(r.free_colour(&palette, Some(palette[2]), None), Some(palette[2]), "wanted and free");
    r.joined(1, "Bo", Some(palette[1]));
    r.joined(2, "Cy", Some(palette[2]));
    assert_eq!(r.free_colour(&palette, None, None), None, "all taken");
    r.set_colour(2, None);
    assert_eq!(r.free_colour(&palette, None, None), Some(palette[2]), "Cy gave it back");
    assert!(r.view().show_colour);
    let b = Room::host("Bridge", StartRule::HostDecides, "Dana", &NESW, 2, None, 1, vec![]);
    assert!(!b.view().show_colour, "no colours given: no colour stripe (Bridge's look)");
}

#[test]
fn announce_on_and_off() {
    let mut r = Room::host("Game", StartRule::HostDecides, "Ann", &["A", "B"], 0, None, 1, vec![]);
    assert!(r.announcing(), "on by default");
    r.set_announce(false);
    assert!(!r.announcing());
    r.set_announce(true);
    assert!(r.announcing());
    r.start().unwrap();
    assert!(!r.announcing(), "withdrawn at the start");
    let g = Room::guest("Game", StartRule::HostDecides, "Bo", &["A", "B"], "");
    assert!(!g.announcing(), "a guest never announces");
}

#[test]
fn three_players_sit_in_seat_order() {
    let mut r = Room::host("Poker", StartRule::HostDecides, "Ann", &["Seat 1", "Seat 2", "Seat 3", "Seat 4"], 0, None, 1, vec![]);
    assert_eq!(r.join_first_free("Bo", None), Some(1));
    assert_eq!(r.join_first_free("Cy", None), Some(2));
    let v = r.view();
    let who: Vec<&str> = v.rows.iter().map(|r| r.who.as_str()).collect();
    assert_eq!(who, ["Ann (you, the host)", "Bo", "Cy", "open: nobody yet (the computer plays it if left empty)"]);
    assert_eq!(v.status, "3/4 seats have people. Start Game fills the empty seats with the computer.");
    r.left(Some(1), "Bo left");
    assert_eq!(r.join_first_free("Di", None), Some(1), "the seat Bo left is the first free one");
    assert_eq!(r.join_first_free("Ed", None), Some(3));
    assert_eq!(r.join_first_free("Flo", None), None, "full");
    let mut e = Room::host("Racing", StartRule::EveryoneReady, "Ann", &["Car 1", "Car 2", "Car 3"], 0, None, 1, vec![]);
    e.join_first_free("Bo", None);
    e.join_first_free("Cy", None);
    e.toggle_ready();
    assert_eq!(e.view().status, "Ready: waiting for Bo, Cy.");
    e.ready_from(2, true);
    assert_eq!(e.view().status, "Ready: waiting for Bo.");
    e.ready_from(1, true);
    assert!(e.can_start());
}

#[test]
fn extra_column_and_words_without_keys() {
    let mut r = Room::host("Racing", StartRule::EveryoneReady, "Ann", &["Car 1", "Car 2"], 0, None, 1, vec![]);
    r.words.start = "Start (Enter, pad A)".into();
    if let Some(m) = r.who[0].as_mut() {
        m.extra = "Roadster".into();
    }
    r.joined(1, "Bo", None);
    let v = r.view();
    assert!(v.show_extra && v.rows[0].extra == "Roadster");
    assert_eq!(v.start_text, "Start (Enter, pad A)");
    assert_eq!(v.status, "Press Start when you are ready.", "the status line names the button without its keys");
}

#[test]
fn host_decides_with_guests_ready_and_a_second_press_for_open_seats() {
    let mut r = Room::host("Sim Racing", StartRule::HostDecides, "Ann", &["Car 1", "Car 2", "Car 3"], 0, None, 1, vec![]);
    r.guests_ready = true;
    r.confirm_open = true;
    assert_eq!(r.toggle_ready(), None, "the host has no Ready");
    assert!(!r.can_start());
    assert_eq!(r.start(), Err("Nobody has joined yet: Start Game is on once a player has joined and pressed Ready.".into()));
    r.joined(1, "Bo", None);
    let v = r.view();
    assert_eq!((v.rows[0].badge.as_str(), v.rows[1].badge.as_str()), ("", "Not ready"), "the guests' Ready only");
    assert_eq!(v.status, "Waiting for Bo to press Ready.");
    assert!(r.start().is_err() && r.view().error == "Waiting for Bo to press Ready.");
    r.ready_from(1, true);
    assert!(r.can_start());
    assert_eq!(r.start(), Err("Car 3 still open: press Start Game again to start without it.".into()), "the first press asks");
    assert_eq!(r.view().error, "Car 3 still open: press Start Game again to start without it.");
    assert_eq!(r.start(), Ok(vec![2]), "the second press starts without it");
    assert_eq!(r.view().error, "");
    let mut r = Room::host("Sim Racing", StartRule::HostDecides, "Ann", &["Car 1", "Car 2", "Car 3"], 0, None, 1, vec![]);
    r.guests_ready = true;
    r.confirm_open = true;
    r.joined(1, "Bo", None);
    r.ready_from(1, true);
    assert!(r.start().is_err());
    r.joined(2, "Cy", None);
    assert!(r.start().is_err(), "Cy is not ready");
    r.ready_from(2, true);
    assert_eq!(r.start(), Ok(vec![]), "full and ready: one press");
    let mut g = Room::guest("Sim Racing", StartRule::HostDecides, "Bo", &["Car 1", "Car 2"], "");
    g.guests_ready = true;
    g.host_said("Ann", 0, 1, None);
    assert_eq!(g.view().start_text, "Ready");
    assert_eq!(g.toggle_ready(), Some(true));
    assert_eq!(g.view().start_text, "Not ready");
    assert_eq!(g.view().rows[1].badge, "Ready");
    assert_eq!(g.view().rows[0].badge, "", "the host's row has no badge");
}

#[test]
fn the_task_the_controllers_and_back_to_the_room() {
    let mut h = Room::host("Sim Racing", StartRule::HostDecides, "Ann", &["Grid 1", "Grid 2", "Grid 3"], 0, None, 47840, addr());
    h.guests_ready = true;
    h.tasks = vec!["Practice".into(), "Qualifying".into(), "Race".into(), "Skidpad".into()];
    h.task = Task::new("Race", "Coast road, 5 laps, 1967 cars");
    h.words.task_hint = "Tab or pad Y: another task".into();
    h.set_my_controller(Controller::device("wheel", true));
    h.joined(1, "Bo", None);
    h.set_controller(1, Controller::device("gamepad", false));
    h.ready_from(1, true);
    let v = h.view();
    assert_eq!((v.task.as_str(), v.task_detail.as_str(), v.task_choose, v.task_hint.as_str()), ("Task: Race", "Coast road, 5 laps, 1967 cars", true, "Tab or pad Y: another task"));
    assert_eq!((v.rows[0].controller.as_str(), v.rows[0].controller_ok), ("wheel: calibrated", true));
    assert_eq!((v.rows[1].controller.as_str(), v.rows[1].controller_ok), ("gamepad: not calibrated", false));
    assert_eq!(v.calibrate_text, "Calibrate controller");
    assert!(v.status.ends_with("Controller not calibrated yet: Bo."), "{}", v.status);
    assert!(v.can_start);
    assert_eq!(h.step_task(1), Some(3));
    assert_eq!(h.task.name, "Skidpad");
    assert!(!h.view().can_start && !h.who[1].as_ref().unwrap().ready);
    assert_eq!(h.step_task(1), Some(0), "wraps to Practice");
    let mut g = Room::guest("Sim Racing", StartRule::HostDecides, "Bo", &["Grid 1", "Grid 2", "Grid 3"], "Connecting ...");
    g.guests_ready = true;
    g.host_said("Ann", 0, 1, None);
    g.set_my_controller(Controller::Keyboard);
    assert!(!g.host_task(Task::new("Race", "")), "the first task is no change");
    assert_eq!(g.toggle_ready(), Some(true));
    assert!(g.host_task(Task::new("Practice", "Coast road, 20 minutes")));
    let v = g.view();
    assert!(!g.me_ready() && v.task == "Task: Practice" && !v.task_choose && v.calibrate_text.is_empty());
    assert_eq!(v.error, "The host chose another task: Practice. Press Ready again when you are.");
    assert_eq!(v.rows[1].controller, "keyboard");
    g.host_said("Ann", 0, 1, None);
    assert_eq!(g.my_controller(), Controller::Keyboard, "the host's answer keeps this person's controller");
    h.ready_from(1, true);
    assert_eq!(h.start(), Ok(vec![2]));
    assert!(h.step_task(1).is_none(), "no chooser while the game runs");
    h.back_to_room(Some(Task::new("Qualifying", "Coast road, 15 minutes")));
    let v = h.view();
    assert!(!h.started() && v.task == "Task: Qualifying" && v.task_choose);
    assert_eq!(v.rows[2].state, RowState::Free);
    assert_eq!((v.rows[1].who.as_str(), v.rows[1].badge.as_str(), v.rows[1].controller.as_str()), ("Bo", "Not ready", "gamepad: not calibrated"));
    g.started_by_host();
    g.back_to_room(None);
    assert!(g.host_task(Task::new("Qualifying", "")) && !g.started() && g.view().can_start, "Bo presses Ready again");
}

#[test]
fn the_controller_changes_only_with_its_chooser_and_a_pad_can_always_be_calibrated() {
    let mut g = Room::guest("Ultimate", StartRule::HostDecides, "side", &["Player 1", "Player 2"], "Connecting ...");
    g.host_said("win", 0, 1, None);
    g.words.calibrate = "Calibrate game pad".into();
    g.set_my_controller(Controller::Keyboard);
    let v = g.view();
    assert!(v.controller_text.is_empty() && v.controller_change.is_empty() && v.calibrate_text.is_empty(), "{v:?}");
    assert_eq!(g.step_controller(1), None, "nothing to choose from");
    g.set_my_controller(Controller::device("gamepad", true));
    g.set_controller_choices(vec![("keys".into(), "Keyboard and mouse".into()), ("pad0".into(), "Xbox 360 Controller".into())], "pad0");
    g.set_pads_here(true);
    let v = g.view();
    assert_eq!((v.controller_text.as_str(), v.controller_change.as_str()), ("Controller: Xbox 360 Controller", "Change controller"));
    assert_eq!(v.calibrate_text, "Calibrate game pad", "always offered while a pad is here, calibrated or not");
    assert_eq!(v.rows[1].controller, "gamepad: calibrated", "the row's words are words only");
    assert_eq!(g.step_controller(1).as_deref(), Some("keys"));
    g.set_my_controller(Controller::Keyboard);
    assert_eq!(g.view().controller_text, "Controller: Keyboard and mouse");
    assert_eq!(g.view().calibrate_text, "Calibrate game pad", "the pad is still here: it can still be calibrated");
    assert_eq!(g.step_controller(-1).as_deref(), Some("pad0"));
    g.watching = true;
    let v = g.view();
    assert!(v.controller_text.is_empty() && v.controller_change.is_empty() && v.calibrate_text.is_empty());
}

#[test]
fn one_task_has_a_line_and_no_chooser() {
    let mut r = Room::host("Poker", StartRule::HostDecides, "Ann", &["Seat 1", "Seat 2"], 0, None, 47820, addr());
    r.task = Task::new("Poker", "");
    r.tasks = vec!["Poker".into()];
    let v = r.view();
    assert_eq!((v.task.as_str(), v.task_choose), ("Task: Poker", false));
    assert_eq!(r.step_task(1), None);
    assert!(v.display_text.is_empty() && v.calibrate_text.is_empty() && v.rows.iter().all(|r| r.controller.is_empty()));
}

#[test]
fn a_pad_players_room_names_no_click_and_no_key() {
    let mut g = Room::guest("Go", StartRule::HostDecides, "Bo", &[], "Connecting ...");
    g.pick_seats = true;
    g.connected = true;
    g.on_pad = true;
    let v = g.view();
    for t in [&v.head, &v.status, &v.display_keys] {
        assert!(!t.contains("lick") && !t.contains("Enter"), "a pad player's room: {t}");
    }
    assert!(v.display_keys.contains("D-pad") && v.display_keys.contains("A: done"), "{}", v.display_keys);
    g.on_pad = false;
    let v = g.view();
    assert!(v.head.contains("Click") && v.display_keys.contains("Enter: done") && !v.display_keys.contains("D-pad"), "{v:?}");
}

#[test]
fn watchers_are_listed_after_the_seats_and_counted() {
    let mut r = Room::host("Go", StartRule::EveryoneReady, "Ann", &["Black", "White"], 0, None, 47830, vec![]);
    r.joined(1, "Bo", None);
    assert_eq!(r.watcher_joined(11, "Cy"), Ok(()));
    assert_eq!(r.watcher_joined(12, "Di"), Ok(()));
    let v = r.view();
    assert_eq!(v.rows.len(), 4);
    assert_eq!((v.rows[2].seat.as_str(), v.rows[2].who.as_str(), v.rows[2].state), ("Watching", "Cy", RowState::Person));
    assert_eq!(v.rows[3].who, "Di");
    assert!(v.rows[2].badge.is_empty(), "a watcher has no Ready badge");
    assert!(v.status.ends_with(" 2 watching."), "{}", v.status);
    r.toggle_ready();
    r.ready_from(1, true);
    assert!(r.everyone_ready());
    assert_eq!(r.watcher_left(11), Some("Cy".into()));
    assert_eq!(r.watcher_left(11), None);
    assert!(r.everyone_ready());
    assert!(r.view().status.ends_with(" 1 watching."));
}

#[test]
fn at_most_eight_watch() {
    let mut r = Room::host("Go", StartRule::EveryoneReady, "Ann", &["Black", "White"], 0, None, 47830, vec![]);
    for i in 0..MAX_WATCHERS as u64 {
        assert!(r.watcher_joined(i, &format!("W{i}")).is_ok());
    }
    assert_eq!(r.watcher_joined(99, "Late"), Err(watch::FULL.to_string()));
    assert!(r.watcher_joined(3, "W3 again").is_ok(), "the same connection renamed is not a ninth");
    assert_eq!(r.watchers.len(), MAX_WATCHERS);
}

#[test]
fn a_watchers_own_room_has_no_start_and_says_watching() {
    let mut w = Room::watcher("Kramnik Chess", StartRule::EveryoneReady, "Cy", &["White", "Black"], "Connecting to 127.0.0.1:47810 ...");
    assert_eq!(w.view().status, "Connecting to 127.0.0.1:47810 ...");
    w.watch_said(vec![Some(Member::person("Ann", None)), Some(Member { name: "Bo".into(), ready: true, ..Default::default() })], 0, &["Cy".into(), "Di".into()]);
    let v = w.view();
    assert_eq!(v.title, "Kramnik Chess: watching Ann's table");
    assert_eq!((v.start_text.as_str(), v.can_start), ("", false), "no Start for a watcher");
    assert_eq!(v.leave_text, "Stop watching");
    assert_eq!(v.rows[2].who, "Cy (you)");
    assert_eq!(v.rows[2].state, RowState::You);
    assert_eq!(v.rows[3].who, "Di");
    assert_eq!(v.rows[0].who, "Ann (host)");
    assert_eq!(v.rows[1].badge, "Ready");
    assert!(v.status.starts_with(watch::WATCHER_STATUS) && v.status.ends_with(" 2 watching."), "{}", v.status);
    assert_eq!(w.toggle_ready(), None, "a watcher cannot press Start");
    assert!(!w.add_offered());
}

#[test]
fn a_watcher_takes_a_seat_left_before_the_start_only() {
    let mut r = Room::host("Go", StartRule::EveryoneReady, "Ann", &["Black", "White"], 0, None, 47830, vec![]);
    assert!(r.promote_watcher(1).is_none(), "nobody watches");
    r.joined(1, "Bo", None);
    r.watcher_joined(5, "Cy").unwrap();
    r.watcher_joined(6, "Di").unwrap();
    assert!(r.promote_watcher(1).is_none(), "White is taken");
    r.left(Some(1), "Bo left");
    let w = r.promote_watcher(1).unwrap();
    assert_eq!((w.id, w.name.as_str()), (5, "Cy"), "the first to come");
    assert_eq!(r.who[1].as_ref().map(|m| m.name.as_str()), Some("Cy"));
    assert_eq!(r.watcher_names(), vec!["Di".to_string()]);
    r.toggle_ready();
    r.ready_from(1, true);
    r.start().unwrap();
    r.left(Some(1), "Cy left");
    assert!(r.promote_watcher(1).is_none());
}

#[test]
fn a_guest_made_a_watcher_gives_up_its_seat() {
    let mut g = Room::guest("Go", StartRule::EveryoneReady, "Cy", &["Black", "White"], "Connecting ...");
    g.host_said("Ann", 0, 1, None);
    assert_eq!(g.me, Some(1));
    g.become_watcher();
    assert!(g.watching && g.me.is_none() && g.who[1].is_none() && g.who[0].is_some());
    g.become_player();
    assert!(!g.watching);
}

#[test]
fn more_than_three_watchers_share_one_row() {
    let mut w = Room::watcher("Go", StartRule::EveryoneReady, "Eve", &["Black", "White"], "");
    w.watch_said(vec![Some(Member::person("Ann", None)), Some(Member::person("Bo", None))], 0, &["Cy".into(), "Di".into(), "Eve".into(), "Fay".into()]);
    let v = w.view();
    assert_eq!(v.rows.len(), 3, "the seats, then one row");
    assert_eq!((v.rows[2].seat.as_str(), v.rows[2].who.as_str(), v.rows[2].state), ("Watching", "Cy, Di, Eve (you), Fay", RowState::You));
    assert!(v.status.ends_with(" 4 watching."));
}
