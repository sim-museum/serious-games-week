// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::net::client::{Client, ClientEvent};
use poker::net::server::{Server, ServerEvent};
use std::io::{BufRead, BufReader, Write};
use std::time::{Duration, Instant};

fn pair(hb: &str, gb: &str) -> (String, String) {
    let mut srv = Server::new("Table", 6, 0, "Ann", hb, "");
    srv.set_heartbeat_ms(3_600_000);
    let port = srv.start(0, Some("127.0.0.1")).expect("listen");
    let mut c = Client::new("Bo", gb, "");
    c.connect("127.0.0.1", port, 2000).unwrap();
    let (mut host, mut guest) = (String::new(), String::new());
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(4) && (guest.is_empty() || (guest.starts_with("failed") && host.is_empty())) {
        for e in srv.poll() {
            if let ServerEvent::Refused(t) = e {
                host = t;
            }
        }
        for e in c.poll() {
            match e {
                ClientEvent::Connected(_) => guest = "connected".into(),
                ClientEvent::Failed(why, _) => guest = format!("failed {why}"),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    srv.stop();
    (host, guest)
}

#[test]
fn release_check_on_every_join() {
    let (h, g) = pair("261214-1530", "dev");
    assert!(g == "connected" && h.is_empty(), "same computer: not checked: {h} / {g}");
    unsafe { std::env::set_var("SGW_TEST_REMOTE", "1") };
    for b in ["261214-1530", "dev"] {
        let (h, g) = pair(b, b);
        assert!(g == "connected" && h.is_empty(), "{b}: {h} / {g}");
    }
    let (h, g) = pair("261214-1530", "261213-0900");
    for t in [&h, &g] {
        assert!(t.contains("261214-1530") && t.contains("261213-0900") && t.contains("All players need the same release"), "{h} / {g}");
    }
    assert!(h.starts_with("Bo could not join") && g.contains("this computer has release 261213-0900"), "{h} / {g}");
    for (hb, gb, want) in [("dev", "261214-1530", "developer build"), ("261214-1530", "", "no release")] {
        let (h, g) = pair(hb, gb);
        assert!(h.contains(want) && g.starts_with("failed") && g.contains(want), "{hb}/{gb}: {h} / {g}");
    }
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let old = std::thread::spawn(move || {
        let (s, _) = l.accept().unwrap();
        let mut line = String::new();
        BufReader::new(s.try_clone().unwrap()).read_line(&mut line).unwrap();
        let mut s = s;
        s.write_all(poker::net::protocol::make_connect_accept("c1", "Table").to_json().as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(300));
    });
    let mut c = Client::new("Bo", "261214-1530", "");
    c.connect("127.0.0.1", port, 2000).unwrap();
    let evs = c.poll_wait(2000);
    assert!(matches!(&evs[..], [ClientEvent::Failed(w, _)] if w.contains("no release")), "{evs:?}");
    old.join().unwrap();
    unsafe { std::env::remove_var("SGW_TEST_REMOTE") };
}
