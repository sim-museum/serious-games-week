// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::Mutex;

use iq_sgwplay::lobby::{Focus, LobbyModel, Outcome, RowKind, Step};
use iq_sgwplay::pads::{InjectedPads, PadSource};
use iq_sgwplay::seats::{KEYBOARD, Rules, default_plan, require_names};

static HOME: Mutex<()> = Mutex::new(());

fn home(remembered: Option<(&str, &str)>) -> std::sync::MutexGuard<'static, ()> {
    let g = HOME.lock().unwrap_or_else(|e| e.into_inner());
    let h = std::env::temp_dir().join(format!("iq_sgwplay_setup_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&h);
    std::fs::create_dir_all(&h).unwrap();
    unsafe {
        std::env::set_var("HOME", &h);
        std::env::set_var("XDG_CONFIG_HOME", h.join(".config"));
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    if let Some((n, c)) = remembered {
        iq_sgwplay::me::remember(n, c);
    }
    g
}

fn poker() -> Rules {
    let r = Rules { max_here: 4, layout: "either".into(), one_device_per_seat: true, computer_count: true, host_seat_fixed: true, ..Rules::new("pokeriq", "Poker", &["Seat 1", "Seat 2", "Seat 3", "Seat 4", "Seat 5", "Seat 6"], 47820) };
    require_names(r)
}

fn go() -> Rules {
    require_names(Rules { max_here: 2, layout: "either".into(), one_device_per_seat: true, ..Rules::new("go", "Go", &["Black", "White"], 47830) })
}

fn two_pads() -> InjectedPads {
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    src.plug("padB", "Pad two");
    src
}

fn setup(r: Rules, src: &mut InjectedPads, screens: i64) -> LobbyModel {
    let mut m = LobbyModel::new(r, None, "", src.pads(), screens).with_setup();
    assert!(m.choosing() && m.step() == Some(Step::Choose));
    m.choose("host");
    m.set_net_count(0);
    m
}

#[test]
fn single_player_starts_at_once_with_the_remembered_name() {
    let _g = home(Some(("Ann", "sky")));
    let r = poker();
    let mut src = two_pads();
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 1).into_solo();
    let v = m.view();
    assert!(v.ok_enabled, "Start is on at once: {}", v.trouble);
    assert_eq!((m.plan.seats[0].name.as_str(), m.plan.seats[0].colour.as_str()), ("Ann", "sky"));
    assert_eq!(m.focus, Focus::Buttons, "the frame is on Start: Enter or A starts");
    m.set_name(0, "Annie");
    assert!(m.accept().is_ok());
    assert_eq!(iq_sgwplay::me::load().name, "Annie", "the changed name is remembered for next time");
}

#[test]
fn single_player_without_a_remembered_name_waits_for_one() {
    let _g = home(None);
    let r = go();
    let mut src = InjectedPads::new();
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 1).into_solo();
    let v = m.view();
    assert!(!v.ok_enabled);
    assert_eq!(v.ok_why, "Start needs a name for Black.");
    assert_eq!(m.plan.seats[0].colour, "orange", "a colour is there from the start");
    m.set_name(0, "Bo");
    assert!(m.view().ok_enabled, "a name is all it needs");
}

#[test]
fn the_rows_start_with_you_and_add_players_here_and_the_network() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(poker(), &mut src, 2);
    assert_eq!(m.step(), Some(Step::Players));
    let v = m.view();
    assert_eq!(v.title, "Poker: who is playing");
    assert!(v.modes.is_empty() && !v.join && !v.host, "no Join / Host on the rows");
    assert_eq!(v.ok_text, "Next");
    assert!(v.ok_enabled, "you alone, remembered: Next is on");
    assert_eq!(v.setup.rows.len(), 1);
    assert_eq!((v.setup.rows[0].label.as_str(), v.setup.rows[0].name.as_str(), v.setup.rows[0].removable), ("You", "Ann", false));
    assert_eq!(v.setup.add_here, "+ Add another player on this PC (not common)");
    assert_eq!(v.setup.add_net, "+ Players over the network");
    m.add_here();
    let rows = m.setup_rows();
    assert_eq!(rows.len(), 2);
    let bo = rows[1].1.unwrap();
    let s = &m.plan.seats[bo];
    assert_eq!((rows[1].0, s.device.as_str(), s.screen), (RowKind::Here, "padA", 1));
    assert!(!s.colour.is_empty() && s.colour != "sky", "a colour of its own: {}", s.colour);
    let v = m.view();
    assert!(!v.ok_enabled);
    assert_eq!(v.ok_why, "Next needs a name for Player 2.");
    assert_eq!(m.focus, Focus::Row(1), "the frame on the new row");
    m.set_row_name(1, "Bo");
    assert!(m.view().ok_enabled);
    m.add_net();
    assert_eq!(m.net_count(), 1);
    m.step_net(1);
    m.step_net(1);
    assert_eq!(m.net_count(), 3);
    let v = m.view();
    let net = v.setup.rows.last().unwrap();
    assert_eq!((net.kind, net.count.as_str(), net.nstate, net.device.as_str()), (2, "up to 3 players", -1, ""));
    assert!(v.setup.add_net.is_empty(), "one network row");
    for _ in 0..5 {
        m.step_net(1);
    }
    assert_eq!(m.net_count(), 4);
    assert!(m.setup_view().add_here.is_empty() || m.can_add_here(), "a player here may still take a network seat");
    for _ in 0..4 {
        m.step_net(-1);
    }
    assert_eq!(m.setup_rows().len(), 2);
    m.add_net();
    m.remove_row(2);
    assert_eq!(m.net_count(), 0);
    m.remove_row(1);
    assert_eq!(m.here_count(), 1, "Player 2 removed");
    m.remove_row(0);
    assert_eq!(m.here_count(), 1, "your own row stays");
}

#[test]
fn a_two_seat_game_stops_adding_when_its_seats_are_taken() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(go(), &mut src, 2);
    m.add_here();
    let v = m.view();
    assert!(v.setup.add_here.is_empty() && v.setup.add_net.is_empty());
    assert_eq!(v.setup.note, "Go has 2 seats: all are taken.");
    m.remove_row(1);
    m.add_net();
    assert_eq!(m.net_count(), 1);
    m.step_net(1);
    assert_eq!(m.net_count(), 1, "one seat to give");
    assert!(m.can_add_here());
    m.add_here();
    assert_eq!((m.here_count(), m.net_count()), (2, 0));
}

#[test]
fn hosting_seats_this_pcs_players_and_opens_the_network_seats() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(poker(), &mut src, 2);
    m.add_here();
    m.set_row_name(1, "Bo");
    m.add_net();
    m.step_net(1);
    assert!(m.accept().is_err(), "OK on the rows is Next, no plan yet");
    assert_eq!(m.step(), Some(Step::Network));
    assert_eq!(m.mode_key(), "host", "with a network row, Host is shown first");
    let v = m.view();
    assert_eq!(v.title, "Poker: host a game");
    assert!(v.modes.is_empty());
    assert!(v.host && v.setup.back && !v.setup.on);
    assert_eq!(v.ok_text, "Open the lobby");
    assert_eq!(v.setup.summary, "On this PC: Ann (you), Bo. Over the network: up to 2 more players may join.");
    assert!(v.name_states.iter().all(|s| *s == -2), "no name boxes again: {:?}", v.name_states);
    assert!(v.layout_text.is_empty(), "how many may join was the network row");
    let p = m.accept().expect("hosting");
    assert_eq!(p.mode, "host");
    let here: Vec<(&str, &str)> = p.seats.iter().filter(|s| s.kind == "here").map(|s| (s.name.as_str(), s.device.as_str())).collect();
    assert_eq!(here, [("Ann", KEYBOARD), ("Bo", "padA")]);
    assert_eq!(p.seats.iter().filter(|s| s.kind == "net").count(), 2);
    assert!(p.extra.is_empty());
    assert_eq!(iq_sgwplay::me::load().name, "Ann");
}

#[test]
fn joining_takes_every_player_of_this_pc_along() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(poker(), &mut src, 2);
    m.add_here();
    m.set_row_name(1, "Bo");
    assert!(m.next());
    assert_eq!(m.mode_key(), "host", "players here: Host first");
    m.set_mode_key("join");
    let v = m.view();
    assert!(v.join && v.setup.back);
    assert_eq!(v.setup.summary, "Joining together from this PC: Ann (you), Bo.");
    assert!(v.join_pcolours.is_empty() && !v.join_name_need, "no name box again");
    m.set_address("my-desk");
    let p = m.accept().expect("joining");
    assert_eq!((p.mode.as_str(), p.name.as_str(), p.colour.as_str(), p.address.as_str()), ("join", "Ann", "sky", "my-desk"));
    assert_eq!(p.extra.len(), 1);
    assert_eq!((p.extra[0].name.as_str(), p.extra[0].device.as_str(), p.extra[0].screen, p.extra[0].index), ("Bo", "padA", 1, -1));
    assert!(!p.extra[0].colour.is_empty());
    assert_eq!(iq_sgwplay::seats::players_here(&p, &poker()).len(), 2);
}

#[test]
fn everyone_here_and_nobody_over_the_network_starts_here() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(go(), &mut src, 2);
    m.add_here();
    m.set_row_name(1, "Bo");
    m.next();
    let v = m.view();
    assert!(!v.host && v.tell.is_empty(), "no hosting box: nobody joins");
    assert_eq!(v.ok_text, "Start");
    assert_eq!(v.setup.summary, "On this PC: Ann (you), Bo. Nobody joins over the network.");
    assert_eq!(m.stops(), [Focus::Mode, Focus::Who(0), Focus::Buttons]);
    m.set_host_seat(1);
    assert_eq!((m.plan.seats[1].name.as_str(), m.plan.seats[0].name.as_str()), ("Ann", "Bo"));
    assert_eq!(m.view().name_states, [-2, -1], "your seat's chooser, no name box");
    let p = m.accept().unwrap();
    assert_eq!(p.mode, "local");
    let mut m = setup(go(), &mut src, 2);
    m.add_net();
    m.next();
    assert_eq!(m.mode_key(), "host");
    m.pad_pressed("padA", "b", false);
    assert_eq!(m.step(), Some(Step::Players), "B goes back to the rows");
    assert_eq!(m.net_count(), 1);
}

#[test]
fn only_you_goes_to_join_and_a_games_own_choice_wins() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = InjectedPads::new();
    let mut m = LobbyModel::new(go(), None, "", src.pads(), 1).with_setup();
    m.choose("join");
    assert_eq!(m.mode_key(), "setup");
    assert!(m.view().setup.add_net.is_empty(), "joining has no network row");
    m.next();
    assert_eq!(m.mode_key(), "join");
    assert_eq!(m.view().setup.summary, "Joining as Ann.");
    let mut m = LobbyModel::new(go(), None, "", src.pads(), 1).with_setup();
    m.set_mode_key("host");
    assert_eq!(m.mode_key(), "setup", "a game's own Host opens the rows first");
    m.next();
    assert_eq!(m.mode_key(), "host");
}

#[test]
fn a_pad_drives_the_rows() {
    let _g = home(None);
    let mut src = two_pads();
    let mut m = setup(poker(), &mut src, 2);
    assert_eq!(m.focus, Focus::Row(0));
    m.pad_pressed("padB", "a", false);
    assert!(m.typing());
    for b in ["a", "start"] {
        m.pad_pressed("padB", b, false);
    }
    assert!(!m.typing());
    assert_eq!(m.plan.seats[0].name, "A");
    assert_eq!(m.stops(), [Focus::Row(0), Focus::AddHere, Focus::AddNet, Focus::Buttons]);
    m.pad_pressed("padB", "down", false);
    m.pad_pressed("padB", "a", false);
    assert_eq!(m.here_count(), 2);
    assert_eq!(m.focus, Focus::Row(1));
    let seat = m.setup_rows()[1].1.unwrap();
    m.pad_pressed("padB", "right", false);
    assert_eq!(m.plan.seats[seat].device, "padB");
    m.pad_pressed("padA", "down", false);
    assert_eq!(m.focus, Focus::Remove(1));
    assert!(m.view().setup.rows[1].remove_focus);
    m.pad_pressed("padA", "a", false);
    assert_eq!(m.here_count(), 1);
    assert_eq!(m.focus, Focus::Row(0));
    assert_eq!(m.pad_pressed("padA", "b", false), Outcome::None);
    assert!(m.choosing());
    assert_eq!(m.pad_pressed("padA", "b", false), Outcome::Cancel);
}

#[test]
fn the_words_are_plain() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(poker(), &mut src, 2);
    m.add_here();
    m.add_net();
    let mut all = vec![];
    let mut take = |m: &LobbyModel| {
        let v = m.view();
        all.push(format!("{} {} {} {} {} {} {} {}", v.title, v.head, v.hint, v.mode_words, v.setup.note, v.setup.summary, v.setup.add_here, v.setup.add_net));
        all.extend(v.setup.rows.iter().map(|r| format!("{} {} {}", r.label, r.count, r.device)));
    };
    take(&m);
    m.set_row_name(1, "Bo");
    m.next();
    take(&m);
    m.set_mode_key("join");
    take(&m);
    for t in &all {
        assert!(!t.contains("LAN") && !t.contains(" lan "), "{t}");
    }
}

#[test]
fn the_keyboard_arrows_work_the_rows() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(poker(), &mut src, 2);
    m.add_net();
    assert_eq!(m.focus, Focus::Row(1), "the frame on the network row");
    m.nav("right");
    m.nav("right");
    assert_eq!(m.net_count(), 3, "Right: one more may join");
    m.nav("left");
    assert_eq!(m.net_count(), 2);
    m.nav("up");
    m.nav("right");
    assert_eq!(m.plan.seats[0].device, "padA", "Right on your row: the next device");
    m.nav("left");
    assert_eq!(m.plan.seats[0].device, KEYBOARD);
    assert_eq!(m.nav("start"), Outcome::None, "Enter is Next (no plan yet)");
    assert_eq!(m.step(), Some(Step::Network));
}

#[test]
fn the_default_controller_is_the_games() {
    use iq_pad::kind::DeviceKind::{FlightStick, Gamepad, Wheel};
    let _g = home(Some(("Ann", "sky")));
    let mut src = InjectedPads::new();
    src.plug("pad1", "Pad one");
    src.plug("pad2", "Pad two");
    src.plug("stick", "Stick");
    src.plug("wheel", "Wheel");
    let pads = src.pads();
    let kinds = vec![("pad1".to_string(), Gamepad), ("pad2".to_string(), Gamepad), ("stick".to_string(), FlightStick), ("wheel".to_string(), Wheel)];
    let rules = |game: &str| require_names(Rules { max_here: 2, ..Rules::new(game, "A game", &["1", "2", "3", "4"], 47000) });
    let solo = |game: &str| LobbyModel::new(rules(game), Some(default_plan(&rules(game))), "", pads.clone(), 2).with_device_kinds(kinds.clone()).into_solo().plan.seats[0].device.clone();
    assert_eq!(solo("pokeriq"), KEYBOARD);
    assert_eq!(solo("ultimate"), "pad1");
    assert_eq!(solo("racer"), "wheel");
    assert_eq!(solo("bob"), "stick", "the flight sim: a joystick (no wheel rule)");
    let rows = |game: &str| {
        let mut m = LobbyModel::new(rules(game), None, "", pads.clone(), 2).with_device_kinds(kinds.clone()).with_setup();
        m.add_here();
        let me = m.me_seat();
        let other = m.setup_rows()[1].1.unwrap();
        (m.plan.seats[me].device.clone(), m.plan.seats[other].device.clone())
    };
    assert_eq!(rows("go"), (KEYBOARD.to_string(), "pad1".to_string()), "keyboard first, then any free device");
    assert_eq!(rows("ultimate"), ("pad1".to_string(), "pad2".to_string()));
    assert_eq!(rows("racer"), ("wheel".to_string(), "stick".to_string()), "a wheel wins over a joystick, then the joystick");
    assert_eq!(rows("bob"), ("stick".to_string(), KEYBOARD.to_string()), "the next player: keyboard and mouse");
    let mut none = InjectedPads::new();
    let m = LobbyModel::new(rules("bob"), None, "", none.pads(), 1).with_setup();
    assert_eq!(m.plan.seats[m.me_seat()].device, KEYBOARD);
}

fn go_watch() -> Rules {
    Rules { watchers: true, ..go() }
}

fn go_host_watch() -> Rules {
    Rules { host_watch: true, ..go_watch() }
}

fn three_pads() -> InjectedPads {
    let mut src = two_pads();
    src.plug("padC", "Pad three");
    src
}

#[test]
fn a_game_of_two_takes_watchers_after_its_seats() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = three_pads();
    let mut m = setup(go_watch(), &mut src, 3);
    m.add_here();
    m.set_row_name(1, "Bo");
    let v = m.view();
    assert_eq!(v.setup.add_here, "+ Someone on this PC to watch", "the seats are taken: the next one here watches");
    assert_eq!(v.setup.add_net, "+ Players over the network");
    assert_eq!(v.setup.note, "Go has 2 seats: anyone more watches (up to 8).");
    m.add_here();
    assert_eq!(m.setup_rows()[2], (RowKind::Watch, Some(0)));
    let v = m.view();
    let r = &v.setup.rows[2];
    assert_eq!((r.kind, r.label.as_str(), r.device.as_str()), (3, "Watching", "Pad two"), "the next free pad");
    assert!(r.pcolours.is_empty(), "a watcher chooses no colour");
    assert!(!v.ok_enabled, "a watcher types a name too: {}", v.trouble);
    assert!(v.trouble.contains("Watching: type a name"), "{}", v.trouble);
    m.set_row_name(2, "bo");
    assert!(m.view().trouble.contains("Two people here are called bo"), "{}", m.view().trouble);
    m.set_row_name(2, "Cy");
    assert!(m.view().ok_enabled, "{}", m.view().trouble);
    m.add_net();
    assert_eq!((m.net_count(), m.net_total(), m.watch_count()), (0, 1, 2));
    assert_eq!(m.view().setup.rows[3].count, "up to 1 may join: watch or play");
    for _ in 0..20 {
        m.step_net(1);
    }
    assert_eq!(m.watch_count(), 8, "at most 8 watch: this PC's one and 7 over the network");
    assert!(m.view().setup.add_here.is_empty());
    assert_eq!(m.view().setup.note, "Go has 2 seats, and 8 people watch: that is everyone.");
    m.set_net_count(2);
    assert!(m.next());
    assert_eq!(m.mode_key(), "host");
    assert_eq!(m.view().setup.summary, "On this PC: Ann (you), Bo; watching: Cy. Over the network: up to 2 may join to watch.");
    let p = m.accept().expect("hosting");
    assert_eq!(p.mode, "host");
    assert_eq!(p.seats.iter().filter(|s| s.kind == "here").count(), 2);
    assert_eq!((p.watchers.len(), p.watchers[0].name.as_str(), p.watchers[0].kind.as_str(), p.watchers[0].device.as_str(), p.watch), (1, "Cy", "watch", "padB", 2));
    let back = iq_sgwplay::seats::Plan::from_json(&p.to_json()).unwrap();
    assert_eq!((back.watchers.len(), back.watch, back.watch_only), (1, 2, false));
}

#[test]
fn the_network_row_counts_the_seat_then_the_watchers() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(go_watch(), &mut src, 2);
    m.add_net();
    assert_eq!((m.net_count(), m.plan.watch), (1, 0));
    m.step_net(1);
    m.step_net(1);
    assert_eq!((m.net_count(), m.plan.watch), (1, 2), "the free seat first, then those who watch");
    assert_eq!(m.view().setup.rows[1].count, "up to 3 may join: watch or play");
    assert!(m.next());
    assert_eq!(m.view().setup.summary, "On this PC: Ann (you). Over the network: 1 more player may join, and up to 2 to watch.");
    m.back();
    m.step_net(-1);
    m.step_net(-1);
    m.step_net(-1);
    assert_eq!((m.net_total(), m.setup_rows().len()), (0, 1), "down to 0 removes the row");
    m.set_net_count(3);
    m.add_here();
    assert_eq!((m.here_count(), m.net_count(), m.plan.watch), (2, 0, 2));
}

#[test]
fn a_game_without_watchers_still_stops_at_its_seats() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = setup(go(), &mut src, 2);
    m.add_net();
    for _ in 0..5 {
        m.step_net(1);
    }
    assert_eq!((m.net_total(), m.plan.watch), (1, 0));
    assert_eq!(m.view().setup.rows[1].count, "up to 1 player");
}

#[test]
fn joining_a_game_of_two_takes_this_pcs_watchers_along_or_only_watches() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = three_pads();
    let mut m = setup(go_watch(), &mut src, 3);
    m.add_here();
    m.set_row_name(1, "Bo");
    m.add_here();
    m.set_row_name(2, "Cy");
    assert!(m.next());
    assert_eq!(m.mode_key(), "host");
    assert!(m.view().setup.watch.is_empty(), "Only watch is for joining");
    m.set_mode_key("join");
    let v = m.view();
    assert_eq!((v.setup.watch.as_str(), v.setup.watch_on), ("Only watch (do not play)", false));
    assert_eq!(v.setup.summary, "Joining together from this PC: Ann (you), Bo; watching: Cy (once the seats are taken, the others watch).");
    m.toggle_watch_only();
    let v = m.view();
    assert!(v.setup.watch_on);
    assert_eq!(v.setup.summary, "Joining to watch: Ann, Bo, Cy.");
    m.set_address("my-desk");
    let p = m.accept().expect("joining");
    assert_eq!((p.mode.as_str(), p.watch_only), ("join", true));
    assert_eq!((p.extra.len(), p.watchers.len()), (1, 1));
    let envs = iq_sgwplay::local::join_together_envs(&[p.extra.clone(), p.watchers.clone()].concat(), "my-desk", 47830, "", &mut |d: &str| d.to_string());
    let watch: Vec<bool> = envs.iter().map(|e| iq_sgwplay::local::watch_copy_with(&|k: &str| e.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone()))).collect();
    assert_eq!(watch, [false, true]);
}

#[test]
fn a_watching_rows_pad_and_monitor_choosers() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = three_pads();
    let mut m = setup(go_watch(), &mut src, 2);
    m.add_here();
    m.add_here();
    assert_eq!(m.plan.watchers[0].device, "padB");
    m.step_row_device(2, 1);
    assert_eq!(m.plan.watchers[0].device, "padC", "padA is Player 2's, so the chooser steps over it");
    m.step_row_device(2, 1);
    assert_eq!(m.plan.watchers[0].device, "padB", "round past the keyboard (yours) and padA (Bo's)");
    let s0 = m.plan.watchers[0].screen;
    m.step_row_screen(2, 1);
    assert_ne!(m.plan.watchers[0].screen, s0);
    m.remove_row(2);
    assert!(m.plan.watchers.is_empty());
    assert_eq!(m.setup_rows().len(), 2);
}

#[test]
fn multiplayer_asks_host_or_join_first() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    let mut m = LobbyModel::new(go(), None, "", src.pads(), 2).with_setup();
    assert!(m.choosing());
    let v = m.view();
    assert_eq!(v.title, "Go: multiplayer");
    assert!(v.setup.choose && !v.setup.on && v.modes.is_empty() && v.rows.iter().all(|_| true));
    assert_eq!(v.ok_text, "", "no OK button: Host and Join are the buttons");
    assert!(!v.ok_enabled && m.accept().is_err());
    assert!(v.name_states.iter().all(|s| *s == -2), "no seat rows: {:?}", v.name_states);
    assert_eq!(v.setup.choose_focus, 1, "a fresh computer frames Join");
    m.choose("host");
    let v = m.view();
    assert!(v.setup.on && v.setup.back && !v.setup.choose);
    assert_eq!(v.setup.rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["You", "Network"]);
    assert_eq!(v.setup.rows[0].name, "Ann");
    assert_eq!(v.setup.add_here, "+ Add another player on this PC (not common)");
    assert!(m.next());
    let v = m.view();
    assert_eq!((v.ok_text.as_str(), v.host), ("Open the lobby", true));
    assert_eq!(v.tell, iq_sgwplay::lobby::OPEN_FIRST, "no address before the lobby is open");
    m.back();
    m.back();
    assert!(m.choosing());
    m.choose("join");
    m.add_here();
    m.set_row_name(1, "Bo");
    let v = m.view();
    assert_eq!(v.setup.rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["You", "Player 2"]);
    assert!(v.setup.add_net.is_empty());
    assert!(m.next());
    let v = m.view();
    assert!(v.join && v.ok_text == "Join" && v.title == "Go: join a game");
    let mut m = LobbyModel::new(go(), None, "", src.pads(), 2).with_setup();
    m.nav("right");
    assert_eq!(m.view().setup.choose_focus, 0, "Host framed");
    assert_eq!(m.nav("start"), Outcome::None);
    assert_eq!(m.mode_key(), "setup");
    assert_eq!(m.setup_rows().last().map(|r| r.0), Some(RowKind::Net));
    let mut m = LobbyModel::new(go(), None, "", src.pads(), 2).with_setup();
    m.pad_pressed("padA", "a", false);
    assert!(!m.choosing() && m.setup_rows().iter().all(|r| r.0 != RowKind::Net), "A chose the framed Join");
}

#[test]
fn a_failed_join_stays_on_the_join_screen() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = InjectedPads::new();
    let mut m = LobbyModel::new(go(), None, "", src.pads(), 1).with_setup();
    m.choose("join");
    m.next();
    m.set_address("127.0.0.1:9");
    let plan = m.accept().unwrap();
    let why = iq_sgwplay::joinprobe::probe_tcp(&plan.address, 47830, iq_sgwplay::joinprobe::WAIT).unwrap_err();
    m.join_failed(&why);
    let v = m.view();
    assert!(m.accepted.is_none());
    assert!(v.join && v.ok_enabled && v.ok_text == "Join");
    assert!(v.trouble.starts_with("Could not join 127.0.0.1:9: the host has not opened the lobby"), "{}", v.trouble);
    assert_eq!(v.join_error, why);
    m.set_address("127.0.0.1:9");
    assert_eq!(m.join_error(), why, "the same address keeps it");
    m.set_address("127.0.0.1:10");
    assert!(m.join_error().is_empty());
}

#[test]
fn hosting_a_game_of_two_the_host_may_only_watch() {
    let _g = home(Some(("Ann", "sky")));
    let mut src = two_pads();
    {
        let mut src = two_pads();
        let mut m = setup(go_watch(), &mut src, 2);
        m.add_net();
        assert!(m.next());
        assert!(m.view().setup.watch.is_empty(), "no 'I only watch' for a game without it");
        m.toggle_watch_only();
        assert!(!m.accept().expect("hosting").host_watch);
        let mut p = iq_sgwplay::seats::Plan::new("go", "host", vec![]);
        p.host_watch = true;
        assert!(!p.clone().for_rules(&go_watch()).host_watch);
        assert!(p.for_rules(&go_host_watch()).host_watch);
    }
    let mut m = setup(go_host_watch(), &mut src, 2);
    m.add_net();
    assert!(m.next());
    assert_eq!(m.mode_key(), "host");
    let v = m.view();
    assert_eq!((v.setup.watch.as_str(), v.setup.watch_on), (iq_sgwplay::lobby::HOST_WATCH, false));
    m.toggle_watch_only();
    let v = m.view();
    assert!(v.setup.watch_on);
    assert!(v.setup.summary.starts_with("You only watch: two players join over the network and play"), "{}", v.setup.summary);
    let p = m.accept().expect("hosting");
    assert_eq!((p.mode.as_str(), p.host_watch, p.watch_only), ("host", true, false));
    let back = iq_sgwplay::seats::Plan::from_json(&p.to_json()).unwrap();
    assert!(back.host_watch);
    assert!(!iq_sgwplay::seats::Plan::from_json(&iq_sgwplay::seats::Plan::new("go", "host", vec![]).to_json()).unwrap().host_watch);
}

#[test]
fn an_added_row_can_be_taken_away_again() {
    let _g = home(Some(("Ann", "sky")));
    let before = iq_sgwplay::me::load();
    let mut src = two_pads();
    let mut m = setup(poker(), &mut src, 2);
    let v = m.view();
    assert_eq!(v.setup.add_here, iq_sgwplay::lobby::ADD_HERE);
    assert_eq!(v.setup.add_here, "+ Add another player on this PC (not common)");
    assert_eq!(v.setup.add_here_hint, "Only if two people share this PC and screen: each has their own controller or the keyboard.");
    assert_eq!(v.setup.undo, "", "nothing to undo yet");
    let next_before = v.ok_enabled;
    let seats_before = m.plan.seats.clone();
    m.add_here();
    assert_eq!(m.setup_rows().len(), 2);
    m.set_row_name(1, "Bo");
    assert_eq!(m.plan.seats.iter().filter(|s| s.kind == "here").count(), 2);
    let bo_colour = m.plan.seats.iter().find(|s| s.name == "Bo").unwrap().colour.clone();
    assert_eq!(bo_colour, "orange", "Bo is given the first colour nobody here has (Ann keeps her sky)");
    assert!(m.view().setup.rows[1].removable && !m.view().setup.rows[0].removable, "every row but yours has a Remove");
    assert_eq!(m.view().setup.undo, iq_sgwplay::lobby::UNDO_ADD);
    m.remove_row(1);
    assert_eq!(m.setup_rows().len(), 1);
    let bare = |v: &[iq_sgwplay::seats::Seat]| v.iter().map(|s| (s.kind.clone(), s.name.clone(), s.colour.clone(), s.device.clone())).collect::<Vec<_>>();
    assert_eq!(bare(&m.plan.seats), bare(&seats_before), "the seat is the computer's again, its name, colour and pad free");
    assert_eq!(m.view().ok_enabled, next_before);
    assert_eq!(m.view().setup.undo, "", "the row is gone already: nothing left to undo");
    m.add_here();
    assert_eq!(m.focus, Focus::Row(1), "the frame goes to the new row");
    m.nav("b");
    assert_eq!(m.setup_rows().len(), 1, "B on the row removed it");
    assert_eq!(m.step(), Some(Step::Players), "and stayed on the rows");
    m.add_here();
    m.nav("delete");
    assert_eq!(m.setup_rows().len(), 1);
    m.add_here();
    m.focus = Focus::Remove(1);
    m.nav("delete");
    assert_eq!(m.setup_rows().len(), 1);
    m.focus = Focus::Row(0);
    m.nav("delete");
    assert_eq!(m.setup_rows().len(), 1);
    m.add_here();
    m.add_net();
    m.step_net(1);
    assert_eq!(m.setup_rows().len(), 3);
    assert_eq!(m.net_count(), 2);
    m.undo_add();
    assert_eq!(m.net_total(), 0, "the network row goes back to before it was added");
    assert_eq!(m.setup_rows().len(), 2);
    m.nav("undo");
    assert_eq!(m.setup_rows().len(), 1, "then the player added here");
    assert_eq!(bare(&m.plan.seats), bare(&seats_before));
    assert_eq!(m.view().setup.undo, "");
    m.add_net();
    let k = m.setup_rows().len() - 1;
    m.focus = Focus::Row(k);
    m.nav("b");
    assert_eq!(m.net_total(), 0, "B on the network row takes it away");
    let after = iq_sgwplay::me::load();
    assert_eq!((after.name, after.colour), (before.name, before.colour));
    m.focus = Focus::Row(0);
    m.nav("b");
    assert!(m.choosing());
}

#[test]
fn a_player_here_with_no_controller_is_told_what_to_do() {
    let _g = home(Some(("Ann", "")));
    let mut src = InjectedPads::new();
    let mut m = setup(poker(), &mut src, 1);
    m.add_here();
    m.set_row_name(1, "Bo");
    let v = m.view();
    assert_eq!(v.setup.rows[1].device, "No keyboard or game pad");
    assert!(v.trouble.contains("A player here has no keyboard or game pad: plug in a game pad, or let one player use the game pad and the other the keyboard."), "{}", v.trouble);
    assert!(!v.ok_enabled);
    for t in [v.trouble.as_str(), v.hint.as_str(), v.setup.note.as_str(), v.setup.add_here_hint.as_str()] {
        assert!(!t.contains("keyboard or pad") && !t.contains("or a pad"), "game pad, in words: {t}");
    }
}

#[test]
fn two_players_per_pc_at_most_counts_you() {
    let _g = home(Some(("Ann", "")));
    let mut src = two_pads();
    let r = require_names(Rules { max_here: 2, ..Rules::new("ultimate", "Ultimate", &["Player 1", "Player 2", "Player 3", "Player 4", "Player 5", "Player 6", "Player 7", "Player 8"], 47070) });
    let mut m = LobbyModel::new(r, None, "", src.pads(), 1).with_setup();
    m.choose("join");
    assert!(m.can_add_here());
    m.add_here();
    assert_eq!(m.here_count(), 2);
    assert!(!m.can_add_here(), "you and one more");
    m.add_here();
    assert_eq!(m.here_count(), 2, "no third row");
    let v = m.view();
    assert_eq!(v.setup.add_here, "");
    assert_eq!(v.setup.note, "Two players per PC at most in Ultimate (you count as one).");
}

#[test]
fn multiplayer_gives_each_player_a_free_colour() {
    use iq_sgwplay::seats::PLAYER_COLOURS;
    let order: Vec<&str> = PLAYER_COLOURS.iter().map(|c| c.0).collect();
    assert_eq!(order, ["orange", "sky", "yellow", "violet", "magenta", "pink", "red"]);
    let _g = home(Some(("Ann", "yellow")));
    let mut src = two_pads();
    src.plug("padC", "Pad three");
    let mut m = setup(poker(), &mut src, 1);
    let me = m.me_seat();
    assert_eq!(m.plan.seats[me].colour, "yellow", "the remembered colour, free");
    m.add_here();
    m.add_here();
    let cols = |m: &LobbyModel| m.setup_rows().iter().filter_map(|r| r.1).map(|i| m.plan.seats[i].colour.clone()).collect::<Vec<_>>();
    assert_eq!(cols(&m), ["yellow", "orange", "sky"]);
    let v = m.view();
    assert_eq!(v.setup.rows[0].pcolours, "--a----");
    assert_eq!(iq_sgwplay::lobby::pcolour_ints(&v.setup.rows[0].pcolours), [-1, -1, 3, -1, -1, -1, -1]);
    m.set_row_colour(1, 6);
    assert_eq!(cols(&m), ["yellow", "orange", "sky"], "no colour is picked");
    m.remove_row(1);
    assert_eq!(cols(&m), ["yellow", "sky"]);
    m.add_here();
    assert_eq!(cols(&m), ["yellow", "orange", "sky"], "the new player takes the freed seat, and the freed colour");
    let _ = m.next();
    m.set_taken_elsewhere(vec!["yellow".into(), "orange".into()]);
    let c = cols(&m);
    assert!(!c.iter().any(|k| k == "yellow" || k == "orange"), "{c:?}");
    assert_eq!(c, ["violet", "magenta", "sky"], "who can keeps their colour, the others get the next free ones");
    assert!(!m.view().trouble.contains("taken"), "{}", m.view().trouble);
    m.set_taken_elsewhere(vec![]);
    assert_eq!(cols(&m)[0], "yellow");
    let r = poker();
    let mut s = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 1).into_solo();
    assert!(!s.assigns_colours());
    s.set_colour(0, 3);
    assert_eq!(s.plan.seats[0].colour, "violet");
    assert!(s.view().rows[0].pcolours.contains('.'), "{}", s.view().rows[0].pcolours);
}
