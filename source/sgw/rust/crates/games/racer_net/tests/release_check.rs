// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::room::{Hello, RoomProbe};
use racer_net::{Config, HostLobby, SettingsProbe};
use std::time::{Duration, Instant};

fn cfg(b: &str) -> Config {
    Config { build: b.into(), ..Config::default() }
}

fn room_pair(hb: &str, gb: &str) -> (Vec<String>, Result<String, String>) {
    let mut host = HostLobby::open(0, &cfg(hb)).unwrap();
    host.settings = "--track x\n".into();
    let port = host.local_port();
    let hello = Hello { id: 7, ..Default::default() };
    let mut j = RoomProbe::open("127.0.0.1", port, &cfg(gb), hello).unwrap();
    j.hello.drivers = vec![racer_net::room::Driver { name: "Bo".into(), colour: "sky".into(), car: String::new(), slot: 0, ctl: String::new() }];
    let t0 = Instant::now();
    loop {
        host.tick();
        if let Some(r) = j.tick() {
            host.tick();
            return (std::mem::take(&mut host.refused), r);
        }
        assert!(t0.elapsed() < Duration::from_secs(4), "no answer");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn settings_pair(hb: &str, gb: &str) -> Result<Option<String>, String> {
    let mut host = HostLobby::open(0, &cfg(hb)).unwrap();
    host.settings = "--track x\n".into();
    let port = host.local_port();
    let mut p = SettingsProbe::open("127.0.0.1", port, &cfg(gb)).unwrap().with_name("Bo");
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(3) {
        host.tick();
        if let Some(r) = p.tick() {
            return r.map(Some);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(None)
}

#[test]
fn release_check_on_every_join() {
    let (h, g) = room_pair("261214-1530", "dev");
    assert!(g.is_ok() && h.is_empty(), "same computer: not checked: {h:?} {g:?}");
    assert!(matches!(settings_pair("261214-1530", "dev"), Ok(Some(_))));
    unsafe { std::env::set_var("SGW_TEST_REMOTE", "1") };
    for b in ["261214-1530", "dev"] {
        let (h, g) = room_pair(b, b);
        assert!(g.is_ok() && h.is_empty(), "{b}: {h:?} {g:?}");
        assert!(matches!(settings_pair(b, b), Ok(Some(_))), "{b}");
    }
    let (h, g) = room_pair("261214-1530", "261213-0900");
    let g = g.unwrap_err();
    assert_eq!(h.len(), 1, "{h:?}");
    for t in [&h[0], &g] {
        assert!(t.contains("261214-1530") && t.contains("261213-0900") && t.contains("All players need the same release"), "{h:?} / {g}");
    }
    assert!(h[0].starts_with("Bo could not join") && g.contains("this computer has release 261213-0900"), "{h:?} / {g}");
    for (hb, gb, want) in [("dev", "261214-1530", "developer build"), ("261214-1530", "", "no release")] {
        let (h, g) = room_pair(hb, gb);
        let g = g.unwrap_err();
        assert!(h.iter().any(|t| t.contains(want)) && g.contains(want), "{hb}/{gb}: {h:?} / {g}");
        let s = settings_pair(hb, gb).unwrap_err();
        assert!(s.contains(want) && s.contains("All players need the same release"), "{s}");
    }
    unsafe { std::env::remove_var("SGW_TEST_REMOTE") };
}
