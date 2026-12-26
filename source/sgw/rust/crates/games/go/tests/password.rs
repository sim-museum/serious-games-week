// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::netplay::NetLink;
use std::sync::mpsc::Receiver;
use std::time::Duration;

fn closed_why(rx: &Receiver<go::netplay::Message>) -> Option<String> {
    let t0 = std::time::Instant::now();
    while t0.elapsed() < Duration::from_secs(10) {
        if let Ok(m) = rx.recv_timeout(Duration::from_millis(50)) {
            if m.get("t").and_then(|t| t.as_str()) == Some("closed") {
                return m.get("why").and_then(|w| w.as_str()).map(String::from);
            }
        }
    }
    None
}

fn hello_seen(rx: &Receiver<go::netplay::Message>) -> bool {
    let t0 = std::time::Instant::now();
    while t0.elapsed() < Duration::from_secs(10) {
        if let Ok(m) = rx.recv_timeout(Duration::from_millis(50)) {
            if m.get("t").and_then(|t| t.as_str()) == Some("hello") {
                return true;
            }
        }
    }
    false
}

#[test]
fn right_wrong_and_no_password() {
    let (mut host, hrx) = NetLink::with_channel("H", " moon ", Some("b1"));
    host.record_wire();
    host.host(0, "127.0.0.1").unwrap();
    let port = host.port;
    let (mut g, grx) = NetLink::with_channel("G", "", Some("b1"));
    g.join("127.0.0.1", port, Duration::from_secs(2)).unwrap();
    assert_eq!(closed_why(&grx).as_deref(), Some(iq_joinauth::NEEDS));
    assert!(closed_why(&hrx).unwrap().starts_with("Refused G"));
    let (mut g, grx) = NetLink::with_channel("G", "sun", Some("b1"));
    g.join("127.0.0.1", port, Duration::from_secs(2)).unwrap();
    assert_eq!(closed_why(&grx).as_deref(), Some(iq_joinauth::WRONG));
    assert_eq!(closed_why(&hrx).as_deref(), Some("Refused G: wrong password."));
    assert!(!host.connected(), "a refused guest never became the peer");
    let (mut g, grx) = NetLink::with_channel("G", "moon", Some("b1"));
    g.join("127.0.0.1", port, Duration::from_secs(2)).unwrap();
    assert!(closed_why(&grx).unwrap().starts_with("Too many wrong passwords"));
    std::thread::sleep(Duration::from_millis(1100));
    let (mut g, _grx) = NetLink::with_channel("G", "moon", Some("b1"));
    g.record_wire();
    g.join("127.0.0.1", port, Duration::from_secs(2)).unwrap();
    assert!(hello_seen(&hrx), "the host hears the hello once the answer is right");
    assert!(host.connected());
    let wire = g.wire_sent() + &host.wire_recv();
    assert!(!wire.contains("moon") && !wire.contains(&go::netplay::password_hash("moon")), "the password never travels: {wire}");
    assert!(g.wire_sent().contains("\"auth\""));
    g.close();
    host.close();
}
