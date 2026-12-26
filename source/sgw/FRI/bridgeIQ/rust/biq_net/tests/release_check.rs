// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::{NORTH, SOUTH};
use biq_net::client::{Guest, GuestConfig, GuestEvent};
use biq_net::server::{Server, ServerConfig, ServerEvent};
use std::io::{BufRead, BufReader, Write};
use std::time::{Duration, Instant};

fn pair(hb: &str, gb: &str, board: bool) -> (String, String) {
    let mut cfg = ServerConfig::new("Ann", NORTH);
    cfg.app_version = hb.into();
    let (srv, srx) = Server::start(cfg).unwrap();
    let mut gcfg = GuestConfig::new("127.0.0.1", srv.port(), "Bo", if board { None } else { Some(SOUTH) });
    gcfg.app_version = gb.into();
    let (_guest, grx) = Guest::start(gcfg);
    let (mut host, mut guest) = (String::new(), String::new());
    let t = Instant::now();
    let done = |g: &str, h: &str| g == "seated" || (board && g == "board") || (g.starts_with("failed") && !h.is_empty());
    while t.elapsed() < Duration::from_secs(4) && !done(&guest, &host) {
        while let Ok(e) = srx.try_recv() {
            if let ServerEvent::Refused { words } = e {
                host = words;
            }
        }
        while let Ok(e) = grx.try_recv() {
            match e {
                GuestEvent::Connected { .. } => guest = "seated".into(),
                GuestEvent::SeatList { .. } if guest.is_empty() => guest = "board".into(),
                GuestEvent::Failed { reason, .. } => guest = format!("failed {reason}"),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    srv.stop();
    (host, guest)
}

#[test]
fn release_check_on_every_table_join() {
    let (h, g) = pair("261214-1530", "dev", false);
    assert!(g == "seated" && h.is_empty(), "same computer: not checked: {h} / {g}");
    unsafe { std::env::set_var("SGW_TEST_REMOTE", "1") };
    for b in ["261214-1530", "dev"] {
        for board in [false, true] {
            let (h, g) = pair(b, b, board);
            assert!(g == if board { "board" } else { "seated" } && h.is_empty(), "{b}: {h} / {g}");
        }
    }
    for board in [false, true] {
        let (h, g) = pair("261214-1530", "261213-0900", board);
        for t in [&h, &g] {
            assert!(t.contains("261214-1530") && t.contains("261213-0900") && t.contains("All players need the same release"), "{h} / {g}");
        }
        assert!(h.starts_with("Bo could not join") && g.contains("this computer has release 261213-0900"), "{h} / {g}");
    }
    for (hb, gb, want) in [("dev", "261214-1530", "developer build"), ("261214-1530", "", "no release")] {
        let (h, g) = pair(hb, gb, false);
        assert!(h.contains(want) && g.starts_with("failed") && g.contains(want), "{hb}/{gb}: {h} / {g}");
    }
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let old = std::thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut line = String::new();
        BufReader::new(s.try_clone().unwrap()).read_line(&mut line).unwrap();
        let m = biq_net::protocol::make_connect_accept("Ann", "N", "S", "N", "partner");
        s.write_all(m.to_line().as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(500));
    });
    let mut gcfg = GuestConfig::new("127.0.0.1", port, "Bo", Some(SOUTH));
    gcfg.app_version = "261214-1530".into();
    let (_guest, grx) = Guest::start(gcfg);
    let e = grx.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!(matches!(&e, GuestEvent::Failed { reason, .. } if reason.contains("no release")), "{e:?}");
    old.join().unwrap();
    unsafe { std::env::remove_var("SGW_TEST_REMOTE") };
}
