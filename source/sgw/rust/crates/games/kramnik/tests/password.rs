// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::net::{Event, Link};
use std::sync::mpsc::Receiver;
use std::time::Duration;

fn next(rx: &Receiver<Event>, want: impl Fn(&Event) -> bool) -> Option<Event> {
    let t0 = std::time::Instant::now();
    while t0.elapsed() < Duration::from_secs(10) {
        if let Ok(e) = rx.recv_timeout(Duration::from_millis(50)) {
            if want(&e) {
                return Some(e);
            }
        }
    }
    None
}

fn closed(e: &Event) -> bool {
    matches!(e, Event::Closed(_))
}

#[test]
fn right_wrong_and_no_password() {
    let mut host = Link::new("H", "sesame", Some("b1"));
    let hrx = host.events();
    assert!(host.host(0, Some("127.0.0.1")));
    let port = host.port;
    let mut g = Link::new("G", "", Some("b1"));
    let grx = g.events();
    g.join("127.0.0.1", port);
    assert!(matches!(next(&grx, closed), Some(Event::Closed(w)) if w == iq_joinauth::NEEDS));
    assert!(matches!(next(&hrx, closed), Some(Event::Closed(w)) if w.starts_with("Refused G")));
    let mut g = Link::new("G", "other", Some("b1"));
    let grx = g.events();
    g.join("127.0.0.1", port);
    assert!(matches!(next(&grx, closed), Some(Event::Closed(w)) if w == iq_joinauth::WRONG));
    assert!(matches!(next(&hrx, closed), Some(Event::Closed(w)) if w == "Refused G: wrong password."));
    std::thread::sleep(Duration::from_millis(1100));
    let mut g = Link::new("G", " sesame ", Some("b1"));
    let _grx = g.events();
    g.join("127.0.0.1", port);
    assert!(matches!(next(&hrx, |e| matches!(e, Event::Connected(_))), Some(Event::Connected(n)) if n == "G"));
    let wire = g.sent().join("\n") + &host.sent().join("\n");
    assert!(!wire.contains("sesame") && !wire.contains(&kramnik::net::password_hash("sesame")), "the password never travels: {wire}");
    assert!(g.sent().iter().any(|l| l.contains("\"auth\"")));
    g.close();
    host.close();
}
