// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::*;

#[test]
fn a_request_names_the_car_and_the_driver_and_old_requests_still_read() {
    let r = encode_settings_request_who(7, 9, "Lotus", "Jonas");
    assert_eq!(decode_settings_request_who(&r), Some((7, 9, Some("Lotus".into()), Some("Jonas".into()))));
    assert_eq!(decode_settings_request_car(&r), Some((7, 9, Some("Lotus".into()))), "the host's game reads the car of a named request");
    let l = encode_settings_request_who(7, 9, "", "Jonas");
    assert_eq!(decode_settings_request_who(&l), Some((7, 9, None, Some("Jonas".into()))), "a launcher asks with no car");
    assert_eq!(decode_settings_request_who(&encode_settings_request_car(7, 9, "Eagle")), Some((7, 9, Some("Eagle".into()), None)));
    assert_eq!(decode_settings_request_who(&encode_settings_request(7, 9)), Some((7, 9, None, None)));
    assert_eq!(encode_settings_request_who(7, 9, "", ""), encode_settings_request(7, 9));
    assert!(decode_settings_request_who(&r[..r.len() - 1]).is_none(), "a cut packet is not a request");
}

fn wait<T>(mut f: impl FnMut() -> Option<T>) -> Option<T> {
    let t = std::time::Instant::now();
    while t.elapsed().as_secs_f64() < 3.0 { if let Some(v) = f() { return Some(v); } std::thread::sleep(std::time::Duration::from_millis(10)); }
    None
}

#[test]
fn the_hosts_launcher_shows_its_race_to_a_joiners_launcher_and_lists_who_joined() {
    let cfg = Config::default();
    let mut lobby = HostLobby::open(0, &cfg).unwrap();
    let port = lobby.local_port();
    lobby.settings = "--track spa67\n--laps 4\n--host-name Ann\n--humans 2\n".into();
    let mut probe = SettingsProbe::open("127.0.0.1", port, &cfg).unwrap().with_name("Jonas");
    let text = wait(|| { lobby.tick(); probe.tick() }).expect("the host's launcher answers").unwrap();
    assert!(text.contains("--track spa67"), "{text}");
    assert_eq!(lobby.joiners().iter().map(|j| (j.name.as_str(), j.ready)).collect::<Vec<_>>(), vec![("Jonas", false)]);
    let mut game = SettingsProbe::open("127.0.0.1", port, &cfg).unwrap().with_car("Lotus", &cfg).with_name("Jonas");
    let got = wait(|| { lobby.tick(); if lobby.joiners().first().is_some_and(|j| j.ready) { Some(()) } else { game.tick().map(|_| ()) } });
    assert!(got.is_some());
    assert!(game.tick().is_none(), "the joiner's game waits for the host's game");
    let j = lobby.joiners();
    assert_eq!(j.len(), 1, "the launcher and the game of one driver are one joiner: {j:?}");
    assert_eq!((j[0].car.as_deref(), j[0].ready), (Some("Lotus"), true));
}

#[test]
fn a_wrong_password_is_refused_by_the_hosts_launcher() {
    let mut lobby = HostLobby::open(0, &Config { password: "secret".into(), ..Config::default() }).unwrap();
    lobby.settings = "--track monza\n".into();
    let mut probe = SettingsProbe::open("127.0.0.1", lobby.local_port(), &Config { password: "wrong".into(), ..Config::default() }).unwrap().with_name("Eve");
    let r = wait(|| { lobby.tick(); probe.tick() }).expect("an answer");
    assert!(r.is_err(), "{r:?}");
    assert!(lobby.joiners().is_empty());
}

#[test]
fn the_right_password_gets_the_race_and_its_token() {
    let mut lobby = HostLobby::open(0, &Config { password: "secret".into(), ..Config::default() }).unwrap();
    assert!(lobby.locked());
    lobby.settings = "--track monza\n".into();
    let mut none = SettingsProbe::open("127.0.0.1", lobby.local_port(), &Config::default()).unwrap().with_name("Nils");
    let r = wait(|| { lobby.tick(); none.tick() }).expect("an answer");
    assert!(r.unwrap_err().contains("needs a password"));
    let mut bad = SettingsProbe::open("127.0.0.1", lobby.local_port(), &Config { password: "wrong".into(), ..Config::default() }).unwrap().with_name("Eve");
    let r = wait(|| { lobby.tick(); bad.tick() }).expect("an answer");
    assert!(r.unwrap_err().starts_with("Wrong password"));
    assert!(lobby.refused.iter().any(|w| w.ends_with("wrong password.")), "{:?}", lobby.refused);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let mut good = SettingsProbe::open("127.0.0.1", lobby.local_port(), &Config { password: " secret ".into(), ..Config::default() }).unwrap().with_name("Ann");
    let r = wait(|| { lobby.tick(); good.tick() }).expect("an answer");
    assert!(r.unwrap().starts_with("--track monza\n"));
    assert!(good.token() != 0);
    assert_eq!(lobby.joiners().len(), 1);
}

#[test]
fn the_room_probe_reads_password_refusals_in_the_suites_words() {
    let mut lobby = HostLobby::open(0, &Config { password: "secret".into(), ..Config::default() }).unwrap();
    lobby.settings = "--track monza\n".into();
    let hello = || room::Hello { id: 42, drivers: vec![room::Driver { name: "Bo".into(), colour: "sky".into(), car: "Eagle".into(), slot: 0, ctl: String::new() }], ..Default::default() };
    let mut none = room::RoomProbe::open("127.0.0.1", lobby.local_port(), &Config::default(), hello()).unwrap();
    let r = wait(|| { lobby.tick(); none.tick() }).expect("an answer");
    assert_eq!(password_words(&r.unwrap_err()).as_deref(), Some(iq_joinauth::NEEDS));
    let mut bad = room::RoomProbe::open("127.0.0.1", lobby.local_port(), &Config { password: "wrong".into(), ..Config::default() }, hello()).unwrap();
    let r = wait(|| { lobby.tick(); bad.tick() }).expect("an answer");
    assert_eq!(password_words(&r.unwrap_err()).as_deref(), Some(iq_joinauth::WRONG));
    assert_eq!(password_words("The host refused this racer (reason 77)."), None);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let mut good = room::RoomProbe::open("127.0.0.1", lobby.local_port(), &Config { password: "secret".into(), ..Config::default() }, hello()).unwrap();
    let r = wait(|| { lobby.tick(); good.tick().filter(|r| r.as_ref().is_ok_and(|t| t.contains("Bo"))) }).expect("the room");
    assert!(room::parse_room(&r.unwrap()).is_some_and(|(_, s)| s.iter().any(|s| s.name == "Bo")));
}

#[test]
fn three_guests_with_the_same_default_car_get_the_next_free_cars() {
    let mut lobby = HostLobby::open(0, &Config::default()).unwrap();
    lobby.settings = "--track monza\n".into();
    lobby.room_host = vec![room::Driver { name: "Ann".into(), colour: "orange".into(), car: "Ferrari 312".into(), slot: 0, ctl: String::new() }];
    lobby.room_cars = ["Lotus 49", "Ferrari 312", "Eagle T1G", "BRM P115"].iter().map(|s| s.to_string()).collect();
    lobby.room_slots = 4;
    let mut probes: Vec<room::RoomProbe> = ["Bo", "Cy", "Di"]
        .iter()
        .enumerate()
        .map(|(k, n)| {
            let hello = room::Hello { id: 10 + k as u32, drivers: vec![room::Driver { name: n.to_string(), colour: String::new(), car: "Lotus 49".into(), slot: 0, ctl: String::new() }], ..Default::default() };
            room::RoomProbe::open("127.0.0.1", lobby.local_port(), &Config::default(), hello).unwrap()
        })
        .collect();
    let t = std::time::Instant::now();
    let mut last = vec![];
    while t.elapsed().as_secs_f64() < 5.0 {
        lobby.tick();
        for p in probes.iter_mut() {
            if let Some(Ok(text)) = p.tick() {
                if let Some((_, s)) = room::parse_room(&text) { last = s; }
            }
        }
        if last.len() == 4 { break; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let got: Vec<(&str, &str, u8)> = last.iter().map(|s| (s.name.as_str(), s.car.as_str(), s.slot)).collect();
    assert_eq!(got, [("Ann", "Ferrari 312", 1), ("Bo", "Lotus 49", 2), ("Cy", "Eagle T1G", 3), ("Di", "BRM P115", 4)], "the first guest keeps the free Lotus, the others the next free after the host's");
}
