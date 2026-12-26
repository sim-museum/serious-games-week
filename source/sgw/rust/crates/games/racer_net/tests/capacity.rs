// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::*;
use std::time::{Duration, Instant};

fn hello(id: u32, name: &str) -> room::Hello {
    room::Hello { id, drivers: vec![room::Driver { name: name.into(), colour: String::new(), car: "Eagle".into(), slot: 0, ctl: String::new() }], ..Default::default() }
}

fn lobby(places: usize) -> HostLobby {
    let mut l = HostLobby::open(0, &Config::default()).unwrap();
    l.settings = "--track monza\n".into();
    l.room_host = vec![room::Driver { name: "Ann".into(), colour: "orange".into(), car: "Lotus".into(), slot: 0, ctl: String::new() }];
    l.room_guests = places;
    l.room_slots = places + 1;
    l
}

fn run(l: &mut HostLobby, ps: &mut [room::RoomProbe], secs: f64, done: impl Fn(&[Option<Result<String, String>>]) -> bool) -> Vec<Option<Result<String, String>>> {
    let mut got = vec![None; ps.len()];
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < secs {
        l.tick();
        for (k, p) in ps.iter_mut().enumerate() { if let Some(r) = p.tick() { got[k] = Some(r); } }
        if done(&got) { break; }
        std::thread::sleep(Duration::from_millis(10));
    }
    got
}

fn in_room(r: &Option<Result<String, String>>, name: &str) -> bool {
    r.as_ref().and_then(|r| r.as_ref().ok()).and_then(|t| room::parse_room(t)).is_some_and(|(_, s)| s.iter().any(|s| s.name == name))
}

fn full(r: &Option<Result<String, String>>) -> bool { matches!(r, Some(Err(e)) if is_lobby_full(e)) }

fn fill(n: usize, extra: usize) -> (HostLobby, Vec<room::RoomProbe>, Vec<Option<Result<String, String>>>) {
    let mut l = lobby(n);
    let names: Vec<String> = (0..n + extra).map(|k| format!("G{k}")).collect();
    let mut ps: Vec<room::RoomProbe> = Vec::new();
    for k in 0..n {
        ps.push(room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), hello(10 + k as u32, &names[k])).unwrap());
        let got = run(&mut l, &mut ps, 3.0, |g| in_room(&g[k], &names[k]));
        assert!(in_room(&got[k], &names[k]), "guest {k} of {n} is in the room: {:?}", got[k]);
    }
    assert!(l.is_full() && l.guests() == n);
    for k in n..n + extra {
        ps.push(room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), hello(10 + k as u32, &names[k])).unwrap());
    }
    let got = run(&mut l, &mut ps, 3.0, |g| g[n..].iter().all(full));
    (l, ps, got)
}

#[test]
fn one_place_and_two_guests_the_second_is_told_the_lobby_is_full_until_the_first_leaves() {
    let (mut l, mut ps, got) = fill(1, 1);
    assert!(full(&got[1]), "{:?}", got[1]);
    assert_eq!(refusal_text(REF_FULL, "lobby", ""), "The lobby is full: the host has no place for another player.", "(an older host's words)");
    assert_eq!(got[1], Some(Err("The lobby is full: the host allows 1 player from another computer, and that place is taken.".to_string())));
    assert_eq!(refusal_text(REF_FULL, "lobby 3", ""), "The lobby is full: the host allows 3 players from other computers, and every place is taken.");
    assert!(l.refused.iter().any(|w| w == "G1 could not join: the lobby is full (the host allows 1 player from another computer, and that place is taken)."), "{:?}", l.refused);
    assert_eq!(l.room_seats().iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Ann", "G0"], "the room lists the host and its one guest");
    let mut stray = SettingsProbe::open("127.0.0.1", l.local_port(), &Config::default()).unwrap().with_car("BRM", &Config::default()).with_name("Di");
    let mut own = SettingsProbe::open("127.0.0.1", l.local_port(), &Config::default()).unwrap().with_car("Eagle", &Config::default()).with_name("G0");
    let (mut s, mut o) = (None, None);
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < 1.5 {
        l.tick();
        ps[0].tick();
        if let Some(r) = stray.tick() { s = Some(r); }
        if let Some(r) = own.tick() { o = Some(r); }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(full(&s), "{s:?}");
    assert_eq!(o, None, "the room's guest's game waits for the host's game");
    ps[0].leave();
    drop(own);
    let mut rest = ps.split_off(1);
    let got = run(&mut l, &mut rest, 3.0 + LOBBY_GONE_S, |g| in_room(&g[0], "G1"));
    assert!(in_room(&got[0], "G1"), "{:?}", got[0]);
    assert_eq!(l.room_seats().iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Ann", "G1"]);
    assert!(l.is_full());
}

#[test]
fn three_places_and_four_guests_the_fourth_is_refused() {
    let (l, _ps, got) = fill(3, 1);
    assert!(got[..3].iter().all(|r| !full(r)));
    assert!(full(&got[3]), "{:?}", got[3]);
    assert_eq!(l.room_seats().len(), 4, "the host and three guests");
}

#[test]
fn a_computer_with_two_drivers_needs_two_places() {
    let mut l = lobby(1);
    let mut two = hello(7, "Bo");
    two.drivers.push(room::Driver { name: "Cy".into(), ..Default::default() });
    let mut ps = vec![room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), two).unwrap()];
    let got = run(&mut l, &mut ps, 3.0, |g| g[0].is_some());
    assert!(full(&got[0]), "{:?}", got[0]);
    assert_eq!(l.guests(), 0);
}

fn free_port() -> u16 { std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port() }

fn race(host: &mut NetLink, js: &mut [&mut NetLink], secs: f64) {
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < secs {
        host.poll(64);
        for j in js.iter_mut() { let id = j.myid_or(2); j.send_pose(id, 5, [0.0; 6], 1); j.poll(64); }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn host_for(humans: u8) -> (NetLink, u16) {
    let p = free_port();
    let mut h = NetLink::open(p, None, &Config::default()).unwrap();
    h.max_id = humans;
    h.settings = "--track monza\n--humans 2\n".into();
    (h, p)
}

fn joiner(hp: u16) -> NetLink { NetLink::open(free_port(), Some(("127.0.0.1", hp)), &Config::default()).unwrap() }

#[test]
fn a_full_race_refuses_a_late_joiner_and_a_leaving_driver_frees_its_place() {
    let (mut host, hp) = host_for(2);
    let (mut a, mut b) = (joiner(hp), joiner(hp));
    race(&mut host, &mut [&mut a], 0.3);
    race(&mut host, &mut [&mut a, &mut b], 0.5);
    assert_eq!(a.myid, 2);
    assert_eq!((b.myid, b.refused.as_str()), (0, RACE_FULL));
    assert_eq!(host.remote.keys().copied().collect::<Vec<_>>(), vec![2], "the refused racer is not in the race");
    assert!(host.log.iter().any(|l| l.contains("refused: the race is full")), "{:?}", host.log);
    assert!(host.race_full());
    let mut late = SettingsProbe::open("127.0.0.1", hp, &Config::default()).unwrap().with_car("BRM", &Config::default()).with_name("Di");
    let t = Instant::now();
    let mut r = None;
    while r.is_none() && t.elapsed().as_secs_f64() < 2.0 { race(&mut host, &mut [&mut a], 0.05); r = late.tick(); }
    assert_eq!(r, Some(Err(RACE_FULL.to_string())));
    std::thread::sleep(Duration::from_millis(100));
    host.poll(256);
    host.fake_now = Some(host.now() + LEFT_S + 1.0);
    assert!(!host.race_full());
    let mut c = joiner(hp);
    race(&mut host, &mut [&mut c], 0.5);
    assert_eq!((c.myid, c.refused.as_str()), (2, ""));
}

#[test]
fn a_race_of_four_humans_refuses_the_fourth_joiner() {
    let (mut host, hp) = host_for(4);
    let mut js: Vec<NetLink> = (0..4).map(|_| joiner(hp)).collect();
    for k in 1..=4 {
        let mut refs: Vec<&mut NetLink> = js[..k].iter_mut().collect();
        race(&mut host, &mut refs, 0.3);
    }
    let ids: Vec<(u8, &str)> = js.iter().map(|j| (j.myid, j.refused.as_str())).collect();
    assert_eq!(ids, [(2, ""), (3, ""), (4, ""), (0, RACE_FULL)]);
    let (mut open, op) = host_for(0);
    let mut js: Vec<NetLink> = (0..3).map(|_| joiner(op)).collect();
    let mut refs: Vec<&mut NetLink> = js.iter_mut().collect();
    race(&mut open, &mut refs, 0.5);
    assert!(js.iter().all(|j| j.refused.is_empty() && j.myid >= 2));
}

#[test]
fn a_place_held_by_a_game_is_shown_taken_not_open() {
    let mut l = lobby(1);
    let mut game = SettingsProbe::open("127.0.0.1", l.local_port(), &Config::default()).unwrap().with_car("Eagle", &Config::default()).with_name("side");
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < 1.0 { l.tick(); game.tick(); std::thread::sleep(Duration::from_millis(10)); }
    assert_eq!(l.guests(), 1);
    let seats = l.room_seats();
    assert_eq!(seats.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Ann", "side"], "the place's holder is listed");
    assert!(seats[1].id != 0 && seats[1].state == room::SeatState::Ready, "{:?}", seats[1]);
    assert_eq!(seats.len(), l.room_slots);
    let mut ps = vec![room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), hello(9, "Bo")).unwrap()];
    let got = run(&mut l, &mut ps, 2.0, |g| g[0].is_some());
    assert!(full(&got[0]), "{:?}", got[0]);
    let mut own = vec![room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), hello(11, "side")).unwrap()];
    let got = run(&mut l, &mut own, 2.0, |g| in_room(&g[0], "side"));
    assert!(in_room(&got[0], "side"), "{:?}", got[0]);
    assert_eq!(l.room_seats().len(), 2, "one row for side: its launcher's");
}

#[test]
fn a_launcher_that_comes_back_gets_its_place_back_at_once() {
    let mut l = lobby(1);
    let mut ps = vec![room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), hello(21, "side")).unwrap()];
    let got = run(&mut l, &mut ps, 3.0, |g| in_room(&g[0], "side"));
    assert!(in_room(&got[0], "side"));
    drop(ps);
    let mut again = vec![room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), hello(23, "side")).unwrap()];
    let got = run(&mut l, &mut again, 1.5, |g| g[0].is_some());
    assert!(in_room(&got[0], "side"), "back in at once: {:?}", got[0]);
    assert_eq!(l.room_seats().iter().filter(|s| s.name == "side").count(), 1);
    assert_eq!(l.guests(), 1);
}

#[test]
fn watchers_take_no_place_in_the_room() {
    let mut l = lobby(1);
    let mut w = hello(31, "Cy");
    w.watch = true;
    w.drivers[0].car.clear();
    let mut ps = vec![room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), hello(30, "Bo")).unwrap(), room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), w).unwrap()];
    let got = run(&mut l, &mut ps, 3.0, |g| in_room(&g[0], "Bo") && g[1].as_ref().and_then(|r| r.as_ref().ok()).is_some_and(|t| !room::parse_room_watchers(t).is_empty()));
    assert!(in_room(&got[0], "Bo"), "the one place is Bo's: {:?}", got[0]);
    let text = got[1].clone().unwrap().unwrap();
    assert_eq!(room::parse_room_watchers(&text), ["Cy"]);
    assert_eq!(l.room_seats().iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Ann", "Bo"], "no grid slot for a watcher");
    assert_eq!(l.guests(), 1);
    let mut more: Vec<room::RoomProbe> = (0..8).map(|k| { let mut h = hello(40 + k, &format!("W{k}")); h.watch = true; room::RoomProbe::open("127.0.0.1", l.local_port(), &Config::default(), h).unwrap() }).collect();
    let got = run(&mut l, &mut more, 3.0, |g| g.iter().filter(|r| matches!(r, Some(Err(_)))).count() == 1 && g.iter().all(|r| r.is_some()));
    assert_eq!(got.iter().filter(|r| matches!(r, Some(Err(e)) if e == WATCH_FULL)).count(), 1, "{got:?}");
    assert_eq!(l.room_watchers().len(), MAX_WATCHERS);
    let mut l2 = lobby(1);
    l2.watchers_ok = false;
    let mut w2 = hello(50, "Di");
    w2.watch = true;
    let mut ps2 = vec![room::RoomProbe::open("127.0.0.1", l2.local_port(), &Config::default(), w2).unwrap()];
    let got = run(&mut l2, &mut ps2, 2.0, |g| g[0].is_some());
    assert_eq!(got[0], Some(Err(NO_WATCHERS.to_string())));
}
