// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_net_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("POKERIQ_SEED", "5");
    }
    dir
}

fn app(seed: u128) -> App {
    let mut a = App::new(seed);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

fn act(a: &mut App) -> bool {
    if !a.hero_turn() {
        return false;
    }
    let owe = a.snap.to_call(poker_ui::session::HERO);
    if owe > 20 {
        a.fold();
    } else {
        a.primary();
    }
    true
}

#[test]
fn host_and_guest_windows_play_five_hands() {
    let dir = home();
    let mut host = app(31);
    let mut guest = app(32);
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.open_lobby(Some("host"));
    host.lobby.as_mut().unwrap().without_setup();
    {
        let l = host.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
    }
    host.lobby_finish();
    assert!(host.sess_server_running(), "{}", host.message);
    let port = host.sess_server_port();
    guest.open_lobby(Some("join"));
    guest.lobby.as_mut().unwrap().without_setup();
    {
        let l = guest.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    guest.lobby_finish();
    assert!(guest.guest.is_some(), "{}", guest.message);
    let t0 = Instant::now();
    while !guest.is_guest() {
        host.pump_net();
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", guest.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    for _ in 0..20 {
        host.pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
    let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
    assert_eq!(seat, 1);
    assert_eq!(guest.snap.players[0].name, "Gus", "the guest's own seat is at the bottom of its screen");
    assert_eq!(host.snap.players[seat].name, "Gus");

    let mut hands_done = 0;
    let mut checks = 0;
    let mut last_hand = 0;
    let mut guest_actions = 0;
    let mut votes_seen = 0;
    let mut steps = 0;
    while hands_done < 5 {
        steps += 1;
        assert!(t0.elapsed() < Duration::from_secs(120), "stuck at hand {hands_done} step {steps}: host {:?} guest {:?}", host.message, guest.message);
        host.pump_net();
        guest.pump_net();
        if act(&mut guest) {
            guest_actions += 1;
        }
        if !act(&mut host) && host.bot_turn() {
            host.bot_go();
        }
        if !host.in_hand && !guest.in_hand && host.snap.hand_number == guest.snap.hand_number {
            if host.snap.hand_number > last_hand {
                last_hand = host.snap.hand_number;
                hands_done += 1;
                for k in 0..6 {
                    let (g, h) = (&guest.snap.players[k], &host.snap.players[(seat + k) % 6]);
                    assert_eq!(g.stack, h.stack, "hand {hands_done} slot {k}: guest {} host {}", g.name, h.name);
                    assert_eq!(g.name, h.name);
                    checks += 1;
                }
                if hands_done == 5 {
                    break;
                }
            }
            if guest.new_hand_enabled() {
                guest.new_hand();
            }
            let before = host.snap.hand_number;
            if host.new_hand_enabled() {
                host.new_hand();
                votes_seen += 1;
            }
            let _ = before;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    eprintln!("5 hands: {checks} stack/name checks identical, guest acted {guest_actions} times, host voted {votes_seen} times");
    assert!(guest_actions >= 5);
    assert_eq!(checks, 30);
    let before = host.snap.players[seat].stack;
    guest.open_hub(103);
    guest.hub_spin_changed(50);
    guest.hub_spin_pressed();
    for _ in 0..60 {
        host.pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
    let (h, g) = (host.snap.players[seat].stack, guest.snap.players[0].stack);
    eprintln!("buy-in: guest seat {before} -> host {h}, guest screen {g}");
    assert!(h > before, "the host did not mirror the buy-in");
    assert_eq!(h, g);
    host.leave_network();
    guest.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_seat_list_that_arrives_after_the_accept_still_gets_a_seat_request() {
    use poker::net::protocol::{make_connect_accept, make_seat_list};
    use std::io::{BufRead, BufReader, Write};
    let _dir = home();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        let (mut s, mut r, mut line) = loop {
            let (s, _) = l.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut line = String::new();
            if r.read_line(&mut line).unwrap_or(0) > 0 {
                break (s, r, line);
            }
        };
        s.write_all(make_connect_accept("c1", "T").to_json().as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(400));
        let seats: Vec<(usize, Option<String>)> = (0..6).map(|i| (i, if i == 0 { Some("Host".to_string()) } else { None })).collect();
        s.write_all(make_seat_list(&seats).to_json().as_bytes()).unwrap();
        line.clear();
        r.read_line(&mut line).unwrap();
        tx.send(line).unwrap();
    });
    let mut guest = app(32);
    guest.open_lobby(Some("join"));
    guest.lobby.as_mut().unwrap().without_setup();
    {
        let l = guest.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    guest.lobby_finish();
    let t0 = Instant::now();
    let got = loop {
        guest.pump_net();
        if let Ok(l) = rx.try_recv() {
            break l;
        }
        assert!(t0.elapsed() < Duration::from_secs(10), "no SEAT_REQUEST: {}", guest.message);
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(got.contains("SEAT_REQUEST"), "{got}");
}

#[test]
fn the_week_menus_host_and_join_plans_seat_the_joiner() {
    use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
    let dir = home();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut me = Seat::with(0, "here", KEYBOARD, 0);
    me.name = "my desk".into();
    let mut seats = vec![me, Seat::with(1, "net", "", 0)];
    seats.extend((2..6).map(|i| Seat::with(i, "ai", "", 0)));
    let mut hp = Plan::new("pokeriq", "host", seats);
    hp.port = port as i64;
    let mut host = app(41);
    host.apply_plan(&hp);
    assert!(host.sess_server_running(), "{}", host.message);
    assert_eq!(host.sess_server_port(), port, "the table listens on the lobby's port");
    assert!(host.message.contains(&format!("port {port}")), "{}", host.message);
    assert_eq!(host.sess_name(1), "Open seat", "the network seat waits for its player, no computer player in it");
    assert_eq!(host.sess_name(0), "my desk");
    assert!(host.new_hand_enabled(), "{}", host.message);
    host.new_hand();
    assert!(!host.sess_active(1) && host.sess_active(2), "the open seat sits the hand out");
    assert_eq!(host.sess_name(1), "Open seat");

    let mut jp = Plan::new("pokeriq", "join", vec![Seat::with(0, "here", KEYBOARD, 0)]);
    jp.address = format!("127.0.0.1:{port}");
    jp.name = "Gus".into();
    let mut guest = app(42);
    guest.apply_plan(&jp);
    assert!(guest.guest.is_some(), "{}", guest.message);
    let t0 = Instant::now();
    while !guest.is_guest() {
        host.pump_net();
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", guest.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    for _ in 0..20 {
        host.pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
    let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
    assert_eq!(seat, 1, "the joiner takes the network seat");
    assert_eq!(host.snap.players[1].name, "Gus", "host: {:?}", host.snap.players.iter().map(|p| &p.name).collect::<Vec<_>>());
    assert_eq!(guest.snap.players[0].name, "Gus");
    assert_eq!(host.snap.players[0].name, "my desk");
    let mut steps = 0;
    while !(host.snap.hand_number >= 2 && host.sess_active(1) && guest.in_hand) {
        steps += 1;
        assert!(steps < 50_000, "no hand with the joiner: host {:?} guest {:?}", host.message, guest.message);
        host.pump_net();
        guest.pump_net();
        act(&mut guest);
        if !act(&mut host) && host.bot_turn() {
            host.bot_go();
        }
        if !host.in_hand && guest.new_hand_enabled() {
            guest.new_hand();
        }
        if !host.in_hand && host.new_hand_enabled() {
            host.new_hand();
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    eprintln!("hand {} dealt with the joiner after {steps} steps", host.snap.hand_number);
    assert_eq!(host.sess_name(1), "Gus");
    host.leave_network();
    guest.leave_network();

    let none = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    jp.address = format!("127.0.0.1:{none}");
    let mut late = app(43);
    late.apply_plan(&jp);
    assert!(late.guest.is_none());
    assert_eq!(late.message, format!("Could not reach 127.0.0.1:{none} on this computer: is the host game open and waiting?"));
    let _ = std::fs::remove_dir_all(&dir);
}

fn pump_both(host: &mut App, guest: &mut App, n: usize) {
    for _ in 0..n {
        host.pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
}

#[test]
fn god_mode_for_a_guest_is_its_own_and_everyone_sees_the_badge() {
    let dir = home();
    let mut host = app(41);
    let mut guest = app(42);
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.open_lobby(Some("host"));
    host.lobby.as_mut().unwrap().without_setup();
    {
        let l = host.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
    }
    host.lobby_finish();
    let port = host.sess_server_port();
    guest.open_lobby(Some("join"));
    guest.lobby.as_mut().unwrap().without_setup();
    {
        let l = guest.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    guest.lobby_finish();
    let t0 = Instant::now();
    while !guest.is_guest() {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", guest.message);
    }
    pump_both(&mut host, &mut guest, 20);
    let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
    let host_slot_at_guest = (6 - seat) % 6;
    while !(host.in_hand && guest.in_hand) {
        if !host.in_hand && guest.new_hand_enabled() && !guest.guest.as_ref().unwrap().voted {
            guest.new_hand();
        }
        if !host.in_hand && host.new_hand_enabled() {
            host.new_hand();
        }
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(40), "no deal: {} / {}", host.message, guest.message);
    }
    pump_both(&mut host, &mut guest, 30);
    assert!(guest.snap.players[0].active, "the guest is in the hand");
    assert!(!host.god_seat_on(seat) && !guest.god_seat_on(0), "nobody uses God Mode yet");

    assert!(guest.god_enabled(), "a guest has God Mode");
    guest.toggle_god();
    pump_both(&mut host, &mut guest, 60);
    assert!(guest.god_on());
    assert_eq!(host.window().god_seats, [seat]);
    assert!(host.god_seat_on(seat), "the host knows the guest's God Mode (it makes the figures)");
    assert!(guest.god_seat_on(0), "the guest knows its own");
    assert!(!host.god_seat_on(0) && !guest.god_seat_on(host_slot_at_guest));
    let rows = guest.panel_rows().expect("the guest's God Mode bars");
    assert!(rows.iter().filter(|r| r.active).all(|r| r.true_eq.is_some()), "every player still in has the true equity: {rows:?}");
    assert!(host.god_figures_of(seat).is_some(), "the host made the guest's figures");
    for k in 1..6 {
        if guest.snap.players[k].active {
            assert_eq!(guest.snap.players[k].hand.len(), 2, "slot {k}: the other player's real cards");
            assert!(!guest.seat_view(k).c0.back);
        }
    }
    assert!(host.god_panel().is_none() && host.panel_rows().is_none());
    assert!(host.seat_view(seat).c0.back);

    host.toggle_god();
    pump_both(&mut host, &mut guest, 40);
    assert!(host.god_seat_on(0) && !guest.god_seat_on(host_slot_at_guest), "the host's God Mode is the host's business");
    assert!(host.god_panel().is_none(), "the original God Mode, not own figures only");
    assert!(!host.seat_view(seat).c0.back, "God Mode shows the guest's real cards to the host");

    guest.toggle_god();
    pump_both(&mut host, &mut guest, 60);
    assert!(!guest.god_on() && guest.god_panel().is_none());
    assert!(!host.god_seat_on(seat) && !guest.god_seat_on(0));
    assert!(host.window().god_seats.is_empty());
    host.toggle_god();
    pump_both(&mut host, &mut guest, 40);
    assert!(!host.god_seat_on(0) && !guest.god_seat_on(host_slot_at_guest));
    host.leave_network();
    guest.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn single_player_bots_never_get_the_god_mode_badge() {
    let _dir = home();
    let mut a = app(43);
    a.new_hand();
    a.toggle_god();
    assert!(a.god_on());
    assert!(a.god_seat_on(0));
    for s in 1..6 {
        assert!(!a.god_seat_on(s), "seat {s}");
    }
    assert!(a.window().god_on_seats() == [0]);
    assert!(a.god_panel().is_none(), "the original God Mode alone with the computer players");
    assert!(!a.seat_view(1).c0.back || !a.snap.players[1].active, "the original God Mode shows every hand");
}

#[test]
fn the_host_has_a_waiting_room_and_names_who_left() {
    use iq_lobby::RowState;
    use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
    let dir = home();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut seats = vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "net", "", 0), Seat::with(2, "net", "", 0)];
    seats[0].name = "Ann".into();
    seats[0].colour = "sky".into();
    seats.extend((3..6).map(|i| Seat::with(i, "ai", "", 0)));
    let mut hp = Plan::new("pokeriq", "host", seats);
    hp.port = port as i64;
    let mut host = app(51);
    host.apply_plan(&hp);
    assert!(host.sess_server_running(), "{}", host.message);
    let v = host.room_view().expect("the host's waiting room");
    assert_eq!(v.title, "Poker: waiting room (host)");
    assert_eq!(v.rows.iter().map(|r| r.seat.as_str()).collect::<Vec<_>>(), ["Seat 1", "Seat 2", "Seat 3"], "the seats for people; the computer's are in the settings");
    assert_eq!(v.rows[0].who, "Ann (you, the host)");
    assert_eq!(v.rows[0].colour, iq_sgwplay::seats::colour_rgb("sky"));
    assert!(v.rows[1].state == RowState::Free && v.rows[2].state == RowState::Free, "{:?}", v.rows);
    assert_eq!(v.rows[1].who, "open: waiting for a player to join (sits out until then)");
    assert!(v.settings.starts_with("Set by the host (Ann):") && v.settings.contains("Blinds: $1/$2") && v.settings.contains("Stacks: $200 each.") && v.settings.contains("Computer players: Seats 4, 5 and 6."), "{}", v.settings);
    assert_eq!((v.start_text.as_str(), v.leave_text.as_str()), ("Start Game (Enter)", "Cancel (Esc)"), "the keyboard's words: no pad played here (PO 12-14)");
    assert!(v.can_start && v.status.starts_with("1/6 seats have people."), "{}", v.status);
    assert!(host.message.contains(&port.to_string()), "{}", host.message);
    let open = host.seat_view(1);
    assert!(open.best.contains("waiting for a player") && !open.best.contains("thinking level"), "{}", open.best);

    let mut jp = Plan::new("pokeriq", "join", vec![Seat::with(0, "here", KEYBOARD, 0)]);
    jp.address = format!("127.0.0.1:{port}");
    jp.name = "Gus".into();
    jp.colour = "orange".into();
    let mut guest = app(52);
    guest.apply_plan(&jp);
    let t0 = Instant::now();
    while !(guest.is_guest() && guest.room_view().is_some_and(|v| v.rows.iter().any(|r| r.who == "Gus (you)" && r.colour.is_some()))) {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated in the room: {} {:?}", guest.message, guest.room_view());
    }
    pump_both(&mut host, &mut guest, 20);
    let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
    let v = host.room_view().unwrap();
    assert_eq!(v.rows[seat].who, "Gus");
    assert_eq!(v.rows[seat].colour, iq_sgwplay::seats::colour_rgb("orange"));
    assert!(v.status.starts_with("2/6 seats have people."), "{}", v.status);
    let g = guest.room_view().unwrap();
    assert_eq!(g.title, "Poker: joining Ann's table");
    assert_eq!(g.rows[0].who, "Ann (host)");
    assert_eq!(g.rows[0].colour, iq_sgwplay::seats::colour_rgb("sky"));
    assert_eq!(g.rows[seat].state, RowState::You);
    assert_eq!(g.settings, v.settings, "the guest reads the host's settings");
    assert_eq!((g.start_text.as_str(), g.leave_text.as_str()), ("", "Leave Table (Esc)"), "only the host starts");
    assert!(g.status.contains(&format!("Seated at Seat {}", seat + 1)), "{}", g.status);
    let joined = host.seat_view(seat);
    assert_eq!(joined.name, "Gus");
    assert!(!joined.best.contains("thinking level") && !joined.best_dim && !joined.folded, "a person, not a computer player: {:?} folded {}", joined.best, joined.folded);
    assert!(joined.best.contains("joined"), "{}", joined.best);
    guest.new_hand();
    pump_both(&mut host, &mut guest, 10);
    assert!(host.room_view().is_some() && !host.in_hand);

    guest.room_leave();
    assert!(guest.room_view().is_none() && guest.guest.is_none());
    let t0 = Instant::now();
    while !host.message.contains("Gus left the table") {
        host.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(20), "no word of the leaver: {}", host.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    assert!(host.message.contains(&format!("Seat {} is open again", seat + 1)), "{}", host.message);
    assert_eq!(host.sess_name(seat), "Open seat");
    let v = host.room_view().unwrap();
    assert_eq!(v.rows[seat].state, RowState::Free);
    assert!(v.error.contains("Gus left"), "{}", v.error);

    let mut guest = app(53);
    jp.name = "Cy".into();
    guest.apply_plan(&jp);
    let t0 = Instant::now();
    while !guest.room_view().is_some_and(|v| v.rows.iter().any(|r| r.who == "Cy (you)")) {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "the second guest never sat: {}", guest.message);
    }
    host.room_start();
    assert!(host.room_view().is_none() && host.snap.hand_number == 1, "Start Game deals: hand {}", host.snap.hand_number);
    let t0 = Instant::now();
    while guest.room_view().is_some() {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "the guest's room did not close");
    }
    assert!(guest.in_hand, "the guest is dealt in");
    host.leave_network();
    guest.leave_network();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_guest_types_the_password_again_and_chooses_a_free_seat() {
    use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
    let _dir = home();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut seats = vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "net", "", 0), Seat::with(2, "net", "", 0)];
    seats[0].name = "Ann".into();
    seats[0].colour = "sky".into();
    seats.extend((3..6).map(|i| Seat::with(i, "ai", "", 0)));
    let mut hp = Plan::new("pokeriq", "host", seats);
    hp.port = port as i64;
    hp.password = "fish".into();
    let mut host = app(61);
    host.apply_plan(&hp);
    assert!(host.sess_server_running(), "{}", host.message);
    let mut jp = Plan::new("pokeriq", "join", vec![Seat::with(0, "here", KEYBOARD, 0)]);
    jp.address = format!("127.0.0.1:{port}");
    jp.name = "Gus".into();
    jp.colour = "orange".into();
    let mut guest = app(62);
    guest.apply_plan(&jp);
    let t0 = Instant::now();
    while !guest.room_view().is_some_and(|v| v.ask_password) {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "the room asks for the password: {} {:?}", guest.message, guest.room_view());
    }
    assert_eq!(guest.room_view().unwrap().password_why, iq_sgwplay::joinauth::NEEDS);
    guest.room_password_retry("fish");
    let t0 = Instant::now();
    while !(guest.is_guest() && guest.room_view().is_some_and(|v| v.rows.iter().any(|r| r.who == "Gus (you)"))) {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "seated with the password: {} {:?}", guest.message, guest.room_view());
    }
    let v = guest.room_view().unwrap();
    assert!(v.pick && !v.ask_password, "a guest may click a free seat");
    let mine = v.rows.iter().position(|r| r.who == "Gus (you)").unwrap();
    let free = v.rows.iter().position(|r| r.state == iq_lobby::RowState::Free).expect("a free seat");
    guest.room_seat(free);
    let t0 = Instant::now();
    while !(guest.room_view().is_some_and(|v| v.rows[free].who == "Gus (you)") && host.room_view().is_some_and(|v| v.rows[free].who == "Gus" && v.rows[mine].state == iq_lobby::RowState::Free)) {
        pump_both(&mut host, &mut guest, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "moved: {:?} / {:?}", guest.room_view().map(|v| v.rows), host.room_view().map(|v| v.rows));
    }
    host.leave_network();
    guest.leave_network();
}
